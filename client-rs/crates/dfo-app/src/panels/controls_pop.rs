//! The Controls window's two child popups (uib-panesb): the mouse grid (ADVANCED, src/ui/mouseControlsWindow.js) and the
//! joystick grid (JOYSTICK, src/ui/joystickControlsWindow.js). They sit over the Controls window, work on its staged
//! bindings, and store their values in the player's settings when they close (`applyValues`).

use dfo_audio::cues::Cue;
use dfo_ui::controls::ControlsIntent;
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_panes::classic::joystick::{JoyIntent, JoySettings, JoyState, JoystickControlsWindow};
use dfo_ui_panes::classic::mouse::{MouseControlsWindow, MouseSettings};

use crate::bindings::{button_text, Staged};
use crate::store::Store;

/// The Store keys the mouse grid's five boxes write, in `CHECKBOXES` order.
const MOUSE_CHECKS: [&str; 5] = [
    "Controls/InvertMouseVertical",
    "Controls/MovementAcceleration",
    "Controls/BowDrawback",
    "Controls/ToggleSneak",
    "MeleeAttacks/MeleeAttackFriendlyProtection",
];
/// The joystick grid's four sliders' keys, in `SLIDERS` order.
const JOY_SLIDERS: [&str; 4] = [
    "Controls/JoystickLookSensitivity",
    "Controls/JoystickCursorSensitivity",
    "Controls/JoystickMovementThreshold",
    "Controls/JoystickDeadzone",
];

pub enum Pop {
    Mouse(Box<MouseControlsWindow>),
    Joy(Box<JoystickControlsWindow>),
}

/// What a popup's input asks of the Controls window: whether it closed, and its sounds.
#[derive(Default)]
pub struct PopOut {
    pub done: bool,
    pub sounds: Vec<Cue>,
}

fn float(s: &Store, key: &str, d: f64, lo: f64, hi: f64) -> f64 {
    s.get(key, "").parse::<f64>().unwrap_or(d).clamp(lo, hi)
}

fn int(s: &Store, key: &str, hi: usize) -> usize {
    s.get(key, "0").parse::<usize>().unwrap_or(0).min(hi)
}

fn on(s: &Store, key: &str) -> bool {
    s.get(key, "False") == "True"
}

fn ini(b: bool) -> String {
    if b { "True" } else { "False" }.into()
}

/// The joystick dict is not kept by this client yet: every row reads unbound and nothing clashes.
struct NoJoy;

impl JoyState for NoJoy {
    fn label(&self, _: &str) -> String {
        String::new()
    }
    fn dupe(&self, _: &str) -> bool {
        false
    }
    fn dupes_ok(&self) -> bool {
        true
    }
}

impl Pop {
    /// The mouse grid on the stored values (the settings getters' clamps).
    pub fn mouse(s: &Store) -> Pop {
        Pop::Mouse(Box::new(MouseControlsWindow::new(&MouseSettings {
            smoothing_factor: float(s, "Controls/MouseLookSmoothingFactor", 0.0, 0.0, 0.9),
            sensitivity: float(s, "Controls/MouseLookSensitivity", 1.0, 0.1, 8.0),
            swing_mode: int(s, "Controls/WeaponSwingMode", 2),
            melee_detection: int(s, "MeleeAttacks/MeleeAttackDetection", 2),
            checks: MOUSE_CHECKS.map(|k| on(s, k)),
            threshold: float(s, "Controls/WeaponAttackThreshold", 0.05, 0.001, 1.0),
        })))
    }

    pub fn joy(s: &Store) -> Pop {
        let r = [(0.1, 4.0), (0.1, 5.0), (0.0, 1.0), (0.0, 0.9)];
        let sliders = std::array::from_fn(|i| float(s, JOY_SLIDERS[i], 1.0, r[i].0, r[i].1));
        // shortcut: the axis rows' invert lives in the joystick dict this client does not keep; they open clear.
        Pop::Joy(Box::new(JoystickControlsWindow::new(&JoySettings {
            enable: on(s, "Controls/EnableController"),
            sliders,
            invert: [false; 4],
        })))
    }

    pub fn key(&mut self, staged: &mut Staged, s: &mut Store, code: &str, ch: Option<char>, mods: u32) -> PopOut {
        match self {
            Pop::Mouse(w) => {
                let a = w.key_down(staged, code, mods, ch, false);
                mouse(w, a, staged, s)
            }
            Pop::Joy(w) => {
                let a = w.key_down(&NoJoy, code);
                joy(w, a, s)
            }
        }
    }

    pub fn click(&mut self, staged: &mut Staged, s: &mut Store, x: f64, y: f64, right: bool) -> PopOut {
        match self {
            Pop::Mouse(w) => {
                w.hover(x, y);
                let a = w.click(staged, x, y, right, if right { "Mouse1" } else { "Mouse0" });
                mouse(w, a, staged, s)
            }
            Pop::Joy(w) => {
                w.hover(x, y);
                let a = w.click(&NoJoy, x, y);
                joy(w, a, s)
            }
        }
    }

    /// A press let go: a slider's drag ends.
    pub fn release(&mut self) {
        match self {
            Pop::Mouse(w) => w.release(),
            Pop::Joy(w) => w.release(),
        }
    }

    pub fn wheel(&mut self, dir: i32) {
        match self {
            Pop::Mouse(w) => w.wheel(dir),
            Pop::Joy(w) => w.wheel(dir),
        }
    }

    pub fn draw(&mut self, q: &mut Quads, staged: &Staged, w: f64, h: f64, font: &Font, boxes: &MsgBoxArt) {
        match self {
            Pop::Mouse(m) => m.draw(q, staged, w, h, font, boxes),
            Pop::Joy(j) => j.draw(q, &NoJoy, w, h, font, boxes),
        }
    }
}

/// A mouse grid answer carried out on the staged bindings; every answer but None and Bind clicks.
fn mouse(w: &mut MouseControlsWindow, a: ControlsIntent, staged: &mut Staged, s: &mut Store) -> PopOut {
    let mut out = PopOut::default();
    if !matches!(a, ControlsIntent::None | ControlsIntent::Bind { .. }) {
        out.sounds.push(crate::sound::click());
    }
    match a {
        ControlsIntent::Bind { action, code } => {
            let others = staged.others(action, &code);
            if others.is_empty() {
                staged.bind(action, &code);
            } else {
                let rows =
                    vec![format!("{} is on {}.", button_text(&code, true), others.join(", ")), "Replace it?".into()];
                w.ask_replace(action, code, rows, true);
            }
        }
        ControlsIntent::Remove(action) => staged.remove(action),
        ControlsIntent::Replace { action, code } => staged.replace(action, &code),
        ControlsIntent::Share { action, code } => staged.share(action, &code),
        ControlsIntent::Close => {
            let v = w.values();
            s.set("Controls/MouseLookSensitivity", format!("{:.1}", v.sensitivity));
            s.set("Controls/MouseLookSmoothingFactor", v.smoothing_factor.to_string());
            s.set("Controls/WeaponSwingMode", v.swing_mode.to_string());
            s.set("MeleeAttacks/MeleeAttackDetection", v.melee_detection.to_string());
            for (k, c) in MOUSE_CHECKS.iter().zip(v.checks) {
                s.set(k, ini(c));
            }
            if let Some(t) = v.threshold {
                s.set("Controls/WeaponAttackThreshold", t.to_string());
            }
            s.save();
            out.done = true;
        }
        _ => {}
    }
    out
}

fn joy(w: &mut JoystickControlsWindow, a: JoyIntent, s: &mut Store) -> PopOut {
    let mut out = PopOut::default();
    if matches!(a, JoyIntent::Click | JoyIntent::Close) {
        out.sounds.push(crate::sound::click());
    }
    match a {
        JoyIntent::Enable(on) => {
            s.set("Controls/EnableController", ini(on));
            s.save();
        }
        JoyIntent::Close => {
            let v = w.values();
            s.set("Controls/EnableController", ini(v.enable));
            for (k, x) in JOY_SLIDERS.iter().zip(v.sliders) {
                s.set(k, format!("{x:.1}"));
            }
            s.save();
            out.done = true;
        }
        // shortcut: a captured joystick key has no dict to go in; it is dropped until the client keeps one.
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Bindings;

    #[test]
    fn escape_on_the_mouse_grid_stores_its_values_and_clicks() {
        let mut s = Store::default();
        s.set("Controls/InvertMouseVertical", "True".into());
        let mut staged = Staged::new(&Bindings::defaults());
        let mut p = Pop::mouse(&s);
        s.set("Controls/InvertMouseVertical", "False".into());
        let out = p.key(&mut staged, &mut s, "Escape", None, 0);
        assert!(out.done);
        assert_eq!(out.sounds.len(), 1);
        assert_eq!(s.get("Controls/InvertMouseVertical", ""), "True", "the grid's own box is written back");
    }

    #[test]
    fn escape_on_the_joystick_grid_stores_its_sliders() {
        let mut s = Store::default();
        s.set("Controls/JoystickDeadzone", "0.4".into());
        let mut staged = Staged::new(&Bindings::defaults());
        let mut p = Pop::joy(&s);
        let out = p.key(&mut staged, &mut s, "Escape", None, 0);
        assert!(out.done);
        assert_eq!(s.get("Controls/JoystickDeadzone", ""), "0.4");
    }
}
