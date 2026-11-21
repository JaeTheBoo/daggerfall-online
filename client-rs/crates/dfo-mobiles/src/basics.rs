//! The sprite fields of DFU's EnemyBasics rows (src/characters/enemy/enemyBasics.js), kept in basics.json, which
//! gen-basics.mjs writes from the JS table. The conformance test fails when the two drift apart.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// MobileBehaviour (DaggerfallUnityEnums.cs). A row without one is General.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Behaviour {
    #[default]
    General,
    Flying,
    Aquatic,
    Spectral,
    Guard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Corpse {
    pub archive: u16,
    pub record: u16,
}

/// One row's sprite fields. A field the JS row leaves out is `None`; readers apply the JS's `??` defaults.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Basics {
    pub male_texture: u16,
    pub female_texture: u16,
    #[serde(default)]
    pub behaviour: Behaviour,
    pub affinity: Option<String>,
    pub corpse_texture: Option<Corpse>,
    pub has_idle: Option<bool>,
    pub has_spell_animation: Option<bool>,
    pub has_ranged_attack1: Option<bool>,
    pub has_ranged_attack2: Option<bool>,
    pub has_seducer_transform1: Option<bool>,
    pub has_seducer_transform2: Option<bool>,
    pub primary_attack_anim_frames: Option<Vec<i32>>,
    pub primary_attack_anim_frames2: Option<Vec<i32>>,
    pub primary_attack_anim_frames3: Option<Vec<i32>>,
    pub primary_attack_anim_frames4: Option<Vec<i32>>,
    pub primary_attack_anim_frames5: Option<Vec<i32>>,
    pub chance_for_attack2: Option<i32>,
    pub chance_for_attack3: Option<i32>,
    pub chance_for_attack4: Option<i32>,
    pub chance_for_attack5: Option<i32>,
    pub spell_anim_frames: Option<Vec<i32>>,
    pub ranged_attack_anim_frames: Option<Vec<i32>>,
    pub seducer_transform1_frames: Option<Vec<i32>>,
    pub seducer_transform2_frames: Option<Vec<i32>>,
    /// The row casts no shadow (src/characters/enemy/foeLook.js setupFoeLook).
    pub no_shadow: Option<bool>,
    /// The bare blow's damage (formulas.js chooseEnemyWeapon), a zero-damage hit's parry ring, the blood's index,
    /// the team (gsLedHost.js kindTeam), the loot table and map chance (enemyLoot.js), the soul's points.
    pub min_damage: Option<i32>,
    pub max_damage: Option<i32>,
    pub parry_sounds: Option<bool>,
    pub blood_index: Option<i32>,
    pub team: Option<String>,
    pub loot_table_key: Option<String>,
    pub map_chance: Option<f64>,
    pub soul_pts: Option<f64>,
}

impl Basics {
    /// GetTextureArchive: the female archive for a female, else the male one (a monster's gender reads male).
    pub fn archive(&self, female: bool) -> u16 {
        if female {
            self.female_texture
        } else {
            self.male_texture
        }
    }
}

/// The whole table, by mobile id (0..42 monsters, 128..146 classes).
pub fn table() -> &'static HashMap<u16, Basics> {
    static TABLE: OnceLock<HashMap<u16, Basics>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: HashMap<String, Basics> =
            serde_json::from_str(include_str!("basics.json")).expect("basics.json is the generated table");
        raw.into_iter().map(|(k, v)| (k.parse().expect("ids are numbers"), v)).collect()
    })
}

/// One mobile id's row.
pub fn basics(id: u16) -> Option<&'static Basics> {
    table().get(&id)
}
