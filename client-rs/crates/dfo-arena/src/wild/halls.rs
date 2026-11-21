//! The zone's halls (its dungeons) and their foes, ported from `src/systems/wild/wildDungeons.js`: each day picks
//! halls per ring, spread apart and deep within their ring, on free cells; a hall's foes are the ring's.
//!
//! CLIENT-DECIDES: the day's halls and their foes are drawn by each client from the day and the mask.

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js::{to_int32, to_number, to_uint32};
use super::mask::{mask_world, ring_of_depth, WildMask};
use super::zone::WILD_RINGS;

/// `WILD_DUNGEONS_PER_RING`: halls in rings 1..4.
pub const WILD_DUNGEONS_PER_RING: [usize; 4] = [10, 8, 6, 4];
/// `WILD_HALL_SPACING`: the cells kept between halls, first asked.
pub const WILD_HALL_SPACING: f64 = 3.0;
/// `WILD_HALL_POOL_MAX`: the most cells of a band, a level or a ring `free` is asked of.
pub const WILD_HALL_POOL_MAX: usize = 240;

/// mulberry32, the halls' seeded draw (`src/systems/wild/wildDungeons.js` `rng`).
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `Math.imul(a, b)`.
fn imul(a: i32, b: u32) -> i32 {
    a.wrapping_mul(b as i32)
}

/// The halls' and giants' integer hash (`src/systems/wild/wildDungeons.js` / `src/systems/wild/wildGiants.js` `mix`).
pub fn mix(a: f64, b: f64) -> u32 {
    let a = to_int32(a) as u32;
    let b = to_int32(b) as u32;
    let mut h = a ^ (b.wrapping_add(0x7f4a_7c15).wrapping_mul(0x9e37_79b1));
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

fn ring_of(mask: &WildMask, i: usize) -> u32 {
    ring_of_depth(mask, mask.depth.get(i).map_or(0.0, |d| f64::from(*d)))
}

/// `wildRingBorderDistance`: each zone cell's steps (4-way) to a cell of another ring, 1 at a ring's border, -1 off.
pub fn wild_ring_border_distance(mask: &WildMask) -> Vec<i16> {
    if !mask.is_sound() {
        return vec![-1; mask.width * mask.height];
    }
    let (w, h) = (mask.width as i64, mask.height as i64);
    let b = mask.bbox.unwrap_or(super::mask::CellBox { x0: 0, y0: 0, x1: w - 1, y1: h - 1 });
    let mut dist = vec![-1i16; mask.width * mask.height];
    let mut queue: Vec<usize> = Vec::new();
    const N4: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for y in b.y0..=b.y1 {
        for x in b.x0..=b.x1 {
            let i = (y * w + x) as usize;
            let r = ring_of(mask, i);
            if r == 0 {
                continue;
            }
            for (dx, dy) in N4 {
                let (nx, ny) = (x + dx, y + dy);
                let nr = if nx >= 0 && ny >= 0 && nx < w && ny < h { ring_of(mask, (ny * w + nx) as usize) } else { 0 };
                if nr != r {
                    dist[i] = 1;
                    queue.push(i);
                    break;
                }
            }
        }
    }
    let mut q = 0;
    while q < queue.len() {
        let i = queue[q];
        q += 1;
        let (x, y) = ((i % mask.width) as i64, (i / mask.width) as i64);
        let r = ring_of(mask, i);
        for (dx, dy) in N4 {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let j = (ny * w + nx) as usize;
            if dist[j] != -1 || ring_of(mask, j) != r {
                continue;
            }
            dist[j] = dist[i] + 1;
            queue.push(j);
        }
    }
    dist
}

/// A hall of the day (`wildHallPicks`' entries).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WildHall {
    /// Its world map pixel.
    pub x: f64,
    pub y: f64,
    pub ring: u32,
    /// `"x,y"`.
    pub key: String,
    /// Its cell.
    pub cx: i64,
    pub cy: i64,
}

#[derive(Clone, Copy)]
struct Cell {
    x: i64,
    y: i64,
    bd: i16,
}

/// `thin`: `list` cut evenly to `max`, from a drawn offset (drawn only when it is cut).
fn thin(list: Vec<usize>, max: usize, rand: &mut impl FnMut() -> f64) -> Vec<usize> {
    if list.len() <= max {
        return list;
    }
    let step = list.len() as f64 / max as f64;
    let off = rand() * step;
    (0..max).map(|k| list[(m::floor(off + k as f64 * step) as usize).min(list.len() - 1)]).collect()
}

/// `wildHallPicks(mask, free, day, { poolMax })`: the day's halls, ring by ring. `free(x, y)` says whether a world
/// pixel may hold one.
/// CLIENT-DECIDES: the day's halls.
pub fn wild_hall_picks(mask: &WildMask, free: &dyn Fn(f64, f64) -> bool, day: f64, pool_max: usize) -> Vec<WildHall> {
    if !mask.is_sound() || mask.max_depth == 0 {
        return vec![];
    }
    let (w, h) = (mask.width as i64, mask.height as i64);
    let b = mask.bbox.unwrap_or(super::mask::CellBox { x0: 0, y0: 0, x1: w - 1, y1: h - 1 });
    let bd = wild_ring_border_distance(mask);
    let pixel_of = |cx: i64, cy: i64| {
        let (x, y) = mask_world(mask, cx as f64 + 0.5, cy as f64 + 0.5);
        (m::floor(x), m::floor(y))
    };
    let mut by_ring: Vec<Vec<Cell>> = vec![Vec::new(); WILD_RINGS as usize + 1];
    for y in b.y0..=b.y1 {
        for x in b.x0..=b.x1 {
            let i = (y * w + x) as usize;
            let r = ring_of(mask, i) as usize;
            if r != 0 {
                by_ring[r].push(Cell { x, y, bd: bd[i] });
            }
        }
    }
    let mut halls: Vec<WildHall> = Vec::new();
    let day_i = to_int32(day);
    for ring in 1..=WILD_RINGS {
        let want = WILD_DUNGEONS_PER_RING[ring as usize - 1];
        let cells = &by_ring[ring as usize];
        if want == 0 {
            continue;
        }
        let mut rand = mulberry32((imul(day_i.wrapping_add(1), 0x9e37_79b1) ^ imul(ring as i32, 0x85eb_ca6b)) as u32);
        let mut sift = mulberry32((imul(day_i.wrapping_add(7), 0x7feb_352d) ^ imul(ring as i32, 0x846c_a68b)) as u32);
        let mut known: Vec<Option<bool>> = vec![None; cells.len()];
        let mut is_free = |i: usize| -> bool {
            *known[i].get_or_insert_with(|| {
                let (x, y) = pixel_of(cells[i].x, cells[i].y);
                free(x, y)
            })
        };
        let idx_where =
            |f: &dyn Fn(&Cell) -> bool| -> Vec<usize> { (0..cells.len()).filter(|&i| f(&cells[i])).collect() };
        let mut deepest: Option<i16> = None;
        let mut levels: Vec<i16> = Vec::new();
        for c in cells {
            if !levels.contains(&c.bd) {
                levels.push(c.bd);
            }
        }
        levels.sort_by(|a, b| b.cmp(a));
        for lv in levels {
            let t = thin(idx_where(&|c| c.bd == lv), pool_max, &mut sift);
            if t.into_iter().any(&mut is_free) {
                deepest = Some(lv);
                break;
            }
        }
        let Some(deepest) = deepest else { continue };
        let max_bd = m::max(1.0, f64::from(deepest));
        let free_from = |min: f64, sift: &mut dyn FnMut() -> f64, is_free: &mut dyn FnMut(usize) -> bool| {
            let mut s = || sift();
            thin(idx_where(&|c| f64::from(c.bd) >= min), pool_max, &mut s)
                .into_iter()
                .filter(|&i| is_free(i))
                .collect::<Vec<_>>()
        };
        let mut floor = m::max(1.0, m::ceil(max_bd * 0.6));
        let mut pool = free_from(floor, &mut sift, &mut is_free);
        while pool.len() < want * 3 && floor > 2.0 {
            floor -= 1.0;
            pool = free_from(floor, &mut sift, &mut is_free);
        }
        let mut all: Option<Vec<usize>> = None;
        let mut get_all = |sift: &mut dyn FnMut() -> f64, is_free: &mut dyn FnMut(usize) -> bool| -> Vec<usize> {
            all.get_or_insert_with(|| {
                let mut s = || sift();
                thin((0..cells.len()).collect(), pool_max, &mut s).into_iter().filter(|&i| is_free(i)).collect()
            })
            .clone()
        };
        if pool.len() < want {
            let two = free_from(2.0, &mut sift, &mut is_free);
            pool = if two.len() >= want { two } else { get_all(&mut sift, &mut is_free) };
        }
        let far = |p: &Cell, also: &[usize], halls: &[WildHall]| -> f64 {
            let mut mm = f64::INFINITY;
            for q in halls {
                mm = m::min(mm, m::hypot2((p.x - q.cx) as f64, (p.y - q.cy) as f64));
            }
            for &j in also {
                let q = &cells[j];
                mm = m::min(mm, m::hypot2((p.x - q.x) as f64, (p.y - q.y) as f64));
            }
            mm
        };
        let mut picked: Vec<usize> = Vec::new();
        let tries: [(f64, bool); 5] =
            [(WILD_HALL_SPACING, false), (2.0, false), (1.0, false), (2.0, true), (1.0, true)];
        for (spacing, from_all) in tries {
            if picked.len() >= want {
                break;
            }
            let from = if from_all { get_all(&mut sift, &mut is_free) } else { pool.clone() };
            if picked.is_empty() {
                let first: Vec<usize> =
                    from.iter().copied().filter(|&i| far(&cells[i], &[], &halls) >= spacing).collect();
                if first.is_empty() {
                    continue;
                }
                picked.push(first[m::floor(rand() * first.len() as f64) as usize]);
            }
            while picked.len() < want {
                let mut best: Vec<(usize, f64)> = Vec::new();
                for &i in &from {
                    if picked.contains(&i) {
                        continue;
                    }
                    let d = far(&cells[i], &picked, &halls);
                    if d < spacing {
                        continue;
                    }
                    let s = d * (0.85 + 0.15 * m::min(1.0, f64::from(cells[i].bd) / max_bd));
                    best.push((i, s));
                }
                if best.is_empty() {
                    break;
                }
                dfo_js::sort_by(&mut best, |a, b| b.1 - a.1);
                best.truncate(3);
                picked.push(best[m::floor(rand() * best.len() as f64) as usize].0);
            }
        }
        for i in picked {
            let c = cells[i];
            let (x, y) = pixel_of(c.x, c.y);
            halls.push(WildHall {
                x,
                y,
                ring,
                key: format!("{},{}", super::js::num_str(x), super::js::num_str(y)),
                cx: c.x,
                cy: c.y,
            });
        }
    }
    halls
}

/// `wildHallAt`: the hall at world pixel (x, y).
pub fn wild_hall_at(halls: &[WildHall], x: f64, y: f64) -> Option<&WildHall> {
    halls.iter().find(|h| h.x == x && h.y == y)
}

/// `wildHallTemplateOk`: may this location's dungeon be cloned for a hall - never a graveyard.
pub fn wild_hall_template_ok(loc: Option<&Value>) -> bool {
    let mt = loc.and_then(|l| l.get("mapTableData"));
    let lt = mt.and_then(|t| t.get("locationType")).and_then(Value::as_f64);
    let dt = mt.and_then(|t| t.get("dungeonType")).and_then(Value::as_f64);
    let name = match loc.and_then(|l| l.get("name")) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => super::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => "[object Object]".into(),
    };
    let lower = name.to_lowercase();
    lt != Some(12.0) && dt != Some(18.0) && !lower.contains("cemetery") && !lower.contains("graveyard")
}

/// `WILD_HALL_FOES`: the mobile types a hall's foes become, by ring.
pub const WILD_HALL_FOES: [&[i64]; 4] = [
    &[9, 14, 19, 22, 24, 35, 36, 37, 38],
    &[9, 14, 19, 22, 23, 24, 25, 26, 27, 28, 36],
    &[22, 23, 25, 26, 27, 28, 29, 30, 32],
    &[25, 26, 27, 29, 30, 31, 32, 33],
];
/// `WILD_HALL_FOES.water`: a water foe's kinds (Dreugh, Lamia).
pub const WILD_HALL_WATER_FOES: &[i64] = &[41, 42];
// shortcut: private copy of src/characters/dungeonEnemies.js:WATER_SPECIES (owned by the foes' crate), dedupe at merge.
const WATER_SPECIES: [i64; 3] = [11, 41, 42];

/// `wildHallKeeps`: a class foe (DFU `IsClassEnemyId`) or one already of the halls' kinds keeps its type.
pub fn wild_hall_keeps(mobile_type: f64) -> bool {
    let class = to_int32(mobile_type) & 128 != 0;
    class || (mobile_type == mobile_type.trunc() && is_high(mobile_type as i64))
}

fn is_high(t: i64) -> bool {
    WILD_HALL_FOES.iter().any(|l| l.contains(&t)) || WILD_HALL_WATER_FOES.contains(&t)
}

/// `wildHallFoes(enemies, ring, seed)`: a hall's foes made the ring's, each by its place in the list and the seed.
/// CLIENT-DECIDES: the hall's foes.
pub fn wild_hall_foes(enemies: &[Value], ring: f64, seed: f64) -> Vec<Value> {
    let r = to_int32(ring);
    let r = if r == 0 { 1 } else { r };
    let pool = WILD_HALL_FOES[(r.clamp(1, WILD_RINGS as i32) - 1) as usize];
    let seed = f64::from(to_uint32(seed));
    enemies
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let Some(o) = e.as_object() else { return e.clone() };
            let mt = to_number(o.get("mobileType"));
            if wild_hall_keeps(mt) {
                return e.clone();
            }
            let water = mt == mt.trunc() && WATER_SPECIES.contains(&(mt as i64));
            let list = if water { WILD_HALL_WATER_FOES } else { pool };
            let mut o = o.clone();
            o.insert("mobileType".into(), Value::from(list[mix(seed, i as f64) as usize % list.len()]));
            o.insert("gender".into(), Value::from("unspecified"));
            o.insert("wildSwapped".into(), Value::Bool(true));
            Value::Object(o)
        })
        .collect()
}
