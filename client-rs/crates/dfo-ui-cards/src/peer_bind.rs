//! The controls page's player-menu bind card (src/ui/peerMenuBindCard.js): a key and a pad button, each Hold or Press,
//! unbind and defaults. The binds are stored by the caller (peerMenuBind's store); this card captures and answers
//! [`PeerBindRequest`]s.

use crate::card::{Ink, Line};

pub const TITLE: &str = "Player menu (online mode only)";
pub const ABOUT: &str = "Trade, invite to a party or inspect. Aim at a nearby player and use this to open their menu; \
use it again or look away to close it. Set to Hold, a quick tap still does the key's usual job (E still interacts). \
Saves at once.";
pub const HOLD_TIP: &str = "Hold: fires after holding the button a moment. Press: fires at once.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Key,
    Pad,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeerBindRequest {
    Bind(Kind, String),
    Unbind(Kind),
    ToggleHold(Kind),
    Defaults,
}

/// One bind as the store holds it, named for the player ("E", "A button" or "NONE").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bind {
    pub name: String,
    pub hold: bool,
    pub bound: bool,
}

/// The card's capture state: which row waits for a press.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PeerBindCard {
    pub armed: Option<Kind>,
}

impl PeerBindCard {
    /// The key button: arms its row, or disarms it when armed.
    pub fn press_key(&mut self, kind: Kind) {
        self.armed = if self.armed == Some(kind) { None } else { Some(kind) };
    }

    /// A key or pad code while armed. Escape (from the keyboard) cancels; a stick's lean, the wrong device's press and
    /// a lone modifier are ignored.
    pub fn capture(&mut self, code: &str) -> Option<PeerBindRequest> {
        let kind = self.armed?;
        let pad = code.starts_with("Joystick");
        if code == "Escape" && !pad {
            self.armed = None;
            return None;
        }
        if (kind == Kind::Pad) != pad || is_stick_lean(code) {
            return None;
        }
        if ["Shift", "Control", "Alt", "Meta"].iter().any(|m| code.starts_with(m)) {
            return None;
        }
        self.armed = None;
        Some(PeerBindRequest::Bind(kind, code.to_string()))
    }

    /// The card's rows: title, about, then each device's bind and mode.
    pub fn lines(&self, key: &Bind, pad: &Bind, defaults: &str) -> Vec<Line> {
        let mut out = vec![Line::text(TITLE, Ink::Title), Line::text(ABOUT, Ink::Dim)];
        for (kind, label, b) in [(Kind::Key, "Keyboard", key), (Kind::Pad, "Controller", pad)] {
            let name = match (self.armed == Some(kind), kind) {
                (true, Kind::Pad) => "PRESS A CONTROLLER BUTTON".to_string(),
                (true, Kind::Key) => "PRESS A KEY".to_string(),
                _ => b.name.clone(),
            };
            let mode = if b.hold { "Hold" } else { "Press" };
            out.push(Line::pair(
                label,
                vec![(name, Ink::Plain), (mode.into(), Ink::Title), ("\u{2715}".into(), Ink::Dim)],
            ));
        }
        out.push(Line::text(format!("Defaults ({defaults})"), Ink::Plain));
        out
    }
}

/// `JoystickAxis1..5Button0/1`: a stick's lean, never a bind.
fn is_stick_lean(code: &str) -> bool {
    code.strip_prefix("JoystickAxis")
        .and_then(|r| r.split_once("Button"))
        .is_some_and(|(a, b)| matches!(a, "1" | "2" | "3" | "4" | "5") && matches!(b, "0" | "1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_takes_its_own_device() {
        let mut c = PeerBindCard::default();
        c.press_key(Kind::Pad);
        assert_eq!(c.capture("KeyE"), None);
        assert_eq!(c.capture("JoystickAxis2Button1"), None);
        assert_eq!(c.capture("Joystick0Button3"), Some(PeerBindRequest::Bind(Kind::Pad, "Joystick0Button3".into())));
        assert_eq!(c.armed, None);
        c.press_key(Kind::Key);
        assert_eq!(c.capture("ShiftLeft"), None);
        assert_eq!(c.capture("Escape"), None);
        assert_eq!(c.armed, None);
    }
}
