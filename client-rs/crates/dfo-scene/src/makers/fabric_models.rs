//! src/world/imperialFabricModels.js: a fabric cell's model - its plots' walls and roofs, its stairs, bridges, yard walls, sheds,
//! wells, fountains, statues and the sewers' covers in its streets. Built as the JS's MeshBuilder lays it: W negates
//! z itself, and the model is neither re-textured nor turned north.

// The JS's own tests kept as written: `!(a < b)` is true for NaN, `x % n == 0` reads as the JS's.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_clamp
)]

use super::fabric::{
    fabric_cell, outward_of, stair, street_kind, Bridge, CellLayout, Plot, Quad, Roof, RunKind, Stair, StreetKind, BAY,
    LEDGE_Y, PARAPET, PAVEMENT_H, PAVEMENT_W, SHED_H, SHED_W, SQUARE_FOUNTAIN_H, SQUARE_FOUNTAIN_R, STAIR_DEPTH,
    STATUE_FIGURE, STATUE_PLINTH, STATUE_PLINTH_H, STOREY, WELL_EAVE, WELL_H, WELL_R, WELL_RIDGE, WELL_ROOF_H,
    YARD_WALL_H, YARD_WALL_T,
};
use super::imperial::IMPERIAL_CELLS;
use super::imperial_city::{hy, imperial_cell_rect, P2};
use super::js::{cos, hypot, round, sin, PI};
use super::meshkit::{MeshBuilder, Model, Tex, Uv, V3};
use super::paint::art;
use super::sewers::{sewer_branch_covers, sewer_covers_in, Cover, CoverKind, COVER_R};
use super::shapes::{cap_art, robed_figure};
use std::rc::Rc;

/// IMPERIAL_FABRIC_MODEL: a cell's fabric model is this plus row * IMPERIAL_CELLS + column.
pub const IMPERIAL_FABRIC_MODEL: u32 = 7_000_000;

const STONE: Tex = cap_art(art::WALL_STONE);
const PAVING: Tex = cap_art(art::BRIDGE_STONE);
const TIMBER: Tex = cap_art(art::TIMBER);
const MARBLE: Tex = cap_art(art::MARBLE);
const ROOF_TEX: Tex = cap_art(art::ROOF);
const WATER: Tex = cap_art(art::WATER);
const DARK: Tex = cap_art(art::DARK);
const PIC: f64 = 1.6;
const PLAIN_TOP: f64 = -92.0 / 128.0;
const PLAIN_PER_M: f64 = 57.0 / 128.0 / (STOREY / 2.0);

fn w(x: f64, y: f64, z: f64) -> V3 {
    [x, y, -z]
}

#[allow(clippy::too_many_arguments)]
fn wall_face(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, y0: f64, y1: f64, n: P2, v_top: f64, bay: f64) {
    if y1 - y0 < 1e-3 {
        return;
    }
    let len = hy(b[0] - a[0], b[1] - a[1]);
    let u = len / bay;
    let v0 = (y0 - v_top) / STOREY;
    let v1 = (y1 - v_top) / STOREY;
    mb.quad_uv(
        tex,
        w(a[0], y0, a[1]),
        w(b[0], y0, b[1]),
        w(b[0], y1, b[1]),
        w(a[0], y1, a[1]),
        w(n[0], 0.0, n[1]),
        [[0.0, v0], [u, v0], [u, v1], [0.0, v1]],
    );
}

fn whole_bay(a: P2, b: P2) -> f64 {
    let len = hy(b[0] - a[0], b[1] - a[1]);
    len / round(len / BAY).max(1.0)
}

#[allow(clippy::too_many_arguments)]
fn storeys(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, y0: f64, h: f64, n: P2) {
    let bay = whole_bay(a, b);
    let k = ((h - y0) / STOREY + 1e-6).floor();
    let foot = h - k * STOREY;
    if k > 0.0 {
        wall_face(mb, tex, a, b, foot, h, n, h, bay);
    }
    plain_band(mb, tex, a, b, y0, foot, n, bay);
    if y0 > -0.5 {
        plain_band(mb, tex, a, b, -0.5, y0.min(0.0), n, bay);
    }
}

#[allow(clippy::too_many_arguments)]
fn plain_band(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, y0: f64, y1: f64, n: P2, bay: f64) {
    let u = hy(b[0] - a[0], b[1] - a[1]) / bay;
    let mut top = y1;
    while top - y0 > 1e-3 {
        let bot = y0.max(top - STOREY / 2.0);
        let v0 = PLAIN_TOP - (top - bot) * PLAIN_PER_M;
        mb.quad_uv(
            tex,
            w(a[0], bot, a[1]),
            w(b[0], bot, b[1]),
            w(b[0], top, b[1]),
            w(a[0], top, a[1]),
            w(n[0], 0.0, n[1]),
            [[0.0, v0], [u, v0], [u, PLAIN_TOP], [0.0, PLAIN_TOP]],
        );
        top -= STOREY / 2.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn gable(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, h: f64, r: P2, ridge: f64, n: P2) {
    let bay = whole_bay(a, b);
    let len = hy(b[0] - a[0], b[1] - a[1]);
    let t = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
    let at = |p: P2, y: f64| {
        let s = (y - h) / (ridge - h);
        [p[0] + (r[0] - p[0]) * s, p[1] + (r[1] - p[1]) * s]
    };
    let uu = |p: P2| ((p[0] - a[0]) * t[0] + (p[1] - a[1]) * t[1]) / bay;
    let nn = w(n[0], 0.0, n[1]);
    let mut bot = h;
    while ridge - bot > 1e-3 {
        let top = ridge.min(bot + STOREY / 2.0);
        let v0 = PLAIN_TOP - (top - bot) * PLAIN_PER_M;
        let [p0, p1, p2, p3] = [at(a, bot), at(b, bot), at(b, top), at(a, top)];
        if top >= ridge - 1e-6 {
            mb.tri_uv(
                tex,
                w(p0[0], bot, p0[1]),
                w(p1[0], bot, p1[1]),
                w(r[0], ridge, r[1]),
                nn,
                [uu(p0), v0],
                [uu(p1), v0],
                [uu(r), PLAIN_TOP],
            );
        } else {
            mb.quad_uv(
                tex,
                w(p0[0], bot, p0[1]),
                w(p1[0], bot, p1[1]),
                w(p2[0], top, p2[1]),
                w(p3[0], top, p3[1]),
                nn,
                [[uu(p0), v0], [uu(p1), v0], [uu(p2), PLAIN_TOP], [uu(p3), PLAIN_TOP]],
            );
        }
        bot += STOREY / 2.0;
    }
}

fn flat(mb: &mut MeshBuilder, tex: Tex, q: &Quad, y: f64, up: f64) {
    let uv: [Uv; 4] = q.map(|p| [p[0] / PIC, p[1] / PIC]);
    mb.quad_uv(
        tex,
        w(q[0][0], y, q[0][1]),
        w(q[1][0], y, q[1][1]),
        w(q[2][0], y, q[2][1]),
        w(q[3][0], y, q[3][1]),
        [0.0, up, 0.0],
        uv,
    );
}

#[allow(clippy::too_many_arguments)]
fn slab(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, n: P2, out: f64, y0: f64, y1: f64, bottom: bool, back: bool) {
    let c = [b[0] + n[0] * out, b[1] + n[1] * out];
    let d = [a[0] + n[0] * out, a[1] + n[1] * out];
    let q = [a, b, c, d];
    flat(mb, tex, &q, y1, 1.0);
    if bottom && y0 > 0.05 {
        flat(mb, tex, &q, y0, -1.0);
    }
    let len = hy(b[0] - a[0], b[1] - a[1]);
    let t = if len != 0.0 { [(b[0] - a[0]) / len, (b[1] - a[1]) / len] } else { [1.0, 0.0] };
    wall_face(mb, tex, d, c, y0, y1, n, y1, PIC * 2.0);
    wall_face(mb, tex, a, d, y0, y1, [-t[0], -t[1]], y1, PIC * 2.0);
    wall_face(mb, tex, c, b, y0, y1, t, y1, PIC * 2.0);
    if back {
        wall_face(mb, tex, b, a, y0, y1, [-n[0], -n[1]], y1, PIC * 2.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn free_wall(mb: &mut MeshBuilder, tex: Tex, a: P2, b: P2, thick: f64, y0: f64, y1: f64) {
    let len = hy(b[0] - a[0], b[1] - a[1]);
    if len < 1e-3 {
        return;
    }
    let n = [-(b[1] - a[1]) / len, (b[0] - a[0]) / len];
    let h = thick / 2.0;
    slab(
        mb,
        tex,
        [a[0] - n[0] * h, a[1] - n[1] * h],
        [b[0] - n[0] * h, b[1] - n[1] * h],
        n,
        thick,
        y0,
        y1,
        false,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn post(mb: &mut MeshBuilder, tex: Tex, x: f64, z: f64, s: f64, y0: f64, y1: f64) {
    let h = s / 2.0;
    let q = [[x - h, z - h], [x + h, z - h], [x + h, z + h], [x - h, z + h]];
    flat(mb, tex, &q, y1, 1.0);
    for e in 0..4 {
        wall_face(mb, tex, q[e], q[(e + 1) & 3], y0, y1, outward_of(&q, e), y1, PIC * 2.0);
    }
}

const BALCONY_FLOORS: [f64; 2] = [STOREY * 1.5, STOREY * 2.0];

fn balcony_floor(h: f64) -> f64 {
    BALCONY_FLOORS[if round(h / (STOREY / 2.0)) % 2.0 == 0.0 { 1 } else { 0 }]
}

fn build_plot(mb: &mut MeshBuilder, p: &Plot, party: u32, stairs: &[Rc<Stair>]) {
    let wall_t = p.wall;
    let ground_t = p.ground;
    for e in 0..4 {
        let a = p.q[e];
        let b = p.q[(e + 1) & 3];
        let n = outward_of(&p.q, e);
        let front = p.out & (1 << e) != 0;
        if !front && party & (1 << e) != 0 {
            plain_band(mb, wall_t, a, b, -0.5, p.h, n, whole_bay(a, b));
        } else if front && p.h > STOREY + 0.5 {
            wall_face(mb, ground_t, a, b, 0.0, STOREY, n, STOREY, whole_bay(a, b));
            plain_band(mb, wall_t, a, b, -0.5, 0.0, n, whole_bay(a, b));
            storeys(mb, wall_t, a, b, STOREY, p.h, n);
        } else {
            storeys(mb, wall_t, a, b, 0.0, p.h, n);
        }
        if !front {
            continue;
        }
        let len = hy(b[0] - a[0], b[1] - a[1]);
        let under = stair_spans(stairs, a, b, n, 0.1);
        let on = along_of(a, b);
        if p.ledge && len > 2.0 && p.h > LEDGE_Y + 2.0 {
            for [u0, u1] in open_runs(len, &under, 0.5) {
                slab(mb, STONE, on(u0), on(u1), n, 0.42, LEDGE_Y - 0.3, LEDGE_Y, true, false);
            }
        }
        let y = balcony_floor(p.h);
        if p.balcony != 0 && len > 4.0 && y + STOREY <= p.h + 1e-6 {
            let pb = p.balcony as f64;
            for k in 0..p.balcony {
                let t0 = (k as f64 + 0.5) / (pb + 0.5) - 0.18;
                let t1 = t0 + 0.36;
                if under.iter().any(|&[u0, u1]| t1 * len > u0 - 0.5 && t0 * len < u1 + 0.5) {
                    continue;
                }
                let aa = [a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0];
                let bp = [a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1];
                slab(mb, TIMBER, aa, bp, n, 1.1, y - 0.25, y, true, false);
                let c = [bp[0] + n[0] * 1.05, bp[1] + n[1] * 1.05];
                let d = [aa[0] + n[0] * 1.05, aa[1] + n[1] * 1.05];
                free_wall(mb, TIMBER, d, c, 0.08, y, y + 0.95);
            }
        }
        if street_kind(p.sw[e]) == StreetKind::Main && len > 1.0 {
            slab(mb, PAVING, a, b, n, PAVEMENT_W, 0.0, PAVEMENT_H, false, false);
        }
    }
    let roof_t = p.roof_tex;
    if p.roof == Roof::Flat {
        flat(mb, PAVING, &p.q, p.h, 1.0);
        for e in 0..4 {
            if p.out & (1 << e) == 0 {
                continue;
            }
            let a = p.q[e];
            let b = p.q[(e + 1) & 3];
            let n = outward_of(&p.q, e);
            let on = along_of(a, b);
            let heads: Vec<[f64; 2]> =
                stairs.iter().filter(|s| s.key == p.key && s.edge == e).map(|s| head_span(s, a, b, n)).collect();
            for [u0, u1] in open_runs(hy(b[0] - a[0], b[1] - a[1]), &heads, 0.05) {
                let aa = on(u0);
                let bp = on(u1);
                slab(
                    mb,
                    STONE,
                    [aa[0] - n[0] * 0.4, aa[1] - n[1] * 0.4],
                    [bp[0] - n[0] * 0.4, bp[1] - n[1] * 0.4],
                    n,
                    0.4,
                    p.h,
                    p.h + PARAPET,
                    false,
                    true,
                );
            }
        }
        return;
    }
    let q = p.q;
    let mid = |u: P2, v: P2| [(u[0] + v[0]) / 2.0, (u[1] + v[1]) / 2.0];
    // Each side's and gable's first corner's index in q (the JS's q.indexOf).
    let (s0, s1, g0, g1) =
        if p.roof == Roof::GableS { ((0, 1), (2, 3), (3, 0), (1, 2)) } else { ((1, 2), (3, 0), (0, 1), (2, 3)) };
    let r0 = mid(q[g0.0], q[g0.1]);
    let r1 = mid(q[g1.0], q[g1.1]);
    for (ia, ib) in [s0, s1] {
        let (a, b) = (q[ia], q[ib]);
        let (rb, ra) =
            if hy(r1[0] - b[0], r1[1] - b[1]) < hy(r0[0] - b[0], r0[1] - b[1]) { (r1, r0) } else { (r0, r1) };
        let along = hy(b[0] - a[0], b[1] - a[1]);
        let up = hy(hy(rb[0] - b[0], rb[1] - b[1]), p.ridge - p.h);
        let n = outward_of(&q, ia);
        let slope = [n[0] * (p.ridge - p.h), hy(rb[0] - b[0], rb[1] - b[1]), n[1] * (p.ridge - p.h)];
        let sl = hypot(&slope);
        mb.quad_uv(
            roof_t,
            w(a[0], p.h, a[1]),
            w(b[0], p.h, b[1]),
            w(rb[0], p.ridge, rb[1]),
            w(ra[0], p.ridge, ra[1]),
            w(slope[0] / sl, slope[1] / sl, slope[2] / sl),
            [[0.0, -up / PIC], [along / PIC, -up / PIC], [along / PIC, 0.0], [0.0, 0.0]],
        );
    }
    for (ia, ib) in [g0, g1] {
        let (a, b) = (q[ia], q[ib]);
        gable(mb, wall_t, a, b, p.h, mid(a, b), p.ridge, outward_of(&q, ia));
    }
}

fn in_quad(q: &Quad, x: f64, z: f64) -> bool {
    super::fabric::in_quad(q, x, z)
}

fn party_edges(l: &CellLayout, p: &Rc<Plot>) -> u32 {
    let mut bits = 0;
    for e in 0..4 {
        if p.out & (1 << e) != 0 {
            continue;
        }
        let a = p.q[e];
        let b = p.q[(e + 1) & 3];
        let n = outward_of(&p.q, e);
        for s in [0.25, 0.5, 0.75] {
            let x = a[0] + (b[0] - a[0]) * s + n[0] * 0.3;
            let z = a[1] + (b[1] - a[1]) * s + n[1] * 0.3;
            if l.near.iter().any(|o| !Rc::ptr_eq(o, p) && in_quad(&o.q, x, z)) {
                bits |= 1 << e;
                break;
            }
        }
    }
    bits
}

fn along_of(a: P2, b: P2) -> impl Fn(f64) -> P2 {
    let l = match hy(b[0] - a[0], b[1] - a[1]) {
        0.0 => 1.0,
        l => l,
    };
    move |u| [a[0] + ((b[0] - a[0]) * u) / l, a[1] + ((b[1] - a[1]) * u) / l]
}

fn span_on(s: &Stair, a: P2, b: P2, n: P2, x0: f64, x1: f64) -> Option<[f64; 2]> {
    let len = hy(b[0] - a[0], b[1] - a[1]);
    let e = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
    if s.n[0] * n[0] + s.n[1] * n[1] < 0.98
        || ((a[0] - s.at[0]) * s.n[0] + (a[1] - s.at[1]) * s.n[1]).abs() > stair::TOL + 0.05
    {
        return None;
    }
    let u = |x: f64| (s.at[0] + s.t[0] * x - a[0]) * e[0] + (s.at[1] + s.t[1] * x - a[1]) * e[1];
    let u0 = u(x0).min(u(x1)).max(0.0);
    let u1 = u(x0).max(u(x1)).min(len);
    if u1 > u0 {
        Some([u0, u1])
    } else {
        None
    }
}

fn stair_spans(stairs: &[Rc<Stair>], a: P2, b: P2, n: P2, pad: f64) -> Vec<[f64; 2]> {
    stairs.iter().filter_map(|s| span_on(s, a, b, n, -pad, s.len + pad)).collect()
}

fn head_span(s: &Stair, a: P2, b: P2, n: P2) -> [f64; 2] {
    span_on(s, a, b, n, s.len - stair::HEAD, s.len - stair::WALL).unwrap_or([0.0, 0.0])
}

fn open_runs(len: f64, spans: &[[f64; 2]], min: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let mut at: f64 = 0.0;
    let mut sorted = spans.to_vec();
    dfo_js::sort_by(&mut sorted, |p, q| p[0] - q[0]);
    for [u0, u1] in sorted {
        if u0 - at > min {
            out.push([at, u0]);
        }
        at = at.max(u1);
    }
    if len - at > min {
        out.push([at, len]);
    }
    out
}

const STAIR_COURSE_TOP: f64 = 21.0;
const STAIR_COURSE_ROWS: f64 = 16.0;
const CAP_H: f64 = 0.1;
const CAP_OVER: f64 = 0.04;
const NEWEL_SIDE: f64 = 0.42;
const NEWEL_OVER: f64 = 0.3;
const NEWEL_CAP: f64 = 0.54;
const NEWEL_CAP_H: f64 = 0.12;

struct StairRun {
    xa: f64,
    ha: f64,
    xb: f64,
    hb: f64,
    solid: bool,
    landing: bool,
}

fn build_stair(mb: &mut MeshBuilder, s: &Stair) {
    let pave = PAVING;
    let stone = STONE;
    let d = STAIR_DEPTH;
    let iw = stair::WIDTH;
    let inn = -stair::INTO;
    let rr = stair::RAIL;
    let th = stair::WAIST;
    let pp = |x: f64, o: f64| [s.at[0] + s.t[0] * x + s.n[0] * o, s.at[1] + s.t[1] * x + s.n[1] * o];
    let v = |x: f64, y: f64, o: f64| {
        let p = pp(x, o);
        w(p[0], y, p[1])
    };
    let along = w(s.t[0], 0.0, s.t[1]);
    let back = w(-s.t[0], 0.0, -s.t[1]);
    let out = w(s.n[0], 0.0, s.n[1]);
    let wallward = w(-s.n[0], 0.0, -s.n[1]);
    let v_n = -STAIR_COURSE_TOP / 64.0;
    let v_b = -(STAIR_COURSE_TOP + STAIR_COURSE_ROWS) / 64.0;
    #[allow(clippy::too_many_arguments)]
    let side =
        |mb: &mut MeshBuilder, tex: Tex, o: f64, x0: f64, x1: f64, y0a: f64, y0b: f64, y1a: f64, y1b: f64, n: V3| {
            mb.quad_uv(
                tex,
                v(x0, y0a, o),
                v(x1, y0b, o),
                v(x1, y1b, o),
                v(x0, y1a, o),
                n,
                [[x0 / PIC, y0a / PIC], [x1 / PIC, y0b / PIC], [x1 / PIC, y1b / PIC], [x0 / PIC, y1a / PIC]],
            )
        };
    let end = |mb: &mut MeshBuilder, tex: Tex, x: f64, o0: f64, o1: f64, y0: f64, y1: f64, n: V3| {
        mb.quad_uv(
            tex,
            v(x, y0, o0),
            v(x, y0, o1),
            v(x, y1, o1),
            v(x, y1, o0),
            n,
            [[o0 / PIC, y0 / PIC], [o1 / PIC, y0 / PIC], [o1 / PIC, y1 / PIC], [o0 / PIC, y1 / PIC]],
        )
    };
    #[allow(clippy::too_many_arguments)]
    let boxed = |mb: &mut MeshBuilder, tex: Tex, x0: f64, x1: f64, o0: f64, o1: f64, y0: f64, y1: f64, top: bool| {
        if top {
            flat(mb, tex, &[pp(x0, o0), pp(x1, o0), pp(x1, o1), pp(x0, o1)], y1, 1.0);
        }
        side(mb, tex, o1, x0, x1, y0, y0, y1, y1, out);
        side(mb, tex, o0, x0, x1, y0, y0, y1, y1, wallward);
        end(mb, tex, x1, o0, o1, y0, y1, along);
        end(mb, tex, x0, o0, o1, y0, y1, back);
    };
    let mut runs: Vec<StairRun> = vec![];
    let mut k = 0.0;
    let mut flights = 0;
    let mut last: Option<[f64; 2]> = None;
    for g in &s.runs {
        if g.kind == RunKind::Flight {
            let mut i = 1.0;
            while i <= g.m {
                let x = g.s0 + (i - 1.0) * stair::TREAD;
                let y0 = g.y + (i - 1.0) * s.rise;
                let y1 = y0 + s.rise;
                let sh = (k * 0.618) % 1.0;
                let u0 = inn / PIC + sh;
                let u1 = iw / PIC + sh;
                mb.quad_uv(
                    pave,
                    v(x, y0, inn),
                    v(x, y0, iw),
                    v(x, y1, iw),
                    v(x, y1, inn),
                    back,
                    [[u0, v_b], [u1, v_b], [u1, v_n], [u0, v_n]],
                );
                if i < g.m {
                    mb.quad_uv(
                        pave,
                        v(x, y1, inn),
                        v(x, y1, iw),
                        v(x + stair::TREAD, y1, iw),
                        v(x + stair::TREAD, y1, inn),
                        [0.0, 1.0, 0.0],
                        [[u0, v_n], [u1, v_n], [u1, v_b], [u0, v_b]],
                    );
                }
                i += 1.0;
                k += 1.0;
            }
            let a = if flights != 0 { [g.s0 - stair::TREAD, g.y] } else { [g.s0, g.y + s.rise] };
            if let Some(l) = last {
                runs.push(StairRun {
                    xa: l[0],
                    ha: l[1],
                    xb: a[0],
                    hb: a[1],
                    solid: flights == 1,
                    landing: flights > 1,
                });
            }
            runs.push(StairRun {
                xa: a[0],
                ha: a[1],
                xb: g.s1,
                hb: g.y + g.m * s.rise,
                solid: flights == 0,
                landing: false,
            });
            last = Some([g.s1, g.y + g.m * s.rise]);
            flights += 1;
        } else {
            let o0 = if g.kind == RunKind::Head { 0.0 } else { inn };
            mb.quad_uv(
                pave,
                v(g.s0, g.y, o0),
                v(g.s1, g.y, o0),
                v(g.s1, g.y, iw),
                v(g.s0, g.y, iw),
                [0.0, 1.0, 0.0],
                [[g.s0 / PIC, o0 / PIC], [g.s1 / PIC, o0 / PIC], [g.s1 / PIC, iw / PIC], [g.s0 / PIC, iw / PIC]],
            );
            if g.kind == RunKind::Head {
                if let Some(l) = last {
                    runs.push(StairRun {
                        xa: l[0],
                        ha: l[1],
                        xb: g.s1 - stair::WALL,
                        hb: g.y,
                        solid: flights == 1,
                        landing: false,
                    });
                }
            }
        }
    }
    let len = s.len;
    let hh = s.top;
    for (n, r) in runs.iter().enumerate() {
        let StairRun { xa, ha, xb, hb, solid, .. } = *r;
        let rake = if (hb - ha).abs() > 1e-6 { s.rise } else { 0.0 };
        let slope = (hb - ha) / (xb - xa);
        let nl = hy(slope, 1.0);
        side(
            mb,
            stone,
            d,
            xa,
            xb,
            if solid { -0.3 } else { ha - th },
            if solid { -0.3 } else { hb - th },
            ha + rr,
            hb + rr,
            out,
        );
        side(mb, stone, iw, xa, xb, ha - rake, hb - rake, ha + rr + CAP_H, hb + rr + CAP_H, wallward);
        let ya = ha + rr + CAP_H;
        let yb = hb + rr + CAP_H;
        let po = d + CAP_OVER;
        mb.quad_uv(
            pave,
            v(xa, ya, iw),
            v(xb, yb, iw),
            v(xb, yb, po),
            v(xa, ya, po),
            w((-slope * s.t[0]) / nl, 1.0 / nl, (-slope * s.t[1]) / nl),
            [[xa / PIC, iw / PIC], [xb / PIC, iw / PIC], [xb / PIC, po / PIC], [xa / PIC, po / PIC]],
        );
        side(mb, pave, po, xa, xb, ha + rr, hb + rr, ya, yb, out);
        if solid {
            if runs.get(n + 1).is_some_and(|nx| !nx.solid) {
                end(mb, stone, xb, inn, d, -0.3, hb - th, along);
            }
            continue;
        }
        mb.quad_uv(
            stone,
            v(xa, ha - th, inn),
            v(xb, hb - th, inn),
            v(xb, hb - th, d),
            v(xa, ha - th, d),
            w((slope * s.t[0]) / nl, -1.0 / nl, (slope * s.t[1]) / nl),
            [[xa / PIC, inn / PIC], [xb / PIC, inn / PIC], [xb / PIC, d / PIC], [xa / PIC, d / PIC]],
        );
        if r.landing {
            let m = (xa + xb) / 2.0;
            boxed(mb, stone, m - stair::PIER / 2.0, m + stair::PIER / 2.0, d - stair::PIER, d, -0.3, ha - th, false);
        }
    }
    end(mb, stone, len, inn, d, -0.3, hh + rr, along);
    end(mb, stone, len - stair::WALL, inn, iw, hh, hh + rr, back);
    end(mb, stone, len - stair::WALL, inn, d, -0.3, hh - th, back);
    side(mb, stone, d, len - stair::WALL, len, -0.3, -0.3, hh + rr, hh + rr, out);
    boxed(mb, pave, len - stair::WALL - CAP_OVER, len + CAP_OVER, inn, d + CAP_OVER, hh + rr, hh + rr + CAP_H, true);
    let top = s.y0 + s.rise + rr + NEWEL_OVER;
    boxed(mb, stone, 0.0, NEWEL_SIDE, d - NEWEL_SIDE, d, -0.3, top, true);
    boxed(
        mb,
        pave,
        NEWEL_SIDE / 2.0 - NEWEL_CAP / 2.0,
        NEWEL_SIDE / 2.0 + NEWEL_CAP / 2.0,
        d - NEWEL_SIDE / 2.0 - NEWEL_CAP / 2.0,
        d - NEWEL_SIDE / 2.0 + NEWEL_CAP / 2.0,
        top,
        top + NEWEL_CAP_H,
        true,
    );
}

fn build_bridge(mb: &mut MeshBuilder, br: &Bridge) {
    let hw = br.width / 2.0;
    let t = [-br.n[1], br.n[0]];
    let a = [br.from[0] + t[0] * hw, br.from[1] + t[1] * hw];
    let b = [br.from[0] - t[0] * hw, br.from[1] - t[1] * hw];
    slab(mb, TIMBER, b, a, br.n, br.len, br.y - 0.3, br.y + 0.05, true, false);
    for sd in [a, b] {
        free_wall(mb, TIMBER, sd, [sd[0] + br.n[0] * br.len, sd[1] + br.n[1] * br.len], 0.1, br.y + 0.05, br.y + 1.0);
    }
}

fn build_statue(mb: &mut MeshBuilder, at: P2, seed: u32) {
    post(mb, MARBLE, at[0], at[1], STATUE_PLINTH, -0.3, STATUE_PLINTH_H);
    let a = ((seed % 8) as f64 / 8.0) * PI * 2.0;
    let face = [cos(a), sin(a)];
    let mut fig = MeshBuilder::new();
    robed_figure(&mut fig, MARBLE, at[0], at[1], STATUE_PLINTH_H, STATUE_FIGURE, face, (seed % 4) as i32);
    for g in &fig.groups {
        for i in (0..g.indices.len()).step_by(3) {
            let p = |k: usize| {
                let v = g.indices[i + k] as usize * 3;
                [g.positions[v], g.positions[v + 1], -g.positions[v + 2]]
            };
            let v = g.indices[i] as usize * 3;
            let n = [g.normals[v], g.normals[v + 1], -g.normals[v + 2]];
            mb.tri(MARBLE, p(0), p(1), p(2), n);
        }
    }
}

fn build_well(mb: &mut MeshBuilder, [x, z]: P2) {
    let n = 8.0;
    let r = WELL_R;
    for i in 0..8 {
        let a0 = (i as f64 / n) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let p0 = [x + cos(a0) * r, z + sin(a0) * r];
        let p1 = [x + cos(a1) * r, z + sin(a1) * r];
        wall_face(mb, STONE, p0, p1, -0.2, WELL_H, [cos(am), sin(am)], WELL_H, PIC * 2.0);
        mb.tri(STONE, w(x, WELL_H, z), w(p0[0], WELL_H, p0[1]), w(p1[0], WELL_H, p1[1]), [0.0, 1.0, 0.0]);
    }
    for sd in [1.0, -1.0] {
        post(mb, TIMBER, x + sd * (r + 0.1), z, 0.18, 0.0, WELL_ROOF_H);
    }
    let e = r + WELL_EAVE;
    let y0 = WELL_ROOF_H;
    let y1 = WELL_ROOF_H + 0.7;
    for sd in [1.0, -1.0] {
        let a = [x - e, z + sd * WELL_RIDGE];
        let b = [x + e, z + sd * WELL_RIDGE];
        mb.quad_uv(
            ROOF_TEX,
            w(a[0], y0, a[1]),
            w(b[0], y0, b[1]),
            w(b[0], y1, z),
            w(a[0], y1, z),
            w(0.0, 0.79, sd * 0.62),
            [[0.0, -1.0], [1.0, -1.0], [1.0, 0.0], [0.0, 0.0]],
        );
    }
}

fn build_square_fountain(mb: &mut MeshBuilder, [x, z]: P2) {
    let n = 8.0;
    let r = SQUARE_FOUNTAIN_R;
    let k = 0.7;
    for i in 0..8 {
        let a0 = (i as f64 / n) * PI * 2.0;
        let a1 = ((i + 1) as f64 / n) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let c = cos(am);
        let s = sin(am);
        let p0 = [x + cos(a0) * r, z + sin(a0) * r];
        let p1 = [x + cos(a1) * r, z + sin(a1) * r];
        let q0 = [x + cos(a0) * (r - 0.4), z + sin(a0) * (r - 0.4)];
        let q1 = [x + cos(a1) * (r - 0.4), z + sin(a1) * (r - 0.4)];
        wall_face(mb, STONE, p0, p1, -0.2, k, [c, s], k, PIC * 2.0);
        wall_face(mb, STONE, q1, q0, 0.1, k, [-c, -s], k, PIC * 2.0);
        mb.quad(STONE, w(p0[0], k, p0[1]), w(p1[0], k, p1[1]), w(q1[0], k, q1[1]), w(q0[0], k, q0[1]), [0.0, 1.0, 0.0]);
        mb.tri(WATER, w(x, 0.45, z), w(q0[0], 0.45, q0[1]), w(q1[0], 0.45, q1[1]), [0.0, 1.0, 0.0]);
    }
    post(mb, MARBLE, x, z, 0.6, 0.0, SQUARE_FOUNTAIN_H);
    post(mb, MARBLE, x, z, 1.8, SQUARE_FOUNTAIN_H - 0.4, SQUARE_FOUNTAIN_H);
}

fn build_cover(mb: &mut MeshBuilder, cv: &Cover) {
    let manhole = cv.kind == CoverKind::Manhole;
    let r = if manhole { COVER_R } else { 0.45 };
    let n = if manhole { 8.0 } else { 4.0 };
    let y = 0.03;
    let [x, z] = cv.at;
    for i in 0..n as i32 {
        let a0 = (i as f64 / n) * PI * 2.0 + PI / n;
        let a1 = ((i + 1) as f64 / n) * PI * 2.0 + PI / n;
        mb.tri_uv(
            DARK,
            w(x, y, z),
            w(x + cos(a0) * r, y, z + sin(a0) * r),
            w(x + cos(a1) * r, y, z + sin(a1) * r),
            [0.0, 1.0, 0.0],
            [0.5, 0.5],
            [0.5 + cos(a0) / 2.0, 0.5 + sin(a0) / 2.0],
            [0.5 + cos(a1) / 2.0, 0.5 + sin(a1) / 2.0],
        );
    }
}

/// fabricCellModel: a cell's fabric model, or None for a cell with nothing to build.
pub fn fabric_cell_model(r: i32, c: i32) -> Option<Model> {
    let l = fabric_cell(r, c);
    let laid = l.laid();
    let mut mb = MeshBuilder::new();
    for p in &l.plots {
        build_plot(&mut mb, p, party_edges(&l, p), &laid.near_stairs);
    }
    for s in &laid.stairs {
        build_stair(&mut mb, s);
    }
    for br in &laid.bridges {
        build_bridge(&mut mb, br);
    }
    for y in &l.yards {
        free_wall(&mut mb, STONE, y.a, y.b, YARD_WALL_T, -0.3, YARD_WALL_H);
    }
    for d in &l.dead_ends {
        free_wall(&mut mb, STONE, d.a, d.b, 0.6, -0.3, 2.4);
    }
    for s in &l.sheds {
        post(&mut mb, TIMBER, s[0], s[1], SHED_W, -0.3, SHED_H);
    }
    for &wl in &l.wells {
        build_well(&mut mb, wl);
    }
    for &f in &l.fountains {
        build_square_fountain(&mut mb, f);
    }
    for (i, &s) in l.statues.iter().enumerate() {
        build_statue(&mut mb, s, (r as i64 * 977 + c as i64 * 131 + i as i64) as u32);
    }
    let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
    for cv in sewer_covers_in(x0, z0, x1, z1) {
        build_cover(&mut mb, &cv);
    }
    if !l.plots.is_empty() {
        for cv in sewer_branch_covers(r, c) {
            build_cover(&mut mb, &cv);
        }
    }
    if mb.groups.is_empty() {
        return None;
    }
    Some(mb.build())
}

/// A fabric model id's cell model, or None for an id outside the family.
pub fn model(id: u32) -> Option<Model> {
    let cells = (IMPERIAL_CELLS * IMPERIAL_CELLS) as u32;
    if !(IMPERIAL_FABRIC_MODEL..IMPERIAL_FABRIC_MODEL + cells).contains(&id) {
        return None;
    }
    let k = (id - IMPERIAL_FABRIC_MODEL) as i32;
    fabric_cell_model(k / IMPERIAL_CELLS, k % IMPERIAL_CELLS)
}

/// fabricCellHasModel: does a cell build a fabric model (without building it).
pub fn fabric_cell_has_model(r: i32, c: i32) -> bool {
    let l = fabric_cell(r, c);
    let laid = l.laid();
    if !l.plots.is_empty()
        || !laid.stairs.is_empty()
        || !laid.bridges.is_empty()
        || !l.yards.is_empty()
        || !l.dead_ends.is_empty()
        || !l.sheds.is_empty()
        || !l.statues.is_empty()
        || !l.wells.is_empty()
        || !l.fountains.is_empty()
    {
        return true;
    }
    let [x0, z0, x1, z1] = imperial_cell_rect(r, c);
    !sewer_covers_in(x0, z0, x1, z1).is_empty()
}
