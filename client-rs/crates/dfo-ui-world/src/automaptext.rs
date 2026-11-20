//! The automap's tooltip text (src/ui/automap/automapText.js): DFU's Internal_Strings rows 874-890 and 908-917
//! verbatim, typos included, and DFU's two rules for filling their `{n}` slots with hotkeys.
//!
//! The rows keep the CSV's two-character `\r` escape between lines, as the JS does; [`tooltip_lines`] splits on it.
//! A slot takes a dialog shortcut's printed sequence (`Ctrl-ArrowUp`), through ShortcutOrFallback: a shortcut whose
//! key code is the player's own AutoMap binding prints the fallback key, `Home`, instead.

/// DaggerfallAutomapWindow.fallbackKey.
pub const AUTOMAP_FALLBACK_KEY: &str = "Home";

/// A dialog shortcut as the table holds it: the modifiers as printed (`"Ctrl-"`, `""`) and the browser key code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence {
    pub mods: String,
    pub code: Option<String>,
}

impl Sequence {
    /// HotkeySequence.ToString: the modifiers, then the code or `None`.
    pub fn print(&self) -> String {
        format!("{}{}", self.mods, self.code.as_deref().unwrap_or("None"))
    }
}

/// DFU's default DialogShortcuts.txt row of each shortcut the automap tooltips name, in browser codes.
// shortcut: DFU defaults only; upgrade when the client reads the player's rebound DialogShortcuts table.
pub fn default_sequence(button: &str) -> Option<Sequence> {
    let (mods, code) = match button {
        "AutomapSwitchAutomapGridMode" => ("", "Space"),
        "AutomapResetView" | "ExtAutomapResetView" => ("", "Backspace"),
        "AutomapResetRotationPivotAxisView" => ("Ctrl-", "Backspace"),
        "AutomapSwitchFocusToNextBeaconObject" | "ExtAutomapFocusPlayerPosition" => ("", "Tab"),
        "ExtAutomapSwitchToNextExteriorAutomapViewMode" => ("", "Enter"),
        "AutomapSwitchToAutomapRenderModeCutout" | "ExtAutomapSwitchToExteriorAutomapViewModeOriginal" => ("", "F2"),
        "AutomapSwitchToAutomapRenderModeWireframe" | "ExtAutomapSwitchToExteriorAutomapViewModeExtra" => ("", "F3"),
        "AutomapSwitchToAutomapRenderModeTransparent" | "ExtAutomapSwitchToExteriorAutomapViewModeAll" => ("", "F4"),
        "ExtAutomapSwitchToExteriorAutomapBackgroundOriginal" => ("", "F5"),
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1" => ("", "F6"),
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2" => ("", "F7"),
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3" => ("", "F8"),
        "AutomapMoveLeft" | "ExtAutomapMoveLeft" => ("", "ArrowLeft"),
        "AutomapMoveRight" | "ExtAutomapMoveRight" => ("", "ArrowRight"),
        "AutomapMoveForward" | "ExtAutomapMoveForward" => ("", "ArrowUp"),
        "AutomapMoveBackward" | "ExtAutomapMoveBackward" => ("", "ArrowDown"),
        "AutomapMoveRotationPivotAxisLeft" | "ExtAutomapRotateLeft" => ("Ctrl-", "ArrowLeft"),
        "AutomapMoveRotationPivotAxisRight" | "ExtAutomapRotateRight" => ("Ctrl-", "ArrowRight"),
        "AutomapMoveRotationPivotAxisForward" => ("Ctrl-", "ArrowUp"),
        "AutomapMoveRotationPivotAxisBackward" => ("Ctrl-", "ArrowDown"),
        "AutomapRotateLeft" | "ExtAutomapRotateAroundPlayerPosLeft" => ("Alt-", "ArrowLeft"),
        "AutomapRotateRight" | "ExtAutomapRotateAroundPlayerPosRight" => ("Alt-", "ArrowRight"),
        "AutomapRotateCameraLeft" | "ExtAutomapMoveToWestLocationBorder" => ("Shift-", "ArrowLeft"),
        "AutomapRotateCameraRight" | "ExtAutomapMoveToEastLocationBorder" => ("Shift-", "ArrowRight"),
        "ExtAutomapMoveToNorthLocationBorder" => ("Shift-", "ArrowUp"),
        "ExtAutomapMoveToSouthLocationBorder" => ("Shift-", "ArrowDown"),
        "AutomapUpstairs" => ("", "PageUp"),
        "AutomapDownstairs" => ("", "PageDown"),
        "AutomapIncreaseSliceLevel" => ("Ctrl-", "PageUp"),
        "AutomapDecreaseSliceLevel" => ("Ctrl-", "PageDown"),
        "ExtAutomapZoomIn" => ("", "NumpadAdd"),
        "ExtAutomapZoomOut" => ("", "NumpadSubtract"),
        _ => return None,
    };
    Some(Sequence { mods: mods.into(), code: Some(code.into()) })
}

/// ShortcutOrFallback: the key code alone is compared with the AutoMap binding; the modifiers stay.
pub fn shortcut_or_fallback(seq: Sequence, automap_binding: Option<&str>) -> Sequence {
    match automap_binding {
        Some(b) if seq.code.as_deref() == Some(b) => Sequence { code: Some(AUTOMAP_FALLBACK_KEY.into()), ..seq },
        _ => seq,
    }
}

/// Internal_Strings.csv:874-890 and 1057, byte for byte (the `\r` is the CSV's escape, not a control character).
pub fn automap_string(key: &str) -> Option<&'static str> {
    Some(match key {
        "automapToolTipTextGridButton" => "left click: switch between 2D top view and 3D view (hotkey: {0})\\rright click: reset rot. axis to player pos (hotkey: {1})\\rmouse wheel up while over btn: inc. perspective (only 3D mode)\\rmouse wheel down while over btn: dec. perspective (only 3D mode)",
        "automapToolTipForwardButton" => "left click: move viewpoint forward (hotkey: {0})\\rright click: move rotation axis forward (hotkey: {1})",
        "automapToolTipBackwardButton" => "left click: move viewpoint backwards (hotkey: {0})\\rright click: move rotation axis backwards (hotkey: {1})",
        "automapToolTipLeftButton" => "left click: move viewpoint to the left (hotkey: {0})\\rright click: move rotation axis to the left (hotkey: {1})",
        "automapToolTipRightButton" => "left click: move viewpoint to the right (hotkey: {0})\\rright click: move rotation axis to the right (hotkey: {1})",
        "automapToolTipRotateLeftButton" => "left click: rotate dungeon to the left (hotkey: {0})\\rright click: rotate camera to the left (hotkey: {1})",
        "automapToolTipRotateRightButton" => "left click: rotate dungeon to the right (hotkey: {0})\\rright click: rotate camera to the right (hotkey: {1})",
        "automapToolTipUpstairsButton" => "left click: increase viewpoint (hotkey: {0})\\rright click: increase slice level (hotkey: {1})\\rslice level can also be adjusted by holding down middle mouse btn\\r\\rhint: different render modes may show hidden geometry:\\rhotkey {2}: cutout mode\\rhotkey {3}: wireframe mode\\rhotkey {4}: transparent mode\\rswitch between modes with return key\\r",
        "automapToolTipDownstairsButton" => "left click: decrease viewpoint (hotkey: {0})\\rright click: decrease slice level (hotkey: {1})\\rslice level can also be adjusted by holding down middle mouse btn\\r\\rhint: different render modes may show hidden geometry:\\rhotkey {2}: cutout mode\\rhotkey {3}: wireframe mode\\rhotkey {4}: transparent mode\\rswitch between modes with return key\\r",
        "automapToolTipPanelCompass" => "left click: toggle focus (hotkey: {0})\\rbeacons: red ... player, green ... entrance, blue ... rotation axis\\r\\rright click: reset view (hotkey: {1})\\r\\rdouble-click left mouse btn in window to create+edit marker note\\rdouble-click left mouse btn (+Ctrl key) in window to create marker\\rdouble-click left mouse btn on a marker to add/edit a note\\rdouble-click right mouse btn on a marker to delete it\\rdouble-click right mouse btn in window to position rotation axis\\rdouble-click middle mouse btn in window to center view\\rdouble-click left mouse btn on discovered portal marker to jump\\rto connected teleporter portal",
        "automapPlayerPositionBeacon" => "player position beacon",
        "automapRotationPivotAxis" => "rotation pivot axis",
        "automapEntranceExitPositionBeacon" => "entrance/exit position beacon",
        "automapEntranceExit" => "entrance/exit",
        "automapPlayerMarker" => "player marker",
        "automapTeleporterEntrance" => "teleporter (entrance)",
        "automapTeleporterExit" => "teleporter (exit)",
        "youNote" => "You note: ",
        _ => return None,
    })
}

/// Internal_Strings.csv:908-917, byte for byte, including the reference data's misprints (an unopened and an
/// unclosed parenthesis, a double space): a player reads them that way.
pub fn exterior_automap_string(key: &str) -> Option<&'static str> {
    Some(match key {
        "exteriorAutomapToolTipTextGridButton" => "left click: switch to next view mode (hotkey: {0})\\ravailable view modes are:\\r- original (hotkey {1})\\r- extra: includes extra buildings (hotkey {2})\\r- all: includes extra buildings, ground flats (hotkey {3})\\rswitch background texture with {4}, {5}, {6}, {7}",
        "exteriorAutomapToolTipForwardButton" => "left click: move up (hotkey: {0})\\rright click: move to north location border (hotkey: {1})",
        "exteriorAutomapToolTipBackwardButton" => "left click: move down (hotkey: {0})\\rright click: move to south location border (hotkey: {1})",
        "exteriorAutomapToolTipLeftButton" => "left click: move to the left (hotkey: {0})\\rright click: move to west location border (hotkey: {1})",
        "exteriorAutomapToolTipRightButton" => "left click: move to the right (hotkey: {0})\\rright click: move to east location border (hotkey: {1})",
        "exteriorAutomapToolTipRotateLeftButton" => "left click: rotate map to the left (hotkey: {0})\\rright click: rotate map around the player position\\rto the left  (hotkey: {1})",
        "exteriorAutomapToolTipRotateRightButton" => "left click: rotate map to the right (hotkey: {0})\\rright click: rotate map around the player position\\rto the right (hotkey: {1})",
        "exteriorAutomapToolTipUpstairsButton" => "left click: zoom in (hotkey: {0})\\rright click: apply maximum zoom)",
        "exteriorAutomapToolTipDownstairsButton" => "left click: zoom out (hotkey: {0}\\rright click: apply minimum zoom)",
        "exteriorAutomapToolTipPanelCompass" => "left click: focus player position (hotkey: {0})\\rright click: reset view (hotkey: {1})",
        _ => return None,
    })
}

/// String.Format over a row: `{n}` takes the n-th button's sequence through ShortcutOrFallback; a slot with no
/// button stays as written. `lookup` is the shortcut table ([`default_sequence`] for DFU's defaults).
pub fn automap_text(
    raw: &str,
    buttons: &[&str],
    automap_binding: Option<&str>,
    lookup: &dyn Fn(&str) -> Option<Sequence>,
) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('}').filter(|&c| c > 0 && after[..c].bytes().all(|b| b.is_ascii_digit()));
        match close {
            Some(c) => {
                let slot = &after[..c];
                let filled = slot.parse::<usize>().ok().and_then(|i| buttons.get(i)).map(|b| {
                    let seq = lookup(b).unwrap_or(Sequence { mods: String::new(), code: None });
                    shortcut_or_fallback(seq, automap_binding).print()
                });
                match filled {
                    Some(s) => out.push_str(&s),
                    None => out.push_str(&rest[open..open + c + 2]),
                }
                rest = &after[c + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// UpdateButtonToolTipsText: the row and the buttons filling its slots, per chrome rect, in DFU's order.
pub fn automap_tooltip_row(rect: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match rect {
        "grid" => {
            ("automapToolTipTextGridButton", &["AutomapSwitchAutomapGridMode", "AutomapResetRotationPivotAxisView"])
        }
        "forward" => ("automapToolTipForwardButton", &["AutomapMoveForward", "AutomapMoveRotationPivotAxisForward"]),
        "backward" => {
            ("automapToolTipBackwardButton", &["AutomapMoveBackward", "AutomapMoveRotationPivotAxisBackward"])
        }
        "left" => ("automapToolTipLeftButton", &["AutomapMoveLeft", "AutomapMoveRotationPivotAxisLeft"]),
        "right" => ("automapToolTipRightButton", &["AutomapMoveRight", "AutomapMoveRotationPivotAxisRight"]),
        "rotateLeft" => ("automapToolTipRotateLeftButton", &["AutomapRotateLeft", "AutomapRotateCameraLeft"]),
        "rotateRight" => ("automapToolTipRotateRightButton", &["AutomapRotateRight", "AutomapRotateCameraRight"]),
        "upstairs" => (
            "automapToolTipUpstairsButton",
            &[
                "AutomapUpstairs",
                "AutomapIncreaseSliceLevel",
                "AutomapSwitchToAutomapRenderModeCutout",
                "AutomapSwitchToAutomapRenderModeWireframe",
                "AutomapSwitchToAutomapRenderModeTransparent",
            ],
        ),
        "downstairs" => (
            "automapToolTipDownstairsButton",
            &[
                "AutomapDownstairs",
                "AutomapDecreaseSliceLevel",
                "AutomapSwitchToAutomapRenderModeCutout",
                "AutomapSwitchToAutomapRenderModeWireframe",
                "AutomapSwitchToAutomapRenderModeTransparent",
            ],
        ),
        "compass" => ("automapToolTipPanelCompass", &["AutomapSwitchFocusToNextBeaconObject", "AutomapResetView"]),
        _ => return None,
    })
}

/// The exterior window's UpdateButtonToolTipsText: the same ten rects, its own rows and slots. The stair rows take
/// the zoom shortcuts, not the stair ones their buttons are named after.
pub fn exterior_automap_tooltip_row(rect: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match rect {
        "grid" => (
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
        "forward" => {
            ("exteriorAutomapToolTipForwardButton", &["ExtAutomapMoveForward", "ExtAutomapMoveToNorthLocationBorder"])
        }
        "backward" => {
            ("exteriorAutomapToolTipBackwardButton", &["ExtAutomapMoveBackward", "ExtAutomapMoveToSouthLocationBorder"])
        }
        "left" => ("exteriorAutomapToolTipLeftButton", &["ExtAutomapMoveLeft", "ExtAutomapMoveToWestLocationBorder"]),
        "right" => {
            ("exteriorAutomapToolTipRightButton", &["ExtAutomapMoveRight", "ExtAutomapMoveToEastLocationBorder"])
        }
        "rotateLeft" => {
            ("exteriorAutomapToolTipRotateLeftButton", &["ExtAutomapRotateLeft", "ExtAutomapRotateAroundPlayerPosLeft"])
        }
        "rotateRight" => (
            "exteriorAutomapToolTipRotateRightButton",
            &["ExtAutomapRotateRight", "ExtAutomapRotateAroundPlayerPosRight"],
        ),
        "upstairs" => ("exteriorAutomapToolTipUpstairsButton", &["ExtAutomapZoomIn"]),
        "downstairs" => ("exteriorAutomapToolTipDownstairsButton", &["ExtAutomapZoomOut"]),
        "compass" => ("exteriorAutomapToolTipPanelCompass", &["ExtAutomapFocusPlayerPosition", "ExtAutomapResetView"]),
        _ => return None,
    })
}

/// The dungeon automap's tooltip for a chrome rect, or `None` (the exit button and the render panel carry none).
pub fn automap_tooltip_for(rect: &str, automap_binding: Option<&str>) -> Option<String> {
    let (key, buttons) = automap_tooltip_row(rect)?;
    Some(automap_text(automap_string(key)?, buttons, automap_binding, &default_sequence))
}

/// The exterior automap's tooltip for a chrome rect, or `None`.
pub fn exterior_automap_tooltip_for(rect: &str, automap_binding: Option<&str>) -> Option<String> {
    let (key, buttons) = exterior_automap_tooltip_row(rect)?;
    Some(automap_text(exterior_automap_string(key)?, buttons, automap_binding, &default_sequence))
}

/// ToolTip.UpdateTextRows: a row's lines, split on the stored `\r` escape.
pub fn tooltip_lines(text: &str) -> Vec<&str> {
    text.split("\\r").collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected strings are the JS's own output (automapTooltipFor / exteriorAutomapTooltipFor run in Node).
    #[test]
    fn rows_fill_like_the_js() {
        assert_eq!(
            automap_tooltip_for("forward", None).unwrap(),
            "left click: move viewpoint forward (hotkey: ArrowUp)\\rright click: move rotation axis forward (hotkey: Ctrl-ArrowUp)"
        );
        assert_eq!(
            automap_tooltip_for("rotateLeft", Some("ArrowLeft")).unwrap(),
            "left click: rotate dungeon to the left (hotkey: Alt-Home)\\rright click: rotate camera to the left (hotkey: Shift-Home)"
        );
        assert!(automap_tooltip_for("upstairs", None).unwrap().contains("hotkey F2: cutout mode\\rhotkey F3"));
        assert_eq!(
            exterior_automap_tooltip_for("downstairs", None).unwrap(),
            "left click: zoom out (hotkey: NumpadSubtract\\rright click: apply minimum zoom)"
        );
        assert_eq!(
            exterior_automap_tooltip_for("grid", None).unwrap(),
            "left click: switch to next view mode (hotkey: Enter)\\ravailable view modes are:\\r- original (hotkey F2)\\r- extra: includes extra buildings (hotkey F3)\\r- all: includes extra buildings, ground flats (hotkey F4)\\rswitch background texture with F5, F6, F7, F8"
        );
        assert_eq!(
            exterior_automap_tooltip_for("compass", Some("Tab")).unwrap(),
            "left click: focus player position (hotkey: Home)\\rright click: reset view (hotkey: Backspace)"
        );
        assert_eq!(automap_tooltip_for("exit", None), None);
    }

    #[test]
    fn a_slot_with_no_button_stays() {
        assert_eq!(automap_text("a {0} {3} {x}", &["AutomapUpstairs"], None, &default_sequence), "a PageUp {3} {x}");
        assert_eq!(tooltip_lines("a\\rb\\r").len(), 3);
    }
}
