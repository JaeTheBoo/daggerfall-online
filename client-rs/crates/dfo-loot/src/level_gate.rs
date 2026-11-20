//! The level gate (`src/systems/loot/lootLevelGate.js`): Rare and Legendary gear is rarer early on and more common as
//! a character grows. The roller's level is an argument here (`Option<f64>`, `None` rolls ungated); the JS's
//! registered level and its scope are the caller's state.

use serde_json::Value;

use crate::shared::js;

/// The Rare factor's shape.
#[derive(Clone, Copy, Debug)]
pub struct RareGate {
    pub floor: f64,
    pub hold_to: f64,
    pub full_at: f64,
}

/// The Legendary factor's shape.
#[derive(Clone, Copy, Debug)]
pub struct LegendaryGate {
    pub floor: f64,
    pub hold_to: f64,
    pub step: f64,
    pub full_at: f64,
}

pub const RARE_GATE: RareGate = RareGate { floor: 0.15, hold_to: 7.0, full_at: 12.0 };
pub const LEGENDARY_GATE: LegendaryGate = LegendaryGate { floor: 0.05, hold_to: 9.0, step: 0.25, full_at: 15.0 };
pub const DROUGHT_FROM: f64 = 10.0;

/// `Math.max(1, Math.floor(Number(level) || 1))`.
fn lv(level: f64) -> f64 {
    let n = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    n.floor().max(1.0)
}

/// `rareGate(level)`: the Rare threshold's factor at a level.
pub fn rare_gate(level: f64) -> f64 {
    let l = lv(level);
    let g = RARE_GATE;
    if l <= g.hold_to {
        return g.floor;
    }
    if l >= g.full_at {
        return 1.0;
    }
    g.floor + ((1.0 - g.floor) * (l - g.hold_to)) / (g.full_at - g.hold_to)
}

/// `legendaryGate(level)`: the Legendary threshold's factor at a level.
pub fn legendary_gate(level: f64) -> f64 {
    let l = lv(level);
    let g = LEGENDARY_GATE;
    if l <= g.hold_to {
        return g.floor;
    }
    if l >= g.full_at {
        return 1.0;
    }
    g.step + ((1.0 - g.step) * (l - g.hold_to - 1.0)) / (g.full_at - g.hold_to - 1.0)
}

/// `gateLevel(level)` over a JS value: a positive finite number (a number's string too), else `None`.
pub fn gate_level_value(level: Option<&Value>) -> Option<f64> {
    let v = match level {
        None | Some(Value::Null) => 0.0,
        Some(x) => js::to_number(Some(x)),
    };
    gate_level(v)
}

/// `gateLevel(level)` over a number.
pub fn gate_level(level: f64) -> Option<f64> {
    (level.is_finite() && level > 0.0).then_some(level)
}

/// `droughtHeld(level)`: whether the drought is held at this level (`None`: never held).
pub fn drought_held(level: Option<f64>) -> bool {
    level.and_then(gate_level).is_some_and(|l| lv(l) < DROUGHT_FROM)
}
