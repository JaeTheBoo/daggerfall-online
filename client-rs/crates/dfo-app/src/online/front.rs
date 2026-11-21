//! The front of the online build: the sign-in form and the character pick, as src/ui/accountFlow.js asks for a
//! handle and a password and src/systems/realmSaves.js lists the account's realm characters (`realmRowAsSave`). The
//! window draws it and feeds it keys; the driver reads what it asks for and writes back what the service said.
//! The password lives only here until the sign-in takes it: it is drawn as stars, never printed, never stored.

use std::sync::{Arc, Mutex, MutexGuard};

use dfo_ui::text::{draw_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_wire::account::{RealmCharacter, HANDLE_MAX_LEN, PASSWORD_MAX_LEN, PASSWORD_MIN_LEN};

/// A password as typed: its bytes are wiped when it is let go, and it never prints.
#[derive(Default, PartialEq)]
pub struct Secret(String);

impl Secret {
    pub fn as_str(&self) -> &str {
        &self.0
    }
    fn len(&self) -> usize {
        self.0.chars().count()
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        let mut b = std::mem::take(&mut self.0).into_bytes();
        b.fill(0);
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// Where the front stands.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// The form is up.
    SignIn,
    /// A call is out: what the player is told meanwhile.
    Busy(String),
    /// The account's characters, one to pick.
    Pick,
    /// In the world: the front is down.
    Playing,
}

/// Which field the keys type into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Handle,
    Password,
}

/// What the front asks the driver for.
#[derive(Debug, PartialEq)]
pub enum FrontAsk {
    SignIn { handle: String, password: Secret },
    Pick(String),
}

/// A key the front reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Backspace,
    Up,
    Down,
}

/// The front's state.
#[derive(Debug)]
pub struct FrontState {
    pub stage: Stage,
    pub handle: String,
    password: Secret,
    pub field: Field,
    /// The service's last refusal, in words (`accountRefusalText`).
    pub note: Option<String>,
    pub rows: Vec<RealmCharacter>,
    pub picked: usize,
    asks: Vec<FrontAsk>,
    /// The world's box up now (the staff message box, through panels/netfeed.rs), for the window's feed.
    pub ask_box: Option<crate::panels::uicards::AskBox>,
}

impl Default for FrontState {
    fn default() -> Self {
        FrontState {
            stage: Stage::SignIn,
            handle: String::new(),
            password: Secret::default(),
            field: Field::Handle,
            note: None,
            rows: Vec::new(),
            picked: 0,
            asks: Vec::new(),
            ask_box: None,
        }
    }
}

impl FrontState {
    /// The front takes the keys (the form or the list is up).
    pub fn up(&self) -> bool {
        self.stage != Stage::Playing
    }

    /// Typed text: printable characters into the field, each field held to the service's own limits.
    pub fn text(&mut self, s: &str) {
        if self.stage != Stage::SignIn {
            return;
        }
        for c in s.chars().filter(|c| !c.is_control()) {
            match self.field {
                Field::Handle if self.handle.chars().count() < HANDLE_MAX_LEN => self.handle.push(c),
                Field::Password if self.password.len() < PASSWORD_MAX_LEN => self.password.0.push(c),
                _ => {}
            }
        }
    }

    pub fn key(&mut self, k: Key) {
        match (&self.stage, k) {
            (Stage::SignIn, Key::Tab) => {
                self.field = if self.field == Field::Handle { Field::Password } else { Field::Handle };
            }
            (Stage::SignIn, Key::Backspace) => {
                match self.field {
                    Field::Handle => self.handle.pop(),
                    Field::Password => self.password.0.pop(),
                };
            }
            (Stage::SignIn, Key::Enter) if self.field == Field::Handle => self.field = Field::Password,
            (Stage::SignIn, Key::Enter) => self.submit(),
            (Stage::Pick, Key::Up) => self.picked = self.picked.saturating_sub(1),
            (Stage::Pick, Key::Down) => self.picked = (self.picked + 1).min(self.rows.len().saturating_sub(1)),
            (Stage::Pick, Key::Enter) => {
                if let Some(r) = self.rows.get(self.picked) {
                    self.asks.push(FrontAsk::Pick(r.id.clone()));
                    self.stage = Stage::Busy(format!("Entering the world as {}...", r.name));
                }
            }
            _ => {}
        }
    }

    /// The form sent: the handle checked as the service checks it (`handleShapeOk`), the password's length too, so a
    /// refusal the service would give is said here without a call.
    fn submit(&mut self) {
        let handle = self.handle.trim().to_string();
        if !dfo_wire::account::handle_shape_ok(&handle) {
            self.note = Some(dfo_net::account::account_refusal_text("handle-shape").into());
            return;
        }
        if self.password.len() < PASSWORD_MIN_LEN {
            self.note = Some(dfo_net::account::account_refusal_text("password-short").into());
            return;
        }
        let password = std::mem::take(&mut self.password);
        self.note = None;
        self.asks.push(FrontAsk::SignIn { handle, password });
        self.stage = Stage::Busy("Signing in...".into());
    }

    /// A window key: the named keys the front reads, else the key's text. True when the player asked to quit
    /// (Escape on the form).
    pub fn winit_key(&mut self, key: &winit::keyboard::Key, text: Option<&str>) -> bool {
        use winit::keyboard::{Key as K, NamedKey as N};
        let k = match key {
            K::Named(N::Enter) => Key::Enter,
            K::Named(N::Tab) => Key::Tab,
            K::Named(N::Backspace) => Key::Backspace,
            K::Named(N::ArrowUp) => Key::Up,
            K::Named(N::ArrowDown) => Key::Down,
            K::Named(N::Escape) => return self.stage == Stage::SignIn,
            _ => {
                self.text(text.unwrap_or(""));
                return false;
            }
        };
        self.key(k);
        false
    }

    pub fn take_asks(&mut self) -> Vec<FrontAsk> {
        std::mem::take(&mut self.asks)
    }

    /// The service refused: back to the form with its words.
    pub fn refused(&mut self, why: &str) {
        self.stage = Stage::SignIn;
        self.field = Field::Password;
        self.note = Some(why.to_string());
    }

    /// The characters to pick from.
    pub fn list(&mut self, rows: Vec<RealmCharacter>) {
        self.picked = 0;
        self.note = rows.is_empty().then(|| "This account has no online characters yet.".to_string());
        self.rows = rows;
        self.stage = Stage::Pick;
    }

    /// The lines the front shows, top to bottom: the text and whether it is lit.
    pub fn lines(&self) -> Vec<(String, bool)> {
        let mut out = vec![("DFO Online".to_string(), false), (String::new(), false)];
        match &self.stage {
            Stage::SignIn => {
                let lit = |f| self.field == f;
                out.push((format!("Username: {}", self.handle), lit(Field::Handle)));
                out.push((format!("Password: {}", "*".repeat(self.password.len())), lit(Field::Password)));
                out.push((String::new(), false));
                out.push(("Tab: next field. Enter: sign in.".into(), false));
            }
            Stage::Busy(s) => out.push((s.clone(), false)),
            Stage::Pick => {
                out.push(("Pick a character:".into(), false));
                for (i, r) in self.rows.iter().enumerate() {
                    let s = &r.summary;
                    let level =
                        s.get("level").and_then(|v| v.as_i64()).map_or(String::new(), |l| format!(" level {l}"));
                    let class = s.get("className").and_then(|v| v.as_str()).map_or(String::new(), |c| format!(" {c}"));
                    let now = if r.playing { " (Playing now)" } else { "" };
                    out.push((format!("{}{level}{class}{now}", r.name), i == self.picked));
                }
                out.push((String::new(), false));
                out.push(("Up and Down: choose. Enter: play.".into(), false));
            }
            Stage::Playing => {}
        }
        if let Some(n) = &self.note {
            out.push((String::new(), false));
            out.push((n.clone(), false));
        }
        out
    }

    /// The front's quads over a darkened window of `(w, h)` pixels.
    pub fn draw(&self, out: &mut Quads, font: &Font, (w, h): (f64, f64)) {
        let scale = (h / 200.0).floor().max(1.0);
        out.push(Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: FULL_UV, color: [0.0, 0.0, 0.0, 0.85] });
        let line = 12.0 * scale;
        let lines = self.lines();
        let mut y = (h - line * lines.len() as f64) / 2.0;
        for (text, lit) in lines {
            let color = if lit { [1.0, 0.85, 0.3, 1.0] } else { [0.85, 0.85, 0.85, 1.0] };
            draw_text(out, font, &text, w * 0.25, y, scale, color);
            y += line;
        }
    }
}

/// The front, shared by the window (keys, drawing) and the driver (asks, answers).
#[derive(Clone, Default, Debug)]
pub struct Front(Arc<Mutex<FrontState>>);

impl Front {
    pub fn lock(&self) -> MutexGuard<'_, FrontState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(f: &mut FrontState, s: &str) {
        f.text(s);
    }

    #[test]
    fn the_password_is_masked_never_printed_and_handed_once() {
        let mut f = FrontState::default();
        typed(&mut f, "Ada");
        f.key(Key::Tab);
        typed(&mut f, "a good long one");
        let shown: Vec<String> = f.lines().into_iter().map(|(t, _)| t).collect();
        assert!(shown.contains(&"Password: ***************".to_string()), "{shown:?}");
        assert!(!format!("{f:?}").contains("good long"), "Debug never prints it");
        assert!(!shown.iter().any(|l| l.contains("good long")));
        f.key(Key::Enter);
        let asks = f.take_asks();
        let [FrontAsk::SignIn { handle, password }] = asks.as_slice() else { panic!("{asks:?}") };
        assert_eq!((handle.as_str(), password.as_str()), ("Ada", "a good long one"));
        assert!(!format!("{asks:?}").contains("good long"));
        assert_eq!(f.password.len(), 0, "the form keeps no copy");
        assert!(matches!(f.stage, Stage::Busy(_)));
    }

    #[test]
    fn a_bad_shape_is_said_without_a_call() {
        let mut f = FrontState::default();
        typed(&mut f, "1x");
        f.key(Key::Tab);
        typed(&mut f, "short");
        f.key(Key::Enter);
        assert!(f.take_asks().is_empty());
        assert_eq!(f.stage, Stage::SignIn);
        assert!(f.note.is_some());
    }

    #[test]
    fn the_list_picks_a_character_by_its_id() {
        let mut f = FrontState::default();
        let row = |id: &str, name: &str| RealmCharacter {
            id: id.into(),
            name: name.into(),
            summary: serde_json::json!({"level": 3, "className": "Spellsword"}),
            seq: 1,
            bytes: 10,
            playing: false,
            customs: false,
            created_at: 0,
            updated_at: 0,
            lineage: None,
            person: None,
            house: serde_json::Value::Null,
        };
        f.list(vec![row("r1", "Ada"), row("r2", "Bowen")]);
        f.key(Key::Down);
        f.key(Key::Down);
        assert!(f.lines().iter().any(|(t, lit)| *lit && t == "Bowen level 3 Spellsword"));
        f.key(Key::Enter);
        assert_eq!(f.take_asks(), vec![FrontAsk::Pick("r2".into())]);
    }
}
