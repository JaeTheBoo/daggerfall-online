//! Port of src/world/tamrielWatersBake.js: the Deep Waters bake of the continent's frame past the Bay, carved by the
//! Bay's own law (TAMRIEL-DEEP). The planes are the Bay bake's, built from the same composed ground; only the open sea
//! is found differently. The flood runs a cell at a time ([`TAMRIEL_CELL_PX`] square with [`TAMRIEL_APRON_PX`] round
//! it), seeded from every pixel of it that is the trace's open sea ([`picture_open_sea_at`]) and that the bound calls all
//! sea, and on the Bay's own pixels from the Bay bake's fully reached ones. A lake the picture draws is never seeded.
//! The Imperial City's span (RUMARE-WATER) is read off the plan's law ([`rumare_water_sampler`], [`rumare_class`]).
//!
//! The worker's rows ([`TamrielWatersBake::export_planes`], [`TamrielWatersBake::adopt_planes`]) carry each pixel's sea
//! bits and class too, so a thread that adopts them floods nothing the worker flooded.

use std::cell::RefCell;
use std::collections::HashMap;

use super::bake::{
    baked_south_fraction, classify_pixel, coarse_candidate_bits, distance_bytes, fine_mask_bits, flood_seeded,
    full_water_bits, DeepWatersBake, WaterSampler, BAKE_DISTANCE_SCALE_METERS, BAKE_SUB, BAKE_SUB_FINE, PIXEL_LAND,
    PIXEL_MIXED, PIXEL_SEA,
};
use super::rumare::Rumare;
use crate::sampler::HEIGHTMAP_DIMENSION;
use crate::seafloor::{clamp01, f32r, round_to_int};
use crate::tamriel_land::{picture_lakes, Fit, Trace, PICTURE_H, PICTURE_W};
use crate::{in_bay, HeightSource};

/// TAMRIEL_ROW: an exported row's frame.
pub const TAMRIEL_ROW: &str = "tamriel";
/// The flood's cell (Bay pixels a side) and the apron round it the flood also walks.
pub const TAMRIEL_CELL_PX: i32 = 32;
pub const TAMRIEL_APRON_PX: i32 = 16;
/// src/world/capitalPlans.js CAPITAL_RIM_TILES: a capital's rim in tiles.
pub const CAPITAL_RIM_TILES: i32 = 11;
/// PLANE_KEEP_MAX and PLANE_KEEP_RADIUS: past this many planes in any one cache, those farther than the radius from the
/// pixel asked are let go.
pub const PLANE_KEEP_MAX: usize = 4096;
pub const PLANE_KEEP_RADIUS: i32 = 12;

const ALL8: [u8; 8] = [0xff; 8];
const NONE8: [u8; 8] = [0; 8];
const H: usize = HEIGHTMAP_DIMENSION;
const T: i32 = H as i32 - 1;

/// A bake's frame: the pixels it answers, its cells counted from (x0, y0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
}

impl Frame {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x0 && py >= self.y0 && px < self.x0 + self.w && py < self.y0 + self.h
    }
}

/// tamrielWaterFrame: the continent's frame on the fit (tamrielFrameInBay), floored and grown to whole pixels.
pub fn tamriel_water_frame(fit: &Fit) -> Frame {
    let (fx, fy, fw, fh) = (-fit.ox, -fit.oy, PICTURE_W as f64 * fit.ppu, PICTURE_H as f64 * fit.ppu);
    let (x0, y0) = (fx.floor(), fy.floor());
    Frame { x0: x0 as i32, y0: y0 as i32, w: ((fx + fw).ceil() - x0) as i32, h: ((fy + fh).ceil() - y0) as i32 }
}

/// pictureOpenSeaAt: is a Bay pixel past the Bay the picture's open sea - its centre's picture pixel off the trace's
/// land and no lake's (`lakes` is [`picture_lakes`] of the trace). Off the picture is the sea's.
pub fn picture_open_sea_at(trace: &Trace, lakes: &[u8], fit: &Fit, px: i32, py: i32) -> bool {
    if in_bay(px, py) {
        return false;
    }
    let (qx, qy) = fit.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
    let (x, y) = (qx.floor(), qy.floor());
    if x < 0.0 || y < 0.0 || x >= trace.w as f64 || y >= trace.h as f64 {
        return true;
    }
    let i = y as usize * trace.w + x as usize;
    trace.land[i] == 0 && lakes[i] == 0
}

/// Does a slice's rect hold a rim side - the span's outer one.
fn rim_of(r: &super::rumare::SliceRect) -> bool {
    r.x_min > 0 || r.x_max < T || r.y_min > 0 || r.y_max < T
}

/// rumareWaterSampler: a pixel of the city's span read as the streamed build lays it - the law's sea grid at every
/// vertex but the span's outer edge, which is the plain sampler's; any other pixel the plain sampler's. `grid` is the
/// slice's sea grid when the caller holds it.
pub fn rumare_water_sampler(
    woods: &impl HeightSource,
    city: Option<&Rumare>,
    px: i32,
    py: i32,
    grid: Option<Vec<u8>>,
) -> WaterSampler {
    let rect = city.and_then(|c| c.slice_rect(px, py, CAPITAL_RIM_TILES));
    let sea = match (rect, city) {
        (Some(_), Some(c)) => grid.or_else(|| c.sea_grid(px, py)),
        _ => None,
    };
    let (Some(rect), Some(sea)) = (rect, sea) else { return WaterSampler::new(woods, px, py, None) };
    let plain = rim_of(&rect).then(|| WaterSampler::new(woods, px, py, None));
    let outer = |x: i32, y: i32| {
        (x == 0 && rect.x_min > 0)
            || (x == T && rect.x_max < T)
            || (y == 0 && rect.y_min > 0)
            || (y == T && rect.y_max < T)
    };
    let mut water = vec![false; H * H];
    for x in 0..H {
        for y in 0..H {
            water[x * H + y] = match &plain {
                Some(p) if outer(x as i32, y as i32) => p.water(x, y),
                _ => sea[x * H + y] == 1,
            };
        }
    }
    WaterSampler::Grid(water)
}

/// rumareClassOf: a span pixel's class off the law (LAND where no vertex is the city's sea, SEA where every one is,
/// MIXED else and on the span's outer edge) and the grid it read for a MIXED slice; `None` class off the span.
fn rumare_class_of(city: Option<&Rumare>, px: i32, py: i32) -> (Option<u8>, Option<Vec<u8>>) {
    let Some(c) = city else { return (None, None) };
    let Some(rect) = c.slice_rect(px, py, CAPITAL_RIM_TILES) else { return (None, None) };
    if !rim_of(&rect) && c.slice_all_land(px, py) {
        return (Some(PIXEL_LAND), None);
    }
    let Some(sea) = c.sea_grid(px, py) else { return (None, None) };
    if rim_of(&rect) {
        return (Some(PIXEL_MIXED), Some(sea));
    }
    let wet: usize = sea.iter().map(|&b| b as usize).sum();
    if wet == 0 {
        (Some(PIXEL_LAND), None)
    } else if wet == sea.len() {
        (Some(PIXEL_SEA), None)
    } else {
        (Some(PIXEL_MIXED), Some(sea))
    }
}

/// rumareClass: a span pixel's class off the law, None off the span.
pub fn rumare_class(city: Option<&Rumare>, px: i32, py: i32) -> Option<u8> {
    rumare_class_of(city, px, py).0
}

/// A law grid packed to a bit a vertex, and read back.
fn pack_grid(g: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; g.len().div_ceil(8)];
    for (k, &v) in g.iter().enumerate() {
        if v != 0 {
            b[k >> 3] |= 1 << (k & 7);
        }
    }
    b
}
fn unpack_grid(b: &[u8]) -> Vec<u8> {
    (0..H * H).map(|k| (b[k >> 3] >> (k & 7)) & 1).collect()
}

/// The Bay bake's side of the seam: its sea and all-fine-water bits on the Bay's own pixels.
pub trait BaySea {
    fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]>;
    fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]>;
}

impl<G: HeightSource> BaySea for DeepWatersBake<'_, G> {
    fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        DeepWatersBake::sea_bits(self, px, py)
    }
    fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        DeepWatersBake::full_bits(self, px, py)
    }
}

/// One exported row: a pixel's slot and the planes it carries.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneRow {
    pub i: usize,
    pub fine: Option<Vec<u8>>,
    pub dist: Option<[u8; 64]>,
    pub edge: Option<[u8; 64]>,
    pub sea: Option<[u8; 8]>,
    pub cls: Option<u8>,
}

/// A city slice's bits kept for the bake's life: its class, its packed law grid until both bit sets are made from it.
#[derive(Default)]
struct CityBits {
    cls: Option<u8>,
    grid: Option<Vec<u8>>,
    coarse: Option<[u8; 8]>,
    fine: Option<Vec<u8>>,
}

#[derive(Clone, Copy)]
enum Plane {
    Dist,
    Edge,
}

/// TamrielWatersBake: the continent's Deep Waters bake, its planes built as they are asked and kept.
pub struct TamrielWatersBake<'a, G: HeightSource> {
    woods: &'a G,
    trace: &'a Trace,
    lakes: Vec<u8>,
    fit: Fit,
    city: Option<Rumare>,
    bay: Option<&'a dyn BaySea>,
    frame: Frame,
    city_bits: RefCell<HashMap<(i32, i32), CityBits>>,
    cls: RefCell<HashMap<usize, u8>>,
    sea: RefCell<HashMap<usize, [u8; 8]>>,
    fine: RefCell<HashMap<usize, Vec<u8>>>,
    full: RefCell<HashMap<usize, [u8; 8]>>,
    dist: RefCell<HashMap<usize, [u8; 64]>>,
    edge: RefCell<HashMap<usize, [u8; 64]>>,
}

impl<'a, G: HeightSource> TamrielWatersBake<'a, G> {
    /// The bake over the composed ground `woods`, on the trace and fit, with the Imperial City where its canal stands
    /// (`city`) and the Bay's bake (`bay`) that seeds the flood and answers on the Bay's own pixels.
    pub fn new(woods: &'a G, trace: &'a Trace, fit: Fit, city: Option<Rumare>, bay: Option<&'a dyn BaySea>) -> Self {
        TamrielWatersBake {
            woods,
            trace,
            lakes: picture_lakes(trace),
            fit,
            city,
            bay,
            frame: tamriel_water_frame(&fit),
            city_bits: RefCell::default(),
            cls: RefCell::default(),
            sea: RefCell::default(),
            fine: RefCell::default(),
            full: RefCell::default(),
            dist: RefCell::default(),
            edge: RefCell::default(),
        }
    }

    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// The Bay's own pixels are the Bay's bake's: this one answers the rest of its frame.
    pub fn in_frame(&self, px: i32, py: i32) -> bool {
        self.frame.contains(px, py) && !in_bay(px, py)
    }

    /// A pixel's slot in the frame's planes, rows north to south.
    pub fn index(&self, px: i32, py: i32) -> usize {
        ((py - self.frame.y0) * self.frame.w + (px - self.frame.x0)) as usize
    }

    fn slice(&self, px: i32, py: i32) -> bool {
        self.city.as_ref().is_some_and(|c| c.slice(px, py))
    }

    /// The city slice's class, or its coarse or fine bits, read off its law once and kept.
    fn city_entry<R>(&self, px: i32, py: i32, f: impl FnOnce(&mut CityBits, &Self) -> R) -> R {
        let mut map = self.city_bits.borrow_mut();
        let m = map.entry((px, py)).or_insert_with(|| {
            let (cls, grid) = rumare_class_of(self.city.as_ref(), px, py);
            CityBits { cls, grid: grid.map(|g| pack_grid(&g)), ..Default::default() }
        });
        f(m, self)
    }

    fn city_sampler(&self, m: &CityBits, px: i32, py: i32) -> WaterSampler {
        rumare_water_sampler(self.woods, self.city.as_ref(), px, py, m.grid.as_deref().map(unpack_grid))
    }

    fn city_coarse(&self, px: i32, py: i32) -> [u8; 8] {
        self.city_entry(px, py, |m, me| {
            if m.coarse.is_none() {
                m.coarse = Some(coarse_candidate_bits(&me.city_sampler(m, px, py)));
                if m.fine.is_some() {
                    m.grid = None;
                }
            }
            m.coarse.unwrap()
        })
    }

    fn city_fine(&self, px: i32, py: i32) -> Vec<u8> {
        self.city_entry(px, py, |m, me| {
            if m.fine.is_none() {
                m.fine = Some(fine_mask_bits(&me.city_sampler(m, px, py)));
                if m.coarse.is_some() {
                    m.grid = None;
                }
            }
            m.fine.clone().unwrap()
        })
    }

    /// A pixel's bound class (LAND, SEA, MIXED): the city's span by its law, the rest by the bound.
    fn class(&self, i: usize, px: i32, py: i32) -> u8 {
        if let Some(&c) = self.cls.borrow().get(&i) {
            return c;
        }
        let c = if self.slice(px, py) { self.city_entry(px, py, |m, _| m.cls) } else { None }
            .unwrap_or_else(|| classify_pixel(self.woods, px, py));
        self.cls.borrow_mut().insert(i, c);
        c
    }

    /// A pixel's bound class, for a pixel of the frame.
    pub fn class_of(&self, px: i32, py: i32) -> u8 {
        self.class(self.index(px, py), px, py)
    }

    /// The fine mask of a pixel (512 bytes).
    pub fn fine_bits(&self, px: i32, py: i32) -> Vec<u8> {
        let i = self.index(px, py);
        if let Some(f) = self.fine.borrow().get(&i) {
            return f.clone();
        }
        let f = match self.class(i, px, py) {
            PIXEL_SEA => vec![0xff; 512],
            PIXEL_LAND => vec![0; 512],
            _ if self.slice(px, py) => self.city_fine(px, py),
            _ => fine_mask_bits(&WaterSampler::new(self.woods, px, py, None)),
        };
        self.fine.borrow_mut().insert(i, f.clone());
        f
    }

    /// The all-fine-water bits: the Bay's bake's on its map; None outside the frame.
    pub fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if in_bay(px, py) {
            return self.bay.and_then(|b| b.full_bits(px, py));
        }
        if !self.in_frame(px, py) {
            return None;
        }
        let i = self.index(px, py);
        if let Some(b) = self.full.borrow().get(&i) {
            return Some(*b);
        }
        let b = match self.class(i, px, py) {
            PIXEL_SEA => ALL8,
            PIXEL_LAND => NONE8,
            _ => full_water_bits(&self.fine_bits(px, py)),
        };
        self.full.borrow_mut().insert(i, b);
        Some(b)
    }

    /// The sea bits of a pixel: its cell's flood's; on the Bay's own map the Bay's bake's; None outside the frame.
    pub fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        if in_bay(px, py) {
            return self.bay.and_then(|b| b.sea_bits(px, py));
        }
        if !self.in_frame(px, py) {
            return None;
        }
        let i = self.index(px, py);
        if let Some(b) = self.sea.borrow().get(&i) {
            return Some(*b);
        }
        Some(self.flood_cell(px, py, i))
    }

    /// Whether this bake holds the sea bits the dry check reads - the pixel's and its cardinal neighbours' in the frame
    /// - without a flood.
    pub fn holds_sea(&self, px: i32, py: i32) -> bool {
        [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].iter().all(|&(dx, dy)| {
            let (x, y) = (px + dx, py + dy);
            !self.in_frame(x, y) || self.sea.borrow().contains_key(&self.index(x, y))
        })
    }

    /// The flood of the cell holding (px, py) and its apron, seeded from its open sea; the cell's pixels kept.
    fn flood_cell(&self, px: i32, py: i32, want: usize) -> [u8; 8] {
        let (fx, fy, c, a) = (self.frame.x0, self.frame.y0, TAMRIEL_CELL_PX, TAMRIEL_APRON_PX);
        let cx0 = fx + (px - fx).div_euclid(c) * c;
        let cy0 = fy + (py - fy).div_euclid(c) * c;
        let (x0, y0, n) = (cx0 - a, cy0 - a, (c + 2 * a) as usize);
        // past the frame or on the Bay: asked, never kept by another pixel's slot
        let cls = |x: i32, y: i32| {
            if self.in_frame(x, y) {
                self.class(self.index(x, y), x, y)
            } else {
                classify_pixel(self.woods, x, y)
            }
        };
        let mut seed = |x: i32, y: i32| {
            let (gx, gy) = (x0 + x, y0 + y);
            if in_bay(gx, gy) {
                return self.bay.and_then(|b| b.sea_bits(gx, gy)).is_some_and(|b| b == ALL8);
            }
            (picture_open_sea_at(self.trace, &self.lakes, &self.fit, gx, gy) && cls(gx, gy) == PIXEL_SEA)
                || self.city.as_ref().is_some_and(|r| r.sea_pixel(gx, gy))
        };
        let g = flood_seeded(
            n,
            n,
            |x, y| cls(x0 + x, y0 + y),
            |x, y| {
                let (gx, gy) = (x0 + x, y0 + y);
                if self.slice(gx, gy) {
                    self.city_coarse(gx, gy)
                } else {
                    coarse_candidate_bits(&WaterSampler::new(self.woods, gx, gy, None))
                }
            },
            Some(&mut seed),
        );
        let partial: HashMap<usize, [u8; 8]> = g
            .partial_index
            .iter()
            .enumerate()
            .map(|(k, &i)| (i as usize, g.partial_bits[k * 8..k * 8 + 8].try_into().unwrap()))
            .collect();
        let mut out = NONE8;
        let mut sea = self.sea.borrow_mut();
        for y in a..a + c {
            for x in a..a + c {
                let (gx, gy) = (x0 + x, y0 + y);
                if !self.in_frame(gx, gy) {
                    continue;
                }
                let k = y as usize * n + x as usize;
                let bits = match g.state[k] {
                    1 => ALL8,
                    2 => partial[&k],
                    _ => NONE8,
                };
                let i = self.index(gx, gy);
                sea.insert(i, bits);
                if i == want {
                    out = bits;
                }
            }
        }
        out
    }

    fn plane(&self, plane: Plane, px: i32, py: i32) -> [u8; 64] {
        let cache = match plane {
            Plane::Dist => &self.dist,
            Plane::Edge => &self.edge,
        };
        let i = self.index(px, py);
        if let Some(b) = cache.borrow().get(&i) {
            return *b;
        }
        let b = match plane {
            Plane::Dist => distance_bytes(px, py, |x, y| self.sea_bits(x, y)),
            Plane::Edge => distance_bytes(px, py, |x, y| self.full_bits(x, y)),
        };
        cache.borrow_mut().insert(i, b);
        b
    }

    /// The distance plane's 64 bytes of a pixel.
    pub fn dist_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Dist, px, py)
    }
    /// The edge plane's 64 bytes of a pixel.
    pub fn edge_bytes(&self, px: i32, py: i32) -> [u8; 64] {
        self.plane(Plane::Edge, px, py)
    }

    fn cache_sizes(&self) -> [usize; 6] {
        [
            self.fine.borrow().len(),
            self.full.borrow().len(),
            self.dist.borrow().len(),
            self.edge.borrow().len(),
            self.sea.borrow().len(),
            self.cls.borrow().len(),
        ]
    }

    /// The planes bounded: past [`PLANE_KEEP_MAX`] in any one cache, those farther than [`PLANE_KEEP_RADIUS`] let go.
    fn keep(&self, px: i32, py: i32) {
        if self.cache_sizes().iter().any(|&n| n > PLANE_KEEP_MAX) {
            self.evict_outside(px, py, PLANE_KEEP_RADIUS);
        }
    }

    /// Forget the per-pixel planes of pixels farther than `radius` (Chebyshev) from (px, py).
    pub fn evict_outside(&self, px: i32, py: i32, radius: i32) {
        let Frame { x0, y0, w, .. } = self.frame;
        let far = |i: &usize| {
            let (x, y) = ((*i as i32) % w + x0, (*i as i32) / w + y0);
            (x - px).abs().max((y - py).abs()) > radius
        };
        self.fine.borrow_mut().retain(|i, _| !far(i));
        self.full.borrow_mut().retain(|i, _| !far(i));
        self.dist.borrow_mut().retain(|i, _| !far(i));
        self.edge.borrow_mut().retain(|i, _| !far(i));
        self.sea.borrow_mut().retain(|i, _| !far(i));
        self.cls.borrow_mut().retain(|i, _| !far(i));
    }

    /// Warm every plane a query about pixel (px, py) can read, and its 3 x 3's sea bits.
    pub fn prepare(&self, px: i32, py: i32) {
        self.keep(px, py);
        for (x, y) in around(px, py) {
            if self.in_frame(x, y) {
                self.dist_bytes(x, y);
                self.edge_bytes(x, y);
                self.fine_bits(x, y);
            }
        }
        for (x, y) in around(px, py) {
            if self.in_frame(x, y) {
                self.sea_bits(x, y);
            }
        }
    }

    /// The planes prepare(px, py) warmed, as rows another bake can adopt; a pure pixel's fine mask does not travel.
    pub fn export_planes(&self, px: i32, py: i32) -> Vec<PlaneRow> {
        around(px, py)
            .filter(|&(x, y)| self.in_frame(x, y))
            .map(|(x, y)| {
                let i = self.index(x, y);
                let fine = if self.class(i, x, y) == PIXEL_MIXED { self.fine.borrow().get(&i).cloned() } else { None };
                PlaneRow {
                    i,
                    fine,
                    dist: self.dist.borrow().get(&i).copied(),
                    edge: self.edge.borrow().get(&i).copied(),
                    sea: self.sea.borrow().get(&i).copied(),
                    cls: self.cls.borrow().get(&i).copied(),
                }
            })
            .collect()
    }

    /// Take export_planes' rows into this bake's caches (what is already here stays), kept bounded about the last row's
    /// pixel.
    pub fn adopt_planes(&self, rows: &[PlaneRow]) {
        let n = (self.frame.w * self.frame.h) as usize;
        let mut last = None;
        for r in rows.iter().filter(|r| r.i < n) {
            if let Some(s) = r.sea {
                self.sea.borrow_mut().entry(r.i).or_insert(s);
            }
            if let Some(c) = r.cls.filter(|c| [PIXEL_LAND, PIXEL_SEA, PIXEL_MIXED].contains(c)) {
                self.cls.borrow_mut().entry(r.i).or_insert(c);
            }
            if let Some(f) = r.fine.as_ref().filter(|f| f.len() == 512) {
                self.fine.borrow_mut().entry(r.i).or_insert_with(|| f.clone());
            }
            if let Some(d) = r.dist {
                self.dist.borrow_mut().entry(r.i).or_insert(d);
            }
            if let Some(e) = r.edge {
                self.edge.borrow_mut().entry(r.i).or_insert(e);
            }
            last = Some(r.i as i32);
        }
        if let Some(l) = last {
            self.keep(l % self.frame.w + self.frame.x0, l / self.frame.w + self.frame.y0);
        }
    }

    // ---- DeepWaterDistanceBake's queries, over the frame's own cells ----

    fn cells(&self, px: i32, py: i32, frac_x: f64, frac_z: f64, sub: f64) -> (f64, f64) {
        let num = f32r(f32r(f32r((px - self.frame.x0) as f64 * sub) + f32r(clamp01(f32r(frac_x)) * sub)) - 0.5);
        let num2 = f32r(f32r(f32r((py - self.frame.y0) as f64 * sub) + f32r(baked_south_fraction(frac_z) * sub)) - 0.5);
        (num, num2)
    }

    fn byte(&self, plane: Plane, x: usize, y: usize) -> u8 {
        self.plane(plane, (x >> 3) as i32 + self.frame.x0, (y >> 3) as i32 + self.frame.y0)[(y & 7) * 8 + (x & 7)]
    }

    /// BilinearSampleMeters, float by float.
    fn bilinear(&self, plane: Plane, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        let (wc, hc) = (self.frame.w as usize * BAKE_SUB, self.frame.h as usize * BAKE_SUB);
        let (num, num2) = self.cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let num3 = clamp_cell(num.floor(), wc - 1);
        let num4 = clamp_cell(num2.floor(), hc - 1);
        let num5 = (num3 + 1).min(wc - 1);
        let num6 = (num4 + 1).min(hc - 1);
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

    /// SampleDistanceMeters.
    pub fn sample_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Dist, px, py, frac_x, frac_z)
    }
    /// SampleEdgeDistanceMeters; SampleLocalEdgeDistanceMeters reads the same plane.
    pub fn sample_edge_distance_meters(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> f64 {
        self.bilinear(Plane::Edge, px, py, frac_x, frac_z)
    }

    /// IsWaterAt: GetNearestCell's sea bit.
    pub fn is_water_at(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (wc, hc) = (self.frame.w as usize * BAKE_SUB, self.frame.h as usize * BAKE_SUB);
        let (num, num2) = self.cells(px, py, frac_x, frac_z, BAKE_SUB as f64);
        let x = clamp_cell(round_to_int(num), wc - 1);
        let y = clamp_cell(round_to_int(num2), hc - 1);
        self.sea_bits((x >> 3) as i32 + self.frame.x0, (y >> 3) as i32 + self.frame.y0)
            .is_some_and(|b| (b[y & 7] >> (x & 7)) & 1 == 1)
    }

    /// IsCarvedWater: the fine mask's nearest cell.
    pub fn is_carved_water(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool {
        let (wc, hc) = (self.frame.w as usize * BAKE_SUB_FINE, self.frame.h as usize * BAKE_SUB_FINE);
        let (num, num2) = self.cells(px, py, frac_x, frac_z, BAKE_SUB_FINE as f64);
        let fx = clamp_cell(round_to_int(num), wc - 1);
        let fy = clamp_cell(round_to_int(num2), hc - 1);
        let f = self.fine_bits((fx >> 6) as i32 + self.frame.x0, (fy >> 6) as i32 + self.frame.y0);
        let (r, c) = (fy & 63, fx & 63);
        (f[r * 8 + (c >> 3)] >> (c & 7)) & 1 == 1
    }

    /// MapPixelHasFineWaterCells.
    pub fn map_pixel_has_fine_water_cells(&self, px: i32, py: i32) -> bool {
        self.in_frame(px, py) && self.fine_bits(px, py).iter().any(|&b| b != 0)
    }

    /// MapPixelHasWaterCells.
    pub fn map_pixel_has_water_cells(&self, px: i32, py: i32) -> bool {
        self.in_frame(px, py) && self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0))
    }

    /// MapPixelHasLandCells.
    pub fn map_pixel_has_land_cells(&self, px: i32, py: i32) -> bool {
        self.in_frame(px, py) && self.sea_bits(px, py).is_some_and(|b| b.iter().any(|&r| r != 0xff))
    }

    /// MapPixelOrCardinalNeighborHasWaterCells.
    pub fn map_pixel_or_cardinal_neighbor_has_water_cells(&self, px: i32, py: i32) -> bool {
        [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .any(|&(dx, dy)| self.map_pixel_has_water_cells(px + dx, py + dy))
    }
}

/// A pixel's 3 x 3, rows north to south.
fn around(px: i32, py: i32) -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (px + dx, py + dy)))
}

fn clamp_cell(v: f64, hi: usize) -> usize {
    if v < 0.0 {
        0
    } else if v > hi as f64 {
        hi
    } else {
        v as usize
    }
}
