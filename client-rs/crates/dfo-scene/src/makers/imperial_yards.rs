//! Port of src/world/imperialYards.js: the Imperial City's yards at its gates. The city is one town, so no slice of it
//! places a yard by the merchant yards' law; instead each district's grand avenue gate in the city wall stands one
//! Stable, one Wagon Yard and one joinery outside it, on City Isle's own grass beside the way out, clear of the wall,
//! the isle's trees, its water and every landmark, each wholly in one slice and its front onto the way. Eighteen in
//! all. The ground is the blocks' own laws ([`OwnLaws`]), asked as the blocks are built.

use super::imperial::{polar, IMPERIAL_CELLS, IMPERIAL_SPAN};
use super::imperial_blocks::OwnLaws;
use super::imperial_city::m::{AVENUE_W, CITY_WALL_R, CITY_WALL_THICK, CITY_WALL_TOWER_R};
use super::imperial_city::{hy, imperial_district_at, imperial_land, District, IMPERIAL_SECTORS};
use super::mournhold::BLOCK_M;
use dfo_worldrules::yards::{
    yard_spans, Summed, FLAT_CLEAR_M, FRONT_ROAD_CELLS, NAV_CELL, YARD_GAP_M, YARD_PAD_M, YARD_TURNS,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The way out from a gate kept clear of every yard: half the avenue's width and a margin either side, metres.
pub const IMPERIAL_YARD_LANE: f64 = AVENUE_W / 2.0 + 4.0;
/// How near the city's middle a yard's ground comes: the wall's outer face, its towers' reach and a margin.
pub const IMPERIAL_YARD_WALL: f64 = CITY_WALL_R + CITY_WALL_THICK / 2.0 + CITY_WALL_TOWER_R + 6.0;
/// How far from its gate a yard's middle stands at the most, metres.
pub const IMPERIAL_YARD_REACH: f64 = 120.0;
/// The order the yards are placed in at a gate.
const KINDS: [&str; 3] = ["stable", "transport", "carpenter"];

const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
const TILE_CELLS: i64 = 4;
const TILE_M: f64 = BLOCK_M / 16.0;
const AUTO_M: f64 = BLOCK_M / 64.0;

fn slice_cells() -> i64 {
    ((8.0 * B) / NAV_CELL).round() as i64
}

/// IMPERIAL_YARD_GATES: the gates the yards stand by, each district's grand avenue's (bearings).
pub fn imperial_yard_gates() -> [f64; 6] {
    IMPERIAL_SECTORS.map(|(_, b)| b + 30.0)
}

/// One yard: its gate's bearing, its slice, its turn, its cells on the slice's grid (x east, z north from the slice's
/// south-west), its middle in the slice's frame (`x`, `z`) and in the city's metres (`at`).
#[derive(Clone, Debug, PartialEq)]
pub struct ImperialYard {
    pub kind: &'static str,
    pub gate: f64,
    pub s: i32,
    pub turn: usize,
    pub yaw: f64,
    pub gx: i64,
    pub gy: i64,
    pub nx: i64,
    pub nz: i64,
    pub x: f64,
    pub z: f64,
    pub at: [f64; 2],
}

/// The offsets cache key and entries: three whole numbers.
type Cell3 = (i64, i64, i64);

thread_local! {
    static GATES: RefCell<HashMap<u64, Rc<Vec<ImperialYard>>>> = RefCell::new(HashMap::new());
    static OFFSETS: RefCell<HashMap<Cell3, Rc<Vec<Cell3>>>> = RefCell::new(HashMap::new());
}

/// imperialYardSites: every gate's yards.
pub fn imperial_yard_sites() -> Vec<ImperialYard> {
    imperial_yard_gates().iter().flat_map(|&b| gate_yards(b).as_ref().clone()).collect()
}

fn gate_foot(b: f64) -> [f64; 2] {
    polar(b, IMPERIAL_YARD_WALL)
}

/// A cell's middle (global cells: X east from the city's west edge, Z north from its south edge) in the city's metres.
fn cell_at(x: f64, z: f64) -> [f64; 2] {
    [(x + 0.5) * NAV_CELL - HALF * B, HALF * B - (z + 0.5) * NAV_CELL]
}

/// A global cell's block (r its row from the north, c its column) and its automap place in it (ay from the north).
fn block_cell_of(x: i64, z: i64) -> (i32, i32, i64, i64) {
    let cells = IMPERIAL_CELLS as i64;
    ((cells - 1 - z.div_euclid(64)) as i32, x.div_euclid(64) as i32, x & 63, 63 - (z & 63))
}

/// imperialAnchorOf: a point of block (r, c) in the city's metres.
fn anchor_of(r: i32, c: i32, x: f64, z: f64) -> [f64; 2] {
    [(f64::from(c) - HALF) * B + x, (f64::from(r) + 1.0 - HALF) * B - z]
}

fn offsets_of(nx: i64, nz: i64, reach: i64) -> Rc<Vec<(i64, i64, i64)>> {
    OFFSETS.with(|o| {
        o.borrow_mut()
            .entry((nx, nz, reach))
            .or_insert_with(|| {
                let mut list = Vec::new();
                for dz in -reach..=reach {
                    for dx in -reach..=reach {
                        let d2 = (2 * dx + nx - 1).pow(2) + (2 * dz + nz - 1).pow(2);
                        if d2 <= 4 * reach * reach {
                            list.push((dx, dz, d2));
                        }
                    }
                }
                list.sort_by(|a, b| a.2.cmp(&b.2).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
                Rc::new(list)
            })
            .clone()
    })
}

struct Best {
    x: i64,
    z: i64,
    nx: i64,
    nz: i64,
    turn: usize,
    d2: i64,
    sx: i64,
    sz: i64,
}

/// One gate's yards, worked once: the ground about its foot read cell by cell, then each kind nearest the foot first.
fn gate_yards(b: f64) -> Rc<Vec<ImperialYard>> {
    if let Some(v) = GATES.with(|g| g.borrow().get(&b.to_bits()).cloned()) {
        return v;
    }
    let pad = (YARD_PAD_M / NAV_CELL - 1e-9).ceil() as i64;
    let gap = (YARD_GAP_M / NAV_CELL - 1e-9).ceil() as i64;
    let reach = (IMPERIAL_YARD_REACH / NAV_CELL).ceil() as i64;
    let span = 12;
    let sc = slice_cells();
    let [ux, uz] = polar(b, 1.0);
    let [gx0, gz0] = gate_foot(b);
    let gx = ((gx0 + HALF * B) / NAV_CELL).floor() as i64;
    let gz = ((HALF * B - gz0) / NAV_CELL).floor() as i64;
    let r_ = reach + span + pad + 2;
    let w = 2 * r_ + 1;
    let (x0, z0) = (gx - r_, gz - r_);
    let wu = w as usize;
    let along = |x: f64, z: f64| (x - gx0) * ux + (z - gz0) * uz;
    let across = |x: f64, z: f64| ((x - gx0) * -uz + (z - gz0) * ux).abs();
    let mut inner_bad = vec![0u8; wu * wu];
    let mut ring_bad = vec![0u8; wu * wu];
    let mut taken = vec![0u8; wu * wu];
    let mut tree = vec![0u8; wu * wu];
    let mut laws_of: HashMap<(i32, i32), Rc<OwnLaws>> = HashMap::new();
    let mut tiles: HashMap<(i32, i32, i64, i64), (i32, i32)> = HashMap::new();
    let mut laws = |r: i32, c: i32| laws_of.entry((r, c)).or_insert_with(|| Rc::new(OwnLaws::new(r, c, None))).clone();
    let mut tile_of = |r: i32, c: i32, tx: i64, ty: i64, laws: &mut dyn FnMut(i32, i32) -> Rc<OwnLaws>| {
        *tiles.entry((r, c, tx, ty)).or_insert_with(|| {
            let l = laws(r, c);
            let [px, pz] = anchor_of(r, c, (tx as f64 + 0.5) * TILE_M, (15.0 - ty as f64 + 0.5) * TILE_M);
            (l.tile(px, pz), l.tree(px, pz))
        })
    };
    // the trees' feet: a tile whose law stands a tree closes the cells round its north-west corner a flat's reach
    let reach2 = ((FLAT_CLEAR_M + NAV_CELL / 2.0) / NAV_CELL).powi(2);
    for tz in z0.div_euclid(TILE_CELLS) - 1..=(z0 + w).div_euclid(TILE_CELLS) + 1 {
        for tx in x0.div_euclid(TILE_CELLS) - 1..=(x0 + w).div_euclid(TILE_CELLS) + 1 {
            let (r, c, ax, ay) = block_cell_of(tx * TILE_CELLS, tz * TILE_CELLS);
            if tile_of(r, c, ax >> 2, ay >> 2, &mut laws).1 < 0 {
                continue;
            }
            let (fx, fz) = (tx * TILE_CELLS, tz * TILE_CELLS + TILE_CELLS);
            for z in fz - 2..fz + 2 {
                for x in fx - 2..fx + 2 {
                    let (i, j) = (x - x0, z - z0);
                    let d = (x as f64 + 0.5 - fx as f64).powi(2) + (z as f64 + 0.5 - fz as f64).powi(2);
                    if i >= 0 && j >= 0 && i < w && j < w && d <= reach2 {
                        tree[(j * w + i) as usize] = 1;
                    }
                }
            }
        }
    }
    for j in 0..w {
        for i in 0..w {
            let (cx, cz) = (x0 + i, z0 + j);
            let k = (j * w + i) as usize;
            let x = (cx as f64 + 0.5) * NAV_CELL - HALF * B;
            let z = HALF * B - (cz as f64 + 0.5) * NAV_CELL;
            if (cx - gx).pow(2) + (cz - gz).pow(2) > r_ * r_ {
                inner_bad[k] = 1;
                ring_bad[k] = 1;
                continue;
            }
            let (r, c, ax, ay) = block_cell_of(cx, cz);
            let ground = hy(x, z) >= IMPERIAL_YARD_WALL
                && imperial_land(x, z)
                && imperial_district_at(x, z) == Some(District::CityIsle)
                && tile_of(r, c, ax >> 2, ay >> 2, &mut laws).0 == 2
                && {
                    let [px, pz] = anchor_of(r, c, (ax as f64 + 0.5) * AUTO_M, (63.0 - ay as f64 + 0.5) * AUTO_M);
                    !laws(r, c).closed(px, pz)
                };
            let on_way = along(x, z) > -IMPERIAL_YARD_LANE && across(x, z) < IMPERIAL_YARD_LANE;
            let t = tree[k] == 1;
            inner_bad[k] = u8::from(!ground || on_way || t);
            ring_bad[k] = u8::from((!ground && !on_way) || t);
        }
    }
    let sum_in = Summed::new(wu, wu, |i, j| i64::from(inner_bad[j * wu + i]));
    let sum_ring = Summed::new(wu, wu, |i, j| i64::from(ring_bad[j * wu + i]));
    let mut out = Vec::new();
    for kind in KINDS {
        let sum_taken = Summed::new(wu, wu, |i, j| i64::from(taken[j * wu + i]));
        let mut best: Option<Best> = None;
        for turn in 0..4 {
            let Some((nx, nz)) = yard_spans(kind, turn) else { continue };
            for &(dx, dz, d2) in offsets_of(nx, nz, reach).iter() {
                if best.as_ref().is_some_and(|b| d2 > b.d2) {
                    break;
                }
                let (x, z) = (gx + dx, gz + dz);
                let (i, j) = (x - x0, z - z0);
                let (sx, sz) = ((x - pad).div_euclid(sc), (z - pad).div_euclid(sc));
                if (x + nx + pad - 1).div_euclid(sc) != sx || (z + nz + pad - 1).div_euclid(sc) != sz {
                    continue;
                }
                // its front onto the way: the front strip's middle nearer the way's line than its own middle
                let f = FRONT_ROAD_CELLS as f64;
                let (xf, zf, nxf, nzf) = (x as f64, z as f64, nx as f64, nz as f64);
                let fx = match turn {
                    1 => xf + nxf + f / 2.0,
                    3 => xf - f / 2.0,
                    _ => xf + nxf / 2.0,
                };
                let fz = match turn {
                    0 => zf + nzf + f / 2.0,
                    2 => zf - f / 2.0,
                    _ => zf + nzf / 2.0,
                };
                let a = across((xf + nxf / 2.0) * NAV_CELL - HALF * B, HALF * B - (zf + nzf / 2.0) * NAV_CELL);
                let af = across(fx * NAV_CELL - HALF * B, HALF * B - fz * NAV_CELL);
                if af.partial_cmp(&a) != Some(std::cmp::Ordering::Less)
                    || a - (nx.max(nz) as f64 * NAV_CELL) / 2.0 > IMPERIAL_YARD_LANE + (f + 1.0) * NAV_CELL
                {
                    continue;
                }
                if sum_in.sum(i, j, i + nx, j + nz) != 0
                    || sum_ring.sum(i - pad, j - pad, i + nx + pad, j + nz + pad) != 0
                    || sum_taken.sum(i - pad, j - pad, i + nx + pad, j + nz + pad) != 0
                {
                    continue;
                }
                let better = match &best {
                    None => true,
                    Some(b) => {
                        d2 < b.d2 || (d2 == b.d2 && (z < b.z || (z == b.z && (x < b.x || (x == b.x && turn < b.turn)))))
                    }
                };
                if better {
                    best = Some(Best { x, z, nx, nz, turn, d2, sx, sz });
                }
                break;
            }
        }
        let Some(b0) = best else { continue };
        for z in b0.z - gap..b0.z + b0.nz + gap {
            for x in b0.x - gap..b0.x + b0.nx + gap {
                taken[((z - z0) * w + (x - x0)) as usize] = 1;
            }
        }
        let sy = i64::from(IMPERIAL_SPAN) - 1 - b0.sz;
        let s = (sy * i64::from(IMPERIAL_SPAN) + b0.sx) as i32;
        let (gxs, gys) = (b0.x - b0.sx * sc, b0.z - b0.sz * sc);
        out.push(ImperialYard {
            kind,
            gate: b,
            s,
            turn: b0.turn,
            yaw: YARD_TURNS[b0.turn],
            gx: gxs,
            gy: gys,
            nx: b0.nx,
            nz: b0.nz,
            x: (gxs as f64 + b0.nx as f64 / 2.0) * NAV_CELL,
            z: (gys as f64 + b0.nz as f64 / 2.0) * NAV_CELL,
            at: cell_at(b0.x as f64 + b0.nx as f64 / 2.0 - 0.5, b0.z as f64 + b0.nz as f64 / 2.0 - 0.5),
        });
    }
    let out = Rc::new(out);
    GATES.with(|g| g.borrow_mut().insert(b.to_bits(), out.clone()));
    out
}

/// imperialSliceYards: the yards slice `s` of the city stands (none for most); only a gate whose yards could reach the
/// slice is worked.
pub fn imperial_slice_yards(s: i32) -> Vec<ImperialYard> {
    if !(0..IMPERIAL_SPAN * IMPERIAL_SPAN).contains(&s) {
        return Vec::new();
    }
    let sq = 8.0 * B;
    let x0 = f64::from(s % IMPERIAL_SPAN) * sq - HALF * B;
    let z0 = f64::from(s / IMPERIAL_SPAN) * sq - HALF * B;
    let m = IMPERIAL_YARD_REACH + 20.0;
    imperial_yard_gates()
        .into_iter()
        .filter(|&b| {
            let [x, z] = gate_foot(b);
            x > x0 - m && x < x0 + sq + m && z > z0 - m && z < z0 + sq + m
        })
        .flat_map(|b| gate_yards(b).as_ref().clone())
        .filter(|t| t.s == s)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::type_complexity)] // one row of the JS's tuple
    fn yards_match_js() {
        // node: imperialYardSites().map(y => [y.kind, y.gate, y.s, y.turn, y.gx, y.gy, y.nx, y.nz, y.x, y.z, y.at])
        #[rustfmt::skip]
        let want: [(&str, f64, i32, usize, i64, i64, i64, i64, f64, f64, [f64; 2]); 18] = [
            ("stable", 30.0, 141, 3, 390, 418, 8, 9, 630.4000000000001, 676.0, [3497.6000000000004, -6000.800000000001]),
            ("transport", 30.0, 141, 1, 366, 448, 9, 12, 592.8000000000001, 726.4000000000001, [3460.0, -6051.200000000001]),
            ("carpenter", 30.0, 141, 0, 400, 438, 9, 8, 647.2, 707.2, [3514.4000000000015, -6032.0]),
            ("stable", 90.0, 320, 0, 492, 236, 9, 8, 794.4000000000001, 384.0, [6938.4000000000015, 25.599999999998545]),
            ("transport", 90.0, 321, 2, 2, 268, 12, 9, 12.8, 436.0, [6976.0, -26.400000000001455]),
            ("carpenter", 90.0, 320, 1, 502, 268, 8, 9, 809.6, 436.0, [6953.600000000002, -26.400000000001455]),
            ("stable", 150.0, 491, 3, 388, 87, 8, 9, 627.2, 146.4, [3494.4000000000015, 5997.599999999999]),
            ("transport", 150.0, 491, 1, 358, 66, 9, 12, 580.0, 115.2, [3447.2000000000007, 6028.8]),
            ("carpenter", 150.0, 491, 0, 365, 55, 9, 8, 591.2, 94.4, [3458.4000000000015, 6049.599999999999]),
            ("stable", 210.0, 483, 1, 116, 87, 8, 9, 192.0, 146.4, [-3494.3999999999996, 5997.599999999999]),
            ("transport", 210.0, 483, 0, 145, 69, 12, 9, 241.60000000000002, 117.60000000000001, [-3444.7999999999993, 6026.4]),
            ("carpenter", 210.0, 483, 1, 109, 75, 8, 9, 180.8, 127.2, [-3505.5999999999995, 6016.8]),
            ("stable", 270.0, 304, 0, 5, 236, 9, 8, 15.200000000000001, 384.0, [-6948.0, 25.599999999998545]),
            ("transport", 270.0, 304, 1, 1, 270, 9, 12, 8.8, 441.6, [-6954.4, -32.0]),
            ("carpenter", 270.0, 303, 3, 490, 235, 8, 9, 790.4000000000001, 383.20000000000005, [-6992.0, 26.399999999999636]),
            ("stable", 330.0, 133, 3, 146, 433, 8, 9, 240.0, 700.0, [-3446.3999999999996, -6024.800000000001]),
            ("transport", 330.0, 133, 2, 139, 445, 12, 9, 232.0, 719.2, [-3454.3999999999996, -6044.0]),
            ("carpenter", 330.0, 133, 1, 110, 426, 8, 9, 182.4, 688.8000000000001, [-3504.0, -6013.6]),
        ];
        let got = imperial_yard_sites();
        assert_eq!(got.len(), 18);
        for (g, w) in got.iter().zip(want) {
            assert_eq!((g.kind, g.gate, g.s, g.turn, g.gx, g.gy, g.nx, g.nz, g.x, g.z, g.at), w);
        }
        let s = imperial_slice_yards(141);
        assert_eq!(s.iter().map(|y| y.kind).collect::<Vec<_>>(), ["stable", "transport", "carpenter"]);
        assert!(imperial_slice_yards(0).is_empty());
    }
}
