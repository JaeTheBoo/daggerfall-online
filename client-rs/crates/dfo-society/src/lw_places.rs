//! The town's places (`src/systems/livingWorld/places.js`): where a resident can go, read off the town as it is
//! built - its doors (each with its outward normal, in the location's frame), its navgrid and its buildings' types.
//!
//! A door is the walkable cell before it on the town's street net (the walkable component the most buildings open
//! onto). The square is the most open ground near the middle, with its points about it; each block has its corner;
//! social spots stand before taverns, temples, guild halls and the palace, market spots before the shops, a dock
//! before a ship. The exits are each side's street cell nearest the edge. A town of quarters keeps each quarter's
//! places over its own street. The JS walks these passes a band of rows at a time to spread the work over frames;
//! here they run at once, in the same order, to the same places.

use crate::lw_census::has_shop_job;
use crate::town_js::{atan2, cos, hypot, order, sin};
use crate::town_tables::{building as bt, HALF_CELL, NAV_CELL};
use dfo_sheet::js::number_to_string;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

/// How far out along a door's normal its cell is looked for (m), and the ring searched about it after (cells).
pub const DOOR_REACH_M: [f64; 5] = [0.9, 1.6, 2.4, 3.2, 4.0];
pub const DOOR_RING: i64 = 4;
/// A social spot's distance before its door (cells), and a market spot's.
pub const SOCIAL_OUT: f64 = 4.0;
pub const MARKET_OUT: f64 = 2.0;
/// The square's openness window (cells either side) and its search stride (cells).
pub const SQUARE_WINDOW: i64 = 3;
pub const SQUARE_STRIDE: i64 = 3;
/// The square's points: within this many cells of it, this far apart, this open, to this many.
pub const SQUARE_REACH: i64 = 14;
pub const SQUARE_GAP: f64 = 6.0;
pub const SQUARE_OPEN: f64 = 0.75;
pub const SQUARE_POINTS: usize = 5;
/// The town's corners: a margin inside the block, this open, this far from every other gathering place.
pub const CORNER_MARGIN: i64 = 6;
pub const CORNER_OPEN: f64 = 0.6;
pub const CORNER_GAP: f64 = 16.0;
const BLOCK_CELLS: i64 = 64;
/// How many of a town's buildings a street component opens onto for it to be a quarter of its own.
pub const QUARTER_MIN: usize = 3;
/// How far from a harbour's berth a town's dock is looked for (cells).
pub const HARBOUR_RING: i64 = 120;
/// Half a person's breadth (m).
pub const STAND_REACH_M: f64 = 0.4;
const STREET_SLACK: f64 = 1e-6;

/// The navgrid as the places read it: its size and whether each cell is walkable (`grid[i] >> 4 > 0`, or
/// `weightAt(x, y) > 0`), row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Nav {
    pub width: usize,
    pub height: usize,
    pub walk: Vec<bool>,
}

/// A door in the location's frame, its normal pointing out of the building.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub key: f64,
    pub x: f64,
    pub z: f64,
    pub nx: f64,
    pub nz: f64,
}

/// A building's type and faction, as the places read them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceBuilding {
    pub key: f64,
    pub kind: f64,
    pub faction_id: Option<f64>,
}

/// A spot's place in its town's [`Places::spots`]: two spots are the same spot when their ids are.
pub type SpotId = usize;

/// A place to stand: `kind` door, social, square, corner, market, dock or exit; `yaw` the way one faces there.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub key: String,
    pub kind: &'static str,
    pub cell: [i64; 2],
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub building: Option<f64>,
    pub side: Option<char>,
}

static NO_SPOT: Spot =
    Spot { key: String::new(), kind: "", cell: [0, 0], x: 0.0, z: 0.0, yaw: 0.0, building: None, side: None };

/// A map keyed by a building's number, as a JS `Map` keys it (0 and -0 alike).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMap(HashMap<u64, f64>);

impl KeyMap {
    fn bits(k: f64) -> u64 {
        if k == 0.0 {
            0
        } else {
            k.to_bits()
        }
    }
    pub fn set(&mut self, k: f64, v: f64) {
        self.0.insert(Self::bits(k), v);
    }
    pub fn get(&self, k: f64) -> Option<f64> {
        self.0.get(&Self::bits(k)).copied()
    }
}

/// The town's places. Every list holds ids into `spots`; `doors` keeps the JS map's order (by key).
#[derive(Debug, Default)]
pub struct Places {
    pub spots: Vec<Spot>,
    pub doors: Vec<(f64, SpotId)>,
    pub square: Option<SpotId>,
    pub squares: Vec<SpotId>,
    pub corners: Vec<SpotId>,
    pub social: Vec<SpotId>,
    pub market: Vec<SpotId>,
    pub dock: Vec<SpotId>,
    pub exits: Vec<SpotId>,
    pub types: KeyMap,
    pub factions: KeyMap,
    pub net: Vec<i32>,
    pub net_id: i32,
    /// A town of quarters' places, each over its own street (the town's own first).
    pub quarters: Option<Vec<Places>>,
    quarter_of: Vec<(i32, usize)>,
    quarter_label: Vec<i32>,
    quarter_width: usize,
    /// The plan's kept reads (dayPlan.js keeps them by the places too).
    pub(crate) kinds: OnceCell<Rc<crate::lw_day_plan::DoorKinds>>,
    pub(crate) favourites: RefCell<HashMap<String, Rc<crate::lw_day_plan::Favourites>>>,
}

impl Places {
    /// The spot an id names (a blank spot for an id this town never gave).
    pub fn spot(&self, id: SpotId) -> &Spot {
        self.spots.get(id).unwrap_or(&NO_SPOT)
    }
    /// `places.doors.get(key)`.
    pub fn door(&self, key: f64) -> Option<SpotId> {
        self.doors.iter().find(|(k, _)| *k == key).map(|(_, s)| *s)
    }
    /// `quarterAt(cell)`: the quarter a cell is in (0 the town's own, or a town of no quarters).
    pub fn quarter_at(&self, cell: [i64; 2]) -> usize {
        let i = cell[1] * self.quarter_width as i64 + cell[0];
        let label = usize::try_from(i).ok().and_then(|i| self.quarter_label.get(i)).copied();
        label.and_then(|l| self.quarter_of.iter().find(|(id, _)| *id == l)).map_or(0, |(_, q)| *q)
    }
}

/// The grid's walkable components (four-neighbour): each cell's label (0 none), the largest's label and its size.
#[derive(Clone, Debug, PartialEq)]
pub struct Streets {
    pub label: Vec<i32>,
    pub id: i32,
    pub size: usize,
}

/// `streetNet(nav)`.
pub fn street_net(nav: &Nav) -> Streets {
    let (w, h) = (nav.width, nav.height);
    let n = w * h;
    let mut label = vec![0i32; n];
    let walk = |i: usize| nav.walk.get(i).copied().unwrap_or(false);
    let mut stack = Vec::new();
    let (mut next, mut best, mut best_size) = (0, 0, 0);
    for i in 0..n {
        if label[i] != 0 || !walk(i) {
            continue;
        }
        next += 1;
        let id = next;
        let mut size = 0;
        stack.push(i);
        label[i] = id;
        while let Some(c) = stack.pop() {
            size += 1;
            let (x, y) = (c % w, c / w);
            let mut visit = |j: usize, stack: &mut Vec<usize>| {
                if label[j] == 0 && walk(j) {
                    label[j] = id;
                    stack.push(j);
                }
            };
            if x > 0 {
                visit(c - 1, &mut stack);
            }
            if x < w - 1 {
                visit(c + 1, &mut stack);
            }
            if y > 0 {
                visit(c - w, &mut stack);
            }
            if y < h - 1 {
                visit(c + w, &mut stack);
            }
        }
        if size > best_size {
            best_size = size;
            best = id;
        }
    }
    Streets { label, id: best, size: best_size }
}

fn in_grid(nav: &Nav, cx: i64, cy: i64) -> Option<usize> {
    (cx >= 0 && cy >= 0 && (cx as usize) < nav.width && (cy as usize) < nav.height)
        .then(|| cy as usize * nav.width + cx as usize)
}

/// A whole cell coordinate of a location-frame metre, or none where the JS's would be no cell at all.
fn cell_of(m: f64) -> Option<i64> {
    let c = (m / NAV_CELL).floor();
    (c.is_finite() && c.abs() < 1e15).then_some(c as i64)
}

/// The cell `ok` takes nearest a point within `ring` cells (Chebyshev rings outward, the nearest by distance within
/// the first ring holding one).
fn nearest_cell(nav: &Nav, ok: &dyn Fn(usize) -> bool, x: f64, z: f64, ring: i64) -> Option<[i64; 2]> {
    let (gx, gy) = (cell_of(x)?, cell_of(z)?);
    for r in 0..=ring {
        let mut best = None;
        let mut best_d = f64::INFINITY;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let (cx, cy) = (gx + dx, gy + dy);
                let Some(i) = in_grid(nav, cx, cy) else { continue };
                if !ok(i) {
                    continue;
                }
                let d = hypot(cx as f64 * NAV_CELL + HALF_CELL - x, cy as f64 * NAV_CELL + HALF_CELL - z);
                if d < best_d {
                    best_d = d;
                    best = Some([cx, cy]);
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// `nearestNetCell(nav, net, netId, x, z, ring)`.
pub fn nearest_net_cell(nav: &Nav, net: &[i32], net_id: i32, x: f64, z: f64, ring: i64) -> Option<[i64; 2]> {
    nearest_cell(nav, &|i| net.get(i) == Some(&net_id), x, z, ring)
}

/// The cell a door opens onto, of those `ok` takes, with the normal it was found along.
fn door_cell(nav: &Nav, d: &Door, ok: &dyn Fn(usize) -> bool) -> Option<([i64; 2], f64, f64)> {
    let nl = hypot(d.nx, d.nz);
    let nl = if nl == 0.0 || nl.is_nan() { 1.0 } else { nl };
    let (nx, nz) = (d.nx / nl, d.nz / nl);
    for sign in [1.0, -1.0] {
        for m in DOOR_REACH_M {
            let (Some(cx), Some(cy)) = (cell_of(d.x + sign * nx * m), cell_of(d.z + sign * nz * m)) else { continue };
            if let Some(i) = in_grid(nav, cx, cy) {
                if ok(i) {
                    return Some(([cx, cy], nx * sign, nz * sign));
                }
            }
        }
    }
    nearest_cell(nav, ok, d.x + nx * 1.6, d.z + nz * 1.6, DOOR_RING).map(|c| (c, nx, nz))
}

/// `doorsByNet(nav, doors, streets)`: each walkable component's buildings, in the order first met.
pub fn doors_by_net(nav: &Nav, doors: &[Door], streets: &Streets) -> Vec<(i32, Vec<f64>)> {
    let label = &streets.label;
    let mut opens: Vec<(i32, Vec<f64>)> = Vec::new();
    for d in doors {
        let Some((cell, _, _)) = door_cell(nav, d, &|i| label.get(i).is_some_and(|l| *l > 0)) else { continue };
        let id = label[cell[1] as usize * nav.width + cell[0] as usize];
        let at = match opens.iter().position(|(i, _)| *i == id) {
            Some(p) => p,
            None => {
                opens.push((id, Vec::new()));
                opens.len() - 1
            }
        };
        if !opens[at].1.contains(&d.key) {
            opens[at].1.push(d.key);
        }
    }
    opens
}

/// `doorsNet(nav, doors, streets)`: the component the most buildings open onto, the larger on a tie, then the first
/// labelled; the largest where no door reaches any.
pub fn doors_net(nav: &Nav, doors: &[Door], streets: &Streets) -> i32 {
    let mut opens = doors_by_net(nav, doors, streets);
    if opens.is_empty() {
        return streets.id;
    }
    let top = streets.label.iter().copied().max().unwrap_or(0).max(0) as usize;
    let mut cells = vec![0usize; top + 1];
    for &l in &streets.label {
        if l >= 0 {
            cells[l as usize] += 1;
        }
    }
    opens.sort_by_key(|(id, _)| *id);
    let (mut best, mut best_keys, mut best_size) = (0, -1i64, -1i64);
    for (id, keys) in &opens {
        let n = cells.get(*id as usize).copied().unwrap_or(0) as i64;
        let k = keys.len() as i64;
        if k > best_keys || (k == best_keys && n > best_size) {
            best = *id;
            best_keys = k;
            best_size = n;
        }
    }
    best
}

/// `quartersOf(nav, doors, streets, main)`: the town's own net first, then every other component QUARTER_MIN of its
/// buildings open onto, by label; none where it has none but its own.
pub fn quarters_of(nav: &Nav, doors: &[Door], streets: &Streets, main: i32) -> Option<Vec<i32>> {
    let mut ids: Vec<i32> = doors_by_net(nav, doors, streets)
        .into_iter()
        .filter(|(id, keys)| *id != main && keys.len() >= QUARTER_MIN)
        .map(|(id, _)| id)
        .collect();
    ids.sort();
    if ids.is_empty() {
        None
    } else {
        ids.insert(0, main);
        Some(ids)
    }
}

fn centre(c: [i64; 2]) -> (f64, f64) {
    (c[0] as f64 * NAV_CELL + HALF_CELL, c[1] as f64 * NAV_CELL + HALF_CELL)
}

fn yaw_to(fx: f64, fz: f64, tx: f64, tz: f64) -> f64 {
    atan2(tx - fx, tz - fz)
}

/// The street a person stands and walks on: the street net's cells, a body the square of `reach` about its middle.
pub struct Street<'a> {
    width: i64,
    height: i64,
    net: &'a [i32],
    id: i32,
    reach: f64,
}

/// `streetGeometry(nav, places, reach)`.
pub fn street_geometry<'a>(nav: &Nav, places: &'a Places, reach: f64) -> Street<'a> {
    Street { width: nav.width as i64, height: nav.height as i64, net: &places.net, id: places.net_id, reach }
}

impl Street<'_> {
    /// The first share of the way from a to b at which a body walking it overlaps a cell off the net (Infinity none).
    fn enter(&self, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
        let (c, reach) = (NAV_CELL, self.reach);
        let r = reach - STREET_SLACK;
        let (dx, dz) = (bx - ax, bz - az);
        let bound = |v: f64| (v / c).floor();
        let (x0, x1) = (bound(ax.min(bx) - reach), bound(ax.max(bx) + reach));
        let (y0, y1) = (bound(az.min(bz) - reach), bound(az.max(bz) + reach));
        if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
            return f64::INFINITY;
        }
        let mut first = f64::INFINITY;
        let mut cy = y0;
        while cy <= y1 {
            let mut cx = x0;
            while cx <= x1 {
                let on = cx >= 0.0
                    && cy >= 0.0
                    && (cx as i64) < self.width
                    && (cy as i64) < self.height
                    && self.net.get((cy as i64 * self.width + cx as i64) as usize) == Some(&self.id);
                if !on {
                    if let Some(lo) = self.cut(cx, cy, c, r, ax, az, dx, dz) {
                        if lo < first {
                            first = lo;
                        }
                    }
                }
                cx += 1.0;
            }
            cy += 1.0;
        }
        first
    }

    /// The share of the way at which it enters an off-net cell grown by `r` (the slab test), or none.
    #[allow(clippy::too_many_arguments)]
    fn cut(&self, cx: f64, cy: f64, c: f64, r: f64, ax: f64, az: f64, dx: f64, dz: f64) -> Option<f64> {
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        let (lx, hx, lz, hz) = (cx * c - r, (cx + 1.0) * c + r, cy * c - r, (cy + 1.0) * c + r);
        if dx == 0.0 {
            if !(ax > lx && ax < hx) {
                return None;
            }
        } else {
            let (ta, tb) = ((lx - ax) / dx, (hx - ax) / dx);
            lo = dfo_sheet::js::max(lo, dfo_sheet::js::min(ta, tb));
            hi = dfo_sheet::js::min(hi, dfo_sheet::js::max(ta, tb));
        }
        if dz == 0.0 {
            if !(az > lz && az < hz) {
                return None;
            }
        } else {
            let (ta, tb) = ((lz - az) / dz, (hz - az) / dz);
            lo = dfo_sheet::js::max(lo, dfo_sheet::js::min(ta, tb));
            hi = dfo_sheet::js::min(hi, dfo_sheet::js::max(ta, tb));
        }
        (lo < hi).then_some(lo)
    }

    /// Whether a body stands at (x, z).
    pub fn holds(&self, x: f64, z: f64) -> bool {
        self.enter(x, z, x, z) == f64::INFINITY
    }
    /// How far along the way from a toward b the street holds a body.
    pub fn reach(&self, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
        hypot(bx - ax, bz - az) * dfo_sheet::js::min(1.0, self.enter(ax, az, bx, bz))
    }
    /// Whether the street holds a body the whole way.
    pub fn clear(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool {
        self.enter(ax, az, bx, bz) == f64::INFINITY
    }
}

/// `harbourDock(nav, places, x, z)`: a port's dock where its streets meet the water nearest its berth, facing it.
pub fn harbour_dock(nav: &Nav, places: &Places, x: f64, z: f64) -> Option<Spot> {
    let c = nearest_net_cell(nav, &places.net, places.net_id, x, z, HARBOUR_RING)?;
    let (cx, cz) = centre(c);
    Some(Spot {
        key: "dharbour".into(),
        kind: "dock",
        cell: c,
        x: cx,
        z: cz,
        yaw: yaw_to(cx, cz, x, z),
        building: None,
        side: None,
    })
}

/// The town's places' options: a town of quarters, and a quarter's own streets, net and key tag.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlacesOptions<'a> {
    pub quarters: bool,
    pub streets: Option<&'a Streets>,
    pub net_id: Option<i32>,
    pub tag: &'a str,
}

/// `townPlaces(nav, doors, buildings, o)`.
pub fn town_places(nav: &Nav, doors: &[Door], buildings: &[PlaceBuilding], o: PlacesOptions) -> Places {
    let (w, h) = (nav.width as i64, nav.height as i64);
    let mut types = KeyMap::default();
    let mut factions = KeyMap::default();
    for b in buildings {
        types.set(b.key, b.kind);
        factions.set(b.key, b.faction_id.unwrap_or(0.0));
    }
    let mut ordered: Vec<Door> = doors.iter().filter(|d| d.x.is_finite() && d.z.is_finite()).copied().collect();
    ordered.sort_by(|a, b| {
        let k = a.key - b.key;
        let k = if k != 0.0 && !k.is_nan() { k } else { a.x - b.x };
        let k = if k != 0.0 && !k.is_nan() { k } else { a.z - b.z };
        order(k)
    });
    let own_streets;
    let streets = match o.streets {
        Some(s) => s,
        None => {
            own_streets = street_net(nav);
            &own_streets
        }
    };
    let mut net = streets.label.clone();
    let net_id = o.net_id.unwrap_or_else(|| doors_net(nav, &ordered, streets));
    let quarter_ids = if o.quarters && o.net_id.is_none() { quarters_of(nav, &ordered, streets, net_id) } else { None };
    if let Some(ids) = &quarter_ids {
        for l in net.iter_mut() {
            if ids.contains(l) {
                *l = net_id;
            }
        }
    }
    let on_net = |net: &[i32], i: usize| net.get(i) == Some(&net_id);
    let mut spots: Vec<Spot> = Vec::new();
    let mut door_spots: Vec<(f64, SpotId)> = Vec::new();
    let mut door_of: Vec<(f64, f64, f64)> = Vec::new();
    for d in &ordered {
        if door_spots.iter().any(|(k, _)| *k == d.key) {
            continue;
        }
        let Some((cell, nx, nz)) = door_cell(nav, d, &|i| on_net(&net, i)) else { continue };
        let (x, z) = centre(cell);
        spots.push(Spot {
            key: format!("d{}", number_to_string(d.key)),
            kind: "door",
            cell,
            x,
            z,
            yaw: yaw_to(x, z, d.x, d.z),
            building: Some(d.key),
            side: None,
        });
        door_spots.push((d.key, spots.len() - 1));
        door_of.push((d.key, nx, nz));
    }
    let before = |spots: &mut Vec<Spot>, key: f64, out: f64, kind: &'static str| -> Option<SpotId> {
        let door = door_spots.iter().find(|(k, _)| *k == key).map(|(_, s)| spots[*s].clone())?;
        let &(_, nx, nz) = door_of.iter().find(|(k, ..)| *k == key)?;
        let c = nearest_net_cell(nav, &net, net_id, door.x + nx * out * NAV_CELL, door.z + nz * out * NAV_CELL, 2)
            .unwrap_or(door.cell);
        let (x, z) = centre(c);
        let first = kind.chars().next().unwrap_or('?');
        spots.push(Spot {
            key: format!("{first}{}", number_to_string(key)),
            kind,
            cell: c,
            x,
            z,
            yaw: yaw_to(x, z, door.x, door.z),
            building: Some(key),
            side: None,
        });
        Some(spots.len() - 1)
    };
    let (mut social, mut market, mut dock) = (Vec::new(), Vec::new(), Vec::new());
    let mut keys: Vec<f64> = door_spots.iter().map(|(k, _)| *k).collect();
    keys.sort_by(|a, b| order(a - b));
    for key in keys {
        let t = types.get(key);
        let social_type =
            t.is_some_and(|t| t == bt::TAVERN || t == bt::TEMPLE || t == bt::GUILD_HALL || t == bt::PALACE);
        if social_type {
            social.extend(before(&mut spots, key, SOCIAL_OUT, "social"));
        } else if t.is_some_and(has_shop_job) {
            market.extend(before(&mut spots, key, MARKET_OUT, "market"));
        } else if t == Some(bt::SHIP) {
            dock.extend(before(&mut spots, key, MARKET_OUT, "dock"));
        }
    }
    // the square: the most open net cell near the middle, off the net's running sums
    let w1 = w + 1;
    let mut sums = vec![0i32; (w1 * (h + 1)) as usize];
    for y in 0..h {
        let mut row = 0;
        for x in 0..w {
            row += i32::from(on_net(&net, (y * w + x) as usize));
            sums[((y + 1) * w1 + x + 1) as usize] = sums[(y * w1 + x + 1) as usize] + row;
        }
    }
    let open_in = |x0: i64, y0: i64, x1: i64, y1: i64| -> i32 {
        let at = |i: i64| sums[i as usize];
        at((y1 + 1) * w1 + x1 + 1) - at(y0 * w1 + x1 + 1) - at((y1 + 1) * w1 + x0) + at(y0 * w1 + x0)
    };
    let (mut square, mut best_open, mut best_d) = (None, -1i32, f64::INFINITY);
    let (mx, my) = (w as f64 / 2.0, h as f64 / 2.0);
    let reach = (w.max(h)) as f64 * 0.35;
    let mut y = SQUARE_WINDOW;
    while y < h - SQUARE_WINDOW {
        let mut x = SQUARE_WINDOW;
        while x < w - SQUARE_WINDOW {
            if on_net(&net, (y * w + x) as usize) {
                let d = hypot(x as f64 - mx, y as f64 - my);
                if d <= reach {
                    let open = open_in(x - SQUARE_WINDOW, y - SQUARE_WINDOW, x + SQUARE_WINDOW, y + SQUARE_WINDOW);
                    if open > best_open || (open == best_open && d < best_d) {
                        best_open = open;
                        best_d = d;
                        square = Some([x, y]);
                    }
                }
            }
            x += SQUARE_STRIDE;
        }
        y += SQUARE_STRIDE;
    }
    let tag = o.tag;
    let mut square_spot = None;
    let mut squares = Vec::new();
    if let Some(sq) = square {
        let (x, z) = centre(sq);
        spots.push(Spot {
            key: format!("{tag}sq"),
            kind: "square",
            cell: sq,
            x,
            z,
            yaw: 0.0,
            building: None,
            side: None,
        });
        let id = spots.len() - 1;
        square_spot = Some(id);
        social.insert(0, id);
        squares.push(id);
        let [sx, sy] = sq;
        let mut near: Vec<(i64, i64, i32, f64)> = Vec::new();
        for y in (sy - SQUARE_REACH).max(SQUARE_WINDOW)..=(sy + SQUARE_REACH).min(h - 1 - SQUARE_WINDOW) {
            for cx in (sx - SQUARE_REACH).max(SQUARE_WINDOW)..=(sx + SQUARE_REACH).min(w - 1 - SQUARE_WINDOW) {
                let d = hypot((cx - sx) as f64, (y - sy) as f64);
                if d > SQUARE_REACH as f64 || !on_net(&net, (y * w + cx) as usize) {
                    continue;
                }
                let open = open_in(cx - SQUARE_WINDOW, y - SQUARE_WINDOW, cx + SQUARE_WINDOW, y + SQUARE_WINDOW);
                if f64::from(open) >= SQUARE_OPEN * f64::from(best_open) {
                    near.push((cx, y, open, d));
                }
            }
        }
        near.sort_by(|a, b| b.2.cmp(&a.2).then(order(a.3 - b.3)).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
        for (cx, cy, _, _) in near {
            if squares.len() >= SQUARE_POINTS {
                break;
            }
            let apart = squares.iter().all(|s: &SpotId| {
                let c = spots[*s].cell;
                hypot((c[0] - cx) as f64, (c[1] - cy) as f64) >= SQUARE_GAP
            });
            if !apart || !net_line(&net, net_id, w, sq, [cx, cy]) {
                continue;
            }
            let (px, pz) = centre([cx, cy]);
            let key = format!("{tag}sq{}", squares.len());
            spots.push(Spot {
                key,
                kind: "square",
                cell: [cx, cy],
                x: px,
                z: pz,
                yaw: 0.0,
                building: None,
                side: None,
            });
            squares.push(spots.len() - 1);
        }
    }
    let mut corners = Vec::new();
    if square.is_some() {
        let mut best: Vec<(i64, i64, i32, i64, i64)> = Vec::new();
        let mut by = 0;
        while by * BLOCK_CELLS < h {
            let mut bx = 0;
            while bx * BLOCK_CELLS < w {
                let mut top: Option<(i64, i64, i32, i64, i64)> = None;
                let ys = (by * BLOCK_CELLS + CORNER_MARGIN).max(SQUARE_WINDOW);
                let ye = ((by + 1) * BLOCK_CELLS - CORNER_MARGIN).min(h - SQUARE_WINDOW);
                let xs = (bx * BLOCK_CELLS + CORNER_MARGIN).max(SQUARE_WINDOW);
                let xe = ((bx + 1) * BLOCK_CELLS - CORNER_MARGIN).min(w - SQUARE_WINDOW);
                for y in ys..ye {
                    for x in xs..xe {
                        if !on_net(&net, (y * w + x) as usize) {
                            continue;
                        }
                        let open = open_in(x - SQUARE_WINDOW, y - SQUARE_WINDOW, x + SQUARE_WINDOW, y + SQUARE_WINDOW);
                        if top.is_none_or(|t| open > t.2) {
                            top = Some((x, y, open, bx, by));
                        }
                    }
                }
                if let Some(t) = top {
                    if f64::from(t.2) >= CORNER_OPEN * f64::from(best_open) {
                        best.push(t);
                    }
                }
                bx += 1;
            }
            by += 1;
        }
        best.sort_by(|a, b| b.2.cmp(&a.2).then(a.4.cmp(&b.4)).then(a.3.cmp(&b.3)));
        let mut taken: Vec<[i64; 2]> = social.iter().chain(squares.iter()).map(|s| spots[*s].cell).collect();
        for (x, y, _, bx, by) in best {
            if taken.iter().any(|t| hypot((t[0] - x) as f64, (t[1] - y) as f64) < CORNER_GAP) {
                continue;
            }
            let (px, pz) = centre([x, y]);
            let key = format!("{tag}c{bx}.{by}");
            spots.push(Spot { key, kind: "corner", cell: [x, y], x: px, z: pz, yaw: 0.0, building: None, side: None });
            corners.push(spots.len() - 1);
            taken.push([x, y]);
        }
    }
    // the exits: per side, the net cell nearest that edge (ties to the side's middle, then the first in order)
    let mut exits = Vec::new();
    for (k, side) in ['n', 's', 'e', 'w'].into_iter().enumerate() {
        let (lines, along, half) = if k < 2 { (h, w, w as f64 / 2.0) } else { (w, h, h as f64 / 2.0) };
        let mut best: Option<[i64; 2]> = None;
        let mut n = 0;
        while n < lines && best.is_none() {
            let i = match k {
                0 => h - 1 - n,
                1 => n,
                2 => w - 1 - n,
                _ => n,
            };
            let mut best_mid = f64::INFINITY;
            for j in 0..along {
                let [x, y] = if k < 2 { [j, i] } else { [i, j] };
                if !on_net(&net, (y * w + x) as usize) {
                    continue;
                }
                let mid = (j as f64 - half).abs();
                if mid < best_mid {
                    best_mid = mid;
                    best = Some([x, y]);
                }
            }
            n += 1;
        }
        let Some(cell) = best else { continue };
        let (x, z) = centre(cell);
        let yaw = match side {
            'n' => 0.0,
            's' => PI,
            'e' => PI / 2.0,
            _ => -PI / 2.0,
        };
        spots.push(Spot {
            key: format!("{tag}x{side}"),
            kind: "exit",
            cell,
            x,
            z,
            yaw,
            building: None,
            side: Some(side),
        });
        exits.push(spots.len() - 1);
    }
    let mut town = Places {
        spots,
        doors: door_spots,
        square: square_spot,
        squares,
        corners,
        social,
        market,
        dock,
        exits,
        types,
        factions,
        net,
        net_id,
        quarter_width: nav.width,
        ..Places::default()
    };
    let Some(ids) = quarter_ids else { return town };
    // each quarter the town's places over its own street alone, its doors the ones that open onto it
    town.quarter_label = streets.label.clone();
    town.quarter_of = ids.iter().enumerate().map(|(q, id)| (*id, q)).collect();
    let mut by_q: Vec<Vec<Door>> = vec![Vec::new(); ids.len()];
    for d in &ordered {
        if let Some(s) = town.door(d.key) {
            let q = town.quarter_at(town.spots[s].cell);
            by_q[q].push(*d);
        }
    }
    let each = by_q
        .iter()
        .enumerate()
        .map(|(q, doors)| {
            let tag = if q > 0 { format!("q{q}.") } else { String::new() };
            let o = PlacesOptions { quarters: false, streets: Some(streets), net_id: Some(ids[q]), tag: &tag };
            town_places(nav, doors, buildings, o)
        })
        .collect();
    town.quarters = Some(each);
    town
}

/// Whether every cell the straight line between two cells' middles crosses (a quarter cell apart) is on the net.
fn net_line(net: &[i32], net_id: i32, w: i64, a: [i64; 2], b: [i64; 2]) -> bool {
    let (dx, dy) = ((b[0] - a[0]) as f64, (b[1] - a[1]) as f64);
    let n = 1.0f64.max((hypot(dx, dy) * 4.0).ceil());
    let mut i = 0.0;
    while i <= n {
        let x = (a[0] as f64 + 0.5 + (dx * i) / n).floor() as i64;
        let y = (a[1] as f64 + 0.5 + (dy * i) / n).floor() as i64;
        if net.get((y * w + x) as usize) != Some(&net_id) {
            return false;
        }
        i += 1.0;
    }
    true
}

/// `exitToward(places, yaw)`: the exit facing a world yaw out of town.
pub fn exit_toward(places: &Places, yaw: f64) -> Option<SpotId> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for &e in &places.exits {
        let a = places.spot(e).yaw - yaw;
        let d = atan2(sin(a), cos(a)).abs();
        if d < best_d {
            best_d = d;
            best = Some(e);
        }
    }
    best
}

/// `exitNearest(places, cell)`: the exit nearest a cell.
pub fn exit_nearest(places: &Places, cell: [i64; 2]) -> Option<SpotId> {
    let mut best = None;
    let mut best_d = i64::MAX;
    for &e in &places.exits {
        let c = places.spot(e).cell;
        let d = (c[0] - cell[0]).abs() + (c[1] - cell[1]).abs();
        if d < best_d {
            best_d = d;
            best = Some(e);
        }
    }
    best
}
