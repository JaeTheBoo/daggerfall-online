//! Unity's KeyCode names and the DOM codes the port polls (`src/systems/keyCodes.js`): a mod's key setting parses as
//! Unity's `Enum.TryParse` does (case-sensitive), and a captured key binds only where Unity has a member for it.

/// `KeyCode.None`: what `Enum.TryParse` leaves on a name it does not know.
pub const KEYCODE_NONE: &str = "None";

/// The pairs, in the table's order: KeyCode name, DOM code.
fn pairs() -> Vec<(String, String)> {
    let mut p: Vec<(String, String)> = Vec::new();
    for c in 'A'..='Z' {
        p.push((c.to_string(), format!("Key{c}")));
    }
    for d in 0..10 {
        p.push((format!("Alpha{d}"), format!("Digit{d}")));
    }
    for d in 0..10 {
        p.push((format!("Keypad{d}"), format!("Numpad{d}")));
    }
    for i in 1..=15 {
        p.push((format!("F{i}"), format!("F{i}")));
    }
    const FIXED: &[(&str, &str)] = &[
        ("Space", "Space"),
        ("Tab", "Tab"),
        ("Return", "Enter"),
        ("KeypadEnter", "NumpadEnter"),
        ("Escape", "Escape"),
        ("Backspace", "Backspace"),
        ("Delete", "Delete"),
        ("Insert", "Insert"),
        ("Home", "Home"),
        ("End", "End"),
        ("PageUp", "PageUp"),
        ("PageDown", "PageDown"),
        ("CapsLock", "CapsLock"),
        ("Numlock", "NumLock"),
        ("ScrollLock", "ScrollLock"),
        ("Pause", "Pause"),
        ("Print", "PrintScreen"),
        ("Menu", "ContextMenu"),
        ("UpArrow", "ArrowUp"),
        ("DownArrow", "ArrowDown"),
        ("LeftArrow", "ArrowLeft"),
        ("RightArrow", "ArrowRight"),
        ("LeftShift", "ShiftLeft"),
        ("RightShift", "ShiftRight"),
        ("LeftControl", "ControlLeft"),
        ("RightControl", "ControlRight"),
        ("LeftAlt", "AltLeft"),
        ("RightAlt", "AltRight"),
        ("LeftCommand", "MetaLeft"),
        ("RightCommand", "MetaRight"),
        ("BackQuote", "Backquote"),
        ("Minus", "Minus"),
        ("Equals", "Equal"),
        ("LeftBracket", "BracketLeft"),
        ("RightBracket", "BracketRight"),
        ("Backslash", "Backslash"),
        ("Semicolon", "Semicolon"),
        ("Quote", "Quote"),
        ("Comma", "Comma"),
        ("Period", "Period"),
        ("Slash", "Slash"),
        ("KeypadDivide", "NumpadDivide"),
        ("KeypadMultiply", "NumpadMultiply"),
        ("KeypadMinus", "NumpadSubtract"),
        ("KeypadPlus", "NumpadAdd"),
        ("KeypadPeriod", "NumpadDecimal"),
        ("Mouse0", "Mouse0"),
        ("Mouse1", "Mouse1"),
        ("Mouse2", "Mouse2"),
        ("Mouse3", "Mouse3"),
        ("Mouse4", "Mouse4"),
    ];
    for (k, c) in FIXED {
        p.push((k.to_string(), c.to_string()));
    }
    for i in 0..20 {
        p.push((format!("JoystickButton{i}"), format!("JoystickButton{i}")));
    }
    p
}

/// `domCodeForKeyCode(name)`: the DOM code, or None for `None` or an unknown name. The name is JS-trimmed.
pub fn dom_code_for_key_code(name: &str) -> Option<String> {
    let n = crate::js::trim(name);
    // the JS Map keeps the last pair of a repeated key; the table repeats none
    pairs().into_iter().find(|(k, _)| k == n).map(|(_, c)| c)
}

/// `keyCodeForDomCode(code)`: the KeyCode name, or None where Unity has no member for it.
pub fn key_code_for_dom_code(code: &str) -> Option<String> {
    pairs().into_iter().rev().find(|(_, c)| c == code).map(|(k, _)| k)
}

/// `isBindableKeyCode(name)`.
pub fn is_bindable_key_code(name: &str) -> bool {
    dom_code_for_key_code(name).is_some()
}
