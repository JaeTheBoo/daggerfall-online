//! The activate gate: one frame of DFU's PlayerActivate press, release, click delay and pending cast. Ports
//! `src/systems/activateGate.js`; the caller hands in the clock (seconds).

use crate::js::JsMath;

/// The per-host frame state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ActivateGate {
    pub down: bool,
    pub cast_pending: bool,
    pub click_delay: f64,
    pub click_delay_start: f64,
    pub press_cast: bool,
}

/// One frame's input.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ActivateInput {
    pub down: bool,
    pub has_ready_spell: bool,
    pub touch_spell: bool,
    pub hud_blocked: bool,
    pub paused: bool,
    pub now: f64,
}

/// One frame's answer: cast the readied spell, run the activation ray, and whether the press this release ends cast
/// (`None` where the JS says nothing of it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActivateOut {
    pub cast: bool,
    pub activate: bool,
    pub press_cast: Option<bool>,
}

/// `createActivateGate`.
pub fn create_activate_gate() -> ActivateGate {
    ActivateGate::default()
}

/// `setClickDelay`: PlayerActivate.SetClickDelay, clamped to 0..1.
pub fn set_click_delay(gate: &mut ActivateGate, delay: f64, now: f64) {
    gate.click_delay = 0f64.js_max(delay).js_min(1.0);
    gate.click_delay_start = now;
}

/// `activateFrame`.
pub fn activate_frame(gate: &mut ActivateGate, i: ActivateInput) -> ActivateOut {
    let none = |cast| ActivateOut { cast, activate: false, press_cast: None };
    if i.paused {
        gate.down = false;
        set_click_delay(gate, 0.3, i.now);
        return none(false);
    }
    let started = i.down && !gate.down;
    let complete = !i.down && gate.down;
    gate.down = i.down;
    if gate.click_delay > 0.0 && i.now < gate.click_delay_start + gate.click_delay {
        if started {
            gate.press_cast = false;
        }
        return none(false);
    }
    gate.click_delay = 0.0;
    gate.click_delay_start = 0.0;
    let cast = started && i.has_ready_spell;
    if started {
        gate.press_cast = cast;
    }
    if i.hud_blocked {
        return none(cast);
    }
    if i.has_ready_spell && !i.touch_spell {
        gate.cast_pending = true;
        return none(cast);
    }
    if gate.cast_pending {
        gate.cast_pending = false;
        return none(cast);
    }
    ActivateOut { cast, activate: complete, press_cast: Some(complete && gate.press_cast) }
}
