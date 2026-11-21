//! The key bindings: which key or mouse button (the JS's `e.code`, `Mouse0` the left button) each action is on, in
//! the two dicts the controls window switches between (DFU's primary and secondary). The defaults are the rows of
//! src/systems/inputActions.js DEFAULT_BINDINGS for the actions this client has. The controls window edits a staged
//! copy ([`Staged`]); its Close saves it to `bindings.txt` in the config folder and puts it in force.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use dfo_ui::controls::{ControlsState, KeyTint};
use winit::event::MouseButton;

use crate::input::Button;
use crate::store::{read_lines, write_lines};

/// DEFAULT_BINDINGS' rows for this client's actions, in the JS's order.
pub const DEFAULTS: &[(&str, &str)] = &[
    ("Escape", "Escape"),
    ("KeyW", "MoveForwards"),
    ("KeyS", "MoveBackwards"),
    ("KeyA", "MoveLeft"),
    ("KeyD", "MoveRight"),
    ("ArrowLeft", "TurnLeft"),
    ("ArrowRight", "TurnRight"),
    // The professions key (DEFAULT_SHARES shares it with the helm's Less sail, which this client has no helm for yet).
    ("ArrowDown", "Professions"),
    ("PageUp", "FloatUp"),
    ("PageDown", "FloatDown"),
    ("Space", "Jump"),
    ("KeyC", "Crouch"),
    ("ShiftLeft", "Run"),
    ("KeyR", "Rest"),
    ("KeyT", "Transport"),
    ("Backspace", "CastSpell"),
    ("KeyQ", "RecastSpell"),
    ("Backquote", "AbortSpell"),
    ("KeyU", "UseMagicItem"),
    ("KeyZ", "ReadyWeapon"),
    ("Mouse1", "SwingWeapon"),
    ("KeyH", "SwitchHand"),
    ("KeyI", "Status"),
    ("F5", "CharacterSheet"),
    ("F6", "Inventory"),
    ("Mouse0", "ActivateCenterObject"),
    ("Enter", "ActivateCursor"),
    ("Insert", "LookUp"),
    ("Delete", "LookDown"),
    ("Home", "CenterView"),
    ("KeyL", "LogBook"),
    ("KeyN", "NoteBook"),
    ("KeyM", "AutoMap"),
    ("KeyV", "TravelMap"),
    ("F8", "PrintScreen"),
    ("F9", "QuickSave"),
    ("F11", "QuickLoad"),
    ("KeyF", "SocialInteract"),
    ("Digit1", "QuickUse1"),
    ("Digit2", "QuickUse2"),
    ("Digit3", "QuickSpell"),
    ("Digit4", "QuickOffHand"),
    ("KeyE", "Interact"),
    ("Tab", "QuickDial"),
    ("Digit5", "Hotbar5"),
    ("Digit6", "Hotbar6"),
    ("Digit7", "Hotbar7"),
    ("Digit8", "Hotbar8"),
    ("Digit9", "Hotbar9"),
    ("Digit0", "Hotbar10"),
    ("F3", "AutoRun"),
    // The JS ships F1-F4's modes unbound behind its Left Alt mode wheel; this client has no wheel, so the classic
    // F1 stands for Steal. F2 is the saddle panel's, as in the JS (Grab, Info and Talk stay unbound).
    ("F1", "StealMode"),
    ("F2", "SaddlePanel"),
];

/// A button's binding code: winit names its keys by the W3C codes, the JS's `e.code`; the mouse's are `Mouse<n>`.
pub fn code_of(b: Button) -> String {
    match b {
        Button::Key(k) => format!("{k:?}"),
        Button::Mouse(MouseButton::Left) => "Mouse0".into(),
        Button::Mouse(MouseButton::Right) => "Mouse1".into(),
        Button::Mouse(MouseButton::Middle) => "Mouse2".into(),
        Button::Mouse(MouseButton::Back) => "Mouse3".into(),
        Button::Mouse(MouseButton::Forward) => "Mouse4".into(),
        Button::Mouse(MouseButton::Other(n)) => format!("Mouse{n}"),
    }
}

/// One dict: each action's code, and the codes two actions share by choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dict {
    pub keys: BTreeMap<String, String>,
    pub shared: Vec<String>,
}

impl Dict {
    fn holders<'a>(&'a self, code: &str) -> impl Iterator<Item = &'a str> + use<'a> {
        let code = code.to_string();
        self.keys.iter().filter(move |(_, c)| **c == code).map(|(a, _)| a.as_str())
    }
}

/// The two dicts in force.
#[derive(Clone, Debug, PartialEq)]
pub struct Bindings {
    pub dicts: [Dict; 2],
    path: Option<PathBuf>,
}

impl Bindings {
    pub fn defaults() -> Bindings {
        let keys = DEFAULTS.iter().map(|(c, a)| (a.to_string(), c.to_string())).collect();
        Bindings { dicts: [Dict { keys, shared: Vec::new() }, Dict::default()], path: None }
    }

    /// The bindings saved in `dir`, over the defaults (an action the file lacks keeps its default, as
    /// loadOrCreateBindings fills a missing action); the defaults alone with no folder.
    pub fn open(dir: Option<&Path>) -> Bindings {
        let mut b = Bindings::defaults();
        b.path = dir.map(|d| d.join("bindings.txt"));
        if let Some(p) = b.path.as_deref().filter(|p| p.exists()) {
            let mut named = Vec::new();
            for (k, code) in read_lines(p) {
                let Some((d, action)) = k.split_once('.') else { continue };
                let i = usize::from(d == "secondary");
                if i == 0 {
                    named.push(action.to_string());
                }
                match (action, code.as_str()) {
                    ("shared", _) => {
                        b.dicts[i].shared = code.split(',').filter(|c| !c.is_empty()).map(String::from).collect()
                    }
                    (_, "") => {
                        b.dicts[i].keys.remove(action);
                    }
                    _ => {
                        b.dicts[i].keys.insert(action.to_string(), code);
                    }
                }
            }
            // resetDefaults' autofill: a default the file lacks fills only a key no saved action holds (a file that
            // keeps GrabMode on F2 leaves SaddlePanel unbound).
            let d = &mut b.dicts[0];
            let taken: Vec<String> = named.iter().filter_map(|a| d.keys.get(a).cloned()).collect();
            d.keys.retain(|a, c| named.contains(a) || !taken.contains(c));
        }
        b
    }

    /// The defaults, kept where these are kept.
    pub fn reset_defaults(&self) -> Bindings {
        Bindings { path: self.path.clone(), ..Bindings::defaults() }
    }

    /// The actions on `b` in either dict.
    pub fn actions(&self, b: Button) -> Vec<&str> {
        self.code_actions(&code_of(b))
    }

    /// The actions on a binding code in either dict (the pad's and touch's synthetic keys name codes, not keys).
    pub fn code_actions(&self, code: &str) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for a in self.dicts.iter().flat_map(|d| d.holders(code)) {
            if !out.contains(&a) {
                out.push(a);
            }
        }
        out
    }

    pub fn save(&self) {
        let Some(p) = &self.path else { return };
        let mut lines = BTreeMap::new();
        for (i, d) in self.dicts.iter().enumerate() {
            let name = if i == 0 { "primary" } else { "secondary" };
            // An action unbound from its default is written empty, so it stays unbound.
            for (_, a) in DEFAULTS.iter().filter(|_| i == 0) {
                lines.insert(format!("{name}.{a}"), String::new());
            }
            for (a, c) in &d.keys {
                lines.insert(format!("{name}.{a}"), c.clone());
            }
            lines.insert(format!("{name}.shared"), d.shared.join(","));
        }
        if let Err(e) = write_lines(p, &lines) {
            eprintln!("dfo-app: the bindings were not saved ({e})");
        }
    }
}

/// buttonText (src/systems/controlsConfig.js) at its short form: what a key row shows.
pub fn key_label(code: &str) -> String {
    button_text(code, false)
}

/// buttonText: `full` drops the ten-character cap and names the clicks in full, as the tooltips and prompts do.
pub fn button_text(code: &str, full: bool) -> String {
    let classic = match code {
        "AltLeft" => "LALT",
        "AltRight" => "RALT",
        "ControlLeft" => "LCTRL",
        "ControlRight" => "RCTRL",
        "ShiftLeft" => "LSHIFT",
        "ShiftRight" => "RSHIFT",
        "PageUp" => "PG UP",
        "PageDown" => "PG DN",
        "Insert" => "INS",
        "Delete" => "DEL",
        "Backspace" => "BCKSPC",
        "CapsLock" => "CAPS",
        // The JS writes "`", but the classic font's glyph there is a right-pointing triangle.
        "Backquote" => "BACKQUOTE",
        "Minus" => "-",
        "Equal" => "=",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Semicolon" => ";",
        "Quote" => "'",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "Backslash" => "\\",
        "Mouse0" if full => "LEFT CLICK",
        "Mouse1" if full => "RIGHT CLICK",
        "Mouse2" if full => "MIDDLE CLICK",
        "Mouse0" => "L CLICK",
        "Mouse1" => "R CLICK",
        "Mouse2" => "M CLICK",
        _ => "",
    };
    if !classic.is_empty() {
        return classic.into();
    }
    let t = if let Some(d) = code.strip_prefix("Digit") {
        format!("A{d}")
    } else if let Some(p) = code.strip_prefix("Numpad") {
        format!("KPAD{p}")
    } else {
        let key = code.strip_prefix("Key").filter(|k| k.len() == 1);
        key.or_else(|| code.strip_prefix("Arrow")).unwrap_or(code).to_owned()
    };
    // formatButtonText: past ten characters "...", else the camel case split and upper-cased (the classic font).
    if !full && t.chars().count() > 10 {
        return "...".into();
    }
    let mut out = String::new();
    let mut prev_lower = false;
    for c in t.chars() {
        if prev_lower && c.is_ascii_uppercase() {
            out.push(' ');
        }
        prev_lower = c.is_ascii_lowercase();
        out.push(c);
    }
    out.trim().to_uppercase()
}

/// The controls window's working copy and which dict it shows.
#[derive(Clone, Debug)]
pub struct Staged {
    pub b: Bindings,
    pub primary: bool,
}

impl Staged {
    pub fn new(b: &Bindings) -> Staged {
        Staged { b: b.clone(), primary: true }
    }

    fn shown(&self) -> &Dict {
        &self.b.dicts[usize::from(!self.primary)]
    }

    fn shown_mut(&mut self) -> &mut Dict {
        &mut self.b.dicts[usize::from(!self.primary)]
    }

    /// The other actions of the shown dict on `code`.
    pub fn others(&self, action: &str, code: &str) -> Vec<String> {
        self.shown().holders(code).filter(|a| *a != action).map(String::from).collect()
    }

    pub fn bind(&mut self, action: &str, code: &str) {
        self.shown_mut().keys.insert(action.into(), code.into());
    }

    /// Replace: the other holders of `code` let it go.
    pub fn replace(&mut self, action: &str, code: &str) {
        for a in self.others(action, code) {
            self.shown_mut().keys.remove(&a);
        }
        self.bind(action, code);
    }

    /// Share: both keep the key, by choice.
    pub fn share(&mut self, action: &str, code: &str) {
        self.bind(action, code);
        let d = self.shown_mut();
        if !d.shared.iter().any(|c| c == code) {
            d.shared.push(code.into());
        }
    }

    pub fn remove(&mut self, action: &str) {
        self.shown_mut().keys.remove(action);
    }

    fn clash(&self, d: &Dict, code: &str) -> bool {
        d.holders(code).count() > 1 && !d.shared.iter().any(|c| c == code)
    }
}

impl ControlsState for Staged {
    fn label(&self, action: &str) -> String {
        self.shown().keys.get(action).map(|c| key_label(c)).unwrap_or_default()
    }

    fn tint(&self, action: &str) -> KeyTint {
        let Some(code) = self.shown().keys.get(action) else { return KeyTint::Plain };
        let other = &self.b.dicts[usize::from(self.primary)];
        if self.clash(self.shown(), code) {
            KeyTint::Internal
        } else if self.shown().holders(code).count() > 1 {
            KeyTint::Shared
        } else if other.holders(code).any(|a| a != action) {
            KeyTint::Cross
        } else {
            KeyTint::Plain
        }
    }

    fn is_bound(&self, action: &str) -> bool {
        self.shown().keys.contains_key(action)
    }

    fn using_primary(&self) -> bool {
        self.primary
    }

    fn dupes_ok(&self) -> bool {
        self.b.dicts.iter().all(|d| d.keys.values().all(|c| !self.clash(d, c)))
    }

    fn internal_dupes(&self) -> bool {
        self.shown().keys.values().any(|c| self.clash(self.shown(), c))
    }

    fn remove_rows(&self, action: &str) -> Vec<String> {
        vec![format!("Remove the key for {action}?")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    #[test]
    fn a_key_reads_as_the_js_button_text() {
        let cases = [
            ("KeyW", "W"),
            ("ArrowLeft", "LEFT"),
            ("PageUp", "PG UP"),
            ("Mouse1", "R CLICK"),
            ("Digit3", "A3"),
            ("Enter", "ENTER"),
            ("NumpadEnter", "KPADENTER"),
            ("ScrollLock", "SCROLL LOCK"),
            ("PrintScreen", "..."),
            ("Backquote", "BACKQUOTE"),
        ];
        for (code, want) in cases {
            assert_eq!(key_label(code), want, "{code}");
        }
        assert_eq!(button_text("PrintScreen", true), "PRINT SCREEN");
        assert_eq!(button_text("Mouse1", true), "RIGHT CLICK");
    }

    #[test]
    fn a_button_names_its_actions_by_the_js_codes() {
        let b = Bindings::defaults();
        assert_eq!(b.actions(Button::Key(KeyCode::KeyW)), ["MoveForwards"]);
        assert_eq!(b.actions(Button::Mouse(MouseButton::Left)), ["ActivateCenterObject"]);
        assert!(b.actions(Button::Key(KeyCode::KeyK)).is_empty());
    }

    #[test]
    fn a_rebind_clashes_until_replaced_or_shared_and_is_saved() {
        let mut s = Staged::new(&Bindings::defaults());
        s.bind("Jump", "KeyW");
        assert_eq!(s.tint("Jump"), KeyTint::Internal);
        assert!(!s.dupes_ok());
        s.share("Jump", "KeyW");
        assert_eq!(s.tint("Jump"), KeyTint::Shared);
        assert!(s.dupes_ok());
        s.replace("Run", "KeyW");
        assert!(!s.is_bound("Jump") && !s.is_bound("MoveForwards"));
        s.remove("Crouch");
        let dir = std::env::temp_dir().join(format!("dfo-binds-{}", std::process::id()));
        let mut b = s.b.clone();
        b.path = Some(dir.join("bindings.txt"));
        b.save();
        let back = Bindings::open(Some(&dir));
        assert_eq!(back.actions(Button::Key(KeyCode::KeyW)), ["Run"]);
        assert!(back.actions(Button::Key(KeyCode::KeyC)).is_empty(), "an unbound default stays unbound");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_missing_default_fills_only_a_free_key() {
        assert_eq!(Bindings::defaults().actions(Button::Key(KeyCode::F2)), ["SaddlePanel"]);
        let dir = std::env::temp_dir().join(format!("dfo-binds-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bindings.txt"), "primary.GrabMode=F2\n").unwrap();
        let back = Bindings::open(Some(&dir));
        assert_eq!(back.actions(Button::Key(KeyCode::F2)), ["GrabMode"], "an old file keeps GrabMode on F2");
        assert_eq!(back.actions(Button::Key(KeyCode::KeyW)), ["MoveForwards"], "a free default still fills");
        std::fs::remove_dir_all(&dir).ok();
    }
}
