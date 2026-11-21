//! `src/ui/mouseControlsWindow.js`: the ADVANCED popup over the controls grid (DFU's DaggerfallUnityMouseControlsWindow).
//! Five key rows, four sliders, five checkboxes and the attack-threshold field. The keys are staged in the grid's own
//! dicts, so the rows read them through dfo-ui's [`ControlsState`] and answer with [`ControlsIntent`]. The other values
//! live here until the caller saves them: it seeds them with [`MouseSettings`] and reads [`MouseControlsWindow::values`].

use dfo_ui::controls::{
    ControlsIntent, ControlsState, KeyTint, CROSS_DUPE_COLOR, INTERNAL_DUPE_COLOR, SHARED_KEY_COLOR,
};
use dfo_ui::msgbox::{
    draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    DEFAULT_HIGHLIGHT_COLOR,
};
use dfo_ui::native::native_metrics;
use dfo_ui::text::{draw_text, Font};
use dfo_ui::Quads;

use super::popup::*;
use super::slider::Slider;
use crate::shortcuts::hotkey_hit;

/// The rows drawn, less the hidden ToggleConsole: (action, face, x, y).
pub const KEYBIND_ROWS: [(&str, &str, f64, f64); 5] = [
    ("Escape", "Escape", 20.0, 20.0),
    ("AutoRun", "AutoRun", 20.0, 40.0),
    ("PrintScreen", "Screenshot", 115.0, 40.0),
    ("QuickSave", "QuickSave", 210.0, 20.0),
    ("QuickLoad", "QuickLoad", 210.0, 40.0),
];

pub const SMOOTHING_FACTORS: [f64; 6] = [0.0, 0.3, 0.4, 0.5, 0.6, 0.7];
pub const SMOOTHING_STRENGTHS: [&str; 6] = ["None", "Lowest", "Low", "Medium", "High", "Highest"];
pub const WEAPON_SWING_MODES: [&str; 3] = ["Vanilla", "Click", "Hold"];
pub const MELEE_DETECTION_MODES: [&str; 2] = ["Performance", "Quality"];
pub const SENSITIVITY_RANGE: [f64; 2] = [0.1, 16.0];
pub const THRESHOLD_RANGE: [f64; 2] = [0.001, 1.0];

/// The sliders in [`MouseControlsWindow::sliders`] order: (label, x, y).
pub const SLIDERS: [(&str, f64, f64); 4] = [
    ("Mouse Look Smoothing", 150.0, 70.0),
    ("Mouse Look Sensitivity", 20.0, 70.0),
    ("Weapon Swing Mode", 150.0, 90.0),
    ("Hit Detection", 20.0, 145.0),
];

/// The checkboxes in [`MouseSettings::checks`] order: (label, x, y). They are InvertMouseVertical,
/// MovementAcceleration, BowDrawback, ToggleSneak and MeleeAttackFriendlyProtection.
pub const CHECKBOXES: [(&str, f64, f64); 5] = [
    ("Invert Look-Y", 20.0, 120.0),
    ("Movement Acceleration", 20.0, 130.0),
    ("Bows - draw and release", 150.0, 120.0),
    ("Toggle Sneak", 150.0, 130.0),
    ("Protect Friendlies and Neutrals", 150.0, 145.0),
];

pub const THRESHOLD_LABEL: &str = "Mouse Weapon Attack Threshold";
pub const THRESHOLD_AT: [f64; 2] = [20.0, 90.0];
/// The field, from [`THRESHOLD_AT`].
pub const THRESHOLD_BOX: [f64; 4] = [0.0, 10.0, 30.0, 6.0];
pub const THRESHOLD_MAX_CHARS: usize = 5;
pub const TITLE: &str = "Configure Advanced Controls";

/// `GetMouseLookSmoothingStrength`: the index of an exact factor, else None's 0.
pub fn smoothing_strength(factor: f64) -> usize {
    SMOOTHING_FACTORS.iter().position(|f| *f == factor).unwrap_or(0)
}

/// C#'s `float.TryParse` over what a five-character field holds: a sign, digits with a point, an exponent.
pub fn try_parse_float(text: &str) -> Option<f64> {
    let s = text.trim();
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (mant, exp) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    let mant_ok = digits(int) && digits(frac) && (!int.is_empty() || (mant.contains('.') && !frac.is_empty()));
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && digits(e)
    });
    if !mant_ok || !exp_ok {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The stored values the window opens on (Setup's reads; the caller clamps them as the settings getters do).
#[derive(Debug, Clone, PartialEq)]
pub struct MouseSettings {
    pub smoothing_factor: f64,
    pub sensitivity: f64,
    pub swing_mode: usize,
    pub melee_detection: usize,
    pub checks: [bool; 5],
    pub threshold: f64,
}

/// OnUpdateValues' writes: the caller stores them when the grid saves. `threshold` is none when the field does not
/// parse, and then nothing is written for it.
#[derive(Debug, Clone, PartialEq)]
pub struct MouseValues {
    pub sensitivity: f64,
    pub smoothing_factor: f64,
    pub swing_mode: usize,
    pub melee_detection: usize,
    pub checks: [bool; 5],
    pub threshold: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
enum Top {
    Remove(&'static str),
    Replace { action: &'static str, code: String, rows: Vec<String>, can_share: bool },
}

pub struct MouseControlsWindow {
    /// Smoothing, sensitivity, swing mode, hit detection.
    pub sliders: [Slider; 4],
    pub checks: [bool; 5],
    /// What the player typed; empty shows `threshold_default`.
    pub threshold: String,
    pub threshold_default: String,
    pub focus: bool,
    capture: Option<&'static str>,
    top: Option<Top>,
    boxed: Option<BoxLayout>,
    drag: Option<Drag>,
    mouse: (f64, f64),
    /// The checkbox labels' widths and the glyph height, measured by the first draw.
    check_w: Option<([f64; 5], f64)>,
}

impl MouseControlsWindow {
    pub fn new(s: &MouseSettings) -> Self {
        MouseControlsWindow {
            sliders: [
                Slider::choices(&SMOOTHING_STRENGTHS, smoothing_strength(s.smoothing_factor)),
                Slider::float(SENSITIVITY_RANGE[0], SENSITIVITY_RANGE[1], s.sensitivity),
                Slider::choices(&WEAPON_SWING_MODES, s.swing_mode),
                Slider::choices(&MELEE_DETECTION_MODES, s.melee_detection),
            ],
            checks: s.checks,
            threshold: String::new(),
            threshold_default: format_js_number(s.threshold),
            focus: false,
            capture: None,
            top: None,
            boxed: None,
            drag: None,
            mouse: (0.0, 0.0),
            check_w: None,
        }
    }

    pub fn capturing(&self) -> Option<&'static str> {
        self.capture
    }

    /// The caller found other holders of a captured key: ask whether to replace them (`replacePromptRows`).
    pub fn ask_replace(&mut self, action: &'static str, code: String, rows: Vec<String>, can_share: bool) {
        self.top = Some(Top::Replace { action, code, rows, can_share });
    }

    /// `applyValues`.
    pub fn values(&self) -> MouseValues {
        let threshold = try_parse_float(&self.threshold).map(|v| v.clamp(THRESHOLD_RANGE[0], THRESHOLD_RANGE[1]));
        MouseValues {
            smoothing_factor: SMOOTHING_FACTORS[self.sliders[0].index.min(5)],
            sensitivity: self.sliders[1].get(),
            swing_mode: self.sliders[2].index,
            melee_detection: self.sliders[3].index,
            checks: self.checks,
            threshold,
        }
    }

    /// A key's down edge. `code` is the combo the grid's capture law forms; `ch` the typed character, if any. Every
    /// answer but `None` plays ButtonClick, except `Bind`.
    pub fn key_down(
        &mut self,
        _s: &dyn ControlsState,
        code: &str,
        mods: u32,
        ch: Option<char>,
        repeat: bool,
    ) -> ControlsIntent {
        if let Some(action) = self.capture.take() {
            return ControlsIntent::Bind { action, code: code.into() };
        }
        if self.top.is_some() && repeat {
            return ControlsIntent::None;
        }
        let answer = if hotkey_hit("Yes", code, mods) {
            Some(true)
        } else if hotkey_hit("No", code, mods) {
            Some(false)
        } else {
            None
        };
        if self.top.is_some() {
            return self.answer(answer, code);
        }
        if self.focus {
            match code {
                "Enter" | "NumpadEnter" | "Escape" => self.focus = false,
                "Backspace" => {
                    self.threshold.pop();
                }
                _ => {
                    let plain = mods & (crate::shortcuts::m::CTRL) == 0;
                    if let Some(c) = ch.filter(|_| plain && self.threshold.chars().count() < THRESHOLD_MAX_CHARS) {
                        self.threshold.push(c);
                    }
                }
            }
            return ControlsIntent::None;
        }
        if code == "Escape" {
            return ControlsIntent::Close;
        }
        ControlsIntent::None
    }

    fn answer(&mut self, answer: Option<bool>, code: &str) -> ControlsIntent {
        let Some(top) = self.top.take() else { return ControlsIntent::None };
        let out = match (&top, answer) {
            (Top::Replace { action, code: c, .. }, Some(true)) => ControlsIntent::Replace { action, code: c.clone() },
            (Top::Replace { action, code: c, can_share: true, .. }, None) if code == "KeyB" => {
                ControlsIntent::Share { action, code: c.clone() }
            }
            (Top::Remove(a), Some(true)) => ControlsIntent::Remove(a),
            _ => ControlsIntent::None,
        };
        if answer.is_none() && code != "Escape" && out == ControlsIntent::None {
            self.top = Some(top);
        }
        out
    }

    pub fn hover(&mut self, vx: f64, vy: f64) {
        self.mouse = (vx, vy);
    }

    /// The thumb follows the pointer while a drag holds.
    pub fn drag(&mut self, vx: f64) {
        if let Some(d) = self.drag {
            self.sliders[d.id].drag(SLIDER_W, vx - d.from_x, d.from_index);
        }
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    /// One unit a notch on the slider under the last hovered point.
    pub fn wheel(&mut self, dir: i32) {
        if self.capture.is_some() || self.top.is_some() {
            return;
        }
        let (vx, vy) = self.mouse;
        if let Some(i) = SLIDERS.iter().position(|(_, x, y)| in_rect(to_native(trough_rect(*x, *y)), vx, vy)) {
            self.sliders[i].scroll(dir);
        }
    }

    /// A press at virtual `(vx, vy)`; `right` asks to remove a row's key, `mouse_code` is the button's binding name
    /// while a capture waits.
    pub fn click(&mut self, s: &dyn ControlsState, vx: f64, vy: f64, right: bool, mouse_code: &str) -> ControlsIntent {
        if let Some(action) = self.capture.take() {
            return ControlsIntent::Bind { action, code: mouse_code.into() };
        }
        if self.top.is_some() {
            let Some(b) = &self.boxed else {
                self.top = None;
                return ControlsIntent::None;
            };
            return match message_box_hit(b, vx, vy) {
                Some(MbButton::Yes) => self.answer(Some(true), ""),
                Some(MbButton::No) => self.answer(Some(false), ""),
                _ => ControlsIntent::None,
            };
        }
        if let Some((action, ..)) =
            KEYBIND_ROWS.iter().find(|(_, _, x, y)| in_rect(to_native(row_button_rect(*x, *y)), vx, vy))
        {
            if !right {
                self.capture = Some(action);
            } else if s.is_bound(action) {
                self.top = Some(Top::Remove(action));
            }
            return ControlsIntent::Click;
        }
        if right {
            return ControlsIntent::None;
        }
        for (i, (_, x, y)) in SLIDERS.iter().enumerate() {
            let r = to_native(trough_rect(*x, *y));
            if in_rect(r, vx, vy) {
                self.drag = slider_press(&mut self.sliders[i], i, r, vx);
                return ControlsIntent::None;
            }
        }
        let (widths, gh) = self.check_w.map_or((None, 0.0), |(w, gh)| (Some(w), gh));
        for (i, (_, x, y)) in CHECKBOXES.iter().enumerate() {
            if in_rect(to_native(check_rect(*x, *y, widths.map(|w| w[i]), gh)), vx, vy) {
                self.checks[i] = !self.checks[i];
                return ControlsIntent::None;
            }
        }
        let [tx, ty] = THRESHOLD_AT;
        let [bx, by, bw, bh] = THRESHOLD_BOX;
        if in_rect(to_native([tx + bx, ty + by, bw, bh]), vx, vy) {
            self.focus = true;
            return ControlsIntent::None;
        }
        self.focus = false;
        if in_rect(to_native(CONTINUE_RECT), vx, vy) {
            return ControlsIntent::Close;
        }
        ControlsIntent::None
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn ControlsState,
        width: f64,
        height: f64,
        font: &Font,
        boxes: &MsgBoxArt,
    ) {
        let pen = Pen { m: native_metrics(width, height), font };
        self.check_w = Some((CHECKBOXES.map(|(l, ..)| pen.w(l)), pen.glyph_h()));
        pen.frame(out, width, height, TITLE);
        for (action, face, x, y) in KEYBIND_ROWS {
            let label = if self.capture == Some(action) { String::new() } else { s.label(action) };
            pen.row(out, x, y, face, &label, tint_color(s.tint(action)));
        }
        for (i, (label, x, y)) in SLIDERS.iter().enumerate() {
            pen.slider(out, *x, *y, label, &self.sliders[i]);
        }
        for (i, (label, x, y)) in CHECKBOXES.iter().enumerate() {
            pen.check(out, *x, *y, label, self.checks[i]);
        }
        let [tx, ty] = THRESHOLD_AT;
        pen.put(out, THRESHOLD_LABEL, tx, ty, TEXT_COLOR);
        let [bx, by, bw, bh] = THRESHOLD_BOX;
        pen.outline(out, [tx + bx, ty + by, bw, bh], WHITE);
        let shown = if self.threshold.is_empty() { &self.threshold_default } else { &self.threshold };
        pen.put(out, shown, tx + bx + 1.0, ty + by, WHITE);
        if self.capture.is_some() {
            pen.put(out, "Press a key...", 4.0, MOUSE_PANEL[3] - 12.0, TEXT_COLOR);
        }
        // shortcut: no tooltip on an elongated key face (src/ui/toolTip.js is not ported), add it with the tooltip port.
        self.boxed = self.top.as_ref().map(|t| {
            let rows = match t {
                Top::Remove(a) => s.remove_rows(a),
                Top::Replace { rows, .. } => rows.clone(),
            };
            let b = layout_message_box(
                font,
                rows.into_iter().map(BoxRow::centred).collect(),
                &[MbButton::Yes, MbButton::No],
            );
            prompt(out, boxes, &pen, &b);
            b
        });
    }
}

/// A prompt box, or its rows as plain text when the box art is missing.
pub fn prompt(out: &mut Quads, boxes: &MsgBoxArt, pen: &Pen, b: &BoxLayout) {
    let m = pen.m;
    if boxes.slices.len() >= 9 {
        draw_message_box(out, boxes, m, pen.font, b, None, DEFAULT_HIGHLIGHT_COLOR);
        return;
    }
    for (i, r) in b.rows.iter().enumerate() {
        draw_text(out, pen.font, &r.text, m.ox + 20.0 * m.s, m.oy + (20.0 + i as f64 * 10.0) * m.s, m.s, TEXT_COLOR);
    }
}

pub fn tint_color(t: KeyTint) -> [f64; 4] {
    match t {
        KeyTint::Internal => INTERNAL_DUPE_COLOR,
        KeyTint::Cross => CROSS_DUPE_COLOR,
        KeyTint::Shared => SHARED_KEY_COLOR,
        KeyTint::Plain => TEXT_COLOR,
    }
}

/// JS `String(number)` for the plain decimals a setting holds.
fn format_js_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e21 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}
