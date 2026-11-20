//! The settings store (`src/systems/settings/settings.js`, DFU's SettingsManager): DFU's sections, keys and raw
//! default strings (`data/settings_defaults.json`, written from src/systems/settings/settingsDefaults.js), the port's own defaults over them,
//! the player's overrides, and the typed getters with DFU's failure modes. A mod's switches are `mods`.
//!
//! Not ported: the settings screen's labels and help (src/systems/settings/settingsText.js, the UI crate's player text) and the change
//! listeners (the host's wiring: `set_value` answers what the JS would publish).
//!
//! Full paths of the JS this module ports: `src/systems/settings/settingsDefaults.js`.

pub mod mods;

use crate::online::lane;
use dfo_motor::jsmath::{max as jmax, min as jmin};
use serde_json::{Map, Value};
use std::sync::OnceLock;

/// `src/systems/settings/settings.js STORAGE_KEY`.
pub const STORAGE_KEY: &str = "dagger.settings.v1";

/// `src/systems/settings/settingsDefaults.js SETTINGS_DEFAULTS`: section -> key -> the raw string DFU's ini carries.
pub fn defaults() -> &'static Map<String, Value> {
    static T: OnceLock<Map<String, Value>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../../data/settings_defaults.json")).unwrap_or_default())
}

/// `src/systems/settings/settings.js ALL_KEYS`: every key as `Section/Key`.
pub fn all_keys() -> Vec<String> {
    defaults()
        .iter()
        .flat_map(|(s, keys)| keys.as_object().into_iter().flatten().map(move |(k, _)| format!("{s}/{k}")))
        .collect()
}

/// `src/systems/settings/settings.js LIVE`: the keys a consumer reads (each with the JS file that reads it).
pub const LIVE: [(&str, &str); 91] = [
    ("Controls/EnableController", "src/systems/gamepad.js"),
    ("Controls/JoystickLookSensitivity", "src/systems/gamepad.js"),
    ("Controls/JoystickCursorSensitivity", "src/systems/gamepad.js"),
    ("Controls/JoystickMovementThreshold", "src/systems/gamepad.js"),
    ("Controls/JoystickDeadzone", "src/systems/gamepad.js"),
    ("Enhancements/CombatVoices", "src/combat/combatVoices.js"),
    ("Enhancements/EnemyInfighting", "src/characters/enemy/enemyTargets.js"),
    ("Enhancements/PlayerTorchFromItems", "src/systems/playerTorch.js"),
    ("Enhancements/LoiterLimitInHours", "src/systems/rest/restSession.js"),
    ("GUI/IllegalRestWarning", "src/systems/rest/restSession.js"),
    ("GUI/ShopQualityPresentation", "src/systems/buildingGreeting.js"),
    ("GUI/QuestRumorWeight", "src/systems/rumorMill.js"),
    ("GUI/DisableEnemyDeathAlert", "src/scenes/corpseMarker.js"),
    ("Enhancements/DungeonAmbientLightScale", "src/world/dungeon/dungeonLights.js"),
    ("Enhancements/NightAmbientLightScale", "src/scenes/world.js"),
    ("GUI/EnableArrowCounter", "src/ui/hud/hud.js"),
    ("Enhancements/BowLeftHandWithSwitching", "src/ui/hud/hud.js"),
    ("MeleeAttacks/MeleeAttackFriendlyProtection", "src/combat/playerWeapon.js"),
    ("GUI/DungeonExitWagonPrompt", "src/scenes/worldModes.js"),
    ("Enhancements/NearDeathWarning", "src/ui/hud/hud.js"),
    ("GUI/HelmAndShieldMaterialDisplay", "src/systems/item/itemInfo.js"),
    ("Enhancements/AlternateRandomEnemySelection", "src/characters/dungeonEnemies.js"),
    ("Video/RandomDungeonTextures", "src/world/dungeon/dungeonTextures.js"),
    ("Experimental/SmallerDungeons", "src/world/smallerDungeons.js"),
    ("Controls/ToggleSneak", "src/player/motor.js"),
    ("GUI/ShopQualityHUDDelay", "src/scenes/worldModes.js"),
    ("Controls/MouseLookSmoothingFactor", "src/player/lookFilter.js"),
    ("Controls/MovementAcceleration", "src/player/moveAxes.js"),
    ("Controls/CameraRecoilStrength", "src/player/cameraRecoiler.js"),
    ("Controls/HeadBobbing", "src/player/headBobber.js"),
    ("Controls/WeaponAttackThreshold", "src/combat/playerWeapon.js"),
    ("Controls/WeaponSwingMode", "src/combat/playerWeapon.js"),
    ("Controls/BowDrawback", "src/combat/playerWeapon.js"),
    ("Controls/Handedness", "src/combat/fpsWeapon.js"),
    ("GUI/EnableGeographicBackgrounds", "src/ui/paperDoll.js"),
    ("GUI/EnableInventoryInfoPanel", "src/ui/native/nativeInventory.js"),
    ("GUI/EnableModernConversationStyleInTalkWindow", "src/ui/native/nativeTalk.js"),
    ("Controls/SoundVolume", "src/systems/audio.js"),
    ("Controls/InstantRepairs", "src/scenes/worldModes.js"),
    ("Controls/AllowMagicRepairs", "src/scenes/worldModes.js"),
    ("Controls/MusicVolume", "src/systems/song/songPlayer.js"),
    ("Controls/MouseLookSensitivity", "src/ui/lookSettings.js"),
    ("Controls/InvertMouseVertical", "src/ui/lookSettings.js"),
    ("Startup/StartCellX", "src/scenes/world.js"),
    ("Startup/StartCellY", "src/scenes/world.js"),
    ("Startup/StartInDungeon", "src/scenes/world.js"),
    ("Video/FieldOfView", "src/ui/viewSettings.js"),
    ("ChildGuard/PlayerNudity", "src/scenes/quest/questBridge.js"),
    ("Enhancements/GuildQuestListBox", "src/scenes/quest/questBridge.js"),
    ("GUI/ShowQuestJournalClocksAsCountdown", "src/scenes/world.js"),
    ("Map/AutomapNumberOfDungeons", "src/systems/automap/automap.js"),
    ("Map/AutomapAlwaysMaxOutSliceLevel", "src/ui/automap/automapWindow.js"),
    ("Map/AutomapRememberSliceLevel", "src/ui/automap/automapWindow.js"),
    ("Map/AutomapDisableMicroMap", "src/ui/automap/automapWindow.js"),
    ("Map/DungeonMicMapQoL", "src/ui/automap/automapWindow.js"),
    ("Map/DunMicMapInnerColor", "src/ui/automap/automapWindow.js"),
    ("Map/DunMicMapBorderColor", "src/ui/automap/automapWindow.js"),
    ("Experimental/TerrainDistance", "src/scenes/world.js"),
    ("Map/AutomapTempleColor", "src/ui/exteriorAutomapWindow.js"),
    ("Map/AutomapShopColor", "src/ui/exteriorAutomapWindow.js"),
    ("Map/AutomapTavernColor", "src/ui/exteriorAutomapWindow.js"),
    ("Map/AutomapHouseColor", "src/ui/exteriorAutomapWindow.js"),
    ("Map/ExteriorMapDefaultZoomLevel", "src/ui/exteriorAutomapWindow.js"),
    ("Map/ExteriorMapResetZoomLevelOnNewLocation", "src/ui/exteriorAutomapWindow.js"),
    ("GUI/EnableToolTips", "src/ui/toolTip.js"),
    ("GUI/ToolTipDelayInSeconds", "src/ui/toolTip.js"),
    ("GUI/ToolTipTextColor", "src/ui/toolTip.js"),
    ("GUI/ToolTipBackgroundColor", "src/ui/toolTip.js"),
    ("GUI/LargeHUD", "src/ui/hud/hudLarge.js"),
    ("GUI/LargeHUDDocked", "src/ui/hud/hudLarge.js"),
    ("GUI/LargeHUDUndockedScale", "src/ui/hud/hudLarge.js"),
    ("GUI/LargeHUDUndockedAlignment", "src/ui/hud/hudLarge.js"),
    ("GUI/LargeHUDOffsetHorse", "src/ui/hud/hudLarge.js"),
    ("GUI/LargeHUDUndockedOffsetWeapon", "src/ui/hud/hudLarge.js"),
    ("GUI/IconsPositioningScheme", "src/ui/hud/hudActiveSpells.js"),
    ("GUI/Crosshair", "src/ui/hud/hudCrosshair.js"),
    ("Enhancements/AssetInjection", "src/systems/musicReplacement.js"),
    ("Audio/AlternateMusic", "src/scenes/shared.js"),
    ("GUI/InteractionModeIcon", "src/ui/hud/hudCrosshair.js"),
    ("GUI/EnableVitalsIndicators", "src/ui/hud/hudVitals.js"),
    ("GUI/SwapHealthAndFatigueColors", "src/ui/hud/hudVitals.js"),
    ("GUI/SDFFontRendering", "src/ui/text.js"),
    ("GUI/TravelMapLocationsOutline", "src/ui/travel/travelMapWindow.js"),
    ("GUI/CanDropQuestItems", "src/systems/item/itemTransfer.js"),
    ("Enhancements/LypyL_GameConsole", "src/systems/consoleCommands.js"),
    ("Video/RetroRenderingMode", "src/systems/retroMode.js"),
    ("Video/PostProcessingInRetroMode", "src/systems/retroMode.js"),
    ("Video/UseMipMapsInRetroMode", "src/systems/retroMode.js"),
    ("Video/RetroModeAspectCorrection", "src/systems/retroMode.js"),
    ("Video/PalettizationLUTShift", "src/systems/retroMode.js"),
    ("Video/TargetFrameRate", "src/systems/frameCap.js"),
];

/// Every LIVE row in the JS's order.
pub fn live() -> &'static [(&'static str, &'static str)] {
    &LIVE
}

const NO_MOD_LOADER: &str = "there is no mod loader to set up";
/// `src/systems/settings/settings.js UNAVAILABLE`: the keys shown disabled, each with its reason.
pub const UNAVAILABLE: [(&str, &str); 13] = [
    ("Enhancements/EnhancedCombatAI", "this game uses the classic enemy AI"),
    ("Enhancements/AdvancedClimbing", "this game uses the classic climbing"),
    ("Enhancements/LypyL_ModSystem", NO_MOD_LOADER),
    ("Enhancements/CompressModdedTextures", NO_MOD_LOADER),
    ("Experimental/CustomBooksImport", NO_MOD_LOADER),
    ("Daggerfall/MyDaggerfallPath", "you choose a folder or zip in your browser instead of a path"),
    ("Daggerfall/MyDaggerfallUnitySavePath", "saves are kept in your browser"),
    ("Daggerfall/MyDaggerfallUnityScreenshotsPath", "your browser decides where downloads go"),
    ("Video/ResolutionWidth", "the game fills your browser window"),
    ("Video/ResolutionHeight", "the game fills your browser window"),
    ("Video/Fullscreen", "your browser controls fullscreen"),
    ("Video/ExclusiveFullscreen", "your browser controls fullscreen"),
    ("Video/VSync", "the browser always waits for the screen refresh"),
];
/// `src/systems/settings/settings.js SHELL_AT_LAUNCH`: the keys the desktop shell reads at its next launch.
pub const SHELL_AT_LAUNCH: [(&str, &str); 1] = [("Video/VSync", "app/lib/frameRate.cjs")];

/// A key's tier on the settings screen (`tierOf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Live,
    Restart,
    Unavailable,
    Stored,
}

impl Tier {
    /// The JS's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Tier::Live => "live",
            Tier::Restart => "restart",
            Tier::Unavailable => "unavailable",
            Tier::Stored => "stored",
        }
    }
}

/// `src/systems/settings/settings.js tierOf`: `in_shell` is the desktop shell's bridge being on the page.
pub fn tier_of(key: &str, in_shell: bool) -> Tier {
    if live().iter().any(|(k, _)| *k == key) {
        Tier::Live
    } else if in_shell && SHELL_AT_LAUNCH.iter().any(|(k, _)| *k == key) {
        Tier::Restart
    } else if UNAVAILABLE.iter().any(|(k, _)| *k == key) {
        Tier::Unavailable
    } else {
        Tier::Stored
    }
}

/// `src/systems/settings/settings.js PORT_DEFAULTS`: the port's own defaults over DFU's ini.
pub const PORT_DEFAULTS: [(&str, &str, &str); 4] = [
    ("Enhancements", "PlayerTorchFromItems", "True"),
    ("Controls", "WeaponSwingMode", "2"),
    ("Controls", "AllowMagicRepairs", "True"),
    ("Controls", "InstantRepairs", "True"),
];

/// `src/systems/settings/settings.js defaultOf`: the port's default, else the ini's.
pub fn default_of(section: &str, key: &str) -> Option<Value> {
    PORT_DEFAULTS
        .iter()
        .find(|(s, k, _)| *s == section && *k == key)
        .map(|e| Value::String(e.2.into()))
        .or_else(|| defaults().get(section)?.get(key).cloned())
}

/// A value `setValue` takes: C#'s `value.ToString()`, booleans as "True"/"False".
#[derive(Clone, Debug, PartialEq)]
pub enum SetTo {
    Bool(bool),
    Num(f64),
    Text(String),
}

impl SetTo {
    fn text(&self) -> String {
        match self {
            SetTo::Bool(b) => if *b { "True" } else { "False" }.into(),
            SetTo::Num(x) => crate::js::num_to_string(*x),
            SetTo::Text(s) => s.clone(),
        }
    }
}

/// The settings a page reads: the player's overrides (section -> key -> raw) and whether the page is online.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// The JS record's `values`.
    pub values: Map<String, Value>,
    /// The JS record's `online`.
    pub online: bool,
}

/// C#'s `string.Trim()` as `String.prototype.trim` reads it.
fn trim(s: &str) -> &str {
    crate::js::trim(s)
}

impl Settings {
    /// `src/systems/settings/settings.js loadSettings`: the stored text; missing, unreadable or not an object is "defaults".
    pub fn load(raw: Option<&str>, online: bool) -> Settings {
        let values = match raw.filter(|r| !r.is_empty()).map(serde_json::from_str::<Value>) {
            Some(Ok(Value::Object(m))) => m,
            _ => Map::new(),
        };
        Settings { values, online }
    }

    /// The text `saveSettings` writes.
    pub fn to_text(&self) -> String {
        crate::js::stringify(&Value::Object(self.values.clone()))
    }

    /// `src/systems/settings/settings.js getData`: the room's value online, else the override, else the default.
    pub fn get_data(&self, section: &str, key: &str) -> Option<Value> {
        if let Some(f) = lane::online_forced_setting(section, key, self.online) {
            return Some(Value::String(f.into()));
        }
        self.values
            .get(section)
            .and_then(|s| s.get(key))
            .filter(|v| !v.is_null())
            .cloned()
            .or_else(|| default_of(section, key))
    }

    /// `String(raw ?? '')`.
    fn raw_text(&self, section: &str, key: &str) -> String {
        match self.get_data(section, key) {
            None | Some(Value::Null) => String::new(),
            v => crate::js::to_js_string(v.as_ref()),
        }
    }

    /// `src/systems/settings/settings.js getBool`: bool.Parse; a value that will not parse reads false, not the default.
    pub fn get_bool(&self, section: &str, key: &str) -> bool {
        trim(&self.raw_text(section, key)).to_lowercase() == "true"
    }

    /// `src/systems/settings/settings.js getInt`: int.Parse then Mathf.Clamp; a value that will not parse reads `min` (0 with no range).
    pub fn get_int(&self, section: &str, key: &str, range: Option<(f64, f64)>) -> f64 {
        let raw = self.raw_text(section, key);
        let t = trim(&raw);
        let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
        let n = if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            let v: f64 = digits.parse().unwrap_or(f64::NAN);
            if t.starts_with('-') {
                -v
            } else {
                v
            }
        } else {
            f64::NAN
        };
        clamp_or_min(n, range)
    }

    /// `src/systems/settings/settings.js getFloat`: the same shape as `get_int`, over JS's `Number(...)`.
    pub fn get_float(&self, section: &str, key: &str, range: Option<(f64, f64)>) -> f64 {
        let raw = self.raw_text(section, key);
        let t = trim(&raw);
        let n = crate::js::string_to_number(t);
        let n = if !n.is_finite() || t.is_empty() { f64::NAN } else { n };
        clamp_or_min(n, range)
    }

    /// `src/systems/settings/settings.js getString`: raw, no parse.
    pub fn get_string(&self, section: &str, key: &str) -> String {
        self.raw_text(section, key)
    }

    /// `src/systems/settings/settings.js setValue`: a value back at its default drops the override. Answers the `(section, key, text)`
    /// the JS publishes to its listeners.
    pub fn set_value(&mut self, section: &str, key: &str, value: &SetTo) -> (String, String, String) {
        let s = value.text();
        let back_to_default = default_of(section, key).is_some_and(|d| crate::js::to_js_string(Some(&d)) == s);
        if back_to_default {
            let empty = match self.values.get_mut(section).and_then(Value::as_object_mut) {
                Some(sec) => {
                    sec.shift_remove(key);
                    sec.is_empty()
                }
                None => false,
            };
            if empty {
                self.values.shift_remove(section);
            }
        } else {
            let sec = self.values.entry(section).or_insert_with(|| Value::Object(Map::new()));
            if !sec.is_object() {
                *sec = Value::Object(Map::new());
            }
            if let Some(o) = sec.as_object_mut() {
                o.insert(key.into(), Value::String(s.clone()));
            }
        }
        (section.into(), key.into(), s)
    }

    /// `src/systems/settings/settings.js effectiveSettings`: every section's defaults with the port's and the player's over them, and the
    /// room's online.
    pub fn effective(&self) -> Map<String, Value> {
        let mut out = Map::new();
        for (s, keys) in defaults() {
            let mut sec = keys.as_object().cloned().unwrap_or_default();
            for (ps, k, v) in PORT_DEFAULTS {
                if ps == s {
                    sec.insert(k.into(), Value::String(v.into()));
                }
            }
            if let Some(o) = self.values.get(s).and_then(Value::as_object) {
                for (k, v) in o {
                    sec.insert(k.clone(), v.clone());
                }
            }
            for (fs, k, _) in lane::ONLINE_FORCED_SETTINGS {
                if fs == s {
                    if let Some(f) = lane::online_forced_setting(s, k, self.online) {
                        sec.insert(k.into(), Value::String(f.into()));
                    }
                }
            }
            out.insert(s.clone(), Value::Object(sec));
        }
        out
    }

    /// `src/systems/settings/settings.js resetToDefaults`: drops every override; answers what the JS publishes for each.
    pub fn reset(&mut self) -> Vec<(String, String, String)> {
        let dropped = std::mem::take(&mut self.values);
        let mut out = Vec::new();
        for (s, keys) in &dropped {
            for k in keys.as_object().into_iter().flat_map(Map::keys) {
                let d = default_of(s, k).map_or(String::new(), |d| crate::js::to_js_string(Some(&d)));
                out.push((s.clone(), k.clone(), d));
            }
        }
        out
    }
}

/// A getter's answer: the parse clamped to the range, or `min` (0 with no range) when it did not parse.
fn clamp_or_min(n: f64, range: Option<(f64, f64)>) -> f64 {
    match (n.is_nan(), range) {
        (true, None) => 0.0,
        (true, Some((min, _))) => min,
        (false, None) => n,
        (false, Some((min, max))) => jmin(max, jmax(min, n)),
    }
}
