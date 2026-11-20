//! The touch layer, ported from `src/ui/touch/` (src/ui/touch/touch.js and its pure halves src/ui/touch/touchGestures.js, src/ui/touch/touchLook.js,
//! src/ui/touch/touchButtons.js, src/ui/touch/touchDevice.js). Like the JS it speaks the desktop input language: the left half of the canvas is
//! a stick that presses the move actions' live codes (and Run past 80% throw) with an analog throw beside them, the
//! right half is one surface classified as look, swipe (the attack drag) or tap, and the corner's buttons press their
//! actions. Every press becomes an [`InputRequest`]; the layer draws its stick, dot and buttons as quads.
//!
//! Not ported: fullscreen and orientation requests, the motion permission prompt (the app's platform layer asks), the
//! Elite Breach jump flick and full-throw spans, and the card table's hold on the finger.

use std::collections::{BTreeMap, BTreeSet};

use dfo_ui::page::fit;
use dfo_ui::text::{measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::input::{codes_of, Bindings, InputRequest};

pub const TAP_PX: f64 = 12.0;
pub const TAP_MS: f64 = 300.0;
pub const HOLD_MS: f64 = 160.0;
pub const TOUCH_LOOK_GAIN: f64 = 2.0;
pub const STICK_RADIUS: f64 = 56.0;
pub const RUN_THROW: f64 = 0.8;
pub const FIXED_STICK_REACH: f64 = 2.5;
pub const FIXED_STICK_INSET: f64 = 36.0;
pub const GYRO_MAX_DT: f64 = 0.1;
pub const TOUCH_REF_HEIGHT: f64 = 400.0;
pub const STICK_DEAD_ZONE: f64 = 0.25;
pub const ATTACK_STROKE_PX: f64 = 40.0;
pub const TOUCH_CORNER_GAP: f64 = 12.0;
pub const MODE_BUTTON_W: f64 = 64.0;
pub const SOCIAL_BUTTON_W: f64 = 48.0;
pub const BUTTON_H: f64 = 48.0;

/// `touchDoor`: `?touch=on|off` in the query, or `None`.
pub fn touch_door(search: &str) -> Option<bool> {
    search.match_indices("touch=").find_map(|(i, _)| {
        if !matches!(search[..i].chars().last(), Some('?') | Some('&')) {
            return None;
        }
        let word: String = search[i + 6..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        match word.as_str() {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        }
    })
}

/// `isTouchDevice`: the door, else a touch sniff with a coarse pointer and no hover. `pointer` is the media answer:
/// `Some((coarse, fine, hover_none))`, or `None` without media queries.
pub fn is_touch_device(search: &str, touch_points: bool, pointer: Option<(bool, bool, bool)>) -> bool {
    if let Some(d) = touch_door(search) {
        return d;
    }
    if !touch_points {
        return false;
    }
    match pointer {
        None => true,
        Some((false, false, _)) => true,
        Some((coarse, _, hover_none)) => coarse && hover_none,
    }
}

/// A recognised gesture on the right half.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Tap { x: f64, y: f64 },
    Look { dx: f64, dy: f64 },
    Swipe { dx: f64, dy: f64, held: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GestureState {
    #[default]
    Idle,
    Pending,
    Look,
    Swipe,
}

/// `createGestureRecognizer`: a drag is the look unless the finger was held first or the host is locked on.
#[derive(Debug, Clone, Default)]
pub struct GestureRecognizer {
    pub state: GestureState,
    o: (f64, f64, f64),
    l: (f64, f64),
    travel: f64,
    buf: (f64, f64),
}

impl GestureRecognizer {
    pub fn begin(&mut self, x: f64, y: f64, t: f64) -> Vec<Gesture> {
        *self = GestureRecognizer { state: GestureState::Pending, o: (x, y, t), l: (x, y), ..Default::default() };
        vec![]
    }

    pub fn move_to(&mut self, x: f64, y: f64, t: f64, locked: bool) -> Vec<Gesture> {
        if self.state == GestureState::Idle {
            return vec![];
        }
        let (dx, dy) = (x - self.l.0, y - self.l.1);
        self.l = (x, y);
        self.travel += dx.hypot(dy);
        match self.state {
            GestureState::Look => return vec![Gesture::Look { dx, dy }],
            GestureState::Swipe => return vec![Gesture::Swipe { dx, dy, held: true }],
            _ => {}
        }
        self.buf.0 += dx;
        self.buf.1 += dy;
        if self.travel < TAP_PX {
            return vec![];
        }
        if locked || t - self.o.2 >= HOLD_MS {
            self.state = GestureState::Swipe;
            return vec![Gesture::Swipe { dx: self.buf.0, dy: self.buf.1, held: true }];
        }
        self.state = GestureState::Look;
        vec![Gesture::Look { dx: self.buf.0, dy: self.buf.1 }]
    }

    pub fn end(&mut self, t: f64) -> Vec<Gesture> {
        let s = std::mem::take(&mut self.state);
        match s {
            GestureState::Pending if self.travel < TAP_PX && t - self.o.2 <= TAP_MS => {
                vec![Gesture::Tap { x: self.o.0, y: self.o.1 }]
            }
            GestureState::Swipe => vec![Gesture::Swipe { dx: 0.0, dy: 0.0, held: false }],
            _ => vec![],
        }
    }

    pub fn cancel(&mut self) -> Vec<Gesture> {
        let s = std::mem::take(&mut self.state);
        if s == GestureState::Swipe {
            vec![Gesture::Swipe { dx: 0.0, dy: 0.0, held: false }]
        } else {
            vec![]
        }
    }
}

/// `lookNormalisation`: one pixel of finger relative to the reference phone, times the player's sensitivity.
pub fn look_normalisation(canvas_height: f64, sensitivity: f64) -> f64 {
    let h = if canvas_height > 0.0 { canvas_height } else { TOUCH_REF_HEIGHT };
    let s = if sensitivity.is_finite() && sensitivity != 0.0 { sensitivity } else { 1.0 };
    TOUCH_REF_HEIGHT / h * s.clamp(0.25, 4.0)
}

/// `analogAxes`: the stick's reading, x right +, y forward + (screen up), and the rescaled throw.
pub fn analog_axes(dx: f64, dy: f64, radius: f64, dead: f64) -> (f64, f64, f64) {
    let len = dx.hypot(dy);
    if radius <= 0.0 || radius.is_nan() || len == 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let raw = (len / radius).min(1.0);
    if raw < dead {
        return (0.0, 0.0, 0.0);
    }
    let mag = (raw - dead) / (1.0 - dead);
    (dx / len * mag, -dy / len * mag, mag)
}

/// `gyroLookDelta`: a motion sample's turn in look units, dx right +, dy down +. `rate` is (beta, gamma) deg/s.
pub fn gyro_look_delta(rate: (f64, f64), orientation: &str, dt: f64, rad_per_px: f64, sensitivity: f64) -> (f64, f64) {
    if dt <= 0.0 || dt.is_nan() || rad_per_px <= 0.0 || rad_per_px.is_nan() {
        return (0.0, 0.0);
    }
    let ok = |v: f64| if v.is_finite() { v } else { 0.0 };
    let (beta, gamma) = (ok(rate.0), ok(rate.1));
    let (turn, tilt) = match orientation {
        "landscape-secondary" => (-beta, -gamma),
        "portrait-primary" => (gamma, beta),
        "portrait-secondary" => (-gamma, -beta),
        _ => (beta, gamma),
    };
    let s = if sensitivity.is_finite() && sensitivity != 0.0 { sensitivity } else { 1.0 }.clamp(0.25, 4.0);
    let to_px = |deg: f64| (deg * dt).to_radians() * s / rad_per_px;
    (-to_px(turn), -to_px(tilt))
}

/// What a corner button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    None,
    Hold,
    Tap,
    Attack,
}

/// One row of `TOUCH_BUTTON_ACTIONS`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchButtonAction {
    pub id: &'static str,
    pub label: &'static str,
    pub glyph: &'static str,
    pub kind: ButtonKind,
    pub w: f64,
}

const fn act(
    id: &'static str,
    label: &'static str,
    glyph: &'static str,
    kind: ButtonKind,
    w: f64,
) -> TouchButtonAction {
    TouchButtonAction { id, label, glyph, kind, w }
}

/// `TOUCH_BUTTON_ACTIONS`, in the Touch card's order. Glyphs the classic font lacks keep the JS's character; the
/// drawn button falls back to the action's first letters.
pub const TOUCH_BUTTON_ACTIONS: [TouchButtonAction; 22] = [
    act("none", "None", "", ButtonKind::None, 0.0),
    act("Jump", "Jump", "↑↑", ButtonKind::Hold, 64.0),
    act("ReadyWeapon", "Ready or sheathe weapon", "Z", ButtonKind::Hold, 52.0),
    act("Attack", "Attack", "⚔", ButtonKind::Attack, 64.0),
    act("Interact", "Interact (the use key)", "E", ButtonKind::Hold, 52.0),
    act("CastSpell", "Spellbook", "Cast", ButtonKind::Tap, 60.0),
    act("RecastSpell", "Ready the last spell", "Recast", ButtonKind::Tap, 72.0),
    act("UseMagicItem", "Use magic item", "Item", ButtonKind::Tap, 60.0),
    act("Crouch", "Crouch and sneak", "Crouch", ButtonKind::Hold, 72.0),
    act("Run", "Run", "Run", ButtonKind::Hold, 60.0),
    act("AutoRun", "Auto run", "Auto", ButtonKind::Tap, 60.0),
    act("SwitchHand", "Switch hand", "Hand", ButtonKind::Tap, 60.0),
    act("Rest", "Rest", "Rest", ButtonKind::Tap, 60.0),
    act("Inventory", "Inventory", "Pack", ButtonKind::Tap, 60.0),
    act("CharacterSheet", "Character sheet", "Char", ButtonKind::Tap, 60.0),
    act("AutoMap", "Map", "Map", ButtonKind::Tap, 60.0),
    act("TravelMap", "Travel map", "Travel", ButtonKind::Tap, 68.0),
    act("LogBook", "Journal", "Log", ButtonKind::Tap, 60.0),
    act("Transport", "Transport", "Ride", ButtonKind::Tap, 60.0),
    act("WeaponTechnique", "Weapon technique (hold to aim)", "Tech", ButtonKind::Hold, 60.0),
    act("Spyglass", "Spyglass (aboard)", "Glass", ButtonKind::Tap, 64.0),
    act("SignatureTechnique", "Martial technique (hold to aim)", "Path", ButtonKind::Hold, 60.0),
];

pub const TOUCH_BUTTON_SLOTS: [&str; 3] = ["touchButton1", "touchButton2", "touchButton3"];
pub const TOUCH_BUTTON_DEFAULTS: [&str; 3] = ["Jump", "ReadyWeapon", "Interact"];

/// `touchButtonAction`.
pub fn touch_button_action(id: &str) -> Option<&'static TouchButtonAction> {
    TOUCH_BUTTON_ACTIONS.iter().find(|a| a.id == id)
}

/// `touchButtonSlots`: each slot's stored choice, or its default.
pub fn touch_button_slots(stored: [Option<&str>; 3]) -> [&'static TouchButtonAction; 3] {
    std::array::from_fn(|i| {
        stored[i]
            .and_then(touch_button_action)
            .or_else(|| touch_button_action(TOUCH_BUTTON_DEFAULTS[i]))
            .expect("defaults are in the table")
    })
}

/// `nextTouchButton`: the Touch card's stepper, wrapping.
pub fn next_touch_button(id: &str, step: i32) -> &'static str {
    let i = TOUCH_BUTTON_ACTIONS.iter().position(|a| a.id == id).unwrap_or(0) as i32;
    let n = TOUCH_BUTTON_ACTIONS.len() as i32;
    TOUCH_BUTTON_ACTIONS[(i as i64 + step as i64).rem_euclid(n as i64) as usize].id
}

/// `CLICK_ATTACK_DIRECTIONS` with each way's stroke (screen y down).
const STROKES: [(f64, f64); 6] = [(1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];

/// `attackStroke`: DFU's click-to-attack draw; `roll` in 0..1.
pub fn attack_stroke(roll: f64) -> (f64, f64) {
    let i = ((roll * STROKES.len() as f64).floor() as usize).min(STROKES.len() - 1);
    let (x, y) = STROKES[i];
    let n = x.hypot(y);
    ((x / n * ATTACK_STROKE_PX).round(), (y / n * ATTACK_STROKE_PX).round())
}

/// The corner's layout: the slots from the corner in, then the mode cycle and the social button.
#[derive(Debug, Clone, PartialEq)]
pub struct CornerLayout {
    /// Each slot's action and its distance from the right edge.
    pub slots: Vec<(&'static TouchButtonAction, f64)>,
    pub mode: Option<f64>,
    pub social: Option<f64>,
    pub extent: f64,
}

/// `layoutTouchCorner`.
pub fn layout_touch_corner(actions: &[&'static TouchButtonAction], mode: bool, social: bool) -> CornerLayout {
    let mut slots = Vec::new();
    let mut right = 16.0;
    for a in actions.iter().filter(|a| a.kind != ButtonKind::None) {
        slots.push((*a, right));
        right += a.w + TOUCH_CORNER_GAP;
    }
    let mode_at = mode.then_some(right);
    if mode {
        right += MODE_BUTTON_W + TOUCH_CORNER_GAP;
    }
    let social_at = social.then_some(right);
    if social {
        right += SOCIAL_BUTTON_W + TOUCH_CORNER_GAP;
    }
    CornerLayout { slots, mode: mode_at, social: social_at, extent: right - TOUCH_CORNER_GAP }
}

/// `TOUCH_CORNER_MAX`: the widest the corner can grow.
pub fn touch_corner_max() -> f64 {
    let widest = TOUCH_BUTTON_ACTIONS.iter().fold(&TOUCH_BUTTON_ACTIONS[0], |a, b| if b.w > a.w { b } else { a });
    layout_touch_corner(&[widest, widest, widest], true, true).extent
}

/// A button the layer draws and answers: where it stands (canvas px) and what it does.
#[derive(Debug, Clone, PartialEq)]
pub struct TouchButton {
    pub rect: [f64; 4],
    pub glyph: String,
    pub does: ButtonDoes,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ButtonDoes {
    /// A corner slot.
    Slot(&'static TouchButtonAction),
    /// The dial (QuickDial), the menu (Escape): one press of the action.
    TapAction(&'static str),
    /// The nav row's keys: one press of the code.
    TapCode(&'static str),
    /// The interaction mode cycle (the host's door).
    CycleMode,
    /// The social door.
    Social,
    /// The nav row's text entry ("abc") and its confirm.
    OpenEntry,
    ConfirmEntry,
}

/// What the host offers the layer (its hooks, as flags) and the Touch card's prefs.
#[derive(Debug, Clone, PartialEq)]
pub struct TouchConfig {
    pub dial: bool,
    pub cycle_mode: bool,
    pub social: bool,
    pub attack: bool,
    pub slots: [Option<String>; 3],
    pub analog_stick: bool,
    pub fixed_stick: bool,
    pub haptics: bool,
    pub look_sensitivity: f64,
}

impl Default for TouchConfig {
    fn default() -> Self {
        TouchConfig {
            dial: true,
            cycle_mode: true,
            social: true,
            attack: true,
            slots: [None, None, None],
            analog_stick: true,
            fixed_stick: false,
            haptics: true,
            look_sensitivity: 1.0,
        }
    }
}

/// What the host tells the layer at each event.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TouchFrame {
    /// The canvas size, CSS px.
    pub width: f64,
    pub height: f64,
    /// The host's pause gate (a window up).
    pub paused: bool,
    /// A classic window holds the game and no enhanced one is up: the nav row shows.
    pub classic_overlay: bool,
    /// The host is locked on a foe: every drag is a swipe.
    pub locked: bool,
    /// The stick's 80% throw may run (false at a boat's helm).
    pub stick_runs: bool,
    /// The attack is a held aim: the drag under it looks.
    pub aim_hold: bool,
}

/// The layer's state (`attachTouch`'s closure).
#[derive(Debug, Default)]
pub struct TouchMapper {
    pub config: TouchConfig,
    /// The mode cycle's label: the live interaction mode the host's cycle answered.
    pub mode_label: String,
    held: BTreeSet<String>,
    stick_held: BTreeMap<&'static str, String>,
    slot_held: BTreeMap<usize, String>,
    stick_id: Option<i64>,
    stick_origin: (f64, f64),
    stick_start: f64,
    stick_travel: f64,
    stick: (f64, f64),
    nub: (f64, f64),
    look_id: Option<i64>,
    gesture: GestureRecognizer,
    swiping: bool,
    attacking: Option<usize>,
    lock_dot: Option<(f64, f64)>,
    entry_open: bool,
    /// The button each finger on one holds, by touch id, with the hold action it pressed (named at the press, so a
    /// corner re-laid under the finger still lets go of the right one).
    pressed: BTreeMap<i64, (usize, Option<&'static str>)>,
    /// The roll for the next attack button's stroke (0..1); the app sets a fresh random one, as `Math.random` is.
    pub attack_roll: f64,
    attack_seq: u32,
}

impl TouchMapper {
    pub fn new(config: TouchConfig) -> TouchMapper {
        TouchMapper { config, mode_label: "grab".into(), attack_roll: 0.5, ..Default::default() }
    }

    /// The analog stick's reading while engaged and the pref is on (x strafe right +, y forward +).
    pub fn axes(&self) -> Option<(f64, f64)> {
        (self.stick_id.is_some() && self.config.analog_stick).then_some(self.stick)
    }

    /// The codes the layer holds down.
    pub fn held(&self) -> &BTreeSet<String> {
        &self.held
    }

    /// The text entry is up.
    pub fn entry_open(&self) -> bool {
        self.entry_open
    }

    fn fixed_centre(&self, f: &TouchFrame) -> (f64, f64) {
        (FIXED_STICK_INSET + STICK_RADIUS, f.height - FIXED_STICK_INSET - STICK_RADIUS)
    }

    fn buzz(&self, ms: u32, out: &mut Vec<InputRequest>) {
        if self.config.haptics {
            out.push(InputRequest::Haptic(ms));
        }
    }

    fn down(&mut self, code: &str, out: &mut Vec<InputRequest>) {
        if self.held.insert(code.into()) {
            out.push(InputRequest::KeyDown(code.into()));
        }
    }

    fn up(&mut self, code: &str, out: &mut Vec<InputRequest>) {
        if self.held.remove(code) {
            out.push(InputRequest::KeyUp(code.into()));
        }
    }

    /// Every key a live control still wants down: the stick's axes and the held slots.
    fn live_needs(&self) -> BTreeSet<String> {
        self.stick_held.values().chain(self.slot_held.values()).flat_map(|c| codes_of(c)).collect()
    }

    fn up_code(&mut self, code: &str, out: &mut Vec<InputRequest>) {
        let keep = self.live_needs();
        for k in codes_of(code).iter().rev() {
            if !keep.contains(k) {
                self.up(k, out);
            }
        }
    }

    /// `tapCodes`: each key down, then up unless a held control still owns it.
    fn tap_codes(&self, codes: &[String], out: &mut Vec<InputRequest>) {
        for k in codes {
            out.push(InputRequest::KeyDown(k.clone()));
        }
        for k in codes.iter().rev() {
            if !self.held.contains(k) {
                out.push(InputRequest::KeyUp(k.clone()));
            }
        }
    }

    fn tap_action(&self, b: &dyn Bindings, action: &str, out: &mut Vec<InputRequest>) {
        if let Some(c) = b.binding(action) {
            self.tap_codes(&codes_of(&c), out);
        }
    }

    fn set_stick_key(&mut self, b: &dyn Bindings, action: &'static str, want: bool, out: &mut Vec<InputRequest>) {
        let cur = self.stick_held.get(action).cloned();
        let code = if want { b.binding(action) } else { None };
        if cur == code {
            return;
        }
        if let Some(c) = cur {
            self.stick_held.remove(action);
            self.up_code(&c, out);
        }
        if let Some(c) = code {
            for k in codes_of(&c) {
                self.down(&k, out);
            }
            self.stick_held.insert(action, c);
        }
    }

    /// `setStickKeys`: 8-way, an axis engages when it clears tan(22.5 deg) of the other.
    fn set_stick_keys(
        &mut self,
        b: &dyn Bindings,
        dx: f64,
        dy: f64,
        mag: f64,
        runs: bool,
        out: &mut Vec<InputRequest>,
    ) {
        let dead = mag < 0.25;
        let k = 0.414;
        self.set_stick_key(b, "MoveForwards", !dead && dy < 0.0 && dy.abs() >= dx.abs() * k, out);
        self.set_stick_key(b, "MoveBackwards", !dead && dy > 0.0 && dy.abs() >= dx.abs() * k, out);
        self.set_stick_key(b, "MoveLeft", !dead && dx < 0.0 && dx.abs() >= dy.abs() * k, out);
        self.set_stick_key(b, "MoveRight", !dead && dx > 0.0 && dx.abs() >= dy.abs() * k, out);
        self.set_stick_key(b, "Run", !dead && mag >= RUN_THROW && runs, out);
    }

    fn release_stick(&mut self, b: &dyn Bindings, out: &mut Vec<InputRequest>) {
        let actions: Vec<&'static str> = self.stick_held.keys().copied().collect();
        for a in actions {
            self.set_stick_key(b, a, false, out);
        }
    }

    fn route(&mut self, events: Vec<Gesture>, f: &TouchFrame, out: &mut Vec<InputRequest>) {
        let norm = look_normalisation(f.height, self.config.look_sensitivity) * TOUCH_LOOK_GAIN;
        for ev in events {
            match ev {
                Gesture::Look { dx, dy } => {
                    if !f.paused {
                        out.push(InputRequest::Look { dx: dx * norm, dy: dy * norm });
                    }
                }
                Gesture::Swipe { dx, dy, held } => {
                    if held {
                        if f.paused {
                            if self.swiping {
                                self.swiping = false;
                                out.push(InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false });
                            }
                            continue;
                        }
                        if self.swiping && f.aim_hold {
                            out.push(InputRequest::Look { dx: dx * norm, dy: dy * norm });
                            continue;
                        }
                        if !self.swiping {
                            self.buzz(15, out);
                        }
                        self.swiping = true;
                    } else {
                        self.swiping = false;
                    }
                    out.push(InputRequest::Attack { dx, dy, held, repeat: false });
                }
                Gesture::Tap { x, y } => out.push(InputRequest::Tap { x, y, lock_only: false }),
            }
        }
    }

    /// The buttons standing now, canvas px: the dial and menu top-left, the corner bottom-right, and the nav row
    /// top-right while a classic window is up. The safe-area insets are the app's to add.
    pub fn buttons(&self, f: &TouchFrame) -> Vec<TouchButton> {
        let c = &self.config;
        let mut out = Vec::new();
        let btn = |x: f64, y: f64, w: f64, glyph: &str, does| TouchButton {
            rect: [x, y, w, BUTTON_H],
            glyph: glyph.into(),
            does,
        };
        if c.dial {
            out.push(btn(16.0, 16.0, 48.0, "◆", ButtonDoes::TapAction("QuickDial")));
        }
        out.push(btn(if c.dial { 72.0 } else { 16.0 }, 16.0, 48.0, "≡", ButtonDoes::TapAction("Escape")));
        let stored = [c.slots[0].as_deref(), c.slots[1].as_deref(), c.slots[2].as_deref()];
        let actions: Vec<_> =
            touch_button_slots(stored).into_iter().filter(|a| a.kind != ButtonKind::Attack || c.attack).collect();
        let lay = layout_touch_corner(&actions, c.cycle_mode, c.social);
        let bottom = f.height - 16.0 - BUTTON_H;
        for (a, right) in lay.slots {
            out.push(btn(f.width - right - a.w, bottom, a.w, a.glyph, ButtonDoes::Slot(a)));
        }
        if let Some(r) = lay.mode {
            out.push(btn(f.width - r - MODE_BUTTON_W, bottom, MODE_BUTTON_W, &self.mode_label, ButtonDoes::CycleMode));
        }
        if let Some(r) = lay.social {
            out.push(btn(f.width - r - SOCIAL_BUTTON_W, bottom, SOCIAL_BUTTON_W, "☺", ButtonDoes::Social));
        }
        if f.classic_overlay {
            let nav: [(&str, &'static str, f64); 6] = [
                ("↑", "ArrowUp", 262.0),
                ("↓", "ArrowDown", 212.0),
                ("+", "Equal", 162.0),
                ("−", "Minus", 112.0),
                ("⏎", "Enter", 62.0),
                ("✕", "Escape", 12.0),
            ];
            for (g, code, dx) in nav {
                out.push(btn(f.width - dx - 44.0, 16.0, 44.0, g, ButtonDoes::TapCode(code)));
            }
            out.push(btn(f.width - 312.0 - 44.0, 16.0, 44.0, "abc", ButtonDoes::OpenEntry));
            out.push(btn(f.width - 362.0 - 44.0, 16.0, 44.0, "✓", ButtonDoes::ConfirmEntry));
        }
        out
    }

    /// A finger landed at canvas `(x, y)`; `id` is the touch's identifier, `t` its time in ms.
    pub fn touch_start(
        &mut self,
        b: &dyn Bindings,
        f: &TouchFrame,
        id: i64,
        x: f64,
        y: f64,
        t: f64,
    ) -> Vec<InputRequest> {
        let mut out = Vec::new();
        let buttons = self.buttons(f);
        if let Some(i) = buttons.iter().position(|bt| in_rect(bt.rect, x, y)) {
            self.buzz(10, &mut out);
            let hold = match buttons[i].does {
                ButtonDoes::Slot(a) if a.kind == ButtonKind::Hold => Some(a.id),
                _ => None,
            };
            self.pressed.insert(id, (i, hold));
            self.button_down(b, f, i, &buttons[i], &mut out);
            return out;
        }
        let fc = self.fixed_centre(f);
        let on_stick = !self.config.fixed_stick || (x - fc.0).hypot(y - fc.1) <= STICK_RADIUS * FIXED_STICK_REACH;
        if x < f.width / 2.0 && self.stick_id.is_none() && on_stick {
            self.stick_id = Some(id);
            self.stick_start = t;
            self.stick_travel = 0.0;
            self.stick = (0.0, 0.0);
            self.nub = (0.0, 0.0);
            self.stick_origin = if self.config.fixed_stick { fc } else { (x, y) };
        } else if self.look_id.is_none() {
            self.look_id = Some(id);
            let ev = self.gesture.begin(x, y, t);
            self.route(ev, f, &mut out);
        }
        out
    }

    fn button_down(
        &mut self,
        b: &dyn Bindings,
        f: &TouchFrame,
        i: usize,
        bt: &TouchButton,
        out: &mut Vec<InputRequest>,
    ) {
        match &bt.does {
            ButtonDoes::Slot(a) => match a.kind {
                ButtonKind::Hold => {
                    if let Some(c) = b.binding(a.id) {
                        for k in codes_of(&c) {
                            self.down(&k, out);
                        }
                        self.slot_held.insert(i, c);
                    }
                    out.push(InputRequest::TouchHeld { action: a.id.into(), down: true });
                }
                ButtonKind::Tap => {
                    if b.is_share(a.id) {
                        out.push(InputRequest::PadAction(a.id.into()));
                    } else {
                        self.tap_action(b, a.id, out);
                    }
                }
                ButtonKind::Attack => {
                    if f.paused {
                        return;
                    }
                    if self.attacking == Some(i) {
                        out.push(InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false });
                    }
                    self.attacking = Some(i);
                    self.attack_seq = self.attack_seq.wrapping_add(1);
                    let (dx, dy) = attack_stroke(self.attack_roll);
                    out.push(InputRequest::Attack { dx, dy, held: true, repeat: false });
                }
                ButtonKind::None => {}
            },
            ButtonDoes::TapAction(a) => self.tap_action(b, a, out),
            ButtonDoes::TapCode(c) => self.tap_codes(&codes_of(c), out),
            ButtonDoes::CycleMode => out.push(InputRequest::PadAction("NextMode".into())),
            ButtonDoes::Social => out.push(InputRequest::PadAction("SocialInteract".into())),
            ButtonDoes::OpenEntry => self.entry_open = true,
            ButtonDoes::ConfirmEntry => {}
        }
    }

    /// A finger moved.
    pub fn touch_move(
        &mut self,
        b: &dyn Bindings,
        f: &TouchFrame,
        id: i64,
        x: f64,
        y: f64,
        t: f64,
    ) -> Vec<InputRequest> {
        let mut out = Vec::new();
        if Some(id) == self.stick_id {
            let (mut dx, mut dy) = (x - self.stick_origin.0, y - self.stick_origin.1);
            let len = dx.hypot(dy);
            self.stick_travel = self.stick_travel.max(len);
            let mag = (len / STICK_RADIUS).min(1.0);
            if len > STICK_RADIUS {
                dx *= STICK_RADIUS / len;
                dy *= STICK_RADIUS / len;
            }
            self.nub = (dx, dy);
            self.set_stick_keys(b, dx / STICK_RADIUS, dy / STICK_RADIUS, mag, f.stick_runs, &mut out);
            let (ax, ay, _) = analog_axes(dx, dy, STICK_RADIUS, STICK_DEAD_ZONE);
            self.stick = (ax, ay);
        } else if Some(id) == self.look_id {
            let ev = self.gesture.move_to(x, y, t, f.locked);
            self.route(ev, f, &mut out);
        }
        out
    }

    /// A finger lifted (`cancel` for touchcancel). `text` is the entry's text when the confirm button is lifted.
    pub fn touch_end(&mut self, b: &dyn Bindings, f: &TouchFrame, id: i64, t: f64, cancel: bool) -> Vec<InputRequest> {
        let mut out = Vec::new();
        if Some(id) == self.stick_id {
            self.stick_id = None;
            self.stick = (0.0, 0.0);
            self.release_stick(b, &mut out);
            if !cancel && self.stick_travel < TAP_PX && t - self.stick_start <= TAP_MS {
                out.push(InputRequest::Tap { x: self.stick_origin.0, y: self.stick_origin.1, lock_only: true });
            }
        } else if Some(id) == self.look_id {
            self.look_id = None;
            let ev = if cancel { self.gesture.cancel() } else { self.gesture.end(t) };
            self.route(ev, f, &mut out);
        } else if let Some((i, hold)) = self.pressed.remove(&id) {
            if let Some(c) = self.slot_held.remove(&i) {
                self.up_code(&c, &mut out);
            }
            if let Some(action) = hold {
                out.push(InputRequest::TouchHeld { action: action.into(), down: false });
            }
            if self.attacking == Some(i) {
                // A tap lifted before the host's next frame swings nothing, so the app releases it two frames on.
                out.push(InputRequest::DeferredAttackRelease { seq: self.attack_seq });
            }
        }
        out
    }

    /// The app's answer to [`InputRequest::DeferredAttackRelease`], two frames on: the attack lets go unless a new
    /// press came in between.
    pub fn deferred_release(&mut self, seq: u32) -> Vec<InputRequest> {
        if self.attacking.is_none() || seq != self.attack_seq {
            return vec![];
        }
        self.attacking = None;
        vec![InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false }]
    }

    /// The text entry's Enter or confirm: the text goes to the window as typed characters.
    pub fn submit_entry(&mut self, text: &str) -> Vec<InputRequest> {
        self.entry_open = false;
        if text.is_empty() {
            vec![]
        } else {
            vec![InputRequest::Text(text.into())]
        }
    }

    /// A motion sample, while the gyro pref is on; `dt` in seconds.
    pub fn motion(
        &self,
        f: &TouchFrame,
        rate: (f64, f64),
        orientation: &str,
        dt: f64,
        look_scale: f64,
        sens: f64,
    ) -> Vec<InputRequest> {
        if dt <= 0.0 || dt > GYRO_MAX_DT || f.paused {
            return vec![];
        }
        let (dx, dy) = gyro_look_delta(rate, orientation, dt, look_scale, sens);
        if dx != 0.0 || dy != 0.0 {
            vec![InputRequest::Look { dx, dy }]
        } else {
            vec![]
        }
    }

    /// `setLockDot`: the host's projected lock, canvas px, or `None`. Answers a buzz on its arrival.
    pub fn set_lock_dot(&mut self, at: Option<(f64, f64)>) -> Vec<InputRequest> {
        let mut out = Vec::new();
        if at.is_some() && self.lock_dot.is_none() {
            self.buzz(20, &mut out);
        }
        self.lock_dot = at;
        out
    }

    /// Draws the stick, the lock dot and the buttons, canvas px = window px.
    pub fn draw(&self, out: &mut Quads, f: &TouchFrame, font: &Font) {
        let solid = |out: &mut Quads, r: [f64; 4], color: [f64; 4]| {
            out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color });
        };
        let origin = if self.stick_id.is_some() {
            Some(self.stick_origin)
        } else if self.config.fixed_stick {
            Some(self.fixed_centre(f))
        } else {
            None
        };
        if let Some((cx, cy)) = origin {
            let r = STICK_RADIUS;
            ring(out, cx, cy, r, 2.0, [1.0, 1.0, 1.0, 0.28]);
            disc(out, cx, cy, r - 2.0, [1.0, 1.0, 1.0, 0.06]);
            disc(out, cx + self.nub.0, cy + self.nub.1, 22.0, [1.0, 1.0, 1.0, 0.42]);
        }
        if let (Some((x, y)), false) = (self.lock_dot, f.paused) {
            disc(out, x, y, 9.0, [0.0, 0.0, 0.0, 0.75]);
            disc(out, x, y, 7.0, [1.0, 1.0, 1.0, 1.0]);
        }
        let scale = 2.0;
        for (i, bt) in self.buttons(f).iter().enumerate() {
            let down = self.pressed.values().any(|&(p, _)| p == i);
            let bg = if down { [0.47, 0.47, 0.47, 0.6] } else { [0.055, 0.063, 0.075, 0.55] };
            solid(out, bt.rect, bg);
            let glyph = drawable_glyph(font, bt);
            let label = fit(font, &glyph, bt.rect[2] / scale - 2.0);
            let tw = measure_text(&font.fnt, &label) * scale;
            let ty = bt.rect[1] + (BUTTON_H - 7.0 * scale) / 2.0;
            dfo_ui::text::draw_text(
                out,
                font,
                &label,
                bt.rect[0] + (bt.rect[2] - tw) / 2.0,
                ty,
                scale,
                [0.93, 0.93, 0.93, 1.0],
            );
        }
    }
}

/// A filled circle as one solid quad per pixel row, so it blends by its colour's alpha as the CSS one does.
fn disc(out: &mut Quads, cx: f64, cy: f64, r: f64, color: [f64; 4]) {
    let n = (r * 2.0).ceil() as i32;
    for i in 0..n {
        let y = cy - r + i as f64 + 0.5;
        let half = (r * r - (y - cy) * (y - cy)).max(0.0).sqrt();
        if half > 0.0 {
            out.push(Quad { tex: None, x: cx - half, y: y - 0.5, w: half * 2.0, h: 1.0, uv: FULL_UV, color });
        }
    }
}

/// A circle's outline `width` thick, one or two solid quads per pixel row.
fn ring(out: &mut Quads, cx: f64, cy: f64, r: f64, width: f64, color: [f64; 4]) {
    let ri = r - width;
    for i in 0..(r * 2.0).ceil() as i32 {
        let y = cy - r + i as f64 + 0.5;
        let dy2 = (y - cy) * (y - cy);
        let (outer, inner) = ((r * r - dy2).max(0.0).sqrt(), (ri * ri - dy2).max(0.0).sqrt());
        for (x0, x1) in [(cx - outer, cx - inner), (cx + inner, cx + outer)] {
            if x1 > x0 {
                out.push(Quad { tex: None, x: x0, y: y - 0.5, w: x1 - x0, h: 1.0, uv: FULL_UV, color });
            }
        }
    }
}

/// A glyph the classic font can draw: the JS's symbols fall back to a word.
fn drawable_glyph(_font: &Font, bt: &TouchButton) -> String {
    let word = match bt.glyph.as_str() {
        "◆" => "Dial",
        "≡" => "Menu",
        "↑↑" => "Jump",
        "⚔" => "Hit",
        "☺" => "F",
        "↑" => "Up",
        "↓" => "Dn",
        "−" => "-",
        "⏎" => "Ok",
        "✕" => "X",
        "✓" => "Go",
        g => g,
    };
    word.to_string()
}

fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Keys;
    impl Bindings for Keys {
        fn binding(&self, a: &str) -> Option<String> {
            Some(
                match a {
                    "MoveForwards" => "KeyW",
                    "MoveBackwards" => "KeyS",
                    "MoveLeft" => "KeyA",
                    "MoveRight" => "KeyD",
                    "Run" => "ShiftLeft",
                    "Jump" => "ShiftLeft+KeyJ",
                    "Escape" => "Escape",
                    "ReadyWeapon" => "KeyZ",
                    _ => return None,
                }
                .into(),
            )
        }
        fn secondary_binding(&self, _: &str) -> Option<String> {
            None
        }
        fn axis_binding(&self, _: &str) -> Option<String> {
            None
        }
        fn joystick_ui(&self, _: &str) -> Option<String> {
            None
        }
    }

    fn frame() -> TouchFrame {
        TouchFrame { width: 800.0, height: 400.0, stick_runs: true, ..Default::default() }
    }

    #[test]
    fn a_drag_looks_a_held_drag_swipes_a_still_touch_taps() {
        let mut g = GestureRecognizer::default();
        g.begin(0.0, 0.0, 0.0);
        assert!(g.move_to(5.0, 0.0, 10.0, false).is_empty());
        assert_eq!(g.move_to(13.0, 0.0, 20.0, false), [Gesture::Look { dx: 13.0, dy: 0.0 }]);
        g.begin(0.0, 0.0, 0.0);
        assert_eq!(g.move_to(20.0, 0.0, 200.0, false), [Gesture::Swipe { dx: 20.0, dy: 0.0, held: true }]);
        assert_eq!(g.end(300.0), [Gesture::Swipe { dx: 0.0, dy: 0.0, held: false }]);
        g.begin(4.0, 5.0, 0.0);
        assert_eq!(g.end(100.0), [Gesture::Tap { x: 4.0, y: 5.0 }]);
        g.begin(4.0, 5.0, 0.0);
        assert!(g.end(400.0).is_empty());
    }

    #[test]
    fn the_stick_holds_a_shared_key_while_a_button_lets_go() {
        let mut m = TouchMapper::new(TouchConfig::default());
        let f = frame();
        m.touch_start(&Keys, &f, 1, 100.0, 300.0, 0.0);
        let out = m.touch_move(&Keys, &f, 1, 100.0, 300.0 - 56.0, 50.0);
        assert!(out.contains(&InputRequest::KeyDown("KeyW".into())));
        assert!(out.contains(&InputRequest::KeyDown("ShiftLeft".into())));
        assert_eq!(m.axes(), Some((0.0, 1.0)));
        // Jump is ShiftLeft+KeyJ: lifting it keeps the stick's Run down
        let jump = m.buttons(&f).into_iter().find(|b| b.glyph == "↑↑").unwrap();
        let (jx, jy) = (jump.rect[0] + 2.0, jump.rect[1] + 2.0);
        let out = m.touch_start(&Keys, &f, 2, jx, jy, 60.0);
        assert!(out.contains(&InputRequest::KeyDown("KeyJ".into())));
        let out = m.touch_end(&Keys, &f, 2, 80.0, false);
        assert_eq!(
            out,
            [InputRequest::KeyUp("KeyJ".into()), InputRequest::TouchHeld { action: "Jump".into(), down: false }]
        );
        let out = m.touch_end(&Keys, &f, 1, 90.0, false);
        assert!(out.contains(&InputRequest::KeyUp("ShiftLeft".into())));
        assert!(m.held().is_empty());
    }

    #[test]
    fn each_finger_lifts_its_own_button() {
        let mut m = TouchMapper::new(TouchConfig::default());
        let f = frame();
        let at = |glyph: &str| {
            let r = m.buttons(&f).into_iter().find(|b| b.glyph == glyph).unwrap().rect;
            (r[0] + 2.0, r[1] + 2.0)
        };
        let (j, z) = (at("↑↑"), at("Z"));
        m.touch_start(&Keys, &f, 1, j.0, j.1, 0.0);
        let out = m.touch_start(&Keys, &f, 2, z.0, z.1, 10.0);
        assert!(out.contains(&InputRequest::TouchHeld { action: "ReadyWeapon".into(), down: true }));
        let out = m.touch_end(&Keys, &f, 1, 20.0, false);
        assert!(out.contains(&InputRequest::KeyUp("KeyJ".into())));
        assert!(!out.contains(&InputRequest::KeyUp("KeyZ".into())));
        let out = m.touch_end(&Keys, &f, 2, 30.0, false);
        assert!(out.contains(&InputRequest::KeyUp("KeyZ".into())));
        assert!(m.held().is_empty());
    }

    #[test]
    fn the_pause_drops_the_look_and_lets_a_swipe_go() {
        let mut m = TouchMapper::new(TouchConfig::default());
        let mut f = frame();
        m.touch_start(&Keys, &f, 7, 600.0, 200.0, 0.0);
        let out = m.touch_move(&Keys, &f, 7, 640.0, 200.0, 200.0);
        assert!(matches!(out.last(), Some(InputRequest::Attack { held: true, .. })));
        f.paused = true;
        let out = m.touch_move(&Keys, &f, 7, 650.0, 200.0, 210.0);
        assert_eq!(out, [InputRequest::Attack { dx: 0.0, dy: 0.0, held: false, repeat: false }]);
    }

    #[test]
    fn pure_halves() {
        assert_eq!(touch_door("?a=1&touch=on"), Some(true));
        assert_eq!(touch_door("?xtouch=on"), None);
        assert!(!is_touch_device("", true, Some((false, true, false))));
        assert_eq!(analog_axes(0.0, -56.0, 56.0, 0.25), (0.0, 1.0, 1.0));
        assert_eq!(analog_axes(10.0, 0.0, 56.0, 0.25), (0.0, 0.0, 0.0));
        assert_eq!(attack_stroke(0.0), (28.0, -28.0));
        assert_eq!(next_touch_button("SignatureTechnique", 1), "none");
        assert_eq!(touch_corner_max(), 16.0 + 3.0 * 84.0 + 76.0 + 60.0 - 12.0);
    }
}
