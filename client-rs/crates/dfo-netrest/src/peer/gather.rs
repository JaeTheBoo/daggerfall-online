//! `src/net/peer/peerGather.js`, the receiver's law: the act a peer's pose names, the beat, the tool it holds, the
//! blow or throw a new pose begins, and where the act is heard. The sender (`createGatherPose`, which counts the ear's
//! beats through src/systems/gatherSounds.js `actBeats`) and the sound player (`PeerGatherSounds`) are not ported.

use serde_json::Value;

use super::util::{get, int_of, truthy};
use crate::js::jsmath::{cos, sin};

/// src/net/peer/peerGather.js `GATHER_POSE_ACTS`: the acts the pose names, by `ga - 1`.
pub const GATHER_POSE_ACTS: [&str; 11] =
    ["chop", "mine", "hand", "steady", "basket", "trace", "wind", "fly", "wait", "tug", "haul"];
/// src/net/peer/peerGather.js `GATHER_POSE_BEATS`: the beats the pose names, by `gb & 15`.
pub const GATHER_POSE_BEATS: [&str; 12] =
    ["blow", "clean", "bruise", "pluck", "find", "miss", "knife", "slice", "tear", "peel", "out", "stop"];
/// src/net/peer/peerGather.js `PEER_GATHER_CUE_MS`: the least time between two of one peer's beats.
pub const PEER_GATHER_CUE_MS: f64 = 75.0;
/// src/net/peer/peerGather.js `PEER_ACT_REACH_M`: how far before the body an act is heard.
pub const PEER_ACT_REACH_M: f64 = 1.0;
/// src/net/peer/peerGather.js `PEER_ACT_HIGH_M`: how high off its feet.
pub const PEER_ACT_HIGH_M: f64 = 0.8;
/// src/net/peer/peerGather.js `PEER_BLOW_DELAY_S`: a tool's blow lands this long after its beat - the swing (src/net/professionLaw.js
/// CHOP_ACT/MINE_ACT `swingS` 0.45) times the melee hit share (src/characters/weaponStates.js 2 / 5).
pub const PEER_BLOW_DELAY_S: f64 = 0.45 * (2.0 / 5.0);

/// A tool the act holds, as a weapon the bodies can hold (src/net/peer/peerGather.js `GATHER_POSE_TOOLS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GatherTool {
    /// The item group: always "Weapons".
    pub group: &'static str,
    /// The weapon's template.
    pub template_index: i32,
    /// Its material.
    pub material: i32,
}

/// src/net/peer/peerGather.js `GATHER_POSE_TOOLS`: the axe, the pick, the sickle and the knife, by act.
pub fn gather_pose_tool(act: &str) -> Option<GatherTool> {
    let t = |template_index| Some(GatherTool { group: "Weapons", template_index, material: 0 });
    match act {
        "chop" => t(128),
        "mine" => t(126),
        "steady" => t(114),
        "trace" => t(113),
        _ => None,
    }
}

/// src/net/peer/peerGather.js `GATHER_POSE_STRIKES`: the strike a tool's blow is drawn with.
pub fn gather_pose_strike(act: &str) -> Option<&'static str> {
    match act {
        "chop" => Some("StrikeDownRight"),
        "mine" => Some("StrikeDown"),
        _ => None,
    }
}

/// src/net/peer/peerGather.js `gatherActCode`: an act machine's state as the pose's `ga` (0 for none or a cancelled act). A
/// fishing act is named by its phase.
pub fn gather_act_code(st: Option<&Value>) -> i32 {
    if !truthy(st) || truthy(get(st, "cancelled")) {
        return 0;
    }
    let kind = get(st, "kind");
    let name = if kind.and_then(Value::as_str) == Some("fish") { get(st, "phase") } else { kind };
    name.and_then(Value::as_str).and_then(|n| GATHER_POSE_ACTS.iter().position(|a| *a == n)).map_or(0, |i| i as i32 + 1)
}

/// src/net/peer/peerGather.js `gatherActOf`: the act a drawn pose names, or None.
pub fn gather_act_of(shown: Option<&Value>) -> Option<&'static str> {
    usize::try_from(int_of(shown, "ga") - 1).ok().and_then(|i| GATHER_POSE_ACTS.get(i).copied())
}

/// src/net/peer/peerGather.js `gatherBeatOf`: the kind of the beat a `gb` names (`gb | 0` given), or None.
pub fn gather_beat_of(gb: i32) -> Option<&'static str> {
    if gb > 0 {
        GATHER_POSE_BEATS.get((gb & 15) as usize).copied()
    } else {
        None
    }
}

/// src/net/peer/peerGather.js `peerKneeling`: a herb by hand or sickle, the Basket's search, the knife at a body.
pub fn peer_kneeling(shown: Option<&Value>) -> bool {
    matches!(gather_act_of(shown), Some("hand" | "steady" | "basket" | "trace"))
}

/// src/net/peer/peerGather.js `peerGatherTool`: the tool a drawn pose holds for its act, or None.
pub fn peer_gather_tool(shown: Option<&Value>) -> Option<GatherTool> {
    gather_act_of(shown).and_then(gather_pose_tool)
}

/// A lane's record of a peer's act (src/net/peer/peerGather.js `peerGatherSwing`'s `seen`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GatherSeen {
    /// Seen once.
    pub init: bool,
    /// The act last seen.
    pub ga: i32,
    /// The beat last seen.
    pub gb: i32,
}

/// src/net/peer/peerGather.js `peerGatherSwing`: what this pose begins - "blow" (a new blow or clean beat), "throw" (the act
/// turned to the net's flight), or None - keeping the pose as seen. The first sight begins nothing.
pub fn peer_gather_swing(seen: &mut GatherSeen, shown: Option<&Value>) -> Option<&'static str> {
    let ga = int_of(shown, "ga");
    let gb = int_of(shown, "gb");
    if !seen.init {
        *seen = GatherSeen { init: true, ga, gb };
        return None;
    }
    let mut out = None;
    if gb > 0 && gb != seen.gb && matches!(gather_beat_of(gb), Some("blow" | "clean")) {
        out = Some("blow");
    }
    if out.is_none() && ga != seen.ga && ga == 8 {
        out = Some("throw"); // GATHER_POSE_ACTS[7] is "fly"
    }
    seen.ga = ga;
    if gb > 0 {
        seen.gb = gb;
    }
    out
}

/// src/net/peer/peerGather.js `peerActAt`: `reach` metres before the feet along the facing, `high` up.
pub fn peer_act_at(feet: [f64; 3], yaw: f64, reach: f64, high: f64) -> [f64; 3] {
    [feet[0] + sin(yaw) * reach, feet[1] + high, feet[2] + cos(yaw) * reach]
}
