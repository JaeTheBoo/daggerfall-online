//! The sea serpent's body as law (`src/net/serpent/serpentBody.js`): where every part of it is at a moment of the
//! relay's clock, how high it rides the sea and which of it a ball can strike. The relay's brain judges a blow by it;
//! the client draws it, aims at it and builds its hit boxes by it. Bit for bit with the JS.
//!
//! The frame: metres from the serpent's site, x east, z north, y up from the sea's top; a facing is `atan2(dx, dz)`.

use dfo_motor::jsmath::{atan2, cos, exp, hypot, sin};

use crate::ballistics::OrientedBox;

const PI: f64 = std::f64::consts::PI;

/// The body: SEG_N segments of SEG_LEN metres; segment 0 is the head.
pub const SEG_N: usize = 24;
pub const SEG_LEN: f64 = 7.0;
pub const BODY_LEN: f64 = SEG_N as f64 * SEG_LEN;
pub const HEAD_LEN: f64 = 9.0;
pub const SERPENT_GIRTH: f64 = 1.6;
/// The slowest a leg swims (m/s).
pub const SWIM_MIN_V: f64 = 2.0;
pub const LEGS_KEPT: usize = 12;
pub const MODES_KEPT: usize = 4;
/// A change of mode is eased over this long (ms).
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
pub const COIL_R: f64 = 22.0;
pub const COIL_BLEND_MS: f64 = 1800.0;
pub const COIL_HEAD_Y: f64 = 15.0;
pub const COIL_HEAD_IN: f64 = 0.45;
pub const COIL_NECK: f64 = 22.0;
pub const COIL_TURN: f64 = 0.92;
pub const DRIFT_V: f64 = 3.0;
/// A segment stands out of the sea when its crown is this far over it (m).
pub const EXPOSED_M: f64 = 0.4;

/// The ways it holds itself (`MODE`).
pub mod mode {
    pub const DEEP: i64 = 0;
    pub const CRUISE: i64 = 1;
    pub const BREACH: i64 = 2;
    pub const REAR: i64 = 3;
    pub const COIL: i64 = 4;
    pub const DYING: i64 = 5;
}
pub const MODE_NAMES: [&str; 6] = ["deep", "cruise", "breach", "rear", "coil", "dying"];

/// Its girth along its length: `[s behind the snout, radius]`, its first build's radii times SERPENT_GIRTH as the JS
/// rounds them (`Math.round(r * 1.6 * 100) / 100`).
pub fn radii() -> [[f64; 2]; 8] {
    let raw =
        [[0.0, 2.2], [4.0, 3.4], [9.0, 3.0], [14.0, 2.9], [40.0, 3.9], [90.0, 3.4], [140.0, 1.9], [BODY_LEN, 0.7]];
    raw.map(|[s, r]| [s, crate::js::round(r * SERPENT_GIRTH * 100.0) / 100.0])
}

/// The radius `s` metres behind the snout.
pub fn radius_at(s: f64) -> f64 {
    let r = radii();
    if !(s > 0.0) {
        return r[0][1];
    }
    for i in 1..r.len() {
        let [s1, r1] = r[i];
        if s <= s1 {
            let [s0, r0] = r[i - 1];
            return r0 + ((r1 - r0) * (s - s0)) / (s1 - s0);
        }
    }
    r[r.len() - 1][1]
}

/// A leg of the head's path: a straight run (`k` 0) or an arc (`k` 1) begun at `at` (relay ms) from `x, z` heading
/// `yw` at `v` m/s; an arc's radius `r` and turn `sd` (+1 right); `j` a jump (the body never lies back past it).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Leg {
    pub k: i64,
    pub at: f64,
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub v: f64,
    pub r: f64,
    pub sd: f64,
    pub j: bool,
}

/// A place on the path and the way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
}

/// The head on leg `l` at `t` (`legAt`).
pub fn leg_at(l: &Leg, t: f64) -> Head {
    let dt = dfo_motor::jsmath::max(0.0, t - l.at) / 1000.0;
    let v = dfo_motor::jsmath::max(SWIM_MIN_V, l.v);
    if l.k == 1 && l.r > 0.0 {
        let sd = if l.sd < 0.0 { -1.0 } else { 1.0 };
        let yw = l.yw + (sd * v * dt) / l.r;
        let cx = l.x + sd * l.r * cos(l.yw);
        let cz = l.z - sd * l.r * sin(l.yw);
        return Head { x: cx - sd * l.r * cos(yw), z: cz + sd * l.r * sin(yw), yw };
    }
    Head { x: l.x + sin(l.yw) * v * dt, z: l.z + cos(l.yw) * v * dt, yw: l.yw }
}

/// The leg swum at `t` (the last begun by then), or `None` before the first.
pub fn leg_index_at(legs: &[Leg], t: f64) -> Option<usize> {
    legs.iter().rposition(|l| l.at <= t)
}

/// The head at `t` (`headAt`).
pub fn head_at(legs: &[Leg], t: f64) -> Head {
    let Some(first) = legs.first() else { return Head { x: 0.0, z: 0.0, yw: 0.0 } };
    match leg_index_at(legs, t) {
        None => Head { x: first.x, z: first.z, yw: first.yw },
        Some(i) => leg_at(&legs[i], t),
    }
}

/// The point `s` metres behind the head at `t`: the head's track walked back (`spinePoint`).
pub fn spine_point(legs: &[Leg], t: f64, s: f64) -> Head {
    let Some(first) = legs.first() else { return Head { x: 0.0, z: -s, yw: 0.0 } };
    let Some(mut i) = leg_index_at(legs, t) else {
        return Head { x: first.x - sin(first.yw) * s, z: first.z - cos(first.yw) * s, yw: first.yw };
    };
    let mut end = t;
    let mut left = dfo_motor::jsmath::max(0.0, s);
    let mut l0: Leg;
    loop {
        let l = &legs[i];
        let v = dfo_motor::jsmath::max(SWIM_MIN_V, l.v);
        let run = (v * dfo_motor::jsmath::max(0.0, end - l.at)) / 1000.0;
        if left <= run {
            return leg_at(l, end - (left / v) * 1000.0);
        }
        left -= run;
        end = l.at;
        l0 = *l;
        if l.j || i == 0 {
            break;
        }
        i -= 1;
    }
    Head { x: l0.x - sin(l0.yw) * left, z: l0.z - cos(l0.yw) * left, yw: l0.yw }
}

/// The timeline's one rule (`supersede`): an entry said at `at` takes off every one still to come after it.
pub fn supersede<T>(list: &mut Vec<T>, at: f64, at_of: impl Fn(&T) -> f64) {
    list.retain(|e| !(at_of(e) > at));
}

/// Two legs alike in every number the wire carries (`sameLeg`).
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

/// A mode change: from `at` (relay ms) it holds itself `m`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeAt {
    pub at: f64,
    pub m: i64,
}

/// A mode already ridden by `b`'s moment (`sameMode`).
pub fn same_mode(a: &ModeAt, b: &ModeAt) -> bool {
    a.m == b.m && a.at <= b.at
}

/// A word on the timeline (`onTimeline`): the rule applied, then `entry` kept unless the track already ends on it.
/// Whether the track changed.
pub fn on_timeline<T: Copy>(
    list: &mut Vec<T>,
    entry: T,
    at_of: impl Fn(&T) -> f64,
    same: impl Fn(&T, &T) -> bool,
) -> bool {
    let had = list.len();
    supersede(list, at_of(&entry), at_of);
    if let Some(last) = list.last() {
        if same(last, &entry) {
            return list.len() != had;
        }
    }
    list.push(entry);
    true
}

/// A new leg from where the head is at `t` (`legFrom`).
pub fn leg_from(legs: &[Leg], t: f64, k: i64, v: f64, r: f64, sd: f64) -> Leg {
    let h = head_at(legs, t);
    if k == 1 {
        Leg { k, at: t, x: h.x, z: h.z, yw: h.yw, v, r, sd: if sd < 0.0 { -1.0 } else { 1.0 }, j: false }
    } else {
        Leg { k: 0, at: t, x: h.x, z: h.z, yw: h.yw, v, ..Leg::default() }
    }
}

fn smooth(k: f64) -> f64 {
    let x = dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(1.0, k));
    x * x * (3.0 - 2.0 * x)
}

fn hump(s: f64, t: f64) -> f64 {
    HUMP_UNDER
        + (HUMP_TOP - HUMP_UNDER) * dfo_motor::jsmath::max(0.0, sin((2.0 * PI * s) / HUMP_L - (HUMP_W * t) / 1000.0))
}

/// The height mode `m` holds the point `s` behind the snout at `t` (`depthOf`); `since` the mode's start.
pub fn depth_of(m: i64, s: f64, t: f64, since: f64) -> f64 {
    match m {
        mode::DEEP | mode::COIL => DEEP_Y,
        mode::BREACH => {
            let w = exp(-s / BREACH_FALL);
            w * BREACH_Y + (1.0 - w) * hump(s, t)
        }
        mode::REAR => {
            let w = exp(-s / REAR_FALL);
            w * REAR_Y + (1.0 - w) * hump(s, t) * 0.6
        }
        mode::DYING => {
            let k = dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(1.0, (t - since) / 15_000.0));
            (1.0 - k) * (2.0 + 2.5 * sin((2.0 * PI * s) / 60.0 - t / 400.0)) + k * DEEP_Y
        }
        _ => {
            let w = exp(-s / 10.0);
            w * CRUISE_HEAD_Y + (1.0 - w) * hump(s, t)
        }
    }
}

/// The body's height `s` behind the snout at `t`, the mode eased from the one before it (`depthAt`).
pub fn depth_at(modes: &[ModeAt], s: f64, t: f64) -> f64 {
    if modes.is_empty() {
        return depth_of(mode::CRUISE, s, t, t);
    }
    let mut i = modes.len() - 1;
    while i > 0 && modes[i].at > t {
        i -= 1;
    }
    let cur = modes[i];
    if cur.at > t {
        return depth_of(cur.m, s, t, cur.at);
    }
    let prev = if i > 0 { Some(modes[i - 1]) } else { None };
    let k = if prev.is_some() { smooth((t - cur.at) / MODE_BLEND_MS) } else { 1.0 };
    let y = depth_of(cur.m, s, t, cur.at);
    match prev {
        Some(p) if !(k >= 1.0) => depth_of(p.m, s, t, p.at) * (1.0 - k) + y * k,
        _ => y,
    }
}

/// The mode at `t` (`modeAt`).
pub fn mode_at(modes: &[ModeAt], t: f64) -> i64 {
    let Some(first) = modes.first() else { return mode::CRUISE };
    modes.iter().rev().find(|m| m.at <= t).map_or(first.m, |m| m.m)
}

/// A coil about a ship: her place (`x, z`), the bearing from her it began at (`th`), when it landed (`at`), when every
/// screen holds its word (`w`) and when it let go (`off`, 0 while it holds).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coil {
    pub x: f64,
    pub z: f64,
    pub th: f64,
    pub at: f64,
    pub w: Option<f64>,
    pub off: f64,
}

/// The bearing from her its head is at `t` (`coilAngleAt`).
pub fn coil_angle_at(c: &Coil, t: f64) -> f64 {
    let end = if c.off > 0.0 { dfo_motor::jsmath::min(t, c.off) } else { t };
    c.th - (DRIFT_V * dfo_motor::jsmath::max(0.0, end - c.at)) / 1000.0 / COIL_R
}

/// The coil's point `s` behind the snout (`coilPoint`), `th` the bearing its head is at.
pub fn coil_point(c: &Coil, s: f64, th: f64) -> [f64; 3] {
    let loop_len = COIL_TURN * 2.0 * PI * COIL_R;
    if s <= COIL_NECK {
        let k = s / COIL_NECK;
        let hx = c.x + sin(th) * COIL_R * COIL_HEAD_IN;
        let hz = c.z + cos(th) * COIL_R * COIL_HEAD_IN;
        let lx = c.x + sin(th) * COIL_R;
        let lz = c.z + cos(th) * COIL_R;
        return [hx + (lx - hx) * k, COIL_HEAD_Y + (2.2 - COIL_HEAD_Y) * smooth(k), hz + (lz - hz) * k];
    }
    if s <= COIL_NECK + loop_len {
        let a = th + (s - COIL_NECK) / COIL_R;
        let k = (s - COIL_NECK) / loop_len;
        return [c.x + sin(a) * COIL_R, 2.2 - 3.2 * k, c.z + cos(a) * COIL_R];
    }
    let a = th + loop_len / COIL_R;
    let rest = s - COIL_NECK - loop_len;
    let ex = c.x + sin(a) * COIL_R;
    let ez = c.z + cos(a) * COIL_R;
    [ex + cos(a) * rest, -1.0 - rest * 0.4, ez - sin(a) * rest]
}

/// How much of the body the coil holds at `t` (`coilWeight`).
pub fn coil_weight(c: Option<&Coil>, t: f64) -> f64 {
    let Some(c) = c else { return 0.0 };
    let from = match c.w {
        Some(w) if w > c.at => w,
        _ => c.at,
    };
    let on = smooth((t - from) / COIL_BLEND_MS);
    if c.off > 0.0 && t >= c.off {
        on * (1.0 - smooth((t - c.off) / COIL_BLEND_MS))
    } else {
        on
    }
}

/// The body's word: its path, its modes and its coil.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
    pub legs: Vec<Leg>,
    pub modes: Vec<ModeAt>,
    pub coil: Option<Coil>,
}

/// A point of the body: the site frame, y over the sea, its facing and its radius.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yw: f64,
    pub r: f64,
}

/// The body at `t`: SEG_N + 1 points, snout first (`bodyAt`).
pub fn body_at(b: &Body, t: f64) -> Vec<Point> {
    let w = coil_weight(b.coil.as_ref(), t);
    let th = match (&b.coil, w > 0.0) {
        (Some(c), true) => coil_angle_at(c, t),
        _ => 0.0,
    };
    let mut out: Vec<Point> = (0..=SEG_N)
        .map(|i| {
            let s = i as f64 * SEG_LEN;
            let p = spine_point(&b.legs, t, s);
            let (mut x, mut z, mut y) = (p.x, p.z, depth_at(&b.modes, s, t));
            if let (Some(c), true) = (&b.coil, w > 0.0) {
                let cp = coil_point(c, s, th);
                x += (cp[0] - x) * w;
                y += (cp[1] - y) * w;
                z += (cp[2] - z) * w;
            }
            Point { x, y, z, yw: p.yw, r: radius_at(s) }
        })
        .collect();
    for i in 0..=SEG_N {
        let a = out[i.saturating_sub(1)];
        let c = out[(i + 1).min(SEG_N)];
        if i > 0 || w > 0.0 {
            out[i].yw = atan2(a.x - c.x, a.z - c.z);
        }
    }
    out
}

/// Is segment `i` (points i to i+1) above the sea?
/// A segment `pts` does not hold is not.
pub fn seg_exposed(pts: &[Point], i: usize) -> bool {
    let (Some(a), Some(c)) = (pts.get(i), pts.get(i + 1)) else { return false };
    dfo_motor::jsmath::max(a.y + a.r, c.y + c.r) > EXPOSED_M
}

/// Is any of it above the sea?
pub fn any_exposed(pts: &[Point]) -> bool {
    (0..SEG_N).any(|i| seg_exposed(pts, i))
}

/// The weak place: its head out of the sea and thrown up, or stunned on the water (`headExposed`).
pub fn head_exposed(b: &Body, pts: &[Point], t: f64, stunned: bool) -> bool {
    if !seg_exposed(pts, 0) {
        return false;
    }
    if stunned {
        return true;
    }
    let m = mode_at(&b.modes, t);
    m == mode::BREACH || m == mode::REAR || coil_weight(b.coil.as_ref(), t) > 0.5
}

/// The nearest point of the body above the sea to (x, z): its distance on the flat and the segment (`nearestExposed`).
pub fn nearest_exposed(pts: &[Point], x: f64, z: f64) -> Option<(f64, usize)> {
    let mut best: Option<(f64, usize)> = None;
    for i in 0..SEG_N {
        if !seg_exposed(pts, i) {
            continue;
        }
        let (a, c) = (pts[i], pts[i + 1]);
        let dx = c.x - a.x;
        let dz = c.z - a.z;
        let l2 = dx * dx + dz * dz;
        let k = if l2 > 0.0 {
            dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(1.0, ((x - a.x) * dx + (z - a.z) * dz) / l2))
        } else {
            0.0
        };
        let d = hypot(&[x - (a.x + dx * k), z - (a.z + dz * k)]) - dfo_motor::jsmath::max(a.r, c.r);
        // the JS keeps the clamped distance and compares the next raw one with it
        if best.is_none_or(|b| d < b.0) {
            best = Some((dfo_motor::jsmath::max(0.0, d), i));
        }
    }
    best
}

/// Segment `i`'s box, the shots' target (`segmentBox`), in a frame where the site's (x, z) is `to_frame(x, z)`.
/// `None` for a segment `pts` does not hold.
pub fn segment_box(
    pts: &[Point],
    i: usize,
    sea_y: f64,
    to_frame: impl Fn(f64, f64) -> [f64; 2],
) -> Option<OrientedBox> {
    let (a, c) = (*pts.get(i)?, *pts.get(i + 1)?);
    let [ax, az] = to_frame(a.x, a.z);
    let [cx, cz] = to_frame(c.x, c.z);
    let (dx, dy, dz) = (cx - ax, c.y - a.y, cz - az);
    let len = hypot(&[dx, dy, dz]);
    let len = if len == 0.0 || len.is_nan() { 1e-6 } else { len };
    let za = [dx / len, dy / len, dz / len];
    let y0 = [-za[0] * za[1], 1.0 - za[1] * za[1], -za[2] * za[1]];
    let yl = hypot(&y0);
    let ya = if yl > 1e-6 { [y0[0] / yl, y0[1] / yl, y0[2] / yl] } else { [1.0, 0.0, 0.0] };
    let xa = [ya[1] * za[2] - ya[2] * za[1], ya[2] * za[0] - ya[0] * za[2], ya[0] * za[1] - ya[1] * za[0]];
    let r = dfo_motor::jsmath::max(a.r, c.r);
    Some(OrientedBox {
        c: [(ax + cx) / 2.0, sea_y + (a.y + c.y) / 2.0, (az + cz) / 2.0],
        ax: xa,
        ay: ya,
        az: za,
        h: [r, r, len / 2.0 + r * 0.25],
    })
}
