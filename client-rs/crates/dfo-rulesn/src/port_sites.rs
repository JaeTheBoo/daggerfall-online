//! Where a port town's shipyard and lighthouse stand (`src/world/portSites.js`), read off its layout and the map alone
//! so every client stands each on one spot: the town's own sea (`town_sea_of`), the sea's bearing off the map
//! (`sea_bearing`), the open sea (`open_sea_of`), whether a town stands the places (`port_town_on_sea`), each cell's
//! distance to the sea (`sea_field`), one place's spot (`port_site`) and both on a ground (`port_sites_on`), with
//! portSpans, backMiddle, frontMiddle, boardPortAt and siteToLocation.
//!
//! The ground itself is the yards' (dfo-worldrules `yards`: `YardGround`, `close_site`, `front_strip`), the navgrid's
//! water table dfo-rulesj `town_yards_law`'s, the sea's ring dfo-seats `fort`'s and the data's port dfo-sysb
//! `nr::port_places`'. portPlaceRows and PORT_PLACES_NEAR are the talk directory's and the host's (its layout pins).
//!
//! Tamriel-wide: a map pixel here is the caller's (`is_sea`, `is_water`), any pixel of the world; the one frame the JS
//! fixes is `longitudeLatitudeToMapPixel`'s (MapsFile's), which `port_town_on_sea` reads as the JS does.

use dfo_motor::jsmath::{max, min};
use dfo_rulesj::town_yards_law::{tile_weight_enhanced, water_records_enhanced, TownLayout};
use dfo_seats::fort::{sea_bears, SEA_RING};
use dfo_sysb::nr::port_places::{port_town_by_data, PORT_SITE_ORDER};
use dfo_worldrules::yards::{close_site, front_strip, Summed, YardGround, YardSite, NAV_CELL, YARD_PAD_M, YARD_TURNS};

/// `NAV_CELLS_PER_BLOCK`, as a count.
const N: usize = 64;
/// `NO_ROAD_COST` (merchantYardSites.js): a shipyard's front onto no road.
pub const NO_ROAD_COST: f64 = 12.0;
/// `PORT_FOOT`: each place's half width (x) and half depth (z), metres.
pub fn port_foot(kind: &str) -> Option<(f64, f64)> {
    match kind {
        "shipyard" => Some((11.0, 8.0)),
        "lighthouse" => Some((6.5, 6.5)),
        _ => None,
    }
}
/// `SEA_CELLS_MIN`: the least body of water that is the sea.
pub const SEA_CELLS_MIN: usize = 48;
/// `SEA_RING_WEIGHT`: each ring's weight in the bearing.
pub const SEA_RING_WEIGHT: [i64; 3] = [0, 2, 1];
/// `LATERAL_K`, `FACE_K`, `LIGHT_APART_K`, `LIGHT_APART_CAP`.
pub const LATERAL_K: f64 = 0.25;
pub const FACE_K: f64 = 2.0;
pub const LIGHT_APART_K: f64 = 0.5;
pub const LIGHT_APART_CAP: f64 = 40.0;

/// `boardPortAt(ports, x, y)`: the index of the nearest of `ports` (`[px, py]`) within SEA_RING by the squared
/// pixels, the first on a tie, or None outside every ring.
pub fn board_port_at(ports: &[[f64; 2]], x: f64, y: f64) -> Option<usize> {
    let ring = f64::from(SEA_RING);
    let (mut port, mut best) = (None, f64::INFINITY);
    for (i, q) in ports.iter().enumerate() {
        let (dx, dy) = (q[0] - x, q[1] - y);
        if dx.abs().max(dy.abs()) > ring {
            continue;
        }
        let e = dx * dx + dy * dy;
        if e < best {
            best = e;
            port = Some(i);
        }
    }
    port
}

/// `portSpans(kind, turn)`: a place's cells across x and across z.
pub fn port_spans(kind: &str, turn: usize) -> Option<(i64, i64)> {
    let (hx, hz) = port_foot(kind)?;
    let (sx, sz) = if turn % 2 == 1 { (hz, hx) } else { (hx, hz) };
    Some((((2.0 * sx) / NAV_CELL - 1e-9).ceil() as i64, ((2.0 * sz) / NAV_CELL - 1e-9).ceil() as i64))
}

/// The town's own sea: a mask over its navgrid's cells, 1 where open water of a body reaching the grid's edge.
#[derive(Clone, Debug, PartialEq)]
pub struct TownSea {
    pub width: usize,
    pub height: usize,
    pub sea: Vec<u8>,
    pub cells: usize,
}

/// `townSeaOf(loc, bearing)`: the water cells (no automap byte, a ground record of the water family on the enhanced
/// lane's table) in bodies that reach the grid's edge with SEA_CELLS_MIN cells, none lying against `bearing`.
pub fn town_sea_of(loc: &TownLayout, bearing: Option<[i64; 2]>) -> TownSea {
    let (w, h) = (loc.width * N, loc.height * N);
    let none = TownSea { width: 0, height: 0, sea: vec![0; w * h], cells: 0 };
    if w == 0 || h == 0 {
        return none;
    }
    let table = water_records_enhanced();
    let mut water = vec![0u8; w * h];
    for b in &loc.blocks {
        let (Some(auto), Some(tiles)) = (&b.auto_map, &b.tiles) else { continue };
        for y in 0..N {
            let row = b.y * N + (N - 1 - y);
            for x in 0..N {
                if auto.get(y * N + x) != Some(&0) {
                    continue;
                }
                let Some(rec) = tiles.get(x >> 2).and_then(|c| c.get(y >> 2)) else { continue };
                if tile_weight_enhanced((rec & 0x3f) as u8, &table) == 0 {
                    // a typed array ignores a write past its end
                    if let Some(c) = water.get_mut(row * w + b.x * N + x) {
                        *c = 1;
                    }
                }
            }
        }
    }
    let mut sea = vec![0u8; w * h];
    let mut seen = vec![0u8; w * h];
    let mut stack = Vec::new();
    let mut cells = 0;
    for i in 0..w * h {
        if water[i] == 0 || seen[i] != 0 {
            continue;
        }
        let mut body = Vec::new();
        let mut edge = false;
        seen[i] = 1;
        stack.push(i);
        while let Some(c) = stack.pop() {
            body.push(c);
            let (cx, cy) = (c % w, c / w);
            if cx == 0 || cy == 0 || cx == w - 1 || cy == h - 1 {
                edge = true;
            }
            let mut near = |nx: usize, ny: usize| {
                let n = ny * w + nx;
                if water[n] != 0 && seen[n] == 0 {
                    seen[n] = 1;
                    stack.push(n);
                }
            };
            if cx + 1 < w {
                near(cx + 1, cy);
            }
            if cx > 0 {
                near(cx - 1, cy);
            }
            if cy + 1 < h {
                near(cx, cy + 1);
            }
            if cy > 0 {
                near(cx, cy - 1);
            }
        }
        if !edge || body.len() < SEA_CELLS_MIN || against_bearing(&body, w, h, bearing) {
            continue;
        }
        for &c in &body {
            sea[c] = 1;
        }
        cells += body.len();
    }
    TownSea { width: w, height: h, sea, cells }
}

/// `againstBearing`: twice the body's offset off the grid's middle, along the bearing, below nought.
fn against_bearing(body: &[usize], w: usize, h: usize, bearing: Option<[i64; 2]>) -> bool {
    let [sx, sz] = bearing.unwrap_or([0, 0]);
    if sx == 0 && sz == 0 {
        return false;
    }
    let (w, h) = (w as i64, h as i64);
    let along: i64 = body
        .iter()
        .map(|&c| {
            let (cx, cy) = ((c as i64) % w, (c as i64) / w);
            (2 * cx + 1 - w) * sx + (2 * cy + 1 - h) * sz
        })
        .sum();
    along < 0
}

/// `seaBearing(px, py, isSea)`: every sea pixel within SEA_RING of the town's, weighted by its ring, summed as
/// `[sx, sz]` in the location's frame (the map's y runs south, z north).
pub fn sea_bearing(px: f64, py: f64, is_sea: impl Fn(f64, f64) -> bool) -> [i64; 2] {
    let (mut sx, mut sz) = (0i64, 0i64);
    for dy in -SEA_RING..=SEA_RING {
        for dx in -SEA_RING..=SEA_RING {
            let ring = dx.abs().max(dy.abs()) as usize;
            if ring == 0 || !is_sea(px + f64::from(dx), py + f64::from(dy)) {
                continue;
            }
            let w = SEA_RING_WEIGHT.get(ring).copied().unwrap_or(0);
            sx += i64::from(dx) * w;
            sz -= i64::from(dy) * w;
        }
    }
    [sx, sz]
}

/// `openSeaOf(isWater, width, height)`: the map's water flooded eight-way from its border, a mask `y * width + x`.
pub fn open_sea_of(is_water: impl Fn(usize, usize) -> bool, width: usize, height: usize) -> Vec<u8> {
    let (w, h) = (width, height);
    let n = w * h;
    let mut sea = vec![0u8; n];
    if n == 0 {
        return sea;
    }
    let mut wet = vec![0u8; n];
    for y in 0..h {
        for x in 0..w {
            if is_water(x, y) {
                wet[y * w + x] = 1;
            }
        }
    }
    let mut stack = Vec::new();
    let reach = |i: usize, sea: &mut Vec<u8>, stack: &mut Vec<usize>| {
        if wet[i] != 0 && sea[i] == 0 {
            sea[i] = 1;
            stack.push(i);
        }
    };
    for x in 0..w {
        reach(x, &mut sea, &mut stack);
        reach((h - 1) * w + x, &mut sea, &mut stack);
    }
    for y in 0..h {
        reach(y * w, &mut sea, &mut stack);
        reach(y * w + w - 1, &mut sea, &mut stack);
    }
    while let Some(c) = stack.pop() {
        let (cx, cy) = ((c % w) as i64, (c / w) as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 {
                    reach(ny as usize * w + nx as usize, &mut sea, &mut stack);
                }
            }
        }
    }
    sea
}

/// A location as `portTownOnSea` reads it: its map table's id and longitude/latitude (None: no table), and its
/// PortTownAndUnknown byte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortTownLoc {
    pub table: Option<PortTable>,
    pub port_town_and_unknown: Option<f64>,
}
/// The map table's row: `mapId`, `longitude`, `latitude`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortTable {
    pub map_id: f64,
    pub longitude: f64,
    pub latitude: f64,
}

/// `portTownOnSea(loc, hasPort, isSea)`: a port by its own data that the open sea bears on (a sea pixel within
/// SEA_RING of its map pixel, `longitudeLatitudeToMapPixel`'s).
pub fn port_town_on_sea(loc: &PortTownLoc, has_port: impl Fn(f64) -> bool, is_sea: impl Fn(f64, f64) -> bool) -> bool {
    let Some(t) = &loc.table else { return false };
    if !port_town_by_data(has_port(t.map_id), loc.port_town_and_unknown) {
        return false;
    }
    let (x, y) = ((t.longitude / 128.0).trunc(), 499.0 - (t.latitude / 128.0).trunc());
    sea_bears(x, y, is_sea)
}

/// `seaField`'s answer: each cell's distance to the sea, and how it was read.
#[derive(Clone, Debug, PartialEq)]
pub enum SeaField {
    /// From the town's own sea, a four-way walk (`kind: 'water'`).
    Water { w: usize, h: usize, d: Vec<i32> },
    /// Along the map's bearing (`kind: 'bearing'`).
    Bearing { w: f64, h: f64, sx: f64, sz: f64, len: f64, reach: f64 },
    /// From the grid's middle (`kind: 'middle'`).
    Middle { w: f64, h: f64 },
}

impl SeaField {
    /// The field's `kind`.
    pub fn kind(&self) -> &'static str {
        match self {
            SeaField::Water { .. } => "water",
            SeaField::Bearing { .. } => "bearing",
            SeaField::Middle { .. } => "middle",
        }
    }
    fn along(w: f64, h: f64, sx: f64, sz: f64, gx: f64, gy: f64) -> f64 {
        (2.0 * gx + 1.0 - w) * sx + (2.0 * gy + 1.0 - h) * sz
    }
    /// `at(gx, gy)`: a point's distance, cells (a half cell's point read by its floor on the walk).
    pub fn at(&self, gx: f64, gy: f64) -> f64 {
        match self {
            SeaField::Water { w, h, d } => {
                let y = gy.floor().min((*h - 1) as f64).max(0.0) as usize;
                let x = gx.floor().min((*w - 1) as f64).max(0.0) as usize;
                f64::from(d[y * w + x])
            }
            &SeaField::Bearing { w, h, sx, sz, len, reach } => {
                let across = (2.0 * gx + 1.0 - w) * -sz + (2.0 * gy + 1.0 - h) * sx;
                (reach - Self::along(w, h, sx, sz, gx, gy) + LATERAL_K * across.abs()) / (2.0 * len)
            }
            &SeaField::Middle { w, h } => {
                let (a, b) = (2.0 * gx + 1.0 - w, 2.0 * gy + 1.0 - h);
                (a * a + b * b).sqrt() / 2.0
            }
        }
    }
}

/// `seaField(W, H, townSea, bearing)`: from the town's own sea where it holds one, else along the bearing, else from
/// the grid's middle.
pub fn sea_field(w: usize, h: usize, town_sea: Option<&TownSea>, bearing: Option<[i64; 2]>) -> SeaField {
    if let Some(ts) = town_sea.filter(|t| t.cells > 0) {
        let mut d = vec![-1i32; w * h];
        let mut queue = std::collections::VecDeque::new();
        for (i, c) in d.iter_mut().enumerate() {
            if ts.sea.get(i).is_some_and(|&s| s != 0) {
                *c = 0;
                queue.push_back(i);
            }
        }
        while let Some(c) = queue.pop_front() {
            let (cx, cy) = (c % w, c / w);
            let mut next = |n: usize, d: &mut Vec<i32>| {
                if d[n] < 0 {
                    d[n] = d[c] + 1;
                    queue.push_back(n);
                }
            };
            if cx + 1 < w {
                next(cy * w + cx + 1, &mut d);
            }
            if cx > 0 {
                next(cy * w + cx - 1, &mut d);
            }
            if cy + 1 < h {
                next((cy + 1) * w + cx, &mut d);
            }
            if cy > 0 {
                next((cy - 1) * w + cx, &mut d);
            }
        }
        return SeaField::Water { w, h, d };
    }
    let [sx, sz] = bearing.unwrap_or([0, 0]);
    let (wf, hf) = (w as f64, h as f64);
    if sx != 0 || sz != 0 {
        let (sx, sz) = (sx as f64, sz as f64);
        let len = (sx * sx + sz * sz).sqrt();
        let a = |gx: f64, gy: f64| SeaField::along(wf, hf, sx, sz, gx, gy);
        let reach = a(0.0, 0.0).max(a(wf - 1.0, 0.0)).max(a(0.0, hf - 1.0)).max(a(wf - 1.0, hf - 1.0));
        return SeaField::Bearing { w: wf, h: hf, sx, sz, len, reach };
    }
    SeaField::Middle { w: wf, h: hf }
}

/// `backMiddle(gx, gy, nx, nz, turn)`: the cell at the middle of a placed rectangle's back edge.
pub fn back_middle(gx: f64, gy: f64, nx: f64, nz: f64, turn: usize) -> [f64; 2] {
    match turn {
        0 => [gx + nx / 2.0, gy],
        1 => [gx, gy + nz / 2.0],
        2 => [gx + nx / 2.0, gy + nz - 1.0],
        _ => [gx + nx - 1.0, gy + nz / 2.0],
    }
}
/// `frontMiddle(gx, gy, nx, nz, turn)`: the cell at the middle of its front edge.
pub fn front_middle(gx: f64, gy: f64, nx: f64, nz: f64, turn: usize) -> [f64; 2] {
    match turn {
        0 => [gx + nx / 2.0, gy + nz - 1.0],
        1 => [gx + nx - 1.0, gy + nz / 2.0],
        2 => [gx + nx / 2.0, gy],
        _ => [gx, gy + nz / 2.0],
    }
}

/// One port place's spot: the yards' site and its score.
#[derive(Clone, Debug, PartialEq)]
pub struct PortSite {
    pub site: YardSite,
    pub score: f64,
}

/// `portSite(g, kind, field, apart, near)`: the best fit of `kind` on the ground, or None. `apart` the shipyard's
/// middle (cells) for the lighthouse to stand off; `near` a cell its middle stands as near as fits.
pub fn port_site(
    g: &YardGround,
    kind: &str,
    field: &SeaField,
    apart: Option<[f64; 2]>,
    near: Option<[f64; 2]>,
) -> Option<PortSite> {
    port_foot(kind)?;
    let (w, h) = (g.width, g.height);
    let closed = Summed::new(w, h, |x, y| i64::from(g.blocked[y * w + x]));
    let roads = Summed::new(w, h, |x, y| i64::from(g.road[y * w + x]));
    let pad = (YARD_PAD_M / NAV_CELL - 1e-9).ceil() as i64;
    let (wi, hi) = (w as i64, h as i64);
    let middle = matches!(field, SeaField::Middle { .. });
    let mut best: Option<(i64, i64, i64, i64, usize)> = None;
    let mut best_score = f64::INFINITY;
    for turn in 0..4 {
        let (nx, nz) = port_spans(kind, turn)?;
        let (nxf, nzf) = (nx as f64, nz as f64);
        let mut gy = pad;
        while gy + nz + pad <= hi {
            let mut gx = pad;
            while gx + nx + pad <= wi {
                let (gxf, gyf) = (gx as f64, gy as f64);
                let [bx, by] = back_middle(gxf, gyf, nxf, nzf, turn);
                let [fx, fy] = front_middle(gxf, gyf, nxf, nzf, turn);
                let back = field.at(bx, by);
                let depth = (if turn % 2 == 1 { nxf } else { nzf }) - 1.0;
                let mut score = if middle { 0.0 } else { FACE_K * max(0.0, depth - (field.at(fx, fy) - back)) };
                let (cx, cy) = (gxf + nxf / 2.0, gyf + nzf / 2.0);
                if let Some([ax, ay]) = near {
                    let (dx, dy) = (cx - ax, cy - ay);
                    score += (dx * dx + dy * dy).sqrt();
                } else if kind == "shipyard" {
                    score += back;
                } else {
                    score += field.at(cx, cy);
                    if let Some([ax, ay]) = apart {
                        score -= LIGHT_APART_K
                            * min(LIGHT_APART_CAP, ((cx - ax) * (cx - ax) + (cy - ay) * (cy - ay)).sqrt());
                    }
                }
                let fits = score <= best_score
                    && closed.sum(gx - pad, gy - pad, gx + nx + pad, gy + nz + pad) == 0
                    && roads.sum(gx, gy, gx + nx, gy + nz) == 0;
                if fits {
                    if kind == "shipyard" {
                        let s = front_strip(gx, gy, nx, nz, turn);
                        if roads.sum(s[0], s[1], s[2], s[3]) == 0 {
                            score += NO_ROAD_COST;
                        }
                    }
                    let better = score < best_score
                        || (score == best_score
                            && best.is_some_and(|(bx, by, _, _, bt)| {
                                gy < by || (gy == by && (gx < bx || (gx == bx && turn < bt)))
                            }));
                    if better {
                        best_score = score;
                        best = Some((gx, gy, nx, nz, turn));
                    }
                }
                gx += 1;
            }
            gy += 1;
        }
    }
    let (gx, gy, nx, nz, turn) = best?;
    Some(PortSite {
        site: YardSite {
            kind: kind.into(),
            turn,
            yaw: YARD_TURNS[turn],
            x: (gx as f64 + nx as f64 / 2.0) * NAV_CELL,
            z: (gy as f64 + nz as f64 / 2.0) * NAV_CELL,
            gx,
            gy,
            nx,
            nz,
        },
        score: best_score,
    })
}

/// A town's PORT_PLACES_NEAR row: the cell each place stands as near as fits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PortNear {
    pub shipyard: Option<[f64; 2]>,
    pub lighthouse: Option<[f64; 2]>,
}

/// `portSitesOn(g, field, near)`: the shipyard, then the lighthouse on what is left and standing off it. Closes `g`
/// as it goes.
/// CLIENT-DECIDES: src/world/portSites.js:462
pub fn port_sites_on(g: &mut YardGround, field: &SeaField, near: Option<&PortNear>) -> Vec<PortSite> {
    let mut out = Vec::new();
    let mut apart = None;
    for kind in PORT_SITE_ORDER {
        let at = near.and_then(|n| if kind == "shipyard" { n.shipyard } else { n.lighthouse });
        let Some(s) = port_site(g, kind, field, apart, at) else { continue };
        close_site(g, &s.site);
        if kind == "shipyard" {
            apart = Some([s.site.gx as f64 + s.site.nx as f64 / 2.0, s.site.gy as f64 + s.site.nz as f64 / 2.0]);
        }
        out.push(s);
    }
    out
}

/// `siteToLocation(site, lx, lz)`: a point of a placed site's frame in the location frame, `[x, z]`.
pub fn site_to_location(site: &YardSite, lx: f64, lz: f64) -> [f64; 2] {
    let a = site.yaw * std::f64::consts::PI / 180.0;
    let (c, s) = (dfo_js::round(dfo_motor::jsmath::cos(a)), dfo_js::round(dfo_motor::jsmath::sin(a)));
    [site.x + lx * c + lz * s, site.z - lx * s + lz * c]
}
