//! A key as the tutorial pages print it (`src/ui/tutorialPopup.js` `keyWord`). The pages' queue (`tutorialFirstUse`)
//! is the host's timer and box state, not here.

/// `KEY_WORDS`: a key's printed name where the Controls page speaks DFU's own.
const KEY_WORDS: [(&str, &str); 37] = [
    ("Backspace", "BACKSPACE"),
    ("Escape", "ESC"),
    ("Enter", "ENTER"),
    ("Space", "SPACE"),
    ("Tab", "TAB"),
    ("Backquote", "`"),
    ("Quote", "'"),
    ("Semicolon", ";"),
    ("Comma", ","),
    ("Period", "."),
    ("Slash", "/"),
    ("Backslash", "\\"),
    ("BracketLeft", "["),
    ("BracketRight", "]"),
    ("ShiftLeft", "SHIFT"),
    ("ShiftRight", "RIGHT SHIFT"),
    ("ControlLeft", "CTRL"),
    ("ControlRight", "RIGHT CTRL"),
    ("AltLeft", "ALT"),
    ("AltRight", "RIGHT ALT"),
    ("ArrowUp", "UP"),
    ("ArrowDown", "DOWN"),
    ("ArrowLeft", "LEFT"),
    ("ArrowRight", "RIGHT"),
    ("PageUp", "PAGE UP"),
    ("PageDown", "PAGE DOWN"),
    ("Home", "HOME"),
    ("End", "END"),
    ("Insert", "INSERT"),
    ("Delete", "DELETE"),
    ("NumpadAdd", "NUMPAD +"),
    ("NumpadSubtract", "NUMPAD -"),
    ("NumpadMultiply", "NUMPAD *"),
    ("NumpadDivide", "NUMPAD /"),
    ("NumpadEnter", "NUMPAD ENTER"),
    ("NumpadDecimal", "NUMPAD ."),
    ("Mouse3", "MOUSE BACK"),
];

fn one_digit(s: &str) -> Option<&str> {
    (s.len() == 1 && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

/// `keyWord`: a key as printed on the keyboard. None where the JS falls back to the Controls page's own words
/// (`buttonText(code, true)`: the mouse's clicks, a combo, anything else); the caller says those.
pub fn key_word(code: &str) -> Option<String> {
    if code == "Mouse4" {
        return Some("MOUSE FORWARD".into());
    }
    if let Some((_, w)) = KEY_WORDS.iter().find(|(k, _)| *k == code) {
        return Some((*w).into());
    }
    if let Some(c) = code.strip_prefix("Key").filter(|c| c.len() == 1 && c.bytes().all(|b| b.is_ascii_uppercase())) {
        return Some(c.into());
    }
    if let Some(d) = code.strip_prefix("Digit").and_then(one_digit) {
        return Some(d.into());
    }
    if let Some(d) = code.strip_prefix("Numpad").and_then(one_digit) {
        return Some(format!("NUMPAD {d}"));
    }
    let f = code.strip_prefix('F').filter(|n| (1..=2).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
    f.map(|_| code.into())
}
