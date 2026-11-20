//! `src/ui/joystickControlsWindow.js`: the JOYSTICK popup over the controls grid (DFU's
//! DaggerfallJoystickControlsWindow). Four axis rows with their invert boxes, four UI-button rows, four sliders and
//! the enable box. The staged bindings and the duplicate check are the caller's ([`JoyState`]); the sliders and boxes
//! live here between [`JoySettings`] in and [`JoystickControlsWindow::values`] out.

use dfo_ui::controls::{INTERNAL_DUPE_COLOR, MULTIPLE_ASSIGNMENTS};
use dfo_ui::msgbox::{layout_message_box, BoxRow, MsgBoxArt};
use dfo_ui::native::native_metrics;
use dfo_ui::text::Font;
use dfo_ui::Quads;

use super::mouse::prompt;
use super::popup::*;
use super::slider::Slider;

pub const TITLE: &str = "Configure Joystick Controls";

/// (action, face, x, y, invert box x, invert box y).
pub const AXIS_ROWS: [(&str, &str, f64, f64, f64, f64); 4] = [
    ("MovementHorizontal", "Movement H.", 20.0, 40.0, 63.0, 60.0),
    ("MovementVertical", "Movement V.", 20.0, 80.0, 63.0, 100.0),
    ("CameraHorizontal", "Camera H.", 115.0, 40.0, 158.0, 60.0),
    ("CameraVertical", "Camera V.", 115.0, 80.0, 158.0, 100.0),
];
pub const INVERT: &str = "Invert";

/// (action, face, x, y).
pub const UI_ROWS: [(&str, &str, f64, f64); 4] = [
    ("LeftClick", "Left-Click", 210.0, 40.0),
    ("MiddleClick", "Middle-Click", 210.0, 60.0),
    ("RightClick", "Right-Click", 210.0, 80.0),
    ("Back", "Back", 210.0, 100.0),
];

/// (label, x, y, min, max), in [`JoySettings::sliders`] order: look, cursor, movement threshold, deadzone.
pub const JOY_SLIDERS: [(&str, f64, f64, f64, f64); 4] = [
    ("Look Sensitivity", 15.0, 120.0, 0.1, 4.0),
    ("UI Mouse Sensitivity", 115.0, 120.0, 0.1, 5.0),
    ("Maximum Movement Threshold", 215.0, 120.0, 0.0, 1.0),
    ("Deadzone", 15.0, 140.0, 0.0, 0.9),
];

pub const ENABLE_BOX: (&str, f64, f64) = ("Enable Controller", 20.0, 20.0);

/// The staged joystick bindings, read through the caller's store.
pub trait JoyState {
    /// An axis row's staged axis name, or a UI row's `buttonText`; empty when unbound.
    fn label(&self, action: &str) -> String;
    /// The row's staged binding is one of the duplicates.
    fn dupe(&self, action: &str) -> bool;
    /// No duplicates: CONTINUE and Escape may close.
    fn dupes_ok(&self) -> bool;
}

/// The stored values the window opens on.
#[derive(Debug, Clone, PartialEq)]
pub struct JoySettings {
    pub enable: bool,
    pub sliders: [f64; 4],
    /// Per axis row.
    pub invert: [bool; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub enum JoyIntent {
    None,
    /// ButtonClick, nothing else.
    Click,
    /// A captured key: stage it (an axis row takes the axis the key names, a UI row refuses an axis already bound;
    /// call [`JoystickControlsWindow::start_capture`] again to keep waiting).
    Bind {
        action: &'static str,
        code: String,
        axis: bool,
    },
    /// The enable box flipped: the JS stores it at once.
    Enable(bool),
    /// ButtonClick and back to the grid; the caller stores [`JoystickControlsWindow::values`].
    Close,
}

pub struct JoystickControlsWindow {
    pub sliders: [Slider; 4],
    pub enable: bool,
    pub invert: [bool; 4],
    capture: Option<(&'static str, bool)>,
    multiple: bool,
    drag: Option<Drag>,
    mouse: (f64, f64),
    /// The enable and invert labels' widths and the glyph height, from the first draw.
    check_w: Option<(f64, f64, f64)>,
}

impl JoystickControlsWindow {
    pub fn new(s: &JoySettings) -> Self {
        JoystickControlsWindow {
            sliders: std::array::from_fn(|i| {
                let (_, _, _, min, max) = JOY_SLIDERS[i];
                Slider::float(min, max, s.sliders[i])
            }),
            enable: s.enable,
            invert: s.invert,
            capture: None,
            multiple: false,
            drag: None,
            mouse: (0.0, 0.0),
            check_w: None,
        }
    }

    /// `onPop`: what the window hands back to the staged settings.
    pub fn values(&self) -> JoySettings {
        JoySettings { enable: self.enable, sliders: self.sliders.each_ref().map(|s| s.get()), invert: self.invert }
    }

    pub fn start_capture(&mut self, action: &'static str, axis: bool) {
        self.capture = Some((action, axis));
    }

    pub fn capturing(&self) -> Option<(&'static str, bool)> {
        self.capture
    }

    /// `allowCancel`.
    fn may_close(&self, s: &dyn JoyState) -> bool {
        s.dupes_ok() && self.capture.is_none()
    }

    /// The Back binding pressed in play (`tick(dt, back)`): the multiple-assignments box when the window may not close.
    pub fn back(&mut self, s: &dyn JoyState) {
        if !self.may_close(s) && self.capture.is_none() {
            self.multiple = true;
        }
    }

    pub fn key_down(&mut self, s: &dyn JoyState, code: &str) -> JoyIntent {
        if self.multiple {
            self.multiple = false;
            return JoyIntent::None;
        }
        if let Some((action, axis)) = self.capture.take() {
            return JoyIntent::Bind { action, code: code.into(), axis };
        }
        if code == "Escape" {
            if !self.may_close(s) {
                self.multiple = true;
                return JoyIntent::None;
            }
            return JoyIntent::Close;
        }
        JoyIntent::None
    }

    pub fn hover(&mut self, vx: f64, vy: f64) {
        self.mouse = (vx, vy);
    }

    pub fn drag(&mut self, vx: f64) {
        if let Some(d) = self.drag {
            self.sliders[d.id].drag(SLIDER_W, vx - d.from_x, d.from_index);
        }
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    pub fn wheel(&mut self, dir: i32) {
        if self.capture.is_some() || self.multiple {
            return;
        }
        let (vx, vy) = self.mouse;
        if let Some(i) = JOY_SLIDERS.iter().position(|(_, x, y, ..)| in_rect(to_native(trough_rect(*x, *y)), vx, vy)) {
            self.sliders[i].scroll(dir);
        }
    }

    pub fn click(&mut self, s: &dyn JoyState, vx: f64, vy: f64) -> JoyIntent {
        if self.capture.is_some() {
            return JoyIntent::None;
        }
        if self.multiple {
            self.multiple = false;
            return JoyIntent::None;
        }
        let hit = |x: f64, y: f64| in_rect(to_native(row_button_rect(x, y)), vx, vy);
        if let Some((action, ..)) = AXIS_ROWS.iter().find(|r| hit(r.2, r.3)) {
            self.capture = Some((action, true));
            return JoyIntent::Click;
        }
        if let Some((action, ..)) = UI_ROWS.iter().find(|r| hit(r.2, r.3)) {
            self.capture = Some((action, false));
            return JoyIntent::Click;
        }
        for (i, (_, x, y, ..)) in JOY_SLIDERS.iter().enumerate() {
            let r = to_native(trough_rect(*x, *y));
            if in_rect(r, vx, vy) {
                self.drag = slider_press(&mut self.sliders[i], i, r, vx);
                return JoyIntent::None;
            }
        }
        let (ew, iw, gh) = self.check_w.map_or((None, None, 0.0), |(e, i, g)| (Some(e), Some(i), g));
        let (_, ex, ey) = ENABLE_BOX;
        if in_rect(to_native(check_rect(ex, ey, ew, gh)), vx, vy) {
            self.enable = !self.enable;
            return JoyIntent::Enable(self.enable);
        }
        if let Some(i) = AXIS_ROWS.iter().position(|r| in_rect(to_native(check_rect(r.4, r.5, iw, gh)), vx, vy)) {
            self.invert[i] = !self.invert[i];
            return JoyIntent::None;
        }
        if in_rect(to_native(CONTINUE_RECT), vx, vy) {
            if !self.may_close(s) {
                self.multiple = true;
                return JoyIntent::Click;
            }
            return JoyIntent::Close;
        }
        JoyIntent::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn JoyState, width: f64, height: f64, font: &Font, boxes: &MsgBoxArt) {
        let pen = Pen { m: native_metrics(width, height), font };
        self.check_w = Some((pen.w(ENABLE_BOX.0), pen.w(INVERT), pen.glyph_h()));
        pen.frame(out, width, height, TITLE);
        let rows = AXIS_ROWS.iter().map(|r| (r.0, r.1, r.2, r.3)).chain(UI_ROWS);
        for (action, face, x, y) in rows {
            let label = if self.capture.is_some_and(|c| c.0 == action) { String::new() } else { s.label(action) };
            let color = if s.dupe(action) { INTERNAL_DUPE_COLOR } else { TEXT_COLOR };
            pen.row(out, x, y, face, &label, color);
        }
        pen.check(out, ENABLE_BOX.1, ENABLE_BOX.2, ENABLE_BOX.0, self.enable);
        for (i, r) in AXIS_ROWS.iter().enumerate() {
            pen.check(out, r.4, r.5, INVERT, self.invert[i]);
        }
        for (i, (label, x, y, ..)) in JOY_SLIDERS.iter().enumerate() {
            pen.slider(out, *x, *y, label, &self.sliders[i]);
        }
        if let Some((_, axis)) = self.capture {
            let said = if axis { "Move an axis..." } else { "Press a key..." };
            pen.put(out, said, 4.0, MOUSE_PANEL[3] - 12.0, TEXT_COLOR);
        }
        // shortcut: no tooltip on an elongated key face (src/ui/toolTip.js is not ported), add it with the tooltip port.
        if self.multiple {
            let b = layout_message_box(font, vec![BoxRow::centred(MULTIPLE_ASSIGNMENTS)], &[]);
            prompt(out, boxes, &pen, &b);
        }
    }
}
