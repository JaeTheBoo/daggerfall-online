//! The exterior automap's pieces dfo-ui's `automap` and `automapcam` do not hold, ported from
//! `src/ui/exteriorAutomapWindow.js`: the keyboard's hotkey tables (pressed and held) and the verbs they run, the
//! four backgrounds, the projection of a world point onto the panel (the plates and marks drawn over the layout),
//! and the residence-quest stamp on a building's name plate.
//!
//! The name plates' own placement is [`crate::town::nameplates`]; the layout, the chrome and the cameras are dfo-ui's.

/// The background alternatives, in DFU's order: the original art, then three flat colours.
pub const BACKGROUND_NAMES: [&str; 4] = ["original", "alt1", "alt2", "alt3"];

/// BACKGROUNDS: a background's flat colour; `None` draws the original art.
pub fn background(name: &str) -> Option<[f64; 4]> {
    match name {
        "alt1" => Some([0.0, 0.0, 0.0, 1.0]),
        "alt2" => Some([0.2, 0.1, 0.3, 1.0]),
        "alt3" => Some([0.7, 0.52, 0.18, 1.0]),
        _ => None,
    }
}

/// EXT_HOTKEYS_DOWN: the hotkeys that act once per press.
pub const EXT_HOTKEYS_DOWN: [&str; 10] = [
    "ExtAutomapFocusPlayerPosition",
    "ExtAutomapResetView",
    "ExtAutomapSwitchToNextExteriorAutomapViewMode",
    "ExtAutomapSwitchToExteriorAutomapViewModeOriginal",
    "ExtAutomapSwitchToExteriorAutomapViewModeExtra",
    "ExtAutomapSwitchToExteriorAutomapViewModeAll",
    "ExtAutomapSwitchToExteriorAutomapBackgroundOriginal",
    "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1",
    "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2",
    "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3",
];

/// EXT_HOTKEYS_HELD: the hotkeys that act every frame they are held.
pub const EXT_HOTKEYS_HELD: [&str; 20] = [
    "ExtAutomapMoveForward",
    "ExtAutomapMoveBackward",
    "ExtAutomapMoveLeft",
    "ExtAutomapMoveRight",
    "ExtAutomapMoveToNorthLocationBorder",
    "ExtAutomapMoveToSouthLocationBorder",
    "ExtAutomapMoveToWestLocationBorder",
    "ExtAutomapMoveToEastLocationBorder",
    "ExtAutomapRotateLeft",
    "ExtAutomapRotateRight",
    "ExtAutomapRotateAroundPlayerPosLeft",
    "ExtAutomapRotateAroundPlayerPosRight",
    "ExtAutomapUpstairs",
    "ExtAutomapDownstairs",
    "ExtAutomapZoomIn",
    "ExtAutomapZoomOut",
    "ExtAutomapMaxZoom1",
    "ExtAutomapMinZoom1",
    "ExtAutomapMinZoom2",
    "ExtAutomapMaxZoom2",
];

/// EXT_HOTKEY_VERBS: the chrome verb a hotkey runs (the background hotkeys run none: [`ext_background_hotkey`]).
pub fn ext_hotkey_verb(hotkey: &str) -> Option<&'static str> {
    Some(match hotkey {
        "ExtAutomapFocusPlayerPosition" => "ActionFocusPlayerPosition",
        "ExtAutomapResetView" => "ActionResetView",
        "ExtAutomapSwitchToNextExteriorAutomapViewMode" => "ActionSwitchToNextExteriorAutomapViewMode",
        "ExtAutomapSwitchToExteriorAutomapViewModeOriginal" => "ActionSwitchToExteriorAutomapViewModeOriginal",
        "ExtAutomapSwitchToExteriorAutomapViewModeExtra" => "ActionSwitchToExteriorAutomapViewModeExtra",
        "ExtAutomapSwitchToExteriorAutomapViewModeAll" => "ActionSwitchToExteriorAutomapViewModeAll",
        "ExtAutomapMoveForward" => "ActionMoveForward",
        "ExtAutomapMoveBackward" => "ActionMoveBackward",
        "ExtAutomapMoveLeft" => "ActionMoveLeft",
        "ExtAutomapMoveRight" => "ActionMoveRight",
        "ExtAutomapMoveToNorthLocationBorder" => "ActionMoveToNorthLocationBorder",
        "ExtAutomapMoveToSouthLocationBorder" => "ActionMoveToSouthLocationBorder",
        "ExtAutomapMoveToWestLocationBorder" => "ActionMoveToWestLocationBorder",
        "ExtAutomapMoveToEastLocationBorder" => "ActionMoveToEastLocationBorder",
        "ExtAutomapRotateLeft" => "ActionRotateLeft",
        "ExtAutomapRotateRight" => "ActionRotateRight",
        "ExtAutomapRotateAroundPlayerPosLeft" => "ActionRotateAroundPlayerPosLeft",
        "ExtAutomapRotateAroundPlayerPosRight" => "ActionRotateAroundPlayerPosRight",
        "ExtAutomapUpstairs" | "ExtAutomapZoomIn" => "ActionMoveUpstairs",
        "ExtAutomapDownstairs" | "ExtAutomapZoomOut" => "ActionMoveDownstairs",
        "ExtAutomapMaxZoom1" | "ExtAutomapMaxZoom2" => "ActionApplyMaxZoom",
        "ExtAutomapMinZoom1" | "ExtAutomapMinZoom2" => "ActionApplyMinZoom",
        _ => return None,
    })
}

/// EXT_BACKGROUND_HOTKEYS: the background a hotkey switches to.
pub fn ext_background_hotkey(hotkey: &str) -> Option<&'static str> {
    Some(match hotkey {
        "ExtAutomapSwitchToExteriorAutomapBackgroundOriginal" => "original",
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative1" => "alt1",
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative2" => "alt2",
        "ExtAutomapSwitchToExteriorAutomapBackgroundAlternative3" => "alt3",
        _ => return None,
    })
}

/// The exterior camera as the projection reads it: its centre (`x, _, z`), its yaw in degrees, its half height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelCam {
    pub center: [f64; 3],
    pub yaw_deg: f64,
    pub ortho_size: f64,
}

/// `toPanelScreen`: a world point `(x, z)` on the panel rect `[x, y, w, h]` under the orthographic camera.
pub fn to_panel_screen(cam: PanelCam, rect: [f64; 4], world_x: f64, world_z: f64) -> (f64, f64) {
    let yaw = cam.yaw_deg.to_radians();
    let k = rect[3] / (2.0 * cam.ortho_size);
    let (dx, dz) = (world_x - cam.center[0], world_z - cam.center[2]);
    let sx = dx * yaw.cos() + dz * -yaw.sin();
    let sy = dx * yaw.sin() + dz * yaw.cos();
    (rect[0] + rect[2] / 2.0 + sx * k, rect[1] + rect[3] / 2.0 - sy * k)
}

/// `layoutQuadRotation`: the layout picture turns against the camera.
pub fn layout_quad_rotation(cam: PanelCam) -> f64 {
    -cam.yaw_deg.to_radians()
}

/// A building's plate as the stamp sees it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlateBuilding {
    pub building_key: u32,
    pub is_residence: bool,
    /// The quest's name for the house, where an NPC marked it (`questName`); empty for none.
    pub quest_name: String,
    /// A quest marked this house, whichever arm its plate takes (the Enhanced sheet's ring).
    pub quest_marked: bool,
}

/// `stampResidenceQuestNames`: for each discovered residence, the name its active quest marked it with
/// (`marked(building_key)`, the quest system's `residenceQuestName`, empty for none). An override-named house keeps
/// its display name and only takes the mark.
pub fn stamp_residence_quest_names(
    buildings: &mut [PlateBuilding],
    discovered: &dyn Fn(u32) -> Option<bool>,
    marked: &dyn Fn(u32) -> String,
) {
    for b in buildings.iter_mut() {
        let Some(override_name) = discovered(b.building_key) else { continue };
        if !b.is_residence {
            continue;
        }
        let m = marked(b.building_key);
        b.quest_marked = !m.is_empty();
        if override_name {
            continue;
        }
        b.quest_name = m;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hotkey_runs_a_verb_or_a_background() {
        for h in EXT_HOTKEYS_DOWN.iter().chain(&EXT_HOTKEYS_HELD) {
            assert!(ext_hotkey_verb(h).is_some() || ext_background_hotkey(h).is_some(), "{h}");
        }
    }

    #[test]
    fn the_camera_centre_lands_mid_panel_and_north_is_up() {
        let cam = PanelCam { center: [10.0, 0.0, 20.0], yaw_deg: 0.0, ortho_size: 50.0 };
        assert_eq!(to_panel_screen(cam, [0.0, 0.0, 200.0, 100.0], 10.0, 20.0), (100.0, 50.0));
        assert_eq!(to_panel_screen(cam, [0.0, 0.0, 200.0, 100.0], 10.0, 70.0), (100.0, 0.0));
    }

    #[test]
    fn an_override_named_residence_keeps_its_name_and_takes_the_mark() {
        let mut b = vec![
            PlateBuilding { building_key: 1, is_residence: true, ..Default::default() },
            PlateBuilding { building_key: 2, is_residence: true, ..Default::default() },
        ];
        stamp_residence_quest_names(&mut b, &|k| Some(k == 2), &|_| "Lord K's house".into());
        assert_eq!(b[0].quest_name, "Lord K's house");
        assert!(b[1].quest_marked && b[1].quest_name.is_empty());
    }
}
