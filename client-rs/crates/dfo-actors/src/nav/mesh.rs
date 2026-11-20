//! `src/ai/nav/navmesh.js`: the navmesh foes path on. Colliders are voxelised into a solid heightfield
//! (`build_nav`), opened into a walkable compact field (`build_compact`), cut into regions (`build_regions`),
//! traced into contours (`build_contours`), polygonised (`build_poly_mesh`) and draped on the real surface
//! (`build_poly_mesh_detail`). `find_path` locates both ends, runs A* over the polys and pulls the corridor taut.
//!
//! Numbers follow the JS operation for operation so every waypoint matches bit for bit. The debug-draw faces and
//! the dynamic obstacles (no caller in the game) are not ported.

use crate::shared::{js_round, jsmath, to_i32};
use std::collections::HashMap;

/// The agent the bake is sized for (`AGENT`): metres, voxel sizes `cs` (xz) and `ch` (y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agent {
    pub radius: f64,
    pub height: f64,
    pub max_step: f64,
    pub max_slope: f64,
    pub cs: f64,
    pub ch: f64,
}

/// `AGENT`.
pub const AGENT: Agent = Agent { radius: 0.4, height: 1.7, max_step: 0.4, max_slope: 0.7, cs: 0.25, ch: 0.2 };

/// A ramp's plane: its height runs from `y_lo` at the low edge to `y_hi` at the high one, along x or z.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ramp {
    pub along_x: bool,
    pub y_lo: f64,
    pub y_hi: f64,
}

/// A rotated collider's true footprint: centre, the axes' cos/sin, and half extents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Obb {
    pub cx: f64,
    pub cz: f64,
    pub cs: f64,
    pub sn: f64,
    pub hu: f64,
    pub hw: f64,
}

/// One collider: a box with a footprint and a top (solid from `bottom`, or the JS's default base), or a ramp.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Collider {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub top: f64,
    pub bottom: Option<f64>,
    pub ramp: Option<Ramp>,
    pub obb: Option<Obb>,
    /// Overhead cover: blocks rays only, never stamped.
    pub ray_only: bool,
    /// Solid but never floor.
    pub no_nav_top: bool,
}

/// `surfaceY(c, x, z)`: a box's top, or a ramp's plane at (x, z).
pub fn surface_y(c: &Collider, x: f64, z: f64) -> f64 {
    let Some(r) = c.ramp else { return c.top };
    let span = if r.along_x { (x - c.x0) / (c.x1 - c.x0) } else { (z - c.z0) / (c.z1 - c.z0) };
    // f64::clamp keeps NaN and -0 as the JS ternary does
    let t = span.clamp(0.0, 1.0);
    r.y_lo + (r.y_hi - r.y_lo) * t
}

/// The implicit floor: a constant height `at` (the only kind the game hands in) and the grid's base `min`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub at: f64,
    pub min: Option<f64>,
}

/// A kill-zone hole: no implicit floor inside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
}

/// One solid span of a column, in voxels; `walkable` says whether its top surface is floor by slope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidSpan {
    pub smin: f64,
    pub smax: f64,
    pub walkable: bool,
}

/// The solid heightfield `buildNav` answers.
#[derive(Clone, Debug)]
pub struct Solid {
    pub agent: Agent,
    pub cs: f64,
    pub ch: f64,
    pub xmin: f64,
    pub zmin: f64,
    pub ymin: f64,
    pub nx: usize,
    pub nz: usize,
    pub ny: f64,
    pub cells: Vec<Vec<SolidSpan>>,
    pub ground: Option<Ground>,
}

/// A grid this large is refused (`None`): the JS would throw or bake for minutes.
pub const MAX_CELLS: usize = 1 << 24;

/// `buildNav(colliders, agent, holes, ground)`. None when the bounds are not finite or the grid is over `MAX_CELLS`
/// (the JS bakes an empty mesh, or throws, there).
pub fn build_nav(colliders: &[Collider], agent: Agent, holes: &[Hole], ground: Option<Ground>) -> Option<Solid> {
    let (cs, ch) = (agent.cs, agent.ch);
    let (mut xmin, mut xmax, mut zmin, mut zmax, mut top) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, 0.0);
    for c in colliders.iter().filter(|c| !c.ray_only) {
        xmin = jsmath::min(xmin, c.x0);
        xmax = jsmath::max(xmax, c.x1);
        zmin = jsmath::min(zmin, c.z0);
        zmax = jsmath::max(zmax, c.z1);
        let t = match c.ramp {
            Some(r) => jsmath::max(r.y_lo, r.y_hi),
            None => c.top,
        };
        top = jsmath::max(top, t);
    }
    let ybase = ground.map_or(0.0, |g| g.min.unwrap_or(-6.0));
    let (ymin, ymax) = (ybase - ch, top + ch);
    let nxf = jsmath::max(1.0, jsmath::ceil((xmax - xmin) / cs));
    let nzf = jsmath::max(1.0, jsmath::ceil((zmax - zmin) / cs));
    let ny = jsmath::max(1.0, jsmath::ceil((ymax - ymin) / ch));
    if !(nxf.is_finite() && nzf.is_finite() && ny.is_finite() && xmin.is_finite() && zmin.is_finite())
        || nxf * nzf > MAX_CELLS as f64
    {
        return None;
    }
    let (nx, nz) = (nxf as usize, nzf as usize);
    let mut cells: Vec<Vec<SolidSpan>> = vec![Vec::new(); nx * nz];

    let add_span = |cells: &mut Vec<Vec<SolidSpan>>, i: usize, y0: f64, y1: f64, top_w: bool| {
        let mut smin = jsmath::floor((y0 - ymin) / ch);
        let mut smax = jsmath::ceil((y1 - ymin) / ch);
        if smin < 0.0 {
            smin = 0.0;
        }
        if smax > ny {
            smax = ny;
        }
        if smax <= smin {
            return;
        }
        let list = &mut cells[i];
        let (mut lo, mut hi, mut topw, mut k) = (smin, smax, top_w, 0);
        while k < list.len() {
            let s = list[k];
            if s.smax < lo {
                k += 1;
                continue;
            }
            if s.smin > hi {
                break;
            }
            if s.smax > hi {
                hi = s.smax;
                topw = s.walkable;
            }
            lo = jsmath::min(lo, s.smin);
            list.remove(k);
        }
        list.insert(k, SolidSpan { smin: lo, smax: hi, walkable: topw });
    };

    for iz in 0..nz {
        for ix in 0..nx {
            let cx = xmin + (ix as f64 + 0.5) * cs;
            let cz = zmin + (iz as f64 + 0.5) * cs;
            if holes.iter().any(|h| cx > h.x0 && cx < h.x1 && cz > h.z0 && cz < h.z1) {
                continue;
            }
            add_span(&mut cells, ix + iz * nx, ymin, ground.map_or(0.0, |g| g.at), true);
        }
    }

    for c in colliders.iter().filter(|c| !c.ray_only) {
        let base = match (c.ramp, c.bottom) {
            (Some(r), _) => jsmath::min(r.y_lo, r.y_hi),
            (None, Some(b)) => b,
            (None, None) => {
                if c.top < 0.0 {
                    ymin
                } else {
                    0.0
                }
            }
        };
        let slope_ok = if c.no_nav_top {
            false
        } else if let Some(r) = c.ramp {
            ((r.y_hi - r.y_lo) / if r.along_x { c.x1 - c.x0 } else { c.z1 - c.z0 }).abs() <= agent.max_slope
        } else {
            true
        };
        let ix0 = jsmath::max(0.0, jsmath::floor((c.x0 - xmin) / cs));
        let ix1 = jsmath::min(nx as f64 - 1.0, jsmath::ceil((c.x1 - xmin) / cs) - 1.0);
        let iz0 = jsmath::max(0.0, jsmath::floor((c.z0 - zmin) / cs));
        let iz1 = jsmath::min(nz as f64 - 1.0, jsmath::ceil((c.z1 - zmin) / cs) - 1.0);
        let dil = if c.obb.is_some() { cs * 0.71 } else { 0.0 };
        let mut iz = iz0;
        while iz <= iz1 {
            let mut ix = ix0;
            while ix <= ix1 {
                let cx = xmin + (ix + 0.5) * cs;
                let cz = zmin + (iz + 0.5) * cs;
                let outside = c.obb.is_some_and(|ob| {
                    let (rx, rz) = (cx - ob.cx, cz - ob.cz);
                    let lu = (rx * ob.cs + rz * ob.sn).abs();
                    let lw = (-rx * ob.sn + rz * ob.cs).abs();
                    lu > ob.hu + dil || lw > ob.hw + dil
                });
                if !outside {
                    let sx = if cx < c.x0 {
                        c.x0
                    } else if cx > c.x1 {
                        c.x1
                    } else {
                        cx
                    };
                    let sz = if cz < c.z0 {
                        c.z0
                    } else if cz > c.z1 {
                        c.z1
                    } else {
                        cz
                    };
                    add_span(&mut cells, ix as usize + iz as usize * nx, base, surface_y(c, sx, sz), slope_ok);
                }
                ix += 1.0;
            }
            iz += 1.0;
        }
    }
    Some(Solid { agent, cs, ch, xmin, zmin, ymin, nx, nz, ny, cells, ground })
}

/// `cellTopY`: the world height of a cell's top solid surface, or None for an empty (or off-grid) cell.
pub fn cell_top_y(nav: &Solid, ix: usize, iz: usize) -> Option<f64> {
    if ix >= nav.nx {
        return None;
    }
    let s = nav.cells.get(ix + iz * nav.nx)?.last()?;
    Some(nav.ymin + s.smax * nav.ch)
}

/// One open span of the compact field: the floor (voxels), its headroom, its links (`con[d]` = the span index in
/// the neighbour cell across direction d, -1 none), its distance to a border and its region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenSpan {
    pub floor: f64,
    pub clear: f64,
    pub walkable: bool,
    pub dist: f64,
    pub reg: i32,
    pub con: [i32; 4],
}

/// One contour vertex (grid corners), with the region across the edge that starts at it (0 = wall).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourVert {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub rn: i32,
}

/// A region's simplified outline (`hole` when it winds clockwise around an obstacle).
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    pub reg: i32,
    pub verts: Vec<ContourVert>,
    pub raw_len: usize,
    pub hole: bool,
}

/// The compact heightfield `buildCompact` answers, which the later stages fill in.
#[derive(Clone, Debug)]
pub struct Compact {
    pub agent: Agent,
    pub cs: f64,
    pub ch: f64,
    pub xmin: f64,
    pub zmin: f64,
    pub ymin: f64,
    pub nx: usize,
    pub nz: usize,
    pub ny: f64,
    pub spans: Vec<Vec<OpenSpan>>,
    pub climb: f64,
    pub headroom: f64,
    pub ground: Option<Ground>,
    pub nreg: i32,
    pub contours: Vec<Contour>,
    pub mesh: Option<Mesh>,
    pub colliders: Option<ColliderSet>,
}

const DX: [i64; 4] = [1, 0, -1, 0];
const DZ: [i64; 4] = [0, 1, 0, -1];

fn nb_cell(nx: usize, ix: usize, iz: usize, d: usize) -> usize {
    ((iz as i64 + DZ[d]) * nx as i64 + ix as i64 + DX[d]) as usize
}

/// `buildCompact(nav, agent)`: the walkable surface, its step links and the radius erosion.
pub fn build_compact(nav: &Solid, agent: Agent) -> Compact {
    let Solid { cs, ch, nx, nz, ny, xmin, zmin, ymin, .. } = *nav;
    let climb = jsmath::floor(agent.max_step / ch);
    let headroom = jsmath::ceil(agent.height / ch);
    let mut spans: Vec<Vec<OpenSpan>> = nav
        .cells
        .iter()
        .map(|col| {
            (0..col.len())
                .map(|k| {
                    let floor = col[k].smax;
                    let clear = if k + 1 < col.len() { col[k + 1].smin } else { ny + headroom } - floor;
                    OpenSpan {
                        floor,
                        clear,
                        walkable: clear >= headroom && col[k].walkable,
                        dist: 0.0,
                        reg: 0,
                        con: [-1; 4],
                    }
                })
                .collect()
        })
        .collect();

    let link = |spans: &mut Vec<Vec<OpenSpan>>| {
        for iz in 0..nz {
            for ix in 0..nx {
                for si in 0..spans[ix + iz * nx].len() {
                    let mut con = [-1i32; 4];
                    let a = spans[ix + iz * nx][si];
                    if a.walkable {
                        for (d, slot) in con.iter_mut().enumerate() {
                            let (jx, jz) = (ix as i64 + DX[d], iz as i64 + DZ[d]);
                            if jx < 0 || jz < 0 || jx >= nx as i64 || jz >= nz as i64 {
                                continue;
                            }
                            let nb = &spans[jx as usize + jz as usize * nx];
                            for (t, b) in nb.iter().enumerate() {
                                if !b.walkable || (b.floor - a.floor).abs() > climb {
                                    continue;
                                }
                                if jsmath::min(a.floor + a.clear, b.floor + b.clear) - jsmath::max(a.floor, b.floor)
                                    < headroom
                                {
                                    continue;
                                }
                                *slot = t as i32;
                                break;
                            }
                        }
                    }
                    spans[ix + iz * nx][si].con = con;
                }
            }
        }
    };

    let calc_dist = |spans: &mut Vec<Vec<OpenSpan>>| {
        for col in spans.iter_mut() {
            for a in col.iter_mut().filter(|a| a.walkable) {
                a.dist = if a.con.iter().any(|&c| c < 0) { 0.0 } else { 65535.0 };
            }
        }
        let sweep = |spans: &mut Vec<Vec<OpenSpan>>, ix: usize, iz: usize, pairs: [(usize, usize); 2]| {
            for si in 0..spans[ix + iz * nx].len() {
                let s = spans[ix + iz * nx][si];
                if !s.walkable {
                    continue;
                }
                let mut dist = s.dist;
                for (d, e) in pairs {
                    if s.con[d] < 0 {
                        continue;
                    }
                    let bj = nb_cell(nx, ix, iz, d);
                    let b = spans[bj][s.con[d] as usize];
                    if b.dist + 2.0 < dist {
                        dist = b.dist + 2.0;
                    }
                    if b.con[e] < 0 {
                        continue;
                    }
                    let (jx, jz) = ((ix as i64 + DX[d]) as usize, (iz as i64 + DZ[d]) as usize);
                    let c = spans[nb_cell(nx, jx, jz, e)][b.con[e] as usize];
                    if c.dist + 3.0 < dist {
                        dist = c.dist + 3.0;
                    }
                }
                spans[ix + iz * nx][si].dist = dist;
            }
        };
        for iz in 0..nz {
            for ix in 0..nx {
                sweep(spans, ix, iz, [(2, 3), (3, 0)]);
            }
        }
        for iz in (0..nz).rev() {
            for ix in (0..nx).rev() {
                sweep(spans, ix, iz, [(0, 1), (1, 2)]);
            }
        }
    };

    link(&mut spans);
    calc_dist(&mut spans);
    let erode_thr = (agent.radius / cs) * 2.0;
    for a in spans.iter_mut().flatten() {
        if a.walkable && a.dist < erode_thr {
            a.walkable = false;
        }
    }
    link(&mut spans);
    calc_dist(&mut spans);
    Compact {
        agent,
        cs,
        ch,
        xmin,
        zmin,
        ymin,
        nx,
        nz,
        ny,
        spans,
        climb,
        headroom,
        ground: nav.ground,
        nreg: 0,
        contours: Vec::new(),
        mesh: None,
        colliders: None,
    }
}

/// Where agents live, for `build_regions`' component election (`y` None reads as 0, as the JS's `a.y ?? 0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub x: f64,
    pub y: Option<f64>,
    pub z: f64,
}

/// `buildRegions`' options; None takes the JS's default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionOpts {
    pub merge_region_area: Option<f64>,
    pub min_component_area: Option<f64>,
    pub anchors: Option<Vec<Anchor>>,
}

/// An insertion-ordered set of small ints (the JS `Set` the region graph iterates in order).
fn set_add(v: &mut Vec<i32>, x: i32) {
    if !v.contains(&x) {
        v.push(x);
    }
}

/// `buildRegions(chf, opts)`: the watershed partition, sliver merge and component cull. Writes each span's `reg`
/// (1..M) and drops culled spans off the walkable set; `nreg` = M.
pub fn build_regions(chf: &mut Compact, opts: &RegionOpts) {
    let (nx, nz, cs) = (chf.nx, chf.nz, chf.cs);
    let merge_area = opts.merge_region_area.unwrap_or_else(|| js_round(2.0 / (cs * cs)));
    let min_component = opts.min_component_area.unwrap_or_else(|| js_round(4.0 / (cs * cs)));

    // flat gids, in cell then span order; -1 for a span that is not walkable
    let mut gid: Vec<Vec<i32>> = Vec::with_capacity(nx * nz);
    let mut owner: Vec<(usize, usize)> = Vec::new();
    for (i, col) in chf.spans.iter().enumerate() {
        gid.push(
            col.iter()
                .enumerate()
                .map(|(t, s)| {
                    if s.walkable {
                        owner.push((i, t));
                        owner.len() as i32 - 1
                    } else {
                        -1
                    }
                })
                .collect(),
        );
    }
    let n = owner.len();
    let mut dist = vec![0i32; n];
    let mut reg = vec![0i32; n];
    let mut buf = vec![0i32; n];
    let mut nbr = vec![-1i32; n * 4];
    for iz in 0..nz {
        for ix in 0..nx {
            for (t, s) in chf.spans[ix + iz * nx].iter().enumerate() {
                if !s.walkable {
                    continue;
                }
                let g = gid[ix + iz * nx][t] as usize;
                dist[g] = to_i32(s.dist);
                for d in 0..4 {
                    if s.con[d] >= 0 {
                        nbr[g * 4 + d] = gid[nb_cell(nx, ix, iz, d)][s.con[d] as usize];
                    }
                }
            }
        }
    }

    let expand = |reg: &mut Vec<i32>, buf: &mut Vec<i32>, max_iter: i32, lvl: i32| {
        let fringe: Vec<usize> = (0..n).filter(|&g| reg[g] == 0 && dist[g] >= lvl).collect();
        let mut iter = 0;
        while max_iter < 0 || iter < max_iter {
            for &g in &fringe {
                if reg[g] != 0 {
                    buf[g] = 0;
                    continue;
                }
                let (mut r, mut best) = (0, 0x7fffffff_i64);
                for d in 0..4 {
                    let m = nbr[g * 4 + d];
                    if m >= 0 && reg[m as usize] != 0 && (dist[m as usize] as i64) + 2 < best {
                        best = dist[m as usize] as i64 + 2;
                        r = reg[m as usize];
                    }
                }
                buf[g] = r;
            }
            let mut changed = 0;
            for &g in &fringe {
                if reg[g] == 0 && buf[g] != 0 {
                    reg[g] = buf[g];
                    changed += 1;
                }
            }
            if changed == 0 {
                break;
            }
            iter += 1;
        }
    };

    let mut stack: Vec<usize> = Vec::new();
    let mut flood = |reg: &mut Vec<i32>, seed: usize, lvl: i32, r: i32| {
        let fl = if lvl >= 2 { lvl - 2 } else { 0 };
        stack.clear();
        stack.push(seed);
        reg[seed] = r;
        let mut count = 0;
        while let Some(g) = stack.pop() {
            let touches_other = (0..4).any(|d| {
                let m = nbr[g * 4 + d];
                m >= 0 && reg[m as usize] != 0 && reg[m as usize] != r
            });
            if touches_other {
                reg[g] = 0;
                continue;
            }
            count += 1;
            for d in 0..4 {
                let m = nbr[g * 4 + d];
                if m >= 0 && reg[m as usize] == 0 && dist[m as usize] >= fl {
                    reg[m as usize] = r;
                    stack.push(m as usize);
                }
            }
        }
        count > 0
    };

    let max_dist = dist.iter().copied().fold(0, i32::max);
    let mut level = max_dist.wrapping_add(1) & !1;
    let mut region_id = 1;
    while level > 0 {
        level = if level >= 2 { level - 2 } else { 0 };
        expand(&mut reg, &mut buf, 8, level);
        for g in 0..n {
            if reg[g] == 0 && dist[g] >= level && flood(&mut reg, g, level, region_id) {
                region_id += 1;
            }
        }
    }
    expand(&mut reg, &mut buf, -1, 0);

    let nreg = region_id as usize;
    let mut count = vec![0i32; nreg];
    let mut adj: Vec<Vec<i32>> = vec![Vec::new(); nreg];
    for g in 0..n {
        let r = reg[g];
        if r == 0 {
            continue;
        }
        count[r as usize] += 1;
        for d in 0..4 {
            let m = nbr[g * 4 + d];
            if m < 0 {
                continue;
            }
            let rm = reg[m as usize];
            if rm != 0 && rm != r {
                set_add(&mut adj[r as usize], rm);
            } else if rm == 0 {
                for d2 in 0..4 {
                    let q = nbr[m as usize * 4 + d2];
                    if q >= 0 && reg[q as usize] != 0 && reg[q as usize] != r {
                        set_add(&mut adj[r as usize], reg[q as usize]);
                    }
                }
            }
        }
    }

    let mut remap: Vec<i32> = (0..nreg as i32).collect();
    let resolve = |remap: &Vec<i32>, mut r: i32| {
        while remap[r as usize] != r {
            r = remap[r as usize];
        }
        r
    };

    let mut order: Vec<i32> = (1..nreg as i32).collect();
    order.sort_by_key(|&r| count[r as usize]);
    for r0 in order {
        let r = resolve(&remap, r0);
        let ru = r as usize;
        if r == 0 || (count[ru] as f64) >= merge_area || count[ru] == 0 {
            continue;
        }
        let (mut best, mut best_c) = (0, -1);
        for &m0 in &adj[ru] {
            let m = resolve(&remap, m0);
            if m != r && count[m as usize] > best_c {
                best_c = count[m as usize];
                best = m;
            }
        }
        if best == 0 {
            continue;
        }
        remap[ru] = best;
        count[best as usize] += count[ru];
        count[ru] = 0;
        for m0 in adj[ru].clone() {
            let m = resolve(&remap, m0);
            if m != best {
                set_add(&mut adj[best as usize], m);
                set_add(&mut adj[m as usize], best);
            }
        }
    }

    let mut comp = vec![-1i32; nreg];
    let mut comp_area: Vec<i64> = Vec::new();
    for r in 1..nreg as i32 {
        let rr = resolve(&remap, r);
        if count[rr as usize] == 0 || comp[rr as usize] >= 0 {
            continue;
        }
        let id = comp_area.len() as i32;
        let mut q = vec![rr];
        comp[rr as usize] = id;
        let mut area = 0i64;
        while let Some(x) = q.pop() {
            area += count[x as usize] as i64;
            for &y0 in &adj[x as usize] {
                let y = resolve(&remap, y0);
                if count[y as usize] > 0 && comp[y as usize] < 0 {
                    comp[y as usize] = id;
                    q.push(y);
                }
            }
        }
        comp_area.push(area);
    }
    let mut largest = 0usize;
    for i in 1..comp_area.len() {
        if comp_area[i] > comp_area[largest] {
            largest = i;
        }
    }

    let mut keep: Vec<i32> = Vec::new();
    if let Some(anchors) = &opts.anchors {
        for a in anchors {
            let ax = jsmath::floor((a.x - chf.xmin) / chf.cs);
            let az = jsmath::floor((a.z - chf.zmin) / chf.cs);
            // a NaN cell throws in the JS; it elects nothing here
            if !(ax >= 0.0 && az >= 0.0 && ax < nx as f64 && az < nz as f64) {
                continue;
            }
            let cell = ax as usize + az as usize * nx;
            let ay = a.y.unwrap_or(0.0);
            let (mut pick, mut pick_dy) = (None, f64::INFINITY);
            for (t, s) in chf.spans[cell].iter().enumerate() {
                let g = gid[cell][t];
                if g < 0 {
                    continue;
                }
                let rr = resolve(&remap, reg[g as usize]);
                if rr == 0 || count[rr as usize] <= 0 || comp[rr as usize] < 0 {
                    continue;
                }
                let dy = ((chf.ymin + s.floor * chf.ch) - ay).abs();
                if dy < pick_dy {
                    pick_dy = dy;
                    pick = Some(comp[rr as usize]);
                }
            }
            if let Some(p) = pick {
                if comp_area[p as usize] as f64 >= min_component {
                    set_add(&mut keep, p);
                }
            }
        }
    }
    if keep.is_empty() {
        keep.push(largest as i32);
    }
    let mut culled = vec![false; nreg];
    for r in 1..nreg as i32 {
        let rr = resolve(&remap, r) as usize;
        if count[rr] > 0 {
            let c = comp[rr];
            let small = c < 0 || (comp_area[c as usize] as f64) < min_component;
            if !keep.contains(&c) || small {
                culled[rr] = true;
            }
        }
    }

    let mut final_id = vec![0i32; nreg];
    let mut m = 0;
    for r in 1..nreg as i32 {
        let rr = resolve(&remap, r) as usize;
        if count[rr] > 0 && !culled[rr] && final_id[rr] == 0 {
            m += 1;
            final_id[rr] = m;
        }
    }
    for g in 0..n {
        let (i, t) = owner[g];
        let rr = resolve(&remap, reg[g]) as usize;
        let s = &mut chf.spans[i][t];
        if rr == 0 || culled[rr] {
            s.walkable = false;
            s.reg = 0;
        } else {
            s.reg = final_id[rr];
        }
    }
    chf.nreg = m;
}

/// `buildContours(chf, { maxError })`: each region's boundary loops, simplified (0.5 cells by default).
pub fn build_contours(chf: &mut Compact, max_error: Option<f64>) {
    let (nx, nz, ch, ymin) = (chf.nx, chf.nz, chf.ch, chf.ymin);
    let max_error = max_error.unwrap_or(0.5);
    let spans = &chf.spans;
    let reg_across = |ix: usize, iz: usize, s: &OpenSpan, rd: usize| -> i32 {
        let t = s.con[rd];
        if t < 0 {
            return 0;
        }
        let nb = &spans[nb_cell(nx, ix, iz, rd)][t as usize];
        if nb.walkable {
            nb.reg
        } else {
            0
        }
    };
    let mut cf: Vec<Vec<u8>> = spans
        .iter()
        .enumerate()
        .map(|(i, col)| {
            col.iter()
                .map(|s| {
                    if !s.walkable || s.reg == 0 {
                        return 0;
                    }
                    let mut f = 0u8;
                    for rd in 0..4 {
                        if reg_across(i % nx, i / nx, s, rd) != s.reg {
                            f |= 1 << rd;
                        }
                    }
                    f
                })
                .collect()
        })
        .collect();
    let total: usize = spans.iter().map(Vec::len).sum();

    let walk = |cf: &mut Vec<Vec<u8>>, ix: usize, iz: usize, si: usize| -> Vec<ContourVert> {
        let mut raw = Vec::new();
        let mut rd = 0;
        while cf[ix + iz * nx][si] & (1 << rd) == 0 {
            rd += 1;
        }
        let start_dir = rd;
        let (mut cx, mut cz, mut cur) = (ix, iz, si);
        // a consistent field always closes its loop; the cap only keeps a broken one from spinning
        let mut guard = 8 * total + 64;
        loop {
            let s = spans[cx + cz * nx][cur];
            if cf[cx + cz * nx][cur] & (1 << rd) != 0 {
                let (px, pz) = match rd {
                    0 => (cx + 1, cz),
                    1 => (cx + 1, cz + 1),
                    2 => (cx, cz + 1),
                    _ => (cx, cz),
                };
                raw.push(ContourVert {
                    x: px as f64,
                    z: pz as f64,
                    y: ymin + s.floor * ch,
                    rn: reg_across(cx, cz, &s, rd),
                });
                cf[cx + cz * nx][cur] &= !(1 << rd);
                rd = (rd + 1) & 3;
            } else {
                let t = s.con[rd];
                if t < 0 {
                    break;
                }
                cx = (cx as i64 + DX[rd]) as usize;
                cz = (cz as i64 + DZ[rd]) as usize;
                cur = t as usize;
                rd = (rd + 3) & 3;
            }
            guard -= 1;
            if (cx == ix && cz == iz && cur == si && rd == start_dir) || guard == 0 {
                break;
            }
        }
        raw
    };

    let dist_sq = |p: &ContourVert, a: &ContourVert, b: &ContourVert| {
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let d2 = dx * dx + dz * dz;
        let mut t = 0.0;
        if d2 > 0.0 {
            t = jsmath::max(0.0, jsmath::min(1.0, ((p.x - a.x) * dx + (p.z - a.z) * dz) / d2));
        }
        let (ex, ez) = (a.x + t * dx - p.x, a.z + t * dz - p.z);
        ex * ex + ez * ez
    };

    let simplify = |raw: &[ContourVert]| -> Vec<ContourVert> {
        let n = raw.len();
        let mut anchors: Vec<usize> = (0..n).filter(|&i| raw[i].rn != raw[(i + n - 1) % n].rn).collect();
        if anchors.len() < 2 {
            let (mut lo, mut hi) = (0, 0);
            for (i, v) in raw.iter().enumerate() {
                if v.x < raw[lo].x || (v.x == raw[lo].x && v.z < raw[lo].z) {
                    lo = i;
                }
                if v.x > raw[hi].x || (v.x == raw[hi].x && v.z > raw[hi].z) {
                    hi = i;
                }
            }
            anchors = if lo < hi { vec![lo, hi] } else { vec![hi, lo] };
        }
        let mut keep = vec![false; n];
        for &a in &anchors {
            keep[a] = true;
        }
        let me2 = max_error * max_error;
        for a in 0..anchors.len() {
            let mut run = Vec::new();
            let mut k = anchors[a];
            loop {
                run.push(k);
                if k == anchors[(a + 1) % anchors.len()] {
                    break;
                }
                k = (k + 1) % n;
            }
            fn dp(
                raw: &[ContourVert],
                run: &[usize],
                keep: &mut [bool],
                me2: f64,
                lo: usize,
                hi: usize,
                dist_sq: &dyn Fn(&ContourVert, &ContourVert, &ContourVert) -> f64,
            ) {
                if hi <= lo + 1 {
                    return;
                }
                let (mut mk, mut md) = (None::<usize>, me2);
                for k in lo + 1..hi {
                    let p = &raw[run[k]];
                    let d = dist_sq(p, &raw[run[lo]], &raw[run[hi]]);
                    let tie = d == md
                        && mk.is_some_and(|m| {
                            let q = &raw[run[m]];
                            p.x < q.x || (p.x == q.x && p.z < q.z)
                        });
                    if d > md || tie {
                        md = d;
                        mk = Some(k);
                    }
                }
                if let Some(m) = mk {
                    keep[run[m]] = true;
                    dp(raw, run, keep, me2, lo, m, dist_sq);
                    dp(raw, run, keep, me2, m, hi, dist_sq);
                }
            }
            dp(raw, &run, &mut keep, me2, 0, run.len() - 1, &dist_sq);
        }
        (0..n).filter(|&i| keep[i]).map(|i| raw[i]).collect()
    };

    let area2 = |v: &[ContourVert]| {
        let mut a = 0.0;
        let mut j = v.len() - 1;
        for i in 0..v.len() {
            a += v[j].x * v[i].z - v[i].x * v[j].z;
            j = i;
        }
        a
    };

    let mut contours = Vec::new();
    for iz in 0..nz {
        for ix in 0..nx {
            for si in 0..spans[ix + iz * nx].len() {
                let s = &spans[ix + iz * nx][si];
                if !s.walkable || s.reg == 0 || cf[ix + iz * nx][si] == 0 {
                    continue;
                }
                let raw = walk(&mut cf, ix, iz, si);
                if raw.len() < 3 {
                    continue;
                }
                let verts = simplify(&raw);
                if verts.len() >= 3 {
                    let hole = area2(&verts) < 0.0;
                    contours.push(Contour { reg: s.reg, verts, raw_len: raw.len(), hole });
                }
            }
        }
    }
    chf.contours = contours;
}

/// A mesh vertex: grid x, z and its world height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVert {
    pub x: f64,
    pub z: f64,
    pub y: f64,
}

/// A convex poly: its vertex ids (CCW), its region, and the poly across each edge (-1 = wall).
#[derive(Clone, Debug, PartialEq)]
pub struct Poly {
    pub verts: Vec<usize>,
    pub reg: i32,
    pub neis: Vec<i32>,
}

/// The locate index: poly ids bucketed by AABB (`LOC_B` grid cells a bucket), ascending.
#[derive(Clone, Debug, PartialEq)]
pub struct LocateIndex {
    pub x0: f64,
    pub z0: f64,
    pub bx: usize,
    pub bz: usize,
    pub buckets: Vec<Vec<usize>>,
}

const LOC_B: f64 = 8.0;

/// The convex-poly navmesh `find_path` runs on.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub verts: Vec<MeshVert>,
    pub polys: Vec<Poly>,
    pub nvp: usize,
    pub index: Option<LocateIndex>,
}

/// `linkPolyNeighbours`: poly edge (u, v) meets another poly's (v, u); an edge with any other owner count stays a wall.
fn link_poly_neighbours(polys: &mut [Poly]) {
    // (poly, edge, from, to) per undirected edge
    type Owners = Vec<(usize, usize, usize, usize)>;
    let mut edges: HashMap<(usize, usize), Owners> = HashMap::new();
    for (pi, p) in polys.iter().enumerate() {
        let pv = &p.verts;
        for e in 0..pv.len() {
            let (a, b) = (pv[e], pv[(e + 1) % pv.len()]);
            edges.entry((a.min(b), a.max(b))).or_default().push((pi, e, a, b));
        }
    }
    for l in edges.values() {
        if l.len() == 2 && l[0].2 == l[1].3 && l[0].3 == l[1].2 {
            polys[l[0].0].neis[l[0].1] = l[1].0 as i32;
            polys[l[1].0].neis[l[1].1] = l[0].0 as i32;
        }
    }
}

/// `buildLocateIndex`.
fn build_locate_index(verts: &[MeshVert], polys: &[Poly]) -> Option<LocateIndex> {
    let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for v in verts {
        if v.x < x0 {
            x0 = v.x;
        }
        if v.x > x1 {
            x1 = v.x;
        }
        if v.z < z0 {
            z0 = v.z;
        }
        if v.z > z1 {
            z1 = v.z;
        }
    }
    if verts.is_empty() {
        return None;
    }
    let bxf = jsmath::max(1.0, jsmath::ceil((x1 - x0) / LOC_B));
    let bzf = jsmath::max(1.0, jsmath::ceil((z1 - z0) / LOC_B));
    if !(bxf.is_finite() && bzf.is_finite()) || bxf * bzf > MAX_CELLS as f64 {
        return None;
    }
    let (bx, bz) = (bxf as usize, bzf as usize);
    let mut buckets = vec![Vec::new(); bx * bz];
    for (pi, p) in polys.iter().enumerate() {
        let (mut px0, mut pz0, mut px1, mut pz1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for &vi in &p.verts {
            let v = verts[vi];
            if v.x < px0 {
                px0 = v.x;
            }
            if v.x > px1 {
                px1 = v.x;
            }
            if v.z < pz0 {
                pz0 = v.z;
            }
            if v.z > pz1 {
                pz1 = v.z;
            }
        }
        let i0 = clamp_b(jsmath::floor((px0 - x0) / LOC_B), bx);
        let i1 = clamp_b(jsmath::floor((px1 - x0) / LOC_B), bx);
        let k0 = clamp_b(jsmath::floor((pz0 - z0) / LOC_B), bz);
        let k1 = clamp_b(jsmath::floor((pz1 - z0) / LOC_B), bz);
        if let (Some(i0), Some(i1), Some(k0), Some(k1)) = (i0, i1, k0, k1) {
            for k in k0..=k1 {
                for i in i0..=i1 {
                    buckets[k * bx + i].push(pi);
                }
            }
        }
    }
    Some(LocateIndex { x0, z0, bx, bz, buckets })
}

/// `clampB`, None for NaN (the JS indexes `undefined` there and finds nothing).
fn clamp_b(v: f64, n: usize) -> Option<usize> {
    if v < 0.0 {
        Some(0)
    } else if v >= n as f64 {
        Some(n - 1)
    } else if v.is_nan() {
        None
    } else {
        Some(v as usize)
    }
}

impl Mesh {
    /// A mesh from its verts and polys: links the neighbours and builds the locate index.
    pub fn new(verts: Vec<MeshVert>, mut polys: Vec<Poly>, nvp: usize) -> Self {
        link_poly_neighbours(&mut polys);
        let index = build_locate_index(&verts, &polys);
        Self { verts, polys, nvp, index }
    }
}

#[derive(Clone, Copy, Debug)]
struct P {
    x: f64,
    z: f64,
    y: f64,
}

fn area2(a: P, b: P, c: P) -> f64 {
    (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z)
}
fn collin(a: P, b: P, c: P) -> bool {
    area2(a, b, c) == 0.0
}
fn left(a: P, b: P, c: P) -> bool {
    area2(a, b, c) > 0.0
}
fn left_on(a: P, b: P, c: P) -> bool {
    area2(a, b, c) >= 0.0
}
fn between(a: P, b: P, c: P) -> bool {
    if !collin(a, b, c) {
        false
    } else if a.x != b.x {
        (a.x <= c.x) == (c.x <= b.x)
    } else {
        (a.z <= c.z) == (c.z <= b.z)
    }
}
fn intersect_prop(a: P, b: P, c: P, d: P) -> bool {
    if collin(a, b, c) || collin(a, b, d) || collin(c, d, a) || collin(c, d, b) {
        return false;
    }
    (left(a, b, c) != left(a, b, d)) && (left(c, d, a) != left(c, d, b))
}
fn intersect(a: P, b: P, c: P, d: P) -> bool {
    intersect_prop(a, b, c, d) || between(a, b, c) || between(a, b, d) || between(c, d, a) || between(c, d, b)
}
fn diagonalie(poly: &[P], i: usize, j: usize) -> bool {
    let n = poly.len();
    let (a, b) = (poly[i], poly[j]);
    for k in 0..n {
        let k1 = (k + 1) % n;
        if k == i || k1 == i || k == j || k1 == j {
            continue;
        }
        if intersect(a, b, poly[k], poly[k1]) {
            return false;
        }
    }
    true
}
fn in_cone(poly: &[P], i: usize, j: usize) -> bool {
    let n = poly.len();
    let (a, a1, a0, b) = (poly[i], poly[(i + 1) % n], poly[(i + n - 1) % n], poly[j]);
    if left_on(a, a1, a0) {
        left(a, b, a0) && left(b, a, a1)
    } else {
        !(left_on(a, b, a1) && left_on(b, a, a0))
    }
}
fn diagonal(poly: &[P], i: usize, j: usize) -> bool {
    in_cone(poly, i, j) && in_cone(poly, j, i) && diagonalie(poly, i, j)
}

/// Ear-clip a CCW simple polygon, shortest diagonal first: triangles as indices into `pts`.
fn triangulate(pts: &[P]) -> Vec<[usize; 3]> {
    let mut poly: Vec<usize> = (0..pts.len()).collect();
    let mut tris = Vec::new();
    while poly.len() > 3 {
        let n = poly.len();
        let ring: Vec<P> = poly.iter().map(|&i| pts[i]).collect();
        let (mut best, mut best_len) = (None, f64::INFINITY);
        for i in 0..n {
            let i2 = (i + 2) % n;
            if diagonal(&ring, i, i2) {
                let (a, b) = (ring[i], ring[i2]);
                let len = jsmath::sq(a.x - b.x) + jsmath::sq(a.z - b.z);
                if len < best_len {
                    best_len = len;
                    best = Some(i);
                }
            }
        }
        if best.is_none() {
            best = (0..n).find(|&i| left(ring[i], ring[(i + 1) % n], ring[(i + 2) % n]));
        }
        let Some(best) = best else { break };
        let i1 = (best + 1) % n;
        tris.push([poly[best], poly[i1], poly[(best + 2) % n]]);
        poly.remove(i1);
    }
    if poly.len() == 3 {
        tris.push([poly[0], poly[1], poly[2]]);
    }
    tris
}

/// `buildPolyMesh(chf, { nvp, maxArea })`: the contours ear-clipped, sliced on one lattice, merged convex and
/// linked. Defaults: 6 verts a poly, 12 m² a poly.
pub fn build_poly_mesh(chf: &mut Compact, nvp: Option<usize>, max_area: Option<f64>) {
    let nvp = nvp.unwrap_or(6);
    let max_area_m = max_area.unwrap_or(12.0);
    let max_area2 = 2.0 * (max_area_m / (chf.cs * chf.cs));
    let ch = chf.ch;
    let mut verts: Vec<(MeshVert, i32)> = Vec::new();
    let mut vmap: HashMap<(u64, u64), Vec<usize>> = HashMap::new();
    let key = |p: P| ((p.x + 0.0).to_bits(), (p.z + 0.0).to_bits());
    let mut vid = |verts: &mut Vec<(MeshVert, i32)>, cur_reg: i32, v: P| -> usize {
        let k = key(v);
        if let Some(l) = vmap.get(&k) {
            for &i in l {
                let w = verts[i];
                if w.1 == cur_reg || (w.0.y - v.y).abs() <= 2.0 * ch + 1e-6 {
                    return i;
                }
            }
        }
        let i = verts.len();
        verts.push((MeshVert { x: v.x, z: v.z, y: v.y }, cur_reg));
        vmap.entry(k).or_default().push(i);
        i
    };
    let vp = |verts: &[(MeshVert, i32)], gi: usize| {
        let v = verts[gi].0;
        P { x: v.x, z: v.z, y: v.y }
    };
    let poly_area2 = |verts: &[(MeshVert, i32)], p: &[usize]| {
        let mut a = 0.0;
        for i in 0..p.len() {
            let (q, r) = (verts[p[i]].0, verts[p[(i + 1) % p.len()]].0);
            a += q.x * r.z - r.x * q.z;
        }
        a
    };
    let shared_edge = |pa: &[usize], pb: &[usize]| {
        for i in 0..pa.len() {
            let (a0, a1) = (pa[i], pa[(i + 1) % pa.len()]);
            for j in 0..pb.len() {
                if a0 == pb[(j + 1) % pb.len()] && a1 == pb[j] {
                    return Some((i, j));
                }
            }
        }
        None
    };
    let merge_value = |verts: &[(MeshVert, i32)], pa: &[usize], pb: &[usize]| -> f64 {
        let Some((ea, eb)) = shared_edge(pa, pb) else { return -1.0 };
        let (la, lb) = (pa.len(), pb.len());
        if la + lb - 2 > nvp {
            return -1.0;
        }
        if poly_area2(verts, pa) + poly_area2(verts, pb) > max_area2 {
            return -1.0;
        }
        let (va, vb) = (pa[ea], pa[(ea + 1) % la]);
        let (pa_prev, pa_next) = (pa[(ea + la - 1) % la], pa[(ea + 2) % la]);
        let (pb_prev, pb_next) = (pb[(eb + lb - 1) % lb], pb[(eb + 2) % lb]);
        if !left_on(vp(verts, pa_prev), vp(verts, va), vp(verts, pb_next)) {
            return -1.0;
        }
        if !left_on(vp(verts, pb_prev), vp(verts, vb), vp(verts, pa_next)) {
            return -1.0;
        }
        let (a, b) = (vp(verts, va), vp(verts, vb));
        jsmath::sq(a.x - b.x) + jsmath::sq(a.z - b.z)
    };
    let merge_polys = |pa: &[usize], pb: &[usize]| {
        let (ea, eb) = shared_edge(pa, pb).unwrap_or((0, 0));
        let (la, lb) = (pa.len(), pb.len());
        let mut out = Vec::new();
        for k in 0..la - 1 {
            out.push(pa[(ea + 1 + k) % la]);
        }
        for k in 0..lb - 1 {
            out.push(pb[(eb + 1 + k) % lb]);
        }
        out
    };

    let pitch = jsmath::max(2.0, jsmath::floor(jsmath::sqrt(max_area_m) / chf.cs));
    let clip_half = |ring: &[P], ax: bool, c: f64, keep_le: bool| {
        let side = |v: &P| if ax { v.z } else { v.x } - c;
        let mut out = Vec::new();
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let (sa, sb) = (side(&a), side(&b));
            let (in_a, in_b) = if keep_le { (sa <= 0.0, sb <= 0.0) } else { (sa >= 0.0, sb >= 0.0) };
            if in_a {
                out.push(a);
            }
            if in_a != in_b {
                let t = sa / (sa - sb);
                let s = |v: f64| js_round(v * 8.0) / 8.0;
                let y = a.y + (b.y - a.y) * t;
                out.push(if ax {
                    P { x: s(a.x + (b.x - a.x) * t), z: c, y }
                } else {
                    P { x: c, z: s(a.z + (b.z - a.z) * t), y }
                });
            }
        }
        out
    };
    fn clean(ids: Vec<usize>) -> Vec<usize> {
        let mut o: Vec<usize> = Vec::new();
        for gi in ids {
            if o.last() != Some(&gi) {
                o.push(gi);
            }
        }
        while o.len() > 1 && o.last() == o.first() {
            o.pop();
        }
        o
    }
    fn unpinch(r: Vec<usize>) -> Vec<Vec<usize>> {
        for i in 0..r.len() {
            for j in i + 1..r.len() {
                if r[i] == r[j] {
                    let mut out = unpinch(r[i..j].to_vec());
                    let mut rest = r[..i].to_vec();
                    rest.extend_from_slice(&r[j..]);
                    out.extend(unpinch(rest));
                    return out;
                }
            }
        }
        vec![r]
    }

    // the contours' verts in one arena, so the hole bridge can tell a vertex by identity as the JS does
    let mut arena: Vec<P> = Vec::new();
    let loops: Vec<Vec<usize>> = chf
        .contours
        .iter()
        .map(|c| {
            c.verts
                .iter()
                .map(|v| {
                    arena.push(P { x: v.x, z: v.z, y: v.y });
                    arena.len() - 1
                })
                .collect()
        })
        .collect();
    let merge_holes = |outer: &[usize], holes: &[usize]| -> Vec<usize> {
        let mut poly = outer.to_vec();
        let leftmost = |hv: &[usize]| {
            let mut m = 0;
            for i in 1..hv.len() {
                let (a, b) = (arena[hv[i]], arena[hv[m]]);
                if a.x < b.x || (a.x == b.x && a.z < b.z) {
                    m = i;
                }
            }
            m
        };
        let mut sorted: Vec<(&[usize], usize)> =
            holes.iter().map(|&h| (loops[h].as_slice(), leftmost(&loops[h]))).collect();
        sorted.sort_by(|a, b| {
            let (pa, pb) = (arena[a.0[a.1]], arena[b.0[b.1]]);
            let d = pa.x - pb.x;
            let d = if d != 0.0 && !d.is_nan() { d } else { pa.z - pb.z };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        for h in 0..sorted.len() {
            let (hv, lm) = sorted[h];
            let target = hv[lm];
            let tp = arena[target];
            let mut order: Vec<(usize, f64)> = poly
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    let p = arena[v];
                    (i, (p.x - tp.x) * (p.x - tp.x) + (p.z - tp.z) * (p.z - tp.z))
                })
                .collect();
            order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            let mut bi = None;
            for &(ci, _) in &order {
                let a = poly[ci];
                let mut ok = true;
                for k in 0..poly.len() {
                    if !ok {
                        break;
                    }
                    let (pp, q) = (poly[k], poly[(k + 1) % poly.len()]);
                    if pp == a || q == a {
                        continue;
                    }
                    if intersect(arena[a], tp, arena[pp], arena[q]) {
                        ok = false;
                    }
                }
                for &(ov, _) in &sorted {
                    for k in 0..ov.len() {
                        if !ok {
                            break;
                        }
                        let (pp, q) = (ov[k], ov[(k + 1) % ov.len()]);
                        if pp == target || q == target {
                            continue;
                        }
                        if intersect(arena[a], tp, arena[pp], arena[q]) {
                            ok = false;
                        }
                    }
                }
                if ok {
                    bi = Some(ci);
                    break;
                }
            }
            let Some(bi) = bi else { continue };
            let mut rot: Vec<usize> = hv[lm..].to_vec();
            rot.extend_from_slice(&hv[..lm]);
            let mut next = poly[..=bi].to_vec();
            next.extend_from_slice(&rot);
            next.push(rot[0]);
            next.push(poly[bi]);
            next.extend_from_slice(&poly[bi + 1..]);
            poly = next;
        }
        poly
    };
    let mut holes_by_reg: Vec<(i32, Vec<usize>)> = Vec::new();
    for (ci, c) in chf.contours.iter().enumerate().filter(|(_, c)| c.hole) {
        match holes_by_reg.iter_mut().find(|(r, _)| *r == c.reg) {
            Some((_, l)) => l.push(ci),
            None => holes_by_reg.push((c.reg, vec![ci])),
        }
    }

    let mut polys: Vec<Poly> = Vec::new();
    for (ci, c) in chf.contours.iter().enumerate() {
        if c.hole {
            continue;
        }
        let cur_reg = c.reg;
        let lp: Vec<usize> = match holes_by_reg.iter().find(|(r, _)| *r == c.reg) {
            Some((_, hs)) => merge_holes(&loops[ci], hs),
            None => loops[ci].clone(),
        };
        let pts: Vec<P> = lp.iter().map(|&i| arena[i]).collect();
        let mut rp: Vec<Vec<usize>> = Vec::new();
        for t in triangulate(&pts) {
            let tri = [pts[t[0]], pts[t[1]], pts[t[2]]];
            // sliceTri
            let mut cells: Vec<Vec<P>> = vec![tri.to_vec()];
            for ax in [false, true] {
                let coord = |v: &P| if ax { v.z } else { v.x };
                let lo = jsmath::min(jsmath::min(coord(&tri[0]), coord(&tri[1])), coord(&tri[2]));
                let hi = jsmath::max(jsmath::max(coord(&tri[0]), coord(&tri[1])), coord(&tri[2]));
                let mut cut = jsmath::ceil(lo / pitch) * pitch;
                while cut < hi {
                    let mut next = Vec::new();
                    for r in &cells {
                        let a = clip_half(r, ax, cut, true);
                        let b = clip_half(r, ax, cut, false);
                        if a.len() >= 3 {
                            next.push(a);
                        }
                        if b.len() >= 3 {
                            next.push(b);
                        }
                    }
                    cells = next;
                    cut += pitch;
                }
            }
            let mut rings: Vec<Vec<usize>> = Vec::new();
            for r in &cells {
                let ids: Vec<usize> = r.iter().map(|&p| vid(&mut verts, cur_reg, p)).collect();
                rings.extend(unpinch(clean(ids)));
            }
            for r in rings {
                if r.len() < 3 || poly_area2(&verts, &r) <= 0.0 || poly_area2(&verts, &r).is_nan() {
                    continue;
                }
                if r.len() > nvp {
                    let rv: Vec<P> = r.iter().map(|&gi| vp(&verts, gi)).collect();
                    for tt in triangulate(&rv) {
                        let ids = tt.map(|k| vid(&mut verts, cur_reg, rv[k]));
                        rp.push(ids.to_vec());
                    }
                } else {
                    rp.push(r);
                }
            }
        }
        loop {
            let (mut bi, mut bj, mut bv) = (0, 0, -1.0);
            for i in 0..rp.len() {
                for j in i + 1..rp.len() {
                    let v = merge_value(&verts, &rp[i], &rp[j]);
                    if v > bv {
                        bv = v;
                        bi = i;
                        bj = j;
                    }
                }
            }
            if bv < 0.0 {
                break;
            }
            let m = merge_polys(&rp[bi], &rp[bj]);
            rp.remove(bj);
            rp.remove(bi);
            rp.push(m);
        }
        for p in rp {
            let n = p.len();
            polys.push(Poly { verts: p, reg: c.reg, neis: vec![-1; n] });
        }
    }
    let verts: Vec<MeshVert> = verts.into_iter().map(|(v, _)| v).collect();
    chf.mesh = Some(Mesh::new(verts, polys, nvp));
}

/// A collider set with its height-layer index (`buildColliderIndex`): a uniform grid over the footprints, each
/// bucket listing, ascending, every box whose closed footprint touches it.
#[derive(Clone, Debug, PartialEq)]
pub struct ColliderSet {
    pub list: Vec<Collider>,
    x0: f64,
    z0: f64,
    b: f64,
    bx: usize,
    bz: usize,
    buckets: Option<Vec<Vec<usize>>>,
}

impl ColliderSet {
    /// Indexes `list` once (the JS indexes on first query; the answer is the same).
    pub fn new(list: Vec<Collider>) -> Self {
        let (mut x0, mut x1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for c in list.iter().filter(|c| !c.ray_only) {
            if c.x0 < x0 {
                x0 = c.x0;
            }
            if c.x1 > x1 {
                x1 = c.x1;
            }
            if c.z0 < z0 {
                z0 = c.z0;
            }
            if c.z1 > z1 {
                z1 = c.z1;
            }
        }
        let empty = Self { list: Vec::new(), x0, z0, b: 1.0, bx: 0, bz: 0, buckets: None };
        // also refuses an infinite extent, which the JS cannot index either
        if !(x0 <= x1 && z0 <= z1) || !(x1 - x0).is_finite() || !(z1 - z0).is_finite() {
            return Self { list, ..empty };
        }
        let b = jsmath::max(jsmath::max(1.0, (x1 - x0) / 256.0), (z1 - z0) / 256.0);
        let bx = jsmath::floor((x1 - x0) / b) as usize + 1;
        let bz = jsmath::floor((z1 - z0) / b) as usize + 1;
        let mut buckets = vec![Vec::new(); bx * bz];
        for (ci, c) in list.iter().enumerate() {
            if c.ray_only {
                continue;
            }
            let (i0, i1) = (jsmath::floor((c.x0 - x0) / b), jsmath::floor((c.x1 - x0) / b));
            let (k0, k1) = (jsmath::floor((c.z0 - z0) / b), jsmath::floor((c.z1 - z0) / b));
            let mut k = k0;
            while k <= k1 {
                let mut i = i0;
                while i <= i1 {
                    if i >= 0.0 && k >= 0.0 && (i as usize) < bx && (k as usize) < bz {
                        buckets[k as usize * bx + i as usize].push(ci);
                    }
                    i += 1.0;
                }
                k += 1.0;
            }
        }
        Self { list, x0, z0, b, bx, bz, buckets: Some(buckets) }
    }

    /// `collidersAt`: the boxes whose bucket holds (wx, wz), ascending.
    fn at(&self, wx: f64, wz: f64) -> &[usize] {
        let Some(buckets) = &self.buckets else { return &[] };
        let i = jsmath::floor((wx - self.x0) / self.b);
        let k = jsmath::floor((wz - self.z0) / self.b);
        if !(i >= 0.0 && i < self.bx as f64 && k >= 0.0 && k < self.bz as f64) {
            return &[];
        }
        &buckets[k as usize * self.bx + i as usize]
    }

    /// `surfHNear`: among the tops covering (wx, wz), the one nearest `near_y`; None = the tallest (`surfH`).
    pub fn surf_h_near(&self, wx: f64, wz: f64, ground: Option<f64>, near_y: Option<f64>) -> f64 {
        let Some(near) = near_y else { return self.surf_h(wx, wz, ground) };
        let (mut y, mut best) = (None, f64::INFINITY);
        for &ci in self.at(wx, wz) {
            let c = &self.list[ci];
            if c.ray_only || wx < c.x0 || wx > c.x1 || wz < c.z0 || wz > c.z1 {
                continue;
            }
            let sy = surface_y(c, wx, wz);
            let d = (sy - near).abs();
            if d < best {
                best = d;
                y = Some(sy);
            }
        }
        y.unwrap_or(ground.unwrap_or(0.0))
    }

    /// `surfH`: the tallest collider top covering (wx, wz), never under the ground.
    pub fn surf_h(&self, wx: f64, wz: f64, ground: Option<f64>) -> f64 {
        let mut y = f64::NEG_INFINITY;
        for &ci in self.at(wx, wz) {
            let c = &self.list[ci];
            if c.ray_only || wx < c.x0 || wx > c.x1 || wz < c.z0 || wz > c.z1 {
                continue;
            }
            let sy = surface_y(c, wx, wz);
            if sy > y {
                y = sy;
            }
        }
        let floor = ground.unwrap_or(0.0);
        if y == f64::NEG_INFINITY {
            floor
        } else {
            jsmath::max(y, floor)
        }
    }
}

/// `buildPolyMeshDetail(chf, colliders)`: every mesh vertex snapped onto the surface nearest its own level; the
/// colliders stay on the field for the height layer.
pub fn build_poly_mesh_detail(chf: &mut Compact, colliders: ColliderSet) {
    let (cs, xmin, zmin, ground) = (chf.cs, chf.xmin, chf.zmin, chf.ground.map(|g| g.at));
    if let Some(mesh) = &mut chf.mesh {
        for v in &mut mesh.verts {
            v.y = colliders.surf_h_near(xmin + v.x * cs, zmin + v.z * cs, ground, Some(v.y));
        }
    }
    chf.colliders = Some(colliders);
}

/// What `find_path` and `reachable_from` query: the mesh, its grid frame, the height layer and the walk mask. Made
/// from a fresh bake (`Nav::from_compact`) or from shipped data (`hydrate_baked_nav`).
#[derive(Clone, Debug)]
pub struct Nav {
    pub mesh: Mesh,
    pub cs: f64,
    pub xmin: f64,
    pub zmin: f64,
    pub nx: usize,
    pub nz: usize,
    pub colliders: Option<ColliderSet>,
    /// The implicit floor's constant height (`chf.ground.at`), or None for none (reads 0).
    pub ground: Option<f64>,
    /// Hydrated only: one bit a cell, set where a walkable regioned span stands.
    pub walkmask: Option<Vec<u8>>,
    py: Vec<f64>,
    cen: Vec<(f64, f64)>,
}

impl Nav {
    fn new(
        mesh: Mesh,
        frame: (f64, f64, f64, usize, usize),
        colliders: Option<ColliderSet>,
        ground: Option<f64>,
        walkmask: Option<Vec<u8>>,
    ) -> Self {
        let py = mesh
            .polys
            .iter()
            .map(|p| p.verts.iter().fold(0.0, |y, &gi| y + mesh.verts[gi].y) / p.verts.len() as f64)
            .collect();
        let cen = mesh
            .polys
            .iter()
            .map(|p| {
                let (mut x, mut z) = (0.0, 0.0);
                for &gi in &p.verts {
                    x += mesh.verts[gi].x;
                    z += mesh.verts[gi].z;
                }
                (x / p.verts.len() as f64, z / p.verts.len() as f64)
            })
            .collect();
        let (cs, xmin, zmin, nx, nz) = frame;
        Self { mesh, cs, xmin, zmin, nx, nz, colliders, ground, walkmask, py, cen }
    }

    /// The queryable nav of a fresh bake (its mesh, height layer and ground), as the JS queries the chf itself.
    pub fn from_compact(chf: &Compact) -> Option<Self> {
        let mesh = chf.mesh.clone()?;
        Some(Self::new(
            mesh,
            (chf.cs, chf.xmin, chf.zmin, chf.nx, chf.nz),
            chf.colliders.clone(),
            chf.ground.map(|g| g.at),
            None,
        ))
    }

    /// `polyRefY`: a poly's own level, the mean of its vertices' y.
    pub fn poly_ref_y(&self, pi: usize) -> f64 {
        self.py[pi]
    }

    fn height_at(&self, wx: f64, wz: f64, near: Option<f64>) -> Option<f64> {
        self.colliders.as_ref().map(|c| c.surf_h_near(wx, wz, self.ground, near))
    }
}

/// `bakeNavData`'s compact form: grid x, z and y (to the millimetre) per vertex, the polys, their regions and the
/// walk mask (as bytes; the JS ships it base64).
#[derive(Clone, Debug, PartialEq)]
pub struct Baked {
    pub v: Vec<f64>,
    pub stride: usize,
    pub p: Vec<Vec<usize>>,
    pub reg: Vec<i32>,
    pub walk: Vec<u8>,
    pub cs: f64,
    pub xmin: f64,
    pub zmin: f64,
    pub nx: usize,
    pub nz: usize,
    pub nvp: usize,
}

/// `bakeNavData(chf)`. None when the field holds no mesh.
pub fn bake_nav_data(chf: &Compact) -> Option<Baked> {
    let mesh = chf.mesh.as_ref()?;
    let mut v = Vec::with_capacity(mesh.verts.len() * 3);
    for m in &mesh.verts {
        v.extend([m.x, m.z, js_round(m.y * 1000.0) / 1000.0]);
    }
    let cells = chf.nx * chf.nz;
    let mut walk = vec![0u8; cells.div_ceil(8)];
    for i in 0..cells {
        if chf.spans[i].iter().any(|s| s.walkable && s.reg != 0) {
            walk[i >> 3] |= 1 << (i & 7);
        }
    }
    Some(Baked {
        v,
        stride: 3,
        p: mesh.polys.iter().map(|p| p.verts.clone()).collect(),
        reg: mesh.polys.iter().map(|p| p.reg).collect(),
        walk,
        cs: chf.cs,
        xmin: chf.xmin,
        zmin: chf.zmin,
        nx: chf.nx,
        nz: chf.nz,
        nvp: mesh.nvp,
    })
}

/// `hydrateBakedNav(baked, colliders)` with the ground `navClient.hydrateHere` puts back. None when a poly names a
/// vertex the data does not hold (the JS throws there).
pub fn hydrate_baked_nav(baked: &Baked, colliders: ColliderSet, ground: Option<f64>) -> Option<Nav> {
    let st = if baked.stride == 0 { 2 } else { baked.stride };
    let n = baked.v.len() / st;
    let verts: Vec<MeshVert> = (0..n)
        .map(|i| MeshVert {
            x: baked.v[i * st],
            z: baked.v[i * st + 1],
            y: if st >= 3 { baked.v[i * st + 2] } else { 0.0 },
        })
        .collect();
    if baked.p.iter().flatten().any(|&gi| gi >= n) || baked.p.iter().any(Vec::is_empty) {
        return None;
    }
    let polys = baked
        .p
        .iter()
        .enumerate()
        .map(|(pi, vs)| Poly {
            verts: vs.clone(),
            reg: baked.reg.get(pi).copied().unwrap_or(0),
            neis: vec![-1; vs.len()],
        })
        .collect();
    let mesh = Mesh::new(verts, polys, baked.nvp);
    Some(Nav::new(
        mesh,
        (baked.cs, baked.xmin, baked.zmin, baked.nx, baked.nz),
        Some(colliders),
        ground,
        Some(baked.walk.clone()),
    ))
}

/// `locateScan`: containment, then the nearest edge within 2 grid units. `cand` None = every poly; `gy` (world y)
/// picks among containing polys the one on its level.
fn locate_scan(nav: &Nav, gx: f64, gz: f64, cand: Option<&[usize]>, gy: Option<f64>) -> i32 {
    let mesh = &nav.mesh;
    let cross = |a: &MeshVert, b: &MeshVert| (b.x - a.x) * (gz - a.z) - (gx - a.x) * (b.z - a.z);
    let (mut best, mut best_d, mut lvl, mut lvl_d) = (-1i32, f64::INFINITY, -1i32, f64::INFINITY);
    let n = cand.map_or(mesh.polys.len(), <[usize]>::len);
    for c in 0..n {
        let pi = cand.map_or(c, |l| l[c]);
        let v = &mesh.polys[pi].verts;
        let (mut inside, mut d) = (true, f64::INFINITY);
        for i in 0..v.len() {
            let (a, b) = (&mesh.verts[v[i]], &mesh.verts[v[(i + 1) % v.len()]]);
            if cross(a, b) < -1e-6 {
                inside = false;
            }
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let l2 = dx * dx + dz * dz;
            let mut t = if l2 != 0.0 && !l2.is_nan() { ((gx - a.x) * dx + (gz - a.z) * dz) / l2 } else { 0.0 };
            t = t.clamp(0.0, 1.0);
            d = jsmath::min(d, jsmath::hypot2(gx - (a.x + t * dx), gz - (a.z + t * dz)));
        }
        if inside {
            let Some(gy) = gy else { return pi as i32 };
            let dy = (nav.poly_ref_y(pi) - gy).abs();
            if dy < lvl_d {
                lvl_d = dy;
                lvl = pi as i32;
            }
            continue;
        }
        if d < best_d {
            best_d = d;
            best = pi as i32;
        }
    }
    if lvl >= 0 {
        return lvl;
    }
    if best_d <= 2.0 {
        best
    } else {
        -1
    }
}

/// `locatePoly`: the poly under world (wx, wz), through the locate index; -1 for none.
pub fn locate_poly(nav: &Nav, wx: f64, wz: f64, wy: Option<f64>) -> i32 {
    let (gx, gz) = ((wx - nav.xmin) / nav.cs, (wz - nav.zmin) / nav.cs);
    let Some(idx) = &nav.mesh.index else { return locate_scan(nav, gx, gz, None, wy) };
    let r = (
        clamp_b(jsmath::floor((gx - 2.0 - idx.x0) / LOC_B), idx.bx),
        clamp_b(jsmath::floor((gx + 2.0 - idx.x0) / LOC_B), idx.bx),
        clamp_b(jsmath::floor((gz - 2.0 - idx.z0) / LOC_B), idx.bz),
        clamp_b(jsmath::floor((gz + 2.0 - idx.z0) / LOC_B), idx.bz),
    );
    let (Some(i0), Some(i1), Some(k0), Some(k1)) = r else { return locate_scan(nav, gx, gz, Some(&[]), wy) };
    if i0 == i1 && k0 == k1 {
        return locate_scan(nav, gx, gz, Some(&idx.buckets[k0 * idx.bx + i0]), wy);
    }
    let mut cand: Vec<usize> = Vec::new();
    for k in k0..=k1 {
        for i in i0..=i1 {
            cand.extend_from_slice(&idx.buckets[k * idx.bx + i]);
        }
    }
    cand.sort_unstable();
    cand.dedup();
    locate_scan(nav, gx, gz, Some(&cand), wy)
}

/// `locatePolyLinear`: the index-free oracle.
pub fn locate_poly_linear(nav: &Nav, wx: f64, wz: f64) -> i32 {
    locate_scan(nav, (wx - nav.xmin) / nav.cs, (wz - nav.zmin) / nav.cs, None, None)
}

/// `polyAStar` without the obstacle overlay: the corridor of polys, or None.
fn poly_a_star(nav: &Nav, start: usize, goal: usize) -> Option<Vec<usize>> {
    let (mesh, cen) = (&nav.mesh, &nav.cen);
    let n = mesh.polys.len();
    let (mut g, mut f) = (vec![f64::INFINITY; n], vec![f64::INFINITY; n]);
    let (mut came, mut closed) = (vec![-1i32; n], vec![false; n]);
    let h = |pi: usize| jsmath::hypot2(cen[pi].0 - cen[goal].0, cen[pi].1 - cen[goal].1);
    g[start] = 0.0;
    f[start] = h(start);
    let mut open = vec![start];
    while !open.is_empty() {
        let mut bi = 0;
        for i in 1..open.len() {
            if f[open[i]] < f[open[bi]] {
                bi = i;
            }
        }
        let cur = open.remove(bi);
        if cur == goal {
            break;
        }
        if closed[cur] {
            continue;
        }
        closed[cur] = true;
        for &q in &mesh.polys[cur].neis {
            if q < 0 || closed[q as usize] {
                continue;
            }
            let q = q as usize;
            let ng = g[cur] + jsmath::hypot2(cen[cur].0 - cen[q].0, cen[cur].1 - cen[q].1);
            if ng < g[q] {
                g[q] = ng;
                came[q] = cur as i32;
                f[q] = ng + h(q);
                open.push(q);
            }
        }
    }
    if start != goal && came[goal] < 0 {
        return None;
    }
    let mut path = vec![goal];
    let mut c = goal;
    while c != start {
        let p = came[c];
        if p < 0 || path.len() > n {
            return None;
        }
        c = p as usize;
        path.push(c);
    }
    path.reverse();
    Some(path)
}

#[derive(Clone, Copy)]
struct G2 {
    x: f64,
    z: f64,
}

/// The simple stupid funnel over (left, right) portals: the corner points, grid coords.
fn funnel(portals: &[(G2, G2)]) -> Vec<G2> {
    let tri = |a: G2, b: G2, c: G2| (c.x - a.x) * (b.z - a.z) - (b.x - a.x) * (c.z - a.z);
    let eq = |a: G2, b: G2| (a.x - b.x).abs() < 1e-6 && (a.z - b.z).abs() < 1e-6;
    let mut pts = vec![portals[0].0];
    let (mut apex, mut left, mut right) = (portals[0].0, portals[0].0, portals[0].1);
    let (mut li, mut ri) = (0usize, 0usize);
    let mut i = 1;
    // the funnel restarts from its apex; a consistent corridor ends, the cap only stops a broken one
    let mut guard = (portals.len() + 1) * (portals.len() + 1) + 16;
    while i < portals.len() && guard > 0 {
        guard -= 1;
        let (l, r) = portals[i];
        if tri(apex, right, r) <= 0.0 {
            if eq(apex, right) || tri(apex, left, r) > 0.0 {
                right = r;
                ri = i;
            } else {
                pts.push(left);
                apex = left;
                let ai = li;
                right = apex;
                ri = ai;
                i = ai + 1;
                continue;
            }
        }
        if tri(apex, left, l) >= 0.0 {
            if eq(apex, left) || tri(apex, right, l) < 0.0 {
                left = l;
                li = i;
            } else {
                pts.push(right);
                apex = right;
                let ai = ri;
                left = apex;
                li = ai;
                i = ai + 1;
                continue;
            }
        }
        i += 1;
    }
    let end = portals[portals.len() - 1].0;
    if !eq(pts[pts.len() - 1], end) {
        pts.push(end);
    }
    pts
}

/// `solvePath`: the corridor and its waypoints, or None.
fn solve_path(nav: &Nav, start: [f64; 3], goal: [f64; 3]) -> Option<(Vec<usize>, Vec<[f64; 3]>)> {
    let mesh = &nav.mesh;
    if mesh.polys.is_empty() {
        return None;
    }
    let (cs, xmin, zmin) = (nav.cs, nav.xmin, nav.zmin);
    let s_pi = locate_poly(nav, start[0], start[2], Some(start[1]));
    let g_pi = locate_poly(nav, goal[0], goal[2], Some(goal[1]));
    if s_pi < 0 || g_pi < 0 {
        return None;
    }
    let corridor = poly_a_star(nav, s_pi as usize, g_pi as usize)?;
    let s_g = G2 { x: (start[0] - xmin) / cs, z: (start[2] - zmin) / cs };
    let g_g = G2 { x: (goal[0] - xmin) / cs, z: (goal[2] - zmin) / cs };
    let mut portals = vec![(s_g, s_g)];
    for k in 0..corridor.len().saturating_sub(1) {
        let a = &mesh.polys[corridor[k]];
        let b = corridor[k + 1] as i32;
        let e = a.neis.iter().position(|&q| q == b)?;
        let head = mesh.verts[a.verts[(e + 1) % a.verts.len()]];
        let tail = mesh.verts[a.verts[e]];
        portals.push((G2 { x: head.x, z: head.z }, G2 { x: tail.x, z: tail.z }));
    }
    portals.push((g_g, g_g));
    let points = funnel(&portals)
        .into_iter()
        .map(|c| {
            let (wx, wz) = (xmin + c.x * cs, zmin + c.z * cs);
            let pi = locate_scan(nav, c.x, c.z, Some(&corridor), None);
            let near = if pi >= 0 { Some(nav.poly_ref_y(pi as usize)) } else { None };
            [wx, nav.height_at(wx, wz, near).unwrap_or(0.0), wz]
        })
        .collect();
    Some((corridor, points))
}

/// `findPath(chf, start, goal)`: world waypoints `[x, y, z]` (heights off the true surface), or None when an end
/// is off the mesh or no corridor joins them.
pub fn find_path(nav: &Nav, start: [f64; 3], goal: [f64; 3]) -> Option<Vec<[f64; 3]>> {
    solve_path(nav, start, goal).map(|s| s.1)
}

/// `REACH_LEVEL_M`: how far a point may stand from the surface of the floor it is located onto (m).
pub const REACH_LEVEL_M: f64 = 1.0;

/// `reachableFrom`'s answer: the polys a walk reaches from its start.
#[derive(Clone, Debug)]
pub struct Reach<'a> {
    nav: &'a Nav,
    seen: Vec<bool>,
}

impl Reach<'_> {
    /// Whether `p` is located on a reached poly and stands within `REACH_LEVEL_M` of its surface.
    pub fn test(&self, p: [f64; 3]) -> bool {
        let pi = locate_poly(self.nav, p[0], p[2], Some(p[1]));
        if pi < 0 || !self.seen[pi as usize] {
            return false;
        }
        let ry = self.nav.poly_ref_y(pi as usize);
        let y = self.nav.height_at(p[0], p[2], Some(ry)).unwrap_or(ry);
        y.is_finite() && (y - p[1]).abs() <= REACH_LEVEL_M
    }
}

/// `reachableFrom(chf, start)`: the floor a walk reaches from `start`, or None when it stands on no poly.
pub fn reachable_from(nav: &Nav, start: [f64; 3]) -> Option<Reach<'_>> {
    if nav.mesh.polys.is_empty() {
        return None;
    }
    let s = locate_poly(nav, start[0], start[2], Some(start[1]));
    if s < 0 {
        return None;
    }
    let mut seen = vec![false; nav.mesh.polys.len()];
    seen[s as usize] = true;
    let mut stack = vec![s as usize];
    while let Some(cur) = stack.pop() {
        for &q in &nav.mesh.polys[cur].neis {
            if q >= 0 && !seen[q as usize] {
                seen[q as usize] = true;
                stack.push(q as usize);
            }
        }
    }
    Some(Reach { nav, seen })
}
