//! Port of src/scenes/livingWorld/livingIndoors.js: the living world's residents inside the building the player is
//! in. The room is sounded once from its way in (its floor walked cell by cell through the room's own collider),
//! its places grouped into tables, and each resident the town's day has inside is given one. Those at a table meet
//! in the street's circles and talk; one alone now and then crosses the room; a lodger stands by their bed.
//!
//! Who is inside, their day, their words and their regard are dfo-society's [`LivingTown`]: this module only lays
//! them out and says what is drawn. The bodies' pictures are the host's (`travellerSprites.js`): [`LivingIndoors::frame`]
//! answers the list the JS hands `sprites.sync`, and a body's talk seat is its feet in that list.

use dfo_js::{imul, num_str, round, to_uint32};
use dfo_society::lw_census::Resident;
use dfo_society::lw_lines::{minstrel_line, room_kind_of};
use dfo_society::lw_living_talk::TownCtx;
use dfo_society::lw_living_town::{
    LEntry, LivingTown, Res, GREET_RANGE, GREET_REST_MIN, GREET_S, LINE_RANGE, WITNESS_M,
};
use dfo_society::lw_looks::{still_flat_of, town_class_of};
use dfo_society::lw_math::hypot as hypot_n;
use dfo_society::lw_meetups::{
    circle_line, deal_circles, exchange_at, Circle, ExchangeMemo, Talker, GATHER_BEAT_S, ROUND_S, SLOT_LINES,
};
use dfo_society::lw_seed::{lw_seed, text_seed};
use dfo_society::town_js::{atan2, cos, hypot, sin};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::rc::Rc;

/// Who is inside is read this often (real seconds).
pub const INDOOR_TICK_S: f64 = 1.0;
/// The room is walked out from its way in to this far (m) and this many cells at the most; a step is kept onto a
/// floor within INDOOR_LEVEL_M of the one it left (m).
pub const INDOOR_REACH_M: f64 = 20.0;
pub const INDOOR_CELLS: usize = 400;
pub const INDOOR_LEVEL_M: f64 = 0.15;
/// The steps a cell is walked out of: the lattice's four and its four diagonals.
pub const ROOM_STEPS: [[f64; 2]; 8] =
    [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
/// How far apart two spots stand (m), and how far a spot keeps from a static person and from the way in (m).
pub const INDOOR_APART_M: f64 = 1.3;
pub const INDOOR_CLEAR_M: f64 = 1.1;
pub const INDOOR_DOOR_M: f64 = 1.8;
/// The most residents stood in one room; on its floor one to every INDOOR_FLOOR_M2 of it (m^2), but never fewer
/// than INDOOR_HOLD_MIN.
pub const INDOOR_MAX: usize = 12;
pub const INDOOR_FLOOR_M2: f64 = 8.0;
pub const INDOOR_HOLD_MIN: usize = 3;
/// A coming or a going past this far off (m) waits only while the room shows it.
pub const INDOOR_SEEN_M: f64 = 14.0;
/// Spots this near one another share a table (m), and the most at one.
pub const TABLE_M: f64 = 2.2;
pub const TABLE_MAX: usize = 3;
/// Two this near one another stand as one crowd (m).
pub const CROWD_M: f64 = 2.5;
/// How far apart the room's tables are filled (m), and the height two at a table see one another at (m).
pub const TABLE_GAP_M: f64 = 4.0;
pub const TABLE_SIGHT_M: f64 = 1.4;
/// How far one alone looks for the room's most open way (m).
pub const OPEN_M: f64 = 6.0;
/// How far beside their bed a lodger stands (m, the nearer first) and the ways about it tried.
pub const BED_STEP_M: [f64; 2] = [0.9, 1.3];
pub const BED_FAN: usize = 8;
/// A way off the bed is down by more than BED_LEVEL_M and by no more than BED_DROP_M (more is a stair).
pub const BED_LEVEL_M: f64 = 0.2;
pub const BED_DROP_M: f64 = 1.0;
/// How long one stays put before they stir (real seconds), how far they cross (m), and their pace (m/s).
pub const INDOOR_STIR_S: [f64; 2] = [30.0, 90.0];
pub const INDOOR_WALK_M: f64 = 7.0;
pub const INDOOR_WALK_SPEED: f64 = 1.2;
/// `mobilePerson.js` PERSON_IDLE_DISTANCE: standing still this near one is a stop before them (m).
pub const PERSON_IDLE_DISTANCE: f64 = 2.5;
/// `BUILDING_TYPES.Palace`.
const PALACE: f64 = 16.0;

/// The room's collider as the JS reads it: `move` walks the feet in place (false where the JS's call throws), and
/// `raycast` answers a hit's distance or none. A collider that casts no ray answers `casts() == false`.
pub trait RoomCollider {
    fn walk(&self, feet: &mut [f64; 3], dx: f64, dy: f64, dz: f64, height: f64) -> bool;
    fn raycast(&self, _origin: [f64; 3], _dir: [f64; 3], _max: f64) -> Option<f64> {
        None
    }
    fn casts(&self) -> bool {
        true
    }
}

/// The floor's height under a point, or none.
pub type FloorAt<'a> = &'a dyn Fn(f64, f64, f64) -> Option<f64>;

fn d2(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    hypot(a[0] - b[0], a[2] - b[2])
}

fn finite(y: Option<f64>) -> Option<f64> {
    y.filter(|v| v.is_finite())
}

/// `soundRoom(origin, collider, floorAt, keepClear, waysIn)`: the room's floor walked out from `origin` on the
/// lattice, each step through the collider and kept where it slides to, onto a floor level with the last; every
/// cell walked to a spot, in the order walked to, kept apart from each other, from `keep_clear` and the ways in.
pub fn sound_room(
    origin: [f64; 3],
    collider: &dyn RoomCollider,
    floor_at: FloorAt,
    keep_clear: &[[f64; 3]],
    ways_in: &[[f64; 3]],
) -> Vec<[f64; 3]> {
    let far = |p: &[f64; 3], list: &[[f64; 3]], d: f64| list.iter().all(|q| d2(p, q) >= d);
    let y0 = finite(floor_at(origin[0], origin[1] + 0.5, origin[2]));
    let start = [origin[0], y0.unwrap_or(origin[1]), origin[2]];
    let cell_of =
        |x: f64, z: f64| (round((x - start[0]) / INDOOR_APART_M) as i64, round((z - start[2]) / INDOOR_APART_M) as i64);
    let mut cells = vec![start];
    let mut lifted = HashSet::new();
    let mut seen = HashSet::from([cell_of(start[0], start[2])]);
    let mut h = 0;
    while h < cells.len() && cells.len() < INDOOR_CELLS {
        let p = cells[h];
        for [di, dj] in ROOM_STEPS {
            let tx = p[0] + di * INDOOR_APART_M;
            let tz = p[2] + dj * INDOOR_APART_M;
            if seen.contains(&cell_of(tx, tz)) || hypot(tx - start[0], tz - start[2]) > INDOOR_REACH_M {
                continue;
            }
            let mut q = [p[0], p[1] + 0.05, p[2]];
            if !collider.walk(&mut q, tx - p[0], 0.0, tz - p[2], 1.8) {
                continue;
            }
            let key = cell_of(q[0], q[2]);
            if seen.contains(&key) || hypot(q[0] - start[0], q[2] - start[2]) > INDOOR_REACH_M {
                continue;
            }
            let Some(y) = finite(floor_at(q[0], q[1] + 0.5, q[2])) else { continue };
            if (y - p[1]).abs() > INDOOR_LEVEL_M || (y - start[1]).abs() > 1.2 {
                continue;
            }
            seen.insert(key);
            if q[1] - y > INDOOR_LEVEL_M {
                lifted.insert(cells.len());
            }
            cells.push([q[0], y, q[2]]);
            if cells.len() >= INDOOR_CELLS {
                break;
            }
        }
        h += 1;
    }
    let mut spots: Vec<[f64; 3]> = Vec::new();
    for (k, p) in cells.iter().enumerate() {
        if lifted.contains(&k) || d2(p, &origin) < INDOOR_DOOR_M {
            continue;
        }
        if !far(p, &spots, INDOOR_APART_M - 0.01)
            || !far(p, keep_clear, INDOOR_CLEAR_M)
            || !far(p, ways_in, INDOOR_DOOR_M)
        {
            continue;
        }
        spots.push(*p);
    }
    spots
}

/// Where a lodger stands by their bed, facing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedStand {
    pub feet: [f64; 3],
    pub yaw: f64,
}

/// `bedStand(bed, collider, floorAt)`: a step out from the bed the nearest of BED_FAN ways the collider lets them
/// walk: down off the bed where any way comes down, else at the bed's own height; the bed's own place where none.
pub fn bed_stand(bed: [f64; 3], collider: &dyn RoomCollider, floor_at: FloorAt) -> BedStand {
    let y0 = floor_at(bed[0], bed[1] + 1.0, bed[2]);
    let at = [bed[0], y0.unwrap_or(bed[1]), bed[2]];
    let mut ways: Vec<([f64; 3], f64)> = Vec::new();
    for dist in BED_STEP_M {
        for i in 0..BED_FAN {
            let a = (i as f64 / BED_FAN as f64) * PI * 2.0;
            let mut q = [at[0], at[1] + 0.05, at[2]];
            if !collider.walk(&mut q, sin(a) * dist, 0.0, cos(a) * dist, 1.8) {
                continue;
            }
            if hypot(q[0] - at[0], q[2] - at[2]) < dist * 0.75 {
                continue;
            }
            let Some(y) = finite(floor_at(q[0], q[1] + 0.5, q[2])) else { continue };
            let dy = y - at[1];
            if !(-BED_DROP_M..=BED_LEVEL_M).contains(&dy) {
                continue;
            }
            ways.push(([q[0], y, q[2]], dy));
        }
    }
    let pick = ways.iter().find(|w| w.1 < -BED_LEVEL_M).or_else(|| ways.iter().find(|w| w.1.abs() <= BED_LEVEL_M));
    match pick {
        Some((feet, _)) => BedStand { feet: *feet, yaw: atan2(at[0] - feet[0], at[2] - feet[2]) },
        None => BedStand { feet: at, yaw: 0.0 },
    }
}

/// `bedsOf(ids, beds, key, rented)`: each lodger in the order of their ids the bed their id and the tavern's key
/// draw, or the next free; the bed of the room the player rents (`rented`, -1 none) is no lodger's. In the JS
/// Map's order (one moved off the rented bed goes last).
pub fn beds_of(ids: &[&str], beds: usize, key: f64, rented: i64) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    let mut taken = HashSet::new();
    for id in ids {
        if taken.len() >= beds {
            break;
        }
        let mut i =
            lw_seed(&[f64::from(text_seed(id)), f64::from(to_uint32(key)), f64::from(0x626564)]) as usize % beds;
        while taken.contains(&i) {
            i = (i + 1) % beds;
        }
        taken.insert(i);
        out.push((id.to_string(), i));
    }
    let who = if rented >= 0 { out.iter().position(|(_, b)| *b as i64 == rented) } else { None };
    if let Some(k) = who {
        let (id, _) = out.remove(k);
        for step in 1..beds {
            let i = (rented as usize + step) % beds;
            if !taken.contains(&i) {
                out.push((id, i));
                break;
            }
        }
    }
    out
}

/// `tablesOf(spots, order, sees)`: in the building's deal, each spot not at a table opens one and takes the nearest
/// of the rest within TABLE_M of every one already at it and in sight of each, to TABLE_MAX.
pub fn tables_of(spots: &[[f64; 3]], order: &[usize], sees: &dyn Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut at = vec![-1i64; spots.len()];
    let mut tables: Vec<Vec<usize>> = Vec::new();
    let apart = |i: usize, j: usize| d2(&spots[i], &spots[j]);
    for &i in order {
        if at[i] >= 0 {
            continue;
        }
        let mut table = vec![i];
        at[i] = tables.len() as i64;
        let mut near: Vec<usize> = order.iter().copied().filter(|&j| at[j] < 0 && apart(i, j) <= TABLE_M).collect();
        near.sort_by(|&a, &b| by_then_index(apart(i, a) - apart(i, b), a, b));
        for j in near {
            if table.len() >= TABLE_MAX {
                break;
            }
            if !table.iter().all(|&k| apart(j, k) <= TABLE_M && sees(j, k)) {
                continue;
            }
            table.push(j);
            at[j] = tables.len() as i64;
        }
        tables.push(table);
    }
    tables
}

/// A JS comparator `d || a - b`: `d` where it is a number other than nought, else the index order.
fn by_then_index(d: f64, a: usize, b: usize) -> std::cmp::Ordering {
    if d != 0.0 && !d.is_nan() {
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    } else {
        a.cmp(&b)
    }
}

/// `inSight(collider, a, b)`: the line between two places TABLE_SIGHT_M over the floor clear of the collider.
pub fn in_sight(collider: Option<&dyn RoomCollider>, a: &[f64; 3], b: &[f64; 3]) -> bool {
    let d = hypot(b[0] - a[0], b[2] - a[2]);
    let Some(c) = collider.filter(|c| c.casts()) else { return true };
    if d.is_nan() || d <= 0.0 {
        return true;
    }
    let hit = c.raycast([a[0], a[1] + TABLE_SIGHT_M, a[2]], [(b[0] - a[0]) / d, 0.0, (b[2] - a[2]) / d], d);
    !hit.is_some_and(f64::is_finite)
}

/// `inView(collider, eye, p)`: the line from the eye to the middle of one standing at `p`, clear of the collider.
pub fn in_view(collider: Option<&dyn RoomCollider>, eye: &[f64; 3], p: &[f64; 3]) -> bool {
    let to = [p[0] - eye[0], p[1] + TABLE_SIGHT_M - eye[1], p[2] - eye[2]];
    let d = hypot_n(&to);
    let Some(c) = collider.filter(|c| c.casts()) else { return true };
    if d.is_nan() || d <= 0.0 {
        return true;
    }
    let hit = c.raycast(*eye, [to[0] / d, to[1] / d, to[2] / d], d);
    !hit.is_some_and(f64::is_finite)
}

fn mean(spots: &[[f64; 3]], table: &[usize], axis: usize) -> f64 {
    table.iter().fold(0.0, |a, &k| a + spots[k][axis]) / table.len() as f64
}

/// `faceOf(spots, table, i, collider)`: where one alone at a place faces - their table's middle where it has more
/// places than theirs, else a step out the most open of ROOM_STEPS' ways (to OPEN_M).
pub fn face_of(spots: &[[f64; 3]], table: &[usize], i: usize, collider: Option<&dyn RoomCollider>) -> [f64; 3] {
    let p = spots[i];
    if table.len() > 1 {
        return [mean(spots, table, 0), p[1], mean(spots, table, 2)];
    }
    let mut best: Option<[f64; 2]> = None;
    let mut far = -1.0;
    for [dx, dz] in ROOM_STEPS {
        let n = hypot(dx, dz);
        let hit = collider
            .filter(|c| c.casts())
            .and_then(|c| c.raycast([p[0], p[1] + TABLE_SIGHT_M, p[2]], [dx / n, 0.0, dz / n], OPEN_M));
        let d = hit.filter(|h| h.is_finite()).unwrap_or(OPEN_M);
        if d > far + 1e-9 {
            far = d;
            best = Some([dx / n, dz / n]);
        }
    }
    [p[0] + best.map_or(0.0, |b| b[0]), p[1], p[2] + best.map_or(1.0, |b| b[1])]
}

/// `spreadTables(spots, tables)`: the deal's tables, each next the first whose middle stands TABLE_GAP_M from every
/// table's before it while any does; then the rest in the deal's order.
pub fn spread_tables(spots: &[[f64; 3]], tables: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut left: Vec<(Vec<usize>, f64, f64)> =
        tables.iter().map(|tb| (tb.clone(), mean(spots, tb, 0), mean(spots, tb, 2))).collect();
    let mut out: Vec<(Vec<usize>, f64, f64)> = Vec::new();
    while let Some(k) = left.iter().position(|a| out.iter().all(|b| hypot(a.1 - b.1, a.2 - b.2) >= TABLE_GAP_M)) {
        out.push(left.remove(k));
    }
    out.into_iter().chain(left).map(|a| a.0).collect()
}

/// One stood in the room as `stirPlace` reads them: their place (-1: up in their room) and whether they walk.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub id: String,
    pub spot: i64,
    pub walking: bool,
}

/// `stirPlace(room, standing, id, spot, stirs, walkable)`: where one stirring makes for - a table where one stands
/// alone (the nearest, CROWD_M from every other table's people), else a place of their own their dice pick; -1 none.
pub fn stir_place(
    spots: &[[f64; 3]],
    table_of: &[i64],
    standing: &[Standing],
    id: &str,
    spot: usize,
    stirs: u32,
    walkable: &dyn Fn(&[f64; 3], &[f64; 3]) -> bool,
) -> i64 {
    let at = spots[spot];
    let mut taken: HashSet<i64> = standing.iter().map(|x| x.spot).collect();
    taken.insert(spot as i64);
    let free: Vec<usize> =
        (0..spots.len()).filter(|&i| !taken.contains(&(i as i64)) && d2(&spots[i], &at) <= INDOOR_WALK_M).collect();
    let mut alone: HashMap<i64, u32> = HashMap::new();
    for x in standing {
        if x.id != id && !x.walking && x.spot >= 0 {
            *alone.entry(table_of[x.spot as usize]).or_insert(0) += 1;
        }
    }
    let theirs: Vec<&Standing> = standing.iter().filter(|x| x.id != id && x.spot >= 0).collect();
    let apart = |i: usize, p: &[f64; 3]| d2(&spots[i], p);
    let mut company: Vec<usize> = free
        .iter()
        .copied()
        .filter(|&i| {
            table_of[i] != table_of[spot]
                && alone.get(&table_of[i]) == Some(&1)
                && theirs
                    .iter()
                    .all(|x| table_of[x.spot as usize] == table_of[i] || apart(i, &spots[x.spot as usize]) >= CROWD_M)
        })
        .collect();
    company.sort_by(|&a, &b| by_then_index(apart(a, &at) - apart(b, &at), a, b));
    if let Some(&i) = company.iter().find(|&&i| walkable(&at, &spots[i])) {
        return i as i64;
    }
    let clear: HashMap<usize, f64> = free
        .iter()
        .map(|&i| (i, theirs.iter().fold(f64::INFINITY, |m, x| m.min(apart(i, &spots[x.spot as usize])))))
        .collect();
    let mut sorted = free.clone();
    sorted.sort_by(|&a, &b| by_then_index(clear[&b] - clear[&a], a, b));
    let Some(first) = sorted.into_iter().find(|&i| walkable(&at, &spots[i])) else { return -1 };
    let floor = TABLE_GAP_M.min(clear[&first]);
    let own: Vec<usize> = free.iter().copied().filter(|i| clear[i] >= floor).collect();
    let roll = lw_seed(&[f64::from(text_seed(id)), f64::from(stirs), f64::from(0x67)]) as usize % own.len();
    for k in 0..own.len() {
        let i = own[(roll + k) % own.len()];
        if i == first || walkable(&at, &spots[i]) {
            return i as i64;
        }
    }
    first as i64
}

/// The building's own deal of its spots: a seeded order, the same for every reader.
pub fn deal_of(key: f64, n: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut h = to_uint32(key * 2654435761.0);
    for i in (1..n).rev() {
        h = to_uint32(f64::from(imul(f64::from(h ^ (h >> 15)), 2246822519.0)) + i as f64);
        let j = h as usize % (i + 1);
        order.swap(i, j);
    }
    order
}

/// What the room reads of its town: dfo-society's [`LivingTown`], or a stand-in in a test.
pub trait IndoorTown {
    fn inside_at(&mut self, key: f64, t: f64) -> Vec<(Res, LEntry)>;
    fn lodgers_at(&mut self, key: f64, day: f64) -> Vec<Res>;
    fn day_of(&self, t: f64) -> f64;
    /// The meetings' beat (a round and a line, in the clock's minutes), or none.
    fn talk_beat(&self) -> Option<(f64, f64)>;
    fn type_of(&self, key: f64) -> f64;
    fn greeting_for(&mut self, res: &Res, t: f64, stopped: bool) -> Option<String>;
    fn line_ctx(&self, t: f64) -> TownCtx;
    /// The crime noted in the regard of `id` on `day`.
    fn note_crime(&mut self, id: &str, day: f64);
}

impl IndoorTown for LivingTown {
    fn inside_at(&mut self, key: f64, t: f64) -> Vec<(Res, LEntry)> {
        LivingTown::inside_at(self, key, t)
    }
    fn lodgers_at(&mut self, key: f64, day: f64) -> Vec<Res> {
        LivingTown::lodgers_at(self, key, day)
    }
    fn day_of(&self, t: f64) -> f64 {
        LivingTown::day_of(self, t)
    }
    fn talk_beat(&self) -> Option<(f64, f64)> {
        Some(LivingTown::talk_beat(self))
    }
    fn type_of(&self, key: f64) -> f64 {
        LivingTown::type_of(self, key)
    }
    fn greeting_for(&mut self, res: &Res, t: f64, stopped: bool) -> Option<String> {
        LivingTown::greeting_for(self, res, t, stopped)
    }
    fn line_ctx(&self, t: f64) -> TownCtx {
        LivingTown::line_ctx(self, t)
    }
    fn note_crime(&mut self, id: &str, day: f64) {
        if let Some(rel) = self.host.relations_mut() {
            rel.note(id, "crime", day, None);
        }
    }
}

/// The building the player is in and what the host reads of it this frame (the JS's `deps`).
pub struct IndoorWorld<'a> {
    /// The building's key; none: no building, or not a living town's.
    pub key: Option<f64>,
    /// The residents it holds when it is not the census's to fill (a family's house: its own).
    pub only: Option<&'a dyn Fn(&Resident) -> bool>,
    pub collider: Option<&'a dyn RoomCollider>,
    /// The collider with every door shut as its build hung them (`doorsShut`): the room is laid out by it.
    pub shut: Option<&'a dyn RoomCollider>,
    pub floor_at: FloorAt<'a>,
    /// Where the player came in (feet, the room's frame).
    pub origin: Option<[f64; 3]>,
    /// The building's static people, every one.
    pub static_feet: &'a [[f64; 3]],
    /// Every door's landing.
    pub ways_in: &'a [[f64; 3]],
    /// The town's clock (minutes).
    pub clock: f64,
    /// Whether the room is whole (nothing loading).
    pub ready: bool,
    /// The room's beds (the Rest markers' feet) and the index of the one the player rents (-1 none).
    pub beds: &'a [[f64; 3]],
    pub rented: i64,
    /// The reader's own quest's people, kept clear when one is placed.
    pub quest_feet: &'a [[f64; 3]],
}

/// One drawn body (the list the JS hands `sprites.sync`).
#[derive(Clone, Debug, PartialEq)]
pub struct IndoorBody {
    pub key: String,
    pub res: Res,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub dist_m: f64,
    /// The still picture a courtier stands as (archive, record).
    pub flat: Option<(i32, i32)>,
}

/// A line said over a speaker's head.
#[derive(Clone, Debug, PartialEq)]
pub struct IndoorSaid {
    pub id: String,
    pub text: String,
    pub kind: &'static str,
}

/// Who stands where, for the probes and the pins.
#[derive(Clone, Debug, PartialEq)]
pub struct StoodRow {
    pub id: String,
    pub at: Option<[f64; 3]>,
    pub table: i64,
    pub walking: bool,
    pub bed: i64,
    pub flat: Option<(i32, i32)>,
}

#[derive(Clone, Debug)]
struct Walk {
    from: [f64; 3],
    to: [f64; 3],
    t: f64,
    dur: f64,
}

#[derive(Clone, Debug)]
struct Stood {
    res: Res,
    spot: i64,
    bed: i64,
    next: f64,
    stirs: u32,
    walk: Option<Walk>,
    flat: Option<(i32, i32)>,
}

struct Room {
    key: f64,
    spots: Vec<[f64; 3]>,
    face: Vec<[f64; 3]>,
    order: Vec<usize>,
    table_of: Vec<i64>,
    beds: Vec<BedStand>,
    holds: usize,
}

/// One at a table this frame: their id, themselves and their place.
type Mate = (String, Res, usize);

struct Company {
    ids: String,
    since: f64,
    carry: Option<Circle>,
    circle: Option<Circle>,
}

/// `createLivingIndoors(deps)`'s state: the room, who stands where, the tables' talk and the words to the player.
#[derive(Default)]
pub struct LivingIndoors {
    room: Option<Room>,
    stood: Vec<(String, Stood)>,
    inside: Vec<(Res, LEntry)>,
    bed_of: Vec<(String, usize)>,
    table_at: HashMap<String, i64>,
    timer: f64,
    arriving: bool,
    list: Vec<IndoorBody>,
    circles: Vec<Circle>,
    in_circle: HashSet<String>,
    staying: HashSet<String>,
    company: HashMap<i64, Company>,
    scripts: ExchangeMemo,
    words: Vec<(String, String, f64)>,
    greeted: HashMap<String, (f64, bool)>,
    real_now: f64,
    last_feet: Option<[f64; 3]>,
}

fn stir_wait(id: &str, n: u32) -> f64 {
    let r = lw_seed(&[f64::from(text_seed(id)), f64::from(n), f64::from(0x73746972_u32)]) % 1000;
    INDOOR_STIR_S[0] + f64::from(r) / 1000.0 * (INDOOR_STIR_S[1] - INDOOR_STIR_S[0])
}

fn quest_held(p: &[f64; 3], quest: &[[f64; 3]]) -> bool {
    quest.iter().any(|q| d2(p, q) < INDOOR_CLEAR_M)
}

fn talker(res: &Resident) -> Talker {
    Talker { id: res.id.clone(), name: res.name.clone(), job: res.job.clone() }
}

fn with_class(res: &Res) -> Res {
    let mut r = (**res).clone();
    r.cls = town_class_of(&r.id, &r.job, r.cls, Some(r.faction));
    Rc::new(r)
}

impl LivingIndoors {
    pub fn new() -> Self {
        LivingIndoors { timer: f64::INFINITY, arriving: true, ..Default::default() }
    }

    /// `clear()`: every body freed - the building left, the living world off, the host's teardown. The greetings'
    /// rests and the real clock are kept across rooms, as the street keeps its.
    pub fn clear(&mut self) {
        let greeted = std::mem::take(&mut self.greeted);
        let real_now = self.real_now;
        *self = LivingIndoors::new();
        self.greeted = greeted;
        self.real_now = real_now;
    }

    pub fn size(&self) -> usize {
        self.stood.len()
    }

    /// Whether the room's collider lets one walk the line from `a` to `b` (feet).
    fn walkable(collider: Option<&dyn RoomCollider>, a: &[f64; 3], b: &[f64; 3]) -> bool {
        let Some(c) = collider else { return false };
        let mut q = [a[0], a[1] + 0.05, a[2]];
        if !c.walk(&mut q, b[0] - a[0], 0.0, b[2] - a[2], 1.8) {
            return false;
        }
        hypot(q[0] - b[0], q[2] - b[2]) < 0.25
    }

    fn lay(&mut self, w: &IndoorWorld, key: f64, feet: [f64; 3]) {
        let origin = w.origin.unwrap_or(feet);
        let collider = w.collider.map(|c| w.shut.unwrap_or(c));
        let beds: Vec<BedStand> =
            collider.map_or_else(Vec::new, |c| w.beds.iter().map(|m| bed_stand(*m, c, w.floor_at)).collect());
        let spots = match collider {
            Some(c) => {
                let mut clear: Vec<[f64; 3]> = w.static_feet.to_vec();
                clear.extend(beds.iter().map(|b| b.feet));
                sound_room(origin, c, w.floor_at, &clear, w.ways_in)
            }
            None => Vec::new(),
        };
        let sees = |i: usize, j: usize| in_sight(collider, &spots[i], &spots[j]);
        let groups = spread_tables(&spots, &tables_of(&spots, &deal_of(key, spots.len()), &sees));
        let mut table_of = vec![-1i64; spots.len()];
        for (ti, tb) in groups.iter().enumerate() {
            for &i in tb {
                table_of[i] = ti as i64;
            }
        }
        let face = (0..spots.len()).map(|i| face_of(&spots, &groups[table_of[i] as usize], i, collider)).collect();
        let holds =
            INDOOR_HOLD_MIN.max(((spots.len() as f64 * INDOOR_APART_M.powi(2)) / INDOOR_FLOOR_M2).ceil() as usize);
        let order = groups.concat();
        self.room = Some(Room { key, spots, face, order, table_of, beds, holds });
    }

    fn place_of(room: &Room, s: &Stood) -> [f64; 3] {
        if s.bed >= 0 {
            return room.beds[s.bed as usize].feet;
        }
        if let Some(wk) = &s.walk {
            let k = wk.t / wk.dur;
            return [wk.from[0] + (wk.to[0] - wk.from[0]) * k, wk.to[1], wk.from[2] + (wk.to[2] - wk.from[2]) * k];
        }
        room.spots[s.spot as usize]
    }

    /// One frame inside: the room sounded on the way in, who is inside read on its beat, comings and goings where
    /// the player is not looking, the tables' circles dealt. Answers the bodies to draw. `town` none: not a living
    /// town's building.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        w: &IndoorWorld,
        town: Option<&mut dyn IndoorTown>,
        dt: f64,
        feet: [f64; 3],
        view_yaw: f64,
        eye: [f64; 3],
    ) -> &[IndoorBody] {
        let (Some(key), Some(town)) = (w.key, town) else {
            if self.room.is_some() || !self.stood.is_empty() {
                self.clear();
            }
            return &self.list;
        };
        if !w.ready {
            if self.room.is_some() || !self.stood.is_empty() {
                self.clear();
            }
            return &self.list;
        }
        if self.room.as_ref().is_none_or(|r| r.key != key) {
            self.clear();
            self.lay(w, key, feet);
        }
        self.timer += dt;
        self.real_now += dt;
        let t = w.clock;
        let room = self.room.as_ref().expect("laid above");
        let bed_for = |bed_of: &[(String, usize)], res: &Res, e: &LEntry| -> i64 {
            if e.kind == "home" {
                bed_of.iter().find(|(id, _)| *id == res.id).map_or(-1, |(_, b)| *b as i64)
            } else {
                -1
            }
        };
        if self.timer >= INDOOR_TICK_S {
            self.timer = 0.0;
            let lodgers = if room.beds.is_empty() { Vec::new() } else { town.lodgers_at(key, town.day_of(t)) };
            let ids: Vec<&str> = lodgers.iter().map(|r| r.id.as_str()).collect();
            self.bed_of = beds_of(&ids, room.beds.len(), key, w.rented);
            self.inside.clear();
            let mut on_floor = 0;
            for (res, e) in town.inside_at(key, t) {
                if w.only.is_some_and(|only| !only(&res)) {
                    continue;
                }
                if self.inside.len() >= INDOOR_MAX {
                    break;
                }
                if bed_for(&self.bed_of, &res, &e) < 0 {
                    let was = on_floor;
                    on_floor += 1;
                    if was >= room.holds {
                        continue;
                    }
                }
                self.inside.push((res, e));
            }
        }
        let arriving = self.arriving;
        let unseen = |p: &[f64; 3]| {
            let dx = p[0] - feet[0];
            let dz = p[2] - feet[2];
            arriving
                || dx * sin(view_yaw) + dz * cos(view_yaw) <= 0.0
                || (hypot(dx, dz) > INDOOR_SEEN_M && !in_view(w.collider, &eye, p))
        };
        let quest = w.quest_feet;
        let want: Vec<(String, i64)> =
            self.inside.iter().map(|(res, e)| (res.id.clone(), bed_for(&self.bed_of, res, e))).collect();
        let want_of = |id: &str| want.iter().find(|(w, _)| w == id).map(|(_, b)| *b);
        self.stood.retain(|(id, s)| !(want_of(id).is_none_or(|b| b != s.bed) && unseen(&Self::place_of(room, s))));
        for (res, e) in &self.inside {
            if self.stood.iter().any(|(id, _)| *id == res.id) {
                continue;
            }
            let bed = bed_for(&self.bed_of, res, e);
            let next = self.real_now + stir_wait(&res.id, 0);
            if bed >= 0 {
                if unseen(&room.beds[bed as usize].feet) {
                    let s = Stood { res: with_class(res), spot: -1, bed, next, stirs: 0, walk: None, flat: None };
                    self.stood.push((res.id.clone(), s));
                }
                continue;
            }
            let taken: HashSet<i64> = self.stood.iter().map(|(_, s)| s.spot).collect();
            let spot = room
                .order
                .iter()
                .copied()
                .find(|&i| !taken.contains(&(i as i64)) && !quest_held(&room.spots[i], quest));
            let Some(spot) = spot else { break };
            if !unseen(&room.spots[spot]) {
                continue;
            }
            let s = Stood { res: with_class(res), spot: spot as i64, bed: -1, next, stirs: 0, walk: None, flat: None };
            self.stood.push((res.id.clone(), s));
        }
        // the room astir: one in no talking circle (the last frame's) whose wait is up makes for another place
        for k in 0..self.stood.len() {
            let real_now = self.real_now;
            let (id, s) = &mut self.stood[k];
            if s.bed >= 0 {
                continue;
            }
            if let Some(wk) = &mut s.walk {
                wk.t += dt;
                if wk.t >= wk.dur {
                    s.walk = None;
                    s.next = real_now + stir_wait(id, s.stirs);
                }
                continue;
            }
            if self.staying.contains(id.as_str()) || real_now < s.next {
                continue;
            }
            s.stirs += 1;
            let (id, stirs, spot) = (id.clone(), s.stirs, s.spot as usize);
            let standing: Vec<Standing> = self
                .stood
                .iter()
                .map(|(oid, x)| Standing { id: oid.clone(), spot: x.spot, walking: x.walk.is_some() })
                .collect();
            let walk_ok = |a: &[f64; 3], q: &[f64; 3]| !quest_held(q, quest) && Self::walkable(w.collider, a, q);
            let to = stir_place(&room.spots, &room.table_of, &standing, &id, spot, stirs, &walk_ok);
            let s = &mut self.stood[k].1;
            if to < 0 {
                s.next = real_now + stir_wait(&id, stirs);
                continue;
            }
            let from = room.spots[spot];
            let dest = room.spots[to as usize];
            s.walk = Some(Walk {
                from,
                to: dest,
                t: 0.0,
                dur: hypot(dest[0] - from[0], dest[2] - from[2]) / INDOOR_WALK_SPEED,
            });
            s.spot = to;
        }
        // who stands at each table, in the order first stood
        let mut tables: Vec<(i64, Vec<Mate>)> = Vec::new();
        self.table_at.clear();
        for (id, s) in &self.stood {
            if s.walk.is_some() || s.bed >= 0 {
                continue;
            }
            let ti = room.table_of[s.spot as usize];
            match tables.iter_mut().find(|(k, _)| *k == ti) {
                Some((_, at)) => at.push((id.clone(), s.res.clone(), s.spot as usize)),
                None => tables.push((ti, vec![(id.clone(), s.res.clone(), s.spot as usize)])),
            }
            self.table_at.insert(id.clone(), ti);
        }
        // the tables' circles: a table's company meets from the minute it sat down as it is, a round at a time
        let beat = town.talk_beat();
        self.circles.clear();
        self.in_circle.clear();
        self.staying.clear();
        self.company.retain(|ti, _| tables.iter().any(|(k, _)| k == ti));
        for (ti, at) in &tables {
            let Some((round_min, line_min)) = beat.filter(|_| at.len() >= 2) else {
                self.company.remove(ti);
                continue;
            };
            let mut sorted: Vec<&str> = at.iter().map(|m| m.0.as_str()).collect();
            sorted.sort_by(|a, b| dfo_js::utf16_cmp(a, b));
            let ids = sorted.join(",");
            let fresh = self.company.get(ti).is_none_or(|co| co.ids != ids);
            if fresh {
                // one come mid-exchange waits for it: the company there talks it out first
                let was = self.company.get(ti).and_then(|co| {
                    let c = co.circle.as_ref()?;
                    if !c.members.iter().all(|m| at.iter().any(|x| x.0 == m.id)) {
                        return None;
                    }
                    exchange_at(c, t, line_min).map(|x| (x, c.clone()))
                });
                let co = match was {
                    Some((x, c)) => Company { ids, since: x.s + SLOT_LINES * line_min, carry: Some(c), circle: None },
                    None => Company { ids, since: t, carry: None, circle: None },
                };
                self.company.insert(*ti, co);
            }
            let co = self.company.get_mut(ti).expect("set above");
            if let Some(carry) = co.carry.as_ref().filter(|_| t < co.since) {
                self.circles.push(carry.clone());
                for m in &carry.members {
                    self.in_circle.insert(m.id.clone());
                    self.staying.insert(m.id.clone());
                }
                continue;
            }
            co.carry = None;
            let round = 0f64.max(((t - co.since) / round_min).floor());
            let start = co.since + round * round_min;
            co.circle = None;
            let who: Vec<Talker> = at.iter().map(|m| talker(&m.1)).collect();
            let key_s = format!("in:{}:{}:{}", num_str(key), ti, num_str(co.since));
            let beat_min = GATHER_BEAT_S * round_min / ROUND_S;
            for c in deal_circles(&key_s, &who, round, start, start + round_min, beat_min) {
                let on = t - co.since < round_min || exchange_at(&c, t, line_min).is_some();
                for m in &c.members {
                    self.in_circle.insert(m.id.clone());
                    if on {
                        self.staying.insert(m.id.clone());
                    }
                }
                if co.circle.is_none() {
                    co.circle = Some(c.clone());
                }
                self.circles.push(c);
            }
        }
        // the palace's courtiers keeping their place alone stand as the court's still pictures
        let court = town.type_of(key) == PALACE;
        for (id, s) in &mut self.stood {
            let want =
                if court && s.res.job == "courtier" && s.bed < 0 && s.walk.is_none() && !self.in_circle.contains(id) {
                    still_flat_of(&s.res.id, s.res.sex, "court")
                } else {
                    None
                };
            if want == s.flat {
                continue;
            }
            if want.is_none() || unseen(&Self::place_of(room, s)) {
                s.flat = want;
            }
        }
        self.arriving = false;
        self.list.clear();
        for (id, s) in &self.stood {
            let key = format!("in:{id}");
            if s.bed >= 0 {
                let st = room.beds[s.bed as usize];
                let dist_m = d2(&st.feet, &feet);
                self.list.push(IndoorBody {
                    key,
                    res: s.res.clone(),
                    feet: st.feet,
                    yaw: st.yaw,
                    moving: false,
                    dist_m,
                    flat: None,
                });
                continue;
            }
            if let Some(wk) = &s.walk {
                let p = Self::place_of(room, s);
                let yaw = atan2(wk.to[0] - wk.from[0], wk.to[2] - wk.from[2]);
                self.list.push(IndoorBody {
                    key,
                    res: s.res.clone(),
                    feet: p,
                    yaw,
                    moving: true,
                    dist_m: d2(&p, &feet),
                    flat: None,
                });
                continue;
            }
            let p = room.spots[s.spot as usize];
            let ti = room.table_of[s.spot as usize];
            let mates = tables.iter().find(|(k, _)| *k == ti).map_or(&[][..], |(_, m)| &m[..]);
            let toward = if mates.len() > 1 {
                let n = mates.len() as f64;
                [
                    mates.iter().fold(0.0, |a, m| a + room.spots[m.2][0]) / n,
                    0.0,
                    mates.iter().fold(0.0, |a, m| a + room.spots[m.2][2]) / n,
                ]
            } else {
                room.face[s.spot as usize]
            };
            let yaw = atan2(toward[0] - p[0], toward[2] - p[2]);
            self.list.push(IndoorBody {
                key,
                res: s.res.clone(),
                feet: p,
                yaw,
                moving: false,
                dist_m: d2(&p, &feet),
                flat: s.flat,
            });
        }
        // the street's word for the player passing close, or stopped before one who kept quiet
        let still = self.last_feet.is_some_and(|l| hypot(feet[0] - l[0], feet[2] - l[2]) < 1e-3);
        self.last_feet = Some(feet);
        for (id, s) in &self.stood {
            let p = Self::place_of(room, s);
            let dist = d2(&p, &feet);
            if self.in_circle.contains(id)
                || dist > GREET_RANGE
                || (p[1] - feet[1]).abs() > 1.2
                || !in_view(w.collider, &eye, &p)
            {
                continue;
            }
            let stopped = still && dist <= PERSON_IDLE_DISTANCE;
            if let Some(&(lt, said)) = self.greeted.get(id) {
                if t >= lt && t - lt < GREET_REST_MIN && (said || !stopped) {
                    continue;
                }
            }
            let text = town.greeting_for(&s.res, t, stopped);
            self.greeted.insert(id.clone(), (t, text.is_some()));
            if let Some(text) = text {
                let until = self.real_now + GREET_S;
                match self.words.iter_mut().find(|x| x.0 == *id) {
                    Some(x) => (x.1, x.2) = (text, until),
                    None => self.words.push((id.clone(), text, until)),
                }
            }
        }
        if self.greeted.len() > 512 {
            self.greeted.retain(|_, (lt, _)| t - *lt < GREET_REST_MIN);
        }
        &self.list
    }

    /// What is being said in the room this moment: each talking circle's line over its speaker, a minstrel's song,
    /// and the words to the player, within LINE_RANGE of `eye`.
    pub fn speech(
        &mut self,
        key: Option<f64>,
        town: Option<&dyn IndoorTown>,
        clock: f64,
        eye: [f64; 3],
    ) -> Vec<IndoorSaid> {
        let mut out = Vec::new();
        let (Some(key), Some(town)) = (key, town) else { return out };
        if self.room.is_none() || self.stood.is_empty() {
            return out;
        }
        let t = clock;
        let list = &self.list;
        let heard = |id: &str| {
            list.iter().any(|b| b.res.id == id && hypot(b.feet[0] - eye[0], b.feet[2] - eye[2]) <= LINE_RANGE)
        };
        let tctx = town.line_ctx(t);
        if !self.circles.is_empty() {
            if let Some((_, line_min)) = town.talk_beat() {
                let mut ctx = tctx.line_ctx();
                ctx.room = room_kind_of(town.type_of(key)).map(str::to_string);
                if self.scripts.len() > 2048 {
                    self.scripts.clear();
                }
                for c in &self.circles {
                    if let Some(line) = circle_line(c, t, line_min, &ctx, Some(&mut self.scripts)) {
                        if heard(&line.who.id) {
                            out.push(IndoorSaid { id: line.who.id, text: line.text, kind: "talk" });
                        }
                    }
                }
            }
        }
        let fill: Vec<(&str, &str)> = [("town", &tctx.town), ("region", &tctx.region), ("weather", &tctx.weather)]
            .into_iter()
            .filter_map(|(k, v)| v.as_deref().map(|v| (k, v)))
            .chain(std::iter::once(("player", tctx.player.as_str())))
            .collect();
        for (id, st) in &self.stood {
            if st.res.job != "minstrel" || self.in_circle.contains(id) || st.walk.is_some() || st.bed >= 0 {
                continue;
            }
            if let Some(text) = minstrel_line(id, t, &fill) {
                if heard(id) {
                    out.push(IndoorSaid { id: id.clone(), text, kind: "talk" });
                }
            }
        }
        let real_now = self.real_now;
        self.words.retain(|w| w.2 > real_now);
        for (id, text, _) in &self.words {
            if heard(id) {
                out.push(IndoorSaid { id: id.clone(), text: text.clone(), kind: "talk" });
            }
        }
        out
    }

    /// The bodies drawn this frame (the building's billboard pass; each one's talk seat is its feet).
    pub fn bodies(&self) -> &[IndoorBody] {
        &self.list
    }

    /// A hand caught in a purse here: the crime in the regard of the one robbed and of every resident within the
    /// street's witness reach. Answers the resident's id, or none.
    pub fn caught(
        &self,
        town: Option<&mut dyn IndoorTown>,
        clock: f64,
        id: &str,
        at: Option<[f64; 3]>,
    ) -> Option<String> {
        let town = town?;
        if id.is_empty() {
            return None;
        }
        let day = town.day_of(clock);
        town.note_crime(id, day);
        for b in &self.list {
            let w = &b.res.id;
            let Some(at) = at else { continue };
            if w == id || d2(&b.feet, &at) > WITNESS_M {
                continue;
            }
            town.note_crime(w, day);
        }
        Some(id.to_string())
    }

    /// Who stands where, and at which table (the probes; the pins).
    pub fn stood(&self) -> Vec<StoodRow> {
        let room = self.room.as_ref();
        self.stood
            .iter()
            .map(|(id, s)| {
                let at = room.map(|r| if s.bed >= 0 { r.beds[s.bed as usize].feet } else { r.spots[s.spot as usize] });
                let table = match self.table_at.get(id) {
                    Some(t) => *t,
                    None if s.bed >= 0 => -1,
                    None => room.map_or(-1, |r| r.table_of[s.spot as usize]),
                };
                StoodRow { id: id.clone(), at, table, walking: s.walk.is_some(), bed: s.bed, flat: s.flat }
            })
            .collect()
    }

    /// Where a lodger stands by each of the room's beds.
    pub fn beds(&self) -> &[BedStand] {
        self.room.as_ref().map_or(&[], |r| &r.beds)
    }

    /// The room's spots.
    pub fn spots(&self) -> &[[f64; 3]] {
        self.room.as_ref().map_or(&[], |r| &r.spots)
    }

    /// The table each of the room's spots is at.
    pub fn table_of(&self) -> &[i64] {
        self.room.as_ref().map_or(&[], |r| &r.table_of)
    }
}
