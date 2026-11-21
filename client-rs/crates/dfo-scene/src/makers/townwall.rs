//! A walled town's wall (`src/world/townWalls.js`): its line round the town's buildings (`townWall`, with
//! `src/world/townShape.js` townTiles and townRound), its pieces (`wallPieces`), its model (`townWallModel`: ARCH3D's
//! tower, length and gate bent, doorless, mitred and cut clear of the towers) and its carrier block
//! (`townWallBlockJson`
//! with `gateFurniture`'s things at the gates). Only the template's gates are read: no road reader, no Immersive Travel
//! carriages, as the bake (conformance/assets/placesown.mjs) stands it. Every float is the JS's, in the JS's order.

use std::collections::HashMap;

use dfo_assets::blocks::RmbBlock;
use serde_json::{json, Value};

use super::js::{self, hypot, PI};
use super::meshkit::{Model, Sub};
use crate::mesh::{sub_mesh_door_type, ModelMesh};

/// Daggerfall's wall pieces (ARCH3D): a tower, a length of wall, a gate.
pub const TOWER: u32 = 444;
pub const WALL: u32 = 445;
pub const GATE: u32 = 446;
const TILE_M: f64 = 6.4;
const BLOCK_M: f64 = 102.4;
const PIECE: f64 = 25.6;
const RUN: f64 = 2.0;
const MARKER: [f64; 2] = [15.2, -3.0];
const SAG: f64 = 3.0;
const WALL_HALF: f64 = 4.8;
const TOWER_PROUD: f64 = 0.1;
const TILES_PER_BLOCK: usize = 16;
const AUTOMAP_SIDE: usize = 64;
const ROUND_LINE: f64 = 2.5;
const ROUND_CLOSE: f64 = 5.0;
const BODY: [f64; 4] = [-7.6, 2.0, -1.95, 7.65];
const CROWN: f64 = 12.85;
const EXTENT: [f64; 4] = [-8.4, 8.4, -8.35, 8.35];
const TOWER_CLEAR: f64 = 0.05;
const CLEAR_MODEL: f64 = 2.4;
const CLEAR_FLAT: f64 = 0.8;
const CLEAR_STEP: f64 = 0.8;
const CLEAR_MOST: f64 = 16.0;
const FOOT: f64 = 9.6;

/// The wall's model id, off the low 20 bits of its map id.
pub fn town_wall_model_id(map_id: u32) -> u32 {
    1_000_000 + (map_id & 0xfffff)
}

/// A gate block's name (WALLAA08-11).
pub fn is_gate_block(name: &str) -> bool {
    let u = name.to_ascii_uppercase();
    ["WALLAA08", "WALLAA09", "WALLAA10", "WALLAA11"].iter().any(|p| u.starts_with(p))
}

/// A wall's carrier block's name (TESW + base 36 + .RMB).
pub fn is_wall_carrier(name: &str) -> bool {
    let u = name.to_ascii_uppercase();
    u.len() > 8
        && u.starts_with("TESW")
        && u.ends_with(".RMB")
        && u[4..u.len() - 4].bytes().all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
}

/// One piece of the wall: its classic model, centre, outward normal (its local +z), stretch along the line and, for a
/// tower, its body's growth across the wall (1 for the rest).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub model: u32,
    pub at: [f64; 2],
    pub out: [f64; 2],
    pub stretch: f64,
    pub thick: f64,
}

/// A template gate's frame: its block's corner, its model's origin and outward normal, in the town's metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub name: String,
    pub block: [f64; 2],
    pub at: [f64; 2],
    pub out: [f64; 2],
}

/// A city's wall (townWall's): its line, its middle, its template's gates and their frames, its pieces, its markers.
#[derive(Clone, Debug, PartialEq)]
pub struct TownWall {
    pub line: Vec<[f64; 2]>,
    pub middle: [f64; 2],
    pub gates: Vec<[f64; 2]>,
    pub frames: Vec<Frame>,
    pub pieces: Vec<Piece>,
    pub markers: Vec<[f64; 2]>,
}

// ---------------------------------------------------------------- the line

/// tileDistance: an exact Euclidean distance transform (Felzenszwalb's), Infinity where nothing is taken.
fn tile_distance(occ: &[u8], w: usize, h: usize) -> Vec<f64> {
    const INF: f64 = 1e20;
    let line = |g: Vec<f64>| -> Vec<f64> {
        let n = g.len();
        let (mut v, mut z) = (vec![0usize; n], vec![0f64; n + 1]);
        let mut k = 0usize;
        z[0] = -INF;
        z[1] = INF;
        let sq = |q: usize| (q * q) as f64;
        for q in 1..n {
            let mut s = (g[q] + sq(q) - (g[v[k]] + sq(v[k]))) / (2.0 * q as f64 - 2.0 * v[k] as f64);
            while s <= z[k] {
                k -= 1;
                s = (g[q] + sq(q) - (g[v[k]] + sq(v[k]))) / (2.0 * q as f64 - 2.0 * v[k] as f64);
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = INF;
        }
        k = 0;
        (0..n)
            .map(|q| {
                while z[k + 1] < q as f64 {
                    k += 1;
                }
                let d = q as f64 - v[k] as f64;
                d * d + g[v[k]]
            })
            .collect()
    };
    let mut d: Vec<f64> = occ.iter().map(|&o| if o != 0 { 0.0 } else { INF }).collect();
    for x in 0..w {
        let col = line((0..h).map(|y| d[y * w + x]).collect());
        for (y, v) in col.into_iter().enumerate() {
            d[y * w + x] = v;
        }
    }
    for y in 0..h {
        let row = line(d[y * w..(y + 1) * w].to_vec());
        d[y * w..(y + 1) * w].copy_from_slice(&row);
    }
    d.into_iter().map(|v| if v >= INF / 2.0 { f64::INFINITY } else { v.sqrt() }).collect()
}

/// townRound's `level`: past 0 inside the closed round, its holes 0.5.
fn round_level(occ: &[u8], w: usize, h: usize) -> Vec<f64> {
    let d = tile_distance(occ, w, h);
    let grown: Vec<u8> = d.iter().map(|&v| (v > ROUND_LINE + ROUND_CLOSE) as u8).collect();
    let e = tile_distance(&grown, w, h);
    let mut inside: Vec<u8> = (0..w * h).map(|i| (grown[i] == 0 && e[i] > ROUND_CLOSE) as u8).collect();
    let mut level: Vec<f64> = (0..w * h).map(|i| if grown[i] != 0 { -1.0 } else { e[i] - ROUND_CLOSE }).collect();
    let (mut seen, mut stack) = (vec![0u8; w * h], Vec::new());
    let push = |x: usize, y: usize, seen: &mut Vec<u8>, stack: &mut Vec<usize>| {
        let i = y * w + x;
        if inside[i] == 0 && seen[i] == 0 {
            seen[i] = 1;
            stack.push(i);
        }
    };
    for x in 0..w {
        push(x, 0, &mut seen, &mut stack);
        push(x, h - 1, &mut seen, &mut stack);
    }
    for y in 0..h {
        push(0, y, &mut seen, &mut stack);
        push(w - 1, y, &mut seen, &mut stack);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % w, i / w);
        if x > 0 {
            push(x - 1, y, &mut seen, &mut stack);
        }
        if x < w - 1 {
            push(x + 1, y, &mut seen, &mut stack);
        }
        if y > 0 {
            push(x, y - 1, &mut seen, &mut stack);
        }
        if y < h - 1 {
            push(x, y + 1, &mut seen, &mut stack);
        }
    }
    for i in 0..w * h {
        if inside[i] == 0 && seen[i] == 0 {
            inside[i] = 1;
            level[i] = 0.5;
        }
    }
    level
}

/// wallLine: the round's level-0 edge on the tile centres (marching squares), the longest round, counter-clockwise.
fn wall_line(occ: &[u8], w: usize, h: usize) -> Vec<[f64; 2]> {
    if !occ.iter().any(|&v| v != 0) {
        return Vec::new();
    }
    let level = round_level(occ, w, h);
    let field = |x: i64, y: i64| {
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            -1.0
        } else {
            level[y as usize * w + x as usize]
        }
    };
    longest_round(trace_edges(&field, w as i64, h as i64))
}

type Seg = ([f64; 2], [f64; 2]);

fn trace_edges(field: &dyn Fn(i64, i64) -> f64, w: i64, h: i64) -> Vec<Seg> {
    let f = |x: i64, y: i64| field(x, y) - 1.0 / 1024.0;
    let at = |x0: i64, y0: i64, x1: i64, y1: i64| {
        let (a, b) = (f(x0, y0), f(x1, y1));
        let t = a / (a - b);
        [x0 as f64 + (x1 - x0) as f64 * t + 0.5, y0 as f64 + (y1 - y0) as f64 * t + 0.5]
    };
    let mut segs = Vec::new();
    for y in -1..h {
        for x in -1..w {
            let c = (f(x, y) > 0.0) as u8
                | ((f(x + 1, y) > 0.0) as u8) << 1
                | ((f(x + 1, y + 1) > 0.0) as u8) << 2
                | ((f(x, y + 1) > 0.0) as u8) << 3;
            if c == 0 || c == 15 {
                continue;
            }
            // S, E, N, W
            let s = || at(x, y, x + 1, y);
            let e = || at(x + 1, y, x + 1, y + 1);
            let n = || at(x, y + 1, x + 1, y + 1);
            let wd = || at(x, y, x, y + 1);
            let mid = (f(x, y) + f(x + 1, y) + f(x + 1, y + 1) + f(x, y + 1)) / 4.0 > 0.0;
            let pairs: Vec<(u8, u8)> = match c {
                1 => vec![(3, 0)],
                2 => vec![(0, 1)],
                3 => vec![(3, 1)],
                4 => vec![(1, 2)],
                6 => vec![(0, 2)],
                7 => vec![(3, 2)],
                8 => vec![(2, 3)],
                9 => vec![(2, 0)],
                11 => vec![(2, 1)],
                12 => vec![(1, 3)],
                13 => vec![(1, 0)],
                14 => vec![(0, 3)],
                5 if mid => vec![(3, 2), (1, 0)],
                5 => vec![(3, 0), (1, 2)],
                10 if mid => vec![(0, 3), (2, 1)],
                _ => vec![(0, 1), (2, 3)],
            };
            let side = |k: u8| match k {
                0 => s(),
                1 => e(),
                2 => n(),
                _ => wd(),
            };
            for (p, q) in pairs {
                segs.push((side(p), side(q)));
            }
        }
    }
    segs
}

fn signed_area(pts: &[[f64; 2]]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let ([x0, y0], [x1, y1]) = (pts[i], pts[(i + 1) % pts.len()]);
        a += x0 * y1 - x1 * y0;
    }
    a / 2.0
}

fn longest_round(segs: Vec<Seg>) -> Vec<[f64; 2]> {
    let key = |p: [f64; 2]| (js::round(p[0] * 1e4) as i64, js::round(p[1] * 1e4) as i64);
    let mut from = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        from.insert(key(s.0), i);
    }
    let mut used = vec![false; segs.len()];
    let (mut best, mut best_area) = (Vec::new(), 0.0f64);
    for i in 0..segs.len() {
        if used[i] {
            continue;
        }
        let mut round = Vec::new();
        let mut j = Some(i);
        while let Some(k) = j.filter(|&k| !used[k]) {
            used[k] = true;
            round.push(segs[k].0);
            j = from.get(&key(segs[k].1)).copied();
        }
        let area = signed_area(&round);
        if area.abs() > best_area.abs() {
            best = round;
            best_area = area;
        }
    }
    if best_area < 0.0 {
        best.reverse();
    }
    best
}

fn smooth_round(pts: Vec<[f64; 2]>, n: usize) -> Vec<[f64; 2]> {
    let mut p = pts;
    for _ in 0..n {
        let mut q = Vec::with_capacity(p.len() * 2);
        for i in 0..p.len() {
            let ([x0, y0], [x1, y1]) = (p[i], p[(i + 1) % p.len()]);
            q.push([x0 * 0.75 + x1 * 0.25, y0 * 0.75 + y1 * 0.25]);
            q.push([x0 * 0.25 + x1 * 0.75, y0 * 0.25 + y1 * 0.75]);
        }
        p = q;
    }
    p
}

/// townTiles: each block's town-map bytes' tiles, and each misc model's and flat's tile with the eight about it.
fn town_tiles<'a>(w: usize, h: usize, rmb_at: &dyn Fn(usize, usize) -> Option<&'a RmbBlock>) -> Vec<u8> {
    let (t, ww) = (TILES_PER_BLOCK, w * TILES_PER_BLOCK);
    let hh = h * t;
    let mut occ = vec![0u8; ww * hh];
    for by in 0..h {
        for bx in 0..w {
            let Some(am) = rmb_at(bx, by).map(|b| &b.fld_header.auto_map_data) else { continue };
            for r in 0..AUTOMAP_SIDE {
                for c in 0..AUTOMAP_SIDE {
                    if am.get(r * AUTOMAP_SIDE + c).copied().unwrap_or(0) != 0 {
                        occ[(by * t + (t - 1 - (r >> 2))) * ww + bx * t + (c >> 2)] = 1;
                    }
                }
            }
        }
    }
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = rmb_at(bx, by) else { continue };
            let models = rmb.misc3d_object_records.iter().map(|r| (r.x_pos, r.z_pos));
            let flats = rmb.misc_flat_object_records.iter().map(|r| (r.x_pos, r.z_pos));
            for (xp, zp) in models.chain(flats) {
                let tx = (xp as f64 / 256.0).floor() as i64;
                let ty = ((zp as f64 + 4096.0) / 256.0).floor() as i64;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (x, y) = ((bx * t) as i64 + tx + dx, (by * t) as i64 + ty + dy);
                        if x >= 0 && x < ww as i64 && y >= 0 && y < hh as i64 {
                            occ[y as usize * ww + x as usize] = 1;
                        }
                    }
                }
            }
        }
    }
    occ
}

// ---------------------------------------------------------------- the pieces

struct Hit {
    t: f64,
    i: usize,
    s: f64,
}

fn ray_hit(pts: &[[f64; 2]], c: [f64; 2], dir: [f64; 2]) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let den = dir[0] * ey - dir[1] * ex;
        if den.abs() < 1e-12 {
            continue;
        }
        let t = ((a[0] - c[0]) * ey - (a[1] - c[1]) * ex) / den;
        let s = ((a[0] - c[0]) * dir[1] - (a[1] - c[1]) * dir[0]) / den;
        if t > 0.0 && (0.0..=1.0).contains(&s) && best.as_ref().is_none_or(|b| t > b.t) {
            best = Some(Hit { t, i, s });
        }
    }
    best
}

fn clamp01(v: f64) -> f64 {
    0f64.max(1f64.min(v))
}

/// wallPieces (the template's bearings): gates of one length, runs of whole lengths in chords of RUN between them, a
/// tower at every chord's end.
fn wall_pieces(pts: &[[f64; 2]], c: [f64; 2], gates: &[[f64; 2]]) -> Vec<Piece> {
    let l = PIECE;
    if pts.len() < 3 {
        return Vec::new();
    }
    let dirs: Vec<[f64; 2]> = if gates.is_empty() { vec![[c[0], c[1] - 1.0]] } else { gates.to_vec() };
    let mut hits: Vec<Hit> = dirs.iter().filter_map(|g| ray_hit(pts, c, [g[0] - c[0], g[1] - c[1]])).collect();
    if hits.is_empty() {
        return Vec::new();
    }
    dfo_js::sort_by(&mut hits, |a, b| (a.i as f64 + a.s) - (b.i as f64 + b.s));
    let (h0i, h0s) = (hits[0].i, hits[0].s);
    let (a, b) = (pts[h0i], pts[(h0i + 1) % pts.len()]);
    let mut closed = vec![[a[0] + (b[0] - a[0]) * h0s, a[1] + (b[1] - a[1]) * h0s]];
    closed.extend_from_slice(&pts[h0i + 1..]);
    closed.extend_from_slice(&pts[..=h0i]);
    closed.push(closed[0]);
    let mut cum = vec![0.0];
    for i in 1..closed.len() {
        cum.push(cum[i - 1] + hypot(&[closed[i][0] - closed[i - 1][0], closed[i][1] - closed[i - 1][1]]));
    }
    let p_len = cum[cum.len() - 1];
    let point_at = |d: f64| {
        let u = ((d % p_len) + p_len) % p_len;
        let mut j = 0;
        while j < cum.len() - 2 && cum[j + 1] < u {
            j += 1;
        }
        let f = (u - cum[j]) / 1e-9f64.max(cum[j + 1] - cum[j]);
        [closed[j][0] + (closed[j + 1][0] - closed[j][0]) * f, closed[j][1] + (closed[j + 1][1] - closed[j][1]) * f]
    };
    let arc_of = |q: [f64; 2]| {
        let (mut best, mut arc) = (f64::INFINITY, 0.0);
        for j in 0..closed.len() - 1 {
            let (a, b) = (closed[j], closed[j + 1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let ll = dx * dx + dy * dy;
            let t = if ll != 0.0 { clamp01(((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / ll) } else { 0.0 };
            let dd = hypot(&[a[0] + dx * t - q[0], a[1] + dy * t - q[1]]);
            if dd < best {
                best = dd;
                arc = cum[j] + t * ll.sqrt();
            }
        }
        arc
    };
    let gap = l * (RUN + 2.0);
    let mut stops: Vec<f64> = Vec::new();
    for h in &hits {
        let (e, f) = (pts[h.i], pts[(h.i + 1) % pts.len()]);
        let q = [e[0] + (f[0] - e[0]) * h.s, e[1] + (f[1] - e[1]) * h.s];
        let arc = match stops.last() {
            Some(&last) => arc_of(q).max(last + gap).min(p_len - gap),
            None => 0.0,
        };
        if stops.last().is_none_or(|&last| arc >= last + gap) {
            stops.push(arc);
        }
    }
    let is_gate = !gates.is_empty();
    // each chord's start, whether it is a gate, and how many lengths it holds
    let mut ends: Vec<([f64; 2], bool, usize)> = Vec::new();
    for (i, &a) in stops.iter().enumerate() {
        let from = if is_gate { a + l } else { a };
        let to = stops.get(i + 1).copied().unwrap_or(p_len);
        if is_gate {
            ends.push((point_at(a), true, 1));
        }
        let kk = 1f64.max(js::round((to - from) / l));
        let m = 1f64.max(js::round(kk / RUN));
        let share = |done: f64| from + ((to - from) * done) / kk;
        let cut_in = |done: f64, k: f64| {
            let (da, db) = (share(done), share(done + k));
            let (a, b) = (point_at(da), point_at(db));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = or1(hypot(&[dx, dy]));
            let mut worst = 0f64;
            for i in 0..closed.len() {
                if cum[i] > da && cum[i] < db {
                    worst = js_max(worst, ((closed[i][0] - a[0]) * dy - (closed[i][1] - a[1]) * dx) / len);
                }
            }
            worst
        };
        let (ki, mi) = (kk as usize, m as usize);
        let mut done = 0usize;
        for j in 0..mi {
            let k = ki / mi + usize::from(j < ki % mi);
            let split = k > 1 && cut_in(done as f64, k as f64) > SAG;
            for s in 0..(if split { k } else { 1 }) {
                ends.push((point_at(share((done + s) as f64)), false, if split { 1 } else { k }));
            }
            done += k;
        }
    }
    let (mut out, mut normals) = (Vec::new(), Vec::new());
    for (i, e) in ends.iter().enumerate() {
        let (a, b) = (e.0, ends[(i + 1) % ends.len()].0);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = hypot(&[dx, dy]);
        let (ux, uy) = (dx / or1(len), dy / or1(len));
        let k = e.2 as f64;
        normals.push([uy, -ux]);
        for j in 0..e.2 {
            let jf = j as f64;
            out.push(Piece {
                model: if e.1 { GATE } else { WALL },
                at: [a[0] + (dx * (jf + 0.5)) / k, a[1] + (dy * (jf + 0.5)) / k],
                out: [uy, -ux],
                stretch: len / (k * l),
                thick: 1.0,
            });
        }
    }
    for (i, e) in ends.iter().enumerate() {
        let (n0, n1) = (normals[(i + normals.len() - 1) % normals.len()], normals[i]);
        let (nx, ny) = (n0[0] + n1[0], n0[1] + n1[1]);
        let m = or1(hypot(&[nx, ny]));
        let half = js_max(0.5, (nx * n1[0] + ny * n1[1]) / m);
        let thick = (WALL_HALF / half + TOWER_PROUD) / WALL_HALF;
        out.push(Piece { model: TOWER, at: e.0, out: [nx / m, ny / m], stretch: 1.0, thick });
    }
    out
}

/// `x || 1`.
fn or1(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// `Math.max` of two: NaN wins.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// townWall without a road reader: `names` the outlined grid (`w` x `h`, row 0 the south), `template` its template's
/// grid (its gates), `rmb_of` a block's RMB half as the client serves it (a wall carrier none is taken). None for a
/// town with no building.
pub fn town_wall<'a>(
    names: &[String],
    w: usize,
    h: usize,
    template: &[String],
    rmb_of: &dyn Fn(&str) -> Option<&'a RmbBlock>,
) -> Option<TownWall> {
    let rmb = |n: &str| if is_wall_carrier(n) { None } else { rmb_of(n) };
    let t = TILES_PER_BLOCK;
    let pad = (ROUND_LINE + ROUND_CLOSE).ceil() as usize + 2;
    let occ0 = town_tiles(w, h, &|bx, by| names.get(by * w + bx).and_then(|n| rmb(n)));
    let (ww, hh) = (w * t + 2 * pad, h * t + 2 * pad);
    let mut occ = vec![0u8; ww * hh];
    for y in 0..h * t {
        occ[(y + pad) * ww + pad..(y + pad) * ww + pad + w * t].copy_from_slice(&occ0[y * w * t..(y + 1) * w * t]);
    }
    let tiles = wall_line(&occ, ww, hh);
    if tiles.len() < 3 {
        return None;
    }
    let p = pad as f64;
    let line: Vec<[f64; 2]> =
        smooth_round(tiles, 2).into_iter().map(|[x, y]| [(x - p) * TILE_M, (y - p) * TILE_M]).collect();
    let middle = [w as f64 * BLOCK_M / 2.0, h as f64 * BLOCK_M / 2.0];
    let (mut gates, mut frames) = (Vec::new(), Vec::new());
    for (i, name) in template.iter().enumerate() {
        if !is_gate_block(name) {
            continue;
        }
        let (bx, by) = ((i % w) as f64, (i / w) as f64);
        let Some(b) = rmb(name) else { continue };
        for s in &b.sub_records {
            let Some(o) = s.exterior.block3d_object_records.iter().find(|r| r.model_id_num == GATE as i32) else {
                continue;
            };
            let sx = bx * BLOCK_M + s.x_pos as f64 * 0.025;
            let sz = by * BLOCK_M + (4096.0 - s.z_pos as f64) * 0.025;
            gates.push([sx, sz]);
            let f = (s.y_rotation as f64 * PI) / 1024.0;
            let (cos, sin) = (js::cos(f), js::sin(f));
            let (lx, lz) = (o.x_pos as f64 * 0.025, o.z_pos as f64 * 0.025);
            frames.push(Frame {
                name: name.clone(),
                block: [bx * BLOCK_M, by * BLOCK_M],
                at: [sx + lx * cos - lz * sin, sz + lx * sin + lz * cos],
                out: [-sin, cos],
            });
        }
    }
    let pieces = wall_pieces(&line, middle, &gates);
    let markers = pieces
        .iter()
        .filter(|p| p.model == GATE)
        .map(|p| {
            let [o, a] = MARKER;
            [p.at[0] + p.out[0] * o + p.out[1] * a, p.at[1] + p.out[1] * o - p.out[0] * a]
        })
        .collect();
    Some(TownWall { line, middle, gates, frames, pieces, markers })
}

// ---------------------------------------------------------------- the model

/// A classic model (dfMeshToModel's arrays) as a maker's model.
pub fn model_of(m: &ModelMesh) -> Model {
    Model {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
        sub_meshes: m
            .draws
            .iter()
            .map(|d| Sub { tex: [d.archive, d.record], start_index: d.start_index, primitive_count: d.index_count / 3 })
            .collect(),
    }
}

fn pos(p: &[f32], v: usize) -> [f64; 3] {
    [p[v * 3] as f64, p[v * 3 + 1] as f64, p[v * 3 + 2] as f64]
}

fn tri_ids(m: &Model, s: &Sub, t: u32) -> [usize; 3] {
    let b = (s.start_index + t * 3) as usize;
    [m.indices[b] as usize, m.indices[b + 1] as usize, m.indices[b + 2] as usize]
}

/// bendTower: the corner tower's body alone, its middle the origin, its stubs left out and its open sides closed with
/// its far sides turned a half round. None where the model is not 444's measure (it stands as it is).
fn bend_tower(m: &Model) -> Option<Model> {
    let (p, n, u) = (&m.positions, &m.normals, &m.uvs);
    let eps = 0.02;
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for v in (0..p.len()).step_by(3) {
        lo[0] = lo[0].min(p[v] as f64);
        hi[0] = hi[0].max(p[v] as f64);
        lo[1] = lo[1].min(p[v + 2] as f64);
        hi[1] = hi[1].max(p[v + 2] as f64);
    }
    let [ex0, ex1, ez0, ez1] = EXTENT;
    if [lo[0] - ex0, hi[0] - ex1, lo[1] - ez0, hi[1] - ez1].iter().any(|d| d.abs() > 0.05) {
        return None;
    }
    let [x0, x1, z0, z1] = BODY;
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let mut out = Model::default();
    let put = |out: &mut Model, v: usize, turn: bool| {
        let s = if turn { -1.0 } else { 1.0 };
        out.positions.extend([
            (s * (p[v * 3] as f64 - cx)) as f32,
            p[v * 3 + 1],
            (s * (p[v * 3 + 2] as f64 - cz)) as f32,
        ]);
        out.normals.extend([(s * n[v * 3] as f64) as f32, n[v * 3 + 1], (s * n[v * 3 + 2] as f64) as f32]);
        out.uvs.extend([u[v * 2], u[v * 2 + 1]]);
    };
    for s in &m.sub_meshes {
        let start = (out.positions.len() / 3) as u32;
        let mut count = 0;
        for t in 0..s.primitive_count {
            let ids = tri_ids(m, s, t);
            let mid = |axis: usize| {
                (p[ids[0] * 3 + axis] as f64 + p[ids[1] * 3 + axis] as f64 + p[ids[2] * 3 + axis] as f64) / 3.0
            };
            let on = |axis: usize, at: f64| ids.iter().all(|&v| (p[v * 3 + axis] as f64 - at).abs() < eps);
            let under = mid(1) < CROWN - eps;
            if under && (mid(0) > x1 + eps || mid(2) < z0 - eps) {
                continue;
            }
            if under && (on(0, x1) || on(2, z0)) {
                continue;
            }
            for &v in &ids {
                put(&mut out, v, false);
            }
            count += 1;
            if under && (on(0, x0) || on(2, z1)) {
                for &v in &ids {
                    put(&mut out, v, true);
                }
                count += 1;
            }
        }
        if count > 0 {
            out.sub_meshes.push(Sub { tex: s.tex, start_index: start, primitive_count: count });
        }
    }
    out.indices = (0..(out.positions.len() / 3) as u32).collect();
    Some(out)
}

fn is_door(s: &Sub) -> bool {
    sub_mesh_door_type(s.tex[0], s.tex[1]).is_some()
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// wallDoorless: each door triangle laid in the coplanar face it is cut from (that face's picture and UV law). None
/// for a model with no door (it is itself).
fn wall_doorless(m: &Model) -> Option<Model> {
    if !m.sub_meshes.iter().any(is_door) {
        return None;
    }
    let (p, n, u) = (&m.positions, &m.normals, &m.uvs);
    let at = |v: usize| pos(p, v);
    let row = |v: usize, uv: [f64; 2]| {
        let a = at(v);
        [a[0], a[1], a[2], n[v * 3] as f64, n[v * 3 + 1] as f64, n[v * 3 + 2] as f64, uv[0], uv[1]]
    };
    let tris: Vec<(&Sub, [usize; 3])> =
        m.sub_meshes.iter().flat_map(|s| (0..s.primitive_count).map(move |t| (s, tri_ids(m, s, t)))).collect();
    let plane_of = |ids: [usize; 3]| {
        let (a, b, c) = (at(ids[0]), at(ids[1]), at(ids[2]));
        let (e, f) = (sub3(b, a), sub3(c, a));
        let nn = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
        let l = or1(hypot(&nn));
        ([nn[0] / l, nn[1] / l, nn[2] / l], dot3(nn, a) / l)
    };
    let mut groups: Vec<(Sub, Vec<[f64; 8]>)> = Vec::new();
    let group = |groups: &mut Vec<(Sub, Vec<[f64; 8]>)>, s: &Sub| -> usize {
        groups.iter().position(|g| g.0.tex == s.tex).unwrap_or_else(|| {
            groups.push((*s, Vec::new()));
            groups.len() - 1
        })
    };
    for (s, ids) in &tris {
        if is_door(s) {
            continue;
        }
        let g = group(&mut groups, s);
        for &v in ids {
            groups[g].1.push(row(v, [u[v * 2] as f64, u[v * 2 + 1] as f64]));
        }
    }
    for (_, ids) in tris.iter().filter(|q| is_door(q.0)) {
        let (pn, pd) = plane_of(*ids);
        let corners = ids.map(at);
        let coplanar = |q: [usize; 3]| {
            let (on, od) = plane_of(q);
            dot3(on, pn) > 0.999 && (od - pd).abs() < 0.01
        };
        let face = tris.iter().find(|(s, q)| {
            !is_door(s) && coplanar(*q) && q.iter().any(|&v| corners.iter().any(|&c| hypot(&sub3(at(v), c)) < 1e-3))
        });
        let Some((fs, fids)) = face else { continue };
        let [i0, i1, i2] = *fids;
        let (q0, q1, q2) = (at(i0), at(i1), at(i2));
        let (e1, e2) = (sub3(q1, q0), sub3(q2, q0));
        let (a11, a12, a22) = (dot3(e1, e1), dot3(e1, e2), dot3(e2, e2));
        let det = or1(a11 * a22 - a12 * a12);
        let uv_at = |pt: [f64; 3]| {
            let r = sub3(pt, q0);
            let (b1, b2) = (dot3(r, e1), dot3(r, e2));
            let s = (b1 * a22 - b2 * a12) / det;
            let w = (b2 * a11 - b1 * a12) / det;
            let uj = |i: usize, j: usize| u[i * 2 + j] as f64;
            [0, 1].map(|j| uj(i0, j) + s * (uj(i1, j) - uj(i0, j)) + w * (uj(i2, j) - uj(i0, j)))
        };
        let g = group(&mut groups, fs);
        for &v in ids {
            groups[g].1.push(row(v, uv_at(at(v))));
        }
    }
    let mut out = Model::default();
    for (s, rows) in groups {
        out.sub_meshes.push(Sub {
            tex: s.tex,
            start_index: (out.positions.len() / 3) as u32,
            primitive_count: (rows.len() / 3) as u32,
        });
        for q in rows {
            out.positions.extend([q[0] as f32, q[1] as f32, q[2] as f32]);
            out.normals.extend([q[3] as f32, q[4] as f32, q[5] as f32]);
            out.uvs.extend([q[6] as f32, q[7] as f32]);
        }
    }
    out.indices = (0..(out.positions.len() / 3) as u32).collect();
    Some(out)
}

type Vert = [f64; 8];

fn vert(m: &Model, v: usize) -> Vert {
    let (p, n, u) = (&m.positions, &m.normals, &m.uvs);
    [
        p[v * 3] as f64,
        p[v * 3 + 1] as f64,
        p[v * 3 + 2] as f64,
        n[v * 3] as f64,
        n[v * 3 + 1] as f64,
        n[v * 3 + 2] as f64,
        u[v * 2] as f64,
        u[v * 2 + 1] as f64,
    ]
}

fn push_vert(m: &mut Model, q: &Vert) {
    m.positions.extend([q[0] as f32, q[1] as f32, q[2] as f32]);
    m.normals.extend([q[3] as f32, q[4] as f32, q[5] as f32]);
    m.uvs.extend([q[6] as f32, q[7] as f32]);
}

struct Plane {
    at: [f64; 2],
    n: [f64; 2],
}

/// mitrePlanes: each tower a piece's end stands in, on the tower's middle line across the wall, the piece's side kept.
fn mitre_planes(p: &Piece, towers: &[&Piece]) -> Vec<Plane> {
    let hl = (PIECE * p.stretch) / 2.0;
    let u = [p.out[1], -p.out[0]];
    let mut planes = Vec::new();
    for s in [-1.0, 1.0] {
        let e = [p.at[0] + s * hl * u[0], p.at[1] + s * hl * u[1]];
        let Some(t) = towers.iter().find(|q| hypot(&[q.at[0] - e[0], q.at[1] - e[1]]) < 0.01) else { continue };
        let n = [t.out[1], -t.out[0]];
        let d = (p.at[0] - t.at[0]) * n[0] + (p.at[1] - t.at[1]) * n[1];
        let k = if d > 0.0 {
            1.0
        } else if d < 0.0 {
            -1.0
        } else {
            1.0
        };
        planes.push(Plane { at: t.at, n: [k * n[0], k * n[1]] });
    }
    planes
}

/// mitreEnds: a placed part cut on its piece's mitre planes.
fn mitre_ends(part: Model, p: &Piece, towers: &[&Piece]) -> Model {
    let planes = mitre_planes(p, towers);
    if planes.is_empty() {
        return part;
    }
    let pp = &part.positions;
    let n0 = pp.len() / 3;
    let side = |q: &[f64], pl: &Plane| (q[0] - pl.at[0]) * pl.n[0] + (q[2] - pl.at[1]) * pl.n[1];
    let kept: Vec<bool> = (0..n0)
        .map(|v| planes.iter().all(|pl| side(&[pp[v * 3] as f64, 0.0, pp[v * 3 + 2] as f64], pl) >= 0.0))
        .collect();
    let (mut more, mut index, mut subs): (Vec<Vert>, Vec<u32>, Vec<Sub>) = (Vec::new(), Vec::new(), Vec::new());
    for s in &part.sub_meshes {
        let start = index.len();
        for t in 0..s.primitive_count {
            let [a, b, c] = tri_ids(&part, s, t);
            if kept[a] && kept[b] && kept[c] {
                index.extend([a as u32, b as u32, c as u32]);
                continue;
            }
            let mut poly = vec![vert(&part, a), vert(&part, b), vert(&part, c)];
            for pl in &planes {
                let mut cut = Vec::new();
                for k in 0..poly.len() {
                    let (q, r) = (poly[k], poly[(k + 1) % poly.len()]);
                    let (dq, dr) = (side(&q, pl), side(&r, pl));
                    if dq >= 0.0 {
                        cut.push(q);
                    }
                    if (dq >= 0.0) != (dr >= 0.0) {
                        cut.push(std::array::from_fn(|j| q[j] + ((r[j] - q[j]) * dq) / (dq - dr)));
                    }
                }
                poly = cut;
            }
            for k in 1..poly.len().saturating_sub(1) {
                for q in [poly[0], poly[k], poly[k + 1]] {
                    more.push(q);
                    index.push((n0 + more.len() - 1) as u32);
                }
            }
        }
        if index.len() > start {
            subs.push(Sub {
                tex: s.tex,
                start_index: start as u32,
                primitive_count: ((index.len() - start) / 3) as u32,
            });
        }
    }
    let mut out = Model { indices: index, sub_meshes: subs, ..part };
    for q in &more {
        push_vert(&mut out, q);
    }
    out
}

/// A polygon corner: its values and, for a corner of the triangle being cut, which one (the JS keeps it by identity).
#[derive(Clone, Copy)]
struct Corner {
    v: Vert,
    own: Option<usize>,
}

fn along_of(tw: &Piece, x: f64, z: f64) -> f64 {
    (x - tw.at[0]) * tw.out[1] - (z - tw.at[1]) * tw.out[0]
}

fn out_of(tw: &Piece, x: f64, z: f64) -> f64 {
    (x - tw.at[0]) * tw.out[0] + (z - tw.at[1]) * tw.out[1]
}

/// cutTo: the part of a convex polygon where `f` is 0 or more.
fn cut_to(poly: &[Corner], f: &dyn Fn(&Vert) -> f64) -> Vec<Corner> {
    let d: Vec<f64> = poly.iter().map(|c| f(&c.v)).collect();
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        let (a, b, fa, fb) = (&poly[i], &poly[j], d[i], d[j]);
        if fa >= 0.0 {
            out.push(*a);
        }
        if (fa > 0.0 && fb < 0.0) || (fa < 0.0 && fb > 0.0) {
            let t = fa / (fa - fb);
            out.push(Corner { v: std::array::from_fn(|k| a.v[k] + (b.v[k] - a.v[k]) * t), own: None });
        }
    }
    out
}

/// outsideBox: a convex polygon's parts outside a box of a tower's frame under its crown.
fn outside_box(poly: Vec<Corner>, tw: &Piece, ab: [f64; 2], ob: [f64; 2]) -> Vec<Vec<Corner>> {
    let a = |v: &Vert| along_of(tw, v[0], v[2]);
    let o = |v: &Vert| out_of(tw, v[0], v[2]);
    let sides: [&dyn Fn(&Vert) -> f64; 5] =
        [&|v| a(v) - ab[1], &|v| ab[0] - a(v), &|v| o(v) - ob[1], &|v| ob[0] - o(v), &|v| v[1] - CROWN];
    let mut within = true;
    for f in &sides {
        let mut past = true;
        for c in &poly {
            let d = f(&c.v);
            if d < 0.0 {
                past = false;
            }
            if d > 0.0 {
                within = false;
            }
        }
        if past {
            return vec![poly];
        }
    }
    if within {
        return Vec::new();
    }
    let mut kept = Vec::new();
    let mut rest = poly;
    for f in &sides {
        let outside = cut_to(&rest, *f);
        if outside.len() > 2 {
            kept.push(outside);
        }
        rest = cut_to(&rest, &|v| -f(v));
        if rest.len() < 3 {
            break;
        }
    }
    kept
}

/// clearOfTowers: a length's or a gate's parts in a bend tower's body left out, a face along a side cut TOWER_CLEAR
/// past it, a level face mitred at the tower's middle. The part as it was where no tower cuts it.
fn clear_of_towers(part: Model, towers: &[&Piece]) -> Model {
    let p = &part.positions;
    let nn = &part.normals;
    let half = (BODY[1] - BODY[0]) / 2.0;
    let across = |tw: &Piece| half * tw.thick;
    let tt = towers.iter().fold(1f64, |m, tw| js_max(m, tw.thick));
    let r = 2.0 * std::f64::consts::SQRT_2 * half * tt;
    let count = (p.len() / 3) as f64;
    let (mut mx, mut mz) = (0.0, 0.0);
    let (mut x0, mut x1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for v in (0..p.len()).step_by(3) {
        let (x, z) = (p[v] as f64, p[v + 2] as f64);
        mx += x / count;
        mz += z / count;
        x0 = x0.min(x);
        x1 = x1.max(x);
        z0 = z0.min(z);
        z1 = z1.max(z);
    }
    let towers: Vec<&Piece> = towers
        .iter()
        .copied()
        .filter(|tw| tw.at[0] + r > x0 && tw.at[0] - r < x1 && tw.at[1] + r > z0 && tw.at[1] - r < z1)
        .collect();
    if towers.is_empty() {
        return part;
    }
    let s12 = std::f64::consts::FRAC_1_SQRT_2;
    let clear = |q: Vec<Corner>, tw: &Piece| -> Vec<Vec<Corner>> {
        let q0 = q[0].v;
        let ca = if (q0[3] * tw.out[1] - q0[5] * tw.out[0]).abs() >= s12 { TOWER_CLEAR } else { 0.0 };
        let co = if (q0[3] * tw.out[0] + q0[5] * tw.out[1]).abs() >= s12 { TOWER_CLEAR } else { 0.0 };
        let body = outside_box(q, tw, [-half - ca, half + ca], [-across(tw) - co, across(tw) + co]);
        if q0[4].abs() < s12 {
            return body;
        }
        let ab = if along_of(tw, mx, mz) < 0.0 { [0.0, 2.0 * half] } else { [-2.0 * half, 0.0] };
        body.into_iter().flat_map(|k| outside_box(k, tw, ab, [-2.0 * across(tw), 2.0 * across(tw)])).collect()
    };
    let mut out = Model::default();
    let mut own = vec![-1i64; p.len() / 3];
    let r_body = std::f64::consts::SQRT_2 * (half * tt + TOWER_CLEAR);
    let mut cut = false;
    for s in &part.sub_meshes {
        let start = out.indices.len();
        for t in 0..s.primitive_count {
            let ids = tri_ids(&part, s, t);
            let rr = if (nn[ids[0] * 3 + 1] as f64).abs() >= s12 { r } else { r_body };
            let near: Vec<&Piece> = towers
                .iter()
                .copied()
                .filter(|tw| {
                    let (mut a0, mut a1, mut o0, mut o1) =
                        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    for &i in &ids {
                        let (x, z) = (p[i * 3] as f64, p[i * 3 + 2] as f64);
                        let (a, o) = (along_of(tw, x, z), out_of(tw, x, z));
                        a0 = a0.min(a);
                        a1 = a1.max(a);
                        o0 = o0.min(o);
                        o1 = o1.max(o);
                    }
                    let reach = if rr == r { 2.0 * half } else { half + TOWER_CLEAR };
                    let reach_out = if rr == r { 2.0 * across(tw) } else { across(tw) + TOWER_CLEAR };
                    a0 < reach && a1 > -reach && o0 < reach_out && o1 > -reach_out
                })
                .collect();
            let mut own_at = |out: &mut Model, i: usize| -> u32 {
                if own[i] < 0 {
                    own[i] = (out.positions.len() / 3) as i64;
                    push_vert(out, &vert(&part, i));
                }
                own[i] as u32
            };
            if near.is_empty() {
                for &i in &ids {
                    let k = own_at(&mut out, i);
                    out.indices.push(k);
                }
                continue;
            }
            let tri: Vec<Corner> = (0..3).map(|k| Corner { v: vert(&part, ids[k]), own: Some(k) }).collect();
            let mut polys = vec![tri];
            for tw in &near {
                polys = polys.into_iter().flat_map(|q| clear(q, tw)).collect();
            }
            cut = true;
            for q in &polys {
                let at: Vec<u32> = q
                    .iter()
                    .map(|c| match c.own {
                        Some(k) => own_at(&mut out, ids[k]),
                        None => {
                            push_vert(&mut out, &c.v);
                            (out.positions.len() / 3 - 1) as u32
                        }
                    })
                    .collect();
                for k in 1..q.len().saturating_sub(1) {
                    let (a, b, c) = (q[0].v, q[k].v, q[k + 1].v);
                    let e: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
                    let g: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
                    let twice =
                        hypot(&[e[1] * g[2] - e[2] * g[1], e[2] * g[0] - e[0] * g[2], e[0] * g[1] - e[1] * g[0]]);
                    let longest = js_max(js_max(hypot(&e), hypot(&g)), hypot(&[c[0] - b[0], c[1] - b[1], c[2] - b[2]]));
                    if twice >= 1e-4 * longest {
                        out.indices.extend([at[0], at[k], at[k + 1]]);
                    }
                }
            }
        }
        if out.indices.len() > start {
            out.sub_meshes.push(Sub {
                tex: s.tex,
                start_index: start as u32,
                primitive_count: ((out.indices.len() - start) / 3) as u32,
            });
        }
    }
    if !cut {
        return part;
    }
    out
}

/// A part's run of a picture's indices: its part, start, count and first vertex.
type Run = (usize, u32, u32, u32);

/// composeArenaModel: the parts one model, a submesh a picture (in the order first seen).
fn compose(parts: &[Model]) -> Model {
    let mut out = Model::default();
    let mut groups: Vec<(Sub, Vec<Run>)> = Vec::new();
    let mut v0 = 0u32;
    for (pi, p) in parts.iter().enumerate() {
        out.positions.extend_from_slice(&p.positions);
        out.normals.extend_from_slice(&p.normals);
        out.uvs.extend_from_slice(&p.uvs);
        for s in &p.sub_meshes {
            let g = match groups.iter().position(|g| g.0.tex == s.tex) {
                Some(g) => g,
                None => {
                    groups.push((Sub { tex: s.tex, start_index: 0, primitive_count: 0 }, Vec::new()));
                    groups.len() - 1
                }
            };
            groups[g].1.push((pi, s.start_index, s.primitive_count * 3, v0));
            groups[g].0.primitive_count += s.primitive_count;
        }
        v0 += (p.positions.len() / 3) as u32;
    }
    for (mut s, runs) in groups {
        s.start_index = out.indices.len() as u32;
        for (pi, start, count, v0) in runs {
            out.indices.extend(parts[pi].indices[start as usize..(start + count) as usize].iter().map(|i| i + v0));
        }
        out.sub_meshes.push(s);
    }
    out
}

/// townWallModel: each piece's classic model (`classic(id)`, dfMeshToModel's) turned to its line, stretched and set
/// at its centre - a tower bent (bendTower), none with a door (wallDoorless), a length or a gate mitred on its towers
/// and cut clear of their bodies - all one model.
pub fn town_wall_model(pieces: &[Piece], mut classic: impl FnMut(u32) -> Option<Model>) -> Model {
    let towers: Vec<&Piece> = pieces.iter().filter(|p| p.model == TOWER).collect();
    let mut made: HashMap<u32, Option<Model>> = HashMap::new();
    let mut bent = false;
    let mut shape = |id: u32, bent: &mut bool| -> Option<Model> {
        made.entry(id)
            .or_insert_with(|| {
                let mut m = classic(id)?;
                if id == TOWER {
                    if let Some(b) = bend_tower(&m) {
                        m = b;
                        *bent = true;
                    }
                }
                Some(wall_doorless(&m).unwrap_or(m))
            })
            .clone()
    };
    shape(TOWER, &mut bent);
    let bodies: Vec<&Piece> = if bent { towers.clone() } else { Vec::new() };
    let mut parts = Vec::new();
    for p in pieces {
        let tower = p.model == TOWER;
        let Some(m) = shape(p.model, &mut bent) else { continue };
        let [wx, wz] = p.out;
        let (ux, uz) = (wz, -wx);
        let th = if tower { p.thick } else { 1.0 };
        let n = m.positions.len() / 3;
        let (mut positions, mut normals) = (vec![0f32; n * 3], vec![0f32; n * 3]);
        for v in 0..n {
            let lx = m.positions[v * 3] as f64 * p.stretch;
            let ly = m.positions[v * 3 + 1] as f64;
            let lz = m.positions[v * 3 + 2] as f64 * th;
            positions[v * 3] = (p.at[0] + lx * ux + lz * wx) as f32;
            positions[v * 3 + 1] = ly as f32;
            positions[v * 3 + 2] = (p.at[1] + lx * uz + lz * wz) as f32;
            let nx = m.normals[v * 3] as f64 / p.stretch;
            let ny = m.normals[v * 3 + 1] as f64;
            let nz = m.normals[v * 3 + 2] as f64 / th;
            let len = or1(hypot(&[nx, ny, nz]));
            normals[v * 3] = ((nx * ux + nz * wx) / len) as f32;
            normals[v * 3 + 1] = (ny / len) as f32;
            normals[v * 3 + 2] = ((nx * uz + nz * wz) / len) as f32;
        }
        let part = Model { positions, normals, ..m };
        parts.push(if tower { part } else { clear_of_towers(mitre_ends(part, p, &towers), &bodies) });
    }
    compose(&parts)
}

// ---------------------------------------------------------------- the carrier

/// townWallCells: the town-map cells (64 a block side) each piece covers, row-major from the south-west.
pub fn town_wall_cells(wall: &TownWall, w: usize, h: usize) -> Vec<u8> {
    town_wall_cells_grown(wall, w, h, 0.0)
}

/// townWallCells with its `grow`: each piece's foot grown `grow` metres every way (the fabric keeps clear of a cell
/// that touches the wall at all).
pub fn town_wall_cells_grown(wall: &TownWall, w: usize, h: usize, grow: f64) -> Vec<u8> {
    let s = AUTOMAP_SIDE;
    let c = BLOCK_M / s as f64;
    let (ww, hh) = ((w * s) as i64, (h * s) as i64);
    let mut out = vec![0u8; (ww * hh) as usize];
    for p in &wall.pieces {
        let tower = p.model == TOWER;
        let hl = (if tower { FOOT } else { PIECE * p.stretch }) / 2.0;
        let ht = (if tower { FOOT * p.thick } else { FOOT }) / 2.0;
        let [wx, wz] = p.out;
        let (ux, uz) = (wz, -wx);
        let r = hypot(&[hl, ht]);
        let x0 = 0.max(((p.at[0] - r - 2.0 * grow) / c).floor() as i64);
        let x1 = (ww - 1).min(((p.at[0] + r + 2.0 * grow) / c).floor() as i64);
        let y0 = 0.max(((p.at[1] - r - 2.0 * grow) / c).floor() as i64);
        let y1 = (hh - 1).min(((p.at[1] + r + 2.0 * grow) / c).floor() as i64);
        for gy in y0..=y1 {
            for gx in x0..=x1 {
                let dx = (gx as f64 + 0.5) * c - p.at[0];
                let dz = (gy as f64 + 0.5) * c - p.at[1];
                if (dx * ux + dz * uz).abs() <= hl + grow && (dx * wx + dz * wz).abs() <= ht + grow {
                    out[(gy * ww + gx) as usize] = 1;
                }
            }
        }
    }
    out
}

/// townBlockedCells: the wall's cells and every town-map byte of the town's blocks (0xfb aside), the walk grid's rows.
pub struct Blocked {
    pub cells: Vec<u8>,
    pub w: usize,
    pub h: usize,
}

pub fn town_blocked_cells<'a>(
    names: &[String],
    w: usize,
    h: usize,
    wall: &TownWall,
    rmb_of: &dyn Fn(&str) -> Option<&'a RmbBlock>,
) -> Blocked {
    let s = AUTOMAP_SIDE;
    let ww = w * s;
    let mut cells = town_wall_cells(wall, w, h);
    for by in 0..h {
        for bx in 0..w {
            let name = &names[by * w + bx];
            if is_wall_carrier(name) {
                continue;
            }
            let Some(a) = rmb_of(name).map(|b| &b.fld_header.auto_map_data) else { continue };
            for y in 0..s {
                for x in 0..s {
                    let v = a.get(y * s + x).copied().unwrap_or(0);
                    if v != 0 && v != 0xfb {
                        cells[(by * s + s - 1 - y) * ww + bx * s + x] = 1;
                    }
                }
            }
        }
    }
    Blocked { cells, w: ww, h: h * s }
}

fn clear_at(b: &Blocked, [x, z]: [f64; 2], reach: f64) -> bool {
    let c = BLOCK_M / AUTOMAP_SIDE as f64;
    for gz in ((z - reach) / c).floor() as i64..=((z + reach) / c).floor() as i64 {
        for gx in ((x - reach) / c).floor() as i64..=((x + reach) / c).floor() as i64 {
            if gx < 0 || gz < 0 || gx >= b.w as i64 || gz >= b.h as i64 {
                continue;
            }
            let cx = (gx as f64 * c).max(x.min((gx + 1) as f64 * c));
            let cz = (gz as f64 * c).max(z.min((gz + 1) as f64 * c));
            if b.cells[gz as usize * b.w + gx as usize] != 0 && hypot(&[cx - x, cz - z]) < reach {
                return false;
            }
        }
    }
    true
}

/// nearestClear: the nearest (along, out) offset in rings of CLEAR_STEP out to `most` at which `ok` holds.
fn nearest_clear(ok: &dyn Fn(f64, f64) -> bool, most: f64) -> Option<[f64; 2]> {
    let mut r = 0.0;
    while r <= most {
        let mut a = -r;
        while a <= r + 1e-9 {
            for b in [r - a.abs(), a.abs() - r + 2.0 * r] {
                if b >= 0.0 && b <= most && ok(a, b) {
                    return Some([a, b]);
                }
            }
            a += CLEAR_STEP;
        }
        r += CLEAR_STEP;
    }
    None
}

/// record: a place in the carrier's metres as an RMB record's XPos and ZPos.
fn record(x: f64, z: f64) -> (i64, i64) {
    (js::round(x / 0.025) as i64, js::round(z / 0.025) as i64 - 4096)
}

/// What stands at the gates (gateFurniture's, no carriages): JSON records in the served block's shape.
#[derive(Clone, Debug, Default)]
pub struct Furniture {
    pub models: Vec<Value>,
    pub flats: Vec<Value>,
}

/// gateFurniture: each gate piece's nearest template gate's own things (`classic_of(name)`, the game's block), carried
/// from that gate's frame to the new one's and stood clear of `blocked`.
pub fn gate_furniture<'a>(
    wall: &TownWall,
    classic_of: &dyn Fn(&str) -> Option<&'a RmbBlock>,
    blocked: &Blocked,
) -> Furniture {
    let mut f_out = Furniture::default();
    let (frames, c) = (&wall.frames, wall.middle);
    let gp: Vec<&Piece> = wall.pieces.iter().filter(|p| p.model == GATE).collect();
    let bearing = |q: [f64; 2]| js::atan2(q[1] - c[1], q[0] - c[0]);
    let mut pairs = Vec::new();
    for (i, p) in gp.iter().enumerate() {
        for (j, f) in frames.iter().enumerate() {
            let d = bearing(p.at) - bearing(f.at);
            pairs.push((js::atan2(js::sin(d), js::cos(d)).abs(), i, j));
        }
    }
    dfo_js::sort_by(&mut pairs, |a, b| match a.0 - b.0 {
        d if d != 0.0 && !d.is_nan() => d,
        _ => f64::from(a.1.cmp(&b.1).then(a.2.cmp(&b.2)) as i8),
    });
    let (mut used_p, mut used_f, mut dressed) = (vec![false; gp.len()], vec![false; frames.len()], Vec::new());
    for &(_, i, j) in &pairs {
        if used_p[i] || used_f[j] {
            continue;
        }
        used_p[i] = true;
        used_f[j] = true;
        dressed.push((i, j));
    }
    for &(_, i, j) in &pairs {
        if !used_p[i] {
            used_p[i] = true;
            dressed.push((i, j));
        }
    }
    for (i, j) in dressed {
        let (p, f) = (gp[i], &frames[j]);
        let ut = [f.out[1], -f.out[0]];
        let up = [p.out[1], -p.out[0]];
        let turn = js::round(
            (js::atan2(f.out[0] * p.out[1] - f.out[1] * p.out[0], f.out[0] * p.out[0] + f.out[1] * p.out[1]) * 1024.0)
                / PI,
        ) as i64;
        let local = |xp: i64, zp: i64| {
            let dx = f.block[0] + xp as f64 * 0.025 - f.at[0];
            let dz = f.block[1] + (zp as f64 + 4096.0) * 0.025 - f.at[1];
            [dx * ut[0] + dz * ut[1], dx * f.out[0] + dz * f.out[1]]
        };
        let place =
            |ab: [f64; 2]| [p.at[0] + ab[0] * up[0] + ab[1] * p.out[0], p.at[1] + ab[0] * up[1] + ab[1] * p.out[1]];
        // (record, is a model, its place in the frame)
        let mut items: Vec<(Value, bool, [f64; 2])> = Vec::new();
        if let Some(own) = classic_of(&f.name) {
            for m in &own.misc3d_object_records {
                let id = if m.model_id.is_empty() { m.model_id_num.to_string() } else { m.model_id.clone() };
                let r = json!({
                    "modelId": id, "modelIdNum": m.model_id_num, "objectType": m.object_type,
                    "xPos": m.x_pos, "yPos": m.y_pos, "zPos": m.z_pos,
                    "xRotation": m.x_rotation, "yRotation": m.y_rotation, "zRotation": m.z_rotation,
                });
                items.push((r, true, local(m.x_pos as i64, m.z_pos as i64)));
            }
            for t in
                own.misc_flat_object_records.iter().filter(|t| !(t.texture_archive == 199 && t.texture_record == 10))
            {
                let r = flat_json(
                    t.position as i64,
                    t.x_pos as i64,
                    t.y_pos as i64,
                    t.z_pos as i64,
                    t.texture_archive,
                    t.texture_record,
                    t.faction_id,
                    t.flags,
                );
                items.push((r, false, local(t.x_pos as i64, t.z_pos as i64)));
            }
        }
        for side in [-1.0, 1.0] {
            let group: Vec<&(Value, bool, [f64; 2])> =
                items.iter().filter(|it| (if it.2[1] < 0.0 { -1.0 } else { 1.0 }) == side).collect();
            let clear = |it: &(Value, bool, [f64; 2]), da: f64, db: f64| {
                let q = place([it.2[0] + da, it.2[1] + side * db]);
                clear_at(blocked, q, if it.1 { CLEAR_MODEL } else { CLEAR_FLAT })
            };
            let mut d = 0.0;
            while d < CLEAR_MOST && !group.iter().all(|it| clear(it, 0.0, d)) {
                d += CLEAR_STEP;
            }
            let shift = if group.iter().all(|it| clear(it, 0.0, d)) {
                Some([0.0, d])
            } else {
                nearest_clear(&|a, b| group.iter().all(|it| clear(it, a, b)), CLEAR_MOST)
            };
            for it in &group {
                let [da, db] =
                    shift.unwrap_or_else(|| nearest_clear(&|a, b| clear(it, a, b), CLEAR_MOST).unwrap_or([0.0, 0.0]));
                let [x, z] = place([it.2[0] + da, it.2[1] + side * db]);
                let (xp, zp) = record(x, z);
                let mut r = it.0.clone();
                r["xPos"] = json!(xp);
                r["zPos"] = json!(zp);
                if it.1 {
                    r["yRotation"] = json!(r["yRotation"].as_i64().unwrap_or(0) + turn);
                    f_out.models.push(r);
                } else {
                    f_out.flats.push(r);
                }
            }
        }
    }
    f_out
}

#[allow(clippy::too_many_arguments)]
fn flat_json(position: i64, x: i64, y: i64, z: i64, archive: u16, rec: u16, faction: i16, flags: u8) -> Value {
    json!({
        "position": position, "xPos": x, "yPos": y, "zPos": z,
        "textureBitfield": (((archive as u32) << 7) | (rec as u32 & 0x7f)) & 0xffff,
        "textureArchive": archive, "textureRecord": rec, "factionID": faction, "flags": flags,
    })
}

fn block_json(name: &str, models: Vec<Value>, flats: Vec<Value>) -> Value {
    let col = |v: Value| Value::Array(vec![v; 16]);
    json!({
        "fldHeader": {
            "numBlockDataRecords": 0,
            "numMisc3dObjectRecords": models.len(),
            "numMiscFlatObjectRecords": flats.len(),
            "groundData": {
                "groundTiles": vec![col(json!({"tileBitfield": 63, "textureRecord": 63, "isRotated": false, "isFlipped": false})); 16],
                "groundScenery": vec![col(json!({"tileBitfield": 255, "unknown1": 0, "textureRecord": -1})); 16],
            },
            "autoMapData": vec![0; AUTOMAP_SIDE * AUTOMAP_SIDE],
            "name": name,
        },
        "subRecords": [],
        "misc3dObjectRecords": models,
        "miscFlatObjectRecords": flats,
    })
}

/// townOutlineBlockJson: the open cell (TESAOPEN.RMB) - open ground, nothing on it.
pub fn open_block(name: &str) -> RmbBlock {
    crate::own::rmb_from_json(&block_json(name, Vec::new(), Vec::new()))
}

/// townWallBlockJson: the carrier - open ground, the wall's model at its corner, its start markers, then what stands
/// at its gates.
pub fn town_wall_block(name: &str, model_id: u32, wall: &TownWall, furniture: &Furniture) -> RmbBlock {
    let (x, z) = record(0.0, 0.0);
    let mut models = vec![json!({
        "modelId": model_id.to_string(), "modelIdNum": model_id, "objectType": 0,
        "xPos": x, "zPos": z, "yPos": -4, "xRotation": 0, "yRotation": 0, "zRotation": 0,
    })];
    models.extend(furniture.models.iter().cloned());
    let mut flats: Vec<Value> = wall
        .markers
        .iter()
        .map(|&[mx, mz]| {
            let (x, z) = record(mx, mz);
            flat_json(0, x, 0, z, 199, 10, 0, 0)
        })
        .collect();
    flats.extend(furniture.flats.iter().cloned());
    crate::own::rmb_from_json(&block_json(name, models, flats))
}

/// standTownWall's carrier for a walled place: its wall (None with no building) and its carrier block, `served` a
/// block as the client serves it, `classic` the game's own.
pub fn town_wall_carrier<'a>(
    names: &[String],
    w: usize,
    h: usize,
    template: &[String],
    map_id: u32,
    served: &dyn Fn(&str) -> Option<&'a RmbBlock>,
    classic: &dyn Fn(&str) -> Option<&'a RmbBlock>,
) -> Option<(TownWall, RmbBlock)> {
    let wall = town_wall(names, w, h, template, served)?;
    let blocked = town_blocked_cells(names, w, h, &wall, served);
    let furniture = gate_furniture(&wall, classic, &blocked);
    let name = crate::outline::town_wall_block_name(map_id);
    let block = town_wall_block(&name, town_wall_model_id(map_id), &wall, &furniture);
    Some((wall, block))
}

/// A walled town's carrier block and wall model laid into `own` (the client's door, its open cells already in it),
/// made from the game's files. Nothing where the grid names no carrier.
pub fn add_town_wall(
    arena2: &std::path::Path,
    blocks: &dfo_assets::blocks::BlocksFile,
    grid: &crate::places::TownGrid,
    template: &[String],
    map_id: u32,
    own: &mut crate::own::OwnBake,
) -> Result<(), String> {
    use crate::build::read_arena2;
    use dfo_assets::arch3d::Arch3dFile;
    use dfo_assets::texture::{tex_name, TextureFile};
    let names = &grid.block_names;
    if !names.iter().any(|n| is_wall_carrier(n)) {
        return Ok(());
    }
    let mut classic: HashMap<String, RmbBlock> = HashMap::new();
    for n in names.iter().chain(template) {
        if let Some(b) = blocks.block_by_name(n).ok().and_then(|b| b.rmb_block) {
            classic.insert(n.clone(), b);
        }
    }
    let served = |n: &str| own.blocks.get(n).or_else(|| classic.get(n));
    let game = |n: &str| classic.get(n);
    let Some((wall, carrier)) = town_wall_carrier(names, grid.width, grid.height, template, map_id, &served, &game)
    else {
        return Ok(());
    };
    let arch_b = read_arena2(arena2, "ARCH3D.BSA")?;
    let mut arch = Arch3dFile::new(&arch_b).map_err(|e| e.0)?;
    let mut tex: HashMap<u32, Option<Vec<u8>>> = HashMap::new();
    let mut size = |a: u32, r: u32| {
        let bytes = tex.entry(a).or_insert_with(|| read_arena2(arena2, &tex_name(a)).ok());
        let file = bytes.as_ref().and_then(|b| TextureFile::load(b, &tex_name(a), None).ok());
        file.and_then(|t| ((r as i32) < t.record_count()).then(|| t.size(r as i32)))
            .map_or((1.0, 1.0), |(w, h)| (w as f64, h as f64))
    };
    let model = town_wall_model(&wall.pieces, |m| {
        let i = arch.record_index(m)?;
        Some(model_of(&crate::mesh::model_mesh(&arch.mesh(i).ok()?, &mut size)))
    });
    own.models.insert(town_wall_model_id(map_id), model.into_mesh());
    own.blocks.insert(carrier.fld_header.name.clone(), carrier);
    Ok(())
}
