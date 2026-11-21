//! The pad's press for the spyglass, as the Old Coil's honour popup names it (`src/scenes/glassPad.js`), with the
//! pad glyphs' names (`hdGlyphName`, `src/ui/padGlyphsHD.js`).

use crate::talk::pad::{DpadSlot, DPAD_CODES};

/// A pad family: PlayStation names its buttons by shape, the rest by letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadFamily {
    Xbox,
    Ps,
}

/// `hdGlyphName(family, code)`: a button's name as the player reads it; an unknown code is itself.
pub fn hd_glyph_name(family: PadFamily, code: &str) -> String {
    let ps = family == PadFamily::Ps;
    let pick = |p: &'static str, x: &'static str| if ps { p } else { x };
    let name = match code {
        "JoystickButton0" => pick("Cross", "A"),
        "JoystickButton1" => pick("Circle", "B"),
        "JoystickButton2" => pick("Square", "X"),
        "JoystickButton3" => pick("Triangle", "Y"),
        "JoystickButton4" => pick("L1", "LB"),
        "JoystickButton5" => pick("R1", "RB"),
        "JoystickButton6" => pick("Create", "View"),
        "JoystickButton7" => pick("Options", "Menu"),
        "JoystickButton8" => pick("L3", "Left stick click"),
        "JoystickButton9" => pick("R3", "Right stick click"),
        "JoystickAxis9Button0" => pick("L2", "LT"),
        "JoystickAxis10Button0" => pick("R2", "RT"),
        "JoystickAxis7Button0" => "D-pad up",
        "JoystickAxis7Button1" => "D-pad down",
        "JoystickAxis6Button1" => "D-pad left",
        "JoystickAxis6Button0" => "D-pad right",
        "Dpad" => "D-pad",
        "StickL" => "Left stick",
        "StickR" => "Right stick",
        other => return other.to_string(),
    };
    name.to_string()
}

/// `glassPadWords(padHand)`: the button bound to Spyglass (`binding`, the live binding's code), else under Enhanced
/// Plus the d-pad's tap or hold the player gave it (`dpad`, in `DPAD_CODES` order), else none.
pub fn glass_pad_words(family: PadFamily, binding: Option<&str>, plus: bool, dpad: &[DpadSlot; 4]) -> Option<String> {
    if let Some(code) = binding.filter(|c| c.starts_with("Joystick")) {
        return Some(hd_glyph_name(family, code));
    }
    if !plus {
        return None;
    }
    for ((_, code), slot) in DPAD_CODES.iter().zip(dpad) {
        if slot.tap == Some("Spyglass") {
            return Some(hd_glyph_name(family, code));
        }
        if slot.hold == Some("Spyglass") {
            return Some(format!("Hold {}", hd_glyph_name(family, code)));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::pad::PLUS_DPAD_DEFAULTS;

    #[test]
    fn a_bound_button_then_the_plus_dpad() {
        let mut dpad = PLUS_DPAD_DEFAULTS;
        assert_eq!(glass_pad_words(PadFamily::Ps, Some("JoystickButton3"), false, &dpad).as_deref(), Some("Triangle"));
        // a key, not a pad button: the d-pad is read only under Plus
        assert_eq!(glass_pad_words(PadFamily::Xbox, Some("KeyG"), false, &dpad), None);
        assert_eq!(glass_pad_words(PadFamily::Xbox, Some("KeyG"), true, &dpad), None);
        dpad[2].hold = Some("Spyglass");
        assert_eq!(glass_pad_words(PadFamily::Xbox, None, true, &dpad).as_deref(), Some("Hold D-pad left"));
        dpad[1].tap = Some("Spyglass");
        assert_eq!(glass_pad_words(PadFamily::Xbox, None, true, &dpad).as_deref(), Some("D-pad down"));
        assert_eq!(hd_glyph_name(PadFamily::Xbox, "Mouse0"), "Mouse0");
    }
}
