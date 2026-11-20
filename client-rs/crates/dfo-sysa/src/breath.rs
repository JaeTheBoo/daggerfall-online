//! `src/systems/breath.js`: holding one's breath under water (PlayerEntity.cs's breath loop). Kynareth's temple
//! lengthens it by rank; an Argonian sometimes keeps a breath.

use serde_json::Value;

/// `src/systems/races.js` RACES.Argonian.
pub const ARGONIAN: f64 = 8.0;

fn kynareth() -> &'static str {
    dfo_society::guilds::temple_of("Kynareth").map_or("", |g| g.name)
}

/// `deepBreath(memberships, duration)`: each Kynareth membership scales it by (10 + rank) / 10, truncated.
pub fn deep_breath(memberships: &Value, duration: f64) -> f64 {
    let mut d = duration;
    if let Some(o) = memberships.as_object() {
        for m in o.values() {
            if m.get("guild").and_then(Value::as_str) == Some(kynareth()) {
                d = ((10.0 + crate::js::to_number(m.get("rank"))) / 10.0 * d).trunc();
            }
        }
    }
    d
}

/// The step's tally between breaths.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BreathState {
    pub tally: f64,
}

/// The entity's fields the step reads and writes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Breather {
    pub current_breath: f64,
    pub race_id: f64,
}

/// `breathStep(entity, submerged, state, roll)`: true when the entity drowned. `water_breathing` is
/// `isWaterBreathing(entity)`; `full_breath()` the deep breath a dive starts with (deepBreath of the active
/// memberships and maxBreath); `roll()` 0 or 1.
pub fn breath_step(
    e: &mut Breather,
    submerged: bool,
    water_breathing: bool,
    state: &mut BreathState,
    full_breath: impl FnOnce() -> f64,
    roll: impl FnOnce() -> f64,
) -> bool {
    if submerged && !water_breathing {
        if e.current_breath == 0.0 || e.current_breath.is_nan() {
            e.current_breath = full_breath();
        }
        if state.tally > 18.0 {
            e.current_breath -= 1.0;
            if e.race_id == ARGONIAN && roll() == 1.0 {
                e.current_breath += 1.0;
            }
            state.tally = 0.0;
        } else {
            state.tally += 1.0;
        }
        if e.current_breath <= 0.0 {
            e.current_breath = 0.0;
            return true;
        }
    } else {
        e.current_breath = 0.0;
    }
    false
}
