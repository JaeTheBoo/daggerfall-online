//! The player menu's bind (src/systems/peerMenuBind.js): one keyboard key and one pad button, each a press or a
//! hold, read off the prefs shelf; and the reader that fires once a gesture. The prefs shelf is the host's.

use serde_json::{json, Value};

/// How long a hold is (seconds).
pub const PEER_MENU_HOLD_S: f64 = 0.45;

/// A bind: its code (None unbound) and whether it is a hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    pub code: Option<String>,
    pub hold: bool,
}

/// `PEER_MENU_DEFAULTS[kind]`: hold E, hold the pad's A.
pub fn default_bind(kind: &str) -> Option<Bind> {
    match kind {
        "key" => Some(Bind { code: Some("KeyE".into()), hold: true }),
        "pad" => Some(Bind { code: Some("JoystickButton0".into()), hold: true }),
        _ => None,
    }
}

/// The pref each kind is kept under.
pub fn pref_key(kind: &str) -> Option<&'static str> {
    match kind {
        "key" => Some("peerMenuKey"),
        "pad" => Some("peerMenuPad"),
        _ => None,
    }
}

/// `validCode(kind, code)`.
pub fn valid_code(kind: &str, code: &str) -> bool {
    let n = crate::js::utf16_len(code);
    n > 0
        && n < 40
        && if kind == "pad" {
            code.starts_with("Joystick")
        } else {
            !code.starts_with("Joystick") && !code.starts_with("Mouse")
        }
}

/// `peerMenuBind(kind)`: the bind read off its stored pref `v`; anything unreadable is the default.
pub fn peer_menu_bind(kind: &str, v: Option<&Value>) -> Bind {
    let Some(def) = default_bind(kind) else { return Bind { code: None, hold: false } };
    let Some(o) = v.filter(|v| v.is_object()) else { return def };
    let code = match o.get("code") {
        Some(Value::Null) => None,
        Some(Value::String(c)) if valid_code(kind, c) => Some(c.clone()),
        _ => def.code.clone(),
    };
    Bind { code, hold: o.get("hold").and_then(Value::as_bool).unwrap_or(def.hold) }
}

/// `setPeerMenuBind(kind, patch)`'s pref: the value to store, or None when refused.
pub fn set_peer_menu_bind(kind: &str, now: &Bind, code: Option<Option<String>>, hold: Option<Value>) -> Option<Value> {
    pref_key(kind)?;
    let code = code.unwrap_or_else(|| now.code.clone());
    if code.as_deref().is_some_and(|c| !valid_code(kind, c)) {
        return None;
    }
    let hold = hold.map_or(now.hold, |h| crate::js::truthy(Some(&h)));
    Some(json!({ "code": code, "hold": hold }))
}

/// `createPeerMenuReader(...)`: a press fires on its keydown; a hold fires once down `PEER_MENU_HOLD_S`.
#[derive(Clone, Debug, Default)]
pub struct PeerMenuReader {
    /// Each held code and when its hold began, in the order first pressed (a JS Map's).
    down_at: Vec<(String, f64)>,
}

impl PeerMenuReader {
    fn matching<'a>(binds: &'a [(&'a str, Bind)], code: &str) -> Option<&'a (&'a str, Bind)> {
        binds.iter().find(|(_, b)| b.code.as_deref() == Some(code))
    }
    /// `down(code, repeat)`: Some(kind) when a press bind fired. `binds` are `[("key", ..), ("pad", ..)]`.
    pub fn down(
        &mut self,
        code: &str,
        repeat: bool,
        enabled: bool,
        now: f64,
        binds: &[(&str, Bind)],
    ) -> Option<String> {
        if repeat || !enabled {
            return None;
        }
        let (kind, b) = Self::matching(binds, code)?;
        if !b.hold {
            return Some((*kind).to_string());
        }
        match self.down_at.iter_mut().find(|(c, _)| c == code) {
            Some(e) => e.1 = now,
            None => self.down_at.push((code.into(), now)),
        }
        None
    }
    /// `up(code)`.
    pub fn up(&mut self, code: &str) {
        self.down_at.retain(|(c, _)| c != code);
    }
    /// `frame()`: the kinds whose holds fired this frame.
    pub fn frame(&mut self, enabled: bool, now: f64, binds: &[(&str, Bind)]) -> Vec<String> {
        let mut fired = Vec::new();
        if self.down_at.is_empty() {
            return fired;
        }
        if !enabled {
            self.down_at.clear();
            return fired;
        }
        for (code, at) in self.down_at.clone() {
            match Self::matching(binds, &code) {
                Some((kind, b)) if b.hold => {
                    if now - at >= PEER_MENU_HOLD_S {
                        self.down_at.retain(|(c, _)| *c != code);
                        fired.push((*kind).to_string());
                    }
                }
                _ => {
                    self.down_at.retain(|(c, _)| *c != code);
                }
            }
        }
        fired
    }
    /// `reset()`.
    pub fn reset(&mut self) {
        self.down_at.clear();
    }
}
