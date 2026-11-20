//! The classic controls window, ported from `src/ui/controlsWindow.js` (DFU's DaggerfallControlsWindow): CNFG00I0
//! with CNFG00I1's mouse-look panel, nine groups of 47x7 key buttons, the tab row (Joystick, Advanced, Default,
//! Continue) and the Primary/Secondary toggle.
//!
//! The staged bindings, their duplicate check and the key text are the state's ([`ControlsState`]); the window keeps
//! only its own capture and prompt. A press answers a [`ControlsIntent`]: the caller stages the binding, asks the
//! replace prompt back through [`ControlsWindow::ask_replace`] when another action holds the key, applies and saves
//! on `Close`, and opens the Advanced and Joystick windows (not ported here). Departures: tooltips, mouse-button
//! capture through the caller only (`capture_code`), and the combo gesture is the caller's to spell.

use crate::hud::Art;
use crate::menu::in_rect;
use crate::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use crate::native::{draw_backdrop, draw_img, native_metrics, Metrics, BLACK};
use crate::text::{draw_text, measure_text, Font};
use crate::Quads;

/// The Actions enum's first 40 names, in order (`ACTIONS`); the grid offers `[2, 40)`.
pub const ACTIONS: [&str; 40] = [
    "Escape",
    "ToggleConsole",
    "MoveForwards",
    "MoveBackwards",
    "TurnLeft",
    "MoveLeft",
    "TurnRight",
    "MoveRight",
    "FloatUp",
    "FloatDown",
    "Jump",
    "Crouch",
    "Slide",
    "Run",
    "Rest",
    "Transport",
    "StealMode",
    "GrabMode",
    "InfoMode",
    "TalkMode",
    "CastSpell",
    "RecastSpell",
    "AbortSpell",
    "UseMagicItem",
    "ReadyWeapon",
    "SwingWeapon",
    "SwitchHand",
    "Status",
    "CharacterSheet",
    "Inventory",
    "ActivateCenterObject",
    "ActivateCursor",
    "LookUp",
    "LookDown",
    "CenterView",
    "Sneak",
    "LogBook",
    "NoteBook",
    "AutoMap",
    "TravelMap",
];
/// `HIDDEN_ACTIONS`: rows the grid leaves out.
pub const HIDDEN_ACTIONS: [&str; 2] = ["ToggleConsole", "Slide"];
/// `KEY_GROUPS`: `[start, end)` into [`ACTIONS`] and the group's anchor.
pub const KEY_GROUPS: [(usize, usize, f64, f64); 9] = [
    (2, 8, 57.0, 13.0),
    (8, 14, 164.0, 13.0),
    (14, 20, 270.0, 13.0),
    (20, 24, 102.0, 80.0),
    (24, 27, 102.0, 125.0),
    (27, 30, 102.0, 159.0),
    (30, 32, 270.0, 80.0),
    (32, 36, 270.0, 103.0),
    (36, 40, 270.0, 148.0),
];
pub const KEY_BTN_W: f64 = 47.0;
pub const KEY_BTN_H: f64 = 7.0;
pub const KEY_BTN_STRIDE: f64 = 11.0;
pub const TAB_JOYSTICK: [f64; 4] = [0.0, 190.0, 80.0, 10.0];
pub const TAB_ADVANCED: [f64; 4] = [80.0, 190.0, 80.0, 10.0];
pub const TAB_DEFAULTS: [f64; 4] = [160.0, 190.0, 80.0, 10.0];
pub const TAB_CONTINUE: [f64; 4] = [240.0, 190.0, 80.0, 10.0];
pub const TAB_WHICH_DICT: [f64; 4] = [268.0, 0.0, 50.0, 8.0];
pub const MLOOK_ALT_RECT: [f64; 4] = [152.0, 100.0, 168.0, 45.0];
pub const BASE_IMG: &str = "CNFG00I0.IMG";
pub const MLOOK_IMG: &str = "CNFG00I1.IMG";
const TEXT_COLOR: [f64; 4] = [0.9, 0.9, 0.75, 1.0];
const DIM: [f64; 4] = [0.6, 0.58, 0.5, 1.0];
/// `INTERNAL_DUPE_COLOR`, `CROSS_DUPE_COLOR`, `SHARED_KEY_COLOR`.
pub const INTERNAL_DUPE_COLOR: [f64; 4] = [1.0, 0.0, 0.0, 1.0];
pub const CROSS_DUPE_COLOR: [f64; 4] = [0.0, 0.58, 1.0, 1.0];
pub const SHARED_KEY_COLOR: [f64; 4] = [0.44, 0.81, 0.54, 1.0];

/// One key button: its action and virtual place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyButton {
    pub action: &'static str,
    pub x: f64,
    pub y: f64,
}

/// `gridButtons` without the hidden rows.
pub fn grid_buttons() -> Vec<KeyButton> {
    KEY_GROUPS
        .iter()
        .flat_map(|&(start, end, x, y)| {
            (start..end).map(move |i| KeyButton { action: ACTIONS[i], x, y: y + (i - start) as f64 * KEY_BTN_STRIDE })
        })
        .filter(|b| !HIDDEN_ACTIONS.contains(&b.action))
        .collect()
}

/// How a key's label is coloured by the duplicate check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTint {
    Plain,
    /// A clash inside the shown dict.
    Internal,
    /// A clash across the two dicts.
    Cross,
    /// A key two actions share by choice.
    Shared,
}

/// The staged bindings, read through the caller's controls config.
pub trait ControlsState {
    /// `buttonText` of the shown dict's key for `action`.
    fn label(&self, action: &str) -> String;
    fn tint(&self, action: &str) -> KeyTint;
    fn is_bound(&self, action: &str) -> bool;
    fn using_primary(&self) -> bool;
    /// `checkDuplicates(...).ok`.
    fn dupes_ok(&self) -> bool;
    /// A clash inside the shown dict (switching dicts is refused).
    fn internal_dupes(&self) -> bool;
    /// `removeKeybindPromptRows`.
    fn remove_rows(&self, action: &str) -> Vec<String>;
}

/// What a press asks of the caller. All but `None` play ButtonClick, except `Bind` and `Close` by Escape, which the
/// JS plays only for the click that started them.
#[derive(Debug, Clone, PartialEq)]
pub enum ControlsIntent {
    None,
    /// ButtonClick, nothing else (capture began, a prompt opened).
    Click,
    /// Stage `code` for `action`, or ask [`ControlsWindow::ask_replace`] first when another action holds it.
    Bind {
        action: &'static str,
        code: String,
    },
    /// Yes on the remove prompt: unbind `action`.
    Remove(&'static str),
    /// Yes on the replace prompt.
    Replace {
        action: &'static str,
        code: String,
    },
    /// B on the replace prompt: share the key.
    Share {
        action: &'static str,
        code: String,
    },
    /// Yes on the defaults prompt: reset the registry, save it and re-stage.
    Defaults,
    ToggleDict,
    /// Apply the staged dicts, save, and go back to the pause window.
    Close,
    Joystick,
    Advanced,
}

#[derive(Debug, Clone, PartialEq)]
enum Top {
    Dupes,
    Defaults,
    Remove(&'static str),
    Replace { action: &'static str, code: String, rows: Vec<String>, can_share: bool },
}

/// DaggerfallControlsWindow.
pub struct ControlsWindow {
    pub base: Art,
    pub mlook: Option<Art>,
    buttons: Vec<KeyButton>,
    capture: Option<&'static str>,
    top: Option<Top>,
    boxed: Option<BoxLayout>,
}

/// The prompts' rows (Internal_Strings' fallbacks).
pub const MULTIPLE_ASSIGNMENTS: &str = "You have multiple assignments...";
pub const CONFIRM_DEFAULTS: &str = "Are you sure you want to set default controls?";

impl ControlsWindow {
    pub fn new(base: Art, mlook: Option<Art>) -> Self {
        ControlsWindow { base, mlook, buttons: grid_buttons(), capture: None, top: None, boxed: None }
    }

    /// The action awaiting a key.
    pub fn capturing(&self) -> Option<&'static str> {
        self.capture
    }

    /// The caller found other holders of a captured key: ask whether to replace them. `can_share` offers B.
    pub fn ask_replace(&mut self, action: &'static str, code: String, rows: Vec<String>, can_share: bool) {
        self.top = Some(Top::Replace { action, code, rows, can_share });
    }

    /// A captured key or mouse button (`mouseCode`) lands.
    pub fn capture_code(&mut self, code: &str) -> ControlsIntent {
        match self.capture.take() {
            Some(action) => ControlsIntent::Bind { action, code: code.into() },
            None => ControlsIntent::None,
        }
    }

    /// A key's down edge (`e.code`; `Yes`/`No` are KeyY/KeyN, the prompts' hotkeys).
    pub fn key_down(&mut self, s: &dyn ControlsState, code: &str, repeat: bool) -> ControlsIntent {
        if self.capture.is_some() {
            return self.capture_code(code);
        }
        if self.top.is_some() && repeat {
            return ControlsIntent::None;
        }
        let answer = match code {
            "KeyY" => Some(true),
            "KeyN" => Some(false),
            _ => None,
        };
        self.answer(s, answer, code)
    }

    fn answer(&mut self, s: &dyn ControlsState, answer: Option<bool>, code: &str) -> ControlsIntent {
        let Some(top) = self.top.take() else {
            if code == "Escape" {
                if !s.dupes_ok() {
                    self.top = Some(Top::Dupes);
                    return ControlsIntent::None;
                }
                return ControlsIntent::Close;
            }
            return ControlsIntent::None;
        };
        let keep = answer.is_none() && code != "Escape";
        let out = match (&top, answer) {
            (Top::Replace { action, code: c, .. }, Some(true)) => ControlsIntent::Replace { action, code: c.clone() },
            (Top::Replace { action, code: c, can_share: true, .. }, None) if code == "KeyB" => {
                return ControlsIntent::Share { action, code: c.clone() };
            }
            (Top::Defaults, Some(true)) => ControlsIntent::Defaults,
            (Top::Remove(a), Some(true)) => ControlsIntent::Remove(a),
            (Top::Dupes, _) => return ControlsIntent::None, // any key clears
            _ => ControlsIntent::None,
        };
        if keep {
            self.top = Some(top);
        }
        out
    }

    /// A press at virtual `(vx, vy)`; `right` is the remove gesture, `mouse_code` the button's binding name while a
    /// capture waits.
    pub fn click(&mut self, s: &dyn ControlsState, vx: f64, vy: f64, right: bool, mouse_code: &str) -> ControlsIntent {
        if self.capture.is_some() {
            return self.capture_code(mouse_code);
        }
        if let Some(top) = &self.top {
            if matches!(top, Top::Dupes) {
                self.top = None;
                return ControlsIntent::None;
            }
            return match self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                Some(MbButton::Yes) => self.answer(s, Some(true), ""),
                Some(MbButton::No) => self.answer(s, Some(false), ""),
                _ => ControlsIntent::None,
            };
        }
        if let Some(b) = self.buttons.iter().find(|b| in_rect([b.x, b.y, KEY_BTN_W, KEY_BTN_H], vx, vy)) {
            if right {
                if s.is_bound(b.action) {
                    self.top = Some(Top::Remove(b.action));
                }
            } else {
                self.capture = Some(b.action);
            }
            return ControlsIntent::Click;
        }
        if in_rect(TAB_CONTINUE, vx, vy) {
            if !s.dupes_ok() {
                self.top = Some(Top::Dupes);
                return ControlsIntent::Click;
            }
            return ControlsIntent::Close;
        }
        if in_rect(TAB_DEFAULTS, vx, vy) {
            self.top = Some(Top::Defaults);
            return ControlsIntent::Click;
        }
        if in_rect(TAB_WHICH_DICT, vx, vy) {
            if s.internal_dupes() {
                self.top = Some(Top::Dupes);
                return ControlsIntent::Click;
            }
            return ControlsIntent::ToggleDict;
        }
        if in_rect(TAB_JOYSTICK, vx, vy) {
            return ControlsIntent::Joystick;
        }
        if in_rect(TAB_ADVANCED, vx, vy) {
            return ControlsIntent::Advanced;
        }
        ControlsIntent::None
    }

    fn prompt(&self, s: &dyn ControlsState) -> Option<(Vec<String>, &'static [MbButton])> {
        const YES_NO: &[MbButton] = &[MbButton::Yes, MbButton::No];
        Some(match self.top.as_ref()? {
            Top::Dupes => (vec![MULTIPLE_ASSIGNMENTS.into()], &[]),
            Top::Defaults => (vec![CONFIRM_DEFAULTS.into()], YES_NO),
            Top::Remove(a) => (s.remove_rows(a), YES_NO),
            Top::Replace { rows, .. } => (rows.clone(), YES_NO),
        })
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn ControlsState,
        width: f64,
        height: f64,
        font: &Font,
        boxes: Option<&MsgBoxArt>,
    ) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        draw_img(out, self.base, m, 0.0, 0.0);
        if let Some(a) = self.mlook {
            draw_img(out, a, m, MLOOK_ALT_RECT[0], MLOOK_ALT_RECT[1]);
        }
        for b in &self.buttons {
            let label = if self.capture == Some(b.action) { String::new() } else { s.label(b.action) };
            let color = match s.tint(b.action) {
                KeyTint::Internal => INTERNAL_DUPE_COLOR,
                KeyTint::Cross => CROSS_DUPE_COLOR,
                KeyTint::Shared => SHARED_KEY_COLOR,
                KeyTint::Plain => TEXT_COLOR,
            };
            let lw = measure_text(&font.fnt, &label);
            let x = b.x + crate::msgbox::js_round((KEY_BTN_W - lw) / 2.0);
            draw_text(out, font, &label, m.ox + x * m.s, m.oy + b.y * m.s, m.s, color);
        }
        let which = if s.using_primary() { "PRIMARY" } else { "SECONDARY" };
        let (wx, wy) = (TAB_WHICH_DICT[0] + 2.0, TAB_WHICH_DICT[1] + 1.0);
        draw_text(out, font, which, m.ox + wx * m.s, m.oy + wy * m.s, m.s, DIM);
        if self.capture.is_some() {
            draw_text(out, font, "Press a key...", m.ox + 4.0 * m.s, m.oy + 180.0 * m.s, m.s, TEXT_COLOR);
        }
        self.boxed = None;
        if let Some((rows, buttons)) = self.prompt(s) {
            let b = layout_message_box(font, rows.into_iter().map(BoxRow::centred).collect(), buttons);
            match boxes {
                Some(art) => draw_message_box(out, art, m, font, &b, None, crate::msgbox::DEFAULT_HIGHLIGHT_COLOR),
                None => {
                    for (i, r) in b.rows.iter().enumerate() {
                        let y = m.oy + (20.0 + i as f64 * 10.0) * m.s;
                        draw_text(out, font, &r.text, m.ox + 20.0 * m.s, y, m.s, TEXT_COLOR);
                    }
                }
            }
            self.boxed = Some(b);
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TexId;

    struct S {
        ok: bool,
        internal: bool,
    }
    impl ControlsState for S {
        fn label(&self, a: &str) -> String {
            a[..1].into()
        }
        fn tint(&self, _: &str) -> KeyTint {
            KeyTint::Plain
        }
        fn is_bound(&self, a: &str) -> bool {
            a != "Jump"
        }
        fn using_primary(&self) -> bool {
            true
        }
        fn dupes_ok(&self) -> bool {
            self.ok
        }
        fn internal_dupes(&self) -> bool {
            self.internal
        }
        fn remove_rows(&self, a: &str) -> Vec<String> {
            vec![format!("Remove {a}?")]
        }
    }

    fn win() -> ControlsWindow {
        ControlsWindow::new(Art { tex: TexId(0), w: 320.0, h: 200.0 }, None)
    }

    #[test]
    fn grid_has_thirty_seven_buttons() {
        let g = grid_buttons();
        assert_eq!(g.len(), 37);
        assert_eq!(g[0], KeyButton { action: "MoveForwards", x: 57.0, y: 13.0 });
        assert!(!g.iter().any(|b| b.action == "Slide"));
    }

    #[test]
    fn capture_binds_and_prompts_answer() {
        let s = S { ok: true, internal: false };
        let mut w = win();
        assert_eq!(w.click(&s, 60.0, 15.0, false, "Mouse0"), ControlsIntent::Click);
        assert_eq!(w.capturing(), Some("MoveForwards"));
        assert_eq!(w.key_down(&s, "KeyT", false), ControlsIntent::Bind { action: "MoveForwards", code: "KeyT".into() });
        w.ask_replace("MoveForwards", "KeyT".into(), vec!["T is Jump's".into()], true);
        assert_eq!(w.key_down(&s, "KeyQ", false), ControlsIntent::None); // a stray key keeps the prompt
        assert_eq!(
            w.key_down(&s, "KeyB", false),
            ControlsIntent::Share { action: "MoveForwards", code: "KeyT".into() }
        );
        // right press on an unbound row does nothing but click; on a bound row it asks
        assert_eq!(w.click(&s, 165.0, 13.0 + 2.0 * 11.0 + 1.0, true, ""), ControlsIntent::Click); // Jump, unbound
        assert_eq!(w.key_down(&s, "KeyY", false), ControlsIntent::None);
        w.click(&s, 60.0, 15.0, true, "");
        assert_eq!(w.key_down(&s, "KeyY", false), ControlsIntent::Remove("MoveForwards"));
        assert_eq!(w.click(&s, 165.0, 191.0, false, ""), ControlsIntent::Click);
        assert_eq!(w.key_down(&s, "KeyY", false), ControlsIntent::Defaults);
        assert_eq!(w.key_down(&s, "Escape", false), ControlsIntent::Close);
    }

    #[test]
    fn clashes_hold_the_window() {
        let s = S { ok: false, internal: true };
        let mut w = win();
        assert_eq!(w.click(&s, 245.0, 191.0, false, ""), ControlsIntent::Click);
        assert_eq!(w.key_down(&s, "KeyA", false), ControlsIntent::None); // any key clears the note
        assert_eq!(w.key_down(&s, "Escape", false), ControlsIntent::None);
        assert_eq!(w.click(&s, 0.0, 0.0, false, ""), ControlsIntent::None);
        assert_eq!(w.click(&s, 270.0, 2.0, false, ""), ControlsIntent::Click);
        let s = S { ok: true, internal: false };
        w.click(&s, 0.0, 0.0, false, "");
        assert_eq!(w.click(&s, 270.0, 2.0, false, ""), ControlsIntent::ToggleDict);
        assert_eq!(w.click(&s, 10.0, 195.0, false, ""), ControlsIntent::Joystick);
        assert_eq!(w.click(&s, 90.0, 195.0, false, ""), ControlsIntent::Advanced);
    }
}
