//! What the gamepad and touch layers ask of the app. Both speak the desktop input language, as the JS layers do
//! (`src/ui/gamepadInput.js`, `src/ui/touch/touch.js`): a button or a finger becomes a key edge on the action's live
//! code, a stick or a drag becomes the host's look or attack, and a click becomes a pointer event at a point. The
//! app feeds these to the same handlers the keyboard and mouse reach.

/// A pointer event's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerPhase {
    Down,
    Up,
    Move,
}

/// A direction on the d-pad or the touch stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// One request to the app, in the order it is answered.
#[derive(Debug, Clone, PartialEq)]
pub enum InputRequest {
    /// A synthetic keydown for this code (`KeyW`, `JoystickButton0`, `Mouse1`).
    KeyDown(String),
    /// Its keyup.
    KeyUp(String),
    /// Characters a window reads as typed (the touch text entry).
    Text(String),
    /// The host's `look(dx, dy)` in its own units, screen-down positive.
    Look { dx: f64, dy: f64 },
    /// The host's `attack(dx, dy, held)`: the drag seam the mouse's swing uses. `repeat` marks a stroke after the
    /// first of a held trigger.
    Attack { dx: f64, dy: f64, held: bool, repeat: bool },
    /// The host's `tap(x, y)`: activation along the ray through the point; `lock_only` stops after the lock pick.
    Tap { x: f64, y: f64, lock_only: bool },
    /// A pointer event at window pixel `(x, y)`; `buttons` is the MouseEvent mask held.
    Pointer { phase: PointerPhase, x: f64, y: f64, button: u8, buttons: u8 },
    /// The pad's cursor: shown at a point, or hidden.
    Cursor(Option<(f64, f64)>),
    /// The pad is (or stops being) the live device: the look filter never smooths below 0.5 while it is.
    ControllerLook(bool),
    /// An action pressed by the host's own door rather than its key (a share, or an action on no key).
    PadAction(String),
    /// Press crossbar slot `n` (set * 8 + position).
    Crossbar(usize),
    /// The crossbar set shown as held: 0 for LB, 1 for RB, `None` for neither.
    CrossbarSet(Option<usize>),
    /// Turn a window's tab strip by one.
    CycleTab(i32),
    /// Jump the pad's cursor to the next control that way; the app answers the new point.
    FocusStep(Dir),
    /// Scroll the thing under `(x, y)` by whole wheel steps.
    Scroll { x: f64, y: f64, step: i32 },
    /// The quick act (wear, take off, light, use) on the item under `(x, y)`.
    QuickAct { x: f64, y: f64 },
    /// A short vibration, milliseconds.
    Haptic(u32),
    /// A touch hold button holds (or lets go of) its action, keyed or not (`setTouchHeld`): an action on no key, such as
    /// SignatureTechnique, is read from this.
    TouchHeld { action: String, down: bool },
    /// The touch attack button's lift: release the attack two frames on, unless a new press came in between.
    DeferredAttackRelease { seq: u32 },
}

/// The live bindings, as `src/systems/inputActions.js` answers them.
pub trait Bindings {
    /// `getBinding(b, action) ?? getBinding(b, action, false)`: the primary dict's code, then the secondary's.
    fn binding(&self, action: &str) -> Option<String>;
    /// `getBinding(b, action, false)`: the secondary dict's code alone (the pad's run toggle reads only this one).
    fn secondary_binding(&self, action: &str) -> Option<String>;
    /// `getAxisBinding`: the Unity axis name ("Axis1") an axis action reads.
    fn axis_binding(&self, axis_action: &str) -> Option<String>;
    /// `getAxisInversion`.
    fn axis_inverted(&self, _axis_action: &str) -> bool {
        false
    }
    /// `getJoystickUIBinding`: the pad code of LeftClick, RightClick, MiddleClick or Back.
    fn joystick_ui(&self, ui: &str) -> Option<String>;
    /// A share's action (DEFAULT_SHARES): pressed by the host's door, never its key.
    fn is_share(&self, _action: &str) -> bool {
        false
    }
}

/// `getCombo`: a combo code ("ShiftLeft+KeyW") as its two keys, the modifier first; a plain code alone.
pub fn codes_of(code: &str) -> Vec<String> {
    match code.split_once('+') {
        Some((m, k)) => vec![m.into(), k.into()],
        None => vec![code.into()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combo_is_its_two_keys() {
        assert_eq!(codes_of("ShiftLeft+KeyW"), ["ShiftLeft", "KeyW"]);
        assert_eq!(codes_of("Space"), ["Space"]);
    }
}
