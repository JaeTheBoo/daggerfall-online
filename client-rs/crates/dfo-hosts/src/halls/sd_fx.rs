//! src/scenes/superDungeon/sdFx.js: the Hour's blows seen. Its landings, turns and fall as bursts of sparks (drawn by the
//! gate's spark pass, src/render/gate/gateFx.js), the camera shaken by how near a landing fell, and the floor lit. Also the
//! rewind where the Hour casts a player back from the Steps' void, and the way back's exhale as one arrives.
//!
//! Read off the fight each frame; a fight first seen is taken as it stands (the voice's law). The blows' shapes are
//! dfo-events' (`stomp_front_at`, `hand_angle_at`, `in_arena`); nothing here decides an outcome.

use dfo_events::super_dungeon::brain::{dungeon_to_realm, realm_to_dungeon, SD_ARENA, SD_PILLAR_W, SD_THRESHOLD};
use dfo_events::super_dungeon::fight::{sd_body_at, SdBody, SdFightState};
use dfo_events::super_dungeon::marks::sd_ending_of;
use dfo_events::super_dungeon::remnant::{
    hand_angle_at, in_arena, sd_blow_of, sd_pillars, stomp_front_at, SdAtk, SD_ARENA_SLACK, SD_BODY_GOLD, SD_BODY_HOUR,
    SD_BODY_REMNANT, SD_BODY_SILVER, SD_ECHO, SD_REM,
};
use dfo_scene::sd::steps_law::{sd_course, Course};
use std::collections::BTreeSet;

use super::remnant_voice::SD_SLIP_FRAC;

/// A burst's kind: its share of the sparks, its power, whether it is the brass's grit, and its light ([intensity,
/// reach m]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxKind {
    pub name: &'static str,
    pub share: f64,
    pub power: f64,
    pub grit: bool,
    pub light: Option<[f64; 2]>,
}
const fn kind(name: &'static str, share: f64, power: f64, grit: bool, light: Option<[f64; 2]>) -> FxKind {
    FxKind { name, share, power, grit, light }
}
pub const STOMP: FxKind = kind("stomp", 0.8, 1.15, true, Some([1.2, 9.0]));
pub const RING: FxKind = kind("ring", 0.18, 0.4, true, None);
pub const HAND: FxKind = kind("hand", 0.45, 0.8, false, Some([1.0, 8.0]));
pub const VOLLEY: FxKind = kind("volley", 0.4, 0.75, true, Some([0.8, 5.0]));
pub const PULSE: FxKind = kind("pulse", 0.7, 1.3, false, Some([2.0, 30.0]));
pub const RESET: FxKind = kind("reset", 1.0, 1.6, false, Some([3.0, 40.0]));
pub const END: FxKind = kind("end", 1.0, 2.0, false, Some([4.0, 45.0]));
pub const ECHO_RISE: FxKind = kind("echoRise", 0.6, 0.9, false, Some([1.0, 8.0]));
pub const ECHO_FALL: FxKind = kind("echoFall", 0.9, 1.3, true, Some([1.5, 10.0]));
pub const HEART_RISE: FxKind = kind("heartRise", 0.3, 0.45, false, None);
pub const HEART_BREAK: FxKind = kind("heartBreak", 0.5, 0.8, false, Some([1.0, 6.0]));
pub const STUN: FxKind = kind("stun", 0.6, 0.9, false, Some([1.2, 12.0]));
pub const WAKE: FxKind = kind("wake", 0.7, 0.9, true, None);
pub const SLIP: FxKind = kind("slip", 0.45, 0.7, true, None);
pub const FALL: FxKind = kind("fall", 1.0, 2.0, false, None);
pub const COLUMN: FxKind = kind("column", 0.7, 1.2, true, None);
pub const HOME: FxKind = kind("home", 0.5, 0.7, false, Some([1.0, 8.0]));
/// The rewind: gold sparks gathering in, its light swelling to the end.
pub const REWIND: FxKind = kind("rewind", 0.75, 0.55, false, Some([1.4, 7.0]));
/// The way back's exhale: brass sparks from its face.
pub const EXHALE: FxKind = kind("exhale", 0.4, 0.55, false, Some([1.2, 8.0]));

/// The rewind's reading: how near the void's floor my feet were (m above it), how near a checkpoint's landing they
/// stand now (m), how high over my feet its sparks gather (m), and how soon after the frame before (ms).
pub const REWIND_FELL: f64 = 1.5;
pub const REWIND_LANDED: f64 = 0.6;
pub const REWIND_CHEST: f64 = 1.0;
pub const REWIND_GAP: f64 = 500.0;
/// The exhale's place: m before the way back's face, m up its ring.
pub const EXHALE_AHEAD: f64 = 0.8;
pub const EXHALE_UP: f64 = 2.2;
/// src/world/superDungeon/sdRealm.js SD_WAY_BACK_Z and sdSteps.js SD_VOID_Y.
pub const SD_WAY_BACK_Z: f64 = -5.0;
pub const SD_VOID_Y: f64 = -30.0;
/// src/scenes/superDungeon/sdRemnant.js SD_REM_SINK_MS: how long the Remnant takes to sink after its fall (ms).
pub const SD_REM_SINK_MS: f64 = 4000.0;
/// src/render/gate/gateFx.js: a burst's span, the most standing, a landing's light's span (ms).
pub const FX_BURST_MS: f64 = 1100.0;
pub const FX_BURSTS_MAX: usize = 16;
pub const FX_LIGHT_MS: f64 = 450.0;

/// The colours (linear rgb).
pub const BRASS: [f64; 3] = [1.0, 0.68, 0.28];
pub const GOLD: [f64; 3] = [1.0, 0.82, 0.35];
pub const SILVER: [f64; 3] = [0.82, 0.88, 1.0];
pub const MANTELLA: [f64; 3] = [0.45, 1.0, 0.6];
pub const RESET_C: [f64; 3] = [0.7, 1.0, 0.85];
pub const END_C: [f64; 3] = [1.0, 0.32, 0.26];
pub const HEART: [f64; 3] = [0.6, 1.0, 0.8];
pub const PALE: [f64; 3] = [0.85, 0.9, 1.0];

/// The Hearts' and the stun's light: the Hollow's Ending's, else the Mantella's.
pub fn sd_heart_color_of(s: &SdFightState) -> [f64; 3] {
    let mk: Vec<&str> = s.mk.iter().flatten().map(String::as_str).collect();
    sd_ending_of(&mk).map_or(HEART, |e| e.light)
}

/// The shakes: [at nought metres, the reach it fades over (0: the whole arena)].
pub fn shake_of(kind: &str) -> Option<[f64; 2]> {
    Some(match kind {
        "stomp" => [2.5, 14.0],
        "volley" => [1.2, 6.0],
        "pulse" => [1.5, 0.0],
        "reset" => [3.0, 0.0],
        "end" => [5.0, 0.0],
        "fall" => [4.0, 0.0],
        "echoFall" => [1.5, 10.0],
        "wake" => [2.0, 0.0],
        "stun" => [1.5, 20.0],
        _ => return None,
    })
}
/// The shake of `kind` at feet `d` metres from it.
pub fn sd_shake(kind: &str, d: f64) -> f64 {
    match shake_of(kind) {
        None => 0.0,
        Some(w) if !(w[1] > 0.0) => w[0],
        Some(w) => w[0] * 0f64.max(1.0 - d / w[1]),
    }
}
/// A turn shown this late at most (ms), a landing this late; the fall's column (bursts, from its thud, apart); flash.
pub const SD_FX_LATE_MS: f64 = 1500.0;
pub const SD_FX_LAND_LATE_MS: f64 = 500.0;
pub const COLUMN_N: usize = 3;
pub const COLUMN_AT: f64 = 1500.0;
pub const COLUMN_STEP: f64 = 250.0;
pub const SD_FX_FLASH_MS: f64 = 400.0;
/// The Stomp's ring throws its dust at this many points, this long into its roll.
pub const RING_DUST_N: usize = 6;
pub const RING_DUST_AFTER: f64 = 400.0;
/// The Hour-Hand's flash stands this far before its body's chest.
pub const SD_HAND_FLASH_OUT: f64 = 1.2;
/// src/scenes/superDungeon/sdSpoils.js SD_PILLAR_CLEAR_M: how far clear of a pillar's square a place on the arena's floor is put (m).
pub const SD_PILLAR_CLEAR_M: f64 = 1.2;

/// The arena's floor (the dungeon's y) and its edge (x, z, radius).
pub fn fx_floor_y() -> f64 {
    realm_to_dungeon(SD_ARENA.x, 0.0, SD_ARENA.z)[1]
}
pub fn fx_edge() -> [f64; 3] {
    let c = realm_to_dungeon(SD_ARENA.x, 0.0, SD_ARENA.z);
    [c[0], c[2], SD_ARENA.r]
}

/// src/scenes/superDungeon/sdSpoils.js clearOfPillars: a place on the arena's floor put out of any pillar's square the shortest way.
pub fn clear_of_pillars(mut x: f64, mut z: f64, margin: f64) -> [f64; 2] {
    let half = SD_PILLAR_W / 2.0 + margin;
    for [px, pz] in sd_pillars() {
        let (dx, dz) = (x - px, z - pz);
        if dx.abs() >= half || dz.abs() >= half {
            continue;
        }
        if half - dx.abs() < half - dz.abs() {
            x = px + if dx < 0.0 { -half } else { half };
        } else {
            z = pz + if dz < 0.0 { -half } else { half };
        }
    }
    [x, z]
}

/// Each checkpoint's island as a burst's floor's edge ([x, z, radius], the dungeon's frame).
pub fn sd_rewind_edges_of(course: &Course) -> Vec<[f64; 3]> {
    course
        .checkpoints
        .iter()
        .map(|c| {
            let at = realm_to_dungeon(c.x, c.y, c.z);
            [at[0], at[2], c.r]
        })
        .collect()
}
/// Whether my feet, realm y `was_y` the frame before and realm (x, y, z) now, were cast back: fallen to the void's
/// floor and standing on a checkpoint's landing. Its index.
pub fn sd_cast_back_seen(was_y: f64, x: f64, y: f64, z: f64, course: &Course) -> Option<usize> {
    if !(was_y < SD_VOID_Y + REWIND_FELL) {
        return None;
    }
    course.checkpoints.iter().position(|c| {
        (x - c.x).abs() < REWIND_LANDED && (z - c.z).abs() < REWIND_LANDED && (y - c.y).abs() < REWIND_LANDED
    })
}

/// A burst: where (the dungeon's frame), when it began (the fight's clock, ms), its kind and colour, the floor its
/// sparks rest on and the edge they fall past; `t` its age in seconds as `bursts` reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub at: [f64; 3],
    pub at0: f64,
    pub t: f64,
    pub kind: FxKind,
    pub color: [f64; 3],
    pub floor: f64,
    pub edge: [f64; 3],
}

/// A light: where, its reach, its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxLight {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

struct Seen {
    fi: f64,
    awake: bool,
    stun: bool,
    fell: bool,
    slipped: bool,
    column: usize,
    home: bool,
    ec: Vec<bool>,
    cx: Option<f64>,
    hearts: Vec<f64>,
    cxc: Vec<[f64; 3]>,
    blows: BTreeSet<u64>,
    order: Vec<u64>,
}

fn blows_of(s: &SdFightState) -> Vec<(f64, &SdAtk)> {
    let mut out = Vec::new();
    if let Some(a) = &s.rem.atk {
        out.push((SD_BODY_REMNANT, a));
    }
    for (i, e) in s.ec.iter().flatten().enumerate() {
        if let (true, Some(a)) = (e.h > 0.0, &e.body.atk) {
            out.push((SD_BODY_GOLD + i as f64, a));
        }
    }
    if let Some(a) = &s.clk {
        out.push((SD_BODY_HOUR, a));
    }
    out
}
fn where_(x: f64, y: f64, z: f64) -> [f64; 3] {
    realm_to_dungeon(SD_ARENA.x + x, y, SD_ARENA.z + z)
}
fn body_of(s: &SdFightState, b: f64) -> Option<&SdBody> {
    if b == SD_BODY_REMNANT {
        Some(&s.rem)
    } else if b == SD_BODY_HOUR {
        None
    } else {
        s.ec.as_ref()?.get((b - SD_BODY_GOLD) as usize).map(|e| &e.body)
    }
}
fn color_of(b: f64) -> [f64; 3] {
    if b == SD_BODY_GOLD {
        GOLD
    } else if b == SD_BODY_SILVER {
        SILVER
    } else {
        BRASS
    }
}

/// The Hour's blows seen on this screen.
pub struct SdFx {
    course: Course,
    rewind_edges: Vec<[f64; 3]>,
    bursts: Vec<Burst>,
    k: Option<Seen>,
    flash_at: f64,
    was_y: f64,
    was_at: f64,
    here: bool,
    shakes: Vec<f64>,
    arrived: bool,
}

impl Default for SdFx {
    fn default() -> Self {
        Self::new(sd_course())
    }
}

impl SdFx {
    /// `course` the course whose checkpoints the rewind reads (the Hour's by default).
    pub fn new(course: Course) -> Self {
        Self {
            rewind_edges: sd_rewind_edges_of(&course),
            course,
            bursts: Vec::new(),
            k: None,
            flash_at: f64::NEG_INFINITY,
            was_y: f64::NAN,
            was_at: f64::NEG_INFINITY,
            here: false,
            shakes: Vec::new(),
            arrived: false,
        }
    }

    /// The camera shakes asked since the last call (each under the player's own maxShake).
    pub fn take_shakes(&mut self) -> Vec<f64> {
        std::mem::take(&mut self.shakes)
    }
    /// Whether my feet first stood on the Threshold since the last call: the way back's ring turns once.
    pub fn take_arrived(&mut self) -> bool {
        std::mem::take(&mut self.arrived)
    }

    fn add(&mut self, p: [f64; 3], at0: f64, kind: FxKind, color: [f64; 3], floor: f64) -> &mut Burst {
        let b = Burst { at: p, at0, t: 0.0, kind, color, floor, edge: fx_edge() };
        if self.bursts.len() < FX_BURSTS_MAX {
            self.bursts.push(b);
            return self.bursts.last_mut().expect("pushed");
        }
        let mut oldest = 0;
        for (i, q) in self.bursts.iter().enumerate() {
            if q.at0 < self.bursts[oldest].at0 {
                oldest = i;
            }
        }
        self.bursts[oldest] = b;
        &mut self.bursts[oldest]
    }
    fn add_floor(&mut self, p: [f64; 3], at0: f64, kind: FxKind, color: [f64; 3]) {
        self.add(p, at0, kind, color, fx_floor_y());
    }
    fn rewound(&mut self, f: [f64; 3], c: usize, t: f64) {
        let edge = self.rewind_edges[c];
        self.add([f[0], f[1] + REWIND_CHEST, f[2]], t, REWIND, GOLD, f[1]).edge = edge;
    }
    fn exhaled(&mut self, t: f64) {
        let from = realm_to_dungeon(0.0, EXHALE_UP, SD_WAY_BACK_Z + EXHALE_AHEAD);
        let th = realm_to_dungeon(SD_THRESHOLD.x, 0.0, SD_THRESHOLD.z);
        self.add(from, t, EXHALE, BRASS, th[1]).edge = [th[0], th[2], SD_THRESHOLD.r];
    }
    fn felt(&mut self, kind: &str, x: f64, z: f64, mine: Option<[f64; 2]>) {
        let Some(m) = mine else { return };
        if !shake_of(kind).is_some_and(|w| w[1] > 0.0) && !in_arena(m[0], m[1], SD_ARENA_SLACK) {
            return;
        }
        let s = sd_shake(kind, (m[0] - x).hypot(m[1] - z));
        if s >= 0.05 {
            self.shakes.push(s);
        }
    }
    fn landed(&mut self, s: &SdFightState, b: f64, a: &SdAtk, mine: Option<[f64; 2]>) {
        let Some(blow) = sd_blow_of(a.a) else { return };
        let [bx, bz] = body_of(s, b).map_or([0.0, 0.0], |body| sd_body_at(Some(body), a.at));
        let color = color_of(b);
        match blow.key {
            "stomp" => {
                self.add_floor(where_(a.x, 0.1, a.z), a.at, STOMP, color);
                let r = stomp_front_at(a, a.at + RING_DUST_AFTER);
                for i in 0..RING_DUST_N {
                    let g = (i as f64 / RING_DUST_N as f64) * std::f64::consts::PI * 2.0;
                    let (x, z) = (a.x + g.sin() * r, a.z + g.cos() * r);
                    if x.hypot(z) <= SD_ARENA.r {
                        self.add_floor(where_(x, 0.1, z), a.at + RING_DUST_AFTER, RING, color);
                    }
                }
                self.felt("stomp", a.x, a.z, mine);
            }
            "hand" => {
                let g = hand_angle_at(a, a.at).unwrap_or(a.yw);
                let rem = b == SD_BODY_REMNANT;
                let out = if rem { SD_REM.0 } else { SD_ECHO.0 } + SD_HAND_FLASH_OUT;
                let h = if rem { SD_REM.1 } else { SD_ECHO.1 } * 0.55;
                self.add_floor(
                    where_(bx + g.sin() * out, h, bz + g.cos() * out),
                    a.at,
                    HAND,
                    if rem { GOLD } else { color },
                );
            }
            "volley" => {
                let tg = a.targets();
                for q in &tg {
                    self.add_floor(where_(q[0], 0.1, q[1]), a.at, VOLLEY, color);
                }
                if let (Some(m), Some(first)) = (mine, tg.first()) {
                    let d = |q: &[f64; 2]| (q[0] - m[0]).hypot(q[1] - m[1]);
                    let near = tg.iter().fold(*first, |o, q| if d(q) < d(&o) { *q } else { o });
                    self.felt("volley", near[0], near[1], mine);
                }
            }
            "pulse" => {
                self.add_floor(where_(0.0, 2.0, 0.0), a.at, PULSE, MANTELLA);
                self.felt("pulse", 0.0, 0.0, mine);
            }
            "reset" if !(s.su > a.at) => {
                self.add_floor(where_(0.0, 3.0, 0.0), a.at, RESET, RESET_C);
                self.felt("reset", 0.0, 0.0, mine);
            }
            "end" => {
                self.add_floor(where_(0.0, 3.0, 0.0), a.at, END, END_C);
                self.felt("end", 0.0, 0.0, mine);
            }
            _ => {}
        }
    }
    fn landing(&mut self, s: &SdFightState, b: f64, a: &SdAtk, t: f64, mine: Option<[f64; 2]>) {
        let id = a.i.to_bits();
        let k = self.k.as_mut().expect("seen");
        if k.blows.contains(&id) || t < a.at {
            return;
        }
        k.blows.insert(id);
        k.order.push(id);
        if k.blows.len() > 48 {
            let first = k.order.remove(0);
            k.blows.remove(&first);
        }
        if t - a.at < SD_FX_LAND_LATE_MS {
            self.landed(s, b, a, mine);
        }
    }

    /// One frame of fight `s` (None out of the Hour) at `t` (the fight's clock, ms), `feet` mine in the dungeon's
    /// frame, `ready` whether the arrival can be seen yet (the veil open).
    pub fn frame(&mut self, s: Option<&SdFightState>, t: f64, feet: Option<[f64; 3]>, ready: bool) {
        if t.is_finite() {
            self.bursts.retain(|b| t - b.at0 <= FX_BURST_MS + 200.0);
        }
        let mine = feet.map(|f| {
            let r = dungeon_to_realm(f[0], f[1], f[2]);
            [r[0] - SD_ARENA.x, r[2] - SD_ARENA.z]
        });
        if let Some(f) = feet {
            let r = dungeon_to_realm(f[0], f[1], f[2]);
            let c = if t - self.was_at < REWIND_GAP {
                sd_cast_back_seen(self.was_y, r[0], r[1], r[2], &self.course)
            } else {
                None
            };
            if let Some(c) = c {
                self.rewound(f, c, t);
            }
            if !self.here && ready {
                if t.is_finite() && (r[0] - SD_THRESHOLD.x).hypot(r[2] - SD_THRESHOLD.z) < SD_THRESHOLD.r {
                    self.exhaled(t);
                    self.arrived = true;
                }
                self.here = true;
            }
            self.was_y = r[1];
            self.was_at = if t.is_finite() { t } else { f64::NEG_INFINITY };
        } else {
            self.was_y = f64::NAN;
            self.here = false;
        }
        let Some(s) = s.filter(|s| s.fi > 0.0 && t.is_finite()) else {
            self.k = None;
            return;
        };
        if self.k.as_ref().is_none_or(|k| k.fi != s.fi) {
            self.k = Some(seen(s, t));
            return;
        }
        let rem_at = |tt: f64, y: f64| {
            let at = sd_body_at(Some(&s.rem), tt);
            (where_(at[0], y, at[1]), at[0], at[1])
        };
        if let Some(fell) = &s.fell {
            if !self.k.as_ref().expect("seen").fell {
                self.k.as_mut().expect("seen").fell = true;
                if t - fell.at < SD_FX_LATE_MS {
                    let (p, x, z) = rem_at(t, SD_REM.1 * 0.5);
                    self.add_floor(p, fell.at, FALL, GOLD);
                    self.flash_at = fell.at;
                    self.felt("fall", x, z, mine);
                    let k = self.k.as_mut().expect("seen");
                    k.column = 0;
                    k.home = false;
                }
            }
            let since = t - fell.at;
            let [x, z] = sd_body_at(Some(&s.rem), fell.at);
            loop {
                let col = self.k.as_ref().expect("seen").column;
                if !(col < COLUMN_N && since >= COLUMN_AT + col as f64 * COLUMN_STEP) {
                    break;
                }
                self.add_floor(where_(x, 0.1, z), fell.at + COLUMN_AT + col as f64 * COLUMN_STEP, COLUMN, BRASS);
                self.k.as_mut().expect("seen").column += 1;
            }
            if !self.k.as_ref().expect("seen").home && since >= SD_REM_SINK_MS {
                self.k.as_mut().expect("seen").home = true;
                let [hx, hz] = clear_of_pillars(x, z, SD_PILLAR_CLEAR_M);
                self.add_floor(where_(hx, 0.1, hz), fell.at + SD_REM_SINK_MS, HOME, PALE);
            }
            return;
        }
        if s.lost != 0.0 && !s.lost.is_nan() {
            return;
        }
        let awake = t >= s.op;
        if awake && !self.k.as_ref().expect("seen").awake && t - s.op < SD_FX_LATE_MS {
            let (p, x, z) = rem_at(t, 0.1);
            self.add_floor(p, s.op, WAKE, BRASS);
            self.felt("wake", x, z, mine);
        }
        self.k.as_mut().expect("seen").awake = awake;
        let stun = t < s.su;
        if stun && !self.k.as_ref().expect("seen").stun {
            let (p, x, z) = rem_at(t, SD_REM.1 * 0.6);
            self.add_floor(p, t, STUN, sd_heart_color_of(s));
            self.felt("stun", x, z, mine);
        }
        self.k.as_mut().expect("seen").stun = stun;
        if !self.k.as_ref().expect("seen").slipped && s.m > 0.0 && s.h / s.m < SD_SLIP_FRAC {
            self.k.as_mut().expect("seen").slipped = true;
            let (p, _, _) = rem_at(t, SD_REM.1 * 0.5);
            self.add_floor(p, t, SLIP, BRASS);
        }
        // its Echoes risen and broken
        if let Some(ec) = &s.ec {
            for (i, e) in ec.iter().enumerate() {
                let up = e.h > 0.0;
                let was = self.k.as_ref().expect("seen").ec.get(i).copied().unwrap_or(false);
                if up != was {
                    let [x, z] = sd_body_at(Some(&e.body), t);
                    let color = if i == 0 { GOLD } else { SILVER };
                    let p = where_(x, SD_ECHO.1 * 0.5, z);
                    if up {
                        self.add_floor(p, t, ECHO_RISE, color);
                    } else {
                        self.add_floor(p, t, ECHO_FALL, color);
                        self.felt("echoFall", x, z, mine);
                    }
                }
                let k = self.k.as_mut().expect("seen");
                if k.ec.len() <= i {
                    k.ec.resize(i + 1, false);
                }
                k.ec[i] = up;
            }
        } else {
            self.k.as_mut().expect("seen").ec.clear();
        }
        // the Hearts risen and broken
        let hc = sd_heart_color_of(s);
        let heart = |q: [f64; 3]| where_(q[0], 1.2, q[1]);
        let k = self.k.as_mut().expect("seen");
        let mut adds: Vec<([f64; 3], FxKind)> = Vec::new();
        match &s.cx {
            Some(x) if Some(x.i) != k.cx => {
                k.cx = Some(x.i);
                k.hearts = x.c.iter().map(|q| q[2]).collect();
                k.cxc = x.c.clone();
                adds.extend(x.c.iter().map(|q| (heart(*q), HEART_RISE)));
            }
            Some(x) => {
                for (j, q) in x.c.iter().enumerate() {
                    if k.hearts.get(j).copied().unwrap_or(0.0) > 0.0 && !(q[2] > 0.0) {
                        adds.push((heart(*q), HEART_BREAK));
                    }
                    if k.hearts.len() <= j {
                        k.hearts.resize(j + 1, 0.0);
                    }
                    k.hearts[j] = q[2];
                }
                k.cxc = x.c.clone();
            }
            None if k.cx.is_some() || !k.hearts.is_empty() || !k.cxc.is_empty() => {
                if k.cx.is_some() {
                    for (j, q) in k.cxc.iter().enumerate() {
                        if k.hearts.get(j).copied().unwrap_or(0.0) > 0.0 {
                            adds.push((heart(*q), HEART_BREAK));
                        }
                    }
                }
                k.cx = None;
                k.hearts.clear();
                k.cxc.clear();
            }
            None => {}
        }
        for (p, kd) in adds {
            self.add_floor(p, t, kd, hc);
        }
        // the landings
        for (b, a) in blows_of(s) {
            self.landing(s, b, a, t, mine);
        }
    }

    /// The bursts standing at `t` (the fight's clock), as the spark pass takes them; a rewind runs backwards.
    pub fn bursts(&mut self, t: f64) -> Vec<Burst> {
        let span = FX_BURST_MS / 1000.0;
        let mut live = Vec::new();
        for b in &mut self.bursts {
            b.t = (t - b.at0) / 1000.0;
            if b.kind == REWIND {
                b.t = if b.t >= 0.0 { span - b.t } else { -1.0 };
            }
            if b.t >= 0.0 && b.t < span {
                live.push(*b);
            }
        }
        live
    }

    /// The light the landings throw at `t`: each lit burst's flash fading over FX_LIGHT_MS (a rewind's swelling), and
    /// the fall's white-gold over the arena.
    pub fn lights(&self, t: f64) -> Vec<FxLight> {
        let mut out = Vec::new();
        for b in &self.bursts {
            let (Some(l), dt) = (b.kind.light, t - b.at0) else { continue };
            if !(0.0..FX_LIGHT_MS).contains(&dt) {
                continue;
            }
            let f = l[0] * (1.0 - dt / FX_LIGHT_MS);
            let rw = b.kind == REWIND;
            let g = if rw { l[0] - f } else { f };
            out.push(FxLight {
                at: [b.at[0], b.at[1] + if rw { 0.0 } else { 1.0 }, b.at[2]],
                range: l[1],
                color: [b.color[0] * g, b.color[1] * g, b.color[2] * g],
            });
        }
        if t >= self.flash_at && t - self.flash_at < SD_FX_FLASH_MS {
            let f = 4.0 * (1.0 - (t - self.flash_at) / SD_FX_FLASH_MS);
            out.push(FxLight {
                at: realm_to_dungeon(SD_ARENA.x, 6.0, SD_ARENA.z),
                range: 40.0,
                color: [f, f * 0.9, f * 0.7],
            });
        }
        out
    }

    /// Out of the Hour: forgotten.
    pub fn leave(&mut self) {
        self.k = None;
        self.bursts.clear();
        self.flash_at = f64::NEG_INFINITY;
        self.here = false;
    }
    /// A frame out of the Hour: the next arrival exhales.
    pub fn away(&mut self) {
        self.here = false;
        self.was_y = f64::NAN;
    }
    /// The rewind on checkpoint `c` at `t`, my feet on its landing (the lab's).
    pub fn rewind(&mut self, c: usize, t: f64) {
        if let Some(cp) = self.course.checkpoints.get(c).copied() {
            self.rewound(realm_to_dungeon(cp.x, cp.y, cp.z), c, t);
        }
    }
    /// The way back's exhale at `t` (the lab's).
    pub fn exhale(&mut self, t: f64) {
        self.exhaled(t);
    }
}

fn seen(s: &SdFightState, t: f64) -> Seen {
    let mut blows = BTreeSet::new();
    let mut order = Vec::new();
    for (_, a) in blows_of(s) {
        if t >= a.at && blows.insert(a.i.to_bits()) {
            order.push(a.i.to_bits());
        }
    }
    Seen {
        fi: s.fi,
        awake: t >= s.op,
        stun: t < s.su,
        fell: s.fell.is_some(),
        slipped: s.m > 0.0 && s.h / s.m < SD_SLIP_FRAC,
        column: COLUMN_N,
        home: true,
        ec: s.ec.iter().flatten().map(|e| e.h > 0.0).collect(),
        cx: s.cx.as_ref().map(|x| x.i),
        hearts: s.cx.as_ref().map_or(Vec::new(), |x| x.c.iter().map(|q| q[2]).collect()),
        cxc: s.cx.as_ref().map_or(Vec::new(), |x| x.c.clone()),
        blows,
        order,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// A scripted fight pinned from a Node run of src/scenes/superDungeon/sdFx.js (testdata/sd_fx.mjs): each frame's standing bursts, lights
    /// and shakes.
    #[test]
    fn matches_the_js() {
        let frames: Value = serde_json::from_str(include_str!("testdata/sd_fx.json")).unwrap();
        let mut fx = SdFx::default();
        let mut n = 0;
        for f in frames.as_array().unwrap() {
            let t = f["t"].as_f64().unwrap();
            let s: Option<SdFightState> = (!f["s"].is_null()).then(|| serde_json::from_value(f["s"].clone()).unwrap());
            let feet = f["feet"].as_array().map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap()));
            fx.frame(s.as_ref(), t, feet, true);
            let got: Vec<f64> = fx
                .bursts(t)
                .iter()
                .flat_map(|b| {
                    [b.at.to_vec(), vec![b.at0, b.t, b.kind.share], b.color.to_vec(), vec![b.floor], b.edge.to_vec()]
                        .concat()
                })
                .chain(fx.lights(t).iter().flat_map(|l| [l.at.to_vec(), vec![l.range], l.color.to_vec()].concat()))
                .chain(fx.take_shakes())
                .collect();
            let want: Vec<f64> = f["got"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            assert_eq!(got.len(), want.len(), "t {t}: {got:?} vs {want:?}");
            assert!(got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-9), "t {t}: {got:?} vs {want:?}");
            assert_eq!(fx.take_arrived(), f["arrived"].as_bool().unwrap(), "t {t}");
            n += got.len();
        }
        assert!(n > 100);
    }
}
