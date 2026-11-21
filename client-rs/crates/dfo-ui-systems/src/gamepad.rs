//! The gamepad layer, ported from `src/systems/gamepad.js` (DFU InputManager's joystick law), `src/systems/padCursor.js`
//! (the cursor's feel) and the poller `src/ui/gamepadInput.js`. A pad reading becomes [`InputRequest`]s: buttons and
//! axis halves are keys under their Unity names, the movement stick raises the four move actions and an analog throw,
//! the camera stick is the look, the UI buttons are the mouse's, and while a window is up the movement stick drives a
//! cursor whose clicks land as pointer events.
//!
//! The Enhanced Plus layer is ported for the run toggle, the crossbar, the d-pad's tap and hold, the stale press across
//! a window's edge, the window buttons (tabs, focus steps, Options, quick act, scroll) and the swing strokes. Its loot
//! plaque, helm, card board, spyglass zoom, lock pick, hotbar arranging and prompt bar are not: those windows are not
//! in this client yet.

use std::collections::{BTreeMap, BTreeSet};

use crate::input::{Bindings, Dir, InputRequest, PointerPhase};

pub const AXIS_ACTIONS: [&str; 4] = ["MovementHorizontal", "MovementVertical", "CameraHorizontal", "CameraVertical"];
pub const JOYSTICK_UI_ACTIONS: [&str; 4] = ["LeftClick", "RightClick", "MiddleClick", "Back"];
pub const NUM_AXES: usize = 16;
pub const AXIS_KEY_BASE: i32 = 5000;
pub const DEFAULT_AXIS_BINDINGS: [(&str, &str); 4] = [
    ("Axis1", "MovementHorizontal"),
    ("Axis2", "MovementVertical"),
    ("Axis4", "CameraHorizontal"),
    ("Axis5", "CameraVertical"),
];
pub const DEFAULT_JOYSTICK_UI: [(&str, &str); 4] = [
    ("JoystickButton0", "LeftClick"),
    ("JoystickButton3", "RightClick"),
    ("JoystickButton2", "MiddleClick"),
    ("JoystickButton1", "Back"),
];
pub const UNITY_AXIS_DEAD: f64 = 0.19;
pub const CURSOR_SPEED: f64 = 900.0;
pub const LOOK_SENSITIVITY_FIELD: f64 = 2.0;
/// The swing's drag in the attack hook's pixels per second at a full stick.
pub const SWING_PX_PER_SEC: f64 = 800.0;
/// controllerCursorWidth / Height.
pub const CURSOR_SIZE: f64 = 32.0;
/// How long a d-pad direction is held before it is its hold action.
pub const DPAD_HOLD_S: f64 = 0.45;
/// The look stick's click turns the spyglass while it is up.
pub const GLASS_PAD_ZOOM: &str = "JoystickButton9";

/// `STANDARD_TO_UNITY_BUTTON`: the Gamepad API standard index to Unity's JoystickButtonN.
pub fn standard_to_unity_button(i: usize) -> Option<usize> {
    match i {
        0..=5 => Some(i),
        8 => Some(6),
        9 => Some(7),
        10 => Some(8),
        11 => Some(9),
        _ => None,
    }
}

/// `axisOfKey`: the axis number a synthetic key reads, 0 below the base or past the sixteen.
pub fn axis_of_key(key: i32) -> usize {
    if key < AXIS_KEY_BASE {
        return 0;
    }
    let n = ((key - AXIS_KEY_BASE) >> 1) as usize + 1;
    if n > NUM_AXES {
        0
    } else {
        n
    }
}

/// `axisKeyName`: "JoystickAxis3Button0", Button0 the positive half; "" for no axis.
pub fn axis_key_name(key: i32) -> String {
    match axis_of_key(key) {
        0 => String::new(),
        n => format!("JoystickAxis{n}Button{}", key % 2),
    }
}

/// `parseAxisKeyName`.
pub fn parse_axis_key_name(s: &str) -> Option<i32> {
    let rest = s.strip_prefix("JoystickAxis")?;
    let (n, half) = rest.split_once("Button")?;
    if n.is_empty() || n.len() > 2 || !n.bytes().all(|b| b.is_ascii_digit()) || (half != "0" && half != "1") {
        return None;
    }
    let n: i32 = n.parse().ok()?;
    if !(1..=NUM_AXES as i32).contains(&n) {
        return None;
    }
    Some(AXIS_KEY_BASE + (n - 1) * 2 + half.parse::<i32>().ok()?)
}

/// `axisNumber`: 1..16 of "AxisN", or 0.
pub fn axis_number(axis: &str) -> usize {
    let Some(n) = axis.strip_prefix("Axis") else { return 0 };
    if n.is_empty() || n.len() > 2 || !n.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    let n: usize = n.parse().unwrap_or(0);
    if (1..=NUM_AXES).contains(&n) {
        n
    } else {
        0
    }
}

/// `axisKeyDown` (GetAxisKey): the even key is `axis > 0`, the odd `axis < 0`.
pub fn axis_key_down(axes: &[f64], key: i32) -> bool {
    let n = axis_of_key(key);
    if n == 0 {
        return false;
    }
    let v = axes.get(n).copied().unwrap_or(0.0);
    if key % 2 == 0 {
        v > 0.0
    } else {
        v < 0.0
    }
}

/// The asset's dead zone: a clip, not a rescale.
pub fn unity_dead(v: f64) -> f64 {
    if v.abs() < UNITY_AXIS_DEAD {
        0.0
    } else {
        v
    }
}

/// One button of a pad reading.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PadButton {
    pub value: f64,
    pub pressed: bool,
}

/// A Gamepad-like reading: the standard mapping's axes and buttons.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PadSnapshot {
    pub id: String,
    /// "standard", or "" for an unknown layout.
    pub mapping: String,
    pub connected: bool,
    pub axes: Vec<f64>,
    pub buttons: Vec<PadButton>,
}

impl PadSnapshot {
    fn bv(&self, i: usize) -> f64 {
        self.buttons.get(i).map_or(0.0, |b| {
            if b.value.is_finite() && b.value != 0.0 {
                b.value
            } else if b.pressed {
                1.0
            } else {
                0.0
            }
        })
    }
}

/// `pickPad`: the first connected standard pad; a blank-mapping one only if no standard one is present.
pub fn pick_pad(list: &[PadSnapshot]) -> Option<&PadSnapshot> {
    let mut fallback = None;
    for p in list.iter().filter(|p| p.connected) {
        if p.mapping == "standard" {
            return Some(p);
        }
        if p.mapping.is_empty() && fallback.is_none() {
            fallback = Some(p);
        }
    }
    fallback
}

/// `unityAxes`: sixteen Unity axes (index 1..16, [0] unused), the sticks' Y up-positive, d-pad and triggers as axes.
pub fn unity_axes(pad: &PadSnapshot) -> [f64; NUM_AXES + 1] {
    let ax = |i: usize| pad.axes.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
    let mut out = [0.0; NUM_AXES + 1];
    out[1] = unity_dead(ax(0));
    out[2] = unity_dead(-ax(1));
    out[3] = unity_dead(pad.bv(6) - pad.bv(7));
    out[4] = unity_dead(ax(2));
    out[5] = unity_dead(-ax(3));
    out[6] = unity_dead(pad.bv(15) - pad.bv(14));
    out[7] = unity_dead(pad.bv(12) - pad.bv(13));
    out[9] = unity_dead(pad.bv(6));
    out[10] = unity_dead(pad.bv(7));
    out
}

/// `unityButtons`: the Unity button names down.
pub fn unity_buttons(pad: &PadSnapshot) -> BTreeSet<String> {
    pad.buttons
        .iter()
        .enumerate()
        .filter(|(_, b)| b.pressed)
        .filter_map(|(i, _)| standard_to_unity_button(i).map(|u| format!("JoystickButton{u}")))
        .collect()
}

/// The movement stick's frame: each axis +-dist and the move actions raised.
#[derive(Debug, Clone, PartialEq)]
pub struct Movement {
    pub x: f64,
    pub y: f64,
    pub actions: Vec<&'static str>,
    pub clears_autorun: bool,
}

/// The controller settings ([Controls] in the settings store).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControllerSettings {
    pub enabled: bool,
    pub deadzone: f64,
    pub threshold: f64,
    pub look_sensitivity: f64,
    pub cursor_sensitivity: f64,
}

impl Default for ControllerSettings {
    fn default() -> Self {
        ControllerSettings {
            enabled: true,
            deadzone: 0.1,
            threshold: 0.9,
            look_sensitivity: 1.0,
            cursor_sensitivity: 1.0,
        }
    }
}

/// `movementAxes` (FindInputAxisActions): `None` inside the radial dead zone; the diagonal is full on both axes.
pub fn movement_axes(
    mut h: f64,
    mut v: f64,
    deadzone: f64,
    threshold: f64,
    maximize: bool,
    invert_h: bool,
    invert_v: bool,
) -> Option<Movement> {
    if h == 0.0 && v == 0.0 {
        return None;
    }
    if invert_h {
        h = -h;
    }
    if invert_v {
        v = -v;
    }
    let jd = h.hypot(v);
    if jd <= deadzone {
        return None;
    }
    let mut dist = jd / threshold;
    if maximize || dist > 1.0 {
        dist = 1.0;
    }
    let mut actions = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    if h > 0.0 {
        actions.push("MoveRight");
        x = dist;
    } else if h < 0.0 {
        actions.push("MoveLeft");
        x = -dist;
    }
    if v > 0.0 {
        actions.push("MoveForwards");
        y = dist;
    } else if v < 0.0 {
        actions.push("MoveBackwards");
        y = -dist;
    }
    Some(Movement { x, y, actions, clears_autorun: v < 0.0 })
}

/// `cameraAxes`: the raw axes past the radial dead zone, each inverted by its own flag.
pub fn camera_axes(h: f64, v: f64, deadzone: f64, invert_h: bool, invert_v: bool) -> (f64, f64) {
    let (mut x, mut y) = if h.hypot(v) > deadzone { (h, v) } else { (0.0, 0.0) };
    if invert_h {
        x = -x;
    }
    if invert_v {
        y = -y;
    }
    (x, y)
}

/// `controllerLookDegrees`: a full stick at 1.0 turns 120 degrees a second.
pub fn controller_look_degrees(axis: f64, dt: f64, sensitivity: f64) -> f64 {
    axis * LOOK_SENSITIVITY_FIELD * sensitivity * 60.0 * dt
}

/// `controllerSmoothing`: a controller never smooths below 0.5.
pub fn controller_smoothing(smoothing: f64) -> f64 {
    if smoothing < 0.5 {
        0.5
    } else {
        smoothing
    }
}

/// `cursorStep`: screen px, y up as Unity's.
pub fn cursor_step(h: f64, v: f64, dt: f64, sensitivity: f64) -> (f64, f64) {
    (sensitivity * CURSOR_SPEED * h * dt, sensitivity * CURSOR_SPEED * v * dt)
}

/// `uiScrollMovement` (GetUIScrollMovement).
pub fn ui_scroll_movement(mut h: f64, mut v: f64, deadzone: f64, invert_h: bool, invert_v: bool) -> f64 {
    if invert_h {
        h = -h;
    }
    if invert_v {
        v = -v;
    }
    if h.hypot(v) <= deadzone {
        0.0
    } else {
        h - v
    }
}

// The pad cursor's feel (src/systems/padCursor.js PAD_CURSOR).
pub const CURSOR_CURVE: f64 = 1.7;
pub const CURSOR_RAMP_S: f64 = 0.1;
pub const CURSOR_BOOST: f64 = 1.6;
pub const CURSOR_BOOST_AFTER_S: f64 = 0.45;
pub const CURSOR_BOOST_RAMP_S: f64 = 0.3;
pub const CURSOR_FULL_LEAN: f64 = 0.95;
pub const CURSOR_FRICTION: f64 = 0.4;
pub const CURSOR_PULL: f64 = 10.0;
pub const CURSOR_PULL_RADIUS: f64 = 28.0;
pub const CURSOR_PULL_MAX_STICK: f64 = 0.5;

/// The cursor's carried velocity (screen px/s, y down) and its time at a full lean.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PadCursorState {
    pub vx: f64,
    pub vy: f64,
    pub full: f64,
}

/// `curvedThrow`.
pub fn curved_throw(mag: f64, deadzone: f64) -> f64 {
    if mag <= deadzone || mag.is_nan() {
        return 0.0;
    }
    let m = ((mag - deadzone) / (1.0 - deadzone).max(1e-6)).min(1.0);
    m.powf(CURSOR_CURVE)
}

/// A control to pull the cursor toward: its centre, and whether the cursor is inside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PullTarget {
    pub x: f64,
    pub y: f64,
    pub inside: bool,
}

/// `stepPadCursor`: one frame of the assisted cursor; `(h, v)` the stick with +v up. Answers `(dx, dy)`, y down.
#[allow(clippy::too_many_arguments)]
pub fn step_pad_cursor(
    st: &mut PadCursorState,
    h: f64,
    v: f64,
    dt: f64,
    deadzone: f64,
    speed: f64,
    over: bool,
    target: Option<PullTarget>,
    at: (f64, f64),
) -> (f64, f64) {
    let mag = h.hypot(v);
    let k = curved_throw(mag, deadzone);
    let raw = if mag > deadzone { ((mag - deadzone) / (1.0 - deadzone).max(1e-6)).min(1.0) } else { 0.0 };
    st.full = if raw >= CURSOR_FULL_LEAN { st.full + dt } else { 0.0 };
    let boost = 1.0 + (CURSOR_BOOST - 1.0) * ((st.full - CURSOR_BOOST_AFTER_S) / CURSOR_BOOST_RAMP_S).clamp(0.0, 1.0);
    let (mut tx, mut ty) = (0.0, 0.0);
    if k > 0.0 {
        let s = speed * k * boost * if over && boost == 1.0 { CURSOR_FRICTION } else { 1.0 };
        tx = h / mag * s;
        ty = -v / mag * s;
    }
    if k == 0.0 {
        st.vx = 0.0;
        st.vy = 0.0;
    } else {
        let a = (dt / CURSOR_RAMP_S).min(1.0);
        st.vx += (tx - st.vx) * a;
        st.vy += (ty - st.vy) * a;
    }
    let (mut dx, mut dy) = (st.vx * dt, st.vy * dt);
    if let Some(t) = target {
        if raw < CURSOR_PULL_MAX_STICK {
            let pull = (CURSOR_PULL * dt).min(1.0) * (1.0 - raw / CURSOR_PULL_MAX_STICK);
            dx += (t.x - at.0) * pull;
            dy += (t.y - at.1) * pull;
        }
    }
    (dx, dy)
}

/// `linearPadCursorStep`: DFU's own step, y down.
pub fn linear_pad_cursor_step(h: f64, v: f64, dt: f64, sensitivity: f64) -> (f64, f64) {
    let (dx, dy) = cursor_step(h, v, dt, sensitivity);
    (dx, -dy)
}

/// `pullTargetAmong`: the rect `[x, y, w, h]` the point is inside, or the nearest within `radius`.
pub fn pull_target_among(rects: &[[f64; 4]], x: f64, y: f64, radius: f64) -> Option<PullTarget> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for &[rx, ry, rw, rh] in rects {
        if rw <= 0.0 || rh <= 0.0 || rw.is_nan() || rh.is_nan() {
            continue;
        }
        let ex = (rx - x).max(0.0).max(x - (rx + rw));
        let ey = (ry - y).max(0.0).max(y - (ry + rh));
        let d = ex.hypot(ey);
        if d > radius || d >= best_d {
            continue;
        }
        best_d = d;
        best = Some(PullTarget { x: rx + rw / 2.0, y: ry + rh / 2.0, inside: d == 0.0 });
    }
    best
}

// The Plus layer's tables (src/ui/plus/plusPad.js).
/// `CROSSBAR_POS`: pad code to its position in a set of eight.
pub const CROSSBAR_POS: [(&str, usize); 8] = [
    ("JoystickAxis7Button0", 0),
    ("JoystickAxis7Button1", 1),
    ("JoystickAxis6Button1", 2),
    ("JoystickAxis6Button0", 3),
    ("JoystickButton3", 4),
    ("JoystickButton1", 5),
    ("JoystickButton0", 6),
    ("JoystickButton2", 7),
];
pub const CROSSBAR_SET: usize = 8;
pub const CROSSBAR_HOLD: [&str; 2] = ["JoystickButton4", "JoystickButton5"];
/// `NEXT_MODE`: no registry action; it presses the key of the mode after the current one.
pub const NEXT_MODE: &str = "NextMode";
/// The pad codes of the four directions: up, down, left, right.
pub const DPAD_CODES: [(Dir, &str); 4] = [
    (Dir::Up, "JoystickAxis7Button0"),
    (Dir::Down, "JoystickAxis7Button1"),
    (Dir::Left, "JoystickAxis6Button1"),
    (Dir::Right, "JoystickAxis6Button0"),
];
const DPAD_DOWN: &str = "JoystickAxis7Button1";
/// The pad codes that are the world's and stand down while a window is up under Plus.
pub const MENU_BUTTONS: [&str; 14] = [
    "JoystickButton0",
    "JoystickButton1",
    "JoystickButton2",
    "JoystickButton3",
    "JoystickButton4",
    "JoystickButton5",
    "JoystickButton8",
    "JoystickButton9",
    "JoystickAxis9Button0",
    "JoystickAxis10Button0",
    "JoystickAxis7Button0",
    "JoystickAxis7Button1",
    "JoystickAxis6Button0",
    "JoystickAxis6Button1",
];

/// `crossbarSlot`: set * 8 + the code's position, or `None` for a code off the crossbar.
pub fn crossbar_slot(set: usize, code: &str) -> Option<usize> {
    CROSSBAR_POS.iter().find(|(c, _)| *c == code).map(|(_, p)| set * CROSSBAR_SET + p)
}

/// `scaleStick`: the vector scaled by `k`, its length held to 1.
pub fn scale_stick(x: f64, y: f64, k: f64) -> (f64, f64) {
    if k == 1.0 {
        return (x, y);
    }
    let (mut sx, mut sy) = (x * k, y * k);
    let m = sx.hypot(sy);
    if m > 1.0 {
        sx /= m;
        sy /= m;
    }
    (sx, sy)
}

/// One d-pad direction's tap and hold actions (`plusDpadMap`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DpadAct {
    pub tap: Option<String>,
    pub hold: Option<String>,
}

/// `PLUS_DPAD_DEFAULTS` keyed by pad code (`plusDpadByCode` with nothing stored).
pub fn default_dpad() -> Vec<(String, DpadAct)> {
    let d = |t: &str, h: &str| DpadAct { tap: Some(t.into()), hold: Some(h.into()) };
    vec![
        ("JoystickAxis7Button0".into(), d("SwitchHand", NEXT_MODE)),
        ("JoystickAxis7Button1".into(), d("AutoMap", "TravelMap")),
        ("JoystickAxis6Button1".into(), d("LogBook", "Transport")),
        ("JoystickAxis6Button0".into(), d("Rest", "RecastSpell")),
    ]
}

/// What the app tells the layer each frame.
#[derive(Debug, Clone, PartialEq)]
pub struct PadFrame {
    pub settings: ControllerSettings,
    /// The Enhanced Plus controller layer is on.
    pub plus: bool,
    /// A window is up (the host's overlay; under Plus also its pause and any enhanced window).
    pub overlay: bool,
    /// The mouse is freed in the world (FreeMouse).
    pub cursor_active: bool,
    /// The canvas rect `[left, top, width, height]` in window px.
    pub canvas: [f64; 4],
    /// The host's `lookScale()`: radians per look unit.
    pub look_scale: f64,
    /// The bindings window is waiting for a button.
    pub capturing: bool,
    /// The attack is a held aim (a helm with guns).
    pub aim_hold: bool,
    /// Gesture swing mode without bow drawback: under Plus each stroke is a one-frame press.
    pub gesture_swing: bool,
    /// Plus: the run button toggles a latch.
    pub toggle_run: bool,
    /// Plus: the hotbar's crossbar is in force.
    pub crossbar: bool,
    /// Plus: the player's d-pad by pad code.
    pub dpad: Vec<(String, DpadAct)>,
    /// Plus: the left and right stick multipliers.
    pub stick_sens: (f64, f64),
    /// Plus: the registry action of the interaction mode after the current one, for NextMode.
    pub next_mode_action: Option<String>,
    /// The assisted cursor feel is on (padCursorAssist).
    pub cursor_assist: bool,
    /// Controls near the cursor (window px rects) the assisted cursor pulls toward.
    pub pull_targets: Vec<[f64; 4]>,
    /// Plus: the cursor stands on a control (the linear cursor's friction).
    pub over_control: bool,
}

impl Default for PadFrame {
    fn default() -> Self {
        PadFrame {
            settings: ControllerSettings::default(),
            plus: false,
            overlay: false,
            cursor_active: false,
            canvas: [0.0, 0.0, 0.0, 0.0],
            look_scale: 0.0022,
            capturing: false,
            aim_hold: false,
            gesture_swing: true,
            toggle_run: true,
            crossbar: false,
            dpad: default_dpad(),
            stick_sens: (1.0, 1.0),
            next_mode_action: None,
            cursor_assist: true,
            pull_targets: Vec::new(),
            over_control: false,
        }
    }
}

const MOUSE_CODE_OF_UI: [(&str, &str); 3] =
    [("LeftClick", "Mouse0"), ("RightClick", "Mouse1"), ("MiddleClick", "Mouse2")];
const DOM_BUTTON_OF_UI: [(&str, u8); 3] = [("LeftClick", 0), ("MiddleClick", 1), ("RightClick", 2)];
const SWING_REPEAT: f64 = 0.4;
const STROKE_PX: f64 = 60.0;

#[derive(Debug, Clone, Copy, Default)]
struct HoldClock {
    t: f64,
    fired: bool,
}

/// The poller's state between frames (`attachGamepad`'s closure).
#[derive(Debug, Default)]
pub struct GamepadMapper {
    held: BTreeSet<String>,
    analog: Option<(f64, f64)>,
    using_controller: bool,
    mouse_moved: bool,
    keyboard_used: bool,
    hands_off: bool,
    swinging: bool,
    last_mouse: Option<(f64, f64)>,
    cursor: Option<(f64, f64)>,
    cursor_shown: bool,
    feel: PadCursorState,
    captured_held: BTreeSet<String>,
    cursor_held: BTreeMap<&'static str, bool>,
    btn_prev: BTreeSet<String>,
    stick_prev: bool,
    // Plus
    run_latch: bool,
    run_prev: bool,
    run_idle: f64,
    lb_prev: bool,
    rb_prev: bool,
    set_order: usize,
    stale: BTreeSet<String>,
    last_overlay: bool,
    last_freed: bool,
    xb_set: Option<usize>,
    xb_held: BTreeSet<String>,
    xb_prev: BTreeSet<String>,
    menu_prev: BTreeSet<String>,
    dh: BTreeMap<String, HoldClock>,
    pad_map: Option<String>,
    pad_map_code: Option<String>,
    pad_map_seen: bool,
    pad_map_age: f64,
    scroll: f64,
    swing_t: f64,
    swing_alt: bool,
    pulsed: bool,
    /// The last ControllerLook said, so a change from any path (a focus step included) is said once.
    look_sent: Option<bool>,
}

impl GamepadMapper {
    pub fn new() -> GamepadMapper {
        GamepadMapper { hands_off: false, xb_set: None, ..GamepadMapper::default() }
    }

    /// The movement stick's throw for the host's MoveAxes, while it is past the dead zone.
    pub fn axes(&self) -> Option<(f64, f64)> {
        self.analog
    }

    pub fn using_controller(&self) -> bool {
        self.using_controller
    }

    pub fn cursor(&self) -> Option<(f64, f64)> {
        self.cursor
    }

    /// The codes this layer holds down.
    pub fn held(&self) -> &BTreeSet<String> {
        &self.held
    }

    /// A real mouse moved (not the pad's own events): the mouse is the live device again.
    pub fn mouse_moved(&mut self, x: f64, y: f64, moved: bool) {
        if moved {
            self.mouse_moved = true;
        }
        self.last_mouse = Some((x, y));
    }

    /// A real key was pressed: the keyboard takes the hands back.
    pub fn key_typed(&mut self) {
        self.keyboard_used = true;
    }

    /// Jump the cursor to the point the app found for a [`InputRequest::FocusStep`].
    pub fn focus_moved(&mut self, x: f64, y: f64, out: &mut Vec<InputRequest>) {
        if self.cursor.is_some() {
            self.cursor = Some((x, y));
            self.using_controller = true;
            self.pointer_at(PointerPhase::Move, 0, out);
            self.show_cursor(true, out);
        }
    }

    fn held_mask(&self) -> u8 {
        let h = |k| self.cursor_held.get(k).copied().unwrap_or(false);
        (h("LeftClick") as u8) | ((h("RightClick") as u8) << 1) | ((h("MiddleClick") as u8) << 2)
    }

    fn pointer_at(&self, phase: PointerPhase, button: u8, out: &mut Vec<InputRequest>) {
        let Some((x, y)) = self.cursor else { return };
        let buttons = match phase {
            PointerPhase::Up => 0,
            PointerPhase::Move => self.held_mask(),
            PointerPhase::Down => match button {
                0 => 1,
                2 => 2,
                _ => 4,
            },
        };
        out.push(InputRequest::Pointer { phase, x, y, button, buttons });
    }

    fn show_cursor(&mut self, on: bool, out: &mut Vec<InputRequest>) {
        let want = if on { self.cursor } else { None };
        if on || self.cursor_shown {
            out.push(InputRequest::Cursor(want));
        }
        self.cursor_shown = on;
    }

    fn cursor_release(&mut self, out: &mut Vec<InputRequest>) {
        for (ui, button) in DOM_BUTTON_OF_UI {
            if self.cursor_held.get(ui).copied().unwrap_or(false) {
                self.cursor_held.insert(ui, false);
                self.pointer_at(PointerPhase::Up, button, out);
            }
        }
    }

    fn press(&mut self, code: &str, out: &mut Vec<InputRequest>) {
        if self.held.insert(code.into()) {
            out.push(InputRequest::KeyDown(code.into()));
        }
    }

    /// Lets go of every code not in `keep`.
    fn release_all(&mut self, keep: Option<&BTreeSet<String>>, out: &mut Vec<InputRequest>) {
        let gone: Vec<String> = self.held.iter().filter(|c| keep.is_none_or(|k| !k.contains(*c))).cloned().collect();
        for c in gone {
            self.held.remove(&c);
            out.push(InputRequest::KeyUp(c));
        }
    }

    /// The page lost focus: let go of everything; the next frame presses what is still down.
    pub fn focus_lost(&mut self, out: &mut Vec<InputRequest>) {
        self.release_all(None, out);
    }

    /// The pad went, the setting turned off, or the layer is disposed.
    pub fn dispose(&mut self, out: &mut Vec<InputRequest>) {
        self.captured_held.clear();
        if self.xb_set.take().is_some() {
            out.push(InputRequest::CrossbarSet(None));
        }
        self.cursor_release(out);
        self.show_cursor(false, out);
        self.release_all(None, out);
        if self.using_controller {
            self.using_controller = false;
            self.look_sent = Some(false);
            out.push(InputRequest::ControllerLook(false));
        }
    }

    /// One frame. `pad` is the picked pad ([`pick_pad`]) or `None`.
    pub fn tick(
        &mut self,
        dt: f64,
        pad: Option<&PadSnapshot>,
        f: &PadFrame,
        b: &dyn Bindings,
        out: &mut Vec<InputRequest>,
    ) {
        let s = f.settings;
        let pad = pad.filter(|_| s.enabled);
        let Some(pad) = pad else {
            self.analog = None;
            if self.swinging {
                self.swinging = false;
                out.push(InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false });
            }
            if self.using_controller {
                self.using_controller = false;
                out.push(InputRequest::ControllerLook(false));
            }
            self.captured_held.clear();
            self.cursor_release(out);
            self.show_cursor(false, out);
            self.run_latch = false;
            self.xb_held.clear();
            self.xb_prev.clear();
            self.menu_prev.clear();
            for st in self.dh.values_mut() {
                st.t = -1.0;
            }
            if self.xb_set.take().is_some() {
                out.push(InputRequest::CrossbarSet(None));
            }
            self.release_all(None, out);
            self.mouse_moved = false;
            self.keyboard_used = false;
            return;
        };
        let plus = f.plus;
        let axes = unity_axes(pad);
        let buttons = unity_buttons(pad);
        let pad_down_in = |code: &str| {
            buttons.contains(code)
                || (code.starts_with("JoystickAxis") && axis_key_down(&axes, parse_axis_key_name(code).unwrap_or(-1)))
        };
        self.captured_held.retain(|c| pad_down_in(c));
        let mut wanted: BTreeSet<String> = buttons.clone();
        let mut down_all = buttons.clone();
        for key in AXIS_KEY_BASE..AXIS_KEY_BASE + NUM_AXES as i32 * 2 {
            if axis_key_down(&axes, key) {
                wanted.insert(axis_key_name(key));
                down_all.insert(axis_key_name(key));
            }
        }
        let axis_of = |a: &str| b.axis_binding(a).map_or(0, |n| axis_number(&n));
        let (mh, mvn) = (axis_of("MovementHorizontal"), axis_of("MovementVertical"));
        let mut moved = false;
        let overlay = f.overlay;
        let freed = !overlay && self.using_controller && f.cursor_active;
        let pointer_mode = overlay || freed;
        if plus {
            if overlay != self.last_overlay || freed != self.last_freed {
                self.last_overlay = overlay;
                self.last_freed = freed;
                self.stale = down_all.clone();
            } else {
                self.stale.retain(|c| down_all.contains(c));
            }
            for c in &self.stale {
                wanted.remove(c);
            }
        }
        let stale = self.stale.clone();
        let captured = self.captured_held.clone();
        let pad_down = |code: &str| pad_down_in(code) && !captured.contains(code) && !(plus && stale.contains(code));
        if mh != 0 && mvn != 0 && !pointer_mode {
            let (mut lh, mut lv) = (axes[mh], axes[mvn]);
            if plus && lh.hypot(lv) > s.deadzone {
                (lh, lv) = scale_stick(lh, lv, f.stick_sens.0);
            }
            let inv = |a| b.axis_inverted(a);
            match movement_axes(
                lh,
                lv,
                s.deadzone,
                s.threshold,
                false,
                inv("MovementHorizontal"),
                inv("MovementVertical"),
            ) {
                Some(m) => {
                    for a in &m.actions {
                        if let Some(c) = b.binding(a) {
                            wanted.insert(c);
                        }
                    }
                    self.analog = Some((m.x, m.y));
                    moved = true;
                }
                None => self.analog = None,
            }
        } else {
            self.analog = None;
        }
        let (ch, cv) = (axis_of("CameraHorizontal"), axis_of("CameraVertical"));
        let mut look = (0.0, 0.0);
        if ch != 0 && cv != 0 {
            look = camera_axes(
                axes[ch],
                axes[cv],
                s.deadzone,
                b.axis_inverted("CameraHorizontal"),
                b.axis_inverted("CameraVertical"),
            );
            if look.0 != 0.0 || look.1 != 0.0 {
                moved = true;
            }
        }
        if mh != 0 && mvn != 0 && axes[mh].hypot(axes[mvn]) > s.deadzone {
            moved = true;
        }
        let mut pad_edge = buttons.iter().any(|c| !self.btn_prev.contains(c));
        if moved && !self.stick_prev {
            pad_edge = true;
        }
        self.btn_prev = buttons.clone();
        self.stick_prev = moved;
        let was_using = self.using_controller;
        if self.mouse_moved || self.keyboard_used {
            self.using_controller = false;
            self.hands_off = true;
        } else if pad_edge || (self.using_controller && (moved || !buttons.is_empty())) {
            self.using_controller = true;
            self.hands_off = false;
        }
        let [cl, ct, cw, chh] = f.canvas;
        if self.using_controller && (!was_using || self.cursor.is_none()) {
            self.cursor =
                Some(self.last_mouse.unwrap_or(if cw > 0.0 { (cl + cw / 2.0, ct + chh / 2.0) } else { (0.0, 0.0) }));
        }
        if let (Some(c), true) = (self.cursor.as_mut(), cw > 0.0) {
            c.0 = c.0.max(cl).min(cl + cw);
            c.1 = c.1.max(ct).min(ct + chh);
        }
        self.mouse_moved = false;
        self.keyboard_used = false;
        if self.look_sent != Some(self.using_controller) {
            self.look_sent = Some(self.using_controller);
            out.push(InputRequest::ControllerLook(self.using_controller));
        }
        let swallowed = if plus {
            self.plus_frame(f, b, &mut wanted, dt, &pad_down, &buttons, &axes, out)
        } else {
            BTreeSet::new()
        };
        let binding = f.capturing;
        if binding {
            for code in &wanted {
                if pad_down_in(code) {
                    self.captured_held.insert(code.clone());
                }
            }
        }
        let ui_down = |code: &str| !binding && pad_down(code) && !swallowed.contains(code);
        for (ui, mouse) in MOUSE_CODE_OF_UI {
            if let Some(code) = b.joystick_ui(ui) {
                if ui_down(&code) && !pointer_mode {
                    wanted.insert(mouse.into());
                }
            }
        }
        if let Some(back) = b.joystick_ui("Back") {
            if ui_down(&back) && overlay {
                wanted.remove(&back);
                if let Some(c) = b.binding("Escape") {
                    wanted.insert(c);
                }
            }
        }
        if pointer_mode && !binding {
            for (ui, _) in DOM_BUTTON_OF_UI {
                if let Some(c) = b.joystick_ui(ui) {
                    wanted.remove(&c);
                }
            }
        }
        for code in &wanted {
            self.press(code, out);
        }
        self.release_all(Some(&wanted), out);
        if pointer_mode && self.using_controller && self.cursor.is_some() {
            let (mut h, mut v) = (if mh != 0 { axes[mh] } else { 0.0 }, if mvn != 0 { axes[mvn] } else { 0.0 });
            if b.axis_inverted("MovementHorizontal") {
                h = -h;
            }
            if b.axis_inverted("MovementVertical") {
                v = -v;
            }
            let sens = s.cursor_sensitivity * if plus { f.stick_sens.0 } else { 1.0 };
            let at = self.cursor.unwrap_or_default();
            let step = if f.cursor_assist {
                let target = pull_target_among(&f.pull_targets, at.0, at.1, CURSOR_PULL_RADIUS);
                let inside = target.is_some_and(|t| t.inside);
                let st = step_pad_cursor(&mut self.feel, h, v, dt, s.deadzone, sens * CURSOR_SPEED, inside, target, at);
                (st.0.abs() >= 0.05 || st.1.abs() >= 0.05).then_some(st)
            } else if h.hypot(v) > s.deadzone {
                let mut st = linear_pad_cursor_step(h, v, dt, sens);
                if plus && f.over_control {
                    st.0 *= 0.55;
                    st.1 *= 0.55;
                }
                Some(st)
            } else {
                None
            };
            if let Some((dx, dy)) = step {
                let (w, hh) = if cw > 0.0 { (cw, chh) } else { (f64::INFINITY, f64::INFINITY) };
                self.cursor = Some(((at.0 + dx).max(cl).min(cl + w), (at.1 + dy).max(ct).min(ct + hh)));
                self.pointer_at(PointerPhase::Move, 0, out);
            }
            for (ui, button) in DOM_BUTTON_OF_UI {
                let down = b.joystick_ui(ui).is_some_and(|c| ui_down(&c));
                let was = self.cursor_held.get(ui).copied().unwrap_or(false);
                if down && !was {
                    self.cursor_held.insert(ui, true);
                    self.pointer_at(PointerPhase::Down, button, out);
                } else if !down && was {
                    self.cursor_held.insert(ui, false);
                    self.pointer_at(PointerPhase::Up, button, out);
                }
            }
            self.show_cursor(true, out);
        } else {
            self.cursor_release(out);
            self.show_cursor(false, out);
        }
        let swing_now = b.joystick_ui("RightClick").is_some_and(|c| ui_down(&c)) && !pointer_mode;
        if plus {
            let left = (if mh != 0 { axes[mh] } else { 0.0 }, if mvn != 0 { axes[mvn] } else { 0.0 });
            self.plus_swing(swing_now, left, dt, f, out);
        } else if swing_now && !self.swinging {
            self.swinging = true;
            out.push(InputRequest::Attack { dx: 0.0, dy: 0.0, held: true, repeat: false });
        } else if !swing_now && self.swinging {
            self.swinging = false;
            out.push(InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false });
        }
        if (look.0 != 0.0 || look.1 != 0.0) && !pointer_mode {
            let to_units = |deg: f64| deg.to_radians() / f.look_scale;
            let sens = s.look_sensitivity * if plus { f.stick_sens.1 } else { 1.0 };
            let dx = to_units(controller_look_degrees(look.0, dt, sens));
            let dy = to_units(controller_look_degrees(look.1, dt, sens));
            if self.swinging && !plus && !f.aim_hold {
                out.push(InputRequest::Attack {
                    dx: look.0 * SWING_PX_PER_SEC * dt,
                    dy: -look.1 * SWING_PX_PER_SEC * dt,
                    held: true,
                    repeat: false,
                });
            } else {
                out.push(InputRequest::Look { dx, dy: -dy });
            }
        }
    }

    /// `plusSwing`: under Plus RT draws short strokes along the left stick's lean (or alternating slashes at rest),
    /// again every 0.4 s while held; the right stick keeps looking.
    fn plus_swing(&mut self, down: bool, left: (f64, f64), dt: f64, f: &PadFrame, out: &mut Vec<InputRequest>) {
        let gesture = f.gesture_swing && !f.aim_hold;
        let up = InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false };
        if self.pulsed {
            self.pulsed = false;
            out.push(up.clone());
        }
        if !down {
            if self.swinging {
                self.swinging = false;
                if !gesture {
                    out.push(up);
                }
            }
            self.swing_t = 0.0;
            return;
        }
        let first = !self.swinging;
        self.swinging = true;
        self.swing_t -= dt;
        if !first && self.swing_t > 0.0 {
            return;
        }
        self.swing_t = SWING_REPEAT;
        let (dx, dy) = if left.0.hypot(left.1) > 0.5 {
            let m = left.0.hypot(left.1);
            (left.0 / m * STROKE_PX, -left.1 / m * STROKE_PX)
        } else {
            self.swing_alt = !self.swing_alt;
            (if self.swing_alt { STROKE_PX } else { -STROKE_PX }, STROKE_PX * 0.3)
        };
        if gesture {
            out.push(InputRequest::Attack { dx, dy, held: true, repeat: !first });
            self.pulsed = true;
        } else if first {
            out.push(InputRequest::Attack { dx, dy, held: true, repeat: false });
        }
    }

    /// `plusFrame`: the run toggle and the crossbar in the world; the tabs, the focus steps, Options, the quick act
    /// and the scroll in a window. Answers the buttons it took.
    #[allow(clippy::too_many_arguments)]
    fn plus_frame(
        &mut self,
        f: &PadFrame,
        b: &dyn Bindings,
        wanted: &mut BTreeSet<String>,
        dt: f64,
        pad_down: &dyn Fn(&str) -> bool,
        buttons: &BTreeSet<String>,
        axes: &[f64; NUM_AXES + 1],
        out: &mut Vec<InputRequest>,
    ) -> BTreeSet<String> {
        let mut swallowed = BTreeSet::new();
        let overlay = f.overlay;
        let fire = |s: &mut GamepadMapper,
                    action: Option<&str>,
                    code: &str,
                    wanted: &mut BTreeSet<String>,
                    out: &mut Vec<InputRequest>| {
            let Some(action) = action else { return };
            let name = if action == NEXT_MODE { f.next_mode_action.clone() } else { Some(action.to_string()) };
            let Some(name) = name else { return };
            if b.is_share(&name) {
                out.push(InputRequest::PadAction(name));
                return;
            }
            match b.binding(&name) {
                None => out.push(InputRequest::PadAction(name)),
                Some(c) => {
                    wanted.insert(c);
                    if action == "AutoMap" || action == "TravelMap" {
                        s.pad_map = Some(action.into());
                        s.pad_map_code = Some(code.into());
                        s.pad_map_seen = false;
                        s.pad_map_age = 0.0;
                    }
                }
            }
        };
        let moving = self.analog.is_some();
        match b.secondary_binding("Run").filter(|c| f.toggle_run && is_pad_code(c)) {
            Some(run) => {
                let d = pad_down(&run);
                if d && !self.run_prev && !overlay {
                    self.run_latch = !self.run_latch;
                    self.run_idle = 0.0;
                }
                self.run_prev = d;
                self.run_idle = if moving { 0.0 } else { self.run_idle + dt };
                if overlay || self.run_idle > 0.5 {
                    self.run_latch = false;
                }
                wanted.remove(&run);
                if self.run_latch {
                    wanted.insert(run);
                }
            }
            None => self.run_latch = false,
        }
        let (lb, rb) = (buttons.contains(CROSSBAR_HOLD[0]), buttons.contains(CROSSBAR_HOLD[1]));
        if lb && !self.lb_prev {
            self.set_order = 0;
        }
        if rb && !self.rb_prev {
            self.set_order = 1;
        }
        self.lb_prev = lb;
        self.rb_prev = rb;
        let xb_on = !overlay && f.crossbar;
        let set = if !xb_on {
            None
        } else if lb && rb {
            Some(self.set_order)
        } else if lb {
            Some(0)
        } else if rb {
            Some(1)
        } else {
            None
        };
        let down_now: BTreeSet<String> =
            CROSSBAR_POS.iter().map(|(c, _)| c.to_string()).filter(|c| pad_down(c)).collect();
        if xb_on {
            for c in CROSSBAR_HOLD {
                wanted.remove(c);
            }
            for (code, _) in CROSSBAR_POS {
                if !down_now.contains(code) {
                    self.xb_held.remove(code);
                    continue;
                }
                if let Some(set) = set {
                    if !self.xb_prev.contains(code) {
                        self.xb_held.insert(code.into());
                        if let Some(slot) = crossbar_slot(set, code) {
                            out.push(InputRequest::Crossbar(slot));
                        }
                    }
                }
                if self.xb_held.contains(code) {
                    swallowed.insert(code.to_string());
                    wanted.remove(code);
                    continue;
                }
                if let Some((_, bare)) = f.dpad.iter().find(|(c, _)| c == code) {
                    wanted.remove(code);
                    swallowed.insert(code.to_string());
                    if bare.hold.is_some() {
                        continue;
                    }
                    if set.is_none() && !self.xb_prev.contains(code) {
                        fire(self, bare.tap.as_deref(), code, wanted, out);
                    }
                }
            }
            for (code, act) in &f.dpad {
                let st = self.dh.entry(code.clone()).or_insert(HoldClock { t: -1.0, fired: false });
                if act.hold.is_none() {
                    st.t = -1.0;
                    continue;
                }
                let now = down_now.contains(code);
                if now && !self.xb_prev.contains(code) {
                    st.t = if set.is_none() { 0.0 } else { -1.0 };
                    st.fired = false;
                }
                if st.t >= 0.0 && set.is_some() {
                    st.t = -1.0;
                }
                if st.t < 0.0 {
                    continue;
                }
                let mut st = *st;
                if now {
                    st.t += dt;
                    if !st.fired && st.t >= DPAD_HOLD_S {
                        st.fired = true;
                        fire(self, act.hold.as_deref(), code, wanted, out);
                    }
                } else {
                    if !st.fired {
                        fire(self, act.tap.as_deref(), code, wanted, out);
                    }
                    st.t = -1.0;
                }
                self.dh.insert(code.clone(), st);
            }
        } else {
            self.xb_held.clear();
            for st in self.dh.values_mut() {
                st.t = -1.0;
            }
        }
        self.xb_prev = down_now;
        if self.xb_set != set {
            self.xb_set = set;
            out.push(InputRequest::CrossbarSet(set));
        }
        if overlay && !f.capturing {
            let menu_down: BTreeSet<String> =
                MENU_BUTTONS.iter().filter(|c| pad_down(c)).map(|c| c.to_string()).collect();
            let edge = |c: &str| menu_down.contains(c) && !self.menu_prev.contains(c);
            for c in MENU_BUTTONS {
                wanted.remove(c);
                if c != "JoystickButton0" && c != "JoystickButton1" && c != "JoystickAxis10Button0" {
                    swallowed.insert(c.to_string());
                }
            }
            if edge("JoystickButton4") {
                out.push(InputRequest::CycleTab(-1));
            }
            if edge("JoystickButton5") {
                out.push(InputRequest::CycleTab(1));
            }
            let mut close_map = false;
            if self.pad_map.is_some() {
                self.pad_map_seen = true;
            }
            let map_code = self.pad_map_code.clone().unwrap_or_else(|| DPAD_DOWN.into());
            if self.pad_map.as_deref() == Some("AutoMap") && edge(&map_code) && !self.stale.contains(&map_code) {
                if let Some(c) = b.binding("Escape") {
                    wanted.insert(c);
                    close_map = true;
                }
                self.pad_map = None;
            }
            if let Some((x, y)) = self.cursor {
                for (dir, c) in DPAD_CODES {
                    if edge(c) && !(close_map && c == map_code) {
                        out.push(InputRequest::FocusStep(dir));
                    }
                }
                if edge("JoystickButton3") {
                    out.push(InputRequest::Pointer { phase: PointerPhase::Down, x, y, button: 2, buttons: 2 });
                    out.push(InputRequest::Pointer { phase: PointerPhase::Up, x, y, button: 2, buttons: 0 });
                }
                if edge("JoystickButton2") {
                    out.push(InputRequest::QuickAct { x, y });
                }
                let rv = axes[5];
                if rv.abs() > 0.25 {
                    self.scroll += -rv * 900.0 * dt * f.stick_sens.1;
                    let step = self.scroll.trunc();
                    if step != 0.0 {
                        self.scroll -= step;
                        out.push(InputRequest::Scroll { x, y, step: step as i32 });
                    }
                } else {
                    self.scroll = 0.0;
                }
            }
            self.menu_prev = menu_down;
        } else {
            self.menu_prev.clear();
            if self.pad_map.is_some() {
                self.pad_map_age += dt;
                if self.pad_map_seen || self.pad_map_age > 1.0 {
                    self.pad_map = None;
                    self.pad_map_seen = false;
                }
            }
        }
        swallowed
    }
}

/// `isPadCode`: a joystick button or axis key.
pub fn is_pad_code(code: &str) -> bool {
    code.starts_with("JoystickButton") || parse_axis_key_name(code).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Defaults;
    impl Bindings for Defaults {
        fn binding(&self, action: &str) -> Option<String> {
            Some(
                match action {
                    "MoveForwards" => "KeyW",
                    "MoveBackwards" => "KeyS",
                    "MoveLeft" => "KeyA",
                    "MoveRight" => "KeyD",
                    "Escape" => "Escape",
                    "AutoMap" => "KeyM",
                    "Rest" => "KeyR",
                    "TravelMap" => "KeyV",
                    _ => return None,
                }
                .into(),
            )
        }
        fn secondary_binding(&self, _: &str) -> Option<String> {
            None
        }
        fn axis_binding(&self, a: &str) -> Option<String> {
            DEFAULT_AXIS_BINDINGS.iter().find(|(_, x)| *x == a).map(|(n, _)| n.to_string())
        }
        fn joystick_ui(&self, ui: &str) -> Option<String> {
            DEFAULT_JOYSTICK_UI.iter().find(|(_, x)| *x == ui).map(|(c, _)| c.to_string())
        }
    }

    fn pad(axes: [f64; 4], pressed: &[usize]) -> PadSnapshot {
        let mut buttons = vec![PadButton::default(); 17];
        for &i in pressed {
            buttons[i] = PadButton { value: 1.0, pressed: true };
        }
        PadSnapshot { mapping: "standard".into(), connected: true, axes: axes.to_vec(), buttons, ..Default::default() }
    }

    fn frame() -> PadFrame {
        PadFrame { canvas: [0.0, 0.0, 800.0, 600.0], ..PadFrame::default() }
    }

    #[test]
    fn axis_key_names_round_trip() {
        for key in AXIS_KEY_BASE..AXIS_KEY_BASE + 32 {
            assert_eq!(parse_axis_key_name(&axis_key_name(key)), Some(key));
        }
        assert_eq!(axis_key_name(AXIS_KEY_BASE + 32), "");
        assert_eq!(parse_axis_key_name("JoystickAxis17Button0"), None);
        assert_eq!(axis_number("Axis16"), 16);
        assert_eq!(axis_number("Axis0"), 0);
    }

    #[test]
    fn the_stick_walks_and_the_pad_takes_the_hands() {
        let mut m = GamepadMapper::new();
        let mut out = Vec::new();
        m.tick(0.016, Some(&pad([0.0, -1.0, 0.0, 0.0], &[])), &frame(), &Defaults, &mut out);
        assert!(out.contains(&InputRequest::KeyDown("KeyW".into())));
        assert!(out.contains(&InputRequest::KeyDown("JoystickAxis2Button0".into())));
        assert!(out.contains(&InputRequest::ControllerLook(true)));
        assert_eq!(m.axes(), Some((0.0, 1.0)));
        out.clear();
        m.tick(0.016, Some(&pad([0.0, 0.0, 0.0, 0.0], &[])), &frame(), &Defaults, &mut out);
        assert!(out.contains(&InputRequest::KeyUp("KeyW".into())));
        assert_eq!(m.axes(), None);
    }

    #[test]
    fn back_is_escape_only_under_a_window_and_a_click_lands_at_the_cursor() {
        let mut m = GamepadMapper::new();
        let mut out = Vec::new();
        let f = PadFrame { overlay: true, cursor_assist: false, ..frame() };
        m.tick(0.016, Some(&pad([0.0; 4], &[1])), &f, &Defaults, &mut out);
        assert!(out.contains(&InputRequest::KeyDown("Escape".into())));
        assert!(!out.contains(&InputRequest::KeyDown("JoystickButton1".into())));
        out.clear();
        m.tick(0.016, Some(&pad([0.0; 4], &[0])), &f, &Defaults, &mut out);
        assert!(out.contains(&InputRequest::Pointer {
            phase: PointerPhase::Down,
            x: 400.0,
            y: 300.0,
            button: 0,
            buttons: 1
        }));
        assert!(!out.iter().any(|r| *r == InputRequest::KeyDown("Mouse0".into())));
        // in the world B is its own button, and A is the mouse's left button
        let mut w = GamepadMapper::new();
        out.clear();
        w.tick(0.016, Some(&pad([0.0; 4], &[0, 1])), &frame(), &Defaults, &mut out);
        assert!(out.contains(&InputRequest::KeyDown("JoystickButton1".into())));
        assert!(out.contains(&InputRequest::KeyDown("Mouse0".into())));
    }

    #[test]
    fn plus_dpad_tap_and_hold() {
        let mut m = GamepadMapper::new();
        let mut out = Vec::new();
        let f = PadFrame { plus: true, crossbar: true, ..frame() };
        // d-pad down (button 13) held past the hold: the travel map, once
        for _ in 0..40 {
            m.tick(0.016, Some(&pad([0.0; 4], &[13])), &f, &Defaults, &mut out);
        }
        assert!(out.contains(&InputRequest::KeyDown("KeyV".into())));
        assert!(!out.contains(&InputRequest::KeyDown("KeyM".into())));
        out.clear();
        m.tick(0.016, Some(&pad([0.0; 4], &[])), &f, &Defaults, &mut out);
        assert!(!out.contains(&InputRequest::KeyDown("KeyM".into())));
        // a quick tap: the map on the release
        m.tick(0.016, Some(&pad([0.0; 4], &[13])), &f, &Defaults, &mut out);
        m.tick(0.016, Some(&pad([0.0; 4], &[])), &f, &Defaults, &mut out);
        assert!(out.contains(&InputRequest::KeyDown("KeyM".into())));
        // LB + A presses crossbar slot 6 and swallows the A
        out.clear();
        m.tick(0.016, Some(&pad([0.0; 4], &[4])), &f, &Defaults, &mut out);
        m.tick(0.016, Some(&pad([0.0; 4], &[4, 0])), &f, &Defaults, &mut out);
        assert!(out.contains(&InputRequest::Crossbar(6)));
        assert!(!out.contains(&InputRequest::KeyDown("Mouse0".into())));
    }

    #[test]
    fn the_cursor_pull_and_dead_zone() {
        assert_eq!(curved_throw(0.05, 0.1), 0.0);
        assert!((curved_throw(1.0, 0.1) - 1.0).abs() < 1e-12);
        let t = pull_target_among(&[[10.0, 10.0, 20.0, 10.0], [100.0, 0.0, 5.0, 5.0]], 5.0, 15.0, 28.0).unwrap();
        assert_eq!((t.x, t.y, t.inside), (20.0, 15.0, false));
        let mut st = PadCursorState::default();
        let (dx, dy) = step_pad_cursor(&mut st, 0.0, 0.0, 0.016, 0.1, 900.0, false, Some(t), (5.0, 15.0));
        assert!(dx > 0.0 && dy == 0.0);
    }
}
