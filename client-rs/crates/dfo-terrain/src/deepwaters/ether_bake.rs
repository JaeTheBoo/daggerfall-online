//! Port of src/world/etherWatersBake.js: the Deep Waters bake of the Eltheric Ocean's box, by the Bay's own law over its
//! own frame - each pixel's class asked when first read and kept, the flood an isle's cell at a time from the cell's
//! border (every cell's outer ring is open sea), the per-pixel planes as the Bay's, kept bounded about the last pixel
//! asked. An isle's place blends its pixel as a location does: its template's rect, or the rect cut under the isle's
//! own outline drawn off its template's basis. [`DeepWatersBakes`] answers each query by the bake whose frame holds
//! its pixel.
//!
//! Departures: the continent's bake (src/world/tamrielWatersBake.js) is not ported, so [`DeepWatersBakes`] holds the
//! Bay's and the Eltheric's only; the blend takes the isle's rect (the Bay bake's own departure: no outline); the
//! per-pixel code is the Bay bake's ([`super::bake`]) over a frame, because that one is held to the Bay's map.

use std::cell::RefCell;
use std::collections::HashMap;

use super::bake::{
    baked_south_fraction, classify_pixel, coarse_candidate_bits, distance_bytes, fine_mask_bits, flood,
    full_water_bits, DeepWatersBake, WaterSampler, BAKE_DISTANCE_SCALE_METERS, BAKE_SUB, BAKE_SUB_FINE, MAP_H, MAP_W,
    PIXEL_LAND, PIXEL_MIXED, PIXEL_SEA,
};
use crate::continent::{large_window_of, small_window_of};
use crate::ether::{
    ether_hash, ether_height_byte, ether_large_map, in_ether_law, isle_at, Isle, Kind, CELLS_W, CELL_PX, HAVEN_CELL,
    X0, X1, Y0, Y1,
};
use crate::location::LocationRect;
use crate::seafloor::{clamp01, f32r, round_to_int};
use crate::tiles::WORLD_MAP_TILE_DIM;
use crate::town::town_shape_field;
use crate::HeightSource;

/// A bake's frame: the pixels it answers, its cells counted from (x0, y0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
}

impl Frame {
    pub fn holds(&self, px: i32, py: i32) -> bool {
        px >= self.x0 && py >= self.y0 && px < self.x0 + self.w && py < self.y0 + self.h
    }
}

/// BAY_FRAME: WOODS.WLD's own map.
// BAY-OWN: the mod's bake is the Bay's own 1000 x 500 grid
pub const BAY_FRAME: Frame = Frame { x0: 0, y0: 0, w: MAP_W, h: MAP_H };
/// ETHER_FRAME: the Eltheric Ocean's box.
pub const ETHER_FRAME: Frame = Frame { x0: X0, y0: Y0, w: X1 - X0, h: Y1 - Y0 };
/// An exported row's frame name.
pub const ETHER_ROW: &str = "ether";
/// Past this many planes in a cache, those farther than PLANE_KEEP_RADIUS from the last pixel asked are let go.
pub const PLANE_KEEP_MAX: usize = 4096;
pub const PLANE_KEEP_RADIUS: i32 = 12;

const ALL8: [u8; 8] = [0xff; 8];
const NONE8: [u8; 8] = [0; 8];

/// The Eltheric's own ground with nothing under it: the sea's law's bytes in its box, open sea past it. The bake
/// never reads past its frame's margin, so it needs no ground under the sea.
pub struct EtherSeaGround;

impl HeightSource for EtherSeaGround {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        small_window_of(|x, y| if in_ether_law(x, y) { ether_height_byte(x, y) } else { 0 }, x, y, dim)
    }
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        large_window_of(|x, y| if in_ether_law(x, y) { ether_large_map(x, y) } else { [[0; 5]; 5] }, x, y, dim)
    }
    fn height(&self, x: i32, y: i32) -> u8 {
        if in_ether_law(x, y) {
            ether_height_byte(x, y)
        } else {
            0
        }
    }
}

/// A template's outline basis (terrainTiles.js locationOutlineBasis): its padded footprint, stamp and crops' tiles.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Basis {
    pub pw: usize,
    pub ph: usize,
    pub walled: bool,
    pub x0: i32,
    pub y0: i32,
    pub clear: i32,
    pub padded: Vec<u8>,
    pub stamp: Vec<u8>,
    pub fields: Option<Vec<u8>>,
}

/// A basis packed a tile a bit (etherPlaceRects' `bases`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct PackedBasis {
    pub pw: usize,
    pub ph: usize,
    pub walled: bool,
    pub x0: i32,
    pub y0: i32,
    pub clear: i32,
    pub bits: Vec<u8>,
    pub stamp: Vec<u8>,
    pub fields: Option<Vec<u8>>,
}

fn pack(a: &[u8]) -> Vec<u8> {
    let mut bits = vec![0u8; a.len().div_ceil(8)];
    for (i, &v) in a.iter().enumerate() {
        if v != 0 {
            bits[i >> 3] |= 1 << (i & 7);
        }
    }
    bits
}
fn unpack(bits: &[u8], n: usize) -> Vec<u8> {
    (0..n).map(|i| (bits[i >> 3] >> (i & 7)) & 1).collect()
}

/// rectOf's answer for a template: SetLocationTiles' rect and its outline's basis, if it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateRect {
    pub rect: LocationRect,
    pub basis: Option<Basis>,
}

/// etherPlaceRects: each template list's [xMin, xMax, yMin, yMax, basis index or -1], and each distinct basis once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EtherPlaceRects {
    pub towns: Vec<[i32; 5]>,
    pub havens: Vec<[i32; 5]>,
    pub ruins: Vec<[i32; 5]>,
    pub bases: Vec<PackedBasis>,
}

/// etherPlaceRects over the templates (towns, havens, ruins). `basis_of` answers a template's basis alone where the
/// host can (its rect is then never read); `rect_of` its rect and basis else.
pub fn ether_place_rects<T>(
    towns: &[T],
    havens: &[T],
    ruins: &[T],
    rect_of: impl Fn(&T) -> TemplateRect,
    basis_of: impl Fn(&T) -> Option<Basis>,
) -> EtherPlaceRects {
    let mut out = EtherPlaceRects::default();
    let mut seen: HashMap<PackedBasis, usize> = HashMap::new();
    let mut index = |b: Option<Basis>, bases: &mut Vec<PackedBasis>| -> i32 {
        let Some(b) = b else { return -1 };
        let p = PackedBasis {
            pw: b.pw,
            ph: b.ph,
            walled: b.walled,
            x0: b.x0,
            y0: b.y0,
            clear: b.clear,
            bits: pack(&b.padded),
            stamp: pack(&b.stamp),
            fields: b.fields.as_deref().map(pack),
        };
        *seen.entry(p.clone()).or_insert_with(|| {
            bases.push(p);
            bases.len() - 1
        }) as i32
    };
    let mut rows = |list: &[T], bases: &mut Vec<PackedBasis>| -> Vec<[i32; 5]> {
        list.iter()
            .map(|t| {
                if let Some(b) = basis_of(t) {
                    return [0, 0, 0, 0, index(Some(b), bases)];
                }
                let r = rect_of(t);
                [r.rect.x_min, r.rect.x_max, r.rect.y_min, r.rect.y_max, index(r.basis, bases)]
            })
            .collect()
    };
    out.towns = rows(towns, &mut out.bases);
    out.havens = rows(havens, &mut out.bases);
    out.ruins = rows(ruins, &mut out.bases);
    out
}

/// An isle's cell.
fn cell_of(px: i32, py: i32) -> (i32, i32) {
    ((px - X0).div_euclid(CELL_PX), (py - Y0).div_euclid(CELL_PX))
}

/// src/world/etherPlaces.js etherPlaceId: an isle's place's map id.
pub fn ether_place_id(cx: i32, cy: i32) -> u32 {
    (0xe7u32 << 20) | (500000 + cy * CELLS_W + cx) as u32
}

/// src/world/etherPlaces.js etherTemplateOf: the template row an isle's place clones, by its own hash.
pub fn ether_template_of<'r>(rects: &'r EtherPlaceRects, isle: &Isle) -> Option<&'r [i32; 5]> {
    let (cx, cy) = cell_of(isle.px, isle.py);
    let list = match isle.kind {
        Kind::Ruin => &rects.ruins,
        Kind::Port if (cx, cy) == HAVEN_CELL && !rects.havens.is_empty() => &rects.havens,
        Kind::Port => &rects.towns,
        _ => return None,
    };
    if list.is_empty() {
        return None;
    }
    let seed = ether_hash(&[cx, cy, 1]);
    list.get(ether_hash(&[seed as i32, 11]) as usize % list.len())
}

/// terrainTiles.js outlineOfBasis: the outline a basis stands under a map id, in the pixel's tiles (x + y * 128).
pub fn outline_of_basis(b: &Basis, seed: u32) -> Vec<u8> {
    // shortcut: a walled basis stands on its footprint, not its wall's round (townRound and the round's core are not
    // ported); upgrade when a walled template stands on an isle.
    let occ: Vec<u8> = match &b.fields {
        Some(f) => b.padded.iter().zip(f).map(|(v, f)| v | f).collect(),
        None => b.padded.clone(),
    };
    let field = town_shape_field(&occ, b.pw, b.ph, seed);
    let d = WORLD_MAP_TILE_DIM as i32;
    let mut out = vec![0u8; (d * d) as usize];
    for y in 0..b.ph {
        for x in 0..b.pw {
            let (px, py) = (b.x0 + x as i32, b.y0 + y as i32);
            if (0..d).contains(&px) && (0..d).contains(&py) {
                out[(px + py * d) as usize] = field[y * b.pw + x];
            }
        }
    }
    out
}

/// terrainTiles.js rectOfBasis: the stamped tiles' bounds under the outline, the clearance past them. None where no
/// stamped tile stands under it (the JS's rect of infinities, which blends nothing).
pub fn rect_of_basis(b: &Basis, shape: &[u8]) -> Option<LocationRect> {
    let d = WORLD_MAP_TILE_DIM as i32;
    let (mut x_min, mut y_min, mut x_max, mut y_max, mut any) = (i32::MAX, i32::MAX, 0, 0, false);
    for y in 0..b.ph {
        for x in 0..b.pw {
            let (px, py) = (b.x0 + x as i32, b.y0 + y as i32);
            if b.stamp[y * b.pw + x] == 0 || !(0..d).contains(&px) || !(0..d).contains(&py) {
                continue;
            }
            if shape[(px + py * d) as usize] == 0 {
                continue;
            }
            any = true;
            (x_min, x_max, y_min, y_max) = (x_min.min(px), x_max.max(px), y_min.min(py), y_max.max(py));
        }
    }
    any.then(|| LocationRect {
        x_min: x_min - b.clear,
        x_max: x_max + b.clear,
        y_min: y_min - b.clear,
        y_max: y_max + b.clear,
    })
}

/// etherRectAt: the rect a pixel's place blends - an isle's centre pixel whose kind stands a place.
pub fn ether_rect_at(rects: Option<EtherPlaceRects>) -> impl Fn(i32, i32) -> Option<LocationRect> {
    move |px, py| {
        let rects = rects.as_ref()?;
        let isle = isle_at(px, py).filter(|i| i.px == px && i.py == py)?;
        let r = ether_template_of(rects, &isle)?;
        match usize::try_from(r[4]).ok().and_then(|k| rects.bases.get(k)) {
            Some(p) => {
                let n = p.pw * p.ph;
                let b = Basis {
                    pw: p.pw,
                    ph: p.ph,
                    walled: p.walled,
                    x0: p.x0,
                    y0: p.y0,
                    clear: p.clear,
                    padded: unpack(&p.bits, n),
                    stamp: unpack(&p.stamp, n),
                    fields: p.fields.as_deref().map(|f| unpack(f, n)),
                };
                let (cx, cy) = cell_of(isle.px, isle.py);
                rect_of_basis(&b, &outline_of_basis(&b, ether_place_id(cx, cy)))
            }
            None => Some(LocationRect { x_min: r[0], x_max: r[1], y_min: r[2], y_max: r[3] }),
        }
    }
}

/// An exported row: a pixel's planes (by its slot in the frame), its sea bits and class.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaneRow {
    pub i: usize,
    pub fine: Option<Vec<u8>>,
    pub dist: Option<[u8; 64]>,
    pub edge: Option<[u8; 64]>,
    pub sea: Option<[u8; 8]>,
    pub cls: Option<u8>,
}

#[derive(Clone, Copy)]
enum Plane {
    Dist,
    Edge,
}

#[derive(Default)]
struct Caches {
    fine: HashMap<usize, Vec<u8>>,
    full: HashMap<usize, [u8; 8]>,
    dist: HashMap<usize, [u8; 64]>,
    edge: HashMap<usize, [u8; 64]>,
    sea: HashMap<usize, [u8; 8]>,
    cls: HashMap<usize, u8>,
}

/// EtherWatersBake: DeepWatersBake's queries over the Eltheric's box, its classes, flood and planes built as asked.
pub struct EtherWatersBake<'a, G: HeightSource> {
    woods: &'a G,
    rect_at: Box<dyn Fn(i32, i32) -> Option<LocationRect> + 'a>,
    c: RefCell<Caches>,
}

const F: Frame = ETHER_FRAME;
const WIDTH_CELLS: usize = F.w as usize * BAKE_SUB;
const HEIGHT_CELLS: usize = F.h as usize * BAKE_SUB;
const WIDTH_CELLS_FINE: usize = F.w as usize * BAKE_SUB_FINE;
const HEIGHT_CELLS_FINE: usize = F.h as usize * BAKE_SUB_FINE;

fn clamp_cell(v: f64, hi: usize) -> usize {
    if v < 0.0 {
        0
    } else if v > hi as f64 {
        hi
    } else {
        v as usize
    }
}

impl<'a, G: HeightSource> EtherWatersBake<'a, G> {
    /// `woods` the composed ground (src/world/ethericSea.js etherWoods); `rects` etherPlaceRects', None for none known.
    pub fn new(woods: &'a G, rects: Option<EtherPlaceRects>) -> Self {
        EtherWatersBake { woods, rect_at: Box::new(ether_rect_at(rects)), c: RefCell::default() }
    }

    pub fn frame(&self) -> Frame {
        F
    }
    pub fn in_frame(&self, px: i32, py: i32) -> bool {
        F.holds(px, py)
    }
    fn index(px: i32, py: i32) -> usize {
        ((py - F.y0) as i64 * F.w as i64 + (px - F.x0) as i64) as usize
    }
    fn class(&self, i: usize, px: i32, py: i32) -> u8 {
        if let Some(&c) = self.c.borrow().cls.get(&i) {
            return c;
        }
        let c = classify_pixel(self.woods, px, py);
        self.c.borrow_mut().cls.insert(i, c);
        c
    }

    /// holdsSea: whether the sea bits the dry check reads (the pixel's and its cardinal neighbours' in the box) are
    /// held without a flood.
    pub fn holds_sea(&self, px: i32, py: i32) -> bool {
        let c = self.c.borrow();
        [(px, py), (px - 1, py), (px + 1, py), (px, py - 1), (px, py + 1)]
            .iter()
            .all(|&(x, y)| !F.holds(x, y) || c.sea.contains_key(&Self::index(x, y)))
    }

    /// seaBits: the pixel's cell's flood's bits, None outside the box.
    pub fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if !F.holds(px, py) {
            return None;
        }
        let i = Self::index(px, py);
        if let Some(&b) = self.c.borrow().sea.get(&i) {
            return Some(b);
        }
        Some(self.flood_cell(px, py, i))
    }

    /// The flood of the cell holding (px, py) from its border, every pixel of it kept; (px, py)'s answered.
    fn flood_cell(&self, px: i32, py: i32, want: usize) -> [u8; 8] {
        let (cx, cy) = cell_of(px, py);
        let (x0, y0) = (X0 + cx * CELL_PX, Y0 + cy * CELL_PX);
        let (w, h) = (CELL_PX.min(X1 - x0), CELL_PX.min(Y1 - y0));
        let g = flood(
            w as usize,
            h as usize,
            |x, y| self.class(Self::index(x0 + x, y0 + y), x0 + x, y0 + y),
            |x, y| {
                let rect = (self.rect_at)(x0 + x, y0 + y);
                coarse_candidate_bits(&WaterSampler::new(self.woods, x0 + x, y0 + y, rect.as_ref()))
            },
        );
        let partial: HashMap<i32, [u8; 8]> = g
            .partial_index
            .iter()
            .enumerate()
            .map(|(k, &i)| (i, g.partial_bits[k * 8..k * 8 + 8].try_into().unwrap()))
            .collect();
        let mut out = NONE8;
        let mut c = self.c.borrow_mut();
        for k in 0..(w * h) as usize {
            let i = Self::index(x0 + k as i32 % w, y0 + k as i32 / w);
            let bits = match g.state[k] {
                1 => ALL8,
                2 => partial[&(k as i32)],
                _ => NONE8,
            };
            c.sea.insert(i, bits);
            if i == want {
                out = bits;
            }
        }
        out
    }

    /// fineBits: a pixel's 512-byte fine mask, built on first ask.
    pub fn fine_bits(&self, px: i32, py: i32) -> Vec<u8> {
        let i = Self::index(px, py);
        match self.class(i, px, py) {
            PIXEL_SEA => return vec![0xff; 512],
            PIXEL_LAND => return vec![0; 512],
            _ => {}
        }
        if let Some(f) = self.c.borrow().fine.get(&i) {
            return f.clone();
        }
        let f = fine_mask_bits(&WaterSampler::new(self.woods, px, py, (self.rect_at)(px, py).as_ref()));
        self.c.borrow_mut().fine.insert(i, f.clone());
        f
    }

    /// fullBits: the all-fine-water bits of a pixel, None outside the box.
    pub fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if !F.holds(px, py) {
            return None;
        }
        let i = Self::index(px, py);
        if let Some(&b) = self.c.borrow().full.get(&i) {
            return Some(b);
        }
        let b = match self.class(i, px, py) {
            PIXEL_SEA => ALL8,
            PIXEL_LAND => NONE8,
            _ => full_water_bits(&self.fine_bits(px, py)),
        };
        self.c.borrow_mut().full.insert(i, b);
        Some(b)
    }

    fn plane(&self, plane: Plane, px: i32, py: i32) -> [u8; 64] {
        let i = Self::index(px, py);
        let held = {
            let c = self.c.borrow();
            match plane {
                Plane::Dist => c.dist.get(&i).copied(),
                Plane::Edge => c.edge.get(&i).copied(),
            }
        };
        if let Some(b) = held {
            return b;
        }
        let b = match plane {
            Plane::Dist => distance_bytes(px, py, |x, y| self.sea_bits(x, y)),
            Plane::Edge => distance_bytes(px, py, |x, y| self.full_bits(x, y)),
        };
        let mut c = self.c.borrow_mut();
        match plane {
            Plane::Dist => c.dist.insert(i, b),
            Plane::Edge => c.edge.insert(i, b),
        };
        b
    }
    pub fn dist_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Dist, px, py)
    }
    pub fn edge_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Edge, px, py)
    }

    /// prepare: every plane a query about (px, py) reads, and the sea bits of its 3 x 3.
    pub fn prepare(&self, px: i32, py: i32) {
        self.keep(px, py);
        for (x, y) in Self::around(px, py) {
            self.plane(Plane::Dist, x, y);
            self.plane(Plane::Edge, x, y);
            self.fine_bits(x, y);
        }
        for (x, y) in Self::around(px, py) {
            self.sea_bits(x, y);
        }
    }

    fn around(px: i32, py: i32) -> impl Iterator<Item = (i32, i32)> {
        (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (px + dx, py + dy))).filter(|&(x, y)| F.holds(x, y))
    }

    /// exportPlanes: the planes prepare warmed, with each pixel's sea bits and class.
    pub fn export_planes(&self, px: i32, py: i32) -> Vec<PlaneRow> {
        Self::around(px, py)
            .map(|(x, y)| {
                let i = Self::index(x, y);
                let cls = self.class(i, x, y);
                let c = self.c.borrow();
                PlaneRow {
                    i,
                    fine: if cls == PIXEL_MIXED { c.fine.get(&i).cloned() } else { None },
                    dist: c.dist.get(&i).copied(),
                    edge: c.edge.get(&i).copied(),
                    sea: c.sea.get(&i).copied(),
                    cls: Some(cls),
                }
            })
            .collect()
    }

    /// adoptPlanes: another thread's rows into the caches (what is here stays), kept bounded about the last row.
    pub fn adopt_planes(&self, rows: &[PlaneRow]) {
        let n = F.w as usize * F.h as usize;
        let mut last = None;
        {
            let mut c = self.c.borrow_mut();
            for r in rows.iter().filter(|r| r.i < n) {
                if let Some(s) = r.sea {
                    c.sea.entry(r.i).or_insert(s);
                }
                if let Some(k) = r.cls.filter(|k| [PIXEL_LAND, PIXEL_SEA, PIXEL_MIXED].contains(k)) {
                    c.cls.entry(r.i).or_insert(k);
                }
                if let Some(f) = r.fine.as_ref().filter(|f| f.len() == 512) {
                    c.fine.entry(r.i).or_insert_with(|| f.clone());
                }
                if let Some(d) = r.dist {
                    c.dist.entry(r.i).or_insert(d);
                }
                if let Some(e) = r.edge {
                    c.edge.entry(r.i).or_insert(e);
                }
                last = Some(r.i);
            }
        }
        if let Some(i) = last {
            self.keep((i % F.w as usize) as i32 + F.x0, (i / F.w as usize) as i32 + F.y0);
        }
    }

    fn keep(&self, px: i32, py: i32) {
        let big = {
            let c = self.c.borrow();
            [c.fine.len(), c.full.len(), c.dist.len(), c.edge.len(), c.sea.len(), c.cls.len()]
                .iter()
                .any(|&n| n > PLANE_KEEP_MAX)
        };
        if big {
            self.evict_outside(px, py, PLANE_KEEP_RADIUS);
        }
    }

    /// evictOutside: the planes of pixels farther than `radius` (Chebyshev) from (px, py) let go.
    pub fn evict_outside(&self, px: i32, py: i32, radius: i32) {
        let w = F.w as usize;
        let near = |i: &usize| {
            let (x, y) = ((i % w) as i32 + F.x0, (i / w) as i32 + F.y0);
            (x - px).abs().max((y - py).abs()) <= radius
        };
        let mut c = self.c.borrow_mut();
        c.fine.retain(|i, _| near(i));
        c.full.retain(|i, _| near(i));
        c.dist.retain(|i, _| near(i));
        c.edge.retain(|i, _| near(i));
        c.sea.retain(|i, _| near(i));
        c.cls.retain(|i, _| near(i));
    }

    fn cells(px: i32, py: i32, frac_x: f64, frac_z: f64, sub: f64) -> (f64, f64) {
        let num = f32r(f32r(f32r((px - F.x0) as f64 * sub) + f32r(clamp01(f32r(frac_x)) * sub)) - 0.5);
        let num2 = f32r(f32r(f32r((py - F.y0) as f64 * sub) + f32r(baked_south_fraction(frac_z) * sub)) - 0.5);
        (num, num2)
    }

    fn byte(&self, plane: Plane, x: usize, y: usize) -> u8 {
        self.plane(plane, (x >> 3) as i32 + F.x0, (y >> 3) as i32 + F.y0)[(y & 7) * 8 + (x & 7)]
    }

    fn bilinear(&self, plane: Plane, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let num3 = clamp_cell(num.floor(), WIDTH_CELLS - 1);
        let num4 = clamp_cell(num2.floor(), HEIGHT_CELLS - 1);
        let num5 = (num3 + 1).min(WIDTH_CELLS - 1);
        let num6 = (num4 + 1).min(HEIGHT_CELLS - 1);
        let num7 = clamp01(f32r(num - num3 as f64));
        let num8 = clamp01(f32r(num2 - num4 as f64));
        let s = BAKE_DISTANCE_SCALE_METERS;
        let num9 = f32r(self.byte(plane, num3, num4) as f64 * s);
        let num10 = f32r(self.byte(plane, num5, num4) as f64 * s);
        let num11 = f32r(self.byte(plane, num3, num6) as f64 * s);
        let num12 = f32r(self.byte(plane, num5, num6) as f64 * s);
        let num13 = f32r(num9 + f32r(f32r(num10 - num9) * num7));
        let num14 = f32r(num11 + f32r(f32r(num12 - num11) * num7));
        f32r(num13 + f32r(f32r(num14 - num13) * num8))
    }

    pub fn sample_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Dist, px, py, frac_x, frac_z)
    }
    /// SampleEdgeDistanceMeters; SampleLocalEdgeDistanceMeters reads the same plane.
    pub fn sample_edge_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Edge, px, py, frac_x, frac_z)
    }

    pub fn is_water_at(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let x = clamp_cell(round_to_int(num), WIDTH_CELLS - 1);
        let y = clamp_cell(round_to_int(num2), HEIGHT_CELLS - 1);
        self.sea_bits((x >> 3) as i32 + F.x0, (y >> 3) as i32 + F.y0).is_some_and(|b| (b[y & 7] >> (x & 7)) & 1 == 1)
    }

    pub fn is_carved_water(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (num, num2) = Self::cells(px, py, frac_x, frac_z, BAKE_SUB_FINE as f64);
        let fx = clamp_cell(round_to_int(num), WIDTH_CELLS_FINE - 1);
        let fy = clamp_cell(round_to_int(num2), HEIGHT_CELLS_FINE - 1);
        let f = self.fine_bits((fx >> 6) as i32 + F.x0, (fy >> 6) as i32 + F.y0);
        let (r, c) = (fy & 63, fx & 63);
        (f[r * 8 + (c >> 3)] >> (c & 7)) & 1 == 1
    }

    pub fn map_pixel_has_fine_water_cells(&self, px: i32, py: i32) -> bool {
        F.holds(px, py) && self.fine_bits(px, py).iter().any(|&b| b != 0)
    }
    pub fn map_pixel_has_water_cells(&self, px: i32, py: i32) -> bool {
        self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0))
    }
    pub fn map_pixel_has_land_cells(&self, px: i32, py: i32) -> bool {
        self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0xff))
    }
    pub fn map_pixel_or_cardinal_neighbor_has_water_cells(&self, px: i32, py: i32) -> bool {
        [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .any(|&(dx, dy)| self.map_pixel_has_water_cells(px + dx, py + dy))
    }
}

/// waterFrameOf: a pixel's frame - the Eltheric's in its box (with it standing), the Bay's else.
pub fn water_frame_of(px: i32, py: i32, ether: bool) -> Frame {
    if ether && ETHER_FRAME.holds(px, py) {
        ETHER_FRAME
    } else {
        BAY_FRAME
    }
}

/// DeepWatersBakes: the Bay's bake and, with the Eltheric standing, its own beside it; each query answered by the
/// bake whose frame holds its pixel.
pub struct DeepWatersBakes<'a, G: HeightSource, E: HeightSource> {
    pub bay: &'a DeepWatersBake<'a, G>,
    pub ether: Option<EtherWatersBake<'a, E>>,
}

macro_rules! route {
    ($name:ident ($($a:ident: $t:ty),*) -> $r:ty) => {
        pub fn $name(&self, px: i32, py: i32 $(, $a: $t)*) -> $r {
            match self.ether_of(px, py) {
                Some(e) => e.$name(px, py $(, $a)*),
                None => self.bay.$name(px, py $(, $a)*),
            }
        }
    };
}

impl<'a, G: HeightSource, E: HeightSource> DeepWatersBakes<'a, G, E> {
    fn ether_of(&self, px: i32, py: i32) -> Option<&EtherWatersBake<'a, E>> {
        self.ether.as_ref().filter(|_| ETHER_FRAME.holds(px, py))
    }
    pub fn frame_of(&self, px: i32, py: i32) -> Frame {
        water_frame_of(px, py, self.ether.is_some())
    }
    pub fn holds_sea(&self, px: i32, py: i32) -> bool {
        self.ether_of(px, py).is_none_or(|e| e.holds_sea(px, py))
    }
    route!(sample_distance_meters(fx: f64, fz: f64) -> f64);
    route!(sample_edge_distance_meters(fx: f64, fz: f64) -> f64);
    route!(is_water_at(fx: f64, fz: f64) -> bool);
    route!(is_carved_water(fx: f64, fz: f64) -> bool);
    route!(map_pixel_has_fine_water_cells() -> bool);
    route!(map_pixel_has_water_cells() -> bool);
    route!(map_pixel_has_land_cells() -> bool);
    route!(map_pixel_or_cardinal_neighbor_has_water_cells() -> bool);
    /// SampleLocalEdgeDistanceMeters: the edge plane.
    pub fn sample_local_edge_distance_meters(&self, px: i32, py: i32, fx: f64, fz: f64) -> f64 {
        self.sample_edge_distance_meters(px, py, fx, fz)
    }
    /// prepare: the Eltheric's planes and floods, or the Bay's planes about (px, py).
    pub fn prepare(&self, px: i32, py: i32) {
        if let Some(e) = self.ether_of(px, py) {
            return e.prepare(px, py);
        }
        for (x, y) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (px + dx, py + dy))) {
            if BAY_FRAME.holds(x, y) {
                self.bay.dist_bytes(x, y);
                self.bay.edge_bytes(x, y);
                self.bay.fine_bits(x, y);
            }
        }
    }
    pub fn evict_outside(&self, px: i32, py: i32, radius: i32) {
        self.bay.evict_outside(px, py, radius);
        if let Some(e) = &self.ether {
            e.evict_outside(px, py, radius);
        }
    }
}

/// worldBakes: the Bay's bake, with the Eltheric's beside it when it stands (`ether`: its rects, None inside for none
/// known).
pub fn world_bakes<'a, G: HeightSource, E: HeightSource>(
    bay: &'a DeepWatersBake<'a, G>,
    woods: &'a E,
    ether: Option<Option<EtherPlaceRects>>,
) -> DeepWatersBakes<'a, G, E> {
    DeepWatersBakes { bay, ether: ether.map(|rects| EtherWatersBake::new(woods, rects)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_pack_and_frames_route() {
        let a = [1, 0, 0, 1, 1, 0, 0, 0, 1];
        assert_eq!(pack(&a), vec![0b11001, 1]);
        assert_eq!(unpack(&pack(&a), 9), a);
        assert_eq!(water_frame_of(100, -5000, true), ETHER_FRAME);
        assert_eq!(water_frame_of(100, -5000, false), BAY_FRAME);
        assert_eq!(water_frame_of(10, 10, true), BAY_FRAME);
    }

    #[test]
    fn a_basis_rect_is_its_stamp_under_its_outline() {
        let b = Basis {
            pw: 4,
            ph: 3,
            x0: 60,
            y0: 60,
            clear: 2,
            padded: vec![0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
            stamp: vec![0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0],
            ..Default::default()
        };
        let shape = outline_of_basis(&b, 7);
        let r = rect_of_basis(&b, &shape).unwrap();
        assert_eq!((r.x_min, r.x_max, r.y_min, r.y_max), (59, 64, 58, 63));
        assert!(rect_of_basis(&b, &vec![0; 128 * 128]).is_none());
    }
}
