//! `src/systems/dialogShortcuts.js`: DFU's HotkeySequence and DaggerfallShortcut - the dialogs' key table
//! (StreamingAssets/Text/DialogShortcuts.txt), its parse and print, and the one question a window asks: did this key
//! fire this button. A translation pack's table is the caller's (`Pack`); English reads `SHORTCUTS`.

use serde_json::Value;

use crate::js::truthy;

/// `MOD`: HotkeySequence.KeyModifiers, the flags verbatim.
pub mod modifier {
    pub const NONE: u32 = 0;
    pub const LEFT_CTRL: u32 = 1;
    pub const RIGHT_CTRL: u32 = 2;
    pub const LEFT_SHIFT: u32 = 4;
    pub const RIGHT_SHIFT: u32 = 8;
    pub const LEFT_ALT: u32 = 16;
    pub const RIGHT_ALT: u32 = 32;
    pub const CTRL: u32 = 64;
    pub const SHIFT: u32 = 128;
    pub const ALT: u32 = 256;
}
use modifier as m;

/// `VIRTUAL_KEYS`.
pub const VIRTUAL_KEYS: u32 = m::CTRL | m::SHIFT | m::ALT;
/// `HOTKEY_STATUS`.
pub const HOTKEY_STATUS: [&str; 3] = ["NotFound", "Handled", "Disabled"];
/// `SHORTCUT_DATABASE`: the text database the table is read from.
pub const SHORTCUT_DATABASE: &str = "DialogShortcuts";

/// A key and its modifiers; `code` the browser's KeyboardEvent.code, None for no key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HotkeySequence {
    pub code: Option<String>,
    pub modifiers: u32,
}

/// `hotkeySequence(code, modifiers)`: a named side implies its virtual.
pub fn hotkey_sequence(code: Option<&str>, modifiers: u32) -> HotkeySequence {
    let mut x = modifiers;
    if x & (m::LEFT_CTRL | m::RIGHT_CTRL) != 0 {
        x |= m::CTRL;
    }
    if x & (m::LEFT_SHIFT | m::RIGHT_SHIFT) != 0 {
        x |= m::SHIFT;
    }
    if x & (m::LEFT_ALT | m::RIGHT_ALT) != 0 {
        x |= m::ALT;
    }
    HotkeySequence { code: code.map(str::to_string), modifiers: x }
}

/// `HOTKEY_NONE`.
pub fn hotkey_none() -> HotkeySequence {
    HotkeySequence::default()
}

const KEYCODE_CODES: [(&str, &str); 27] = [
    ("Return", "Enter"),
    ("Space", "Space"),
    ("Backspace", "Backspace"),
    ("Tab", "Tab"),
    ("Escape", "Escape"),
    ("LeftArrow", "ArrowLeft"),
    ("RightArrow", "ArrowRight"),
    ("UpArrow", "ArrowUp"),
    ("DownArrow", "ArrowDown"),
    ("PageUp", "PageUp"),
    ("PageDown", "PageDown"),
    ("Home", "Home"),
    ("End", "End"),
    ("Insert", "Insert"),
    ("Delete", "Delete"),
    ("KeypadPlus", "NumpadAdd"),
    ("KeypadMinus", "NumpadSubtract"),
    ("KeypadMultiply", "NumpadMultiply"),
    ("KeypadDivide", "NumpadDivide"),
    ("KeypadEnter", "NumpadEnter"),
    ("KeypadPeriod", "NumpadDecimal"),
    ("LeftShift", "ShiftLeft"),
    ("RightShift", "ShiftRight"),
    ("LeftControl", "ControlLeft"),
    ("RightControl", "ControlRight"),
    ("LeftAlt", "AltLeft"),
    ("RightAlt", "AltRight"),
];

fn one_ascii_letter(s: &str) -> Option<char> {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => Some(c),
        _ => None,
    }
}
fn one_digit(s: &str) -> Option<char> {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c.is_ascii_digit() => Some(c),
        _ => None,
    }
}

/// `keyCode(name)`: a Unity KeyCode name as the browser's code, or None for a name this build has no key for.
pub fn key_code(name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    if let Some((_, c)) = KEYCODE_CODES.iter().find(|(k, _)| *k == name) {
        return Some(c.to_string());
    }
    if let Some(c) = one_ascii_letter(name) {
        return Some(format!("Key{}", c.to_ascii_uppercase()));
    }
    if let Some(n) = name.strip_prefix('F') {
        // /^F([1-9]|1[0-5])$/
        let ok = matches!(n.len(), 1 if n != "0" && n.chars().all(|c| c.is_ascii_digit()))
            || (n.len() == 2 && n.starts_with('1') && n[1..].chars().all(|c| ('0'..='5').contains(&c)));
        if ok {
            return Some(name.to_string());
        }
    }
    if let Some(d) = name.strip_prefix("Alpha").and_then(one_digit) {
        return Some(format!("Digit{d}"));
    }
    if let Some(d) = name.strip_prefix("Keypad").and_then(one_digit) {
        return Some(format!("Numpad{d}"));
    }
    None
}

fn mod_named(w: &str) -> Option<u32> {
    Some(match w {
        "leftctrl" => m::LEFT_CTRL,
        "rightctrl" => m::RIGHT_CTRL,
        "leftshift" => m::LEFT_SHIFT,
        "rightshift" => m::RIGHT_SHIFT,
        "leftalt" => m::LEFT_ALT,
        "rightalt" => m::RIGHT_ALT,
        "ctrl" => m::CTRL,
        "shift" => m::SHIFT,
        "alt" => m::ALT,
        "none" => m::NONE,
        _ => return None,
    })
}

/// `fromString(text)`: the last '-' word is the key, the rest modifiers in any order; anything unparsed is None.
pub fn from_string(text: Option<&str>) -> HotkeySequence {
    let Some(text) = text else { return hotkey_none() };
    let name = crate::js::trim(text);
    if name == "None" || name.is_empty() {
        return hotkey_none();
    }
    let words: Vec<&str> = name.split('-').collect();
    let Some(code) = words.last().and_then(|w| key_code(crate::js::trim(w))) else { return hotkey_none() };
    let mut mods = m::NONE;
    for w in &words[..words.len() - 1] {
        match mod_named(&crate::js::trim(w).to_lowercase()) {
            Some(bit) => mods |= bit,
            None => return hotkey_none(),
        }
    }
    hotkey_sequence(Some(&code), mods)
}

/// `getKeyModifiers(...)`: each physical side lights its virtual too.
pub fn get_key_modifiers(lc: bool, rc: bool, ls: bool, rs: bool, la: bool, ra: bool) -> u32 {
    let mut x = m::NONE;
    for (on, side, virt) in [
        (lc, m::LEFT_CTRL, m::CTRL),
        (rc, m::RIGHT_CTRL, m::CTRL),
        (ls, m::LEFT_SHIFT, m::SHIFT),
        (rs, m::RIGHT_SHIFT, m::SHIFT),
        (la, m::LEFT_ALT, m::ALT),
        (ra, m::RIGHT_ALT, m::ALT),
    ] {
        if on {
            x |= side | virt;
        }
    }
    x
}

/// `keyboardModifiers(e, keys)`: `e` the key event as the host hands it (`ctrlKey`, `shiftKey`, `altKey`, `metaKey`),
/// `keys` the host's held codes. A held side counts only while the event reports its virtual down.
pub fn keyboard_modifiers(e: Option<&Value>, keys: Option<&[&str]>) -> u32 {
    let field = |k: &str| e.and_then(|e| e.get(k)).cloned().unwrap_or(Value::Null);
    let live = |flag: &Value| flag.as_bool().unwrap_or(true);
    let ctrl_flag = match field("ctrlKey") {
        Value::Bool(c) => Value::Bool(c || truthy(&field("metaKey"))),
        _ => Value::Null,
    };
    let (ctrl, shift, alt) = (live(&ctrl_flag), live(&field("shiftKey")), live(&field("altKey")));
    let has = |c: &str| keys.is_some_and(|k| k.contains(&c));
    let mut x = get_key_modifiers(
        ctrl && has("ControlLeft"),
        ctrl && has("ControlRight"),
        shift && has("ShiftLeft"),
        shift && has("ShiftRight"),
        alt && has("AltLeft"),
        alt && has("AltRight"),
    );
    if truthy(&field("ctrlKey")) || truthy(&field("metaKey")) {
        x |= m::CTRL;
    }
    if truthy(&field("shiftKey")) {
        x |= m::SHIFT;
    }
    if truthy(&field("altKey")) {
        x |= m::ALT;
    }
    x
}

/// `checkSetModifiers(pressed, triggering)`: every asked modifier down, and no other virtual.
pub fn check_set_modifiers(pressed: u32, triggering: u32) -> bool {
    pressed & triggering == triggering && pressed & (VIRTUAL_KEYS & !triggering) == 0
}

/// `sequenceString(seq)`: Ctrl, Alt, Shift, then the key; a side named only when it is the only side asked.
pub fn sequence_string(seq: &HotkeySequence) -> String {
    let mut out = String::new();
    for (virt, left, right, name) in [
        (m::CTRL, m::LEFT_CTRL, m::RIGHT_CTRL, "Ctrl"),
        (m::ALT, m::LEFT_ALT, m::RIGHT_ALT, "Alt"),
        (m::SHIFT, m::LEFT_SHIFT, m::RIGHT_SHIFT, "Shift"),
    ] {
        if seq.modifiers & virt == 0 {
            continue;
        }
        let (l, r) = (seq.modifiers & left != 0, seq.modifiers & right != 0);
        if l && !r {
            out += &format!("Left{name}-");
        } else if r && !l {
            out += &format!("Right{name}-");
        } else {
            out += &format!("{name}-");
        }
    }
    out + seq.code.as_deref().unwrap_or("None")
}

/// A translation pack's DialogShortcuts table: a button's row, or None where the pack has none. A pack replaces the
/// table whole, so a button its file lacks has no hotkey.
pub type Pack<'a> = &'a dyn Fn(&str) -> Option<String>;

/// `shortcutBinding(button)`: the button's sequence, None for a button with no row.
pub fn shortcut_binding(button: &str, pack: Option<Pack>) -> HotkeySequence {
    let Some(i) = SHORTCUTS.iter().position(|(b, _)| *b == button) else { return hotkey_none() };
    match pack {
        Some(p) => p(button).map_or_else(hotkey_none, |t| from_string(Some(&t))),
        None => from_string(SHORTCUTS[i].1),
    }
}

/// `normalizeCode(code, e)`: the two hosts' alphabets as one browser code. `has_event` where the host handed an event.
pub fn normalize_code(code: &str, has_event: bool) -> Option<String> {
    if let Some(ch) = code.strip_prefix("char:") {
        if let Some(c) = one_ascii_letter(ch) {
            return Some(format!("Key{}", c.to_ascii_uppercase()));
        }
        if let Some(d) = one_digit(ch) {
            return Some(format!("Digit{d}"));
        }
        return (ch == " ").then(|| "Space".to_string());
    }
    Some(
        match code {
            "confirm" => "Enter",
            "back" => "Escape",
            "up" => "ArrowUp",
            "down" => "ArrowDown",
            "backspace" => "Backspace",
            "char" if has_event => return None,
            c => c,
        }
        .to_string(),
    )
}

/// `hotkeyHit(button, code, e, keys)`: did this key event fire this button's shortcut.
pub fn hotkey_hit(button: &str, code: &str, e: Option<&Value>, keys: Option<&[&str]>, pack: Option<Pack>) -> bool {
    let seq = shortcut_binding(button, pack);
    let Some(want) = &seq.code else { return false };
    if normalize_code(code, e.is_some_and(truthy)).as_ref() != Some(want) {
        return false;
    }
    check_set_modifiers(keyboard_modifiers(e, keys), seq.modifiers)
}

/// `firstHotkey(buttons, code, e, keys)`: the first button of the row that hits.
pub fn first_hotkey<'b>(
    buttons: &[&'b str],
    code: &str,
    e: Option<&Value>,
    keys: Option<&[&str]>,
    pack: Option<Pack>,
) -> Option<&'b str> {
    buttons.iter().copied().find(|b| hotkey_hit(b, code, e, keys, pack))
}

/// `BUTTONS` with `SHORTCUT_TEXT`'s row for each, DaggerfallShortcut.Buttons' order.
pub const SHORTCUTS: [(&str, Option<&str>); 240] = [
    ("Accept", Some("A")),
    ("Reject", Some("R")),
    ("Cancel", Some("C")),
    ("Yes", Some("Y")),
    ("No", Some("N")),
    ("OK", Some("O")),
    ("Male", Some("M")),
    ("Female", Some("F")),
    ("Add", Some("A")),
    ("Delete", Some("D")),
    ("Edit", Some("E")),
    ("Copy", Some("C")),
    ("Guilty", Some("G")),
    ("NotGuilty", Some("N")),
    ("Debate", Some("D")),
    ("Lie", Some("L")),
    ("Anchor", Some("A")),
    ("Teleport", Some("T")),
    ("GameSetupPlay", Some("P")),
    ("GameSetupAdvancedSettings", Some("A")),
    ("GameSetupMods", Some("M")),
    ("GameSetupClose", Some("C")),
    ("GameSetupBackToOptions", Some("O")),
    ("GameSetupRestart", Some("R")),
    ("GameSetupRefresh", Some("R")),
    ("GameSetupSaveAndClose", Some("S")),
    ("GameSetupExit", Some("E")),
    ("MainMenuLoad", Some("L")),
    ("MainMenuStart", Some("S")),
    ("MainMenuExit", Some("E")),
    ("ResetBonusPool", Some("Ctrl-U")),
    ("OptionsExit", Some("E")),
    ("OptionsContinue", Some("C")),
    ("OptionsSave", Some("S")),
    ("OptionsLoad", Some("L")),
    ("OptionsControls", Some("N")),
    ("OptionsFullScreen", Some("F")),
    ("OptionsHeadBobbing", Some("H")),
    ("OptionsDropdown", Some("D")),
    ("Pause", Some("Shift-Escape")),
    ("LargeHUDToggle", Some("F10")),
    ("HUDToggle", Some("Shift-F10")),
    ("ToggleRetroPP", Some("Shift-F11")),
    ("DebuggerToggle", Some("Ctrl-Shift-D")),
    ("DebuggerPrevQuest", Some("Ctrl-Shift-LeftArrow")),
    ("DebuggerNextQuest", Some("Ctrl-Shift-RightArrow")),
    ("DebuggerPrevMarker", Some("Ctrl-Shift-UpArrow")),
    ("DebuggerNextMarker", Some("Ctrl-Shift-DownArrow")),
    ("RestForAWhile", Some("F")),
    ("RestUntilHealed", Some("U")),
    ("RestLoiter", Some("L")),
    ("RestStop", Some("S")),
    ("TransportFoot", Some("F")),
    ("TransportHorse", Some("H")),
    ("TransportCart", Some("C")),
    ("TransportShip", Some("S")),
    ("TransportExit", Some("E")),
    ("TravelMapFind", Some("F")),
    ("TravelMapList", Some("L")),
    ("TalkTellMeAbout", Some("A")),
    ("TalkWhereIs", Some("W")),
    ("TalkCategoryLocation", Some("L")),
    ("TalkCategoryPeople", Some("P")),
    ("TalkCategoryThings", Some("T")),
    ("TalkCategoryWork", Some("J")),
    ("TalkAsk", Some("O")),
    ("TalkExit", Some("G")),
    ("TalkCopy", Some("C")),
    ("TalkTonePolite", Some("F1")),
    ("TalkToneNormal", Some("F2")),
    ("TalkToneBlunt", Some("F3")),
    ("SpellbookDelete", Some("L")),
    ("SpellbookUp", Some("U")),
    ("SpellbookSort", Some("S")),
    ("SpellbookDown", Some("D")),
    ("SpellbookBuy", Some("B")),
    ("SpellbookExit", Some("E")),
    ("TravelBegin", Some("B")),
    ("TravelExit", Some("E")),
    ("TravelSpeedToggle", Some("S")),
    ("TravelTransportModeToggle", Some("T")),
    ("TravelInnCampOutToggle", Some("N")),
    ("CharacterSheetName", Some("N")),
    ("CharacterSheetLevel", Some("V")),
    ("CharacterSheetGold", Some("G")),
    ("CharacterSheetHealth", Some("H")),
    ("CharacterSheetAffiliations", Some("A")),
    ("CharacterSheetPrimarySkills", Some("F1")),
    ("CharacterSheetMajorSkills", Some("F2")),
    ("CharacterSheetMinorSkills", Some("F3")),
    ("CharacterSheetMiscSkills", Some("F4")),
    ("CharacterSheetInventory", Some("I")),
    ("CharacterSheetSpellbook", Some("S")),
    ("CharacterSheetLogbook", Some("L")),
    ("CharacterSheetHistory", Some("T")),
    ("CharacterSheetExit", Some("E")),
    ("HistoryNextPage", Some("DownArrow")),
    ("HistoryPreviousPage", Some("UpArrow")),
    ("HistoryExit", Some("E")),
    ("JournalNextCategory", Some("N")),
    ("JournalNextPage", Some("DownArrow")),
    ("JournalPreviousPage", Some("UpArrow")),
    ("JournalExit", Some("E")),
    ("InventoryWeapons", Some("F1")),
    ("InventoryMagic", Some("F2")),
    ("InventoryClothing", Some("F3")),
    ("InventoryIngredients", Some("F4")),
    ("InventoryWagon", Some("W")),
    ("InventoryInfo", Some("I")),
    ("InventoryEquip", Some("E")),
    ("InventoryRemove", Some("R")),
    ("InventoryUse", Some("U")),
    ("InventoryGold", Some("G")),
    ("InventoryExit", Some("X")),
    ("MerchantRepair", Some("R")),
    ("MerchantTalk", Some("T")),
    ("MerchantSell", Some("S")),
    ("MerchantExit", Some("E")),
    ("TradeWagon", Some("W")),
    ("TradeInfo", Some("I")),
    ("TradeSelect", Some("S")),
    ("TradeSteal", Some("T")),
    ("TradeBuy", Some("B")),
    ("TradeIdentify", Some("D")),
    ("TradeRepair", Some("R")),
    ("TradeSell", Some("L")),
    ("TradeClear", Some("C")),
    ("TradeExit", Some("X")),
    ("TavernRoom", Some("R")),
    ("TavernTalk", Some("T")),
    ("TavernFood", Some("F")),
    ("TavernExit", Some("G")),
    ("GuildsJoin", Some("J")),
    ("GuildsTalk", Some("T")),
    ("GuildsExit", Some("E")),
    ("GuildsTraining", Some("R")),
    ("GuildsGetQuest", Some("G")),
    ("GuildsRepair", Some("R")),
    ("GuildsIdentify", Some("I")),
    ("GuildsDonate", Some("D")),
    ("GuildsCure", Some("C")),
    ("GuildsBuyPotions", Some("B")),
    ("GuildsMakePotions", Some("M")),
    ("GuildsBuySpells", Some("B")),
    ("GuildsMakeSpells", Some("M")),
    ("GuildsBuyMagicItems", Some("B")),
    ("GuildsMakeMagicItems", Some("M")),
    ("GuildsSellMagicItems", Some("S")),
    ("GuildsTeleport", Some("L")),
    ("GuildsDaedraSummon", Some("D")),
    ("GuildsSpymaster", Some("S")),
    ("GuildsBuySoulgems", Some("B")),
    ("GuildsReceiveArmor", Some("R")),
    ("GuildsReceiveHouse", Some("R")),
    ("WitchesTalk", Some("T")),
    ("WitchesDaedraSummon", Some("D")),
    ("WitchesQuest", Some("Q")),
    ("WitchesExit", Some("E")),
    ("SpellMakerAddEffect", Some("A")),
    ("SpellMakerBuySpell", Some("B")),
    ("SpellMakerNewSpell", Some("W")),
    ("SpellMakerExit", Some("E")),
    ("SpellMakerNameSpell", Some("N")),
    ("SpellMakerTargetCaster", Some("Shift-C")),
    ("SpellMakerTargetTouch", Some("Shift-T")),
    ("SpellMakerTargetSingleAtRange", Some("Shift-S")),
    ("SpellMakerTargetAroundCaster", Some("Shift-A")),
    ("SpellMakerTargetAreaAtRange", Some("Shift-R")),
    ("SpellMakerElementFire", Some("Ctrl-F")),
    ("SpellMakerElementCold", Some("Ctrl-C")),
    ("SpellMakerElementPoison", Some("Ctrl-P")),
    ("SpellMakerElementShock", Some("Ctrl-S")),
    ("SpellMakerElementMagic", Some("Ctrl-M")),
    ("SpellMakerNextIcon", Some("F1")),
    ("SpellMakerPrevIcon", Some("F2")),
    ("SpellMakerSelectIcon", Some("I")),
    ("AutomapSwitchAutomapGridMode", Some("Space")),
    ("AutomapResetView", Some("Backspace")),
    ("AutomapResetRotationPivotAxisView", Some("Ctrl-Backspace")),
    ("AutomapSwitchFocusToNextBeaconObject", Some("Tab")),
    ("AutomapSwitchToNextAutomapRenderMode", Some("Return")),
    ("AutomapSwitchToAutomapRenderModeCutout", Some("F2")),
    ("AutomapSwitchToAutomapRenderModeWireframe", Some("F3")),
    ("AutomapSwitchToAutomapRenderModeTransparent", Some("F4")),
    ("AutomapSwitchToAutomapBackgroundOriginal", Some("F5")),
    ("AutomapSwitchToAutomapBackgroundAlternative1", Some("F6")),
    ("AutomapSwitchToAutomapBackgroundAlternative2", Some("F7")),
    ("AutomapSwitchToAutomapBackgroundAlternative3", Some("F8")),
    ("AutomapMoveLeft", Some("LeftArrow")),
    ("AutomapMoveRight", Some("RightArrow")),
    ("AutomapMoveForward", Some("UpArrow")),
    ("AutomapMoveBackward", Some("DownArrow")),
    ("AutomapMoveRotationPivotAxisLeft", Some("Ctrl-LeftArrow")),
    ("AutomapMoveRotationPivotAxisRight", Some("Ctrl-RightArrow")),
    ("AutomapMoveRotationPivotAxisForward", Some("Ctrl-UpArrow")),
    ("AutomapMoveRotationPivotAxisBackward", Some("Ctrl-DownArrow")),
    ("AutomapRotateLeft", Some("Alt-LeftArrow")),
    ("AutomapRotateRight", Some("Alt-RightArrow")),
    ("AutomapRotateCameraLeft", Some("Shift-LeftArrow")),
    ("AutomapRotateCameraRight", Some("Shift-RightArrow")),
    ("AutomapRotateCameraOnCameraYZplaneAroundObjectUp", Some("Shift-UpArrow")),
    ("AutomapRotateCameraOnCameraYZplaneAroundObjectDown", Some("Shift-DownArrow")),
    ("AutomapUpstairs", Some("PageUp")),
    ("AutomapDownstairs", Some("PageDown")),
    ("AutomapIncreaseSliceLevel", Some("Ctrl-PageUp")),
    ("AutomapDecreaseSliceLevel", Some("Ctrl-PageDown")),
    ("AutomapZoomIn", Some("KeypadPlus")),
    ("AutomapZoomOut", Some("KeypadMinus")),
    ("AutomapIncreaseCameraFieldOfFiew", Some("KeypadMultiply")),
    ("AutomapDecreaseCameraFieldOfFiew", Some("KeypadDivide")),
    ("ExtAutomapFocusPlayerPosition", Some("Tab")),
    ("ExtAutomapResetView", Some("Backspace")),
    ("ExtAutomapSwitchToNextExteriorAutomapViewMode", Some("Return")),
    ("ExtAutomapSwitchToExteriorAutomapViewModeOriginal", Some("F2")),
    ("ExtAutomapSwitchToExteriorAutomapViewModeExtra", Some("F3")),
    ("ExtAutomapSwitchToExteriorAutomapViewModeAll", Some("F4")),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundOriginal", Some("F5")),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1", Some("F6")),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2", Some("F7")),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3", Some("F8")),
    ("ExtAutomapMoveLeft", Some("LeftArrow")),
    ("ExtAutomapMoveRight", Some("RightArrow")),
    ("ExtAutomapMoveForward", Some("UpArrow")),
    ("ExtAutomapMoveBackward", Some("DownArrow")),
    ("ExtAutomapMoveToWestLocationBorder", Some("Shift-LeftArrow")),
    ("ExtAutomapMoveToEastLocationBorder", Some("Shift-RightArrow")),
    ("ExtAutomapMoveToNorthLocationBorder", Some("Shift-UpArrow")),
    ("ExtAutomapMoveToSouthLocationBorder", Some("Shift-DownArrow")),
    ("ExtAutomapRotateLeft", Some("Ctrl-LeftArrow")),
    ("ExtAutomapRotateRight", Some("Ctrl-RightArrow")),
    ("ExtAutomapRotateAroundPlayerPosLeft", Some("Alt-LeftArrow")),
    ("ExtAutomapRotateAroundPlayerPosRight", Some("Alt-RightArrow")),
    ("ExtAutomapUpstairs", Some("PageUp")),
    ("ExtAutomapDownstairs", Some("PageDown")),
    ("ExtAutomapZoomIn", Some("KeypadPlus")),
    ("ExtAutomapZoomOut", Some("KeypadMinus")),
    ("ExtAutomapMaxZoom1", Some("Ctrl-PageUp")),
    ("ExtAutomapMinZoom1", Some("Ctrl-PageDown")),
    ("ExtAutomapMinZoom2", Some("Ctrl-KeypadPlus")),
    ("ExtAutomapMaxZoom2", Some("Ctrl-KeypadMinus")),
];
