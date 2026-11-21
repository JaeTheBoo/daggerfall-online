//! Port of src/world/tamriel/tamrielBiomes.js: the zones past the Bay. Each province's land is split into its lore's
//! zones ([`BIOMES`]); [`Biomes::tamriel_biome_at`] names the zone under a Bay-coordinate pixel across all of Tamriel.
//!
//! The JS reads the land in use from module state (tamrielLand.js: the player's trace, or the authored rings; the
//! fit; tamrielRelief.js: the heightmap on the trace). Here the host hands it in as a [`BiomeLand`]. [`AuthoredLand`]
//! is the land with no trace (the authored rings, the default fit, no relief): what the servers and Node read. A host
//! with the trace implements [`BiomeLand`] over dfo-terrain's `LandLaw` and `Relief` (tests/g_biomes.rs shows how).
//!
//! The zone under a pixel goes to the lands lookups as a [`crate::lands::ZoneAt`]: pass
//! `&|x, y| biomes.zone_key(x, y)`.

mod table;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use dfo_motor::jsmath::{floor, hypot2, max, min};
use dfo_travel::world::in_bay;

pub use table::{BIOMES, MOUNTAIN_RANGES, PROVINCE_RINGS};

/// A range's lift past this (0..1, tamrielGeography.js rangeLiftBy) is its province's peaks.
pub const PEAKS_LIFT: f64 = 0.62;
/// The border's wander, picture units: two octaves of value noise, each `(cell, amp)`.
pub const BIOME_WANDER: [(f64, f64); 2] = [(9.0, 2.4), (3.0, 0.7)];
/// How far a seed off its province's land is moved onto it, picture units.
pub const SEED_SNAP: i32 = 18;
/// A city's own ground, picture units: a point this near a stood city seed is that city's zone.
pub const CITY_GROUND: f64 = 1.5;
/// With the relief, a `peaks: true` zone takes its high ground only this near a range its law calls peaks.
pub const PEAKS_SEEK: f64 = 12.0;
/// The pixel cache: entries before it is dropped whole.
pub const BIOME_CACHE_MAX: usize = 262144;
/// The zones' law's version: moves whenever the table or its law changes what a pixel reads.
pub const BIOMES_VERSION: u32 = 5;
/// The volcano's range (tamrielGeography.js MOUNTAIN_RANGES' name).
pub const RED_MOUNTAIN: &str = "Red Mountain";
/// src/world/tamriel/tamrielRelief.js NAMED_REACH: a named range's zone is the peaks this near its summit.
pub const NAMED_REACH: f64 = 10.0;
/// src/world/tamriel/tamrielRelief.js peaksLine's answer with no relief (none).
pub const NO_LINE: u32 = 256;

/// Which ranges a zone's peaks are: none, every range its province's named peaks zones leave, or the named ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Peaks {
    None,
    All,
    Named(&'static [&'static str]),
}

/// A zone's hearts: offsets (picture units) from a named range's summit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hearts {
    pub range: &'static str,
    pub at: &'static [[f64; 2]],
}

/// One zone. `seeds` are picture points (x east, y south), the first `places.len()` of them its cities'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biome {
    pub key: &'static str,
    pub province: &'static str,
    pub name: &'static str,
    /// CLIMATE.PAK's value its ground is laid on (formats/mapsTables.js CLIMATES).
    pub climate: u32,
    pub seeds: &'static [[f64; 2]],
    pub places: &'static [&'static str],
    pub peaks: Peaks,
    pub jungle: bool,
    pub canopy: bool,
    /// The climate its air reads, where it is not its ground's.
    pub air: Option<u32>,
    /// Its share of hours under the ashfall.
    pub ash: Option<f64>,
    pub hearts: Option<Hearts>,
    pub lore: &'static str,
}

/// A mountain range (tamrielGeography.js MOUNTAIN_RANGES): its spine, half-width and gain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub name: &'static str,
    pub w: f64,
    pub gain: f64,
    pub pts: &'static [[f64; 2]],
}

/// tamrielBiomes.js BIOME_BY_KEY: a zone by its key.
pub fn biome_by_key(key: &str) -> Option<&'static Biome> {
    BIOMES.iter().find(|b| b.key == key)
}

/// tamrielBiomes.js ASH_COUNTRY: each `(climate, ash)` a zone names, once, in the table's order.
pub fn ash_country() -> Vec<(u32, f64)> {
    let mut out: Vec<(u32, f64)> = Vec::new();
    for b in BIOMES {
        if let Some(a) = b.ash.filter(|&a| a > 0.0) {
            if !out.iter().any(|&(c, x)| c == b.climate && x == a) {
                out.push((b.climate, a));
            }
        }
    }
    out
}

/// The live fit (tamrielFrame.js tamrielFit): the Bay's origin on the continent's grid and Bay pixels a picture unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub ox: f64,
    pub oy: f64,
    pub ppu: f64,
}

/// tamrielFrame.js's authored fit (BAY_ORIGIN, PIXELS_PER_PICTURE_UNIT).
pub const DEFAULT_FIT: Fit = Fit { ox: 862.0, oy: 975.0, ppu: 18.75 };

impl Fit {
    /// tamrielFrame.js bayToPicture.
    pub fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64) {
        ((x + self.ox) / self.ppu, (y + self.oy) / self.ppu)
    }
}

/// The land the zones stand on, as the JS's module state answers it.
pub trait BiomeLand {
    /// tamrielLand.js tamrielLandVersion: moves whenever the land changes (a trace installed or dropped).
    fn version(&self) -> u64 {
        0
    }
    /// tamrielFrame.js tamrielFit.
    fn fit(&self) -> Fit;
    /// tamrielLand.js provinceKeyAt: the province key under a picture point, None at sea.
    fn province_key_at(&self, px: f64, py: f64) -> Option<&'static str>;
    /// tamrielRelief.js reliefStands.
    fn relief_stands(&self) -> bool {
        false
    }
    /// tamrielRelief.js reliefAt.
    fn relief_at(&self, _px: f64, _py: f64) -> f64 {
        0.0
    }
    /// tamrielRelief.js peaksLine.
    fn peaks_line(&self, _province: &str) -> u32 {
        NO_LINE
    }
    /// tamrielRelief.js namedSummit.
    fn named_summit(&self, _province: &str, _name: &str, _pts: &[[f64; 2]]) -> Option<[f64; 2]> {
        None
    }
}

/// tamrielGeography.js inRing: a point in a closed ring (even-odd).
fn in_ring(ring: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut inside = false;
    let mut j = ring.len().wrapping_sub(1);
    for (i, a) in ring.iter().enumerate() {
        let b = ring[j];
        if (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// tamrielGeography.js provinceAt: the province key under a picture point on the authored rings, None at sea.
pub fn authored_province_at(x: f64, y: f64) -> Option<&'static str> {
    PROVINCE_RINGS.iter().find(|(_, rings)| rings.iter().any(|r| in_ring(r, x, y))).map(|(k, _)| *k)
}

/// The land with no trace installed: the authored rings, a fit, no relief.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuthoredLand {
    pub fit: Fit,
}

impl Default for AuthoredLand {
    fn default() -> Self {
        AuthoredLand { fit: DEFAULT_FIT }
    }
}

impl BiomeLand for AuthoredLand {
    fn fit(&self) -> Fit {
        self.fit
    }
    fn province_key_at(&self, px: f64, py: f64) -> Option<&'static str> {
        authored_province_at(px, py)
    }
}

/// src/world/segment.js segmentDistance.
fn segment_distance(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (vx, vz) = (bx - ax, bz - az);
    let len2 = vx * vx + vz * vz;
    let t = if len2 > 0.0 { max(0.0, min(1.0, ((px - ax) * vx + (pz - az) * vz) / len2)) } else { 0.0 };
    hypot2(px - (ax + vx * t), pz - (az + vz * t))
}

/// tamrielGeography.js spineDistance: a picture point's distance to a range's spine.
pub fn spine_distance(rg: &Range, x: f64, y: f64) -> f64 {
    let mut d = f64::INFINITY;
    for s in rg.pts.windows(2) {
        let dd = segment_distance(x, y, s[0][0], s[0][1], s[1][0], s[1][1]);
        if dd < d {
            d = dd;
        }
    }
    d
}

/// tamrielGeography.js rangeLiftBy: the strongest lift of the ranges `keep` answers true of.
pub fn range_lift_by(x: f64, y: f64, keep: &dyn Fn(&str) -> bool) -> f64 {
    let mut lift = 0.0;
    for rg in MOUNTAIN_RANGES.iter().filter(|r| keep(r.name)) {
        let d = spine_distance(rg, x, y);
        if d < rg.w {
            lift = max(lift, rg.gain * (1.0 - d / rg.w));
        }
    }
    lift
}

fn range_named(name: &str) -> Option<&'static Range> {
    MOUNTAIN_RANGES.iter().find(|m| m.name == name)
}

/// A small stable lattice hash, 0..1.
fn hash(x: f64, y: f64, salt: f64) -> f64 {
    let h = dfo_js::to_int32(x * 374761393.0 + y * 668265263.0 + salt * 2147483647.0);
    let h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    f64::from((h ^ ((h as u32) >> 16) as i32) as u32) / 4294967295.0
}

/// Value noise, 0..1, bilinear between lattice values, smoothstepped.
fn value_noise(x: f64, y: f64, cell: f64, salt: f64) -> f64 {
    let (qx, qy) = (x / cell, y / cell);
    let (i, j) = (floor(qx), floor(qy));
    let (sx, sy) = (qx - i, qy - j);
    let (u, v) = (sx * sx * (3.0 - 2.0 * sx), sy * sy * (3.0 - 2.0 * sy));
    let (a, b) = (hash(i, j, salt), hash(i + 1.0, j, salt));
    let (c, d) = (hash(i, j + 1.0, salt), hash(i + 1.0, j + 1.0, salt));
    (a + (b - a) * u) + ((c + (d - c) * u) - (a + (b - a) * u)) * v
}

/// tamrielBiomes.js wanderPoint: a picture point moved by the wander (two octaves, each its own salt per axis).
pub fn wander_point(px: f64, py: f64) -> (f64, f64) {
    let (mut dx, mut dy) = (0.0, 0.0);
    for (k, &(cell, amp)) in BIOME_WANDER.iter().enumerate() {
        dx += (value_noise(px, py, cell, f64::from(0xb10e + k as u32)) - 0.5) * 2.0 * amp;
        dy += (value_noise(px, py, cell, f64::from(0x5eed + k as u32)) - 0.5) * 2.0 * amp;
    }
    (px + dx, py + dy)
}

/// A stood seed: its zone, its point, whether it is a city's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub biome: &'static Biome,
    pub x: f64,
    pub y: f64,
    pub city: bool,
}

/// A province's zones: its seeded zones, its named peaks zones, its `peaks: true` zone, and that zone's ranges.
struct Zone {
    province: &'static str,
    seeded: Vec<&'static Biome>,
    named: Vec<&'static Biome>,
    peaks: Option<&'static Biome>,
    peak_ranges: Vec<&'static Range>,
}

fn named_of(b: &Biome) -> &'static [&'static str] {
    match b.peaks {
        Peaks::Named(n) => n,
        _ => &[],
    }
}

/// The ZONES map, in the JS's insertion order.
fn zones() -> Vec<Zone> {
    let mut out: Vec<Zone> = Vec::new();
    for b in BIOMES {
        let i = match out.iter().position(|z| z.province == b.province) {
            Some(i) => i,
            None => {
                out.push(Zone {
                    province: b.province,
                    seeded: vec![],
                    named: vec![],
                    peaks: None,
                    peak_ranges: vec![],
                });
                out.len() - 1
            }
        };
        let z = &mut out[i];
        match b.peaks {
            Peaks::Named(_) => z.named.push(b),
            Peaks::All => z.peaks = Some(b),
            Peaks::None => {}
        }
        if !b.seeds.is_empty() || b.hearts.is_some() {
            z.seeded.push(b);
        }
    }
    for z in &mut out {
        z.peak_ranges = MOUNTAIN_RANGES
            .iter()
            .filter(|m| m.gain >= PEAKS_LIFT && !z.named.iter().any(|b| named_of(b).contains(&m.name)))
            .collect();
    }
    out
}

/// tamrielBiomes.js hearts' anchor: a range's summit on the relief where it stands, else its spine's mean point.
/// None for a range the table lacks.
pub fn hearts_anchor(land: &dyn BiomeLand, province: &str, range: &str) -> Option<[f64; 2]> {
    let r = range_named(range)?;
    if land.relief_stands() {
        if let Some(s) = land.named_summit(province, range, r.pts) {
            return Some(s);
        }
    }
    let n = r.pts.len() as f64;
    Some([r.pts.iter().fold(0.0, |a, q| a + q[0]) / n, r.pts.iter().fold(0.0, |a, q| a + q[1]) / n])
}

/// tamrielBiomes.js standOn: a point onto its province's land within SEED_SNAP (the nearest land pixel's centre, in
/// rings outward), or None; itself where it stands on it already.
fn stand_on(land: &dyn BiomeLand, province: &str, x: f64, y: f64) -> Option<(f64, f64)> {
    if land.province_key_at(x, y) == Some(province) {
        return Some((x, y));
    }
    let (cx, cy) = (floor(x), floor(y));
    let mut best = None;
    let mut bd = f64::from(SEED_SNAP * SEED_SNAP) + 1e-9;
    for r in 1..=SEED_SNAP {
        if best.is_some() && f64::from((r - 1) * (r - 1)) > bd {
            break;
        }
        for j in -r..=r {
            for i in -r..=r {
                if i.abs().max(j.abs()) != r {
                    continue;
                }
                let (qx, qy) = (cx + f64::from(i) + 0.5, cy + f64::from(j) + 0.5);
                let d = (qx - x) * (qx - x) + (qy - y) * (qy - y);
                if d >= bd || land.province_key_at(qx, qy) != Some(province) {
                    continue;
                }
                bd = d;
                best = Some((qx, qy));
            }
        }
    }
    best
}

type StoodMap = Vec<(&'static str, Vec<Stood>)>;

/// The zones over a land, with the JS's caches (the stood seeds a land version, the pixels a land and a fit).
pub struct Biomes<L: BiomeLand> {
    land: L,
    zones: Vec<Zone>,
    stood: RefCell<Option<(u64, StoodMap)>>,
    cache: RefCell<HashMap<u64, Option<&'static Biome>>>,
    /// biomeStamp's state: the land version and fit it last read, and the stamp.
    seen: Cell<Option<(u64, Fit)>>,
    stamp: Cell<u32>,
}

impl<L: BiomeLand> Biomes<L> {
    pub fn new(land: L) -> Self {
        Biomes {
            land,
            zones: zones(),
            stood: RefCell::new(None),
            cache: RefCell::new(HashMap::new()),
            seen: Cell::new(None),
            stamp: Cell::new(0),
        }
    }

    /// The land in use.
    pub fn land(&self) -> &L {
        &self.land
    }
    /// The land in use, to install a trace or a fit on: the next read sees its version and fit move.
    pub fn land_mut(&mut self) -> &mut L {
        &mut self.land
    }

    fn zone(&self, province: &str) -> Option<&Zone> {
        self.zones.iter().find(|z| z.province == province)
    }

    /// tamrielBiomes.js standSeeds: each province's seeds as they stand on the land in use, made again when it moves.
    pub fn stand_seeds(&self) -> std::cell::Ref<'_, StoodMap> {
        let v = self.land.version();
        if self.stood.borrow().as_ref().is_none_or(|(at, _)| *at != v) {
            let mut map = Vec::new();
            for z in &self.zones {
                let mut at: Vec<Stood> = Vec::new();
                for &b in &z.seeded {
                    for (i, s) in b.seeds.iter().enumerate() {
                        if let Some((x, y)) = stand_on(&self.land, z.province, s[0], s[1]) {
                            at.push(Stood { biome: b, x, y, city: i < b.places.len() });
                        }
                    }
                    if let Some(h) = b.hearts {
                        if let Some([ax, ay]) = hearts_anchor(&self.land, z.province, h.range) {
                            for d in h.at {
                                if let Some((x, y)) = stand_on(&self.land, z.province, ax + d[0], ay + d[1]) {
                                    at.push(Stood { biome: b, x, y, city: false });
                                }
                            }
                        }
                    }
                }
                let cities: Vec<Stood> = at.iter().filter(|s| s.city).copied().collect();
                let kept = at
                    .iter()
                    .filter(|s| {
                        s.city
                            || !cities
                                .iter()
                                .any(|c| c.biome.key != s.biome.key && hypot2(c.x - s.x, c.y - s.y) < CITY_GROUND)
                    })
                    .copied()
                    .collect();
                map.push((z.province, kept));
            }
            *self.stood.borrow_mut() = Some((v, map));
        }
        std::cell::Ref::map(self.stood.borrow(), |s| &s.as_ref().expect("made above").1)
    }

    /// tamrielBiomes.js peaksAt: a province's peaks zone at a picture point, or None.
    fn peaks_at(&self, province: &str, z: &Zone, px: f64, py: f64) -> Option<&'static Biome> {
        if self.land.relief_stands() {
            if !(!z.named.is_empty() || z.peaks.is_some())
                || self.land.relief_at(px, py) < f64::from(self.land.peaks_line(province))
            {
                return None;
            }
            for &b in &z.named {
                for name in named_of(b) {
                    let s = range_named(name).and_then(|r| self.land.named_summit(province, name, r.pts));
                    if s.is_some_and(|s| hypot2(px - s[0], py - s[1]) <= NAMED_REACH) {
                        return Some(b);
                    }
                }
            }
            return z.peaks.filter(|_| z.peak_ranges.iter().any(|m| spine_distance(m, px, py) <= PEAKS_SEEK));
        }
        for &b in &z.named {
            if range_lift_by(px, py, &|n| named_of(b).contains(&n)) >= PEAKS_LIFT {
                return Some(b);
            }
        }
        z.peaks.filter(|_| range_lift_by(px, py, &|_| true) >= PEAKS_LIFT)
    }

    /// tamrielBiomes.js biomeAtPicture: the zone at a picture point of a province (the one the point stands on).
    /// None for a province the table has no zones of.
    pub fn biome_at_picture(&self, province: &str, px: f64, py: f64) -> Option<&'static Biome> {
        let z = self.zone(province)?;
        let stood = self.stand_seeds();
        let of = |p: &str| stood.iter().find(|(k, _)| *k == p).map(|(_, l)| l.as_slice());
        let seeds = of(province).unwrap_or(&[]);
        let (wx, wy) = wander_point(px, py);
        let across = self.land.province_key_at(wx, wy).filter(|a| *a != province);
        let other = across.and_then(of).unwrap_or(&[]);
        for s in seeds {
            if s.city && (s.x - px) * (s.x - px) + (s.y - py) * (s.y - py) < CITY_GROUND * CITY_GROUND {
                return Some(s.biome);
            }
        }
        let across_peaks = || {
            let a = across.filter(|_| !other.is_empty())?;
            self.peaks_at(a, self.zone(a)?, px, py)
        };
        if let Some(b) = self.peaks_at(province, z, px, py).or_else(across_peaks) {
            return Some(b);
        }
        let Some(first) = seeds.first().or(other.first()) else {
            return z.peaks.or(z.seeded.first().copied());
        };
        let (mut best, mut bd) = (first.biome, f64::INFINITY);
        for s in seeds.iter().chain(other) {
            let d = (s.x - wx) * (s.x - wx) + (s.y - wy) * (s.y - wy);
            if d < bd {
                bd = d;
                best = s.biome;
            }
        }
        Some(best)
    }

    /// tamrielBiomes.js biomeStamp: moves whenever the land's version or the fit's numbers do, and drops the cache.
    pub fn stamp(&self) -> u32 {
        let now = (self.land.version(), self.land.fit());
        let moved = match self.seen.get() {
            None => true,
            Some((v, f)) => v != now.0 || (f.ox, f.oy, f.ppu) != (now.1.ox, now.1.oy, now.1.ppu),
        };
        if moved {
            self.cache.borrow_mut().clear();
            self.seen.set(Some(now));
            self.stamp.set(self.stamp.get() + 1);
        }
        self.stamp.get()
    }

    /// tamrielBiomes.js biomeCacheSize.
    pub fn cache_size(&self) -> usize {
        self.stamp();
        self.cache.borrow().len()
    }
    /// tamrielBiomes.js dropBiomeCache.
    pub fn drop_cache(&self) {
        self.cache.borrow_mut().clear();
    }

    /// tamrielBiomes.js tamrielBiomeAt: the zone at a Bay-coordinate pixel past the Bay, cached; None on the Bay
    /// (Daggerfall's own climates answer there) and at sea.
    pub fn tamriel_biome_at(&self, x: f64, y: f64) -> Option<&'static Biome> {
        self.stamp();
        // the JS's Map key (x + 32768) * 65536 + (y + 32768); every NaN one key, as SameValueZero has it
        let k = (x + 32768.0) * 65536.0 + (y + 32768.0);
        let k = if k.is_nan() { f64::NAN.to_bits() } else { (k + 0.0).to_bits() };
        if let Some(&hit) = self.cache.borrow().get(&k) {
            return hit;
        }
        let fit = self.land.fit();
        // tamrielLand.js provinceKeyBeyondBay: the Bay's own pixels answer with Daggerfall's regions
        let province = if in_bay(x, y) {
            None
        } else {
            let (px, py) = fit.bay_to_picture(x + 0.5, y + 0.5);
            self.land.province_key_at(px, py)
        };
        let b = province.and_then(|p| {
            let (px, py) = fit.bay_to_picture(x + 0.5, y + 0.5);
            self.biome_at_picture(p, px, py)
        });
        let mut cache = self.cache.borrow_mut();
        if cache.len() >= BIOME_CACHE_MAX {
            cache.clear();
        }
        cache.insert(k, b);
        b
    }

    /// The zone key at a pixel: what `crate::lands::ZoneAt` reads (`tamrielBiomeAt(x, y)?.key`).
    pub fn zone_key(&self, x: i32, y: i32) -> Option<&'static str> {
        self.tamriel_biome_at(f64::from(x), f64::from(y)).map(|b| b.key)
    }

    /// src/scenes/gatherHost.js withJungleWord's word: whether a pixel stands in a jungle zone past the Bay. The host
    /// adds `jungle: true` to its pixel info where this is true (null info stays null).
    pub fn jungle_at(&self, x: f64, y: f64) -> bool {
        self.tamriel_biome_at(x, y).is_some_and(|b| b.jungle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_holds_its_own_laws() {
        for b in BIOMES {
            if let Some(h) = b.hearts {
                assert!(range_named(h.range).is_some(), "{}: no range {}", b.key, h.range);
            }
            for n in named_of(b) {
                assert!(range_named(n).is_some(), "{}: no range {n}", b.key);
            }
            assert!(b.places.len() <= b.seeds.len());
        }
        for (_, a) in ash_country() {
            assert!(a < 1.0, "an ash share of {a}");
        }
    }

    #[test]
    fn a_bay_pixel_and_the_sea_have_no_zone() {
        let z = Biomes::new(AuthoredLand::default());
        assert_eq!(z.zone_key(500, 250), None);
        assert_eq!(z.tamriel_biome_at(f64::NAN, 3.0), None);
        assert_eq!(z.zone_key(-862, -975), None);
    }
}
