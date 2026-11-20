//! A town past the Bay's outline (src/world/townOutline.js, its noise from src/world/townShape.js `shapeWander`): the cells of
//! its template's grid it keeps, the rest laid as the open cell ([`TOWN_OUTLINE_BLOCK`]), a walled template's
//! south-west
//! cell its wall's carrier ([`town_wall_block_name`]).

use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

use dfo_assets::blocks::{BlocksFile, BuildingData};

/// The open cell's block: the port's own, nothing in it (no tile, model or flat of the town's).
pub const TOWN_OUTLINE_BLOCK: &str = "TESAOPEN.RMB";

/// The blob's measures (src/world/townOutline.js TOWN_OUTLINE, ROUND_OUTLINE).
#[derive(Clone, Copy, Debug)]
pub struct Measures {
    pub reach: f64,
    pub depth: [f64; 2],
    pub lobes: [u32; 2],
    pub noise: f64,
    pub noise_cell: f64,
    pub min: i32,
    pub turns: u32,
}

pub const TOWN_OUTLINE: Measures =
    Measures { reach: 0.98, depth: [0.14, 0.24], lobes: [3, 5], noise: 0.08, noise_cell: 9.0, min: 3, turns: 8 };
/// The Imperial City's outskirts: round, no lobe and no noise.
pub const ROUND_OUTLINE: Measures = Measures { reach: 0.9, depth: [0.0, 0.0], noise: 0.0, ..TOWN_OUTLINE };

/// A town's kind of building: its type, and for a guild hall or a temple its faction too (src/world/townOutline.js buildingKind).
pub type Kind = (u8, Option<u16>);
const GUILD_HALL: u8 = 11;
const TEMPLE: u8 = 14;
/// src/world/buildingNames.js NAMED_BUILDING_TYPES.
const NAMED: [u8; 15] = [0, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
/// src/systems/talk/talkTopics.js UNCARRIED_GUILD_FACTIONS.
const UNCARRIED_GUILD: u16 = 1000;
/// The Order of the Raven's hall (RMBLayout.cs:677-683): a guild hall of faction 414.
const RAVEN: Kind = (GUILD_HALL, Some(414));

fn kind_of(t: u8, faction: u16) -> Kind {
    (t, (t == GUILD_HALL || t == TEMPLE).then_some(faction))
}

/// src/world/townShape.js isWallBlock: one of Daggerfall's wall blocks.
pub fn is_wall_block(name: &str) -> bool {
    let n = name.as_bytes();
    n.len() >= 8 && n[..6].eq_ignore_ascii_case(b"WALLAA") && n[6].is_ascii_digit() && n[7].is_ascii_digit()
}

/// src/world/townWalls.js townWallBlockName: the block that carries a walled town's wall.
pub fn town_wall_block_name(map_id: u32) -> String {
    format!("TESW{}.RMB", radix36((map_id & 0xfffff) as usize).to_ascii_uppercase())
}

/// `v.toString(36)`: lower-case base 36.
pub fn radix36(mut v: usize) -> String {
    let mut d = Vec::new();
    loop {
        d.push(std::char::from_digit((v % 36) as u32, 36).unwrap());
        v /= 36;
        if v == 0 {
            break;
        }
    }
    d.iter().rev().collect()
}

/// src/world/townShape.js hash01.
fn hash01(seed: u32, x: i32, y: i32) -> f64 {
    let mut h = seed ^ 0x9e3779b9;
    for v in [x, y] {
        h = (h ^ v as u32).wrapping_mul(0x85ebca6b);
        h ^= h >> 13;
        h = h.wrapping_mul(0xc2b2ae35);
        h ^= h >> 16;
    }
    h as f64 / 4294967296.0
}

/// src/world/townShape.js shapeWander: two octaves of smoothed value noise on the seed, in [-1, 1].
pub fn shape_wander(seed: u32, x: f64, y: f64, scale: f64) -> f64 {
    let (mut v, mut amp, mut sum, mut s) = (0.0, 1.0, 0.0, scale);
    for o in 0..2u32 {
        let (fx, fy) = (x / s, y / s);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - ix, fy - iy);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let k = seed.wrapping_add(o.wrapping_mul(0x51ed27));
        let (ix, iy) = (ix as i32, iy as i32);
        let a = hash01(k, ix, iy);
        let b = hash01(k, ix + 1, iy);
        let c = hash01(k, ix, iy + 1);
        let d = hash01(k, ix + 1, iy + 1);
        v += amp * (a + (b - a) * sx + (c + (d - c) * sx - (a + (b - a) * sx)) * sy);
        sum += amp;
        amp *= 0.5;
        s /= 2.0;
    }
    (v / sum) * 2.0 - 1.0
}

/// outlineCells: the cells a `w` x `h` grid keeps on its seed (a wall's cell never), row-major from the south-west.
pub fn outline_cells(
    w: usize,
    h: usize,
    seed: u32,
    is_wall: &dyn Fn(usize, usize) -> bool,
    turn: u32,
    o: &Measures,
) -> Vec<u8> {
    let mut keep = vec![0u8; w * h];
    let (mut x0, mut x1, mut y0, mut y1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for by in 0..h {
        for bx in 0..w {
            if is_wall(bx, by) {
                continue;
            }
            keep[by * w + bx] = 1;
            (x0, x1, y0, y1) = (x0.min(bx as i64), x1.max(bx as i64), y0.min(by as i64), y1.max(by as i64));
        }
    }
    if x0 > x1 {
        return keep;
    }
    let (iw, ih) = (x1 - x0 + 1, y1 - y0 + 1);
    if !(iw >= o.min as i64 || ih >= o.min as i64) {
        return keep;
    }
    let lobes = (o.lobes[0] + seed % (o.lobes[1] - o.lobes[0] + 1)) as f64;
    let phase = (((seed >> 3) % 360) as f64 * PI) / 180.0 + (turn as f64 * PI) / o.turns as f64;
    let depth = o.depth[0] + (((seed >> 9) % 10) as f64 / 9.0) * (o.depth[1] - o.depth[0]);
    let (cx, cy) = ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0);
    let (hx, hy) = ((iw as f64 / 2.0).max(0.5), (ih as f64 / 2.0).max(0.5));
    for by in y0..=y1 {
        for bx in x0..=x1 {
            let i = by as usize * w + bx as usize;
            if keep[i] == 0 {
                continue;
            }
            let (dx, dy) = ((bx as f64 - cx) / hx, (by as f64 - cy) / hy);
            let rim = o.reach
                + depth * (lobes * dy.atan2(dx) + phase).sin()
                + o.noise * shape_wander(seed, (bx * 7) as f64, (by * 7) as f64, o.noise_cell);
            if dx.hypot(dy) > rim {
                keep[i] = 0;
            }
        }
    }
    keep
}

const STEPS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// The 4-connected pieces of the kept cells, each in the JS's own stack order.
fn pieces(keep: &[u8], w: usize, h: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for i in 0..w * h {
        if keep[i] == 0 || seen[i] {
            continue;
        }
        let (mut piece, mut stack) = (Vec::new(), vec![i]);
        seen[i] = true;
        while let Some(c) = stack.pop() {
            let (x, y) = ((c % w) as i64, (c / w) as i64);
            piece.push(c);
            for (dx, dy) in STEPS {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                    continue;
                }
                let n = ny as usize * w + nx as usize;
                if keep[n] != 0 && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        out.push(piece);
    }
    out
}

/// wholeOutline: `keep` given back a cell of each kind it left out (the one nearest the grid's centre), then joined
/// into
/// one piece by shortest ways (never through a wall's cell).
pub fn whole_outline(
    mut keep: Vec<u8>,
    w: usize,
    h: usize,
    kinds: &[Vec<Kind>],
    is_wall: &dyn Fn(usize, usize) -> bool,
) -> Vec<u8> {
    let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
    let far = |i: usize| ((i % w) as f64 - cx).hypot((i / w) as f64 - cy);
    let mut kept = HashSet::new();
    let mut holders: HashMap<Kind, usize> = HashMap::new();
    for (i, ks) in kinds.iter().enumerate().take(w * h) {
        for &k in ks {
            if keep[i] != 0 {
                kept.insert(k);
            } else if holders.get(&k).is_none_or(|&j| far(i) < far(j)) {
                holders.insert(k, i);
            }
        }
    }
    for (k, i) in holders {
        if !kept.contains(&k) {
            keep[i] = 1;
        }
    }
    let open = |i: usize| !is_wall(i % w, i / w);
    loop {
        let mut parts = pieces(&keep, w, h);
        if parts.len() <= 1 {
            break;
        }
        parts.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
        let main: HashSet<usize> = parts[0].iter().copied().collect();
        let mut from = vec![-1i64; w * h];
        let mut queue = parts[0].clone();
        for &i in &queue {
            from[i] = i as i64;
        }
        let mut hit = None;
        let mut q = 0;
        while q < queue.len() && hit.is_none() {
            let c = queue[q];
            let (x, y) = ((c % w) as i64, (c / w) as i64);
            for (dx, dy) in STEPS {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                    continue;
                }
                let n = ny as usize * w + nx as usize;
                if from[n] >= 0 || !open(n) {
                    continue;
                }
                from[n] = c as i64;
                if keep[n] != 0 && !main.contains(&n) {
                    hit = Some(n);
                    break;
                }
                queue.push(n);
            }
            q += 1;
        }
        let Some(hit) = hit else { break }; // a piece no way reaches (walled off): left as it is
        let mut c = from[hit] as usize;
        while !main.contains(&c) {
            keep[c] = 1;
            c = from[c] as usize;
        }
    }
    keep
}

/// townOutlineCells: the blob at the first turn of its lobes that keeps a cell of each kind (else the turn that leaves
/// the fewest out), made whole.
pub fn town_outline_cells(
    w: usize,
    h: usize,
    seed: u32,
    kinds: &[Vec<Kind>],
    is_wall: &dyn Fn(usize, usize) -> bool,
    o: &Measures,
) -> Vec<u8> {
    let all: HashSet<Kind> = kinds.iter().flatten().copied().collect();
    let (mut best, mut best_missing) = (None, usize::MAX);
    let mut turn = 0;
    while turn < o.turns && best_missing > 0 {
        let keep = outline_cells(w, h, seed, is_wall, turn, o);
        let kept: HashSet<Kind> =
            kinds.iter().enumerate().filter(|(i, _)| keep[*i] != 0).flat_map(|(_, k)| k.iter().copied()).collect();
        if all.len() - kept.len() < best_missing {
            best_missing = all.len() - kept.len();
            best = Some(keep);
        }
        turn += 1;
    }
    whole_outline(best.unwrap_or_else(|| vec![1; w * h]), w, h, kinds, is_wall)
}

/// classicKinds: each cell's kinds, the location's named buildings drawn over its blocks' records as BLOCKS.BSA holds
/// them, in grid order.
pub fn classic_kinds(buildings: &[BuildingData], names: &[String], blocks: &BlocksFile) -> Vec<Vec<Kind>> {
    let named = |t: u8| NAMED.contains(&t);
    let pool: Vec<&BuildingData> = buildings
        .iter()
        .filter(|b| named(b.building_type) && !(b.building_type == GUILD_HALL && b.faction_id == UNCARRIED_GUILD))
        .collect();
    let mut used = vec![false; pool.len()];
    let mut records: HashMap<&str, Vec<(u8, bool)>> = HashMap::new();
    names
        .iter()
        .map(|name| {
            let recs = records.entry(name).or_insert_with(|| {
                let block = blocks.block_index(&blocks.check_name(name)).and_then(|i| blocks.block(i).ok());
                let Some(fh) = block.and_then(|b| b.rmb_block).map(|r| r.fld_header) else { return vec![] };
                let n = fh.building_data_list.len().min(fh.num_block_data_records as usize);
                (0..n)
                    .map(|i| {
                        (
                            fh.building_data_list[i].building_type,
                            fh.other_names.get(i).is_some_and(|o| o == "KRAVE01.HS2"),
                        )
                    })
                    .collect()
            });
            let mut kinds = Vec::new();
            for &(t, raven) in recs.iter() {
                if !named(t) {
                    continue;
                }
                let at = (0..pool.len()).find(|&i| !used[i] && pool[i].building_type == t);
                if let Some(i) = at {
                    used[i] = true;
                }
                if raven {
                    kinds.push(RAVEN);
                } else if let Some(i) = at {
                    kinds.push(kind_of(pool[i].building_type, pool[i].faction_id));
                }
            }
            kinds
        })
        .collect()
}

/// outlineTownLocation's grid: the template's block names with every cell its outline leaves laid open (a walled
/// template's south-west cell its wall's carrier); the names as they were where it keeps every cell or none, or no
/// block of its grid reads. The building list it strips goes with the cells (nothing a picture draws).
pub fn outline_names(
    names: &[String],
    w: usize,
    h: usize,
    map_id: u32,
    buildings: &[BuildingData],
    blocks: &BlocksFile,
    round: bool,
) -> Vec<String> {
    let served = |n: &String| {
        let c = blocks.check_name(n);
        !c.is_empty() && blocks.block_by_name(&c).is_ok()
    };
    if names.len() < w * h || !names.iter().any(served) {
        return names.to_vec();
    }
    let is_wall = |bx: usize, by: usize| is_wall_block(&names[by * w + bx]);
    let kinds = classic_kinds(buildings, &names[..w * h], blocks);
    let keep = town_outline_cells(w, h, map_id, &kinds, &is_wall, if round { &ROUND_OUTLINE } else { &TOWN_OUTLINE });
    let left = keep.iter().filter(|&&v| v == 0).count();
    if left == 0 || left == w * h {
        return names.to_vec();
    }
    let walled = names.iter().any(|n| is_wall_block(n));
    names
        .iter()
        .enumerate()
        .map(|(i, n)| match (keep.get(i), walled && i == 0) {
            (Some(1), _) => n.clone(),
            (_, true) => town_wall_block_name(map_id),
            _ => TOWN_OUTLINE_BLOCK.to_string(),
        })
        .collect()
}

/// wallBayCity: a Bay city ringed by Daggerfall's own wall blocks (WALLAA00-11) and nothing else has its ring cells
/// laid
/// open, its south-west corner its wall's carrier; any other grid as it is.
pub fn wall_bay_city(names: &[String], w: usize, h: usize, map_id: u32) -> Vec<String> {
    let classic_wall = |n: &str| {
        let u = n.to_ascii_uppercase();
        u.len() == 12
            && u.starts_with("WALLAA")
            && u.ends_with(".RMB")
            && u[6..8].bytes().all(|b| b.is_ascii_digit())
            && u[6..8].parse::<u8>().is_ok_and(|v| v <= 11)
    };
    let border = |i: usize| i.is_multiple_of(w) || i / w == 0 || i % w == w - 1 || i / w == h - 1;
    let ringed = w >= 3
        && h >= 3
        && names.len() == w * h
        && names.iter().enumerate().all(|(i, n)| if border(i) { classic_wall(n) } else { !is_wall_block(n) });
    if !ringed {
        return names.to_vec();
    }
    names
        .iter()
        .enumerate()
        .map(|(i, n)| match (border(i), i) {
            (false, _) => n.clone(),
            (true, 0) => town_wall_block_name(map_id),
            _ => TOWN_OUTLINE_BLOCK.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_carrier_is_named_in_base_36() {
        assert_eq!(town_wall_block_name(0), "TESW0.RMB");
        assert_eq!(town_wall_block_name(36 + 35), "TESW1Z.RMB");
        assert_eq!(town_wall_block_name(0xfff00000 | 71), "TESW1Z.RMB");
    }

    #[test]
    fn a_small_grid_keeps_every_cell_and_a_round_one_drops_its_corners() {
        let none = |_: usize, _: usize| false;
        assert!(outline_cells(2, 2, 7, &none, 0, &TOWN_OUTLINE).iter().all(|&v| v == 1));
        let round = outline_cells(3, 3, 7, &none, 0, &ROUND_OUTLINE);
        assert_eq!(round, vec![0, 1, 0, 1, 1, 1, 0, 1, 0]);
    }

    #[test]
    fn whole_outline_joins_two_pieces_by_the_shortest_way() {
        let none = |_: usize, _: usize| false;
        let keep = whole_outline(vec![1, 0, 1], 3, 1, &[vec![], vec![], vec![]], &none);
        assert_eq!(keep, vec![1, 1, 1]);
    }
}
