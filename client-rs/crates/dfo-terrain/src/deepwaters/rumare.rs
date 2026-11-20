//! Port of src/world/rumareWaters.js: the Imperial City's lake is the sea's. Where the Waterfront canal stands
//! ([`waterfront_canal`], src/world/tamriel/tamrielLand.js waterfrontCanal), a point of the city's span the plan's own
//! land law calls water is the sea at the sea's height ([`Rumare::sea_at`]), the rest of the span is the city's land
//! ([`Rumare::land_height`]), and the land round the span eases down to the shore ([`Rumare::basin`]).
//!
//! The plan's land law (src/world/imperialCity.js imperialLand) lives with the city's makers in dfo-scene, which this
//! crate does not reach: the caller hands it in as [`Rumare::land`].

use dfo_js::jsmath::hypot2;
use dfo_motor::camera::pow;

use crate::tamriel_land::{Fit, LandLaw, IMPERIAL_ID};

/// Metres a map pixel.
const PIXEL_M: f64 = 819.2;
/// src/world/imperialCity.js IMPERIAL_SPAN: the city's slices a side.
pub const IMPERIAL_SPAN: i32 = 25;
/// The span's half in map pixels, either side of its centre pixel.
const R: i32 = (IMPERIAL_SPAN - 1) / 2;
/// The span's half in metres, from its centre pixel's middle.
const HALF_M: f64 = (IMPERIAL_SPAN as f64 * PIXEL_M) / 2.0;
/// src/world/imperialCity.js IMPERIAL.isle, .lake and .mouth: City Isle's shore, the lake's far shore and the
/// Waterfront mouth's half width, in metres.
pub const IMPERIAL_ISLE: f64 = 7900.0;
pub const IMPERIAL_LAKE: f64 = 10000.0;
pub const IMPERIAL_MOUTH: f64 = 1228.8;

/// RUMARE_BASIN: how many pixels past the span the land eases back to its own (`ramp`), on a superellipse of power `p`.
pub const BASIN_RAMP: f64 = 10.0;
pub const BASIN_P: f64 = 4.0;

/// RUMARE_LANDING: Talos Bridge's landing apron in the city's metres, level with the city's land and banked into the far
/// shore's rise over `bank`.
pub const LANDING_X0: f64 = -10060.8;
pub const LANDING_X1: f64 = -9984.0;
pub const LANDING_Z0: f64 = -32.0;
pub const LANDING_Z1: f64 = 32.0;
pub const LANDING_BANK: f64 = 12.8;

/// The samples' side (src/world/terrain/terrainSampler.js HEIGHTMAP_DIMENSION): a pixel's vertices 0..128.
const H: usize = 129;

/// src/world/tamriel/tamrielGeography.js WATERFRONT_CANAL: the city's picture pixel, its span, the canal's half width
/// and how far south it may reach for the sea, in map pixels.
pub const CANAL_CITY_AT: [f64; 2] = [171.0, 99.0];
pub const CANAL_SPAN: i32 = 25;
pub const CANAL_HALF: i32 = 1;
pub const CANAL_REACH: i32 = 24;

/// waterfrontCanal's record: the canal's pixels (`x0..=x1`, `y0..=y1`), their corners on the picture, and the city's
/// centre pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canal {
    pub x0: i32,
    pub x1: i32,
    pub y0: i32,
    pub y1: i32,
    pub p0: f64,
    pub p1: f64,
    pub q0: f64,
    pub q1: f64,
    pub cx: i32,
    pub cy: i32,
}

/// waterfrontCanal: the canal cut from the Imperial City's south edge to the first water south of it, on the trace's
/// land law and the fit. None where the span is not all the city's province, or the water is at its edge already, or
/// none is within reach.
pub fn waterfront_canal(law: &LandLaw, fit: &Fit) -> Option<Canal> {
    let r = (CANAL_SPAN - 1) / 2;
    let id = IMPERIAL_ID as i32;
    let id_at = |bx: i32, by: i32| -> i32 {
        if crate::in_bay(bx, by) {
            return -1;
        }
        let (qx, qy) = fit.bay_to_picture(bx as f64 + 0.5, by as f64 + 0.5);
        law.label_at(qx, qy) as i32
    };
    let (ax, ay) = fit.picture_to_bay(CANAL_CITY_AT[0] + 0.5, CANAL_CITY_AT[1] + 0.5);
    let (cx, cy) = (ax.floor() as i32, ay.floor() as i32);
    for dy in -r..=r {
        for dx in -r..=r {
            if id_at(cx + dx, cy + dy) != id {
                return None;
            }
        }
    }
    for y in cy + r + 1..=cy + r + CANAL_REACH {
        if (-CANAL_HALF..=CANAL_HALF).any(|dx| id_at(cx + dx, y) != 0) {
            continue;
        }
        if y == cy + r + 1 {
            return None;
        }
        let (x0, x1, y0, y1) = (cx - CANAL_HALF, cx + CANAL_HALF, cy + r + 1, y - 1);
        let (p0, q0) = fit.bay_to_picture(x0 as f64, y0 as f64);
        let (p1, q1) = fit.bay_to_picture(x1 as f64 + 1.0, y1 as f64 + 1.0);
        return Some(Canal { x0, x1, y0, y1, p0, p1, q0, q1, cx, cy });
    }
    None
}

/// A slice's location rect in tile space, as src/world/terrain/terrainTiles.js setLocationTiles answers a capital's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliceRect {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

/// smoothstep over 0..1.
fn smooth(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// How far a point (the city's metres) stands outside the landing's apron: 0 on it.
fn landing_reach(x: f64, z: f64) -> f64 {
    hypot2((LANDING_X0 - x).max(0.0).max(x - LANDING_X1), (LANDING_Z0 - z).max(0.0).max(z - LANDING_Z1))
}

/// rumareFlatAt: whether the city's ground at a point (its metres) is its land's own level - inside the lake's far
/// shore, or on the landing's apron - and not the far shore's rise.
pub fn rumare_flat_at(x: f64, z: f64) -> bool {
    hypot2(x, z) <= IMPERIAL_LAKE || landing_reach(x, z) == 0.0
}

/// rumareCity: the Imperial City where its canal stands, with the plan's land law (`land(x, z)`, the city's metres,
/// x east and z south of its centre pixel's middle).
#[derive(Clone, Copy)]
pub struct Rumare {
    pub cx: i32,
    pub cy: i32,
    pub land: fn(f64, f64) -> bool,
}

impl Rumare {
    /// The city at the canal's centre pixel.
    pub fn at(canal: &Canal, land: fn(f64, f64) -> bool) -> Rumare {
        Rumare { cx: canal.cx, cy: canal.cy, land }
    }

    /// A Bay point (fractional) in the city's metres.
    fn metres(&self, bx: f64, by: f64) -> (f64, f64) {
        ((bx - self.cx as f64 - 0.5) * PIXEL_M, (by - self.cy as f64 - 0.5) * PIXEL_M)
    }

    fn on_span(&self, px: i32, py: i32) -> bool {
        (px - self.cx).abs() <= R && (py - self.cy).abs() <= R
    }

    /// rumareSlice: is a Bay pixel one of the city's span's.
    pub fn slice(&self, px: i32, py: i32) -> bool {
        self.on_span(px, py)
    }

    /// rumareSeaAt: is a Bay point (fractional; x east, y south) the city's water that is the sea's - on its span and no
    /// land by the plan's law.
    pub fn sea_at(&self, bx: f64, by: f64) -> bool {
        let (x, z) = self.metres(bx, by);
        if x.abs() > HALF_M || z.abs() > HALF_M {
            return false;
        }
        !(self.land)(x, z)
    }

    /// rumareSeaPixel: is a Bay pixel's middle the city's sea.
    pub fn sea_pixel(&self, px: i32, py: i32) -> bool {
        self.sea_at(px as f64 + 0.5, py as f64 + 0.5)
    }

    /// rumareSliceAllLand: is a slice all the city's land by the law alone - wholly inside City Isle's shore, or wholly
    /// past the lake's far shore clear of the Waterfront's mouth, a metre's margin either side. False off the span.
    pub fn slice_all_land(&self, px: i32, py: i32) -> bool {
        if !self.on_span(px, py) {
            return false;
        }
        let x0 = (px as f64 - self.cx as f64 - 0.5) * PIXEL_M;
        let x1 = x0 + PIXEL_M;
        let z0 = (py as f64 - self.cy as f64 - 0.5) * PIXEL_M;
        let z1 = z0 + PIXEL_M;
        let side = |a0: f64, a1: f64| {
            if a0 > 0.0 {
                a0
            } else if a1 < 0.0 {
                a1
            } else {
                0.0
            }
        };
        let near = hypot2(side(x0, x1), side(z0, z1));
        let far = hypot2(x0.abs().max(x1.abs()), z0.abs().max(z1.abs()));
        if far < IMPERIAL_ISLE - 1.0 {
            return true;
        }
        let mouth = z1 > 0.0 && x0 < IMPERIAL_MOUTH && x1 > -IMPERIAL_MOUTH;
        near > IMPERIAL_LAKE + 1.0 && !mouth
    }

    /// rumareSeaGrid: the city's sea at every vertex of a slice, 1 sea and 0 else, `x * 129 + y` (y north), the vertex
    /// at the Bay point (px + x / 128, py + 1 - y / 128). None off the span.
    pub fn sea_grid(&self, px: i32, py: i32) -> Option<Vec<u8>> {
        if !self.on_span(px, py) {
            return None;
        }
        let mut out = vec![0u8; H * H];
        let d = (H - 1) as f64;
        for x in 0..H {
            let gx = (px as f64 + x as f64 / d - self.cx as f64 - 0.5) * PIXEL_M;
            if gx.abs() > HALF_M {
                continue;
            }
            for y in 0..H {
                let gz = (py as f64 + 1.0 - y as f64 / d - self.cy as f64 - 0.5) * PIXEL_M;
                if gz.abs() <= HALF_M && !(self.land)(gx, gz) {
                    out[x * H + y] = 1;
                }
            }
        }
        Some(out)
    }

    /// rumareLandHeight: the city's land at a Bay point of its span off its sea - `land` inside the lake's far shore,
    /// rising past it to `natural` at the span's edge (smoothstepped), level again on Talos Bridge's landing. Off the span:
    /// `natural`.
    pub fn land_height(&self, bx: f64, by: f64, land: f64, natural: f64) -> f64 {
        let (x, z) = self.metres(bx, by);
        let e = HALF_M - x.abs().max(z.abs());
        if e < 0.0 {
            return natural;
        }
        let r = hypot2(x, z) - IMPERIAL_LAKE;
        let side = if z > 0.0 { x.abs() - IMPERIAL_MOUTH } else { f64::INFINITY };
        let s = r.min(side);
        if r <= 0.0 || s <= 0.0 {
            return land;
        }
        let rise = land + (natural - land).max(0.0) * smooth(s / (s + e));
        let d = landing_reach(x, z);
        if d >= LANDING_BANK {
            rise
        } else {
            land + (rise - land) * smooth(d / LANDING_BANK)
        }
    }

    /// rumareMouthPixel: the span's south edge where the Waterfront's mouth crosses it.
    pub fn mouth_pixel(&self, px: i32, py: i32) -> bool {
        py - self.cy == R && ((px - self.cx).abs() as f64) <= dfo_js::round(IMPERIAL_MOUTH / PIXEL_M - 0.5)
    }

    /// rumareBasin: the share (1 on the span, easing to 0 over [`BASIN_RAMP`] pixels past it) by which a Bay pixel's land
    /// is let down toward the shore.
    pub fn basin(&self, px: i32, py: i32) -> f64 {
        let ex = ((px - self.cx).abs() - R).max(0) as f64;
        let ey = ((py - self.cy).abs() - R).max(0) as f64;
        if ex > BASIN_RAMP || ey > BASIN_RAMP {
            return 0.0;
        }
        let d = pow(pow(ex, BASIN_P) + pow(ey, BASIN_P), 1.0 / BASIN_P);
        if d >= BASIN_RAMP {
            0.0
        } else {
            1.0 - smooth(d / BASIN_RAMP)
        }
    }

    /// rumareSliceRect: a slice's location rect - its rim (`rim` tiles) on the span's outer sides, a town's clearance past
    /// the pixel's edge on its inner ones. None off the span.
    pub fn slice_rect(&self, px: i32, py: i32, rim: i32) -> Option<SliceRect> {
        if !self.on_span(px, py) {
            return None;
        }
        let (w, e, n, s) = (px - self.cx == -R, px - self.cx == R, py - self.cy == -R, py - self.cy == R);
        let (d, clear) = (128, 3);
        Some(SliceRect {
            x_min: if w { rim } else { -clear },
            x_max: if e { d - rim } else { d - 1 + clear },
            y_min: if s { rim } else { -clear },
            y_max: if n { d - rim } else { d - 1 + clear },
        })
    }
}
