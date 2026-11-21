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

// ── the camera ──

/// ORBIT: where the orbit rests and how far it may go.
pub mod orbit {
    pub const YAW_REST: f64 = -0.62;
    pub const PITCH_REST: f64 = 1.12;
    pub const PITCH_MIN: f64 = 0.2;
    pub const PITCH_MAX: f64 = std::f64::consts::FRAC_PI_2;
    pub const YAW_STEP: f64 = std::f64::consts::FRAC_PI_4;
    pub const PITCH_STEP: f64 = 0.16;
    pub const DRAG_YAW: f64 = 0.008;
    pub const DRAG_PITCH: f64 = 0.006;
    pub const EASE: f64 = 10.0;
}

/// orbitFrame's answer: the turned space for a plan, its corners' extent and the size the window clamps in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrbitFrame {
    pub yaw: f64,
    pub pitch: f64,
    pub c_y: f64,
    pub s_y: f64,
    pub c_p: f64,
    pub s_p: f64,
    pub mx: f64,
    pub my: f64,
    pub umin: f64,
    pub vmin: f64,
    pub width: f64,
    pub height: f64,
}

/// orbitFrame(planW, planH, yaw, pitch).
pub fn orbit_frame(plan_w: f64, plan_h: f64, yaw: f64, pitch: f64) -> OrbitFrame {
    let (c_y, s_y, c_p, s_p) = (yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin());
    let (mx, my) = (plan_w / 2.0, plan_h / 2.0);
    let (mut umin, mut umax, mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for (a, b) in [(-mx, -my), (mx, -my), (mx, my), (-mx, my)] {
        let u = a * c_y - b * s_y;
        let v = (a * s_y + b * c_y) * s_p;
        umin = umin.min(u);
        umax = umax.max(u);
        vmin = vmin.min(v);
        vmax = vmax.max(v);
    }
    vmin -= (solid::WALL_RISE + 1.0) * c_p;
    vmax += (solid::SLAB + solid::RAG + 1.0) * c_p;
    OrbitFrame {
        yaw,
        pitch,
        c_y,
        s_y,
        c_p,
        s_p,
        mx,
        my,
        umin,
        vmin,
        width: (umax - umin).max(1.0),
        height: (vmax - vmin).max(1.0),
    }
}

/// toSheet: the sheet-space point of plan point (px, py) at height `y` over the ground `y0`.
pub fn to_sheet(fr: &OrbitFrame, px: f64, py: f64, y: f64, y0: f64) -> [f64; 2] {
    let (a, b) = (px - fr.mx, py - fr.my);
    let u = a * fr.c_y - b * fr.s_y;
    let r = a * fr.s_y + b * fr.c_y;
    [u - fr.umin, r * fr.s_p - (y - y0) * fr.c_p - fr.vmin]
}

/// fromSheet: ...and back, onto the ground plane.
pub fn from_sheet(fr: &OrbitFrame, u: f64, v: f64) -> [f64; 2] {
    let u = u + fr.umin;
    let sp = if fr.s_p >= 0.0 { fr.s_p.max(0.2) } else { fr.s_p.min(-0.2) };
    let r = (v + fr.vmin) / sp;
    [u * fr.c_y + r * fr.s_y + fr.mx, -u * fr.s_y + r * fr.c_y + fr.my]
}

/// The window's flat view: its origin in sheet space and its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub ox: f64,
    pub oy: f64,
    pub scale: f64,
}

/// makeCamera: one paint's camera. `p` answers paper pixels; `depth` grows toward the eye; `face` how much a
/// plan-direction normal faces the eye and how much light it takes (from the page's upper left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub fr: OrbitFrame,
    pub view: View,
    pub y0: f64,
}

impl Camera {
    pub fn new(fr: OrbitFrame, view: View, y0: f64) -> Camera {
        Camera { fr, view, y0 }
    }
    pub fn scale(&self) -> f64 {
        self.view.scale
    }
    pub fn p(&self, px: f64, py: f64, y: f64) -> [f64; 2] {
        let f = &self.fr;
        let (a, b) = (px - f.mx, py - f.my);
        let s = self.view.scale;
        [
            (a * f.c_y - b * f.s_y - f.umin - self.view.ox) * s,
            ((a * f.s_y + b * f.c_y) * f.s_p - (y - self.y0) * f.c_p - f.vmin - self.view.oy) * s,
        ]
    }
    pub fn depth(&self, px: f64, py: f64, y: f64) -> f64 {
        let f = &self.fr;
        ((px - f.mx) * f.s_y + (py - f.my) * f.c_y) * f.c_p + (y - self.y0) * f.s_p
    }
    /// (facing, lit)
    pub fn face(&self, nx: f64, ny: f64) -> (f64, f64) {
        let f = &self.fr;
        let sx = nx * f.c_y - ny * f.s_y;
        let sz = nx * f.s_y + ny * f.c_y;
        (sz * f.c_p, -0.62 * sx + 0.78 * sz)
    }
}

/// An orbit (automapSheet.js's `orbit`): where it stands and where it is going, and the turn the flat plan left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub yaw: f64,
    pub pitch: f64,
    pub goal_yaw: f64,
    pub goal_pitch: f64,
    pub yaw_before_flat: Option<f64>,
}

impl Default for Orbit {
    fn default() -> Self {
        Orbit {
            yaw: orbit::YAW_REST,
            pitch: orbit::PITCH_REST,
            goal_yaw: orbit::YAW_REST,
            goal_pitch: orbit::PITCH_REST,
            yaw_before_flat: None,
        }
    }
}

impl Orbit {
    /// easeOrbit: toward the goal over `dt` s, the short way round.
    pub fn ease(&mut self, dt: f64) {
        let k = (if dt.is_finite() { dt } else { 0.0 } * orbit::EASE).min(1.0);
        let dy = self.goal_yaw - self.yaw;
        let dy = dy.sin().atan2(dy.cos());
        self.yaw = if dy.abs() < 1e-4 { self.goal_yaw } else { self.yaw + dy * k };
        let dp = self.goal_pitch - self.pitch;
        self.pitch = if dp.abs() < 1e-4 { self.goal_pitch } else { self.pitch + dp * k };
    }
    /// The sheet's turn and tilt keys (automapSheet.js: Q/E a step round, R/F a tilt, a right-drag both).
    pub fn turn(&mut self, steps: f64) {
        self.goal_yaw += steps * orbit::YAW_STEP;
    }
    pub fn tilt(&mut self, steps: f64) {
        self.goal_pitch = (self.goal_pitch + steps * orbit::PITCH_STEP).clamp(orbit::PITCH_MIN, orbit::PITCH_MAX);
    }
    pub fn drag(&mut self, dx: f64, dy: f64) {
        self.goal_yaw += dx * orbit::DRAG_YAW;
        self.goal_pitch = (self.goal_pitch + dy * orbit::DRAG_PITCH).clamp(orbit::PITCH_MIN, orbit::PITCH_MAX);
    }
    /// Whether the orbit is (going) straight down: the flat plan.
    pub fn flat(&self) -> bool {
        self.goal_pitch >= orbit::PITCH_MAX - 1e-3
    }
    /// toggleFlat: to the flat plan, north up; back in the round to the turn it had.
    pub fn toggle_flat(&mut self) {
        if self.flat() {
            self.goal_pitch = orbit::PITCH_REST;
            if let Some(y) = self.yaw_before_flat.take() {
                self.goal_yaw = y;
            }
        } else {
            self.yaw_before_flat = Some(self.goal_yaw);
            self.goal_pitch = orbit::PITCH_MAX;
            let tau = 2.0 * std::f64::consts::PI;
            self.goal_yaw = (self.goal_yaw / tau).round() * tau;
        }
    }
    /// pressButton's turn and tilt half (the floors and Back to you are the sheet's).
    pub fn press(&mut self, id: &str) -> bool {
        match id {
            "turnLeft" => self.turn(-1.0),
            "turnRight" => self.turn(1.0),
            "tiltUp" => self.tilt(1.0),
            "tiltDown" => self.tilt(-1.0),
            "flat" => self.toggle_flat(),
            _ => return false,
        }
        true
    }
    pub fn moving(&self) -> bool {
        (self.goal_yaw - self.yaw).abs() > 1e-4 || (self.goal_pitch - self.pitch).abs() > 1e-4
    }
}

/// headingOnPaper: a plan heading (0 north, up the plan) as the same heading on the paper of a turned sheet.
pub fn heading_on_paper(project: impl Fn(f64, f64) -> [f64; 2], px: f64, py: f64, yaw: f64) -> f64 {
    let [x, y] = project(px, py);
    let [ax, ay] = project(px + yaw.sin(), py - yaw.cos());
    (ax - x).atan2(-(ay - y))
}

/// ORBIT_BUTTONS: the orbit controls along the paper's foot.
pub const ORBIT_BUTTONS: [(&str, &str); 8] = [
    ("turnLeft", "Turn left (Q)"),
    ("turnRight", "Turn right (E)"),
    ("tiltUp", "Tilt toward top-down (R)"),
    ("tiltDown", "Tilt toward side view (F)"),
    ("floorUp", "Up a floor (PgUp)"),
    ("floorDown", "Down a floor (PgDn)"),
    ("flat", "Flat plan or 3D (P)"),
    ("home", "Back to you (Home)"),
];
pub const BUTTON_R: f64 = 13.0;

/// One laid button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrbitButton {
    pub id: &'static str,
    pub tip: &'static str,
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// orbitButtonsLayout: a row along the paper's foot, centred between the hands ([x0, x1] each).
pub fn orbit_buttons_layout(paper_w: f64, paper_h: f64, hands: &[[f64; 2]]) -> Vec<OrbitButton> {
    let r = BUTTON_R;
    let gap = 2.0 * r + 7.0;
    let (mut x0, mut x1) = (0.0f64, paper_w);
    for h in hands {
        if h[1] < paper_w / 2.0 {
            x0 = x0.max(h[1]);
        } else {
            x1 = x1.min(h[0]);
        }
    }
    let mid = (x0 + x1) / 2.0;
    let y = paper_h - r - 10.0;
    let first = mid - (ORBIT_BUTTONS.len() as f64 - 1.0) * gap / 2.0;
    ORBIT_BUTTONS
        .iter()
        .enumerate()
        .map(|(i, &(id, tip))| OrbitButton { id, tip, x: first + i as f64 * gap, y, r })
        .collect()
}

/// orbitButtonHit.
pub fn orbit_button_hit(layout: &[OrbitButton], px: f64, py: f64) -> Option<&OrbitButton> {
    layout.iter().find(|b| (px - b.x).powi(2) + (py - b.y).powi(2) <= (b.r + 3.0).powi(2))
}

// ── the hand and the painters ──

use crate::canvas::{Canvas, Pt, Rgba};
use crate::ink::{rgba, INK_RGB};

/// wob: a wobble that belongs to the world point, so a line keeps its shape as the sheet turns.
fn wob(amp: f64, x: f64, y: f64, z: f64, s: f64) -> (f64, f64) {
    (
        amp * ((x * 3.1 + z * 1.7 + y * 2.3 + s).sin() * 0.55
            + (x * 7.3 - z * 5.9 + y * 4.1 + s * 1.9).sin() * 0.3
            + (x * 17.7 + z * 13.1 - y * 9.7 + s * 3.3).sin() * 0.15),
        amp * ((x * 2.3 - z * 3.3 + y * 1.1 + s * 1.3 + 2.0).sin() * 0.55
            + (-x * 6.1 + z * 7.7 + y * 5.3 + s * 2.1).sin() * 0.3
            + (x * 15.3 - z * 19.1 + y * 11.3 + s).sin() * 0.15),
    )
}

/// rag: how deep the slab's ragged underside reaches at (x, z).
fn rag(x: f64, z: f64) -> f64 {
    solid::SLAB
        + solid::RAG
            * (0.35 * (0.5 + 0.5 * (x * 0.9 + z * 0.63).sin())
                + 0.35 * (0.5 + 0.5 * (x * 2.4 - z * 1.8 + 1.3).sin())
                + 0.3 * (0.5 + 0.5 * (x * 5.1 + z * 3.9).sin()))
}

/// rnd: the JS's xorshift, 0..1 in steps of 1/10000.
struct Rnd(i32);

impl Rnd {
    fn new(seed: i64) -> Rnd {
        let s = seed as i32;
        Rnd(if s == 0 { 1 } else { s })
    }
    fn next(&mut self) -> f64 {
        let mut s = self.0;
        s ^= s.wrapping_shl(13);
        s ^= ((s as u32) >> 17) as i32;
        s ^= s.wrapping_shl(5);
        self.0 = s;
        ((s as u32) % 10000) as f64 / 10000.0
    }
}

/// The JS's `x | 0`: a double to int32, wrapping.
fn to_i32(v: f64) -> i64 {
    if !v.is_finite() {
        return 0;
    }
    (v.trunc().rem_euclid(4294967296.0) as u32) as i32 as i64
}

/// pens: one storey's pens at `k` of full strength.
struct Pens {
    line: Rgba,
    mid: Rgba,
    soft: Rgba,
    hatch: Rgba,
    hatch_light: Rgba,
    joints: Rgba,
    wash_lit: Rgba,
    wash_dark: Rgba,
    wash_slab: Rgba,
    wash_walked: Rgba,
    wash_top: Rgba,
}

fn pens(k: f64) -> Pens {
    let i = |a: f64| rgba(INK_RGB, a * k);
    Pens {
        line: i(0.92),
        mid: i(0.6),
        soft: i(0.38),
        hatch: i(0.55),
        hatch_light: i(0.32),
        joints: i(0.34),
        wash_lit: i(0.035),
        wash_dark: i(0.13),
        wash_slab: i(0.08),
        wash_walked: i(0.075),
        wash_top: i(0.02),
    }
}

/// A canvas path: its sub-paths.
#[derive(Default)]
struct Path(Vec<Vec<Pt>>);

impl Path {
    fn move_to(&mut self, p: Pt) {
        self.0.push(vec![p]);
    }
    fn line_to(&mut self, p: Pt) {
        match self.0.last_mut() {
            Some(sub) => sub.push(p),
            None => self.0.push(vec![p]),
        }
    }
    fn rings(&self) -> Vec<&[Pt]> {
        self.0.iter().map(|r| r.as_slice()).collect()
    }
}

/// One sheet to ink and its strength.
pub struct Layer<'a> {
    pub model: &'a SolidModel,
    pub strength: f64,
}

/// paintSolidStatic's options: the paper's size, a clear first, and the quick sketch while the sheet turns.
#[derive(Clone, Copy, Debug)]
pub struct PaintOpts {
    pub paper_w: f64,
    pub paper_h: f64,
    pub clear: bool,
    pub draft: bool,
}

/// paintSolidStatic: ink the sheets, lowest first, on a transparent layer laid over the parchment.
pub fn paint_solid_static(cv: &mut Canvas, layers: &[Layer], cam: &Camera, opts: PaintOpts) {
    if opts.clear {
        cv.clear([0.0; 4]);
    }
    if opts.draft {
        paint_solid_draft(cv, layers, cam, opts);
        return;
    }
    let (paper_w, paper_h) = (opts.paper_w, opts.paper_h);
    let s = cam.scale();
    let detail = s >= 6.0;
    let stones = s >= 8.0;
    let amp = if detail { (s * 0.06).clamp(0.3, 0.8) } else { 0.0 };
    let lw = (s * 0.11).clamp(0.7, 1.6);
    let margin = (solid::WALL_RISE + solid::SLAB + solid::RAG + 2.0) * s;
    let on_paper = |x: f64, y: f64| x > -margin && y > -margin && x < paper_w + margin && y < paper_h + margin;
    let p = |x: f64, z: f64, y: f64| -> Pt {
        let [a, b] = cam.p(x, z, y);
        (a, b)
    };
    // seg(x0, y0, z0, x1, y1, z1, sd, move): a trembling line, `y` the height
    #[allow(clippy::too_many_arguments)]
    fn seg(
        path: &mut Path,
        p: &dyn Fn(f64, f64, f64) -> Pt,
        amp: f64,
        s: f64,
        a: [f64; 3],
        b: [f64; 3],
        sd: f64,
        mv: bool,
    ) {
        let (x0, y0, z0) = (a[0], a[1], a[2]);
        let (x1, y1, z1) = (b[0], b[1], b[2]);
        let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2) + (z1 - z0).powi(2)).sqrt();
        let n = if amp > 0.0 { ((len * s / 12.0).ceil()).clamp(1.0, 8.0) as usize } else { 1 };
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let (x, y, z) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t);
            let (xx, yy) = p(x, z, y);
            let (ox, oy) = if amp > 0.0 { wob(amp, x, y, z, sd) } else { (0.0, 0.0) };
            if i == 0 && mv {
                path.move_to((xx + ox, yy + oy));
            } else {
                path.line_to((xx + ox, yy + oy));
            }
        }
    }
    let ring = |pts: &[[f64; 3]]| -> Vec<Pt> { pts.iter().map(|q| p(q[0], q[1], q[2])).collect() };
    let cover = |cv: &mut Canvas, pts: &[[f64; 3]], wash: Option<Rgba>| {
        let r = ring(pts);
        cv.erase_polys(&[&r]);
        if let Some(w) = wash {
            cv.fill_polys(&[&r], w);
        }
    };
    for layer in layers {
        let model = layer.model;
        let t_ = pens(layer.strength);
        let cell = model.cell;
        let ramp_h = |c: &Col, px: f64, pz: f64| -> f64 {
            let st = c.step.expect("a ramp");
            let a = match st.d {
                0 => (pz - c.y) / cell,
                2 => (c.y + cell - pz) / cell,
                1 => (c.x + cell - px) / cell,
                _ => (px - c.x) / cell,
            };
            c.top - st.drop * (1.0 - a.clamp(0.0, 1.0))
        };

        // 1. the cut under each floor, far to near
        let mut slabs: Vec<(&Slab, f64)> =
            model.slabs.iter().map(|q| (q, cam.depth((q.x0 + q.x1) / 2.0, (q.y0 + q.y1) / 2.0, q.y - 0.5))).collect();
        slabs.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (q, _) in slabs {
            let (facing, lit) = cam.face(q.nx, q.ny);
            if facing <= 0.001 {
                continue;
            }
            let (a, b) = (p(q.x0, q.y0, q.y), p(q.x1, q.y1, q.y));
            if !on_paper(a.0, a.1) && !on_paper(b.0, b.1) && !on_paper((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0) {
                continue;
            }
            let len = (q.x1 - q.x0).hypot(q.y1 - q.y0);
            let n = ((len * 1.5).ceil() as usize).max(2);
            let mut top_pts = Vec::new();
            let mut bot_pts = Vec::new();
            for i in 0..=n {
                let t = i as f64 / n as f64;
                let (x, z) = (q.x0 + (q.x1 - q.x0) * t, q.y0 + (q.y1 - q.y0) * t);
                top_pts.push([x, z, q.y]);
                bot_pts.push([x, z, q.y - rag(x, z)]);
            }
            let mut outline = top_pts.clone();
            outline.extend(bot_pts.iter().rev());
            cover(cv, &outline, Some(if q.open { t_.wash_lit } else { t_.wash_slab }));
            if detail {
                let sp = (3.2 / s).max(0.2) * if lit > 0.3 { 1.6 } else { 1.0 };
                let mut rr = Rnd::new(to_i32(q.x0 * 997.0 + q.y0 * 131.0 + q.d as f64 * 7.0));
                let mut path = Path::default();
                let mut u = sp * 0.5;
                while u < len {
                    let t = u / len;
                    let (x, z) = (q.x0 + (q.x1 - q.x0) * t, q.y0 + (q.y1 - q.y0) * t);
                    let b = rag(x, z);
                    let a0 = p(x, z, q.y - 0.05 - rr.next() * 0.15);
                    let a1 = p(x, z, q.y - b * (0.5 + rr.next() * 0.45));
                    path.move_to(a0);
                    path.line_to(a1);
                    u += sp;
                }
                cv.stroke_paths(&path.0, lw * 0.5, if q.open { t_.hatch_light } else { t_.hatch });
            }
            let bottom: Vec<Pt> = bot_pts
                .iter()
                .map(|&[x, z, y]| {
                    let (xx, yy) = p(x, z, y);
                    let (ox, oy) = if amp > 0.0 { wob(amp * 1.4, x, y, z, 5.0) } else { (0.0, 0.0) };
                    (xx + ox, yy + oy)
                })
                .collect();
            cv.stroke(&bottom, lw * 0.85, if q.open { t_.soft } else { t_.mid });
            let mut rim = Path::default();
            seg(&mut rim, &p, amp, s, [q.x0, q.y, q.y0], [q.x1, q.y, q.y1], 1.0, true);
            for sub in &rim.0 {
                if q.open {
                    cv.stroke_dashed(sub, lw, 3.0, 4.0, t_.soft);
                } else {
                    cv.stroke(sub, lw, t_.line);
                }
            }
            let mut ends = Path::default();
            seg(&mut ends, &p, amp, s, [q.x0, q.y, q.y0], [q.x0, q.y - rag(q.x0, q.y0), q.y0], 2.0, true);
            seg(&mut ends, &p, amp, s, [q.x1, q.y, q.y1], [q.x1, q.y - rag(q.x1, q.y1), q.y1], 2.0, true);
            cv.stroke_paths(&ends.0, lw * 0.75, t_.mid);
        }

        // 2. the floor nothing stands above: cut out and washed in one pass, then its flagstones
        let shown: Vec<&FlatCell> = model
            .flat
            .iter()
            .filter(|f| {
                let (x, y) = p(f.x + cell / 2.0, f.y + cell / 2.0, f.top);
                on_paper(x, y)
            })
            .collect();
        let e = 0.02;
        let quad = |f: &FlatCell| -> Vec<Pt> {
            ring(&[
                [f.x - e, f.y - e, f.top],
                [f.x + cell + e, f.y - e, f.top],
                [f.x + cell + e, f.y + cell + e, f.top],
                [f.x - e, f.y + cell + e, f.top],
            ])
        };
        let quads: Vec<Vec<Pt>> = shown.iter().map(|f| quad(f)).collect();
        cv.erase_polys(&quads.iter().map(|q| q.as_slice()).collect::<Vec<_>>());
        let walked: Vec<&[Pt]> =
            shown.iter().zip(&quads).filter(|(f, _)| f.walked).map(|(_, q)| q.as_slice()).collect();
        cv.fill_polys(&walked, t_.wash_walked);
        if stones {
            let mut path = Path::default();
            let (g, cut) = (0.07, 0.12);
            for f in &shown {
                let mut rr = Rnd::new(f.seed);
                let (x0, z0, x1, z1, y) = (f.x + g, f.y + g, f.x + cell - g, f.y + cell - g, f.top);
                let mut j = || (rr.next() - 0.5) * 0.05;
                let pts = [
                    (x0 + cut, z0 + j()),
                    (x1 - cut, z0 + j()),
                    (x1 + j(), z0 + cut),
                    (x1 + j(), z1 - cut),
                    (x1 - cut, z1 + j()),
                    (x0 + cut, z1 + j()),
                    (x0 + j(), z1 - cut),
                    (x0 + j(), z0 + cut),
                ];
                let mut first = (0.0, 0.0);
                for (i, &(u, w2)) in pts.iter().enumerate() {
                    let (xx, yy) = p(u, w2, y);
                    let (ox, oy) = if amp > 0.0 { wob(amp * 0.6, u, y, w2, 9.0) } else { (0.0, 0.0) };
                    if i == 0 {
                        first = (xx + ox, yy + oy);
                        path.move_to(first);
                    } else {
                        path.line_to((xx + ox, yy + oy));
                    }
                }
                path.line_to(first);
                if rr.next() < 0.12 {
                    let u0 = x0 + 0.15 + rr.next() * 0.3;
                    let w0 = z0 + 0.1 + rr.next() * 0.4;
                    path.move_to(p(u0, w0, y));
                    path.line_to(p(u0 + 0.2, w0 + 0.08, y));
                    path.line_to(p(u0 + 0.3, w0 + 0.25, y));
                }
            }
            cv.stroke_paths(&path.0, lw * 0.55, t_.joints);
        }

        // 3. what stands, far to near, each cut out of what is behind it
        let mut cols: Vec<(&Col, f64)> = model
            .cols
            .iter()
            .filter(|c| {
                let (x, y) = p(c.x + cell / 2.0, c.y + cell / 2.0, c.top);
                on_paper(x, y)
            })
            .map(|c| (c, cam.depth(c.x + cell / 2.0, c.y + cell / 2.0, c.top - 0.5)))
            .collect();
        cols.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (c, _) in cols {
            let t = c.top;
            let [x, z, x1, z1] = c.fp.unwrap_or([c.x, c.y, c.x + cell, c.y + cell]);
            let edges = [[(x, z), (x1, z)], [(x1, z), (x1, z1)], [(x1, z1), (x, z1)], [(x, z1), (x, z)]];
            let face_len = |d: usize| if d % 2 == 1 { z1 - z } else { x1 - x };
            for (fi, f) in c.faces.iter().enumerate() {
                let (nx, ny) = (DIRS[f.d].0 as f64, DIRS[f.d].1 as f64);
                let (facing, lit) = cam.face(nx, ny);
                if facing <= 0.001 {
                    continue;
                }
                let [(ax, az), (bx, bz)] = edges[f.d];
                let bot = if f.bottom.is_finite() { f.bottom } else { t - solid::WALL_RISE };
                let ta = if c.step.is_some() { ramp_h(c, ax, az) } else { t };
                let tb = if c.step.is_some() { ramp_h(c, bx, bz) } else { t };
                if c.step.is_some() && ta.max(tb) <= bot + 1e-3 {
                    continue;
                }
                let q = [[ax, az, bot], [bx, bz, bot], [bx, bz, bot.max(tb)], [ax, az, bot.max(ta)]];
                let dark = lit < 0.15;
                cover(cv, &q, Some(if dark { t_.wash_dark } else { t_.wash_lit }));
                if detail {
                    let hgt = t - bot;
                    let sp = (2.8 / s).max(0.16)
                        * if dark {
                            1.0
                        } else if lit > 0.55 {
                            3.0
                        } else {
                            1.8
                        };
                    let mut rr = Rnd::new(to_i32(c.seed as f64 + f.d as f64));
                    let mut path = Path::default();
                    let fl = face_len(f.d);
                    let mut u = sp * (0.3 + rr.next() * 0.5);
                    while u < fl {
                        let k = u / fl;
                        let (px, pz) = (ax + (bx - ax) * k, az + (bz - az) * k);
                        let a0 = p(px, pz, bot + hgt * (0.03 + rr.next() * 0.12));
                        let a1 = p(px, pz, t - hgt * (0.03 + rr.next() * 0.1));
                        path.move_to(a0);
                        path.line_to(a1);
                        u += sp;
                    }
                    cv.stroke_paths(&path.0, lw * 0.5, if dark { t_.hatch } else { t_.hatch_light });
                }
                let mut foot = Path::default();
                seg(&mut foot, &p, amp, s, [ax, bot, az], [bx, bot, bz], 4.0, true);
                cv.stroke_paths(&foot.0, lw * 0.7, t_.mid);
                let ends = c.ends.get(fi).copied().unwrap_or([true, true]);
                let mut up = Path::default();
                if ends[1] {
                    seg(&mut up, &p, amp, s, [ax, bot, az], [ax, bot.max(ta), az], 6.0, true);
                }
                if ends[0] {
                    seg(&mut up, &p, amp, s, [bx, bot, bz], [bx, bot.max(tb), bz], 6.0, true);
                }
                cv.stroke_paths(&up.0, lw * 0.85, t_.line);
            }
            if let Some(st) = c.step {
                // paintTreads: a ramp's sloped face
                let corners: Vec<[f64; 3]> =
                    [(x, z), (x1, z), (x1, z1), (x, z1)].iter().map(|&(px, pz)| [px, pz, ramp_h(c, px, pz)]).collect();
                cover(cv, &corners, Some(if c.k == K_FLOOR && c.walked { t_.wash_walked } else { t_.wash_top }));
                let mut path = Path::default();
                if c.k != K_FLOOR {
                    for e in 0..4 {
                        if !c.rim[e] {
                            continue;
                        }
                        let (a, b) = (corners[e], corners[(e + 1) % 4]);
                        seg(&mut path, &p, amp, s, [a[0], a[2], a[1]], [b[0], b[2], b[1]], 16.0, true);
                    }
                    cv.stroke_paths(&path.0, lw * 1.1, t_.line);
                    continue;
                }
                for b in [0.25, 0.5, 0.75] {
                    let ((p0x, p0z), (p1x, p1z)) = if st.d % 2 == 1 {
                        ((x, z + b * cell), (x + cell, z + b * cell))
                    } else {
                        ((x + b * cell, z), (x + b * cell, z + cell))
                    };
                    seg(
                        &mut path,
                        &p,
                        amp,
                        s,
                        [p0x, ramp_h(c, p0x, p0z), p0z],
                        [p1x, ramp_h(c, p1x, p1z), p1z],
                        14.0,
                        true,
                    );
                }
                cv.stroke_paths(&path.0, lw * 0.5, t_.joints);
                let mut rims = Path::default();
                for e in 0..4 {
                    if e == st.d || !c.rim[e] {
                        continue;
                    }
                    let (a, b) = (corners[e], corners[(e + 1) % 4]);
                    seg(&mut rims, &p, amp, s, [a[0], a[2], a[1]], [b[0], b[2], b[1]], 15.0, true);
                }
                cv.stroke_paths(&rims.0, lw * 0.8, t_.line);
                continue;
            }
            let pad = 0.006;
            let top = [[x - pad, z - pad, t], [x1 + pad, z - pad, t], [x1 + pad, z1 + pad, t], [x - pad, z1 + pad, t]];
            let wash = if c.k == K_FLOOR { c.walked.then_some(t_.wash_walked) } else { Some(t_.wash_top) };
            cover(cv, &top, wash);
            let mut path = Path::default();
            for (d, &[(ax, az), (bx, bz)]) in edges.iter().enumerate() {
                if c.rim[d] {
                    seg(&mut path, &p, amp, s, [ax, t, az], [bx, t, bz], 0.0, true);
                }
            }
            cv.stroke_paths(&path.0, lw * if c.k == K_WALL { 1.1 } else { 0.8 }, t_.line);
        }
    }
}

/// paintSolidDraft: the quick sketch while the sheet turns - each floor a few batched washes and strokes.
fn paint_solid_draft(cv: &mut Canvas, layers: &[Layer], cam: &Camera, opts: PaintOpts) {
    let s = cam.scale();
    let lw = (s * 0.1).clamp(0.7, 1.4);
    let m = (solid::WALL_RISE + 2.0) * s;
    let on = |x: f64, y: f64| x > -m && y > -m && x < opts.paper_w + m && y < opts.paper_h + m;
    let p = |x: f64, z: f64, y: f64| -> Pt {
        let [a, b] = cam.p(x, z, y);
        (a, b)
    };
    let quad =
        |x0: f64, z0: f64, x1: f64, z1: f64, y: f64| vec![p(x0, z0, y), p(x1, z0, y), p(x1, z1, y), p(x0, z1, y)];
    for layer in layers {
        let model = layer.model;
        let t_ = pens(layer.strength);
        let cell = model.cell;
        let mut floor = Path::default();
        for f in &model.flat {
            let (x, y) = p(f.x, f.y, f.top);
            if on(x, y) {
                floor.0.push(quad(f.x, f.y, f.x + cell, f.y + cell, f.top));
            }
        }
        for c in model.cols.iter().filter(|c| c.k == K_FLOOR) {
            let (x, y) = p(c.x, c.y, c.top);
            if on(x, y) {
                floor.0.push(quad(c.x, c.y, c.x + cell, c.y + cell, c.top));
            }
        }
        cv.fill_polys(&floor.rings(), rgba(INK_RGB, 0.05 * layer.strength));
        let mut faces = Path::default();
        let mut rims = Path::default();
        for c in &model.cols {
            let (x, y) = p(c.x, c.y, c.top);
            if !on(x, y) {
                continue;
            }
            let (x, z, t, cs) = (c.x, c.y, c.top, cell);
            let edges = [
                [(x, z), (x + cs, z)],
                [(x + cs, z), (x + cs, z + cs)],
                [(x + cs, z + cs), (x, z + cs)],
                [(x, z + cs), (x, z)],
            ];
            for f in &c.faces {
                if cam.face(DIRS[f.d].0 as f64, DIRS[f.d].1 as f64).0 <= 0.001 {
                    continue;
                }
                let [(ax, az), (bx, bz)] = edges[f.d];
                let bot = if f.bottom.is_finite() { f.bottom } else { t - solid::WALL_RISE };
                faces.0.push(vec![p(ax, az, bot), p(bx, bz, bot), p(bx, bz, t), p(ax, az, t)]);
            }
            for (d, &[(ax, az), (bx, bz)]) in edges.iter().enumerate() {
                if c.rim[d] {
                    rims.0.push(vec![p(ax, az, t), p(bx, bz, t)]);
                }
            }
        }
        cv.fill_polys(&faces.rings(), t_.wash_dark);
        for q in model.slabs.iter().filter(|q| !q.open) {
            let (a, b) = (p(q.x0, q.y0, q.y), p(q.x1, q.y1, q.y));
            if on(a.0, a.1) || on(b.0, b.1) {
                rims.0.push(vec![a, b]);
            }
        }
        cv.stroke_paths(&rims.0, lw, t_.line);
    }
}

/// canvas arc from `a0` to `a1` (anticlockwise when `ccw`), as a polyline.
fn arc_pts(x: f64, y: f64, r: f64, a0: f64, a1: f64, ccw: bool) -> Vec<Pt> {
    let tau = 2.0 * std::f64::consts::PI;
    let mut end = a1;
    if ccw {
        while end > a0 {
            end -= tau;
        }
    } else {
        while end < a0 {
            end += tau;
        }
    }
    let n = ((end - a0).abs() / 0.15).ceil().max(2.0) as usize;
    (0..=n).map(|i| a0 + (end - a0) * i as f64 / n as f64).map(|a| (x + a.cos() * r, y + a.sin() * r)).collect()
}

/// paintOrbitButtons: each button a parchment disc and its glyph. `flat` draws the flat button as "3D" (answered
/// as the word's centre and size: the CPU canvas draws no text); `hover` lifts that button a little.
pub fn paint_orbit_buttons(
    cv: &mut Canvas,
    layout: &[OrbitButton],
    flat: bool,
    hover: Option<&str>,
) -> Option<(f64, f64, f64)> {
    use crate::ink::{pen, HALO_PEN, PARCHMENT_RGB};
    let mut word = None;
    for b in layout {
        let (x, y) = (b.x, b.y);
        let r = b.r * if hover == Some(b.id) { 1.08 } else { 1.0 };
        let g = r * 0.5;
        cv.stroke_circle((x, y), r, 2.0 * HALO_PEN + 1.2, pen::HALO);
        cv.fill_circle((x, y), r, rgba(PARCHMENT_RGB, 0.55));
        cv.stroke_circle((x, y), r, 1.1, pen::LINE);
        let head = |ax: f64, ay: f64, a: f64| -> Vec<Pt> {
            vec![
                (ax + (a + 2.5).cos() * g * 0.55, ay + (a + 2.5).sin() * g * 0.55),
                (ax, ay),
                (ax + (a - 2.5).cos() * g * 0.55, ay + (a - 2.5).sin() * g * 0.55),
            ]
        };
        let mut paths: Vec<Vec<Pt>> = Vec::new();
        let half_pi = std::f64::consts::FRAC_PI_2;
        match b.id {
            "turnLeft" | "turnRight" => {
                let left = b.id == "turnLeft";
                let pi = std::f64::consts::PI;
                let (a0, a1) = if left { (-0.4, pi + 0.2) } else { (pi + 0.4, -0.2) };
                paths.push(arc_pts(x, y + g * 0.1, g, a0, a1, left));
                let (hx, hy) = (x + a1.cos() * g, y + g * 0.1 + a1.sin() * g);
                paths.push(head(hx, hy, a1 + if left { -half_pi } else { half_pi }));
            }
            "tiltUp" | "tiltDown" => {
                let s = if b.id == "tiltUp" { -1.0 } else { 1.0 };
                paths.push(vec![(x - g, y + g * 0.35 * s), (x + g, y - g * 0.35 * s)]);
                paths.push(vec![(x, y - g * 0.2 * s), (x, y - g * 0.95 * s)]);
                paths.push(head(x, y - g * 0.95 * s, if s < 0.0 { half_pi } else { -half_pi }));
            }
            "floorUp" | "floorDown" => {
                let s = if b.id == "floorUp" { -1.0 } else { 1.0 };
                let w = g * 0.5;
                paths.push(vec![
                    (x - g, y + g * 0.7),
                    (x - g + w, y + g * 0.7),
                    (x - g + w, y + g * 0.2),
                    (x - g + 2.0 * w, y + g * 0.2),
                    (x - g + 2.0 * w, y - g * 0.3),
                    (x - g + 3.0 * w, y - g * 0.3),
                ]);
                let tip = y + s * g * 0.75;
                paths.push(vec![(x + g * 0.65, y - s * g * 0.75), (x + g * 0.65, tip)]);
                paths.push(head(x + g * 0.65, tip, if s < 0.0 { -half_pi } else { half_pi }));
            }
            "flat" if flat => word = Some((x, y + 1.0, (r * 0.95).round())),
            "flat" => {
                // a square turned a quarter and squashed: the plan seen from aside
                let k = g * 0.72;
                let q = |px: f64, py: f64| -> Pt {
                    let (c, s) = (std::f64::consts::FRAC_PI_4.cos(), std::f64::consts::FRAC_PI_4.sin());
                    (x + px * c - py * s, y + (px * s + py * c) * 0.62)
                };
                paths.push(vec![q(-k, -k), q(k, -k), q(k, k), q(-k, k), q(-k, -k)]);
                paths.push(vec![q(0.0, -k), q(0.0, k)]);
                paths.push(vec![q(-k, 0.0), q(k, 0.0)]);
            }
            "home" => {
                let arrow = [(x, y - g), (x + g * 0.62, y + g * 0.7), (x, y + g * 0.35), (x - g * 0.62, y + g * 0.7)];
                cv.fill_poly(&arrow, pen::PLAYER);
            }
            _ => {}
        }
        cv.stroke_paths(&paths, 1.3, pen::LINE);
    }
    word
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

    #[test]
    fn the_flat_turn_is_the_plan_and_back() {
        let fr = orbit_frame(10.0, 6.0, 0.0, orbit::PITCH_MAX);
        let [u, v] = to_sheet(&fr, 3.0, 2.0, 0.0, 0.0);
        assert!((u - 3.0).abs() < 1e-9, "at yaw 0 and straight down the plan's x is the sheet's");
        let [px, py] = from_sheet(&fr, u, v);
        assert!((px - 3.0).abs() < 1e-9 && (py - 2.0).abs() < 1e-9);
        let fr = orbit_frame(10.0, 6.0, 0.7, 0.9);
        let [u, v] = to_sheet(&fr, 4.0, 1.0, 0.0, 0.0);
        let [px, py] = from_sheet(&fr, u, v);
        assert!((px - 4.0).abs() < 1e-9 && (py - 1.0).abs() < 1e-9, "a turned sheet maps back too");
        let cam = Camera::new(fr, View { ox: 0.0, oy: 0.0, scale: 2.0 }, 0.0);
        assert_eq!(cam.p(4.0, 1.0, 0.0), [u * 2.0, v * 2.0]);
        assert!(cam.depth(5.0, 3.0, 1.0) > cam.depth(5.0, 3.0, 0.0), "higher is nearer the eye");
    }

    #[test]
    fn the_orbit_eases_the_short_way_and_its_buttons_lie_between_the_hands() {
        let mut o = Orbit { yaw: 3.0, goal_yaw: -3.0, ..Orbit::default() };
        o.ease(0.05);
        assert!(o.yaw > 3.0, "across pi, not back round");
        o.tilt(-100.0);
        assert_eq!(o.goal_pitch, orbit::PITCH_MIN);
        o.goal_yaw = 6.0;
        o.toggle_flat();
        assert!(o.flat() && (o.goal_yaw - 2.0 * std::f64::consts::PI).abs() < 1e-9, "the plan is north up");
        o.toggle_flat();
        assert_eq!((o.goal_yaw, o.goal_pitch), (6.0, orbit::PITCH_REST));
        let l = orbit_buttons_layout(400.0, 300.0, &[[0.0, 100.0], [350.0, 400.0]]);
        assert_eq!(l.len(), 8);
        assert!((l[3].x + l[4].x) / 2.0 - 225.0 < 1e-9);
        assert_eq!(orbit_button_hit(&l, l[6].x + 2.0, l[6].y).map(|b| b.id), Some("flat"));
    }

    #[test]
    fn a_room_inks_its_floor_and_walls_and_the_quick_sketch_too() {
        let f = field(6, 6, |x, z| ((1..=4).contains(&x) && (1..=4).contains(&z)).then_some(0.0));
        let m = build_solid(Some(&f), &[0], &SolidOpts { cut_yaw: Some(orbit::YAW_REST), ..Default::default() }, None)
            .unwrap();
        let fr = orbit_frame(6.0, 6.0, orbit::YAW_REST, orbit::PITCH_REST);
        let cam = Camera::new(fr, View { ox: 0.0, oy: 0.0, scale: 20.0 }, 0.0);
        let (w, h) = ((fr.width * 20.0) as u32, (fr.height * 20.0) as u32);
        let inked = |draft: bool| {
            let mut cv = Canvas::new(w, h);
            let opts = PaintOpts { paper_w: w as f64, paper_h: h as f64, clear: true, draft };
            paint_solid_static(&mut cv, &[Layer { model: &m, strength: 1.0 }], &cam, opts);
            let img = cv.image();
            img.rgba.chunks(4).filter(|p| p[3] > 0).count()
        };
        assert!(inked(false) > 500, "the full drawing inks");
        if let Ok(out) = std::env::var("DFO_SOLID_PNG") {
            let mut cv = Canvas::new(w, h);
            cv.clear(crate::ink::rgba(crate::ink::PARCHMENT_RGB, 1.0));
            let opts = PaintOpts { paper_w: w as f64, paper_h: h as f64, clear: false, draft: false };
            paint_solid_static(&mut cv, &[Layer { model: &m, strength: 1.0 }], &cam, opts);
            let img = cv.image();
            let file = std::fs::File::create(out).unwrap();
            let mut e = png::Encoder::new(file, img.width, img.height);
            e.set_color(png::ColorType::Rgba);
            e.write_header().unwrap().write_image_data(&img.rgba).unwrap();
        }
        assert!(inked(true) > 200, "and the sketch");
        let mut r = Rnd::new(1);
        let a = r.next();
        assert!((0.0..1.0).contains(&a));
        assert_eq!(to_i32(4294967297.0), 1);
    }
}
