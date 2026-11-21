//! The Eltheric Ocean's ground (src/world/ethericSea.js): its own box far north of the continent's frame, open water
//! with one isle at most in each 10-pixel cell, laid by a hash of the cell. [`EtherWoods`] composes it over the ground
//! it is handed, as etherWoods does, and [`ether_climate`] its climates.
//!
//! Only the ground is here: the isles' names, ports, places and the Veil's crossing are the game's, not the terrain's.

use dfo_assets::maps::climates;

use crate::continent::{large_window_of, small_window_of, GroundWoods};
use crate::surface::hypot;
use crate::HeightSource;

/// ETHER_BOX: the sea's own pixels, max-exclusive.
pub const X0: i32 = 64;
pub const X1: i32 = 8128;
pub const Y0: i32 = -7680;
pub const Y1: i32 = -2688;
/// ETHER_MARGIN: the box the sea's law answers in (open water round the sea's own box).
pub const MARGIN: i32 = 64;
const LEAGUE_PX: f64 = 4828.0 / 819.2;
const VEIL_X: i32 = X1 - 16;
const SALT: u32 = 0xe7e4;
/// ISLE_CELL_PX: an isle's cell's side.
pub const CELL_PX: i32 = 10;
pub const CELLS_W: i32 = (X1 - X0) / CELL_PX;
const CELLS_H: i32 = (Y1 - Y0) / CELL_PX;
/// VEILHAVEN_CELL.
pub const HAVEN_CELL: (i32, i32) = ((VEIL_X - X0) / CELL_PX - 4, CELLS_H / 2);
const HAVEN_AT: (i32, i32) = (4, 5);
const HEIGHT_NOISE: f64 = 2.0;
const CLIMATE_REACH_PX: f64 = 1.5;

/// inEther: a pixel of the sea's own box.
pub fn in_ether(x: i32, y: i32) -> bool {
    (X0..X1).contains(&x) && (Y0..Y1).contains(&y)
}

/// inEtherLaw: a pixel the sea's law answers for (its box and the margin round it).
pub fn in_ether_law(x: i32, y: i32) -> bool {
    (X0 - MARGIN..X1 + MARGIN).contains(&x) && (Y0 - MARGIN..Y1 + MARGIN).contains(&y)
}

/// etherHash over the words.
pub fn ether_hash(ns: &[i32]) -> u32 {
    let mut h = 0x811c9dc5u32 ^ SALT;
    for &n in ns {
        h ^= n as u32;
        h = h.wrapping_mul(0x01000193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b3c6d);
        h ^= h >> 12;
    }
    h
}

/// etherRng: mulberry32.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// An isle's kinds in the JS's key order: port, wild, ruin, rock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Port,
    Wild,
    Ruin,
    Rock,
}

/// A band's chance of an isle in a cell, its kinds' weights (port, wild, ruin, rock), and how much higher its isles stand.
struct Band {
    from: f64,
    chance: f64,
    kinds: [f64; 4],
    lift: f64,
}

const BANDS: [Band; 4] = [
    Band { from: 0.0, chance: 0.5, kinds: [30.0, 30.0, 14.0, 26.0], lift: 0.0 },
    Band { from: 12.0, chance: 0.48, kinds: [18.0, 32.0, 25.0, 25.0], lift: 0.2 },
    Band { from: 45.0, chance: 0.42, kinds: [11.0, 32.0, 33.0, 24.0], lift: 0.45 },
    Band { from: 140.0, chance: 0.36, kinds: [6.0, 32.0, 40.0, 22.0], lift: 0.7 },
];

/// ISLE_KINDS: radius and peak ranges, the fall's power and the climates, by Kind.
fn kind_law(k: Kind) -> ([f64; 2], [f64; 2], f64, &'static [i32]) {
    use climates::*;
    match k {
        Kind::Port => ([0.9, 1.1], [10.0, 15.0], 1.0, &[SUBTROPICAL, WOODLANDS, RAINFOREST]),
        Kind::Ruin => ([1.4, 2.4], [15.0, 34.0], 1.5, &[MOUNTAIN, HAUNTED_WOODLANDS, SWAMP, DESERT]),
        Kind::Wild => ([1.0, 2.8], [10.0, 40.0], 1.5, &[RAINFOREST, SUBTROPICAL, SWAMP, DESERT2, MOUNTAIN_WOODS]),
        Kind::Rock => ([0.6, 1.1], [8.0, 18.0], 1.5, &[MOUNTAIN, DESERT]),
    }
}

/// An isle's ground: its land's centre, radius, peak, fall and climate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Isle {
    pub kind: Kind,
    pub px: i32,
    pub py: i32,
    pub lx: f64,
    pub ly: f64,
    pub r: f64,
    pub peak: f64,
    pub fall: f64,
    pub climate: i32,
    /// A wild isle's good, an index into `ETHER_GOODS` (makeIsle's `good`: one more draw after the climate).
    pub good: Option<usize>,
}

/// ethericSea.js `ETHER_GOODS`: the goods a wild isle may bear.
pub const ETHER_GOODS: [&str; 3] = ["etheramber", "starglass", "voidsilk"];

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// isleOfCell: the cell's isle, or None (open water).
pub fn isle_of_cell(cx: i32, cy: i32) -> Option<Isle> {
    if cx < 0 || cy < 0 || cx >= CELLS_W || cy >= CELLS_H {
        return None;
    }
    let haven = (cx, cy) == HAVEN_CELL;
    let open = cx < 1 || !(1..CELLS_H - 1).contains(&cy) || cx > HAVEN_CELL.0;
    if !haven && open {
        return None;
    }
    let mut r = Rng(ether_hash(&[cx, cy, 1]));
    let (x0, y0) = (X0 + cx * CELL_PX, Y0 + cy * CELL_PX);
    let depth = (VEIL_X as f64 - (x0 as f64 + CELL_PX as f64 / 2.0)).max(0.0) / LEAGUE_PX;
    let band = BANDS.iter().rev().find(|b| depth >= b.from).unwrap_or(&BANDS[0]);
    if !haven && r.next() >= band.chance {
        return None;
    }
    let kind = if haven {
        Kind::Port
    } else {
        // pick: the weights' keys in order, u clamped under 1
        let total: f64 = dfo_js::sum(band.kinds.iter().copied());
        let mut x = r.next().clamp(0.0, 0.999999) * total;
        let all = [Kind::Port, Kind::Wild, Kind::Ruin, Kind::Rock];
        let mut out = Kind::Rock;
        for (k, w) in all.iter().zip(band.kinds) {
            x -= w;
            if x < 0.0 {
                out = *k;
                break;
            }
        }
        out
    };
    let (rr, pk, fall, cl) = kind_law(kind);
    let radius = if haven { 1.0 } else { lerp(rr[0], rr[1], r.next()) };
    let peak = if haven {
        12.0
    } else {
        (lerp(pk[0], pk[1], r.next()) * if kind == Kind::Port { 1.0 } else { 1.0 + band.lift }).round()
    };
    let margin = radius.ceil() as i32 + 1;
    let span = (CELL_PX - 2 * margin).max(1);
    let (px, py) = if haven {
        (x0 + HAVEN_AT.0, y0 + HAVEN_AT.1)
    } else {
        let a = x0 + margin + (r.next() * span as f64).floor() as i32;
        (a, y0 + margin + (r.next() * span as f64).floor() as i32)
    };
    let climate =
        if haven { climates::SUBTROPICAL } else { cl[(r.next() * cl.len() as f64).floor() as usize % cl.len()] };
    let good = (kind == Kind::Wild).then(|| (r.next() * ETHER_GOODS.len() as f64).floor() as usize % ETHER_GOODS.len());
    let (lx, ly) = if kind == Kind::Port { (px as f64 - 0.5, py as f64 - 0.5) } else { (px as f64, py as f64) };
    Some(Isle { kind, px, py, lx, ly, r: radius, peak, fall, climate, good })
}

/// isleAt: the isle of a pixel's cell.
pub fn isle_at(x: i32, y: i32) -> Option<Isle> {
    if !in_ether(x, y) {
        return None;
    }
    isle_of_cell((x - X0).div_euclid(CELL_PX), (y - Y0).div_euclid(CELL_PX))
}

/// islesNear: the isles whose centres lie within `reach` pixels (Chebyshev) of a pixel, with their cells, nearest
/// first.
pub fn isles_near(x: f64, y: f64, reach: f64) -> Vec<((i32, i32), Isle)> {
    let cell = |v: f64, o: i32| ((v - f64::from(o)) / f64::from(CELL_PX)).floor() as i32;
    let mut out = Vec::new();
    for cy in cell(y - reach, Y0)..=cell(y + reach, Y0) {
        for cx in cell(x - reach, X0)..=cell(x + reach, X0) {
            let Some(i) = isle_of_cell(cx, cy) else { continue };
            if (f64::from(i.px) - x).abs().max((f64::from(i.py) - y).abs()) <= reach {
                out.push(((cx, cy), i));
            }
        }
    }
    let d = |i: &Isle| hypot(&[f64::from(i.px) - x, f64::from(i.py) - y]);
    out.sort_by(|a, b| d(&a.1).total_cmp(&d(&b.1)));
    out
}

fn lattice(x: i32, y: i32, salt: i32) -> f64 {
    ether_hash(&[x, y, salt]) as f64 / 4294967296.0
}

/// etherHeightByte: an isle's dome with the lattice's noise, 0 at sea.
pub fn ether_height_byte(x: i32, y: i32) -> u8 {
    let Some(isle) = isle_at(x, y) else { return 0 };
    let t = hypot(&[x as f64 - isle.lx, y as f64 - isle.ly]) / isle.r;
    if t >= 1.0 {
        return 0;
    }
    let h = isle.peak * (1.0 - t * t).powf(isle.fall) + (lattice(x, y, 0x51) - 0.5) * 2.0 * HEIGHT_NOISE;
    h.round().clamp(0.0, 255.0) as u8
}

/// etherLargeMap: the large map's 5 x 5 as `[x][y]`, low lattice noise (higher on land).
pub fn ether_large_map(x: i32, y: i32) -> [[u8; 5]; 5] {
    let top = if ether_height_byte(x, y) > 0 { 10.0 } else { 2.0 };
    let mut out = [[0u8; 5]; 5];
    for (ix, col) in out.iter_mut().enumerate() {
        for (iy, v) in col.iter_mut().enumerate() {
            *v = (lattice(x * 5 + ix as i32, y * 5 + iy as i32, 0x2545) * top).floor() as u8;
        }
    }
    out
}

/// etherClimateAt: an isle's climate within its radius and CLIMATE_REACH_PX, the ocean's else.
pub fn ether_climate_at(x: i32, y: i32) -> i32 {
    match isle_at(x, y) {
        Some(i) if hypot(&[x as f64 - i.lx, y as f64 - i.ly]) <= i.r + CLIMATE_REACH_PX => i.climate,
        _ => climates::OCEAN,
    }
}

/// etherClimateIndex over a read: the sea's climate in the law's box, `other` else.
pub fn ether_climate(x: i32, y: i32, other: impl FnOnce() -> i32) -> i32 {
    if in_ether_law(x, y) {
        ether_climate_at(x, y)
    } else {
        other()
    }
}

/// etherWoods over the composed ground: the sea's bytes in the law's box, the ground's else.
pub struct EtherWoods<'a> {
    pub under: &'a GroundWoods<'a>,
}

impl EtherWoods<'_> {
    pub fn height_map_value(&self, x: i32, y: i32) -> u8 {
        if in_ether_law(x, y) {
            ether_height_byte(x, y)
        } else {
            self.under.height_map_value(x, y)
        }
    }

    pub fn large_map_data(&self, x: i32, y: i32) -> [[u8; 5]; 5] {
        if in_ether_law(x, y) {
            ether_large_map(x, y)
        } else {
            self.under.large_map_data(x, y)
        }
    }
}

impl HeightSource for EtherWoods<'_> {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        small_window_of(|x, y| self.height_map_value(x, y), x, y, dim)
    }

    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        large_window_of(|x, y| self.large_map_data(x, y), x, y, dim)
    }

    fn height(&self, x: i32, y: i32) -> u8 {
        self.height_map_value(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_isles_near_a_pixel_and_their_goods_are_the_seas() {
        // ethericSea.js islesNear over these pixels: the count, the nearest keys and kinds, the first wild isles' goods
        let key = |c: (i32, i32)| format!("{},{}", c.0, c.1);
        let good = |i: &Isle| i.good.map(|g| ETHER_GOODS[g]);
        for (x, y, r, n, first, wild) in [
            (
                8068.0,
                -5185.0,
                40.0,
                20,
                ["800,249", "800,248", "799,250", "799,251"],
                [("798,252", "starglass"), ("796,249", "starglass"), ("799,253", "etheramber")],
            ),
            (
                3000.0,
                -5000.0,
                30.0,
                13,
                ["293,268", "294,268", "295,268", "294,266"],
                [("294,266", "voidsilk"), ("292,269", "starglass"), ("291,267", "starglass")],
            ),
        ] {
            let l = isles_near(x, y, r);
            assert_eq!(l.len(), n, "{x},{y}");
            assert_eq!(l.iter().take(4).map(|(c, _)| key(*c)).collect::<Vec<_>>(), first, "{x},{y}");
            let w: Vec<_> = l
                .iter()
                .filter(|(_, i)| i.kind == Kind::Wild)
                .take(3)
                .map(|(c, i)| (key(*c), good(i).unwrap()))
                .collect();
            assert_eq!(w, wild.map(|(k, g)| (k.to_string(), g)), "{x},{y}");
            assert!(l.iter().all(|(_, i)| i.good.is_some() == (i.kind == Kind::Wild)));
        }
        let one = isles_near(7140.0, -7304.0, 3.0);
        assert_eq!((one.len(), good(&one[0].1)), (1, Some("voidsilk")));
    }

    #[test]
    fn veilhaven_stands_in_its_cell() {
        let h = isle_of_cell(HAVEN_CELL.0, HAVEN_CELL.1).unwrap();
        assert_eq!((h.kind, h.r, h.peak, h.climate), (Kind::Port, 1.0, 12.0, climates::SUBTROPICAL));
        assert_eq!((h.px, h.py), (X0 + HAVEN_CELL.0 * 10 + 4, Y0 + HAVEN_CELL.1 * 10 + 5));
        assert!(isle_of_cell(0, 5).is_none(), "the edge cells are open water");
        assert!(isle_of_cell(HAVEN_CELL.0 + 1, 5).is_none(), "past the haven is the Veil's water");
    }

    #[test]
    fn the_sea_is_mostly_water_with_isles() {
        let (mut land, mut n) = (0, 0);
        for y in (Y0..Y1).step_by(7) {
            for x in (X0..X1).step_by(13) {
                n += 1;
                land += (ether_height_byte(x, y) > 0) as i32;
            }
        }
        assert!(land > 0 && land * 20 < n, "{land} of {n}");
        assert_eq!(ether_climate(0, 0, || 7), 7);
        assert_eq!(ether_climate(X0, Y0, || 7), climates::OCEAN);
    }
}
