//! The harbours found near the player, one book for the quays and the sea (src/systems/naval/harbourBook.js
//! `createHarbourBook`, `builtGround` and the near sounding's record, `groundRead`, `groundHeld`, `widenBox`). Each port
//! the host names is sounded once it is ready, again HARBOUR_RETRY_S after a sounding that gave no harbour if anything
//! that sounding read has changed, and a port whose own shore gave none out to the port law's ring (`portRingReach`),
//! round, then square. The book's pure parts (`portRingReach`, `HARBOUR_TOWN_ORDER`, `harbourOf`'s `ready`) are dfo-rulesd
//! `systems::naval::harbour_book`'s; the sounding is `harbour_find` here.
//!
//! `dryPixel` and `harbourKnown` (whether a sounding's point reads ground it can trust) are ported here over dfo-terrain's
//! `Kernel`; `harbourOf` is WIRING (the location's rect through the floating origin, its `ready` dfo-rulesd's
//! `harbour_ready` over `harbour_known`).
//!
//! The JS names the built ground by its objects' identities (`groundIdOf`); the Rust host hands each pixel's names as
//! `GroundWord`s and they are compared as `Object.is` compares. The hulls' builds never change under the Rust client, so
//! the JS's `buildsStamp` check always holds.

use std::cell::RefCell;
use std::collections::HashMap;

use dfo_rulesd::systems::naval::harbour_book::{port_ring_reach, Rect, HARBOUR_RETRY_S, KEEP_ASKS};
use dfo_sysb::naval::ship_life::HARBOUR_REACH;
use dfo_terrain::sampler::{Kernel, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_OCEAN_ELEVATION};
use dfo_terrain::HeightSource;
use dfo_worldrules::spawned::TERRAIN_SIZE;

use crate::harbour_find::{find_harbour, offset_harbour, Harbour, HarbourAsk};

/// One word of the built ground's reading: a JS value as `Object.is` tells them apart.
#[derive(Debug, Clone, Copy)]
pub enum GroundWord {
    Null,
    Undefined,
    Num(f64),
}

impl PartialEq for GroundWord {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (GroundWord::Null, GroundWord::Null) | (GroundWord::Undefined, GroundWord::Undefined) => true,
            (GroundWord::Num(a), GroundWord::Num(b)) => object_is(*a, *b),
            _ => false,
        }
    }
}

/// `Object.is` on two numbers: NaN is NaN, and -0 is not 0.
fn object_is(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a == b && a.is_sign_negative() == b.is_sign_negative())
}

/// A built pixel as the host names it: the pixel, its tile map, its heights, its ring class (`_stride`) and its carved
/// sea (`groundIdOf` of each, or the value itself where it is a number).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuiltPixel {
    pub id: GroundWord,
    pub tilemap: GroundWord,
    pub samples: GroundWord,
    pub stride: GroundWord,
    pub deep: GroundWord,
}

/// The streaming world's frame: its compensation and its map origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldFrame {
    pub compensation: [f64; 3],
    pub map_origin: [f64; 2],
}

/// `builtGround(state, built, box)`: the frame, then for each pixel `box` ([minX, minZ, maxX, maxZ]) touches, what
/// `built` names of it. Two equal answers mean every point in the box reads as it did.
pub fn built_ground(
    state: &WorldFrame,
    built: &dyn Fn(f64, f64) -> Option<BuiltPixel>,
    b: &[f64; 4],
) -> Vec<GroundWord> {
    let comp = state.compensation;
    let mut out: Vec<GroundWord> =
        [comp[0], comp[1], comp[2], state.map_origin[0], state.map_origin[1]].map(GroundWord::Num).to_vec();
    if !(b[0] <= b[2] && b[1] <= b[3]) {
        return out;
    }
    let west = ((b[0] - comp[0]) / TERRAIN_SIZE).floor();
    let east = ((b[2] - comp[0]) / TERRAIN_SIZE).floor();
    let south = ((b[1] - comp[2]) / TERRAIN_SIZE).floor();
    let north = ((b[3] - comp[2]) / TERRAIN_SIZE).floor();
    let mut k = south;
    while k <= north {
        let mut i = west;
        while i <= east {
            match built(comp[0] + (i + 0.5) * TERRAIN_SIZE, comp[2] + (k + 0.5) * TERRAIN_SIZE) {
                Some(p) => out.extend([p.id, p.tilemap, p.samples, p.stride, p.deep]),
                None => out.extend([
                    GroundWord::Null,
                    GroundWord::Undefined,
                    GroundWord::Undefined,
                    GroundWord::Undefined,
                    GroundWord::Undefined,
                ]),
            }
            i += 1.0;
        }
        k += 1.0;
    }
    out
}

/// terrainSampler.js's BASE_HEIGHT_SCALE and NOISE_MAP_SCALE (dfo-terrain keeps its own crate-private).
const BASE_HEIGHT_SCALE: f64 = 8.0;
const NOISE_MAP_SCALE: f64 = 4.0;

/// `dryPixel`'s answers, kept per pixel for one height map (the JS's WeakMap entry for it).
#[derive(Debug, Clone, Default)]
pub struct DryPixels {
    memo: HashMap<(i32, i32), bool>,
}

impl DryPixels {
    pub fn new() -> Self {
        Self::default()
    }

    /// `dryPixel(woods, px, py)`: whether no build of map pixel (px, py) can stand water a ship floats in - the kernel
    /// without its ground noise (a lower bound of every sample) over the ocean at every corner. Off the map: never.
    pub fn dry_pixel(&mut self, woods: Option<&impl HeightSource>, px: f64, py: f64) -> bool {
        let Some(woods) = woods else { return false };
        if !(px >= 0.0 && py >= 0.0 && px < 1000.0 && py < 500.0) {
            return false;
        }
        let key = (px as i32, py as i32);
        if let Some(d) = self.memo.get(&key) {
            return *d;
        }
        let k = Kernel::new(woods, key.0, key.1);
        let mut d = true;
        'all: for x in 0..HEIGHTMAP_DIMENSION {
            for y in 0..HEIGHTMAP_DIMENSION {
                let (fx, fy) = (x as f64, y as f64);
                let mut h = k.base(fx, fy) * BASE_HEIGHT_SCALE + k.noise(fx, fy) * NOISE_MAP_SCALE;
                if h < SCALED_OCEAN_ELEVATION {
                    h = SCALED_OCEAN_ELEVATION;
                }
                let sample = f64::from((h / MAX_TERRAIN_HEIGHT).clamp(0.0, 1.0) as f32);
                if f64::from((sample * MAX_TERRAIN_HEIGHT) as f32) <= SCALED_OCEAN_ELEVATION {
                    d = false;
                    break 'all;
                }
            }
        }
        self.memo.insert(key, d);
        d
    }

    /// `harbourKnown(built, state, woods, x, z)`: whether scene point (x, z) reads ground a sounding can trust - built
    /// there, or a pixel `dry_pixel` answers for.
    pub fn harbour_known(
        &mut self,
        built: &dyn Fn(f64, f64) -> bool,
        state: &WorldFrame,
        woods: Option<&impl HeightSource>,
        x: f64,
        z: f64,
    ) -> bool {
        if built(x, z) {
            return true;
        }
        let c = state.compensation;
        self.dry_pixel(
            woods,
            state.map_origin[0] + ((x - c[0]) / TERRAIN_SIZE).floor(),
            state.map_origin[1] - ((z - c[2]) / TERRAIN_SIZE).floor(),
        )
    }
}

/// A port's ground read over a scene box ([minX, minZ, maxX, maxZ]), `builtGround`'s answer as the host names it.
pub type GroundOver<'a> = &'a dyn Fn(&[f64; 4]) -> Vec<GroundWord>;

/// A port as the host hands it: its key, name, footprint in the scene, readiness at a reach (none: its own), its own
/// reach, its town's keep and its ground's reading over a box (`groundOver`).
pub struct Near<'a> {
    pub key: String,
    pub name: Option<String>,
    pub rect: Rect,
    pub ready: Option<&'a dyn Fn(Option<f64>) -> bool>,
    pub reach: Option<f64>,
    pub keep: Option<&'a dyn Fn(f64, f64) -> bool>,
    pub ground_over: Option<GroundOver<'a>>,
}

impl Near<'_> {
    fn ready(&self, reach: Option<f64>) -> bool {
        self.ready.is_none_or(|f| f(reach))
    }
}

/// What a near sounding read (`groundRead`): its box, reach, the town's footprint, the ground over the box, whether it
/// had a keep and the keep's answers in the order asked.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundRead {
    pub bbox: [f64; 4],
    pub reach: f64,
    pub rect: [f64; 4],
    pub ground: Vec<GroundWord>,
    pub keep: bool,
    pub asked: Option<Vec<(f64, f64, bool)>>,
}

/// One port's page: its harbour (none: no shore to berth at), when it was sounded, whether the ring was sounded, and
/// what its last near sounding read while it has no harbour.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub key: String,
    pub name: Option<String>,
    pub harbour: Option<Harbour>,
    pub at: f64,
    pub far: bool,
    pub read: Option<GroundRead>,
}

/// What the book sounds with: the host's water (`isWater`) and the ground's height over the sea's top (`ground`).
pub struct BookDeps<'a> {
    pub is_water: &'a dyn Fn(f64, f64, i64) -> bool,
    pub ground: Option<&'a dyn Fn(f64, f64) -> f64>,
}

fn widen_box(b: &mut [f64; 4], x: f64, z: f64) {
    if !(x.is_finite() && z.is_finite()) {
        return;
    }
    if x < b[0] {
        b[0] = x;
    }
    if z < b[1] {
        b[1] = z;
    }
    if x > b[2] {
        b[2] = x;
    }
    if z > b[3] {
        b[3] = z;
    }
}

fn ground_read(
    near: &Near,
    reach: f64,
    bbox: [f64; 4],
    keep: bool,
    asked: Option<Vec<(f64, f64, bool)>>,
) -> Option<GroundRead> {
    let over = near.ground_over?;
    if asked.as_ref().is_some_and(|a| a.len() > KEEP_ASKS) {
        return None;
    }
    let r = near.rect;
    Some(GroundRead { bbox, reach, rect: [r.min_x, r.min_z, r.max_x, r.max_z], ground: over(&bbox), keep, asked })
}

fn ground_held(read: Option<&GroundRead>, near: &Near, reach: f64) -> bool {
    let (Some(read), Some(over)) = (read, near.ground_over) else { return false };
    if read.reach != reach {
        return false;
    }
    let r = near.rect;
    if [r.min_x, r.min_z, r.max_x, r.max_z].iter().zip(read.rect).any(|(a, b)| !object_is(*a, b)) {
        return false;
    }
    if near.keep.is_some() != read.keep {
        return false;
    }
    if over(&read.bbox) != read.ground {
        return false;
    }
    if let (Some(asked), Some(keep)) = (&read.asked, near.keep) {
        if asked.iter().any(|&(x, z, a)| keep(x, z) != a) {
            return false;
        }
    }
    true
}

/// `createHarbourBook`'s book: its pages in the order first sounded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HarbourBook {
    pages: Vec<Page>,
}

impl HarbourBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// `step(clock)`: sound each port the host names near the player (`harbourNear`'s; empty: none). `clock` in seconds.
    pub fn step(&mut self, clock: f64, near: &[Near], deps: &BookDeps) {
        for one in near {
            self.step_one(one, clock, deps);
        }
    }

    fn sound(
        near: &Near,
        deps: &BookDeps,
        own: f64,
        reach: f64,
        square: bool,
        read: &mut Option<Option<GroundRead>>,
    ) -> Option<Harbour> {
        let near_box = reach == own && !square;
        let bbox = RefCell::new([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
        let asked: RefCell<Option<Vec<(f64, f64, bool)>>> =
            RefCell::new(if near_box && near.keep.is_some() { Some(Vec::new()) } else { None });
        let is_water = |x: f64, z: f64, h: i64| {
            if near_box {
                widen_box(&mut bbox.borrow_mut(), x, z);
            }
            (deps.is_water)(x, z, h)
        };
        let keep_asked = |x: f64, z: f64| {
            let a = (near.keep.unwrap())(x, z);
            if let Some(v) = asked.borrow_mut().as_mut() {
                if v.len() <= KEEP_ASKS {
                    v.push((x, z, a));
                }
            }
            a
        };
        let ground = |x: f64, z: f64| {
            if near_box {
                widen_box(&mut bbox.borrow_mut(), x, z);
            }
            (deps.ground.unwrap())(x, z)
        };
        let mut ask = HarbourAsk::new(near.rect, &is_water);
        ask.reach = reach;
        ask.square = square;
        ask.keep = if asked.borrow().is_some() { Some(&keep_asked) } else { near.keep };
        ask.ground = if deps.ground.is_some() { Some(&ground) } else { None };
        let harbour = find_harbour(&ask);
        if near_box {
            *read = Some(ground_read(near, own, *bbox.borrow(), near.keep.is_some(), asked.borrow_mut().take()));
        }
        harbour
    }

    fn step_one(&mut self, near: &Near, clock: f64, deps: &BookDeps) {
        let own = near.reach.unwrap_or(HARBOUR_REACH);
        let mut read: Option<Option<GroundRead>> = None;
        match self.pages.iter().position(|p| p.key == near.key) {
            None => {
                if near.ready(None) {
                    let harbour = Self::sound(near, deps, own, own, false, &mut read);
                    self.pages.push(Page {
                        key: near.key.clone(),
                        name: near.name.clone(),
                        harbour,
                        at: clock,
                        far: false,
                        read: None,
                    });
                }
            }
            Some(i) => {
                let h = &mut self.pages[i];
                if h.harbour.is_none() && clock - h.at >= HARBOUR_RETRY_S && near.ready(None) {
                    if !ground_held(h.read.as_ref(), near, own) {
                        h.harbour = Self::sound(near, deps, own, own, false, &mut read);
                    }
                    h.at = clock;
                }
            }
        }
        let Some(e) = self.pages.iter_mut().find(|p| p.key == near.key) else { return };
        let far = if own == HARBOUR_REACH { port_ring_reach(&near.rect) } else { 0.0 };
        if let Some(r) = read {
            e.read = r;
        }
        if e.harbour.is_none() && !e.far && far > own && near.ready(Some(far)) {
            let mut none = None;
            e.harbour = Self::sound(near, deps, own, far, false, &mut none)
                .or_else(|| Self::sound(near, deps, own, far, true, &mut none));
            e.far = true;
        }
        if e.harbour.is_some() {
            e.read = None;
        }
    }

    /// `offsetAll(o)`: every harbour moved with the floating origin.
    pub fn offset_all(&mut self, o: [f64; 3]) {
        for p in &mut self.pages {
            offset_harbour(p.harbour.as_mut(), o);
        }
    }

    /// `clear()`: every harbour forgotten.
    pub fn clear(&mut self) {
        self.pages.clear();
    }

    /// `list()`: the harbours with berths, for the quays.
    pub fn list(&self) -> Vec<(&str, Option<&str>, &Harbour)> {
        self.pages
            .iter()
            .filter_map(|p| match &p.harbour {
                Some(h) if !h.berths.is_empty() => Some((p.key.as_str(), p.name.as_deref(), h)),
                _ => None,
            })
            .collect()
    }

    /// `get(key)`: a port's page.
    pub fn get(&self, key: &str) -> Option<&Page> {
        self.pages.iter().find(|p| p.key == key)
    }

    /// `values()`: every page, in the order first sounded.
    pub fn values(&self) -> impl Iterator<Item = &Page> {
        self.pages.iter()
    }
}
