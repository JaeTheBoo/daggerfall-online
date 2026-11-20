//! The key chips on the quickslot diamond, ported from `src/ui/quickslotTags.js`: which action each cell names, and a
//! tag for an action's binding (a keyboard key's short name, or a pad button's glyph while a pad is in hand). The app
//! passes the action's primary and secondary codes and its `button_text` (dfo-app's `bindings::button_text`), so this
//! module reads no binding store of its own.

use crate::pad_glyphs::{hd_glyph_name, PadFamily, HD_GLYPH_CODES};

/// `CELL_ACTIONS`: the action each cell of the diamond names.
pub const MAIN_ACTION: &str = "ReadyWeapon";
pub const C1_ACTION: &str = "QuickUse1";
pub const C2_ACTION: &str = "QuickUse2";
pub const SWAP_ACTION: &str = "QuickSwap";
pub const OFF_ACTION: &str = "QuickOffHand";
/// The caption's SPELL chip.
pub const SPELL_ACTION: &str = "QuickSpell";

/// A chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tag {
    Key(String),
    Glyph(PadFamily, String),
}

/// `unityButtonGlyph`'s test: a pad button with a glyph (buttons 0..9 and the six axis keys).
pub fn is_pad_glyph(code: &str) -> bool {
    HD_GLYPH_CODES[..16].contains(&code)
}

/// `tagText`: a key's name on a chip. The digit row shows its digit, the numpad `KP` and its digit, a combo both
/// halves; every other key the classic name.
pub fn tag_text(code: &str, button_text: &dyn Fn(&str) -> String) -> String {
    if let Some((m, k)) = code.split_once('+') {
        return format!("{}+{}", tag_text(m, button_text), tag_text(k, button_text));
    }
    let digit = |p: &str| code.strip_prefix(p).filter(|d| d.len() == 1 && d.as_bytes()[0].is_ascii_digit());
    if let Some(d) = digit("Digit") {
        return d.to_string();
    }
    if let Some(d) = digit("Numpad") {
        return format!("KP{d}");
    }
    button_text(code)
}

/// `quickslotTag`: the action's chip from its `codes` (primary, then secondary), `None` when nothing is bound.
pub fn quickslot_tag(
    codes: [Option<&str>; 2],
    controller: bool,
    family: PadFamily,
    button_text: &dyn Fn(&str) -> String,
) -> Option<Tag> {
    let codes: Vec<&str> = codes.into_iter().flatten().collect();
    let pad = codes.iter().find(|c| is_pad_glyph(c));
    if controller {
        if let Some(p) = pad {
            return Some(Tag::Glyph(family, (*p).to_string()));
        }
    }
    if let Some(k) = codes.iter().find(|c| !is_pad_glyph(c)) {
        return Some(Tag::Key(tag_text(k, button_text)));
    }
    pad.map(|p| Tag::Glyph(family, (*p).to_string()))
}

/// `actionKeyWord`: the tag in words, a pad button by its name; empty when nothing is bound.
pub fn action_key_word(tag: Option<&Tag>) -> String {
    match tag {
        None => String::new(),
        Some(Tag::Key(t)) => t.clone(),
        Some(Tag::Glyph(f, c)) => hd_glyph_name(*f, c),
    }
}

/// `quickslotOffTag`'s choice: a swap weapon names QuickSwap (falling back to the off hand's action), else the off
/// hand's action. Answers the actions to try in order.
pub fn off_cell_actions(kind: &str) -> &'static [&'static str] {
    if kind == "swap" {
        &[SWAP_ACTION, OFF_ACTION]
    } else {
        &[OFF_ACTION]
    }
}

/// `tagKey`: the tag as one string, for a changed-only write.
pub fn tag_key(t: Option<&Tag>) -> String {
    match t {
        None => String::new(),
        Some(Tag::Key(k)) => format!("k:{k}"),
        Some(Tag::Glyph(f, c)) => format!("g:{}:{c}", if *f == PadFamily::Ps { "ps" } else { "xbox" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_pads_name_their_chips() {
        let bt = |c: &str| c.to_uppercase();
        assert_eq!(tag_text("Digit1", &bt), "1");
        assert_eq!(tag_text("Numpad4", &bt), "KP4");
        assert_eq!(tag_text("ShiftLeft+Digit2", &bt), "SHIFTLEFT+2");
        let both = [Some("KeyR"), Some("JoystickButton0")];
        assert_eq!(quickslot_tag(both, false, PadFamily::Xbox, &bt), Some(Tag::Key("KEYR".into())));
        assert_eq!(
            quickslot_tag(both, true, PadFamily::Xbox, &bt),
            Some(Tag::Glyph(PadFamily::Xbox, "JoystickButton0".into()))
        );
        assert_eq!(
            quickslot_tag([None, Some("JoystickButton1")], false, PadFamily::Ps, &bt),
            Some(Tag::Glyph(PadFamily::Ps, "JoystickButton1".into()))
        );
        assert_eq!(quickslot_tag([None, None], true, PadFamily::Xbox, &bt), None);
        assert_eq!(off_cell_actions("swap"), &[SWAP_ACTION, OFF_ACTION]);
    }
}
