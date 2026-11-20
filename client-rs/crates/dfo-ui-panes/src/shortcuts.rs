//! DFU's dialog shortcuts (`src/systems/dialogShortcuts.js`, DaggerfallShortcut): the default table every classic
//! window reads its hotkeys from, a binding's text parsed (`fromString`), the modifier law (`checkSetModifiers`), the
//! tip's words (`sequenceString`) and `firstHotkey`. Input mapping only: what a press then does is the window's.

/// `MOD`: the modifier bits; a side's bit also sets its virtual one.
pub mod m {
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
    pub const VIRTUAL: u32 = CTRL | SHIFT | ALT;
}

/// A binding: the key's `KeyboardEvent.code` (none when unbound) and its modifiers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sequence {
    pub code: Option<String>,
    pub modifiers: u32,
}

/// `hotkeySequence`: a side's modifier sets the virtual one too.
pub fn sequence(code: Option<String>, modifiers: u32) -> Sequence {
    let mut mods = modifiers;
    if mods & (m::LEFT_CTRL | m::RIGHT_CTRL) != 0 {
        mods |= m::CTRL;
    }
    if mods & (m::LEFT_SHIFT | m::RIGHT_SHIFT) != 0 {
        mods |= m::SHIFT;
    }
    if mods & (m::LEFT_ALT | m::RIGHT_ALT) != 0 {
        mods |= m::ALT;
    }
    Sequence { code, modifiers: mods }
}

/// `keyCode`: Unity's KeyCode name as a browser code.
pub fn key_code(name: &str) -> Option<String> {
    let named = match name {
        "Return" => "Enter",
        "Space" => "Space",
        "Backspace" => "Backspace",
        "Tab" => "Tab",
        "Escape" => "Escape",
        "LeftArrow" => "ArrowLeft",
        "RightArrow" => "ArrowRight",
        "UpArrow" => "ArrowUp",
        "DownArrow" => "ArrowDown",
        "PageUp" => "PageUp",
        "PageDown" => "PageDown",
        "Home" => "Home",
        "End" => "End",
        "Insert" => "Insert",
        "Delete" => "Delete",
        "KeypadPlus" => "NumpadAdd",
        "KeypadMinus" => "NumpadSubtract",
        "KeypadMultiply" => "NumpadMultiply",
        "KeypadDivide" => "NumpadDivide",
        "KeypadEnter" => "NumpadEnter",
        "KeypadPeriod" => "NumpadDecimal",
        "LeftShift" => "ShiftLeft",
        "RightShift" => "ShiftRight",
        "LeftControl" => "ControlLeft",
        "RightControl" => "ControlRight",
        "LeftAlt" => "AltLeft",
        "RightAlt" => "AltRight",
        _ => "",
    };
    if !named.is_empty() {
        return Some(named.into());
    }
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphabetic() {
            return Some(format!("Key{}", c.to_ascii_uppercase()));
        }
    }
    if let Some(n) = name.strip_prefix('F').and_then(|d| d.parse::<u32>().ok()) {
        if (1..=15).contains(&n) && !name[1..].starts_with('0') {
            return Some(name.into());
        }
    }
    if let Some(d) = one_digit(name.strip_prefix("Alpha")) {
        return Some(format!("Digit{d}"));
    }
    if let Some(d) = one_digit(name.strip_prefix("Keypad")) {
        return Some(format!("Numpad{d}"));
    }
    None
}

fn one_digit(rest: Option<&str>) -> Option<&str> {
    rest.filter(|d| d.len() == 1 && d.as_bytes()[0].is_ascii_digit())
}

/// `fromString`: `"Shift-C"`, `"Ctrl-F"`, `"F1"`, `"None"`.
pub fn from_string(text: &str) -> Sequence {
    let name = text.trim();
    if name.is_empty() || name == "None" {
        return Sequence::default();
    }
    let words: Vec<&str> = name.split('-').collect();
    let Some(code) = key_code(words[words.len() - 1].trim()) else { return Sequence::default() };
    let mut mods = m::NONE;
    for w in &words[..words.len() - 1] {
        let bit = match w.trim().to_lowercase().as_str() {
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
            _ => return Sequence::default(),
        };
        mods |= bit;
    }
    sequence(Some(code), mods)
}

/// `checkSetModifiers`: every triggering modifier held, and no other virtual one.
pub fn check_set_modifiers(pressed: u32, triggering: u32) -> bool {
    pressed & triggering == triggering && pressed & (m::VIRTUAL & !triggering) == 0
}

/// `sequenceString`: a binding as the tip says it.
pub fn sequence_string(seq: &Sequence) -> String {
    let mut out = String::new();
    let mut side = |virt: u32, left: u32, right: u32, name: &str| {
        if seq.modifiers & virt == 0 {
            return;
        }
        let (l, r) = (seq.modifiers & left != 0, seq.modifiers & right != 0);
        out += &match (l, r) {
            (true, false) => format!("Left{name}-"),
            (false, true) => format!("Right{name}-"),
            _ => format!("{name}-"),
        };
    };
    side(m::CTRL, m::LEFT_CTRL, m::RIGHT_CTRL, "Ctrl");
    side(m::ALT, m::LEFT_ALT, m::RIGHT_ALT, "Alt");
    side(m::SHIFT, m::LEFT_SHIFT, m::RIGHT_SHIFT, "Shift");
    out + seq.code.as_deref().unwrap_or("None")
}

/// `normalizeCode`: the overlay's words (`confirm`, `back`, `char:x` ...) as key codes.
pub fn normalize_code(code: &str) -> Option<String> {
    if let Some(ch) = code.strip_prefix("char:") {
        let mut it = ch.chars();
        return match (it.next(), it.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => Some(format!("Key{}", c.to_ascii_uppercase())),
            (Some(c), None) if c.is_ascii_digit() => Some(format!("Digit{c}")),
            (Some(' '), None) => Some("Space".into()),
            _ => None,
        };
    }
    Some(
        match code {
            "confirm" => "Enter",
            "back" => "Escape",
            "up" => "ArrowUp",
            "down" => "ArrowDown",
            "backspace" => "Backspace",
            c => c,
        }
        .into(),
    )
}

/// `SHORTCUT_TEXT`: DialogShortcuts.txt's defaults, in `BUTTONS` order.
pub const SHORTCUT_TEXT: &[(&str, &str)] = &[
    ("Accept", "A"),
    ("Reject", "R"),
    ("Cancel", "C"),
    ("Yes", "Y"),
    ("No", "N"),
    ("OK", "O"),
    ("Male", "M"),
    ("Female", "F"),
    ("Add", "A"),
    ("Delete", "D"),
    ("Edit", "E"),
    ("Copy", "C"),
    ("Guilty", "G"),
    ("NotGuilty", "N"),
    ("Debate", "D"),
    ("Lie", "L"),
    ("Anchor", "A"),
    ("Teleport", "T"),
    ("GameSetupPlay", "P"),
    ("GameSetupAdvancedSettings", "A"),
    ("GameSetupMods", "M"),
    ("GameSetupClose", "C"),
    ("GameSetupBackToOptions", "O"),
    ("GameSetupRestart", "R"),
    ("GameSetupRefresh", "R"),
    ("GameSetupSaveAndClose", "S"),
    ("GameSetupExit", "E"),
    ("MainMenuLoad", "L"),
    ("MainMenuStart", "S"),
    ("MainMenuExit", "E"),
    ("ResetBonusPool", "Ctrl-U"),
    ("OptionsExit", "E"),
    ("OptionsContinue", "C"),
    ("OptionsSave", "S"),
    ("OptionsLoad", "L"),
    ("OptionsControls", "N"),
    ("OptionsFullScreen", "F"),
    ("OptionsHeadBobbing", "H"),
    ("OptionsDropdown", "D"),
    ("Pause", "Shift-Escape"),
    ("LargeHUDToggle", "F10"),
    ("HUDToggle", "Shift-F10"),
    ("ToggleRetroPP", "Shift-F11"),
    ("DebuggerToggle", "Ctrl-Shift-D"),
    ("DebuggerPrevQuest", "Ctrl-Shift-LeftArrow"),
    ("DebuggerNextQuest", "Ctrl-Shift-RightArrow"),
    ("DebuggerPrevMarker", "Ctrl-Shift-UpArrow"),
    ("DebuggerNextMarker", "Ctrl-Shift-DownArrow"),
    ("RestForAWhile", "F"),
    ("RestUntilHealed", "U"),
    ("RestLoiter", "L"),
    ("RestStop", "S"),
    ("TransportFoot", "F"),
    ("TransportHorse", "H"),
    ("TransportCart", "C"),
    ("TransportShip", "S"),
    ("TransportExit", "E"),
    ("TravelMapFind", "F"),
    ("TravelMapList", "L"),
    ("TalkTellMeAbout", "A"),
    ("TalkWhereIs", "W"),
    ("TalkCategoryLocation", "L"),
    ("TalkCategoryPeople", "P"),
    ("TalkCategoryThings", "T"),
    ("TalkCategoryWork", "J"),
    ("TalkAsk", "O"),
    ("TalkExit", "G"),
    ("TalkCopy", "C"),
    ("TalkTonePolite", "F1"),
    ("TalkToneNormal", "F2"),
    ("TalkToneBlunt", "F3"),
    ("SpellbookDelete", "L"),
    ("SpellbookUp", "U"),
    ("SpellbookSort", "S"),
    ("SpellbookDown", "D"),
    ("SpellbookBuy", "B"),
    ("SpellbookExit", "E"),
    ("TravelBegin", "B"),
    ("TravelExit", "E"),
    ("TravelSpeedToggle", "S"),
    ("TravelTransportModeToggle", "T"),
    ("TravelInnCampOutToggle", "N"),
    ("CharacterSheetName", "N"),
    ("CharacterSheetLevel", "V"),
    ("CharacterSheetGold", "G"),
    ("CharacterSheetHealth", "H"),
    ("CharacterSheetAffiliations", "A"),
    ("CharacterSheetPrimarySkills", "F1"),
    ("CharacterSheetMajorSkills", "F2"),
    ("CharacterSheetMinorSkills", "F3"),
    ("CharacterSheetMiscSkills", "F4"),
    ("CharacterSheetInventory", "I"),
    ("CharacterSheetSpellbook", "S"),
    ("CharacterSheetLogbook", "L"),
    ("CharacterSheetHistory", "T"),
    ("CharacterSheetExit", "E"),
    ("HistoryNextPage", "DownArrow"),
    ("HistoryPreviousPage", "UpArrow"),
    ("HistoryExit", "E"),
    ("JournalNextCategory", "N"),
    ("JournalNextPage", "DownArrow"),
    ("JournalPreviousPage", "UpArrow"),
    ("JournalExit", "E"),
    ("InventoryWeapons", "F1"),
    ("InventoryMagic", "F2"),
    ("InventoryClothing", "F3"),
    ("InventoryIngredients", "F4"),
    ("InventoryWagon", "W"),
    ("InventoryInfo", "I"),
    ("InventoryEquip", "E"),
    ("InventoryRemove", "R"),
    ("InventoryUse", "U"),
    ("InventoryGold", "G"),
    ("InventoryExit", "X"),
    ("MerchantRepair", "R"),
    ("MerchantTalk", "T"),
    ("MerchantSell", "S"),
    ("MerchantExit", "E"),
    ("TradeWagon", "W"),
    ("TradeInfo", "I"),
    ("TradeSelect", "S"),
    ("TradeSteal", "T"),
    ("TradeBuy", "B"),
    ("TradeIdentify", "D"),
    ("TradeRepair", "R"),
    ("TradeSell", "L"),
    ("TradeClear", "C"),
    ("TradeExit", "X"),
    ("TavernRoom", "R"),
    ("TavernTalk", "T"),
    ("TavernFood", "F"),
    ("TavernExit", "G"),
    ("GuildsJoin", "J"),
    ("GuildsTalk", "T"),
    ("GuildsExit", "E"),
    ("GuildsTraining", "R"),
    ("GuildsGetQuest", "G"),
    ("GuildsRepair", "R"),
    ("GuildsIdentify", "I"),
    ("GuildsDonate", "D"),
    ("GuildsCure", "C"),
    ("GuildsBuyPotions", "B"),
    ("GuildsMakePotions", "M"),
    ("GuildsBuySpells", "B"),
    ("GuildsMakeSpells", "M"),
    ("GuildsBuyMagicItems", "B"),
    ("GuildsMakeMagicItems", "M"),
    ("GuildsSellMagicItems", "S"),
    ("GuildsTeleport", "L"),
    ("GuildsDaedraSummon", "D"),
    ("GuildsSpymaster", "S"),
    ("GuildsBuySoulgems", "B"),
    ("GuildsReceiveArmor", "R"),
    ("GuildsReceiveHouse", "R"),
    ("WitchesTalk", "T"),
    ("WitchesDaedraSummon", "D"),
    ("WitchesQuest", "Q"),
    ("WitchesExit", "E"),
    ("SpellMakerAddEffect", "A"),
    ("SpellMakerBuySpell", "B"),
    ("SpellMakerNewSpell", "W"),
    ("SpellMakerExit", "E"),
    ("SpellMakerNameSpell", "N"),
    ("SpellMakerTargetCaster", "Shift-C"),
    ("SpellMakerTargetTouch", "Shift-T"),
    ("SpellMakerTargetSingleAtRange", "Shift-S"),
    ("SpellMakerTargetAroundCaster", "Shift-A"),
    ("SpellMakerTargetAreaAtRange", "Shift-R"),
    ("SpellMakerElementFire", "Ctrl-F"),
    ("SpellMakerElementCold", "Ctrl-C"),
    ("SpellMakerElementPoison", "Ctrl-P"),
    ("SpellMakerElementShock", "Ctrl-S"),
    ("SpellMakerElementMagic", "Ctrl-M"),
    ("SpellMakerNextIcon", "F1"),
    ("SpellMakerPrevIcon", "F2"),
    ("SpellMakerSelectIcon", "I"),
    ("AutomapSwitchAutomapGridMode", "Space"),
    ("AutomapResetView", "Backspace"),
    ("AutomapResetRotationPivotAxisView", "Ctrl-Backspace"),
    ("AutomapSwitchFocusToNextBeaconObject", "Tab"),
    ("AutomapSwitchToNextAutomapRenderMode", "Return"),
    ("AutomapSwitchToAutomapRenderModeCutout", "F2"),
    ("AutomapSwitchToAutomapRenderModeWireframe", "F3"),
    ("AutomapSwitchToAutomapRenderModeTransparent", "F4"),
    ("AutomapSwitchToAutomapBackgroundOriginal", "F5"),
    ("AutomapSwitchToAutomapBackgroundAlternative1", "F6"),
    ("AutomapSwitchToAutomapBackgroundAlternative2", "F7"),
    ("AutomapSwitchToAutomapBackgroundAlternative3", "F8"),
    ("AutomapMoveLeft", "LeftArrow"),
    ("AutomapMoveRight", "RightArrow"),
    ("AutomapMoveForward", "UpArrow"),
    ("AutomapMoveBackward", "DownArrow"),
    ("AutomapMoveRotationPivotAxisLeft", "Ctrl-LeftArrow"),
    ("AutomapMoveRotationPivotAxisRight", "Ctrl-RightArrow"),
    ("AutomapMoveRotationPivotAxisForward", "Ctrl-UpArrow"),
    ("AutomapMoveRotationPivotAxisBackward", "Ctrl-DownArrow"),
    ("AutomapRotateLeft", "Alt-LeftArrow"),
    ("AutomapRotateRight", "Alt-RightArrow"),
    ("AutomapRotateCameraLeft", "Shift-LeftArrow"),
    ("AutomapRotateCameraRight", "Shift-RightArrow"),
    ("AutomapRotateCameraOnCameraYZplaneAroundObjectUp", "Shift-UpArrow"),
    ("AutomapRotateCameraOnCameraYZplaneAroundObjectDown", "Shift-DownArrow"),
    ("AutomapUpstairs", "PageUp"),
    ("AutomapDownstairs", "PageDown"),
    ("AutomapIncreaseSliceLevel", "Ctrl-PageUp"),
    ("AutomapDecreaseSliceLevel", "Ctrl-PageDown"),
    ("AutomapZoomIn", "KeypadPlus"),
    ("AutomapZoomOut", "KeypadMinus"),
    ("AutomapIncreaseCameraFieldOfFiew", "KeypadMultiply"),
    ("AutomapDecreaseCameraFieldOfFiew", "KeypadDivide"),
    ("ExtAutomapFocusPlayerPosition", "Tab"),
    ("ExtAutomapResetView", "Backspace"),
    ("ExtAutomapSwitchToNextExteriorAutomapViewMode", "Return"),
    ("ExtAutomapSwitchToExteriorAutomapViewModeOriginal", "F2"),
    ("ExtAutomapSwitchToExteriorAutomapViewModeExtra", "F3"),
    ("ExtAutomapSwitchToExteriorAutomapViewModeAll", "F4"),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundOriginal", "F5"),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1", "F6"),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2", "F7"),
    ("ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3", "F8"),
    ("ExtAutomapMoveLeft", "LeftArrow"),
    ("ExtAutomapMoveRight", "RightArrow"),
    ("ExtAutomapMoveForward", "UpArrow"),
    ("ExtAutomapMoveBackward", "DownArrow"),
    ("ExtAutomapMoveToWestLocationBorder", "Shift-LeftArrow"),
    ("ExtAutomapMoveToEastLocationBorder", "Shift-RightArrow"),
    ("ExtAutomapMoveToNorthLocationBorder", "Shift-UpArrow"),
    ("ExtAutomapMoveToSouthLocationBorder", "Shift-DownArrow"),
    ("ExtAutomapRotateLeft", "Ctrl-LeftArrow"),
    ("ExtAutomapRotateRight", "Ctrl-RightArrow"),
    ("ExtAutomapRotateAroundPlayerPosLeft", "Alt-LeftArrow"),
    ("ExtAutomapRotateAroundPlayerPosRight", "Alt-RightArrow"),
    ("ExtAutomapUpstairs", "PageUp"),
    ("ExtAutomapDownstairs", "PageDown"),
    ("ExtAutomapZoomIn", "KeypadPlus"),
    ("ExtAutomapZoomOut", "KeypadMinus"),
    ("ExtAutomapMaxZoom1", "Ctrl-PageUp"),
    ("ExtAutomapMinZoom1", "Ctrl-PageDown"),
    ("ExtAutomapMinZoom2", "Ctrl-KeypadPlus"),
    ("ExtAutomapMaxZoom2", "Ctrl-KeypadMinus"),
];

/// `shortcutBinding`: a button's default binding (unbound when the table has no row).
pub fn shortcut_binding(button: &str) -> Sequence {
    SHORTCUT_TEXT.iter().find(|(b, _)| *b == button).map_or_else(Sequence::default, |(_, t)| from_string(t))
}

/// `hotkeyHit`: `code` with the held modifiers (`mods`, from [`keyboard_modifiers`]) presses `button`.
pub fn hotkey_hit(button: &str, code: &str, mods: u32) -> bool {
    let seq = shortcut_binding(button);
    match (&seq.code, normalize_code(code)) {
        (Some(want), Some(got)) if *want == got => check_set_modifiers(mods, seq.modifiers),
        _ => false,
    }
}

/// `firstHotkey`: the first of `buttons` the key presses.
pub fn first_hotkey<'a>(buttons: &[&'a str], code: &str, mods: u32) -> Option<&'a str> {
    buttons.iter().copied().find(|b| hotkey_hit(b, code, mods))
}

/// `keyboardModifiers` from an event's flags (no side known: the virtual bits only).
pub fn keyboard_modifiers(ctrl: bool, shift: bool, alt: bool) -> u32 {
    (if ctrl { m::CTRL } else { 0 }) | (if shift { m::SHIFT } else { 0 }) | (if alt { m::ALT } else { 0 })
}

/// A tip with its binding: `"Add effect (A)"`, or the words alone when unbound.
pub fn tip_with_key(text: &str, button: &str) -> String {
    let seq = shortcut_binding(button);
    if seq.code.is_some() {
        format!("{text} ({})", sequence_string(&seq))
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_parse_and_match() {
        assert_eq!(from_string("Shift-C"), sequence(Some("KeyC".into()), m::SHIFT));
        assert_eq!(from_string("Ctrl-F").modifiers, m::CTRL);
        assert_eq!(from_string("F1").code.as_deref(), Some("F1"));
        assert_eq!(from_string("Bogus-A"), Sequence::default());
        assert_eq!(from_string("Alpha3").code.as_deref(), Some("Digit3"));
        assert_eq!(
            first_hotkey(&["SpellMakerTargetCaster", "SpellMakerExit"], "KeyC", m::SHIFT),
            Some("SpellMakerTargetCaster")
        );
        assert_eq!(first_hotkey(&["SpellMakerTargetCaster"], "KeyC", m::NONE), None);
        assert_eq!(first_hotkey(&["SpellMakerExit"], "KeyE", m::SHIFT), None, "an extra modifier refuses");
        assert_eq!(tip_with_key("Exit", "SpellMakerExit"), "Exit (KeyE)");
        assert_eq!(normalize_code("char:a").as_deref(), Some("KeyA"));
    }
}
