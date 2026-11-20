//! Other players' poses smoothed between frames (online.js NET-SMOOTH and SCALE2b): each peer's poses are waypoints on
//! a path, spaced in the peer's own time, and a cursor walks the path at a rate steered from how much is still ahead.
//!
//! Every number here is computed as the JS computes it - f64, the same operations in the same order - so a drawn pose is
//! bit-for-bit the one `conformance/net.relay2.mjs` recorded off the real session.

use crate::js::{self, number, wrap_angle};
use crate::rooms;
use dfo_wire::relay::limits as L;
use serde_json::{Map, Value};

/// `GAP_MIN_MS`: an interval under this is two poses delivered together.
pub const GAP_MIN_MS: f64 = 50.0;
/// `GAP_MAX_MS`: the longest interval counted as a rate.
pub const GAP_MAX_MS: f64 = 1000.0;
/// `PAUSE_MS`: a silence past this is a pause, not a rate.
pub const PAUSE_MS: f64 = 2.0 * GAP_MAX_MS;
/// `CADENCE_SAMPLES`: the intervals a cadence is the median of.
pub const CADENCE_SAMPLES: usize = 5;
/// `PLAY_RATE_MAX`: the fastest a backlog is walked.
pub const PLAY_RATE_MAX: f64 = 2.0;
/// `PLAY_RATE_MIN`: the slowest, while the cushion fills.
pub const PLAY_RATE_MIN: f64 = 0.75;
/// `FAST_SHARE`: a pose this much sooner than the cadence is a faster rate starting.
pub const FAST_SHARE: f64 = 3.0;
/// `PATH_MAX`: the most waypoints a path holds.
pub const PATH_MAX: usize = 8;
/// `SOURCE_STALE_GAPS`: a source room silent this many intervals is given up.
pub const SOURCE_STALE_GAPS: f64 = 3.0;
/// `SOURCE_STALE_MIN_MS`: and never sooner than this.
pub const SOURCE_STALE_MIN_MS: f64 = 500.0;
/// `SOURCE_LEAD_MIN_MS`: a room this much ahead of the source counts a lead.
pub const SOURCE_LEAD_MIN_MS: f64 = 25.0;
/// `SOURCE_LEADS`: leads in a row that hand a room the peer.
pub const SOURCE_LEADS: f64 = 3.0;
/// `LEAD_KEEP`: the other rooms' poses remembered to tell a lead.
pub const LEAD_KEEP: usize = 4;
/// `TS_RESYNC_MS`: a timed peer whose newest is this old has started its clock over.
pub const TS_RESYNC_MS: f64 = 2000.0;
/// `OFFSET_SAMPLES`: the arrivals a timed peer's delay is read off.
pub const OFFSET_SAMPLES: usize = 8;
/// `SHOWN_MOVE_HOLD_MS`: a drawn place unmoved this long reads standing.
pub const SHOWN_MOVE_HOLD_MS: f64 = 250.0;
/// `SNAP_WORLD_UNITS`: a teleport in MapsFile's frame.
pub const SNAP_WORLD_UNITS: f64 = L::PIXEL_UNITS as f64 / 8.0;
/// `SNAP_SCENE_UNITS`: a teleport in a scene's frame.
pub const SNAP_SCENE_UNITS: f64 = 30.0;
/// `POSE_HZ`'s interval, the cadence before any is measured.
const DEFAULT_CADENCE: f64 = 1000.0 / crate::relay::POSE_HZ;
/// `gateLaw.js` PIXEL_M: metres to a map pixel.
const PIXEL_M: f64 = 819.2;
/// `HALO_STEP_M`: a halo hears me again once I moved this far.
pub const HALO_STEP_M: f64 = 8.0;
/// `HALO_STEP_UNITS`: the same in a cell's units.
pub const HALO_STEP_UNITS: f64 = HALO_STEP_M * (L::PIXEL_UNITS as f64 / PIXEL_M);

/// JS truthiness of an optional field.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// A number written as JSON writes it (NaN and the infinities as null).
fn fnum(f: f64) -> Value {
    js::num(f)
}

/// `a ?? d`: the field, or `d` when absent or null.
fn or(v: Option<&Value>, d: f64) -> Value {
    match v {
        None | Some(Value::Null) => fnum(d),
        Some(x) => x.clone(),
    }
}

/// `snapUnitsFor(key)`: the snap distance in the room's own units.
pub fn snap_units_for(key: &str) -> f64 {
    if rooms::native_pose_room(key) {
        SNAP_WORLD_UNITS
    } else {
        SNAP_SCENE_UNITS
    }
}

/// `cadenceOf(samples)`: the median interval, or POSE_HZ's before any.
pub fn cadence_of(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return DEFAULT_CADENCE;
    }
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = s.len() >> 1;
    if s.len() % 2 == 1 {
        s[mid]
    } else {
        (s[mid - 1] + s[mid]) / 2.0
    }
}

/// `cushionOf(samples, cadence)`: the farthest sample from the cadence, at most the cadence.
pub fn cushion_of(samples: &[f64], cadence: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let far = samples
        .iter()
        .map(|x| (x - cadence).abs())
        .fold(
            f64::NEG_INFINITY,
            |a, b| if b > a || b.is_nan() { b } else { a },
        );
    js_min(cadence, far)
}

/// `segmentFor(since, cadence, wasMoving)`: a new pose's segment in the peer's own time.
pub fn segment_for(since: Option<f64>, cadence: f64, was_moving: bool) -> f64 {
    let Some(since) = since.filter(|s| *s >= GAP_MIN_MS) else {
        return cadence;
    };
    if since < cadence / FAST_SHARE {
        return since;
    }
    if was_moving {
        js_max(cadence, js_min(GAP_MAX_MS, since) / 2.0)
    } else {
        cadence
    }
}

/// `rateFor(ahead, cushion, cadence, segment)`: the play-out rate once a pose lands.
pub fn rate_for(ahead: f64, cushion: f64, cadence: f64, segment: f64) -> f64 {
    let top = if segment > cadence {
        1.0
    } else {
        PLAY_RATE_MAX
    };
    // Math.min and Math.max: a NaN rate (an empty cadence over an empty segment) stays NaN, as the JS's does
    js_max(
        PLAY_RATE_MIN,
        js_min(top, (ahead - cushion) / js_max(cadence, segment)),
    )
}

/// `aboardAlong(from, to, k)`: a place aboard eased on one deck, the newer whole across decks.
pub fn aboard_along(from: Option<&Value>, to: &Value, k: f64) -> Value {
    let t = to.as_array().cloned().unwrap_or_default();
    let n = |a: &[Value], i: usize| number(a.get(i));
    match from.and_then(Value::as_array) {
        Some(f) if js_eq(f.first(), t.first()) && js_eq(f.get(1), t.get(1)) => Value::Array(vec![
            t.first().cloned().unwrap_or(Value::Null),
            t.get(1).cloned().unwrap_or(Value::Null),
            fnum(n(f, 2) + (n(&t, 2) - n(f, 2)) * k),
            fnum(n(f, 3) + (n(&t, 3) - n(f, 3)) * k),
            fnum(n(f, 4) + (n(&t, 4) - n(f, 4)) * k),
        ]),
        _ => Value::Array(t),
    }
}

/// `rideAlong(from, to, k)`: a ride's offset eased on one piece, the newer whole across pieces.
pub fn ride_along(from: Option<&Value>, to: &Value, k: f64) -> Value {
    let t = to.as_array().cloned().unwrap_or_default();
    let n = |a: &[Value], i: usize| number(a.get(i));
    match from.and_then(Value::as_array) {
        Some(f) if js_eq(f.first(), t.first()) => Value::Array(vec![
            t.first().cloned().unwrap_or(Value::Null),
            fnum(n(f, 1) + (n(&t, 1) - n(f, 1)) * k),
            fnum(n(f, 2) + (n(&t, 2) - n(f, 2)) * k),
            fnum(n(f, 3) + (n(&t, 3) - n(f, 3)) * k),
        ]),
        _ => Value::Array(t),
    }
}

/// `===` on two array members (absent is `undefined`).
fn js_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Array(_) | Value::Object(_)), _) => false,
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// `lerpPose(from, to, t)`: the pose between two, the yaw by the shorter arc, every discrete field the newer's.
pub fn lerp_pose(from: Option<&Value>, to: &Value, t: f64) -> Value {
    let Some(from) = from.filter(|f| !f.is_null()) else {
        return to.clone();
    };
    let g = |v: &Value, k: &str| v.get(k).cloned();
    let k = if truthy(from.get("st")) != truthy(to.get("st")) || t > 1.0 {
        1.0
    } else if t < 0.0 {
        0.0
    } else {
        t
    };
    let f = |v: &Value, key: &str| number(v.get(key));
    let ease = |key: &str| f(from, key) + (f(to, key) - f(from, key)) * k;
    let mut o = Map::new();
    o.insert("x".into(), fnum(ease("x")));
    o.insert("y".into(), fnum(ease("y")));
    o.insert("z".into(), fnum(ease("z")));
    let (ay, by) = (f(from, "yaw"), f(to, "yaw"));
    o.insert("yaw".into(), fnum(ay + wrap_angle(by - ay) * k));
    o.insert("pitch".into(), fnum(ease("pitch")));
    if let Some(mv) = g(to, "mv") {
        o.insert("mv".into(), mv);
    }
    for (key, d) in [
        ("wd", 0.0),
        ("an", 0.0),
        ("as", 0.0),
        ("am", 0.0),
        ("sr", 0.0),
        ("cn", 0.0),
        ("cr", 0.0),
        ("ce", 4.0),
        ("ar", 0.0),
        ("fk", 0.0),
    ] {
        o.insert(key.into(), or(to.get(key), d));
    }
    let put = |o: &mut Map<String, Value>, key: &str| {
        if let Some(v) = g(to, key) {
            o.insert(key.into(), v);
        }
    };
    if truthy(to.get("rd")) {
        put(&mut o, "rd");
        o.insert("rv".into(), or(to.get("rv"), 0.0));
        if truthy(to.get("hs")) {
            o.insert("hs".into(), fnum(1.0));
        }
        if truthy(to.get("rc")) {
            put(&mut o, "rc");
        }
    }
    for key in ["lh", "ah"] {
        if truthy(to.get(key)) {
            o.insert(key.into(), fnum(1.0));
        }
    }
    if truthy(to.get("wb")) {
        put(&mut o, "wb");
    }
    if truthy(to.get("hk")) {
        put(&mut o, "hk");
        put(&mut o, "hp");
        o.insert("hb".into(), or(to.get("hb"), 0.0));
        o.insert("hq".into(), or(to.get("hq"), 0.0));
    }
    if truthy(to.get("hu")) {
        put(&mut o, "hu");
        o.insert("uq".into(), or(to.get("uq"), 20.0));
    }
    if truthy(to.get("xk")) {
        put(&mut o, "xk");
        put(&mut o, "xp");
        o.insert("xh".into(), or(to.get("xh"), 18.0));
    }
    if truthy(to.get("lc")) {
        o.insert("lc".into(), fnum(1.0));
    }
    if truthy(to.get("lt")) {
        put(&mut o, "lt");
    }
    if truthy(to.get("hl")) {
        o.insert("hl".into(), fnum(1.0));
    }
    for key in ["st", "cv"] {
        if truthy(to.get(key)) {
            put(&mut o, key);
        }
    }
    if truthy(to.get("cl")) {
        put(&mut o, "cl");
        if js::is_finite(to.get("cw")) {
            put(&mut o, "cw");
        }
        if truthy(to.get("ck")) {
            put(&mut o, "ck");
            if js::is_finite(to.get("cy")) {
                put(&mut o, "cy");
            }
            if truthy(to.get("cd")) {
                put(&mut o, "cd");
            }
        }
    }
    if truthy(to.get("ga")) {
        put(&mut o, "ga");
        if truthy(to.get("gm")) {
            put(&mut o, "gm");
        }
    }
    if truthy(to.get("gb")) {
        put(&mut o, "gb");
    }
    if let Some(ab) = to.get("ab").filter(|v| truthy(Some(v))) {
        o.insert("ab".into(), aboard_along(from.get("ab"), ab, k));
    }
    if let Some(pl) = to.get("pl").filter(|v| truthy(Some(v))) {
        o.insert("pl".into(), ride_along(from.get("pl"), pl, k));
    }
    if js::is_finite(to.get("fy")) {
        put(&mut o, "fy");
    }
    Value::Object(o)
}

/// One waypoint: a pose, and where it stands on the peer's own clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Waypoint {
    /// The pose.
    pub pose: Value,
    /// Its place on the path, ms of the peer's time.
    pub c: f64,
}

/// `poseAlong(path, c)`: the pose drawn at `c` along a path.
pub fn pose_along(path: &[Waypoint], c: f64) -> Option<Value> {
    let first = path.first()?;
    if c <= first.c {
        return Some(lerp_pose(Some(&first.pose), &first.pose, 0.0));
    }
    let last = path.last()?;
    if c >= last.c {
        return Some(lerp_pose(Some(&last.pose), &last.pose, 1.0));
    }
    let mut i = 0;
    while i < path.len() - 2 && path[i + 1].c <= c {
        i += 1;
    }
    let (a, b) = (&path[i], &path[i + 1]);
    Some(lerp_pose(Some(&a.pose), &b.pose, (c - a.c) / (b.c - a.c)))
}

/// `groundDist(a, b)`: `Math.hypot` on the ground.
pub fn ground_dist(a: &Value, b: &Value) -> f64 {
    let dx = number(a.get("x")) - number(b.get("x"));
    let dz = number(a.get("z")) - number(b.get("z"));
    js_hypot(dx, dz)
}

/// V8's `Math.hypot` for two: the scaled sum, which is not `f64::hypot`.
fn js_hypot(a: f64, b: f64) -> f64 {
    if a.is_infinite() || b.is_infinite() {
        return f64::INFINITY;
    }
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    let (a, b) = (a.abs(), b.abs());
    let max = a.max(b);
    if max == 0.0 {
        return 0.0;
    }
    // V8 divides by the largest and sums with Kahan compensation, in argument order
    let mut sum = 0.0f64;
    let mut comp = 0.0f64;
    for v in [a, b] {
        let r = v / max;
        let s = r * r - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * max
}

/// The last pose a halo heard from me (`_haloPosed`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HaloPosed {
    /// Where.
    pub x: f64,
    /// Where.
    pub z: f64,
    /// `mv | 0`.
    pub mv: i32,
    /// When.
    pub at: f64,
}

/// `haloPoseDue(last, pose, now)`: is this pose due to a halo that last heard `last`?
pub fn halo_pose_due(last: Option<&HaloPosed>, pose: &Value, now: f64) -> bool {
    let Some(last) = last else {
        return true;
    };
    if now - last.at >= L::HEARTBEAT_MS as f64 {
        return true;
    }
    let (x, z) = (number(pose.get("x")), number(pose.get("z")));
    if js::int32(pose.get("mv")) == 0 && (last.mv != 0 || x != last.x || z != last.z) {
        return true;
    }
    let u = L::PIXEL_UNITS as f64;
    if (x / u).floor() != (last.x / u).floor() || (z / u).floor() != (last.z / u).floor() {
        return true;
    }
    let (dx, dz) = (x - last.x, z - last.z);
    dx * dx + dz * dz >= HALO_STEP_UNITS * HALO_STEP_UNITS
}

/// A peer's play-out: the room that speaks for it, its path and cursor, its measured cadence and its send-time clock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Play {
    /// `src`: the room whose poses move it.
    pub src: Option<String>,
    /// `srcAt`: when that room last spoke.
    pub src_at: Option<f64>,
    /// `alts`: the other rooms' recent poses `(room, pose, at)`.
    pub alts: Vec<(String, Value, f64)>,
    /// `leads`: another room's leads in a row.
    pub leads: f64,
    /// `leadRoom`: which room.
    pub lead_room: Option<String>,
    /// `timed`: its poses carry send times.
    pub timed: bool,
    /// `path`: the waypoints (None: never laid).
    pub path: Option<Vec<Waypoint>>,
    /// `cadence`: the intervals sampled.
    pub cadence: Vec<f64>,
    /// `offs`: the timed arrivals' lateness.
    pub offs: Vec<f64>,
    /// `tsU`: the newest send time, unwrapped.
    pub ts_u: Option<f64>,
    /// `movedU`: the send time of the last pose that moved it.
    pub moved_u: Option<f64>,
    /// `tsRaw`: the newest send time as it came.
    pub ts_raw: Option<f64>,
    /// `tsAt`: when that came.
    pub ts_at: Option<f64>,
    /// `gap`: the cadence measured.
    pub gap: Option<f64>,
    /// `movedAt`: when an untimed pose last moved it.
    pub moved_at: Option<f64>,
    /// `cur`: the cursor on the path.
    pub cur: Option<f64>,
    /// `rate`: the cursor's rate.
    pub rate: Option<f64>,
    /// `playAt`: when the cursor was last moved.
    pub play_at: Option<f64>,
    /// `from`: where it was drawn when the newest pose came.
    pub from: Value,
    /// `at`: when the newest pose came.
    pub at: f64,
    /// `shown`: where it is drawn now (null: nowhere yet).
    pub shown: Value,
    /// `drawn`: the place the play-out last drew.
    pub drawn: Option<Value>,
    /// `drawnAt`: when that place last moved.
    pub drawn_at: f64,
}

/// What `arrive` asks of the session: whether a room still holds the peer and is a room I hold (`_srcLive`'s last test,
/// and the lead's).
pub type Holds<'a> = &'a dyn Fn(&str) -> bool;

impl Play {
    /// A peer stood by an introduction or a pose (`_peer`): drawn where it stands.
    pub fn new(pose: &Value, now: f64) -> Self {
        Self {
            from: pose.clone(),
            at: now,
            shown: pose.clone(),
            ..Self::default()
        }
    }

    /// `_play(p, now)`: the cursor moved on to `now`; waypoints behind it let go.
    pub fn play(&mut self, now: f64) {
        let Some(path) = self.path.as_mut().filter(|p| !p.is_empty()) else {
            return;
        };
        let end = path[path.len() - 1].c;
        let cur = self.cur.unwrap_or(0.0)
            + js_max(0.0, now - self.play_at.unwrap_or(now)) * self.rate.unwrap_or(1.0);
        self.cur = Some(js_min(end, cur));
        self.play_at = Some(now);
        let c = self.cur.unwrap_or(0.0);
        while path.len() > 1 && path[1].c <= c {
            path.remove(0);
        }
    }

    /// `_srcLive(p, now)`: the source room still speaks for the peer.
    pub fn src_live(&self, now: f64, holds: Holds) -> bool {
        let (Some(src), Some(at)) = (&self.src, self.src_at) else {
            return false;
        };
        if now - at
            > js_max(
                SOURCE_STALE_MIN_MS,
                SOURCE_STALE_GAPS * self.gap.unwrap_or(DEFAULT_CADENCE),
            )
        {
            return false;
        }
        holds(src)
    }

    fn shown_now(&self, pose: &Value) -> Value {
        self.path
            .as_ref()
            .filter(|p| !p.is_empty())
            .and_then(|p| pose_along(p, self.cur.unwrap_or(0.0)))
            .or_else(|| (!self.shown.is_null()).then(|| self.shown.clone()))
            .unwrap_or_else(|| pose.clone())
    }

    /// `_arrive(p, pose, now, room, intro)`: a pose in, heard through `room`. `held` is the peer's newest pose (`p.pose`),
    /// `seen` its `seenAt`.
    #[allow(clippy::too_many_arguments)]
    pub fn arrive(
        &mut self,
        held: &mut Value,
        seen: &mut f64,
        pose: Value,
        now: f64,
        room: &str,
        intro: bool,
        holds: Holds,
    ) {
        if js::is_integer(pose.get("ts")) {
            self.arrive_timed(held, seen, pose, now, room, intro);
            return;
        }
        if self.timed {
            self.timed = false;
            self.path = None;
            self.cadence.clear();
        }
        let from_source = self.src.is_none() || self.src.as_deref() == Some(room);
        if !from_source && self.src_live(now, holds) {
            if !intro {
                self.alts.push((room.to_string(), pose, now));
                if self.alts.len() > LEAD_KEEP {
                    self.alts.remove(0);
                }
            }
            *seen = now;
            return;
        }
        if !intro {
            let seen_alt = if self.src.as_deref() == Some(room) {
                self.alts
                    .iter()
                    .find(|(r, p, _)| {
                        r != room && !crate::relay::pose_changed(Some(p), Some(&pose))
                    })
                    .cloned()
            } else {
                None
            };
            match seen_alt {
                Some((r, _, at)) if now - at >= SOURCE_LEAD_MIN_MS => {
                    self.leads = if Some(&r) == self.lead_room.as_ref() {
                        self.leads + 1.0
                    } else {
                        1.0
                    };
                    self.lead_room = Some(r);
                }
                _ => self.leads = 0.0,
            }
            self.src = Some(room.to_string());
            self.src_at = Some(now);
            if self.leads >= SOURCE_LEADS {
                if let Some(lr) = self.lead_room.clone().filter(|lr| holds(lr)) {
                    self.src = Some(lr);
                    self.leads = 0.0;
                    self.alts.clear();
                }
            }
        }
        if !held.is_null() && !crate::relay::pose_changed(Some(held), Some(&pose)) {
            *seen = now;
            return;
        }
        let since = self.moved_at.map(|m| now - m);
        if let Some(s) = since.filter(|s| *s >= GAP_MIN_MS && *s <= PAUSE_MS) {
            self.cadence.push(js_min(GAP_MAX_MS, s));
            if self.cadence.len() > CADENCE_SAMPLES {
                self.cadence.remove(0);
            }
            self.gap = Some(cadence_of(&self.cadence));
        }
        let was_moving = !held.is_null() && js::int32(held.get("mv")) != 0;
        self.moved_at = Some(now);
        self.play(now);
        let shown = self.shown_now(&pose);
        if ground_dist(&shown, &pose) > snap_units_for(room) {
            self.snap(held, seen, pose, now, 0.0);
            return;
        }
        let cadence = self.gap.unwrap_or(DEFAULT_CADENCE);
        if self.path.as_ref().is_none_or(Vec::is_empty) {
            self.path = Some(vec![Waypoint {
                pose: shown.clone(),
                c: 0.0,
            }]);
            self.cur = Some(0.0);
            self.play_at = Some(now);
        }
        let path = self.path.get_or_insert_with(Vec::new);
        let end = path.last().map_or(0.0, |w| w.c);
        let seg = segment_for(since, cadence, was_moving);
        path.push(Waypoint {
            pose: pose.clone(),
            c: end + seg,
        });
        if path.len() > PATH_MAX {
            let n = path.len() - PATH_MAX;
            path.drain(2..2 + n);
        }
        self.rate = Some(rate_for(
            end + seg - self.cur.unwrap_or(f64::NAN),
            cushion_of(&self.cadence, cadence),
            cadence,
            seg,
        ));
        self.from = shown;
        *held = pose;
        self.at = now;
        *seen = now;
    }

    fn snap(&mut self, held: &mut Value, seen: &mut f64, pose: Value, now: f64, c: f64) {
        self.path = Some(vec![Waypoint {
            pose: pose.clone(),
            c,
        }]);
        self.cur = Some(c);
        self.rate = Some(1.0);
        self.play_at = Some(now);
        self.from = pose.clone();
        self.shown = pose.clone();
        *held = pose;
        self.at = now;
        *seen = now;
    }

    /// `_arriveTimed(p, pose, now, room, intro)`: a pose carrying its send time.
    fn arrive_timed(
        &mut self,
        held: &mut Value,
        seen: &mut f64,
        pose: Value,
        now: f64,
        room: &str,
        intro: bool,
    ) {
        if !self.timed {
            self.timed = true;
            self.path = None;
            self.cadence.clear();
            self.offs.clear();
            self.ts_u = None;
            self.moved_u = None;
            if js::is_integer(held.get("ts")) {
                let t = number(held.get("ts"));
                self.ts_raw = Some(t);
                self.ts_u = Some(t);
                self.ts_at = Some(*seen);
            }
        }
        let ts = number(pose.get("ts"));
        let u = match self.ts_u {
            None => ts,
            Some(tu) => {
                let d = crate::relay::pose_ts_diff(ts, self.ts_raw.unwrap_or(f64::NAN));
                if d > 0.0 {
                    tu + d
                } else if now - self.ts_at.unwrap_or(f64::NEG_INFINITY) <= TS_RESYNC_MS {
                    *seen = now;
                    return;
                } else {
                    self.path = None;
                    self.cadence.clear();
                    self.offs.clear();
                    self.moved_u = None;
                    ts
                }
            }
        };
        self.ts_raw = Some(ts);
        self.ts_u = Some(u);
        self.ts_at = Some(now);
        self.src = Some(room.to_string());
        self.src_at = Some(now);
        if !intro {
            self.offs.push(now - u);
            if self.offs.len() > OFFSET_SAMPLES {
                self.offs.remove(0);
            }
        }
        if !held.is_null() && !crate::relay::pose_changed(Some(held), Some(&pose)) {
            *seen = now;
            return;
        }
        if let Some(dt) = self
            .moved_u
            .map(|m| u - m)
            .filter(|d| *d >= GAP_MIN_MS && *d <= PAUSE_MS)
        {
            self.cadence.push(dt);
            if self.cadence.len() > CADENCE_SAMPLES {
                self.cadence.remove(0);
            }
            self.gap = Some(cadence_of(&self.cadence));
        }
        let was_moving = !held.is_null() && js::int32(held.get("mv")) != 0;
        self.moved_u = Some(u);
        self.play(now);
        let shown = self.shown_now(&pose);
        if ground_dist(&shown, &pose) > snap_units_for(room) {
            self.snap(held, seen, pose, now, u);
            return;
        }
        let cadence = self.gap.unwrap_or(DEFAULT_CADENCE);
        if self.path.as_ref().is_none_or(Vec::is_empty) {
            self.path = Some(vec![Waypoint {
                pose: shown.clone(),
                c: u - cadence,
            }]);
            self.cur = Some(u - cadence);
            self.play_at = Some(now);
        }
        let path = self.path.get_or_insert_with(Vec::new);
        let end = path.last().map_or(0.0, |w| w.c);
        let at = js_max(u, end + 1.0);
        let longest = if was_moving {
            js_max(GAP_MAX_MS, cadence)
        } else {
            cadence
        };
        if at - end > longest {
            let last = path.last().map(|w| w.pose.clone()).unwrap_or(Value::Null);
            path.push(Waypoint {
                pose: last,
                c: at - longest,
            });
        }
        let starts_at = path.last().map_or(0.0, |w| w.c);
        path.push(Waypoint {
            pose: pose.clone(),
            c: at,
        });
        if path.len() > PATH_MAX {
            let n = path.len() - PATH_MAX;
            path.drain(2..2 + n);
        }
        let offs: Vec<f64> = if self.offs.is_empty() {
            vec![now - u]
        } else {
            self.offs.clone()
        };
        let fastest = offs.iter().copied().fold(f64::INFINITY, js_min);
        let slowest = offs.iter().copied().fold(f64::NEG_INFINITY, js_max);
        let target = now - (fastest + cadence + js_min(cadence, slowest - fastest));
        let cur = self.cur.unwrap_or(f64::NAN);
        if cur >= end && !was_moving {
            self.cur = Some(js_max(cur, js_min(target, starts_at)));
        }
        self.rate = Some(js_max(
            PLAY_RATE_MIN,
            js_min(
                PLAY_RATE_MAX,
                1.0 + (target - self.cur.unwrap_or(f64::NAN)) / cadence,
            ),
        ));
        self.from = shown;
        *held = pose;
        self.at = now;
        *seen = now;
    }

    /// `tick`'s play-out for one peer with a pose: the path seeded if none, the cursor moved, the drawn pose read, and a
    /// body drawn standing still read standing after SHOWN_MOVE_HOLD_MS.
    pub fn draw(&mut self, held: &Value, now: f64) {
        if self.path.as_ref().is_none_or(Vec::is_empty) {
            let c = if self.timed {
                self.ts_u.unwrap_or(0.0)
            } else {
                0.0
            };
            let base = if self.shown.is_null() {
                held.clone()
            } else {
                self.shown.clone()
            };
            self.path = Some(vec![Waypoint { pose: base, c }]);
            self.cur = Some(c);
            self.rate = Some(1.0);
            self.play_at = Some(now);
        }
        self.play(now);
        let Some(mut s) = self
            .path
            .as_ref()
            .and_then(|p| pose_along(p, self.cur.unwrap_or(0.0)))
        else {
            return;
        };
        let moved = match &self.drawn {
            None => true,
            Some(was) => ["x", "y", "z"]
                .iter()
                .any(|k| number(s.get(*k)) != number(was.get(*k))),
        };
        if moved {
            self.drawn_at = now;
        } else if truthy(s.get("mv")) && now - self.drawn_at >= SHOWN_MOVE_HOLD_MS {
            if let Value::Object(m) = &mut s {
                m.insert("mv".into(), fnum(0.0));
            }
        }
        self.shown = s.clone();
        self.drawn = Some(s);
    }
}

/// `Math.min` of two: NaN wins.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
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

/// `wire.js` inRange(roomKey, from, to): within RANGE_PIXELS in a world cell, always elsewhere.
pub fn in_range(room: &str, from: Option<&Value>, to: Option<&Value>) -> bool {
    if !room.starts_with("world:") {
        return true;
    }
    let (Some(a), Some(b)) = (from.filter(|v| !v.is_null()), to.filter(|v| !v.is_null())) else {
        return false;
    };
    let u = L::PIXEL_UNITS as f64;
    let px = |v: &Value, k: &str| (number(v.get(k)) / u).floor();
    let d = js_max(
        (px(a, "x") - px(b, "x")).abs(),
        (px(a, "z") - px(b, "z")).abs(),
    );
    d <= L::RANGE_PIXELS as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_median_and_a_cushion() {
        assert_eq!(cadence_of(&[]), 100.0);
        assert_eq!(cadence_of(&[300.0, 100.0, 200.0]), 200.0);
        assert_eq!(cadence_of(&[100.0, 300.0]), 200.0);
        assert_eq!(cushion_of(&[90.0, 130.0], 100.0), 30.0);
    }

    #[test]
    fn a_pose_halfway() {
        let a = json!({"x": 0, "y": 0, "z": 0, "yaw": 3.0, "pitch": 0, "mv": 1});
        let b = json!({"x": 10, "y": 0, "z": 0, "yaw": -3.0, "pitch": 0, "mv": 1});
        let m = lerp_pose(Some(&a), &b, 0.5);
        assert_eq!(m["x"].as_f64(), Some(5.0));
        assert!(m["yaw"].as_f64().unwrap().abs() > 3.0);
    }

    #[test]
    fn hypot_is_v8s() {
        assert_eq!(js_hypot(3.0, 4.0), 5.0);
        assert_eq!(js_hypot(0.0, 0.0), 0.0);
    }
}
