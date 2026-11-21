//! The gatherer's half of the peers' gathering pose: src/net/peer/peerGather.js `createGatherPose` - the act the hand
//! is on as the pose's `ga`, the net's throw as `gm`, and the beats counted as `gb` (the session's count, run on across
//! acts: each of the act machine's beats that is the pose's, and a blow taken back).
//!
//! Ported elsewhere and used here: the ear's beats off an act's state (src/systems/gatherSounds.js actBeats, dfo-audio
//! `gather::act_beats`), the pose's acts and beats (dfo-netrest `peer::gather`), POSE_GATHER_THROW_MAX (dfo-wire).

use dfo_audio::gather::{act_beats, ActState, Prev};
use dfo_netrest::peer::gather::{GATHER_POSE_ACTS, GATHER_POSE_BEATS};
use dfo_wire::relay::limits::POSE_GATHER_THROW_MAX;

/// POSE_BEAT_OF: the ear's beats that are the pose's.
fn pose_beat_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "chop" | "pick" => "blow",
        "chopClean" | "pickGlint" => "clean",
        "bruise" => "bruise",
        "pluck" => "pluck",
        "find" => "find",
        "miss" => "miss",
        "knife" => "knife",
        "slice" => "slice",
        "tear" => "tear",
        "peel" => "peel",
        "netOut" => "out",
        _ => return None,
    })
}

/// `gatherActCode(st)`: an act machine's state as the pose's `ga` (0 for none, or an act cancelled).
pub fn gather_act_code(st: Option<&ActState>) -> u32 {
    let Some(st) = st.filter(|s| !s.cancelled) else { return 0 };
    let name = if st.kind == "fish" { &st.phase } else { &st.kind };
    GATHER_POSE_ACTS.iter().position(|a| a == name).map_or(0, |i| i as u32 + 1)
}

/// The pose's gathering fields (`fields(act)`): None where the pose carries no such field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PoseFields {
    pub ga: Option<u32>,
    pub gb: Option<u32>,
    pub gm: Option<i64>,
}

/// `createGatherPose()`.
#[derive(Clone, Debug, Default)]
pub struct GatherPose {
    heard: Option<u64>,
    prev: Prev,
    n: u32,
    gb: u32,
}

impl GatherPose {
    pub fn new() -> Self {
        Self::default()
    }

    fn count(&mut self, kind: &str) {
        self.n = (self.n % 255) + 1;
        let i = GATHER_POSE_BEATS.iter().position(|b| *b == kind).map_or(-1, |i| i as i64);
        self.gb = (i64::from(self.n) * 16 + i) as u32;
    }

    /// `frame(act)`: every frame of the gathering host - `act` the act machine playing (the host's id for it, and its
    /// state), or None.
    pub fn frame(&mut self, act: Option<(u64, Option<&ActState>)>) {
        let id = act.map(|a| a.0);
        if id != self.heard {
            self.heard = id;
            self.prev = Prev::default();
        }
        let Some((_, Some(st))) = act else { return };
        for b in act_beats(&mut self.prev, st, 0.0) {
            if let Some(kind) = pose_beat_of(b.name) {
                self.count(kind);
            }
        }
    }

    /// `stop()`: a blow taken back.
    pub fn stop(&mut self) {
        self.count("stop");
    }

    /// `fields(act)`: the fields for the act the hand is on (or None).
    pub fn fields(&self, st: Option<&ActState>) -> PoseFields {
        let mut out = PoseFields::default();
        let ga = gather_act_code(st);
        if ga != 0 {
            out.ga = Some(ga);
            if let Some(st) = st.filter(|s| s.kind == "fish" && s.phase != "wind" && s.throw_m > 0.0) {
                let m = dfo_js::round(st.throw_m).min(POSE_GATHER_THROW_MAX as f64).max(1.0);
                out.gm = Some(m as i64);
            }
        }
        if self.gb != 0 {
            out.gb = Some(self.gb);
        }
        out
    }
}
