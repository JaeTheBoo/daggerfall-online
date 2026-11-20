//! `src/net/peer/peerEffects.js`: the viewer's "Others' effects" choice, which every peer's kill effect and mount look
//! is drawn by. The kit lookup (`peerEffectWorn`) is the host's binding to the effect law and is not ported here.

use serde_json::Value;

use crate::js::jsmath::hypot3;

/// src/net/peer/peerEffects.js `KILL_FX_NEAR_M`: "near" shows peers' effects within this many metres of my eye.
pub const KILL_FX_NEAR_M: f64 = 20.0;

/// src/net/peer/peerEffects.js `killFxOthersOf`: a stored choice read - "near", "none", or "all" for anything else.
pub fn kill_fx_others_of(v: Option<&Value>) -> &'static str {
    match v.and_then(Value::as_str) {
        Some("near") => "near",
        Some("none") => "none",
        _ => "all",
    }
}

/// src/net/peer/peerEffects.js `othersEffectShown`: whether a peer's effect standing at `at` is shown by the choice `pref`
/// (`getPref('killFxOthers')`), my eye at `eye`. Near needs both places: one it cannot measure is not near.
pub fn others_effect_shown(pref: Option<&Value>, at: Option<[f64; 3]>, eye: Option<[f64; 3]>) -> bool {
    let mode = kill_fx_others_of(pref);
    if mode != "near" {
        return mode == "all";
    }
    match (eye, at) {
        (Some(e), Some(a)) => hypot3(a[0] - e[0], a[1] - e[1], a[2] - e[2]) <= KILL_FX_NEAR_M,
        _ => false,
    }
}
