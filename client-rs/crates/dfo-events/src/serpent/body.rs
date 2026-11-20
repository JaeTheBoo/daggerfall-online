//! The serpent's body, ported from `src/net/serpent/serpentBody.js`: its legs (the head's path, a line or an arc
//! from an instant), the spine drawn back along them, its modes' depths, the coil about a ship, and what of it stands
//! above the sea. Both the relay and every client draw the same body from the same words.

use serde::Serialize;

use crate::js::{round, JsMath};
use dfo_motor::jsmath::{atan2, cos, exp, hypot2, hypot3, sin};

use std::f64::consts::PI;

pub const SEG_N: usize = 24;
pub const SEG_LEN: f64 = 7.0;
pub const BODY_LEN: f64 = SEG_N as f64 * SEG_LEN;
pub const HEAD_LEN: f64 = 9.0;
pub const SERPENT_GIRTH: f64 = 1.6;
const RADII_RAW: [[f64; 2]; 8] =
    [[0.0, 2.2], [4.0, 3.4], [9.0, 3.0], [14.0, 2.9], [40.0, 3.9], [90.0, 3.4], [140.0, 1.9], [BODY_LEN, 0.7]];
/// The body's radius along it, `[s, r]` (girthed, to the cm).
pub fn radii() -> [[f64; 2]; 8] {
    RADII_RAW.map(|[s, r]| [s, round(r * SERPENT_GIRTH * 100.0) / 100.0])
}
pub fn radius_at(s: f64) -> f64 {
    let radii = radii();
    if !(s > 0.0) {
        return radii[0][1];
    }
    for i in 1..radii.len() {
        let [s1, r1] = radii[i];
        if s <= s1 {
            let [s0, r0] = radii[i - 1];
            return r0 + ((r1 - r0) * (s - s0)) / (s1 - s0);
        }
    }
    radii[radii.len() - 1][1]
}

pub const LEG_LINE: f64 = 0.0;
pub const LEG_ARC: f64 = 1.0;
pub const SWIM_MIN_V: f64 = 2.0;
pub const LEGS_KEPT: usize = 12;

/// A leg of the head's path: from `at` (ms) at `(x, z)` heading `yw`, at `v` m/s; an arc of radius `r` turning
/// `sd`. `r` and `sd` are 0 on a line (the wire leaves them out); `j` a jump the body never reaches back past.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Leg {
    pub k: f64,
    pub at: f64,
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub v: f64,
    pub r: f64,
    pub sd: f64,
    pub j: bool,
}
/// A point of the head's path and its heading.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Head {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
}

pub fn leg_at(l: &Leg, t: f64) -> Head {
    let dt = (t - l.at).js_max(0.0) / 1000.0;
    let v = SWIM_MIN_V.js_max(l.v);
    if l.k == LEG_ARC && l.r > 0.0 {
        let sd = if l.sd < 0.0 { -1.0 } else { 1.0 };
        let yw = l.yw + (sd * v * dt) / l.r;
        let cx = l.x + sd * l.r * cos(l.yw);
        let cz = l.z - sd * l.r * sin(l.yw);
        return Head { x: cx - sd * l.r * cos(yw), z: cz + sd * l.r * sin(yw), yw };
    }
    Head { x: l.x + sin(l.yw) * v * dt, z: l.z + cos(l.yw) * v * dt, yw: l.yw }
}
/// Drop every entry later than `at` (a word that rewrites the future).
pub fn supersede<T>(list: &mut Vec<T>, at: f64, at_of: impl Fn(&T) -> f64) {
    list.retain(|e| !(at_of(e) > at));
}
pub fn same_leg(a: &Leg, b: &Leg) -> bool {
    a.at == b.at
        && a.k == b.k
        && a.x == b.x
        && a.z == b.z
        && a.yw == b.yw
        && a.v == b.v
        && a.r == b.r
        && a.sd == b.sd
        && a.j == b.j
}
/// A mode word: mode `m` from `at`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Mode {
    pub at: f64,
    pub m: f64,
}
pub fn same_mode(a: &Mode, b: &Mode) -> bool {
    a.m == b.m && a.at <= b.at
}
/// The timeline's one rule: an entry supersedes what comes after it, and one the same as the last is not kept twice.
/// True when the list changed.
pub fn on_timeline<T>(list: &mut Vec<T>, entry: T, at_of: impl Fn(&T) -> f64, same: impl Fn(&T, &T) -> bool) -> bool {
    let had = list.len();
    supersede(list, at_of(&entry), &at_of);
    if list.last().is_some_and(|last| same(last, &entry)) {
        return list.len() != had;
    }
    list.push(entry);
    true
}
pub fn leg_index_at(legs: &[Leg], t: f64) -> Option<usize> {
    legs.iter().rposition(|l| l.at <= t)
}
pub fn head_at(legs: &[Leg], t: f64) -> Head {
    let Some(first) = legs.first() else { return Head { x: 0.0, z: 0.0, yw: 0.0 } };
    match leg_index_at(legs, t) {
        None => Head { x: first.x, z: first.z, yw: first.yw },
        Some(i) => leg_at(&legs[i], t),
    }
}
/// The spine `s` metres back from the head at `t`, along the path it swam.
pub fn spine_point(legs: &[Leg], t: f64, s: f64) -> Head {
    let Some(first) = legs.first() else { return Head { x: 0.0, z: -s, yw: 0.0 } };
    let Some(top) = leg_index_at(legs, t) else {
        return Head { x: first.x - sin(first.yw) * s, z: first.z - cos(first.yw) * s, yw: first.yw };
    };
    let (mut end, mut left, mut l0) = (t, s.js_max(0.0), first);
    for l in legs[..=top].iter().rev() {
        let v = SWIM_MIN_V.js_max(l.v);
        let run = (v * (end - l.at).js_max(0.0)) / 1000.0;
        if left <= run {
            return leg_at(l, end - (left / v) * 1000.0);
        }
        left -= run;
        end = l.at;
        l0 = l;
        if l.j {
            break;
        }
    }
    Head { x: l0.x - sin(l0.yw) * left, z: l0.z - cos(l0.yw) * left, yw: l0.yw }
}
/// A new leg from where the head is at `t`.
pub fn leg_from(legs: &[Leg], t: f64, k: f64, v: f64, r: f64, sd: f64) -> Leg {
    let h = head_at(legs, t);
    if k == LEG_ARC {
        Leg { k, at: t, x: h.x, z: h.z, yw: h.yw, v, r, sd: if sd < 0.0 { -1.0 } else { 1.0 }, j: false }
    } else {
        Leg { k: LEG_LINE, at: t, x: h.x, z: h.z, yw: h.yw, v, ..Leg::default() }
    }
}
pub fn yaw_at(l: &Leg, t: f64) -> f64 {
    leg_at(l, t).yw
}

pub const MODE_DEEP: f64 = 0.0;
pub const MODE_CRUISE: f64 = 1.0;
pub const MODE_BREACH: f64 = 2.0;
pub const MODE_REAR: f64 = 3.0;
pub const MODE_COIL: f64 = 4.0;
pub const MODE_DYING: f64 = 5.0;
pub const MODE_NAMES: [&str; 6] = ["deep", "cruise", "breach", "rear", "coil", "dying"];
pub const MODE_BLEND_MS: f64 = 1500.0;
pub const DEEP_Y: f64 = -12.0;
pub const HUMP_L: f64 = 46.0;
pub const HUMP_W: f64 = 1.25;
pub const HUMP_TOP: f64 = 3.2;
pub const HUMP_UNDER: f64 = -3.4;
pub const BREACH_Y: f64 = 12.0;
pub const BREACH_FALL: f64 = 26.0;
pub const REAR_Y: f64 = 14.0;
pub const REAR_FALL: f64 = 30.0;
pub const CRUISE_HEAD_Y: f64 = 0.8;

fn smooth(k: f64) -> f64 {
    let x = 0.0f64.js_max(1.0f64.js_min(k));
    x * x * (3.0 - 2.0 * x)
}
fn hump(s: f64, t: f64) -> f64 {
    HUMP_UNDER + (HUMP_TOP - HUMP_UNDER) * 0.0f64.js_max(sin((2.0 * PI * s) / HUMP_L - (HUMP_W * t) / 1000.0))
}
/// The spine's height `s` back in mode `m` at `t` (`since` the mode's start).
pub fn depth_of(m: f64, s: f64, t: f64, since: f64) -> f64 {
    if m == MODE_DEEP || m == MODE_COIL {
        DEEP_Y
    } else if m == MODE_BREACH {
        let w = exp(-s / BREACH_FALL);
        w * BREACH_Y + (1.0 - w) * hump(s, t)
    } else if m == MODE_REAR {
        let w = exp(-s / REAR_FALL);
        w * REAR_Y + (1.0 - w) * hump(s, t) * 0.6
    } else if m == MODE_DYING {
        let k = 0.0f64.js_max(1.0f64.js_min((t - since) / 15_000.0));
        (1.0 - k) * (2.0 + 2.5 * sin((2.0 * PI * s) / 60.0 - t / 400.0)) + k * DEEP_Y
    } else {
        let w = exp(-s / 10.0);
        w * CRUISE_HEAD_Y + (1.0 - w) * hump(s, t)
    }
}
/// The height over its mode words, eased from one to the next.
pub fn depth_at(modes: &[Mode], s: f64, t: f64) -> f64 {
    if modes.is_empty() {
        return depth_of(MODE_CRUISE, s, t, t);
    }
    let mut i = modes.len() - 1;
    while i > 0 && modes[i].at > t {
        i -= 1;
    }
    let cur = modes[i];
    if cur.at > t {
        return depth_of(cur.m, s, t, cur.at);
    }
    let y = depth_of(cur.m, s, t, cur.at);
    match i.checked_sub(1).map(|p| modes[p]) {
        Some(prev) => {
            let k = smooth((t - cur.at) / MODE_BLEND_MS);
            if k >= 1.0 {
                y
            } else {
                depth_of(prev.m, s, t, prev.at) * (1.0 - k) + y * k
            }
        }
        None => y,
    }
}
pub fn mode_at(modes: &[Mode], t: f64) -> f64 {
    match modes.iter().rev().find(|m| m.at <= t) {
        Some(m) => m.m,
        None => modes.first().map_or(MODE_CRUISE, |m| m.m),
    }
}
pub const MODES_KEPT: usize = 4;

pub const COIL_R: f64 = 22.0;
pub const COIL_BLEND_MS: f64 = 1800.0;
pub const COIL_HEAD_Y: f64 = 15.0;
pub const COIL_HEAD_IN: f64 = 0.45;
pub const COIL_NECK: f64 = 22.0;
pub const COIL_TURN: f64 = 0.92;
pub const DRIFT_V: f64 = 3.0;
/// A coil about a ship: its centre, its angle at `at`, when it was let go (`off`) and when its winding was drawn (`w`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coil {
    pub x: f64,
    pub z: f64,
    pub th: f64,
    pub at: f64,
    pub off: Option<f64>,
    pub w: Option<f64>,
}
fn let_go(c: &Coil) -> Option<f64> {
    c.off.filter(|o| *o > 0.0)
}
pub fn coil_angle_at(c: &Coil, t: f64) -> f64 {
    let end = let_go(c).map_or(t, |o| t.js_min(o));
    c.th - (DRIFT_V * (end - c.at).js_max(0.0)) / 1000.0 / COIL_R
}
/// A point `s` along the body wound in the coil, at angle `th`.
pub fn coil_point(c: &Coil, s: f64, th: f64) -> [f64; 3] {
    let loop_len = COIL_TURN * 2.0 * PI * COIL_R;
    if s <= COIL_NECK {
        let k = s / COIL_NECK;
        let (hx, hz) = (c.x + sin(th) * COIL_R * COIL_HEAD_IN, c.z + cos(th) * COIL_R * COIL_HEAD_IN);
        let (lx, lz) = (c.x + sin(th) * COIL_R, c.z + cos(th) * COIL_R);
        return [hx + (lx - hx) * k, COIL_HEAD_Y + (2.2 - COIL_HEAD_Y) * smooth(k), hz + (lz - hz) * k];
    }
    if s <= COIL_NECK + loop_len {
        let a = th + (s - COIL_NECK) / COIL_R;
        let k = (s - COIL_NECK) / loop_len;
        return [c.x + sin(a) * COIL_R, 2.2 - 3.2 * k, c.z + cos(a) * COIL_R];
    }
    let a = th + loop_len / COIL_R;
    let rest = s - COIL_NECK - loop_len;
    let (ex, ez) = (c.x + sin(a) * COIL_R, c.z + cos(a) * COIL_R);
    [ex + cos(a) * rest, -1.0 - rest * 0.4, ez - sin(a) * rest]
}
pub fn coil_weight(c: Option<&Coil>, t: f64) -> f64 {
    let Some(c) = c else { return 0.0 };
    let from = c.w.filter(|w| *w > c.at).unwrap_or(c.at);
    let on = smooth((t - from) / COIL_BLEND_MS);
    match let_go(c) {
        Some(off) if t >= off => on * (1.0 - smooth((t - off) / COIL_BLEND_MS)),
        _ => on,
    }
}

/// What the body is drawn from: its legs, its modes and its coil.
#[derive(Debug, Clone, Default)]
pub struct Body {
    pub legs: Vec<Leg>,
    pub modes: Vec<Mode>,
    pub coil: Option<Coil>,
}
/// A spine point: where, its heading and its radius.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yw: f64,
    pub r: f64,
}
/// The spine's `SEG_N + 1` points at `t`.
pub fn body_at(b: &Body, t: f64) -> Vec<Pt> {
    let w = coil_weight(b.coil.as_ref(), t);
    let th = match (&b.coil, w > 0.0) {
        (Some(c), true) => coil_angle_at(c, t),
        _ => 0.0,
    };
    let mut out: Vec<Pt> = (0..=SEG_N)
        .map(|i| {
            let s = i as f64 * SEG_LEN;
            let p = spine_point(&b.legs, t, s);
            let (mut x, mut y, mut z) = (p.x, depth_at(&b.modes, s, t), p.z);
            if let (Some(c), true) = (&b.coil, w > 0.0) {
                let [cx, cy, cz] = coil_point(c, s, th);
                x += (cx - x) * w;
                y += (cy - y) * w;
                z += (cz - z) * w;
            }
            Pt { x, y, z, yw: p.yw, r: radius_at(s) }
        })
        .collect();
    for i in 0..=SEG_N {
        let (a, c) = (out[i.saturating_sub(1)], out[(i + 1).min(SEG_N)]);
        if i > 0 || w > 0.0 {
            out[i].yw = atan2(a.x - c.x, a.z - c.z);
        }
    }
    out
}

pub const EXPOSED_M: f64 = 0.4;
pub fn seg_exposed(pts: &[Pt], i: usize) -> bool {
    match (pts.get(i), pts.get(i + 1)) {
        (Some(a), Some(b)) => (a.y + a.r).js_max(b.y + b.r) > EXPOSED_M,
        _ => false,
    }
}
pub fn any_exposed(pts: &[Pt]) -> bool {
    (0..SEG_N).any(|i| seg_exposed(pts, i))
}
/// Is the head bare to a blow: out of the sea, and thrown up (breached, reared, coiled) or stunned.
pub fn head_exposed(b: &Body, pts: &[Pt], t: f64, stunned: bool) -> bool {
    if !seg_exposed(pts, 0) {
        return false;
    }
    if stunned {
        return true;
    }
    let m = mode_at(&b.modes, t);
    m == MODE_BREACH || m == MODE_REAR || coil_weight(b.coil.as_ref(), t) > 0.5
}
/// The nearest bare segment to `(x, z)`: `(d, i)`, its surface's distance (0 inside) and index.
pub fn nearest_exposed(pts: &[Pt], x: f64, z: f64) -> Option<(f64, usize)> {
    let mut best: Option<(f64, usize)> = None;
    for i in 0..SEG_N {
        if !seg_exposed(pts, i) {
            continue;
        }
        let (a, c) = (pts[i], pts[i + 1]);
        let (dx, dz) = (c.x - a.x, c.z - a.z);
        let l2 = dx * dx + dz * dz;
        let k = if l2 > 0.0 { 0.0f64.js_max(1.0f64.js_min(((x - a.x) * dx + (z - a.z) * dz) / l2)) } else { 0.0 };
        let d = hypot2(x - (a.x + dx * k), z - (a.z + dz * k)) - a.r.js_max(c.r);
        // The new distance is held against the best one kept, which is clamped at 0, as the JS does.
        if best.is_none_or(|(kept, _)| d < kept) {
            best = Some((d.js_max(0.0), i));
        }
    }
    best
}
/// A segment's oriented box: centre, axes and half sizes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SegBox {
    pub c: [f64; 3],
    pub ax: [f64; 3],
    pub ay: [f64; 3],
    pub az: [f64; 3],
    pub h: [f64; 3],
}
pub fn segment_box(pts: &[Pt], i: usize, sea_y: f64, to_frame: &dyn Fn(f64, f64) -> (f64, f64)) -> Option<SegBox> {
    let (a, c) = (pts.get(i)?, pts.get(i + 1)?);
    let ((ax, az), (cx, cz)) = (to_frame(a.x, a.z), to_frame(c.x, c.z));
    let (dx, dy, dz) = (cx - ax, c.y - a.y, cz - az);
    let len = match hypot3(dx, dy, dz) {
        l if l == 0.0 || l.is_nan() => 1e-6,
        l => l,
    };
    let za = [dx / len, dy / len, dz / len];
    let ya = [-za[0] * za[1], 1.0 - za[1] * za[1], -za[2] * za[1]];
    let yl = hypot3(ya[0], ya[1], ya[2]);
    let ya = if yl > 1e-6 { [ya[0] / yl, ya[1] / yl, ya[2] / yl] } else { [1.0, 0.0, 0.0] };
    let xa = [ya[1] * za[2] - ya[2] * za[1], ya[2] * za[0] - ya[0] * za[2], ya[0] * za[1] - ya[1] * za[0]];
    let r = a.r.js_max(c.r);
    Some(SegBox {
        c: [(ax + cx) / 2.0, sea_y + (a.y + c.y) / 2.0, (az + cz) / 2.0],
        ax: xa,
        ay: ya,
        az: za,
        h: [r, r, len / 2.0 + r * 0.25],
    })
}
