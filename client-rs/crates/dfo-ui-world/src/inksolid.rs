//! The dungeon in the round (src/ui/ink/inkDungeonSolid.js): the automap sheet's plan lifted back into three
//! dimensions. This half is the model: `classifySolid` (which surface is floor, what the player has seen, where the
//! walls stand) and `shapeSolid` (the cutaway for a turn, the slabs under the floor, the flat floor and what stands),
//! over automapFloors' level field, so the plan and the solid sheet never disagree about what was seen.
//! The camera, the orbit and the painters follow in the same module.

use dfo_society::automap_floors::{LevelField, STAIR_RISE, STOREY_NEAR};
use std::collections::{HashMap, HashSet};

/// SOLID: the solid's proportions, metres.
pub mod solid {
    pub const WALL_RISE: f64 = 1.9;
    pub const SLAB: f64 = 0.7;
    pub const RAG: f64 = 0.9;
    pub const FLAT: f64 = 0.2;
    pub const HOLE: usize = 6;
    pub const SIGHT: f64 = 20.0;
    pub const RAYS: usize = 144;
    pub const TRAIL_RISE: f64 = 1.5;
    pub const CUT_RISE: f64 = 0.75;
    pub const WALL_THICK: f64 = 0.35;
    pub const CUT_FACING: f64 = 0.15;
}

/// STEP_RISE: one drawn tread's rise, metres.
pub const STEP_RISE: f64 = 0.25;

/// GHOST: how strongly the storeys under the live one are drawn.
pub const GHOST: [f64; 3] = [1.0, 0.42, 0.22];

pub const K_NONE: u8 = 0;
pub const K_FLOOR: u8 = 1;
pub const K_WALL: u8 = 2;
/// N E S W on the plan (plan y runs south).
const DIRS: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// buildSolid's options: per-row masks, the stair cells onto other sheets (field indices), the grid's NW corner in
/// plan units, each storey's height, the trail stood, and the turn the cutaway is made for.
#[derive(Clone, Debug, Default)]
pub struct SolidOpts<'a> {
    pub revealed: Option<&'a [u8]>,
    pub walked: Option<&'a [u8]>,
    pub pass: Option<&'a HashSet<usize>>,
    pub plan_x0: f64,
    pub plan_y0: f64,
    pub rise: Option<f64>,
    pub storey_y: Option<&'a [f64]>,
    pub trail: Option<&'a [[f64; 3]]>,
    pub cut_yaw: Option<f64>,
}

/// classifySolid's answer, the turn-free half (plan grid: columns east, rows south).
#[derive(Clone, Debug, PartialEq)]
pub struct Classified {
    pub kind: Vec<u8>,
    pub top: Vec<f64>,
    pub base: Vec<f64>,
    pub unseen: Vec<u8>,
    pub pass: Vec<u8>,
    pub walked: Vec<u8>,
    pub y_min: f64,
    pub y_max: f64,
}

/// An edge from solid onto nothing, merged along a straight run of one height: the cut under the floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Slab {
    pub d: usize,
    pub open: bool,
    pub y: f64,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub nx: f64,
    pub ny: f64,
}

/// A flat floor cell (nothing lower beside it).
#[derive(Clone, Debug, PartialEq)]
pub struct FlatCell {
    pub x: f64,
    pub y: f64,
    pub top: f64,
    pub walked: bool,
    pub seed: i64,
}

/// A face of a standing cell: its side and how low it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub d: usize,
    pub bottom: f64,
}

/// A ramp: the side it slopes down to and its drop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub d: usize,
    pub drop: f64,
}

/// A cell that stands (a wall, a floor above a neighbour, a ramp).
#[derive(Clone, Debug, PartialEq)]
pub struct Col {
    pub x: f64,
    pub y: f64,
    pub k: u8,
    pub top: f64,
    pub faces: Vec<Face>,
    pub step: Option<Step>,
    /// A thin wall's footprint [x0, y0, x1, y1].
    pub fp: Option<[f64; 4]>,
    pub rim: [bool; 4],
    pub walked: bool,
    pub seed: i64,
    /// Per face: whether each upright edge (left, right) is inked.
    pub ends: Vec<[bool; 2]>,
}

/// buildSolid's model.
#[derive(Clone, Debug, PartialEq)]
pub struct SolidModel {
    pub cell: f64,
    pub slabs: Vec<Slab>,
    pub flat: Vec<FlatCell>,
    pub cols: Vec<Col>,
    pub y_min: f64,
    pub y_max: f64,
    pub count: usize,
    /// The drawn floor on the field's own grid (rows with +Z).
    pub shown: Vec<u8>,
    pub classified: Classified,
}

/// buildSolid: one sheet of the level as solid cells; `classified` a kept classification (the turn-free half).
pub fn build_solid(
    field: Option<&LevelField>,
    storeys: &[usize],
    opts: &SolidOpts,
    classified: Option<Classified>,
) -> Option<SolidModel> {
    let field = field?;
    let cls = classified.unwrap_or_else(|| classify_solid(field, storeys, opts));
    Some(shape_solid(field, cls, opts))
}

/// classifySolid: floor, sight, walls.
pub fn classify_solid(field: &LevelField, storeys: &[usize], opts: &SolidOpts) -> Classified {
    let (w, h, cell) = (field.w, field.h, field.cell);
    let rise = opts.rise.unwrap_or(solid::WALL_RISE);
    let want: HashSet<i64> = storeys.iter().map(|&s| s as i64).collect();
    let n_cells = w * h;
    let mut kind = vec![K_NONE; n_cells];
    let mut unseen = vec![0u8; n_cells];
    let mut pass = vec![0u8; n_cells];
    let mut walked = vec![0u8; n_cells];
    let mut top = vec![f64::NEG_INFINITY; n_cells];
    let mut base = vec![0.0; n_cells];
    let at = |c: i64, r: i64| -> Option<usize> {
        (c >= 0 && r >= 0 && (c as usize) < w && (r as usize) < h).then(|| r as usize * w + c as usize)
    };
    let (mut y_min, mut y_max) = (f64::INFINITY, f64::NEG_INFINITY);

    // which surface is the floor: seeded at its storey's height, grown across a climbable rise
    let mut cand: Vec<Vec<(f64, i32)>> = vec![Vec::new(); n_cells];
    let mut hh = vec![f64::NAN; n_cells];
    let mut row_at = vec![-1i32; n_cells];
    let mut seed_q = Vec::new();
    for gz in 0..h {
        let r = h - 1 - gz;
        for gx in 0..w {
            let k = gz * w + gx;
            let i = r * w + gx;
            for e in field.start[k] as usize..field.start[k + 1] as usize {
                let st = field.storey[e] as i64;
                if !want.contains(&st) {
                    continue;
                }
                let ye = field.y[e];
                cand[i].push((ye, field.row[e]));
                let at_storey =
                    opts.storey_y.is_none_or(|sy| sy.get(st as usize).is_some_and(|&s| (ye - s).abs() <= STOREY_NEAR));
                // the JS's `!(H[i] <= y)`: unset (NaN) or higher
                if at_storey && (hh[i].is_nan() || hh[i] > ye) {
                    hh[i] = ye;
                    row_at[i] = field.row[e];
                }
            }
            if hh[i].is_finite() {
                seed_q.push(i);
            }
        }
    }
    let mut q = 0;
    while q < seed_q.len() {
        let i = seed_q[q];
        q += 1;
        let (c, r) = ((i % w) as i64, (i / w) as i64);
        for (dc, dr) in DIRS {
            let Some(n) = at(c + dc, r + dr) else { continue };
            if hh[n].is_finite() || cand[n].is_empty() {
                continue;
            }
            let mut best: Option<(f64, i32)> = None;
            for &(sy, srow) in &cand[n] {
                let d = (sy - hh[i]).abs();
                if d <= STAIR_RISE && best.is_none_or(|b| d < (b.0 - hh[i]).abs()) {
                    best = Some((sy, srow));
                }
            }
            if let Some((sy, srow)) = best {
                hh[n] = sy;
                row_at[n] = srow;
                seed_q.push(n);
            }
        }
    }

    // the raster's gaps: a small gap closed all round by floor is floor, at its neighbours' height
    {
        let mut mark = vec![0u8; n_cells];
        for i0 in 0..n_cells {
            if hh[i0].is_finite() || mark[i0] != 0 {
                continue;
            }
            let mut comp = vec![i0];
            mark[i0] = 1;
            let (mut open, mut big, mut lo, mut row_nb) = (false, false, f64::INFINITY, -1);
            let mut q = 0;
            while q < comp.len() {
                let i = comp[q];
                q += 1;
                let (c, r) = ((i % w) as i64, (i / w) as i64);
                for (dc, dr) in DIRS {
                    let Some(n) = at(c + dc, r + dr) else {
                        open = true;
                        continue;
                    };
                    if hh[n].is_finite() {
                        if hh[n] < lo {
                            lo = hh[n];
                            row_nb = row_at[n];
                        }
                        continue;
                    }
                    if mark[n] == 0 {
                        mark[n] = 1;
                        comp.push(n);
                    }
                }
                if comp.len() > solid::HOLE {
                    big = true;
                }
            }
            if open || big || !lo.is_finite() {
                continue;
            }
            for &i in &comp {
                hh[i] = lo;
                row_at[i] = row_nb;
            }
        }
    }

    // what the player has seen: sight lines from each spot stood on, stopped by rock or an unclimbable rise
    let mut near: Option<Vec<u8>> = None;
    if let Some(trail) = opts.trail {
        let mut nr = vec![0u8; n_cells];
        let cell_of = |wx: f64, wz: f64| -> Option<usize> {
            let gx = ((wx - field.x0) / cell).floor();
            let gz = ((wz - field.z0) / cell).floor();
            (gx >= 0.0 && gz >= 0.0 && (gx as usize) < w && (gz as usize) < h)
                .then(|| (h - 1 - gz as usize) * w + gx as usize)
        };
        let mut from = vec![0u8; n_cells];
        let (rays, reach, step_l) = (solid::RAYS, solid::SIGHT / cell, 0.5);
        let dirs: Vec<(f64, f64)> = (0..rays)
            .map(|k| {
                let a = k as f64 / rays as f64 * std::f64::consts::PI * 2.0;
                (a.cos() * step_l, a.sin() * step_l)
            })
            .collect();
        for &[wx, wy, wz] in trail {
            let Some(i0) = cell_of(wx, wz) else { continue };
            if from[i0] != 0 || !hh[i0].is_finite() || (hh[i0] - wy).abs() > solid::TRAIL_RISE {
                continue;
            }
            from[i0] = 1;
            nr[i0] = 1;
            let (c0, r0) = (i0 % w, i0 / w);
            for &(dx, dy) in &dirs {
                let (mut x, mut y, mut prev) = (c0 as f64 + 0.5, r0 as f64 + 0.5, i0);
                // the JS's `for (t = stepL; t <= reach; t += stepL)`
                let steps = (reach / step_l).floor() as usize;
                for _ in 0..steps {
                    x += dx;
                    y += dy;
                    let Some(n) = at(x.floor() as i64, y.floor() as i64) else { break };
                    if n == prev {
                        continue;
                    }
                    if !hh[n].is_finite() || (hh[n] - hh[prev]).abs() > STAIR_RISE {
                        break;
                    }
                    let (pc, pr, nc, nrr) = (prev % w, prev / w, n % w, n / w);
                    if pc != nc && pr != nrr {
                        let s1 = at(nc as i64, pr as i64).filter(|&s| hh[s].is_finite());
                        let s2 = at(pc as i64, nrr as i64).filter(|&s| hh[s].is_finite());
                        if s1.is_none() && s2.is_none() {
                            break;
                        }
                    }
                    nr[n] = 1;
                    prev = n;
                }
            }
        }
        let fill: Vec<usize> = (0..n_cells)
            .filter(|&i| nr[i] == 0 && hh[i].is_finite())
            .filter(|&i| {
                let (c, r) = ((i % w) as i64, (i / w) as i64);
                DIRS.iter().filter(|(dc, dr)| at(c + dc, r + dr).is_some_and(|n| nr[n] != 0)).count() >= 3
            })
            .collect();
        for i in fill {
            nr[i] = 1;
        }
        near = Some(nr);
    }

    for i in 0..n_cells {
        if !hh[i].is_finite() {
            continue;
        }
        let ri = row_at[i];
        let row_ok = |m: Option<&[u8]>| m.is_none_or(|m| ri >= 0 && m.get(ri as usize).is_some_and(|&v| v != 0));
        let shown = row_ok(opts.revealed) && near.as_ref().is_none_or(|n| n[i] == 1);
        if !shown {
            unseen[i] = 1;
            continue;
        }
        kind[i] = K_FLOOR;
        top[i] = hh[i];
        base[i] = hh[i];
        if opts.walked.is_some_and(|m| ri >= 0 && m.get(ri as usize).is_some_and(|&v| v != 0)) {
            walked[i] = 1;
        }
        y_min = y_min.min(hh[i]);
        y_max = y_max.max(hh[i]);
    }
    for &k in opts.pass.into_iter().flatten() {
        let (gx, gz) = (k % w, k / w);
        if gz < h {
            pass[(h - 1 - gz) * w + gx] = 1;
        }
    }
    // the walls: rock that touches revealed floor, cut a rise above the highest floor it touches
    for r in 0..h as i64 {
        for c in 0..w as i64 {
            let i = r as usize * w + c as usize;
            if kind[i] != K_NONE || unseen[i] != 0 || pass[i] != 0 {
                continue;
            }
            let mut m = f64::NEG_INFINITY;
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if let Some(n) = at(c + dc, r + dr) {
                        if kind[n] == K_FLOOR && top[n] > m {
                            m = top[n];
                        }
                    }
                }
            }
            if m > f64::NEG_INFINITY {
                kind[i] = K_WALL;
                base[i] = m;
                top[i] = m + rise;
            }
        }
    }
    // close the seams: rock held between two walls is wall
    for _ in 0..2 {
        for r in 1..h.saturating_sub(1) {
            for c in 1..w.saturating_sub(1) {
                let i = r * w + c;
                if kind[i] != K_NONE || unseen[i] != 0 || pass[i] != 0 {
                    continue;
                }
                let (nn, ns, ne, nw) = (i - w, i + w, i + 1, i - 1);
                let is_w = |n: usize| kind[n] == K_WALL;
                if (is_w(nn) && is_w(ns)) || (is_w(ne) && is_w(nw)) {
                    let ns_: Vec<usize> = [nn, ns, ne, nw].into_iter().filter(|&n| is_w(n)).collect();
                    kind[i] = K_WALL;
                    top[i] = ns_.iter().map(|&n| top[n]).fold(f64::NEG_INFINITY, f64::max);
                    base[i] = ns_.iter().map(|&n| base[n]).fold(f64::NEG_INFINITY, f64::max);
                }
            }
        }
    }
    Classified { kind, top, base, unseen, pass, walked, y_min, y_max }
}

/// shapeSolid: the cutaway for `opts.cut_yaw`, then the slabs, the floor and what stands.
fn shape_solid(field: &LevelField, cls: Classified, opts: &SolidOpts) -> SolidModel {
    let (w, h, cell) = (field.w, field.h, field.cell);
    let n_cells = w * h;
    let at = |c: i64, r: i64| -> Option<usize> {
        (c >= 0 && r >= 0 && (c as usize) < w && (r as usize) < h).then(|| r as usize * w + c as usize)
    };
    let base = &cls.base;
    let mut top = cls.top.clone();
    let mut kind = cls.kind.clone();
    let is_f = |c: i64, r: i64| at(c, r).is_some_and(|n| cls.kind[n] == K_FLOOR);
    let mut fx0 = vec![0.0; n_cells];
    let mut fy0 = vec![0.0; n_cells];
    let mut fx1 = vec![cell; n_cells];
    let mut fy1 = vec![cell; n_cells];
    // thin walls: a strip against the floor it faces; rock touching no floor is not drawn
    {
        let t = cell.min(solid::WALL_THICK);
        for r in 0..h as i64 {
            for c in 0..w as i64 {
                let i = r as usize * w + c as usize;
                if kind[i] != K_WALL {
                    continue;
                }
                let (we, ea, no, so) = (is_f(c - 1, r), is_f(c + 1, r), is_f(c, r - 1), is_f(c, r + 1));
                let (mut sx, mut sy) = (0i64, 0i64);
                if we || ea || no || so {
                    if (we || ea) && (no || so) {
                    } else if we != ea {
                        sx = if we { -1 } else { 1 };
                    } else if no != so {
                        sy = if no { -1 } else { 1 };
                    }
                } else {
                    let diag: Vec<(i64, i64)> = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
                        .into_iter()
                        .filter(|(dc, dr)| is_f(c + dc, r + dr))
                        .collect();
                    if diag.is_empty() {
                        kind[i] = K_NONE;
                        continue;
                    }
                    if diag.iter().all(|d| d.0 == diag[0].0) {
                        sx = diag[0].0;
                    }
                    if diag.iter().all(|d| d.1 == diag[0].1) {
                        sy = diag[0].1;
                    }
                }
                if sx < 0 {
                    fx1[i] = t;
                } else if sx > 0 {
                    fx0[i] = cell - t;
                }
                if sy < 0 {
                    fy1[i] = t;
                } else if sy > 0 {
                    fy0[i] = cell - t;
                }
            }
        }
    }
    // the cutaway: a wall with floor behind it, seen from the turn, is cut down to a kerb
    if let Some(cy_) = opts.cut_yaw.filter(|y| y.is_finite()) {
        let (s_y, c_y) = (cy_.sin(), cy_.cos());
        let mut lowered = Vec::new();
        for r in 0..h as i64 {
            for c in 0..w as i64 {
                let i = r as usize * w + c as usize;
                if kind[i] != K_WALL {
                    continue;
                }
                let mut hides = false;
                'n: for dr in -1i64..=1 {
                    for dc in -1i64..=1 {
                        if dc == 0 && dr == 0 {
                            continue;
                        }
                        let Some(n) = at(c + dc, r + dr) else { continue };
                        if kind[n] != K_FLOOR {
                            continue;
                        }
                        let away = -(dc as f64 * s_y + dr as f64 * c_y) / (dc as f64).hypot(dr as f64);
                        if away > solid::CUT_FACING {
                            hides = true;
                            break 'n;
                        }
                    }
                }
                if hides {
                    lowered.push(i);
                }
            }
        }
        for i in lowered {
            top[i] = base[i] + solid::CUT_RISE;
        }
    }
    let (px0, py0) = (opts.plan_x0, opts.plan_y0);
    let solid_at = |n: Option<usize>| n.is_some_and(|n| kind[n] != K_NONE);
    let open_at = |n: Option<usize>| n.is_some_and(|n| cls.unseen[n] == 1 || cls.pass[n] == 1);

    // the cut under the floor
    struct Run {
        d: usize,
        open: bool,
        y: f64,
        ins: f64,
        a0: f64,
        a1: f64,
        c: usize,
        r: usize,
        len: usize,
    }
    let mut runs: Vec<Run> = Vec::new();
    for (d, &(dc, dr)) in DIRS.iter().enumerate() {
        let along_c = dr != 0;
        let (outer, inner) = if along_c { (h, w) } else { (w, h) };
        for o in 0..outer {
            let mut run: Option<Run> = None;
            for q in 0..=inner {
                let (mut edge, mut op, mut lvl, mut ins, mut a0, mut a1) = (false, false, 0.0, 0.0, 0.0, cell);
                if q < inner {
                    let (c, r) = if along_c { (q, o) } else { (o, q) };
                    let i = r * w + c;
                    if kind[i] != K_NONE {
                        let n = at(c as i64 + dc, r as i64 + dr);
                        if !solid_at(n) {
                            edge = true;
                            op = open_at(n);
                            lvl = if kind[i] == K_FLOOR { top[i] } else { base[i] };
                            ins = match d {
                                0 => fy0[i],
                                2 => cell - fy1[i],
                                1 => cell - fx1[i],
                                _ => fx0[i],
                            };
                            a0 = if along_c { fx0[i] } else { fy0[i] };
                            a1 = if along_c { fx1[i] } else { fy1[i] };
                        }
                    }
                }
                if let Some(rn) = run.as_ref() {
                    if !edge
                        || op != rn.open
                        || (lvl - rn.y).abs() > solid::FLAT
                        || ins != rn.ins
                        || a0 > 0.0
                        || rn.a1 < cell
                    {
                        runs.push(run.take().expect("a run"));
                    }
                }
                if edge && run.is_none() {
                    let (c, r) = if along_c { (q, o) } else { (o, q) };
                    run = Some(Run { d, open: op, y: lvl, ins, a0, a1: cell, c, r, len: 0 });
                }
                if edge {
                    let rn = run.as_mut().expect("a run");
                    rn.len += 1;
                    rn.a1 = a1;
                }
            }
        }
    }
    let slabs = runs
        .into_iter()
        .map(|s| {
            let l = (s.len as f64 - 1.0) * cell + s.a1 - s.a0;
            let (cx, cy) = (px0 + s.c as f64 * cell, py0 + s.r as f64 * cell);
            let (x0, y0, x1, y1) = match s.d {
                0 => (cx + s.a0, cy + s.ins, cx + s.a0 + l, cy + s.ins),
                2 => (cx + s.a0, cy + cell - s.ins, cx + s.a0 + l, cy + cell - s.ins),
                1 => (cx + cell - s.ins, cy + s.a0, cx + cell - s.ins, cy + s.a0 + l),
                _ => (cx + s.ins, cy + s.a0, cx + s.ins, cy + s.a0 + l),
            };
            Slab { d: s.d, open: s.open, y: s.y, x0, y0, x1, y1, nx: DIRS[s.d].0 as f64, ny: DIRS[s.d].1 as f64 }
        })
        .collect();

    // the ramps: a floor cell a climbable rise over a floor neighbour slopes down to it
    let mut step_of: Vec<Option<Step>> = vec![None; n_cells];
    for r in 0..h as i64 {
        for c in 0..w as i64 {
            let i = r as usize * w + c as usize;
            if kind[i] != K_FLOOR {
                continue;
            }
            let mut step: Option<Step> = None;
            for (d, &(dc, dr)) in DIRS.iter().enumerate() {
                let Some(n) = at(c + dc, r + dr).filter(|&n| kind[n] == K_FLOOR) else { continue };
                let drop = top[i] - top[n];
                if drop > solid::FLAT && drop <= STAIR_RISE && step.is_none_or(|s| drop > s.drop) {
                    step = Some(Step { d, drop });
                }
            }
            step_of[i] = step;
        }
    }
    // ...and a wall beside a ramp running along it slopes with it
    for r in 0..h as i64 {
        for c in 0..w as i64 {
            let i = r as usize * w + c as usize;
            if kind[i] != K_WALL {
                continue;
            }
            let mut best: Option<usize> = None;
            for &(dc, dr) in &DIRS {
                if let Some(n) = at(c + dc, r + dr).filter(|&n| kind[n] == K_FLOOR) {
                    if best.is_none_or(|b| top[n] > top[b]) {
                        best = Some(n);
                    }
                }
            }
            let Some(best) = best else { continue };
            let Some(st) = step_of[best] else { continue };
            let bc = (best % w) as i64;
            let side_x = bc != c;
            if (side_x && st.d % 2 == 1) || (!side_x && st.d % 2 == 0) {
                continue;
            }
            let lift = top[i] - base[i];
            top[i] = top[best] + lift;
            step_of[i] = Some(st);
        }
    }

    // flat floor in one pass; everything else stands
    let mut flat = Vec::new();
    let mut cols = Vec::new();
    for r in 0..h as i64 {
        for c in 0..w as i64 {
            let i = r as usize * w + c as usize;
            if kind[i] == K_NONE {
                continue;
            }
            let mut faces = Vec::new();
            for (d, &(dc, dr)) in DIRS.iter().enumerate() {
                let n = at(c + dc, r + dr);
                if solid_at(n) {
                    let n = n.expect("solid");
                    if top[n] < top[i] - solid::FLAT {
                        faces.push(Face { d, bottom: top[n] });
                    }
                } else if kind[i] == K_WALL {
                    faces.push(Face { d, bottom: base[i] });
                }
            }
            let (x, yy) = (px0 + c as f64 * cell, py0 + r as f64 * cell);
            if kind[i] == K_FLOOR && faces.is_empty() {
                let seed = ((c * 73856093) ^ (r * 19349663)) as i32 as i64;
                flat.push(FlatCell { x, y: yy, top: top[i], walked: cls.walked[i] != 0, seed });
                continue;
            }
            let same = |d: usize| {
                at(c + DIRS[d].0, r + DIRS[d].1)
                    .is_some_and(|n| kind[n] == kind[i] && (top[n] - top[i]).abs() < solid::FLAT)
            };
            let fp = (kind[i] == K_WALL).then(|| [x + fx0[i], yy + fy0[i], x + fx1[i], yy + fy1[i]]);
            let seed = (((c as i32).wrapping_mul(83492791)) ^ ((r as i32).wrapping_mul(2654435761u32 as i32))) as i64;
            cols.push(Col {
                x,
                y: yy,
                k: kind[i],
                top: top[i],
                faces,
                step: step_of[i],
                fp,
                rim: [!same(0), !same(1), !same(2), !same(3)],
                walked: cls.walked[i] != 0,
                seed,
                ends: Vec::new(),
            });
        }
    }
    // a face's upright edge is inked only where the face turns or stops
    let key = |x: f64, y: f64| (x.to_bits(), y.to_bits());
    let col_at: HashMap<(u64, u64), usize> = cols.iter().enumerate().map(|(k, q)| (key(q.x, q.y), k)).collect();
    let ends: Vec<Vec<[bool; 2]>> = cols
        .iter()
        .map(|q| {
            q.faces
                .iter()
                .map(|f| {
                    let (dx, dy) = (DIRS[f.d].0 as f64, DIRS[f.d].1 as f64);
                    [(-dy, dx), (dy, -dx)].map(|(tx, ty)| {
                        let nb = col_at.get(&key(q.x + tx * cell, q.y + ty * cell)).map(|&k| &cols[k]);
                        match nb {
                            None => true,
                            Some(nb) if (nb.top - q.top).abs() > solid::FLAT => true,
                            Some(nb) => {
                                !nb.faces.iter().any(|g| g.d == f.d && (g.bottom - f.bottom).abs() < solid::FLAT)
                            }
                        }
                    })
                })
                .collect()
        })
        .collect();
    for (q, e) in cols.iter_mut().zip(ends) {
        q.ends = e;
    }
    let mut shown = vec![0u8; n_cells];
    for (i, _) in kind.iter().enumerate().filter(|(_, &k)| k == K_FLOOR) {
        let (c, r) = (i % w, i / w);
        shown[(h - 1 - r) * w + c] = 1;
    }
    let count = flat.len() + cols.len();
    SolidModel { cell, slabs, flat, cols, y_min: cls.y_min, y_max: cls.y_max, count, shown, classified: cls }
}

/// rowMaskOf: the per-row mask of the rows whose keys are in `keys`.
pub fn row_mask_of<'a>(
    key_index: &HashMap<String, usize>,
    count: usize,
    keys: Option<impl IntoIterator<Item = &'a String>>,
) -> Vec<u8> {
    let mut m = vec![0u8; count];
    for k in keys.into_iter().flatten() {
        if let Some(&i) = key_index.get(k) {
            if i < count {
                m[i] = 1;
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field of `w` x `h` cells, one surface at height 0 on storey 0 wherever `floor(gx, gz)`.
    fn field(w: usize, h: usize, floor: impl Fn(usize, usize) -> Option<f64>) -> LevelField {
        let (mut start, mut y, mut storey, mut row) = (vec![0], vec![], vec![], vec![]);
        for gz in 0..h {
            for gx in 0..w {
                if let Some(v) = floor(gx, gz) {
                    y.push(v);
                    storey.push(0);
                    row.push(0);
                }
                start.push(y.len() as i32);
            }
        }
        let count = y.len();
        LevelField { w, h, cell: 1.0, x0: 0.0, z0: 0.0, start, y, storey, row, count }
    }

    #[test]
    fn a_room_is_floor_walled_round() {
        // a 3 x 3 room in a 5 x 5 field
        let f = field(5, 5, |x, z| ((1..=3).contains(&x) && (1..=3).contains(&z)).then_some(0.0));
        let m = build_solid(Some(&f), &[0], &SolidOpts { storey_y: Some(&[0.0]), ..Default::default() }, None)
            .expect("a model");
        let c = &m.classified;
        assert_eq!(c.kind.iter().filter(|&&k| k == K_FLOOR).count(), 9);
        assert_eq!(c.kind.iter().filter(|&&k| k == K_WALL).count(), 16, "the ring round it");
        assert_eq!(c.top[0], solid::WALL_RISE);
        assert_eq!(m.flat.len(), 9, "nothing lower beside the floor");
        assert_eq!(m.shown.iter().filter(|&&v| v != 0).count(), 9);
        // the corners touch the room only diagonally: drawn as whole-cell posts hugging it
        assert!(m.cols.iter().all(|q| q.k == K_WALL && q.fp.is_some()));
        assert!(!m.slabs.is_empty());
    }

    #[test]
    fn a_one_cell_gap_is_filled_and_a_cut_lowers_the_near_wall() {
        let f =
            field(5, 5, |x, z| ((1..=3).contains(&x) && (1..=3).contains(&z) && !(x == 2 && z == 2)).then_some(0.0));
        let opts = SolidOpts { cut_yaw: Some(0.0), ..Default::default() };
        let m = build_solid(Some(&f), &[0], &opts, None).unwrap();
        assert_eq!(m.classified.kind[2 * 5 + 2], K_FLOOR, "the raster's hole");
        // looking north (yaw 0: away is -y), the south wall has floor north of it: cut to a kerb
        let south = m.cols.iter().find(|q| q.x == 2.0 && q.y == 4.0).unwrap();
        assert_eq!(south.top, solid::CUT_RISE);
        let north = m.cols.iter().find(|q| q.x == 2.0 && q.y == 0.0).unwrap();
        assert_eq!(north.top, solid::WALL_RISE);
    }

    #[test]
    fn an_unrevealed_row_is_unseen_and_unwalled() {
        let f = field(3, 3, |x, z| (x == 1 && z == 1).then_some(0.0));
        let m = build_solid(Some(&f), &[0], &SolidOpts { revealed: Some(&[0]), ..Default::default() }, None).unwrap();
        assert_eq!((m.count, m.classified.unseen[4]), (0, 1));
        let keys: HashMap<String, usize> = [("a".to_string(), 0)].into();
        assert_eq!(row_mask_of(&keys, 2, Some(&vec!["a".to_string()])), vec![1, 0]);
    }
}
