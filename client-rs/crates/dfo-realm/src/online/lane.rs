//! The online lane (`src/systems/online/onlineLane.js`): while the page is online, the room owns the switches its ground
//! and its balance depend on. The three read paths (DFU settings, the port's prefs, a mod's switches) ask here first.
//! The JS reads "online" off the page's URL; the Rust client knows it as a flag the callers pass.

use serde_json::{json, Value};
use std::sync::OnceLock;

/// `src/systems/online/onlineLane.js BOOT_DOOR_KEYS`: the keys the front door decides per choice.
pub const BOOT_DOOR_KEYS: [&str; 13] = [
    "load",
    "online",
    "loadkey",
    "test",
    "classic",
    "classicload",
    "realm",
    "realmnew",
    "legacyborn",
    "region",
    "loc",
    "seat",
    "start",
];

/// `src/systems/online/onlineLane.js ONLINE_REFUSED_FLAGS`: the URL's powers an online boot drops.
pub const ONLINE_REFUSED_FLAGS: [&str; 16] = [
    "shot",
    "fly",
    "nofoes",
    "tp",
    "class",
    "spell",
    "weapon",
    "spawn",
    "region",
    "loc",
    "tod",
    "timescale",
    "weather",
    "wseed",
    "season",
    "editor",
];

/// `src/systems/online/onlineLane.js refuseOnlinePowerFlags`: the refused flags an online boot's params hold, in the table's order (the
/// caller drops them). None offline.
pub fn refuse_online_power_flags(has: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    if !has("online") {
        return vec![];
    }
    ONLINE_REFUSED_FLAGS.iter().copied().filter(|k| has(k)).collect()
}

/// `src/systems/online/onlineLane.js publishBootParams`' search: a params string (`URLSearchParams#toString`) with each empty value's
/// `=` dropped, behind a `?` (empty for no params).
pub fn boot_search(params: &str) -> String {
    let mut body = String::new();
    let b = params.as_bytes();
    for (i, c) in params.char_indices() {
        // `=(&|$)` -> `$1`
        if c == '=' && (i + 1 == b.len() || b[i + 1] == b'&') {
            continue;
        }
        body.push(c);
    }
    if body.is_empty() {
        body
    } else {
        format!("?{body}")
    }
}

/// `src/systems/online/onlineLane.js ONLINE_LAND_TRAVEL_REFUSAL`.
pub const ONLINE_LAND_TRAVEL_REFUSAL: &str =
    "Online, journeys over land cannot be skipped. Turn on Travel Options and try again.";

/// `src/systems/online/onlineLane.js ONLINE_PLAYERS_OWN_PREFS` as the module ships it (the Features registry grows it at load:
/// `Prefs::declare`).
pub const ONLINE_PLAYERS_OWN_PREFS: [&str; 40] = [
    "tutorialPopups",
    "touchAnalogStick",
    "touchGyroLook",
    "touchHaptics",
    "touchFullscreen",
    "showFps",
    "hudLocked",
    "hudBarsSplit",
    "hudSnap",
    "shotDownload",
    "autoUpdates",
    "skipStartVideo",
    "chatHidden",
    "peerClassSprites",
    "peerAttackSounds",
    "peerFootsteps",
    "nightCrickets",
    "distantHowl",
    "heldMap",
    "plusCursor",
    "plusItemHover",
    "packPhoneDoll",
    "padCursorAssist",
    "plusToggleRun",
    "proceduralSky",
    "language",
    "languageOffered",
    "restWithParty",
    "gentleActs",
    "acceptStrangerSpells",
    "showToTravellers",
    "chatChannelColours",
    "chatPingSound",
    "chatTrade",
    "chatLfg",
    "standingAll",
    "shopHidden",
    "reducedMotion",
    "townPanelFolded",
    "capeShown",
];

/// The port's own switches the lane forces online and those it leaves the player (`ONLINE_FORCED_PREFS`,
/// `ONLINE_PLAYERS_OWN_PREFS`), grown by the Features registry's declarations.
#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    /// Key and the value it reads online, in declaration order.
    pub forced: Vec<(String, bool)>,
    /// The keys the player keeps.
    pub players_own: Vec<String>,
}

impl Default for Prefs {
    /// As the module ships: no forced prefs, the shipped list of the player's own.
    fn default() -> Self {
        Prefs { forced: vec![], players_own: ONLINE_PLAYERS_OWN_PREFS.iter().map(|s| s.to_string()).collect() }
    }
}

/// A registry row's online answer (`declareOnlinePrefs`' table value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefAnswer {
    /// The room forces this value.
    Forced(bool),
    /// The player's own.
    Player,
}

impl Prefs {
    /// `src/systems/online/onlineLane.js declareOnlinePrefs`: idempotent.
    pub fn declare(&mut self, table: &[(&str, PrefAnswer)]) {
        for (key, answer) in table {
            match answer {
                PrefAnswer::Player => {
                    if !self.players_own.iter().any(|k| k == key) {
                        self.players_own.push(key.to_string());
                    }
                    self.forced.retain(|(k, _)| k != key);
                }
                PrefAnswer::Forced(v) => {
                    match self.forced.iter_mut().find(|(k, _)| k == key) {
                        Some(e) => e.1 = *v,
                        None => self.forced.push((key.to_string(), *v)),
                    }
                    if let Some(i) = self.players_own.iter().position(|k| k == key) {
                        self.players_own.remove(i);
                    }
                }
            }
        }
    }

    /// `src/systems/online/onlineLane.js onlineForcedPref`.
    pub fn forced_pref(&self, key: &str, online: bool) -> Option<bool> {
        self.forced.iter().find(|(k, _)| k == key).filter(|_| online).map(|e| e.1)
    }
}

/// `src/systems/online/onlineLane.js ONLINE_FORCED_SETTINGS`: the DFU settings the room plays by, DFU's own strings.
pub const ONLINE_FORCED_SETTINGS: [(&str, &str, &str); 1] = [("Controls", "AllowMagicRepairs", "True")];

/// `src/systems/online/onlineLane.js onlineForcedSetting`: a DFU `section/key`'s forced raw value online.
pub fn online_forced_setting(section: &str, key: &str, online: bool) -> Option<&'static str> {
    ONLINE_FORCED_SETTINGS.iter().find(|(s, k, _)| *s == section && *k == key).filter(|_| online).map(|e| e.2)
}

/// `src/systems/online/onlineLane.js ONLINE_ROOM_MOD_KEYS`: the mod keys the room owns online and their values (the floor the room
/// stands on, and the switches that spend another player's evening), vendor by vendor in the JS's order.
pub fn online_room_mod_keys() -> &'static Value {
    static T: OnceLock<Value> = OnceLock::new();
    T.get_or_init(|| {
        json!({
            "roads-hazelnut": { "Enabled": true, "SmoothRoads": true, "RiversAndStreams": true },
            "world-of-daggerfall": { "Enabled": true, "Mountains": false },
            "beautiful-villages": { "Enabled": true },
            "beautiful-cities": { "Enabled": true },
            "world-events-raiding-parties": { "Enabled": true },
            "travel-options": {
                "Enabled": true,
                "CautiousTravel.PlayerControlledCautiousTravel": true,
                "StopAtInnsTravel.PlayerControlledInnsTravel": true,
                "ShipTravel.OnlyFromPorts": true,
                "FastTravelCostScaling.FastTravelCostScaleFactor": 1,
                "FastTravelCostScaling.ShipTravelCostScaleFactor": 1
            },
            "immersive-travel": { "Enabled": true, "General.DisableNormalTravel": false },
            "iliac-puddle-no-more": {
                "Enabled": true,
                "General.WaterDepth": 250.0,
                "General.SpawnUnderwaterEnemies": true,
                "General.EnemyFrequency": 0.3,
                "General.MaxLiveEnemies": 32,
                "General.SeafloorLootRate": 0.5,
                "General.MaxLiveLootObjects": 192,
                "General.TreasureClusterRate": 0.3,
                "General.MaxLiveTreasureClusters": 12,
                "General.TreasureCove": false,
                "General.SwimSpeedMultiplier": 1.0,
                "General.EnableSwimStroke": true,
                "General.ArgonianInfiniteBreath": true
            },
            "ocean-holes": { "Enabled": true, "General.PitSpawnRate": 0.5, "General.SeafloorHoleSize": 0.5 },
            "meanerMonsters": { "Enabled": true },
            "pcaao": { "Enabled": true },
            "daggerfall-enemy-expansion": { "Enabled": true },
            "unleveledLoot": { "Enabled": true },
            "roleplay-realism-items": {
                "Enabled": true, "newWeapons": true, "newArmor": true, "lootRebalance": true, "realisticEnemyEquipment": true
            },
            "roleplay-realism": {
                "Enabled": true,
                "enemyAppearance": true,
                "advancedArchery": true,
                "weaponSpeed": true,
                "weaponMaterials": true,
                "classicStrengthDamageBonus": false,
                "equipDamage": false,
                "encumbranceEffects": true,
                "RefinedTraining.intensiveTraining": true
            }
        })
    })
}

/// `src/systems/online/onlineLane.js ONLINE_PLAYERS_OWN_MODS`: the mods whose every switch is the player's online.
pub const ONLINE_PLAYERS_OWN_MODS: [&str; 23] = [
    "world-tooltips",
    "dynamic-skies",
    "seasons-iliac-bay",
    "weapon-widget",
    "eye-of-the-beholder",
    "readied-spellcasting-hands",
    "ambient-text",
    "immersive-footsteps",
    "better-ambience",
    "shield-widget",
    "handheld-torches",
    "oblivion-remaster-leveling",
    "diverse-weapons",
    "horse-cart-and-cargo",
    "warm-ashes-ships",
    "foraging",
    "low-poly-trees",
    "project-legacy",
    "physical-items",
    "come-sail-away",
    "heat-haze",
    "windfall",
    "snowfall",
];

/// `src/systems/online/onlineLane.js ONLINE_WHOLE_MODS`: the balance mods the room owns whole online, each with the keys that stay the
/// player's.
pub const ONLINE_WHOLE_MODS: [(&str, &[&str]); 8] = [
    ("meanerMonsters", &[]),
    ("pcaao", &[]),
    ("daggerfall-enemy-expansion", &[]),
    ("unleveledLoot", &[]),
    ("roleplay-realism-items", &[]),
    ("roleplay-realism", &["variantNpcs", "variantResidents"]),
    ("oblivion-remaster-leveling", &["Enabled"]),
    (
        "immersive-travel",
        &[
            "General.ClearerMapDots",
            "General.DrawRoads",
            "General.DrawTracks",
            "ShipTravel.ShowLargerDocks",
            "ShipTravel.ShowOnlyDocks",
        ],
    ),
];

/// `src/systems/online/onlineLane.js onlineForcedModSetting`: the room's value for a mod key online.
pub fn online_forced_mod_setting(vendor: &str, key: &str, online: bool) -> Option<&'static Value> {
    if !online {
        return None;
    }
    online_room_mod_keys().get(vendor)?.get(key)
}

/// Whether the room owns `vendor`/`key` by the table alone (`roomCanOwn`'s first half).
pub fn room_owns_key(vendor: &str, key: &str) -> bool {
    online_room_mod_keys().get(vendor).is_some_and(|r| r.get(key).is_some())
}

/// `src/systems/online/onlineLane.js onlineWholeModKey`: a key the room owns whole, read at its shipped default. While a room's base
/// rolls (`room_rolling`, `asTheRoom`) every mod is the room's whole; `offline` asks the table alone.
pub fn online_whole_mod_key(vendor: &str, key: &str, online: bool, room_rolling: bool, offline: bool) -> bool {
    if room_rolling {
        return true;
    }
    ONLINE_WHOLE_MODS
        .iter()
        .find(|(v, _)| *v == vendor)
        .is_some_and(|(_, own)| !own.contains(&key) && (offline || online))
}
