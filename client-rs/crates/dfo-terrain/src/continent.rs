//! The ground past the Bay: src/world/tamriel/tamrielGround.js groundWoods (the Bay's WOODS.WLD with the continent
//! round it: the seam, the blend, the large map's law) and the climates (groundClimateIndex).
//!
//! **Departure:** the continent's per-pixel bytes (tamrielHeightByte, tamrielClimateAt, rumareBasin) come from a bake,
//! [`Continent`], not a port of what makes them (the trace of TMAP00I0.IMG and TAMRIEL2.IMG, the fit, the relief, the
//! biomes, the land's rows). conformance/assets/world.mjs writes it with the JS; it is derived from ARENA2, so it lives
//! in a cache outside the repo ([`default_path`]). The Eltheric Ocean (src/world/ethericSea.js etherWoods) is not composed here.

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_assets::maps::{climates, MapsFile};
use dfo_assets::woods::WoodsFile;

use crate::sampler::{cubic, BASE_HEIGHT_SCALE, EXTRA_NOISE_SCALE, MAX_TERRAIN_HEIGHT, NOISE_MAP_SCALE};
use crate::{in_bay, HeightSource};

/// src/world/roadsProducer.js WATER_BYTE + 1: the least any land past the Bay stands.
pub const SHORE_BYTE: u8 = 6;
/// Pixels past the Bay's edge that answer the Bay's own clamped read.
pub const SEAM_PX: i32 = 2;
/// The continent's bytes blend in from the edge's over this many pixels after the seam.
pub const BLEND_PX: i32 = 12;

/// LARGE_LAW: WOODS.WLD's large map as a law of its small byte.
const GAIN: f64 = 1.18;
const KNEE: f64 = 85.0;
const TOP: f64 = 109.0;
const BYTE_TOP: f64 = 180.0;

/// The bake's file: $DFO_CONTINENT, else $XDG_CACHE_HOME/dfo/continent.bin, else ~/.cache/dfo/continent.bin.
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("DFO_CONTINENT") {
        return PathBuf::from(p);
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    cache.join("dfo").join("continent.bin")
}

/// The continent's baked bytes over its frame, in the Bay's own pixel coordinates (negative west and north of it).
pub struct Continent {
    pub x0: i32,
    pub y0: i32,
    pub w: usize,
    pub h: usize,
    /// The Bay's fit on the picture the bake was made with: origin (Tamriel pixels) and Bay pixels a picture unit.
    pub fit: (f64, f64, f64),
    heights: Vec<u8>,
    climates: Vec<u8>,
    basin: HashMap<(i32, i32), f64>,
}

const MAGIC: &[u8; 8] = b"DFOCONT1";

impl Continent {
    /// Reads a bake (the layout world.mjs writes: header, heights, climates, then the basin's sparse cells).
    pub fn from_bytes(b: &[u8]) -> Result<Self, String> {
        if b.len() < 52 || &b[..8] != MAGIC {
            return Err("not a continent bake".into());
        }
        let i32_at = |o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
        let f64_at = |o: usize| f64::from_le_bytes(b[o..o + 8].try_into().unwrap());
        let (w, h, n) = (u32_at(16), u32_at(20), u32_at(48));
        // a corrupt header must not overflow the sizes it names
        let at = w.checked_mul(h).and_then(|wh| wh.checked_mul(2)).and_then(|v| v.checked_add(52));
        let end = at.zip(n.checked_mul(16)).and_then(|(a, c)| a.checked_add(c));
        let (Some(at), Some(end)) = (at, end) else { return Err("a continent bake's header is corrupt".into()) };
        if b.len() != end {
            return Err(format!("a continent bake of {} bytes, {end} expected", b.len()));
        }
        let basin = (0..n).map(|k| ((i32_at(at + k * 16), i32_at(at + k * 16 + 4)), f64_at(at + k * 16 + 8))).collect();
        Ok(Self {
            x0: i32_at(8),
            y0: i32_at(12),
            w,
            h,
            fit: (f64_at(24), f64_at(32), f64_at(40)),
            heights: b[52..52 + w * h].to_vec(),
            climates: b[52 + w * h..at].to_vec(),
            basin,
        })
    }

    /// Reads the bake at [`default_path`].
    pub fn load_default() -> Result<Self, String> {
        let p = default_path();
        let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Self::from_bytes(&b)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && (i as usize) < self.w && (j as usize) < self.h).then(|| j as usize * self.w + i as usize)
    }

    /// tamrielHeightByte: the continent's own byte at a pixel (0 at sea and off the frame).
    pub fn height_byte(&self, x: i32, y: i32) -> u8 {
        self.index(x, y).map_or(0, |i| self.heights[i])
    }

    /// tamrielClimateAt: the continent's climate at a pixel (the Ocean's off the frame).
    pub fn climate(&self, x: i32, y: i32) -> i32 {
        self.index(x, y).map_or(climates::OCEAN, |i| self.climates[i] as i32)
    }

    /// rumareBasin: how far the land about the Imperial City is let down toward the shore, 0..1.
    pub fn basin(&self, x: i32, y: i32) -> f64 {
        self.basin.get(&(x, y)).copied().unwrap_or(0.0)
    }
}

/// bayEdgeDistance: pixels past the Bay's edge, Chebyshev (0 on the Bay).
pub fn bay_edge_distance(x: i32, y: i32) -> i32 {
    // BAY-OWN: the distance is measured from the Bay's own rectangle
    0.max(-x).max(x - 999).max(-y).max(y - 499)
}

/// largeOfByte: the large map's cell for a (fractional) small byte, 0 at sea.
pub fn large_of_byte(b: f64) -> f64 {
    if b.is_nan() || b <= 0.0 {
        return 0.0;
    }
    if b <= KNEE {
        return GAIN * b;
    }
    if b <= TOP {
        return GAIN * KNEE + ((TOP - GAIN * KNEE) * (b - KNEE)) / (TOP - KNEE);
    }
    let h0 = (BASE_HEIGHT_SCALE + NOISE_MAP_SCALE) * TOP;
    let h1 = MAX_TERRAIN_HEIGHT - EXTRA_NOISE_SCALE - NOISE_MAP_SCALE;
    let h = h0 + (h1 - h0) * ((b - TOP) / (BYTE_TOP - TOP)).min(1.0);
    0f64.max((h - BASE_HEIGHT_SCALE * b) / NOISE_MAP_SCALE)
}

/// JS's `Math.round` for the values here (finite, never negative), stored into a Uint8Array (mod 256).
pub(crate) fn round_u8(v: f64) -> u8 {
    ((v + 0.5).floor() as i64).rem_euclid(256) as u8
}

/// tamrielLargeMap: the 5 x 5 large map (`[x][y]`, x east, y south) of a pixel past the Bay.
pub fn tamriel_large_map(c: &Continent, x: i32, y: i32) -> [[u8; 5]; 5] {
    let mut data = [[0u8; 5]; 5];
    if c.height_byte(x, y) == 0 {
        return data;
    }
    let keep = 1.0 - c.basin(x, y);
    let mut win = [0f64; 36];
    for j in 0..6 {
        for i in 0..6 {
            win[j * 6 + i] = c.height_byte(x - 2 + i as i32, y - 2 + j as i32) as f64;
        }
    }
    let b = |i: i32, j: i32| win[((j + 2) * 6 + i + 2) as usize];
    for (ix, col) in data.iter_mut().enumerate() {
        let fx = (ix as f64 - 2.0) / 3.0;
        let xx = fx.floor();
        let tx = fx - xx;
        let xx = xx as i32;
        for (iy, cell) in col.iter_mut().enumerate() {
            let fy = (iy as f64 - 2.0) / 3.0;
            let yy = fy.floor();
            let ty = fy - yy;
            let yy = yy as i32;
            let row = |r: i32| cubic(b(xx - 1, r), b(xx, r), b(xx + 1, r), b(xx + 2, r), tx);
            *cell = round_u8(keep * large_of_byte(cubic(row(yy + 2), row(yy + 1), row(yy), row(yy - 1), 1.0 - ty)));
        }
    }
    data
}

/// groundWoods getHeightMapValue over `edge`, the Bay's own (clamped) byte at (x, y): that byte on the Bay and in the
/// seam, the continent's blended in past it.
pub fn ground_height_byte(edge: u8, continent: &Continent, x: i32, y: i32) -> u8 {
    let d = bay_edge_distance(x, y);
    if d <= SEAM_PX {
        return edge;
    }
    let t = ((d - SEAM_PX) as f64 / BLEND_PX as f64).min(1.0);
    let own = continent.height_byte(x, y);
    let b = round_u8(edge as f64 * (1.0 - t) + own as f64 * t);
    if own > 0 {
        b.max(SHORE_BYTE)
    } else {
        b
    }
}

/// groundWoods: the Bay's WOODS.WLD with the continent round it, as a [`HeightSource`].
pub struct GroundWoods<'a> {
    pub bay: &'a WoodsFile<'a>,
    pub continent: &'a Continent,
}

impl GroundWoods<'_> {
    /// getHeightMapValue: the Bay's (clamped) byte on the Bay and in the seam, the continent's blended in past it.
    pub fn height_map_value(&self, x: i32, y: i32) -> u8 {
        ground_height_byte(self.bay.height_map_value(x, y), self.continent, x, y)
    }

    /// getLargeMapData: `[x][y]` as WoodsFile shapes it.
    pub fn large_map_data(&self, x: i32, y: i32) -> [[u8; 5]; 5] {
        let d = bay_edge_distance(x, y);
        if d <= SEAM_PX {
            return self.bay.large_map_data(x, y);
        }
        let own = tamriel_large_map(self.continent, x, y);
        if d >= SEAM_PX + BLEND_PX {
            return own;
        }
        let edge = self.bay.large_map_data(x, y);
        let t = (d - SEAM_PX) as f64 / BLEND_PX as f64;
        let mut out = [[0u8; 5]; 5];
        for i in 0..5 {
            for j in 0..5 {
                out[i][j] = round_u8(edge[i][j] as f64 * (1.0 - t) + own[i][j] as f64 * t);
            }
        }
        out
    }

    /// groundClimateIndex: the Bay's CLIMATE.PAK on the Bay, the continent's past it.
    pub fn climate(&self, maps: &MapsFile, x: i32, y: i32) -> i32 {
        if in_bay(x, y) {
            maps.climate_index(x, y)
        } else {
            self.continent.climate(x, y)
        }
    }
}

/// WoodsFile.getHeightMapValuesRange1Dim over a composed per-pixel read.
pub(crate) fn small_window_of(at: impl Fn(i32, i32) -> u8, x: i32, y: i32, dim: usize) -> Vec<u8> {
    let mut dst = vec![0; dim * dim];
    for j in 0..dim {
        for i in 0..dim {
            dst[i + j * dim] = at(x + i as i32, y + j as i32);
        }
    }
    dst
}

/// WoodsFile.getLargeHeightMapValuesRange over a composed per-pixel read (`[x][y]` as WoodsFile shapes it).
pub(crate) fn large_window_of(at: impl Fn(i32, i32) -> [[u8; 5]; 5], x: i32, y: i32, dim: usize) -> Vec<u8> {
    let side = dim * 3;
    let mut dst = vec![0; side * side];
    for j in 0..dim {
        for i in 0..dim {
            let src = at(x + i as i32, y - j as i32);
            for iy in 1..4 {
                for ix in 1..4 {
                    dst[(j * 3 + iy - 1) * side + (i * 3 + ix - 1)] = src[ix][4 - iy];
                }
            }
        }
    }
    dst
}

impl HeightSource for GroundWoods<'_> {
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
    fn edge_distance_is_chebyshev_off_the_bay() {
        assert_eq!(bay_edge_distance(500, 250), 0);
        assert_eq!(bay_edge_distance(-3, 250), 3);
        assert_eq!(bay_edge_distance(1004, -7), 7);
        assert_eq!(bay_edge_distance(999, 499), 0);
    }

    #[test]
    fn large_law_pieces_meet() {
        assert_eq!(large_of_byte(0.0), 0.0);
        assert_eq!(large_of_byte(-1.0), 0.0);
        assert!((large_of_byte(85.0) - 100.3).abs() < 1e-9);
        assert!((large_of_byte(109.0) - 109.0).abs() < 1e-9);
        // past the top it runs on continuously from the top's height
        assert!((large_of_byte(109.0 + 1e-9) - 109.0).abs() < 1e-6);
        assert!(large_of_byte(180.0) < large_of_byte(109.0));
    }

    #[test]
    fn a_bake_round_trips_and_answers_sea_off_its_frame() {
        let (w, h) = (3usize, 2usize);
        let mut b = MAGIC.to_vec();
        for v in [-5i32, -7] {
            b.extend(v.to_le_bytes());
        }
        for v in [w as u32, h as u32] {
            b.extend(v.to_le_bytes());
        }
        for v in [589.0f64, 883.5, 15.5] {
            b.extend(v.to_le_bytes());
        }
        b.extend(1u32.to_le_bytes());
        b.extend([1, 2, 3, 4, 5, 6]);
        b.extend([231, 231, 224, 223, 223, 226]);
        b.extend((-4i32).to_le_bytes());
        b.extend((-6i32).to_le_bytes());
        b.extend(0.25f64.to_le_bytes());
        let c = Continent::from_bytes(&b).unwrap();
        assert_eq!((c.height_byte(-5, -7), c.height_byte(-3, -6), c.height_byte(-2, -7)), (1, 6, 0));
        assert_eq!((c.climate(-3, -7), c.climate(0, 0)), (224, climates::OCEAN));
        assert_eq!((c.basin(-4, -6), c.basin(-5, -7)), (0.25, 0.0));
        assert!(Continent::from_bytes(&b[..b.len() - 1]).is_err());
    }
}
