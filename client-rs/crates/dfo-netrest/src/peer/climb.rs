//! `src/net/peer/peerClimb.js`: a peer on the wall as the wire tells it - its climb state, the way its body faces, the
//! cues a change of state sounds, and a move in flight rebuilt from its start. The sound player (`PeerClimbSounds`)
//! is audio and is not ported.

use serde_json::{json, Value};

use super::util::{finite, get, int_of, jnum, truthy};
use crate::js::jsmath::{cos, sin};

/// src/net/peer/peerClimb.js `PEER_CLIMB`: the wire's climb states (`cl`).
pub const HANG: i32 = 1;
/// The face of a wall.
pub const FACE: i32 = 2;
/// A move in flight.
pub const MOVE: i32 = 3;

/// src/player/climb/climbSounds.js `CLIMB_SOUND` volumes the peer cues read.
const GRAB: f64 = 0.6;
const CATCH_BASE: f64 = 0.5;
const LET_GO: f64 = 0.22;
const PULL: f64 = 0.55;
/// src/player/parkour.js PARKOUR_UP_GAP, PARKOUR_BODY_RADIUS + PARKOUR_HANG_GAP (src/player/climb/climbPose.js POSE.FACE_BACK), PARKOUR_HANG_DROP.
const UP_GAP: f64 = 0.04;
const FACE_BACK: f64 = 0.35 + UP_GAP;
const HANG_DROP: f64 = 1.8;
/// src/net/wire.js `CLIMB_MOVE_KINDS`: a move's kind by `ck - 1`.
pub const CLIMB_MOVE_KINDS: [&str; 8] = ["catch", "reach", "mantle", "vault", "lower", "corner", "leap", "wallrun"];

/// src/net/peer/peerClimb.js `PEER_CUE_MS`: the least time between one peer's climb cues.
pub const PEER_CUE_MS: f64 = 150.0;
/// src/net/peer/peerClimb.js `PEER_RHYTHM_MS`: the least time between its hands' and boots' sounds.
pub const PEER_RHYTHM_MS: f64 = 100.0;
/// src/net/peer/peerClimb.js `PEER_MOVE_DUR`: the time a move without its `cd` is taken to last (s).
pub const PEER_MOVE_DUR: f64 = 0.9;

/// src/net/peer/peerClimb.js `peerClimbing`: is this drawn pose on the climb.
pub fn peer_climbing(shown: Option<&Value>) -> bool {
    int_of(shown, "cl") > 0
}

/// src/net/peer/peerClimb.js `peerBodyYaw`: the climb's facing (`cw`) on the wall, the pose's own `yaw` otherwise (as the pose
/// holds it, any value).
pub fn peer_body_yaw(shown: Option<&Value>) -> Value {
    match finite(get(shown, "cw")) {
        Some(cw) if peer_climbing(shown) => jnum(cw),
        _ => get(shown, "yaw").cloned().unwrap_or(Value::Null),
    }
}

/// src/net/peer/peerClimb.js `peerMoving`: the move bit, never on the wall nor seated.
pub fn peer_moving(shown: Option<&Value>) -> bool {
    truthy(get(shown, "mv")) && !peer_climbing(shown) && !truthy(get(shown, "st"))
}

/// src/net/peer/peerClimb.js `peerClimbCues`: the `[sound, volume]` pairs a change of climb state sounds (0 off the wall).
pub fn peer_climb_cues(was: i32, now: i32) -> Vec<(&'static str, f64)> {
    if was == now {
        return vec![];
    }
    if was == 0 {
        return if now == HANG {
            vec![("catch", CATCH_BASE + 0.1)]
        } else {
            vec![("grab", GRAB * if now == FACE { 0.75 } else { 0.7 })]
        };
    }
    if now == 0 {
        return if was == MOVE { vec![] } else { vec![("step", LET_GO)] };
    }
    if now == MOVE {
        return vec![("pull", PULL * if was == HANG { 1.0 } else { 0.7 })];
    }
    if was == MOVE {
        return vec![("grab", GRAB * if now == HANG { 1.0 } else { 0.8 })];
    }
    vec![("grab", GRAB * 0.75)]
}

/// A move rebuilt from its start (src/net/peer/peerClimb.js `peerMove`'s record).
#[derive(Clone, Debug, PartialEq)]
pub struct PeerMove {
    /// The move's kind (a `CLIMB_MOVE_KINDS` name).
    pub kind: String,
    /// Where it began.
    pub from: [f64; 3],
    /// A mantle's or vault's top of the rise.
    pub up: Option<[f64; 3]>,
    /// Its end, where known.
    pub to: Option<[f64; 3]>,
    /// The rise's share of the time.
    pub split: f64,
    /// Always 0 for a peer's move.
    pub arc: f64,
    /// Its time (s), at least 0.05.
    pub dur: f64,
    /// Its progress, 0..1.
    pub t: f64,
    /// A hang's wall normal and lip.
    pub hang: Option<([f64; 3], f64)>,
    /// A wall run's wall normal.
    pub wall: Option<[f64; 3]>,
}

impl PeerMove {
    /// The record as the JS writes it.
    pub fn to_value(&self) -> Value {
        let v3 = |p: [f64; 3]| json!([jnum(p[0]), jnum(p[1]), jnum(p[2])]);
        json!({
            "kind": self.kind, "from": v3(self.from), "up": self.up.map(v3), "to": self.to.map(v3),
            "split": jnum(self.split), "arc": jnum(self.arc), "dur": jnum(self.dur), "exit": null, "t": jnum(self.t),
            "hang": self.hang.map(|(n, lip)| json!({ "normal": v3(n), "lipY": jnum(lip) })),
            "wall": self.wall.map(|n| json!({ "normal": v3(n) })),
        })
    }
}

/// src/net/peer/peerClimb.js `peerMove`: a move rebuilt from its start (`from`, facing `fwd`), its lip `rise` metres over it (a
/// hang's when unknown), and its time.
pub fn peer_move(kind: &str, from: [f64; 3], fwd: [f64; 3], rise: Option<f64>, dur: f64) -> PeerMove {
    let rise = rise.filter(|r| r.is_finite());
    let lip = from[1] + rise.unwrap_or(HANG_DROP);
    let normal = [-fwd[0], 0.0, -fwd[2]];
    let mut m = PeerMove {
        kind: kind.into(),
        from,
        up: None,
        to: None,
        split: 1.0,
        arc: 0.0,
        dur: dur.max(0.05),
        t: 0.0,
        hang: None,
        wall: None,
    };
    // `Math.max(0.05, NaN)` is NaN in the JS; Rust's max would drop it.
    if dur.is_nan() {
        m.dur = f64::NAN;
    }
    if kind == "mantle" || kind == "vault" {
        m.up = Some([from[0], lip + UP_GAP, from[2]]);
        m.to = Some([from[0] + fwd[0] * (FACE_BACK + 0.4), lip, from[2] + fwd[2] * (FACE_BACK + 0.4)]);
        m.split = if kind == "mantle" { 0.6 } else { 0.4 };
    } else if kind == "wallrun" && rise.is_none() {
        m.wall = Some(normal);
    } else {
        m.hang = Some((normal, lip));
        if kind == "lower" {
            m.to = Some([from[0], lip - 1.8, from[2]]);
        }
    }
    m
}

/// src/net/peer/peerClimb.js `PeerClimbTrack`: one body's climb, a move rebuilt once as it begins.
#[derive(Clone, Debug, Default)]
pub struct PeerClimbTrack {
    /// The move in flight, if any.
    pub mv: Option<PeerMove>,
    move_key: Option<String>,
    move_start: f64,
}

/// The JS's `${v ?? ''}` of a pose field.
fn tpl(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => crate::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(other) => other.to_string(),
    }
}

impl PeerClimbTrack {
    /// A body not on the wall.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/peer/peerClimb.js `input`: this frame's snapshot (None off the wall), as the JS's record. `floor_gap` is
    /// `floorGapAt(collider, feet)` (infinity with no collider).
    pub fn input(
        &mut self,
        shown: Option<&Value>,
        feet: Option<[f64; 3]>,
        yaw: f64,
        now: f64,
        floor_gap: f64,
    ) -> Option<Value> {
        let cl = int_of(shown, "cl");
        let feet = match feet {
            Some(f) if cl != 0 => f,
            _ => {
                self.mv = None;
                self.move_key = None;
                return None;
            }
        };
        let cw = finite(get(shown, "cw")).unwrap_or(yaw);
        let fwd = [sin(cw), 0.0, cos(cw)];
        let normal = json!([jnum(-fwd[0]), 0, jnum(-fwd[2])]);
        let v3 = |p: [f64; 3]| json!([jnum(p[0]), jnum(p[1]), jnum(p[2])]);
        let base = |mode: Value, normal: Value, lip: Value, mv: Value| {
            json!({ "feet": v3(feet), "yaw": jnum(yaw), "grip": 1, "floorGap": jnum(floor_gap), "flight": null,
                "mode": mode, "normal": normal, "lipY": lip, "move": mv })
        };
        if cl != MOVE {
            self.mv = None;
            self.move_key = None;
            return Some(if cl == HANG {
                base("hang".into(), normal, jnum(feet[1] + HANG_DROP), Value::Null)
            } else {
                base("climb".into(), normal, Value::Null, Value::Null)
            });
        }
        let ck = int_of(shown, "ck");
        let Some(kind) = usize::try_from(ck - 1).ok().and_then(|i| CLIMB_MOVE_KINDS.get(i)) else {
            return Some(base(Value::Null, Value::Null, Value::Null, Value::Null));
        };
        let key = format!("{kind}:{}:{}", tpl(get(shown, "cy")), tpl(get(shown, "cd")));
        if self.move_key.as_deref() != Some(&key) || self.mv.is_none() {
            self.move_key = Some(key);
            self.move_start = now;
            let rise = finite(get(shown, "cy")).map(|cy| cy / 100.0);
            let cd = get(shown, "cd");
            let dur = if truthy(cd) { super::util::num(cd) / 100.0 } else { PEER_MOVE_DUR };
            self.mv = Some(peer_move(kind, feet, fwd, rise, dur));
        }
        let start = self.move_start;
        let m = self.mv.as_mut()?;
        let t = (now - start) / 1000.0 / m.dur;
        // Math.min(1, Math.max(0, t)): NaN stays NaN
        m.t = if t.is_nan() { f64::NAN } else { t.clamp(0.0, 1.0) };
        let mv = m.to_value();
        Some(base(Value::Null, Value::Null, Value::Null, mv))
    }
}
