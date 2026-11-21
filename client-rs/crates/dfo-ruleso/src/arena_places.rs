//! `src/world/arenaPlaces.js` `standArenaPixels`: the Bay pixel each named place past the Bay stands on - a capital's
//! place pinned on its capital; a port on the nearest shore pixel of its own province's land (above the beach where its
//! shore allows); any other on the pixel under its point, else the nearest free one of its province's land within
//! PIXEL_REACH; never on the Bay, on a pixel a place took before it, or on a capital's. A place the open sea bears on is
//! a port, whatever the lore says. `pastBayLakeAt` too.
//!
//! Also `src/world/arenaLocations.js` `isArenaPlaceId` and `arenaTemplateOf`'s pick. The place model
//! (world/tamrielPlaces.js makeTamrielPlaces), the capitals' pins and the continent's dry ground (`continentDry`) are
//! the host's: handed in. The trace and the fit are dfo-terrain's.

use dfo_motor::jsmath;
use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace, PROVINCE_OF_ID};

/// `PIXEL_REACH`: how far a place may stand from its point.
pub const PIXEL_REACH: i64 = 3;
/// `SHORE_DRY_REACH`: how far past its shore's first ring a port looks for a dry plateau.
pub const SHORE_DRY_REACH: i64 = 12;
/// `SHORE_REACH`: how far a port looks for its province's shore.
pub const SHORE_REACH: i64 = 100;
const RING8: [(f64, f64); 8] =
    [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];

/// A place of the model: its name, its province's key, its point on the picture, whether the lore sets it on the sea.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPlace {
    pub name: String,
    pub province: String,
    pub px: f64,
    pub py: f64,
    pub port: bool,
}

/// A place stood: its index in the model, its Bay pixel, pinned on a capital, a port.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub index: usize,
    pub bx: f64,
    pub by: f64,
    pub pinned: bool,
    pub port: bool,
}

/// `standArenaPixels`' answer (`byPixel` is `stood` keyed by its pixel).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaPixels {
    pub stood: Vec<Stood>,
    pub unstood: Vec<usize>,
}

/// What the places stand on: the trace, its law and lakes, and the fit.
pub struct Land<'a> {
    pub trace: &'a Trace,
    pub law: &'a LandLaw,
    pub lakes: &'a [u8],
    pub fit: Fit,
}

impl<'a> Land<'a> {
    pub fn new(trace: &'a Trace, law: &'a LandLaw, lakes: &'a [u8], fit: Fit) -> Self {
        Land { trace, law, lakes, fit }
    }
    fn lake_at(&self, qx: f64, qy: f64) -> bool {
        let (ix, iy) = (qx.floor(), qy.floor());
        ix >= 0.0
            && iy >= 0.0
            && ix < self.trace.w as f64
            && iy < self.trace.h as f64
            && self.lakes[iy as usize * self.trace.w + ix as usize] == 1
    }
    /// `pictureSea`: a Bay pixel whose centre is off the trace's land, under the smooth law.
    pub fn picture_sea(&self, x: f64, y: f64) -> bool {
        let (px, py) = self.fit.bay_to_picture(x + 0.5, y + 0.5);
        self.law.label_at(px, py) == 0
    }
    /// `pastBayLakeAt`: a pixel past the Bay on one of the picture's lakes.
    pub fn past_bay_lake_at(&self, bx: f64, by: f64) -> bool {
        if in_bay(bx, by) {
            return false;
        }
        let (px, py) = self.fit.bay_to_picture(bx + 0.5, by + 0.5);
        self.lake_at(px, py)
    }
    fn own(&self, key: &str, x: f64, y: f64) -> bool {
        PROVINCE_OF_ID.get(usize::from(self.law.label_at(x, y))).is_some_and(|k| !k.is_empty() && *k == key)
    }
}

/// src/world/tamriel/tamrielFrame.js `inBay` (BAY-OWN: the Bay's own rectangle).
fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < 1000.0 && y < 500.0
}

/// A province's coast cells: its land's picture pixels with the sea among their eight.
struct Coast {
    w: usize,
    h: usize,
    mask: Vec<u8>,
    cells: Vec<(f64, f64)>,
}
impl Coast {
    fn of(l: &Land, key: &str) -> Coast {
        let (w, h) = (l.trace.w, l.trace.h);
        let sea = |x: i64, y: i64| {
            x < 0 || y < 0 || x >= w as i64 || y >= h as i64 || l.trace.land[y as usize * w + x as usize] == 0
        };
        let (mut mask, mut cells) = (vec![0u8; w * h], Vec::new());
        for y in 0..h {
            for x in 0..w {
                if l.own(key, x as f64 + 0.5, y as f64 + 0.5)
                    && RING8.iter().any(|(dx, dy)| sea(x as i64 + *dx as i64, y as i64 + *dy as i64))
                {
                    mask[y * w + x] = 1;
                    cells.push((x as f64, y as f64));
                }
            }
        }
        Coast { w, h, mask, cells }
    }
    fn has(&self, px: f64, py: f64) -> bool {
        let (x, y) = (px.floor(), py.floor());
        x >= 0.0
            && y >= 0.0
            && x < self.w as f64
            && y < self.h as f64
            && self.mask[y as usize * self.w + x as usize] == 1
    }
    /// The ring no nearer than which a coast cell's Bay pixels lie.
    fn ring_from(&self, fit: Fit, fx: f64, fy: f64) -> f64 {
        let mut r = f64::INFINITY;
        for &(cx, cy) in &self.cells {
            let (ax, ay) = fit.picture_to_bay(cx, cy);
            let (bx, by) = fit.picture_to_bay(cx + 1.0, cy + 1.0);
            let d = [0.0, ax.floor() - fx, fx - bx.ceil(), ay.floor() - fy, fy - by.ceil()]
                .into_iter()
                .fold(f64::NEG_INFINITY, jsmath::max);
            r = jsmath::min(r, d);
        }
        r
    }
}

/// `nearestPixel`: ring by ring from `from` out to `reach`, in each ring the nearest centre `ok` takes.
fn nearest_pixel(x: f64, y: f64, reach: i64, ok: &dyn Fn(f64, f64) -> bool, from: i64) -> Option<(f64, f64)> {
    let (fx, fy) = (x.floor(), y.floor());
    if from <= 0 && ok(fx, fy) {
        return Some((fx, fy));
    }
    for r in from.max(1)..=reach {
        let (mut at, mut bd) = (None, f64::INFINITY);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let (cx, cy) = (fx + dx as f64, fy + dy as f64);
                let d = jsmath::hypot2(cx + 0.5 - x, cy + 0.5 - y);
                if d < bd && ok(cx, cy) {
                    bd = d;
                    at = Some((cx, cy));
                }
            }
        }
        if at.is_some() {
            return at;
        }
    }
    None
}

/// `nearestShore`: the first shore pixel a dry plateau stands on within SHORE_DRY_REACH rings of the first ring that
/// holds any; none dry, that first ring's nearest.
fn nearest_shore(
    x: f64,
    y: f64,
    shore: &dyn Fn(f64, f64) -> bool,
    dry: Option<&dyn Fn(f64, f64) -> bool>,
    from: f64,
) -> Option<(f64, f64)> {
    let (fx, fy) = (x.floor(), y.floor());
    let (mut first, mut first_ring) = (None, f64::INFINITY);
    let mut r = jsmath::max(0.0, from);
    while r <= SHORE_REACH as f64 && r <= first_ring + SHORE_DRY_REACH as f64 {
        let ri = r as i64;
        let mut ring: Vec<((f64, f64), f64)> = Vec::new();
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (cx, cy) = (fx + dx as f64, fy + dy as f64);
                if dx.abs().max(dy.abs()) != ri || !shore(cx, cy) {
                    continue;
                }
                ring.push(((cx, cy), jsmath::hypot2(cx + 0.5 - x, cy + 0.5 - y)));
            }
        }
        if !ring.is_empty() {
            // stable: a tie keeps the scan's first
            dfo_js::sort_by(&mut ring, |a, b| a.1 - b.1);
            if first.is_none() {
                first = Some(ring[0].0);
                first_ring = r;
            }
            let at = match dry {
                Some(d) => ring.iter().find(|c| d(c.0 .0, c.0 .1)),
                None => ring.first(),
            };
            if let Some(at) = at {
                return Some(at.0);
            }
        }
        r += 1.0;
    }
    first
}

/// `standArenaPixels(model, trace, pinned, reserved, dry)`.
pub fn stand_arena_pixels(
    places: &[ModelPlace],
    l: &Land,
    pinned: Option<&dyn Fn(usize) -> Option<(f64, f64)>>,
    reserved: Option<&dyn Fn(f64, f64) -> bool>,
    dry: Option<&dyn Fn(f64, f64) -> bool>,
) -> ArenaPixels {
    let mut out = ArenaPixels::default();
    let mut taken: std::collections::HashSet<(i64, i64)> = std::collections::HashSet::new();
    let key = |x: f64, y: f64| (x as i64, y as i64);
    let open_sea = |bx: f64, by: f64| {
        if in_bay(bx, by) || !l.picture_sea(bx, by) {
            return false;
        }
        let (qx, qy) = l.fit.bay_to_picture(bx + 0.5, by + 0.5);
        !l.lake_at(qx, qy)
    };
    let sea_beside =
        |x: f64, y: f64| RING8.iter().any(|(dx, dy)| !in_bay(x + dx, y + dy) && l.picture_sea(x + dx, y + dy));
    let mut pins: Vec<Option<Stood>> = vec![None; places.len()];
    if let Some(pin) = pinned {
        for (i, p) in places.iter().enumerate() {
            let Some((px, py)) = (!p.name.is_empty()).then(|| pin(i)).flatten() else { continue };
            if in_bay(px, py) || taken.contains(&key(px, py)) {
                continue;
            }
            let port = p.port && sea_beside(px, py);
            pins[i] = Some(Stood { index: i, bx: px, by: py, pinned: true, port });
            taken.insert(key(px, py));
        }
    }
    let mut coasts: Vec<(String, Coast)> = Vec::new();
    for (i, p) in places.iter().enumerate() {
        if p.name.is_empty() {
            continue;
        }
        if let Some(s) = pins[i] {
            out.stood.push(s);
            continue;
        }
        let (x, y) = l.fit.picture_to_bay(p.px, p.py);
        if in_bay(x, y) {
            continue;
        }
        let free = |bx: f64, by: f64| {
            let (qx, qy) = l.fit.bay_to_picture(bx + 0.5, by + 0.5);
            !in_bay(bx, by)
                && !taken.contains(&key(bx, by))
                && !reserved.is_some_and(|r| r(bx, by))
                && l.own(&p.province, qx, qy)
        };
        let on_shore = if p.port {
            if !coasts.iter().any(|(k, _)| *k == p.province) {
                coasts.push((p.province.clone(), Coast::of(l, &p.province)));
            }
            let shores = &coasts.iter().find(|(k, _)| *k == p.province).unwrap().1;
            let shore = |bx: f64, by: f64| {
                let (qx, qy) = l.fit.bay_to_picture(bx + 0.5, by + 0.5);
                shores.has(qx, qy) && free(bx, by) && sea_beside(bx, by)
            };
            nearest_shore(x, y, &shore, dry, shores.ring_from(l.fit, x.floor(), y.floor()))
        } else {
            None
        };
        let Some((bx, by)) = on_shore.or_else(|| nearest_pixel(x, y, PIXEL_REACH, &free, 0)) else {
            out.unstood.push(i);
            continue;
        };
        let port = on_shore.is_some() || dfo_seats::fort::sea_bears(bx, by, open_sea);
        out.stood.push(Stood { index: i, bx, by, pinned: false, port });
        taken.insert(key(bx, by));
    }
    out
}

/// src/world/arenaLocations.js ARENA_PLACE_SALT and ARENA_PLACE_BASE.
const ARENA_PLACE_SALT: u32 = 0xa7;
const ARENA_PLACE_BASE: u32 = 500000;

/// `isArenaPlaceId`: a map id in the Arena places' lane.
pub fn is_arena_place_id(id: f64) -> bool {
    let u = dfo_js::to_uint32(id);
    (u >> 20) & 0xfff == ARENA_PLACE_SALT && u & 0xfffff >= ARENA_PLACE_BASE
}

/// `arenaTemplateOf`'s pick: which of its kind's `count` templates a place clones, off its own hash; None for none.
pub fn arena_template_pick(province_index: f64, id: f64, count: usize) -> Option<usize> {
    (count > 0).then(|| dfo_js::hash32(&[f64::from(ARENA_PLACE_SALT), province_index, id, 3.0]) as usize % count)
}

/// `ARENA_TEMPLATE_KINDS`: the location type a place's kind clones (TownCity, TownHamlet, TownVillage).
pub fn arena_kind_type(kind: &str) -> Option<f64> {
    match kind {
        "city-state" => Some(0.0),
        "town" => Some(1.0),
        "village" => Some(2.0),
        _ => None,
    }
}

/// `arenaRoadTowns`: the stood places a road or a track reaches (every kind's type is one of world/road/roadNetwork.js
/// ROAD_TYPES or TRACK_TYPES), at their own pixels, as (x, y, type); None for none.
pub fn arena_road_towns(stood: &[(&str, f64, f64)]) -> Option<Vec<(f64, f64, f64)>> {
    let towns: Vec<(f64, f64, f64)> =
        stood.iter().filter_map(|(kind, bx, by)| arena_kind_type(kind).map(|t| (*bx, *by, t))).collect();
    (!towns.is_empty()).then_some(towns)
}
