//! The automaps' button tips (`src/ui/automap/automapText.js`): DFU's Internal_Strings tips with each `{n}` filled by
//! the hotkey its button has, the map's own key's clash moved to Home. The hotkeys are dfo-sysa's
//! `dialogShortcuts` port; the English strings are the JS's fallbacks (a locale's table is the text loader's).

use dfo_sysa::dialog_shortcuts::{hotkey_sequence, sequence_string, shortcut_binding, HotkeySequence};

pub const AUTOMAP_FALLBACK_KEY: &str = "Home";

/// `AUTOMAP_STRINGS` and `EXTERIOR_AUTOMAP_STRINGS` in English (the `\r`s are DFU's literal two characters).
pub const AUTOMAP_STRINGS: &[(&str, &str)] = &[
    ("automapToolTipTextGridButton", "left click: switch between 2D top view and 3D view (hotkey: {0})\\rright click: reset rot. axis to player pos (hotkey: {1})\\rmouse wheel up while over btn: inc. perspective (only 3D mode)\\rmouse wheel down while over btn: dec. perspective (only 3D mode)"),
    ("automapToolTipForwardButton", "left click: move viewpoint forward (hotkey: {0})\\rright click: move rotation axis forward (hotkey: {1})"),
    ("automapToolTipBackwardButton", "left click: move viewpoint backwards (hotkey: {0})\\rright click: move rotation axis backwards (hotkey: {1})"),
    ("automapToolTipLeftButton", "left click: move viewpoint to the left (hotkey: {0})\\rright click: move rotation axis to the left (hotkey: {1})"),
    ("automapToolTipRightButton", "left click: move viewpoint to the right (hotkey: {0})\\rright click: move rotation axis to the right (hotkey: {1})"),
    ("automapToolTipRotateLeftButton", "left click: rotate dungeon to the left (hotkey: {0})\\rright click: rotate camera to the left (hotkey: {1})"),
    ("automapToolTipRotateRightButton", "left click: rotate dungeon to the right (hotkey: {0})\\rright click: rotate camera to the right (hotkey: {1})"),
    ("automapToolTipUpstairsButton", "left click: increase viewpoint (hotkey: {0})\\rright click: increase slice level (hotkey: {1})\\rslice level can also be adjusted by holding down middle mouse btn\\r\\rhint: different render modes may show hidden geometry:\\rhotkey {2}: cutout mode\\rhotkey {3}: wireframe mode\\rhotkey {4}: transparent mode\\rswitch between modes with return key\\r"),
    ("automapToolTipDownstairsButton", "left click: decrease viewpoint (hotkey: {0})\\rright click: decrease slice level (hotkey: {1})\\rslice level can also be adjusted by holding down middle mouse btn\\r\\rhint: different render modes may show hidden geometry:\\rhotkey {2}: cutout mode\\rhotkey {3}: wireframe mode\\rhotkey {4}: transparent mode\\rswitch between modes with return key\\r"),
    ("automapToolTipPanelCompass", "left click: toggle focus (hotkey: {0})\\rbeacons: red ... player, green ... entrance, blue ... rotation axis\\r\\rright click: reset view (hotkey: {1})\\r\\rdouble-click left mouse btn in window to create+edit marker note\\rdouble-click left mouse btn (+Ctrl key) in window to create marker\\rdouble-click left mouse btn on a marker to add/edit a note\\rdouble-click right mouse btn on a marker to delete it\\rdouble-click right mouse btn in window to position rotation axis\\rdouble-click middle mouse btn in window to center view\\rdouble-click left mouse btn on discovered portal marker to jump\\rto connected teleporter portal"),
    ("automapPlayerPositionBeacon", "player position beacon"),
    ("automapRotationPivotAxis", "rotation pivot axis"),
    ("automapEntranceExitPositionBeacon", "entrance/exit position beacon"),
    ("automapEntranceExit", "entrance/exit"),
    ("automapPlayerMarker", "player marker"),
    ("automapTeleporterEntrance", "teleporter (entrance)"),
    ("automapTeleporterExit", "teleporter (exit)"),
    ("youNote", "You note: "),
    ("exteriorAutomapToolTipTextGridButton", "left click: switch to next view mode (hotkey: {0})\\ravailable view modes are:\\r- original (hotkey {1})\\r- extra: includes extra buildings (hotkey {2})\\r- all: includes extra buildings, ground flats (hotkey {3})\\rswitch background texture with {4}, {5}, {6}, {7}"),
    ("exteriorAutomapToolTipForwardButton", "left click: move up (hotkey: {0})\\rright click: move to north location border (hotkey: {1})"),
    ("exteriorAutomapToolTipBackwardButton", "left click: move down (hotkey: {0})\\rright click: move to south location border (hotkey: {1})"),
    ("exteriorAutomapToolTipLeftButton", "left click: move to the left (hotkey: {0})\\rright click: move to west location border (hotkey: {1})"),
    ("exteriorAutomapToolTipRightButton", "left click: move to the right (hotkey: {0})\\rright click: move to east location border (hotkey: {1})"),
    ("exteriorAutomapToolTipRotateLeftButton", "left click: rotate map to the left (hotkey: {0})\\rright click: rotate map around the player position\\rto the left  (hotkey: {1})"),
    ("exteriorAutomapToolTipRotateRightButton", "left click: rotate map to the right (hotkey: {0})\\rright click: rotate map around the player position\\rto the right (hotkey: {1})"),
    ("exteriorAutomapToolTipUpstairsButton", "left click: zoom in (hotkey: {0})\\rright click: apply maximum zoom)"),
    ("exteriorAutomapToolTipDownstairsButton", "left click: zoom out (hotkey: {0}\\rright click: apply minimum zoom)"),
    ("exteriorAutomapToolTipPanelCompass", "left click: focus player position (hotkey: {0})\\rright click: reset view (hotkey: {1})"),
];

/// `AUTOMAP_TOOLTIPS`: a tip rect to its string key and the buttons its {n} name.
const AUTOMAP_TOOLTIPS: &[(&str, &str, &[&str])] = &[
    ("grid", "automapToolTipTextGridButton", &["AutomapSwitchAutomapGridMode", "AutomapResetRotationPivotAxisView"]),
    ("forward", "automapToolTipForwardButton", &["AutomapMoveForward", "AutomapMoveRotationPivotAxisForward"]),
    ("backward", "automapToolTipBackwardButton", &["AutomapMoveBackward", "AutomapMoveRotationPivotAxisBackward"]),
    ("left", "automapToolTipLeftButton", &["AutomapMoveLeft", "AutomapMoveRotationPivotAxisLeft"]),
    ("right", "automapToolTipRightButton", &["AutomapMoveRight", "AutomapMoveRotationPivotAxisRight"]),
    ("rotateLeft", "automapToolTipRotateLeftButton", &["AutomapRotateLeft", "AutomapRotateCameraLeft"]),
    ("rotateRight", "automapToolTipRotateRightButton", &["AutomapRotateRight", "AutomapRotateCameraRight"]),
    (
        "upstairs",
        "automapToolTipUpstairsButton",
        &[
            "AutomapUpstairs",
            "AutomapIncreaseSliceLevel",
            "AutomapSwitchToAutomapRenderModeCutout",
            "AutomapSwitchToAutomapRenderModeWireframe",
            "AutomapSwitchToAutomapRenderModeTransparent",
        ],
    ),
    (
        "downstairs",
        "automapToolTipDownstairsButton",
        &[
            "AutomapDownstairs",
            "AutomapDecreaseSliceLevel",
            "AutomapSwitchToAutomapRenderModeCutout",
            "AutomapSwitchToAutomapRenderModeWireframe",
            "AutomapSwitchToAutomapRenderModeTransparent",
        ],
    ),
    ("compass", "automapToolTipPanelCompass", &["AutomapSwitchFocusToNextBeaconObject", "AutomapResetView"]),
];

/// `EXTERIOR_AUTOMAP_TOOLTIPS`: a tip rect to its string key and the buttons its {n} name.
const EXTERIOR_AUTOMAP_TOOLTIPS: &[(&str, &str, &[&str])] = &[
    (
        "grid",
        "exteriorAutomapToolTipTextGridButton",
        &[
            "ExtAutomapSwitchToNextExteriorAutomapViewMode",
            "ExtAutomapSwitchToExteriorAutomapViewModeOriginal",
            "ExtAutomapSwitchToExteriorAutomapViewModeExtra",
            "ExtAutomapSwitchToExteriorAutomapViewModeAll",
            "ExtAutomapSwitchToExteriorAutomapBackgroundOriginal",
            "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1",
            "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2",
            "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3",
        ],
    ),
    (
        "forward",
        "exteriorAutomapToolTipForwardButton",
        &["ExtAutomapMoveForward", "ExtAutomapMoveToNorthLocationBorder"],
    ),
    (
        "backward",
        "exteriorAutomapToolTipBackwardButton",
        &["ExtAutomapMoveBackward", "ExtAutomapMoveToSouthLocationBorder"],
    ),
    ("left", "exteriorAutomapToolTipLeftButton", &["ExtAutomapMoveLeft", "ExtAutomapMoveToWestLocationBorder"]),
    ("right", "exteriorAutomapToolTipRightButton", &["ExtAutomapMoveRight", "ExtAutomapMoveToEastLocationBorder"]),
    (
        "rotateLeft",
        "exteriorAutomapToolTipRotateLeftButton",
        &["ExtAutomapRotateLeft", "ExtAutomapRotateAroundPlayerPosLeft"],
    ),
    (
        "rotateRight",
        "exteriorAutomapToolTipRotateRightButton",
        &["ExtAutomapRotateRight", "ExtAutomapRotateAroundPlayerPosRight"],
    ),
    ("upstairs", "exteriorAutomapToolTipUpstairsButton", &["ExtAutomapZoomIn"]),
    ("downstairs", "exteriorAutomapToolTipDownstairsButton", &["ExtAutomapZoomOut"]),
    ("compass", "exteriorAutomapToolTipPanelCompass", &["ExtAutomapFocusPlayerPosition", "ExtAutomapResetView"]),
];

/// `shortcutOrFallback(button, automapBinding)`: the button's hotkey, moved to Home (its modifiers kept) where it is
/// the key that opens the map itself.
pub fn shortcut_or_fallback(button: &str, automap_binding: Option<&str>) -> HotkeySequence {
    let seq = shortcut_binding(button, None);
    match automap_binding {
        Some(b) if !b.is_empty() && seq.code.as_deref() == Some(b) => {
            hotkey_sequence(Some(AUTOMAP_FALLBACK_KEY), seq.modifiers)
        }
        _ => seq,
    }
}

/// `automapText(key, buttons, automapBinding)`: the string with each `{n}` that names a button filled with its hotkey;
/// empty for an unknown key.
pub fn automap_text(key: &str, buttons: &[&str], automap_binding: Option<&str>) -> String {
    let Some(raw) = AUTOMAP_STRINGS.iter().find(|(k, _)| *k == key).map(|(_, v)| *v) else { return String::new() };
    let mut out = String::new();
    let mut rest = raw;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && tail.as_bytes().get(digits) == Some(&b'}') {
            let i: usize = tail[..digits].parse().unwrap_or(usize::MAX);
            match buttons.get(i) {
                Some(b) if !b.is_empty() => out.push_str(&sequence_string(&shortcut_or_fallback(b, automap_binding))),
                _ => out.push_str(&rest[open..open + digits + 2]),
            }
            rest = &tail[digits + 1..];
        } else {
            out.push('{');
            rest = tail;
        }
    }
    out + rest
}

fn tooltip(table: &[(&str, &str, &[&str])], rect: &str, automap_binding: Option<&str>) -> Option<String> {
    table.iter().find(|(r, _, _)| *r == rect).map(|(_, key, buttons)| automap_text(key, buttons, automap_binding))
}

/// `automapTooltipFor(rectName, automapBinding)`: the dungeon map's tip for a button rect, None for an unknown rect.
pub fn automap_tooltip_for(rect: &str, automap_binding: Option<&str>) -> Option<String> {
    tooltip(AUTOMAP_TOOLTIPS, rect, automap_binding)
}

/// `exteriorAutomapTooltipFor(rectName, automapBinding)`: the town map's.
pub fn exterior_automap_tooltip_for(rect: &str, automap_binding: Option<&str>) -> Option<String> {
    tooltip(EXTERIOR_AUTOMAP_TOOLTIPS, rect, automap_binding)
}
