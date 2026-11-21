//! The Burning Court's leftovers (src/world/gate/gateArena.js): whether a location is the court (`isGateArena`) and the
//! classic block's side the court's frame is laid on (`GATE_BLOCK_SIDE`).
//!
//! The rest of gateArena.js is ported: the location and block records, the lines, the fade, the way in's step, the
//! floor the motor keeps a fighter on (`courtArena`'s clamp is `court_clamp`) and the landing are dfo-worldrules `made`;
//! the court's meshes, braziers and lights (courtLights, courtLightsNear, withCourtLights, COURT_FOG) are dfo-scene
//! `gate::arena`'s drawing.

use serde_json::Value;

use dfo_worldrules::made::GATE_ARENA_LOCATION_ID;

/// `GATE_BLOCK_SIDE`: a classic RDB block's side (m).
pub const GATE_BLOCK_SIDE: f64 = 51.2;

/// `isGateArena(loc)`: a made court - its `gate` a day (a safe integer) and its dungeon's header the court's id.
pub fn is_gate_arena(loc: &Value) -> bool {
    let day = loc.get("gate").and_then(Value::as_f64);
    let safe = day.is_some_and(|d| d.is_finite() && d.fract() == 0.0 && d.abs() <= 9_007_199_254_740_991.0);
    safe && loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64)
        == Some(f64::from(GATE_ARENA_LOCATION_ID))
}
