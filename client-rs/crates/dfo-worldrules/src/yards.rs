//! src/world/merchantYards/merchantYardSites.js: where a town's yards stand - the Stable, the Wagon Yard and the joinery -
//! on its own open ground, read off its layout alone so every client stands each on one spot.
//!
//! Ported: the placing grid off the nav weights and the measured boxes (`yard_ground`), the front strip, the exits'
//! field, one yard's place (`yard_site`), the law's steps, a capital's fixed sites, closing a placed yard, both yards and
//! the crafts' yards on a ground, whether a kept site still fits and the broken ones placed again, a flat field's
//! rectangle, and carving the yards out of the walkers' grid. The JS runs these as generators a band of rows at a
//! time (a frame budget); here each runs to its end, with the same answers.
//!
//! Left to the town host: `townGroundSteps`/`townGroundOf` and `yardLaw` (the ways, the town's own blocks, gardens and
//! squares read off src/world/urban/townFabric.js and the town's plan), `yardSitesOf` (the city nav grid's carve,
//! src/world/city/cityNavigation.js), `yardMeasuresSteps` and `placedModelBox` (the layout's models measured). They fill the
//! optional layers of `YardGround`.

/// The nav grid's cell side in metres, and its cells per block (src/world/city/cityNavigation.js).
pub const NAV_CELL: f64 = 1.6;
pub const NAV_CELLS_PER_BLOCK: f64 = 64.0;
/// A nav weight that marks a road or a path.
pub const ROAD_WEIGHT: f64 = 15.0;
/// The ring round a yard that must be open ground too, metres.
pub const YARD_PAD_M: f64 = NAV_CELL;
/// How far a yard keeps from a building's box, any other model's box, and a flat's foot, metres.
pub const BUILDING_CLEAR_M: f64 = 6.0;
pub const PROP_CLEAR_M: f64 = 1.0;
pub const FLAT_CLEAR_M: f64 = 0.8;
/// How far apart two yards stand, metres.
pub const YARD_GAP_M: f64 = 3.0;
/// How deep before a yard's front a way is looked for, cells.
pub const FRONT_ROAD_CELLS: i64 = 2;
/// What a front facing no way costs, cells: more than any town is across.
pub const YARD_FRONT_COST: f64 = 65536.0;
/// How near the town's edge a way is where it leaves the town, cells.
pub const EXIT_REACH: i32 = 2;
/// How much open ground a yard on a capital's paving keeps all round it, cells.
pub const SQUARE_MARGIN: i64 = 4;
/// The four turns' yaws, degrees.
pub const YARD_TURNS: [f64; 4] = [0.0, 90.0, 180.0, 270.0];
/// The yards placed first, in order, and the crafts' after them (src/systems/merchantYards.js).
pub const YARD_KIND_ORDER: [&str; 2] = ["stable", "transport"];
pub const CRAFT_YARD_ORDER: [&str; 1] = ["carpenter"];

/// A yard kind's half extents, metres (x across, z deep).
pub fn yard_foot(kind: &str) -> Option<(f64, f64)> {
    match kind {
        "stable" => Some((7.0, 5.75)),
        "transport" => Some((9.0, 6.75)),
        "carpenter" => Some((7.0, 6.0)),
        _ => None,
    }
}

/// The grid the yards are placed on: `blocked` 1 where none may stand, `road` 1 on a road or path, and the town
/// host's optional layers (each one byte a cell): `shut` the ways, `street` the ways a front may face, `edge_land`
/// the open land past the town, `square` a capital's paving, `garden` a house's garden, `town` the town's own cells.
/// `fixed` a capital's own sites; `to_exit` the exits' field once made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YardGround {
    pub width: usize,
    pub height: usize,
    pub blocked: Vec<u8>,
    pub road: Vec<u8>,
    pub shut: Option<Vec<u8>>,
    pub street: Option<Vec<u8>>,
    pub edge_land: Option<Vec<u8>>,
    pub square: Option<Vec<u8>>,
    pub garden: Option<Vec<u8>>,
    pub town: Option<Vec<u8>>,
    pub fixed: Option<Vec<YardSite>>,
    pub to_exit: Option<Vec<i32>>,
}

/// A yard's place: its kind, its turn and yaw, its middle in the location's frame (metres) and its cells.
#[derive(Clone, Debug, PartialEq)]
pub struct YardSite {
    pub kind: String,
    pub turn: usize,
    pub yaw: f64,
    pub x: f64,
    pub z: f64,
    pub gx: i64,
    pub gy: i64,
    pub nx: i64,
    pub nz: i64,
}

/// What the caller measured of the town's blocks, in the location's frame: boxes `[x0, z0, x1, z1]`, flat feet
/// `[x, z]`, palace blocks `[bx, by]`, and discs `[x, z, r]` kept clear.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YardMeasures {
    pub buildings: Vec<Vec<f64>>,
    pub props: Vec<Vec<f64>>,
    pub flats: Vec<Vec<f64>>,
    pub closed_blocks: Vec<[f64; 2]>,
    pub keep: Vec<Vec<f64>>,
}

/// A summed-area table over a `w` x `h` grid: `sum(x0, y0, x1, y1)` over cells x0..x1-1, y0..y1-1, clipped.
pub struct Summed {
    w: i64,
    h: i64,
    s: Vec<i64>,
}

impl Summed {
    pub fn new(w: usize, h: usize, at: impl Fn(usize, usize) -> i64) -> Self {
        Self::new_js(w, h, |x, y| Some(at(x, y)))
    }

    /// As the JS sums a layer that may be short: `None` is a read past its end (`undefined`), which turns the rest of
    /// the row's running sum to NaN, and the Int32Array stores each such cell as 0.
    pub fn new_js(w: usize, h: usize, at: impl Fn(usize, usize) -> Option<i64>) -> Self {
        let mut s = vec![0i64; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = Some(0);
            for x in 0..w {
                row = row.zip(at(x, y)).map(|(r, v)| r + v);
                s[(y + 1) * (w + 1) + x + 1] = row.map_or(0, |r| s[y * (w + 1) + x + 1] + r);
            }
        }
        Self { w: w as i64, h: h as i64, s }
    }

    pub fn sum(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> i64 {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.w), y1.min(self.h));
        if x1 <= x0 || y1 <= y0 {
            return 0;
        }
        let w = self.w + 1;
        let at = |x: i64, y: i64| self.s[(y * w + x) as usize];
        at(x1, y1) - at(x1, y0) - at(x0, y1) + at(x0, y0)
    }
}

/// A yard's cell spans for a turn: across x and across z.
pub fn yard_spans(kind: &str, turn: usize) -> Option<(i64, i64)> {
    let (hx, hz) = yard_foot(kind)?;
    let (sx, sz) = if turn % 2 == 1 { (hz, hx) } else { (hx, hz) };
    Some((((2.0 * sx) / NAV_CELL - 1e-9).ceil() as i64, ((2.0 * sz) / NAV_CELL - 1e-9).ceil() as i64))
}

/// The placing grid off the nav grid's weights (`weight_at(gx, gy)`: none or below 1 closed, `ROAD_WEIGHT` a road)
/// and the measured boxes, flats, palace blocks and kept discs.
pub fn yard_ground(
    width: usize,
    height: usize,
    weight_at: &dyn Fn(usize, usize) -> f64,
    m: &YardMeasures,
) -> YardGround {
    let (w, h) = (width, height);
    let mut blocked = vec![0u8; w * h];
    let mut road = vec![0u8; w * h];
    for gy in 0..h {
        for gx in 0..w {
            let v = weight_at(gx, gy);
            let i = gy * w + gx;
            if v.is_nan() || v <= 0.0 {
                blocked[i] = 1;
            } else if v == ROAD_WEIGHT {
                road[i] = 1;
            }
        }
    }
    let (wi, hi) = (w as i64, h as i64);
    let close_box = |blocked: &mut [u8], b: &[f64], pad: f64| {
        if b.len() < 4 || !b.iter().all(|v| v.is_finite()) {
            return;
        }
        let gx0 = 0.max(((b[0] - pad) / NAV_CELL - 0.5).ceil() as i64);
        let gx1 = (wi - 1).min(((b[2] + pad) / NAV_CELL - 0.5).floor() as i64);
        let gy0 = 0.max(((b[1] - pad) / NAV_CELL - 0.5).ceil() as i64);
        let gy1 = (hi - 1).min(((b[3] + pad) / NAV_CELL - 0.5).floor() as i64);
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                blocked[(gy * wi + gx) as usize] = 1;
            }
        }
    };
    for b in &m.buildings {
        close_box(&mut blocked, b, BUILDING_CLEAR_M);
    }
    for b in &m.props {
        close_box(&mut blocked, b, PROP_CLEAR_M);
    }
    let blocks: Vec<[f64; 4]> = m
        .closed_blocks
        .iter()
        .map(|&[bx, by]| {
            let s = NAV_CELLS_PER_BLOCK * NAV_CELL;
            [bx * s, by * s, (bx + 1.0) * s, (by + 1.0) * s]
        })
        .collect();
    let close_disc = |blocked: &mut [u8], x: f64, z: f64, r: f64| {
        if !(x.is_finite() && z.is_finite() && r.is_finite()) {
            return;
        }
        let gx0 = 0.max(((x - r) / NAV_CELL).floor() as i64);
        let gx1 = (wi - 1).min(((x + r) / NAV_CELL).floor() as i64);
        let gy0 = 0.max(((z - r) / NAV_CELL).floor() as i64);
        let gy1 = (hi - 1).min(((z + r) / NAV_CELL).floor() as i64);
        let reach = (r + NAV_CELL / 2.0) * (r + NAV_CELL / 2.0);
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                let dx = (gx as f64 + 0.5) * NAV_CELL - x;
                let dz = (gy as f64 + 0.5) * NAV_CELL - z;
                if dx * dx + dz * dz <= reach {
                    blocked[(gy * wi + gx) as usize] = 1;
                }
            }
        }
    };
    let at = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(f64::NAN);
    for f in &m.flats {
        close_disc(&mut blocked, at(f, 0), at(f, 1), FLAT_CLEAR_M);
    }
    for k in &m.keep {
        close_disc(&mut blocked, at(k, 0), at(k, 1), at(k, 2));
    }
    for b in &blocks {
        close_box(&mut blocked, b, 0.0);
    }
    YardGround { width: w, height: h, blocked, road, ..Default::default() }
}

/// The cells a yard's front looks onto, `FRONT_ROAD_CELLS` deep: `[x0, y0, x1, y1)`.
pub fn front_strip(gx: i64, gy: i64, nx: i64, nz: i64, turn: usize) -> [i64; 4] {
    let d = FRONT_ROAD_CELLS;
    match turn {
        0 => [gx, gy + nz, gx + nx, gy + nz + d],
        1 => [gx + nx, gy, gx + nx + d, gy + nz],
        2 => [gx, gy - d, gx + nx, gy],
        _ => [gx - d, gy, gx, gy + nz],
    }
}

const INF: i32 = 0x3fff_ffff;

/// A layer's cell set: a cell past a short layer's end reads as open, as the JS reads `undefined`.
fn on(v: &[u8], i: usize) -> bool {
    v.get(i).is_some_and(|&c| c != 0)
}

/// A layer's cell as a number, `None` past a short layer's end (the JS's `undefined`).
fn raw(v: &[u8], i: usize) -> Option<i64> {
    v.get(i).map(|&c| i64::from(c))
}

/// A two-pass chamfer distance (3 a step, 4 a diagonal) from the marked cells.
fn chamfer(w: usize, h: usize, seed: &[u8]) -> Vec<i32> {
    let mut d: Vec<i32> = seed.iter().map(|&s| if s != 0 { 0 } else { INF }).collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 3);
            }
            if y > 0 {
                v = v.min(d[i - w] + 3);
                if x > 0 {
                    v = v.min(d[i - w - 1] + 4);
                }
                if x < w - 1 {
                    v = v.min(d[i - w + 1] + 4);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x < w - 1 {
                v = v.min(d[i + 1] + 3);
            }
            if y < h - 1 {
                v = v.min(d[i + w] + 3);
                if x < w - 1 {
                    v = v.min(d[i + w + 1] + 4);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + 4);
                }
            }
            d[i] = v;
        }
    }
    d
}

/// The exits' field: each cell's chamfer distance to the nearest way within `EXIT_REACH` of the town's edge, or to
/// the edge itself where no way leaves the town. Made once a ground.
pub fn exit_field(g: &mut YardGround) -> &[i32] {
    if g.to_exit.is_none() {
        let (w, h) = (g.width, g.height);
        let town = g.town.as_deref();
        let own = |x: i64, y: i64| {
            x >= 0
                && y >= 0
                && x < w as i64
                && y < h as i64
                && town.is_none_or(|t| t.get((y as usize) * w + x as usize) == Some(&1))
        };
        let mut edge = vec![0u8; w * h];
        for y in 0..h as i64 {
            for x in 0..w as i64 {
                if own(x, y) && (!own(x - 1, y) || !own(x + 1, y) || !own(x, y - 1) || !own(x, y + 1)) {
                    edge[(y as usize) * w + x as usize] = 1;
                }
            }
        }
        let near = chamfer(w, h, &edge);
        let street = g.street.as_deref().unwrap_or(&g.road);
        let seeds: Vec<u8> = (0..w * h).map(|i| u8::from(on(street, i) && near[i] <= 3 * EXIT_REACH)).collect();
        g.to_exit = Some(if seeds.contains(&1) { chamfer(w, h, &seeds) } else { near });
    }
    g.to_exit.as_deref().unwrap_or_default()
}

/// What one yard's place may stand on: the open land past the town, a capital's paving, a house's garden, and
/// whether it stands by an exit (the Stable's) or nearest the middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiteLaw {
    pub edge: bool,
    pub square: bool,
    pub by_exit: bool,
    pub garden: bool,
}

impl SiteLaw {
    /// A kind's own defaults: the Stable by an exit with the edge land; the rest nearest the middle with a plaza.
    pub fn of(kind: &str) -> Self {
        let stable = kind == "stable";
        Self { edge: stable, square: !stable, by_exit: stable, garden: false }
    }
}

/// One yard's place on the ground: the best fit, or `None`. Ties go to the lower row, then column, then turn.
pub fn yard_site(g: &mut YardGround, kind: &str, law: SiteLaw) -> Option<YardSite> {
    yard_foot(kind)?;
    let (w, h) = (g.width, g.height);
    let cell = |v: &Option<Vec<u8>>, i: usize| v.as_deref().is_some_and(|a| on(a, i));
    let closed = Summed::new_js(w, h, |x, y| raw(&g.blocked, y * w + x));
    let roads = Summed::new_js(w, h, |x, y| raw(&g.road, y * w + x));
    let own = g.shut.as_ref().map(|shut| {
        Summed::new(w, h, |x, y| {
            let i = y * w + x;
            i64::from(
                on(shut, i)
                    || (!law.edge && cell(&g.edge_land, i))
                    || (!law.square && cell(&g.square, i))
                    || (!law.garden && cell(&g.garden, i)),
            )
        })
    });
    let plaza = g.square.as_ref().filter(|_| law.square).map(|p| Summed::new_js(w, h, |x, y| raw(p, y * w + x)));
    let street = g.street.as_ref().map(|s| Summed::new_js(w, h, |x, y| raw(s, y * w + x)));
    let street = street.as_ref().unwrap_or(&roads);
    let to_exit = if law.by_exit { Some(exit_field(g).to_vec()) } else { None };
    let pad = (YARD_PAD_M / NAV_CELL - 1e-9).ceil() as i64;
    let m = pad.max(SQUARE_MARGIN);
    let (wi, hi) = (w as i64, h as i64);
    let (mx, my) = (w as f64 / 2.0, h as f64 / 2.0);
    let mut best: Option<(i64, i64, i64, i64, usize)> = None;
    let mut best_score = f64::INFINITY;
    for turn in 0..4 {
        let (nx, nz) = yard_spans(kind, turn)?;
        let mut gy = pad;
        while gy + nz + pad <= hi {
            let mut gx = pad;
            while gx + nx + pad <= wi {
                let cx = gx as f64 + nx as f64 / 2.0;
                let cy = gy as f64 + nz as f64 / 2.0;
                let d = match &to_exit {
                    Some(t) => f64::from(t[(cy.floor() as usize) * w + cx.floor() as usize]) / 3.0,
                    None => ((cx - mx) * (cx - mx) + (cy - my) * (cy - my)).sqrt(),
                };
                let skip = d > best_score
                    || closed.sum(gx - pad, gy - pad, gx + nx + pad, gy + nz + pad) != 0
                    || roads.sum(gx, gy, gx + nx, gy + nz) != 0
                    || own.as_ref().is_some_and(|o| o.sum(gx, gy, gx + nx, gy + nz) != 0)
                    || plaza.as_ref().is_some_and(|p| {
                        p.sum(gx, gy, gx + nx, gy + nz) != 0
                            && closed.sum(gx - m, gy - m, gx + nx + m, gy + nz + m) != 0
                    });
                if !skip {
                    let s = front_strip(gx, gy, nx, nz, turn);
                    let score = d + if street.sum(s[0], s[1], s[2], s[3]) > 0 { 0.0 } else { YARD_FRONT_COST };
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
    best.map(|(gx, gy, nx, nz, turn)| site(kind, turn, gx, gy, nx, nz))
}

fn site(kind: &str, turn: usize, gx: i64, gy: i64, nx: i64, nz: i64) -> YardSite {
    YardSite {
        kind: kind.into(),
        turn,
        yaw: YARD_TURNS[turn % 4],
        x: (gx as f64 + nx as f64 / 2.0) * NAV_CELL,
        z: (gy as f64 + nz as f64 / 2.0) * NAV_CELL,
        gx,
        gy,
        nx,
        nz,
    }
}

/// A kind's place by the law's steps, each taken only where the town has no room for the one before: its own
/// ground; by an exit with the edge land (the Stable skips it: its first is already by an exit); and last with the
/// gardens and the paving.
pub fn law_site(g: &mut YardGround, kind: &str) -> Option<YardSite> {
    for i in 0..3 {
        if i == 1 && kind == "stable" {
            continue;
        }
        // A step names only what it sets; the kind's own defaults fill the rest, as the JS's destructuring does.
        let d = SiteLaw::of(kind);
        let law = match i {
            1 => SiteLaw { edge: true, by_exit: true, ..d },
            2 => SiteLaw { edge: true, garden: true, square: true, ..d },
            _ => d,
        };
        if let Some(s) = yard_site(g, kind, law) {
            return Some(s);
        }
    }
    None
}

/// A kind's site among a capital's own, or `None` - never one over ground closed since.
fn fixed_site(g: &YardGround, kind: &str) -> Option<YardSite> {
    let s = g.fixed.as_ref()?.iter().find(|t| t.kind == kind)?;
    for gy in s.gy..s.gy + s.nz {
        for gx in s.gx..s.gx + s.nx {
            if gx < 0 || gy < 0 || gx >= g.width as i64 || gy >= g.height as i64 {
                return None;
            }
            if g.blocked[(gy as usize) * g.width + gx as usize] != 0 {
                return None;
            }
        }
    }
    Some(site(kind, s.turn, s.gx, s.gy, s.nx, s.nz))
}

/// Closes a placed yard's ground and `YARD_GAP_M` round it, so the next stands clear.
pub fn close_site(g: &mut YardGround, s: &YardSite) {
    let gap = (YARD_GAP_M / NAV_CELL - 1e-9).ceil() as i64;
    let (w, h) = (g.width as i64, g.height as i64);
    for gy in 0.max(s.gy - gap)..h.min(s.gy + s.nz + gap) {
        for gx in 0.max(s.gx - gap)..w.min(s.gx + s.nx + gap) {
            // a short layer past its end is not written, as a typed array ignores it
            if let Some(c) = g.blocked.get_mut((gy * w + gx) as usize) {
                *c = 1;
            }
        }
    }
}

fn place(g: &mut YardGround, order: &[&str]) -> Vec<YardSite> {
    let mut out = Vec::new();
    for kind in order {
        let s = if g.fixed.is_some() { fixed_site(g, kind) } else { law_site(g, kind) };
        if let Some(s) = s {
            close_site(g, &s);
            out.push(s);
        }
    }
    out
}

/// Both yards on a ground, each on what the last left; where that stands fewer than both, the Wagon Yard first is
/// tried too and the order standing more kept. Closes `g` as it goes.
pub fn yard_sites_on(g: &mut YardGround) -> Vec<YardSite> {
    let was = g.blocked.clone();
    let to_exit = g.to_exit.clone();
    let out = place(g, &YARD_KIND_ORDER);
    if out.len() >= YARD_KIND_ORDER.len() || g.fixed.is_some() {
        return out;
    }
    let kept = g.blocked.clone();
    g.blocked = was;
    g.to_exit = to_exit;
    let rev: Vec<&str> = YARD_KIND_ORDER.iter().rev().copied().collect();
    let other = place(g, &rev);
    if other.len() > out.len() {
        return YARD_KIND_ORDER.iter().flat_map(|k| other.iter().filter(|t| t.kind == *k).cloned()).collect();
    }
    g.blocked = kept;
    out
}

/// Is a yard's place still good: its own cells on no road, way or shut ground, and its pad clear of every closed cell
/// (a cell only `gained` since may touch its pad, never its own ground).
pub fn site_fits(g: &YardGround, s: &YardSite, gained: Option<&[u8]>) -> bool {
    let pad = (YARD_PAD_M / NAV_CELL - 1e-9).ceil() as i64;
    let (w, h) = (g.width as i64, g.height as i64);
    for y in s.gy - pad..s.gy + s.nz + pad {
        for x in s.gx - pad..s.gx + s.nx + pad {
            let own = x >= s.gx && y >= s.gy && x < s.gx + s.nx && y < s.gy + s.nz;
            if x < 0 || y < 0 || x >= w || y >= h {
                return false;
            }
            let i = (y * w + x) as usize;
            if on(&g.blocked, i) && (own || !gained.is_some_and(|gn| on(gn, i))) {
                return false;
            }
            if own && (on(&g.road, i) || g.shut.as_deref().is_some_and(|sh| on(sh, i))) {
                return false;
            }
        }
    }
    true
}

/// The yards kept, and the broken ones placed again by their kind's law, every kept yard's and port's ground closed
/// first.
pub fn kept_sites(g: &mut YardGround, sites: &[YardSite], ports: &[YardSite], gained: Option<&[u8]>) -> Vec<YardSite> {
    let broken: Vec<bool> = sites.iter().map(|s| yard_foot(&s.kind).is_some() && !site_fits(g, s, gained)).collect();
    if !broken.contains(&true) {
        return sites.to_vec();
    }
    for (s, b) in sites.iter().zip(&broken) {
        if !b {
            close_site(g, s);
        }
    }
    for p in ports {
        close_site(g, p);
    }
    let mut out = Vec::new();
    for (s, b) in sites.iter().zip(&broken) {
        if !b {
            out.push(s.clone());
            continue;
        }
        if let Some(t) = law_site(g, &s.kind) {
            close_site(g, &t);
            out.push(t);
        }
    }
    out
}

/// The crafts' yards on a ground, in `CRAFT_YARD_ORDER`, each on what the last left.
pub fn craft_yard_sites_on(g: &mut YardGround) -> Vec<YardSite> {
    place(g, &CRAFT_YARD_ORDER)
}

/// The ground a field of flats sows over, `[x0, z0, x1, z1]`: round the model's point, half its range each way and
/// its noise.
pub fn field_rect(range_x: f64, range_z: f64, noise: f64, at: &[f64; 16]) -> [f64; 4] {
    let n = if noise.is_finite() { noise } else { 0.0 };
    let hx = (range_x / 2.0).trunc() + n;
    let hz = (range_z / 2.0).trunc() + n;
    [at[12] - hx, at[14] - hz, at[12] + hx, at[14] + hz]
}

/// Closes the yards' own ground on the walkers' grid (`grid`, `width` cells across, `height` down). Answers how many
/// cells it closed.
pub fn carve_yards(grid: &mut [u8], width: usize, height: usize, sites: &[YardSite]) -> usize {
    let mut n = 0;
    for s in sites {
        for gy in s.gy..s.gy + s.nz {
            for gx in s.gx..s.gx + s.nx {
                if gx < 0 || gy < 0 || gx >= width as i64 || gy >= height as i64 {
                    continue;
                }
                let i = (gy as usize) * width + gx as usize;
                // past a short grid's end the JS reads undefined, which is not 0: counted, and the write goes nowhere
                if grid.get(i) != Some(&0) {
                    if let Some(c) = grid.get_mut(i) {
                        *c = 0;
                    }
                    n += 1;
                }
            }
        }
    }
    n
}
