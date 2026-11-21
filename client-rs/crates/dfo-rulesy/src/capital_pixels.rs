//! `src/world/tamrielCapitals.js`: where each capital stands past the Bay on the trace and the fit. A capital's pixel
//! ([`capital_pixel`]) is the nearest to its picture point, ring by ring out to CAPITAL_REACH, whose span is all its
//! province's land (a shore capital's sea slices the sea, the sides its plan's water faces the sea along their whole
//! edge, [`span_side_bytes`]). [`CapitalPixels`] keeps every capital's pixel and answers `capitalOnPixel`,
//! `capitalCentrePixel`, `capitalSpanPixels` and `imperialOutskirts`.
//!
//! The province under a Bay pixel is `provinceKeyBeyondBay` ([`ProvinceBeyond`]): the trace's land law (dfo-terrain
//! `LandLaw`) with the Waterfront canal cut out (`waterfrontCanal`, dfo-terrain `deepwaters::rumare`). The capitals'
//! plans, blocks and gates are dfo-scene's (`places::CAPITALS`) and dfo-rulesr's; only what places a capital is here.

use dfo_motor::jsmath::hypot2;
use dfo_rulest::places::CITIES;
use dfo_terrain::deepwaters::rumare::{waterfront_canal, Canal};
use dfo_terrain::in_bay;
use dfo_terrain::tamriel_land::{Fit, LandLaw};

/// How far, Bay pixels, a capital looks from its point for its own province's land.
pub const CAPITAL_REACH: i32 = 320;
/// src/world/imperialCity.js IMPERIAL_SPAN and IMPERIAL_OUTSKIRTS.
pub const IMPERIAL_SPAN: i32 = 25;
pub const IMPERIAL_OUTSKIRTS: f64 = 2.0 * IMPERIAL_SPAN as f64;

/// capitalDims: a capital's span `w` x `h`, its own slice at (`mx`, `my`), and the slices that are its harbour's sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dims {
    pub w: i32,
    pub h: i32,
    pub mx: i32,
    pub my: i32,
    pub sea: &'static [i32],
}

/// What places a capital (CAPITALS): its key, its city's name (its point is CITIES'), its province, whether it
/// stands on the shore, its span, and the sides its plan's water faces (`sea`; none: any side for a shore capital).
#[derive(Clone, Copy, Debug)]
pub struct CapitalSite {
    pub key: &'static str,
    pub name: &'static str,
    pub province: &'static str,
    pub shore: bool,
    pub dims: Dims,
    pub sea: Option<&'static [char]>,
}

const ONE: Dims = Dims { w: 1, h: 1, mx: 0, my: 0, sea: &[] };
/// SEA_SOUTH: a shore capital whose harbour faces the south - its land pixel and the sea pixel off it.
const SEA_SOUTH: Dims = Dims { w: 1, h: 2, mx: 0, my: 0, sea: &[1] };
const IC: Dims = Dims { w: IMPERIAL_SPAN, h: IMPERIAL_SPAN, mx: 12, my: 12, sea: &[] };

const fn site(
    key: &'static str,
    name: &'static str,
    province: &'static str,
    shore: bool,
    dims: Dims,
    sea: Option<&'static [char]>,
) -> CapitalSite {
    CapitalSite { key, name, province, shore, dims, sea }
}

/// CAPITALS in their order (the ordinal `k`).
pub const CAPITALS: [CapitalSite; 7] = [
    site("imperial-city", "Imperial City", "Imperial", false, IC, None),
    site("solitude", "Solitude", "Skyrim", true, ONE, Some(&['N', 'W'])),
    site("mournhold", "Mournhold", "Morrowind", false, ONE, None),
    site("alinor", "Alinor", "Sumurset", true, SEA_SOUTH, Some(&['S'])),
    site("falinesti", "Falinesti", "Valenwood", false, ONE, None),
    site("torval", "Torval", "Elsweyr", true, SEA_SOUTH, Some(&['S'])),
    site("helstrom", "Helstrom", "BlackMarsh", false, ONE, None),
];

impl CapitalSite {
    /// cityAt: its point on the picture, its city's in CITIES.
    pub fn at(&self) -> [f64; 2] {
        CITIES.iter().find(|c| c.name == self.name).map_or([f64::NAN, f64::NAN], |c| c.at)
    }
}

/// provinceKeyBeyondBay on a trace and a fit: the trace's province under a Bay pixel's centre, None on the Bay, at sea
/// or on the Waterfront canal.
pub struct ProvinceBeyond<'a> {
    pub law: &'a LandLaw,
    pub fit: Fit,
    pub canal: Option<Canal>,
}

impl<'a> ProvinceBeyond<'a> {
    pub fn new(law: &'a LandLaw, fit: Fit) -> Self {
        Self { law, fit, canal: waterfront_canal(law, &fit) }
    }

    pub fn at(&self, px: i32, py: i32) -> Option<&'static str> {
        if in_bay(px, py) {
            return None;
        }
        let (qx, qy) = self.fit.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
        if let Some(c) = self.canal {
            if qx >= c.p0 && qx < c.p1 && qy >= c.q0 && qy < c.q1 {
                return None;
            }
        }
        self.law.province_key_at(qx, qy)
    }
}

/// spanSideBytes: the heights a side of the span (x0, y0) w x h is laid from - the north edge the row above it from
/// the column before, the west edge the column before from the row above, the south and east edges its own last row
/// and column from the corner before.
pub fn span_side_bytes(x0: i32, y0: i32, w: i32, h: i32, side: char) -> Vec<(i32, i32)> {
    match side {
        'N' | 'S' => {
            let y = if side == 'N' { y0 - 1 } else { y0 + h - 1 };
            (x0 - 1..=x0 + w - 1).map(|x| (x, y)).collect()
        }
        _ => {
            let x = if side == 'W' { x0 - 1 } else { x0 + w - 1 };
            (y0 - 1..=y0 + h - 1).map(|y| (x, y)).collect()
        }
    }
}

/// capitalPixel: the capital's centre pixel on the trace and the fit, or None where none is in reach.
/// `province` is provinceKeyBeyondBay; `to_bay` is pictureToBay.
pub fn capital_pixel(
    cap: &CapitalSite,
    to_bay: impl Fn(f64, f64) -> (f64, f64),
    province: impl Fn(i32, i32) -> Option<&'static str>,
) -> Option<(i32, i32)> {
    let [ax, ay] = cap.at();
    let (x, y) = to_bay(ax + 0.5, ay + 0.5);
    let d = cap.dims;
    let sea_at = |bx: i32, by: i32| !in_bay(bx, by) && province(bx, by).is_none();
    let land = |bx: i32, by: i32| !in_bay(bx, by) && province(bx, by) == Some(cap.province);
    let ok = |bx: i32, by: i32| {
        for sy in 0..d.h {
            for sx in 0..d.w {
                let (px, py) = (bx + sx - d.mx, by + sy - d.my);
                let fails = if d.sea.contains(&(sy * d.w + sx)) { !sea_at(px, py) } else { !land(px, py) };
                if fails {
                    return false;
                }
            }
        }
        let wet =
            |side: char| span_side_bytes(bx - d.mx, by - d.my, d.w, d.h, side).iter().all(|&(px, py)| sea_at(px, py));
        match cap.sea {
            Some(sides) => sides.iter().all(|&s| wet(s)),
            None => !cap.shore || ['N', 'S', 'W', 'E'].into_iter().any(wet),
        }
    };
    let (fx, fy) = (x.floor() as i32, y.floor() as i32);
    if ok(fx, fy) {
        return Some((fx, fy));
    }
    for r in 1..=CAPITAL_REACH {
        let mut at = None;
        let mut bd = f64::INFINITY;
        for dy in -r..=r {
            let step = if dy.abs() == r { 1 } else { 2 * r };
            let mut dx = -r;
            while dx <= r {
                let dd = hypot2(f64::from(fx + dx) + 0.5 - x, f64::from(fy + dy) + 0.5 - y);
                if dd < bd && ok(fx + dx, fy + dy) {
                    bd = dd;
                    at = Some((fx + dx, fy + dy));
                }
                dx += step;
            }
        }
        if at.is_some() {
            return at;
        }
    }
    None
}

/// A capital standing on a pixel (capitalOnPixel): its ordinal, the slice's index (sy * w + sx), the slice, and the
/// capital's centre pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnPixel {
    pub k: usize,
    pub s: i32,
    pub slice: (i32, i32),
    pub centre: (i32, i32),
}

/// Every capital's pixel on one trace and fit (the JS keeps it a fit and a land).
pub struct CapitalPixels {
    pub pixels: Vec<Option<(i32, i32)>>,
}

impl CapitalPixels {
    pub fn new(fit: &Fit, province: impl Fn(i32, i32) -> Option<&'static str>) -> Self {
        let pixels = CAPITALS.iter().map(|c| capital_pixel(c, |x, y| fit.picture_to_bay(x, y), &province)).collect();
        Self { pixels }
    }

    /// capitalCentrePixel.
    pub fn centre_pixel(&self, k: usize) -> Option<(i32, i32)> {
        self.pixels.get(k).copied().flatten()
    }

    /// capitalOnPixel: the first capital in CAPITALS' order whose span holds the pixel.
    pub fn on_pixel(&self, px: i32, py: i32) -> Option<OnPixel> {
        self.pixels.iter().enumerate().find_map(|(k, p)| {
            let (cx, cy) = (*p)?;
            let d = CAPITALS[k].dims;
            let (sx, sy) = (px - cx + d.mx, py - cy + d.my);
            ((0..d.w).contains(&sx) && (0..d.h).contains(&sy)).then_some(OnPixel {
                k,
                s: sy * d.w + sx,
                slice: (sx, sy),
                centre: (cx, cy),
            })
        })
    }

    /// capitalSpanPixels: every slice's pixel of a capital, rows north to south; none for a capital with no pixel.
    pub fn span_pixels(&self, k: usize) -> Vec<(i32, i32)> {
        let Some((cx, cy)) = self.centre_pixel(k) else { return Vec::new() };
        let d = CAPITALS[k].dims;
        (0..d.h).flat_map(|sy| (0..d.w).map(move |sx| (cx + sx - d.mx, cy + sy - d.my))).collect()
    }

    /// imperialOutskirts: a pixel off the Imperial City's span within IMPERIAL_OUTSKIRTS of its centre.
    pub fn imperial_outskirts(&self, px: i32, py: i32) -> bool {
        let Some((cx, cy)) = self.centre_pixel(0) else { return false };
        let d = (px - cx).abs().max((py - cy).abs());
        d > (IMPERIAL_SPAN - 1) / 2 && hypot2(f64::from(px - cx), f64::from(py - cy)) <= IMPERIAL_OUTSKIRTS
    }
}
