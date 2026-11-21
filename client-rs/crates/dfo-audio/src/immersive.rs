//! Immersive Footsteps 1.01 (Kirk.O), the mod (`src/systems/immersiveFootsteps.js`): the stride's sound by the ground
//! under the feet and the armour's sway by what is worn, on Unity's 0.02 s fixed step. The mod's own quirks are kept
//! as the JS keeps them. The app loads the clips (`if:<name>`, the mod's MP3s under vendor/immersive-footsteps) and
//! calls [`ImmersiveFootsteps::loaded`]; until then the classic stride plays.

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::needless_range_loop)]

use crate::cues::{Clip, Cue};
use crate::made::Dice;

pub const FIXED_DELTA_TIME: f64 = 0.02;
pub const SWIM_INTERVAL: f64 = 1.75;
pub const REFRESH_SLOTS_TICKS: u32 = 250;
pub const MAX_TICKS_PER_FRAME: i64 = 5;
pub const QUALITY_LOW: i32 = 0;
pub const QUALITY_HIGH: i32 = 1;
pub const FLOOR_TILE: i32 = 0;
pub const FLOOR_STONE: i32 = 1;
pub const FLOOR_WOOD: i32 = 2;
const FLOOR_LEFT: i32 = -2;
pub const LANDING_VOLUME_SCALE: f64 = 4.0;
pub const SWAY_WEIGHTS: [f64; 6] = [2.0, 1.0, 1.0, 3.0, 1.0, 4.0];
/// DAGGER.SND's two fall sounds the mod takes over (src/systems/soundClips.js FallDamage, FallHard).
pub const SOUND_FALL_DAMAGE: u32 = 91;
pub const SOUND_FALL_HARD: u32 = 92;
/// src/systems/armorMaterials.js ARMOR_MATERIAL's two rungs the mod reads.
pub const MATERIAL_CHAIN: i32 = 0x0100;
pub const MATERIAL_IRON: i32 = 0x0200;
/// The seasons the tile ladder reads (src/world/climateSwaps.js SEASON).
pub const SEASON_SUMMER: i32 = 0;
pub const SEASON_WINTER: i32 = 1;

pub const FOOTSTEP_SETS: [&str; 14] = [
    "Chainmail",
    "Leather",
    "Plate",
    "Unarmored",
    "DeepWater",
    "Grass",
    "Gravel",
    "Mud",
    "Path",
    "Sand",
    "ShallowWater",
    "Snow",
    "Tile",
    "Wood",
];
pub const SWAY_SETS: [&str; 3] = ["Chainmail", "Leather", "Plate"];
pub const LANDING_SETS: [&str; 4] = ["Chainmail", "Leather", "Plate", "Unarmored"];

fn prefix(q: i32) -> &'static str {
    if q == QUALITY_HIGH {
        "HQ"
    } else {
        "LQ"
    }
}
fn file_word(s: &str) -> &str {
    match s {
        "DeepWater" => "Deep_Water",
        "ShallowWater" => "Shallow_Water",
        _ => s,
    }
}

/// src/systems/immersiveFootsteps.js clipTable: one table's clip names at a quality (`ChainmailFootstepsMain`, `PlateSwaying`,
/// `LeatherHardLanding`, `WaterLandingSound` ...); empty for no such table.
pub fn clip_table(quality: i32, table: &str) -> Vec<String> {
    let p = prefix(quality);
    if table == "WaterLandingSound" {
        return vec![format!("{p}_Water_Landing_1")];
    }
    for s in FOOTSTEP_SETS {
        let w = file_word(s);
        if table == format!("{s}FootstepsMain") {
            return (1..=3).map(|n| format!("{p}_{w}_Footstep_{n}")).collect();
        }
        if table == format!("{s}FootstepsAlt") {
            return (4..=6).map(|n| format!("{p}_{w}_Footstep_{n}")).collect();
        }
    }
    if let Some(s) = table.strip_suffix("Swaying").filter(|s| SWAY_SETS.contains(s)) {
        return (1..=4).map(|n| format!("{p}_{s}_Swaying_{n}")).collect();
    }
    if let Some(s) = table.strip_suffix("HardLanding").filter(|s| LANDING_SETS.contains(s)) {
        return (1..=2).map(|n| format!("{p}_{s}_Hard_Landing_{n}")).collect();
    }
    vec![]
}

/// src/systems/immersiveFootsteps.js clipNames: every clip LoadAudio asks for at a quality (105).
pub fn clip_names(quality: i32) -> Vec<String> {
    let mut t = vec![];
    for s in FOOTSTEP_SETS {
        t.push(format!("{s}FootstepsMain"));
        t.push(format!("{s}FootstepsAlt"));
    }
    t.extend(SWAY_SETS.iter().map(|s| format!("{s}Swaying")));
    t.extend(LANDING_SETS.iter().map(|s| format!("{s}HardLanding")));
    t.push("WaterLandingSound".into());
    t.iter().flat_map(|k| clip_table(quality, k)).collect()
}

/// src/systems/immersiveFootsteps.js clipFolder: the clip's folder under vendor/immersive-footsteps/Audio/.
pub fn clip_folder(name: &str) -> &'static str {
    let hq = name.starts_with("HQ_");
    let set = name.get(3..).unwrap_or("").split('_').next().unwrap_or("");
    let ends_digit = |suffix: &str| {
        name.len() > suffix.len()
            && name[..name.len() - 1].ends_with(suffix)
            && name.as_bytes()[name.len() - 1].is_ascii_digit()
    };
    if ends_digit("_Swaying_") {
        return if hq { "High_Quality/Armor_Swaying" } else { "Low_Quality/Armor_Swaying" };
    }
    if ends_digit("_Landing_") {
        return if hq { "High_Quality/Fall_Landing" } else { "Low_Quality/Fall_Landing" };
    }
    if LANDING_SETS.contains(&set) {
        return if hq { "High_Quality/Armor_Footsteps" } else { "Low_Quality/Armor" };
    }
    if hq {
        "High_Quality/Climate_Footsteps"
    } else {
        "Low_Quality/Climate"
    }
}
/// The engine's key for a clip.
pub fn sound_key(name: &str) -> String {
    format!("if:{name}")
}

pub const SHALLOW_WATER_TILES: [i32; 13] = [5, 6, 8, 20, 21, 23, 30, 31, 33, 34, 35, 36, 49];
pub const PATH_TILES: [i32; 3] = [46, 47, 55];
pub const TEMPERATE_DIRT_TILES: [i32; 14] = [1, 4, 7, 10, 13, 25, 26, 28, 37, 38, 39, 51, 52, 54];
pub const TEMPERATE_STONE_TILES: [i32; 12] = [3, 14, 16, 17, 24, 27, 29, 32, 43, 44, 45, 50];
pub const DESERT_GRAVEL_TILES: [i32; 14] = [2, 9, 11, 12, 15, 18, 19, 22, 39, 40, 41, 42, 45, 53];
pub const DESERT_STONE_TILES: [i32; 12] = [3, 14, 16, 17, 24, 26, 27, 29, 32, 38, 43, 44];
pub const SWAMP_BOG_TILES: [i32; 15] = [1, 4, 7, 10, 13, 25, 26, 28, 37, 38, 39, 50, 51, 52, 54];
pub const SWAMP_GRASS_TILES: [i32; 11] = [3, 14, 16, 17, 24, 27, 29, 32, 43, 44, 45];
pub const SWAMP_SNOW_ALT_TILES: [i32; 15] = [1, 7, 10, 11, 13, 25, 26, 28, 37, 38, 39, 43, 48, 50, 52];

/// The building floor archives (`archive_record`).
pub const TILE_FLOOR_ARCHIVES: [&str; 29] = [
    "16_3", "37_3", "40_3", "41_0", "41_1", "41_2", "41_3", "44_3", "63_3", "111_2", "111_3", "137_3", "141_0",
    "141_1", "141_2", "141_3", "144_3", "311_3", "337_3", "341_0", "341_1", "341_2", "341_3", "363_3", "411_3",
    "437_3", "440_3", "444_3", "463_3",
];
pub const STONE_FLOOR_ARCHIVES: [&str; 10] =
    ["60_3", "140_3", "160_3", "163_3", "340_3", "360_3", "366_3", "416_3", "460_3", "466_3"];
pub const WOOD_FLOOR_ARCHIVES: [&str; 10] =
    ["28_3", "66_3", "116_3", "128_3", "166_3", "171_3", "316_3", "328_3", "344_3", "428_3"];

mod climate {
    pub const OCEAN: i32 = 223;
    pub const DESERT: i32 = 224;
    pub const DESERT2: i32 = 225;
    pub const MOUNTAIN: i32 = 226;
    pub const RAINFOREST: i32 = 227;
    pub const SWAMP: i32 = 228;
    pub const SUBTROPICAL: i32 = 229;
    pub const MOUNTAIN_WOODS: i32 = 230;
    pub const WOODLANDS: i32 = 231;
    pub const HAUNTED_WOODLANDS: i32 = 232;
}
use climate::*;

pub fn is_snowy_climate(c: i32) -> bool {
    !(c == DESERT || c == DESERT2 || c == RAINFOREST || c == SUBTROPICAL)
}
pub fn is_grassy_climate(c: i32) -> bool {
    c == WOODLANDS || c == HAUNTED_WOODLANDS
}
pub fn is_rocky_climate(c: i32) -> bool {
    c == MOUNTAIN || c == MOUNTAIN_WOODS
}
pub fn is_sandy_climate(c: i32) -> bool {
    c == DESERT || c == DESERT2 || c == SUBTROPICAL
}
pub fn is_swampy_climate(c: i32) -> bool {
    c == SWAMP || c == RAINFOREST
}

/// MaterialReader.FormatName as Unity's renderer hands it back.
pub fn unity_material_name(archive: u32, record: u32) -> String {
    format!("TEXTURE.{archive:03} [Index={record}] (Instance)")
}

/// GetFormattedTextureArchiveFromMaterialName: "TEXTURE.067 [Index=14] (Instance)" -> "67_14"; "" on no match.
pub fn formatted_texture_archive(input: &str) -> String {
    let Some(at) = input.find("TEXTURE.") else { return String::new() };
    let rest = &input[at + 8..];
    let digits = |s: &str| s.bytes().take_while(|b| b.is_ascii_digit()).count();
    let a = digits(rest);
    if a == 0 || !rest[a..].starts_with(" [Index=") {
        return String::new();
    }
    let rest2 = &rest[a + 8..];
    let r = digits(rest2);
    if r == 0 || !rest2[r..].starts_with("] (Instance)") {
        return String::new();
    }
    format!("{}_{}", rest[..a].trim_start_matches('0'), &rest2[..r])
}

/// The interior floor walk: the first material in any floor table decides, wood before stone before tile; none, tile.
pub fn interior_floor_type<S: AsRef<str>>(materials: &[S]) -> i32 {
    for m in materials {
        let key = formatted_texture_archive(m.as_ref());
        if key.is_empty() {
            continue;
        }
        if WOOD_FLOOR_ARCHIVES.contains(&key.as_str()) {
            return FLOOR_WOOD;
        }
        if STONE_FLOOR_ARCHIVES.contains(&key.as_str()) {
            return FLOOR_STONE;
        }
        if TILE_FLOOR_ARCHIVES.contains(&key.as_str()) {
            return FLOOR_TILE;
        }
    }
    FLOOR_TILE
}

/// The mod's settings (readFootstepSettings' defaults).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub quality: i32,
    pub allow_footsteps: bool,
    pub footstep_volume: f64,
    pub footstep_frequency: f64,
    pub allow_sway: bool,
    pub sway_volume: f64,
    pub sway_frequency: f64,
    pub compat_warnings: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            quality: QUALITY_LOW,
            allow_footsteps: true,
            footstep_volume: 1.0,
            footstep_frequency: 0.6,
            allow_sway: true,
            sway_volume: 1.0,
            sway_frequency: 0.6,
            compat_warnings: true,
        }
    }
}

/// The worn pieces' native material values (rriNativeMaterialValue: a Roleplay & Realism class's own, else the item's
/// material), None for an empty slot: helmet, right arm, left arm, chest, gloves, legs, boots.
pub type Worn = [Option<i32>; 7];

/// One frame of the motor and the place (the JS `m`).
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub paused: bool,
    pub grounded: bool,
    pub standing_still: bool,
    pub running: bool,
    pub slow: bool,
    pub riding: bool,
    pub swimming: bool,
    pub pos: [f64; 3],
    pub inside: bool,
    pub in_dungeon: bool,
    pub centre_y: f64,
    pub water_surface_y: Option<f64>,
    pub season: Option<i32>,
    pub climate: Option<i32>,
    pub tile: Option<i32>,
    pub water_walking: bool,
    /// The equip table when the host has one (the 250-tick refresh reads it).
    pub worn: Option<Worn>,
    pub deck: bool,
    pub on_static_geometry: bool,
}

/// UnityEngine.Random.Range(int min, int max): max exclusive.
fn range_int(d: &mut impl Dice, min: i64, max: i64) -> i64 {
    min + (d.roll() * (max - min) as f64).floor() as i64
}
/// CoinFlip.
pub fn coin_flip(d: &mut impl Dice) -> bool {
    range_int(d, 0, 2) != 0
}
/// RollRandomFootstepAudioClip / RollRandomArmorSwayAudioClip: a repeat of the last steps one index over.
pub fn roll_random_audio_clip<'a>(clips: &'a [String], last: Option<&str>, d: &mut impl Dice) -> &'a str {
    let mut i = range_int(d, 0, clips.len() as i64);
    if Some(clips[i as usize].as_str()) == last {
        if i == 0 {
            i += 1;
        } else if i == clips.len() as i64 - 1 {
            i -= 1;
        } else {
            i = if coin_flip(d) { i + 1 } else { i - 1 };
        }
    }
    &clips[i as usize]
}

/// The two MonoBehaviours as one component.
pub struct ImmersiveFootsteps {
    pub s: Settings,
    step_interval: f64,
    plate_sway_interval: f64,
    chain_sway_interval: f64,
    leather_sway_interval: f64,
    weights: [f64; 3],
    last_footstep: Option<String>,
    last_sway: Option<String>,
    pub floor_type: i32,
    worn: Worn,
    quality: Option<i32>,
    last_position: Option<[f64; 3]>,
    distance: f64,
    timers: [f64; 4],
    refresh: u32,
    volume_scale: f64,
    current: Option<String>,
    last_season: i32,
    last_climate: i32,
    last_tile: i32,
    last_floor: Option<&'static str>,
    acc: f64,
    last_m: Option<Frame>,
    pending_exterior: bool,
}

impl ImmersiveFootsteps {
    pub fn new(s: Settings) -> Self {
        let mut me = Self {
            s: s.clone(),
            step_interval: 0.6,
            plate_sway_interval: 0.6,
            chain_sway_interval: 0.6,
            leather_sway_interval: 0.6,
            weights: [0.0; 3],
            last_footstep: None,
            last_sway: None,
            floor_type: FLOOR_TILE,
            worn: [None; 7],
            quality: None,
            last_position: None,
            distance: 0.0,
            timers: [0.0; 4],
            refresh: 0,
            volume_scale: 1.0,
            current: None,
            last_season: SEASON_SUMMER,
            last_climate: OCEAN,
            last_tile: 0,
            last_floor: None,
            acc: 0.0,
            last_m: None,
            pending_exterior: false,
        };
        me.settings(s);
        me
    }

    /// LoadSettings: the intervals overwritten. Answers the quality to load when it changed (the app loads the clips
    /// and calls `loaded`).
    pub fn settings(&mut self, s: Settings) -> Option<i32> {
        self.step_interval = s.footstep_frequency;
        self.plate_sway_interval = s.sway_frequency;
        self.chain_sway_interval = s.sway_frequency;
        self.leather_sway_interval = s.sway_frequency;
        let want = (s.enabled && self.quality != Some(s.quality)).then_some(s.quality);
        self.s = s;
        want
    }

    /// LoadAudio landed: every clip of `quality` stands on the engine.
    pub fn loaded(&mut self, quality: i32) {
        self.quality = Some(quality);
        if self.current.is_none() {
            self.current = Some("PathFootstepsMain".into());
        }
    }

    /// DisableVanillaFootsteps has run: on, and the clips in.
    pub fn owns_stride(&self) -> bool {
        self.s.enabled && self.quality.is_some()
    }

    fn table(&self, name: &str) -> Vec<String> {
        self.quality.map_or(vec![], |q| clip_table(q, name))
    }
    fn set(&mut self, main: &str) {
        self.current = Some(format!("{main}Main"));
    }
    fn mat(&self, i: usize) -> i32 {
        self.worn[i].unwrap_or(-1)
    }
    fn wood_floor(&mut self) {
        let boots = self.worn[6].is_some();
        let m = self.mat(6);
        if boots && m >= MATERIAL_IRON {
            self.set("PlateFootsteps")
        } else if boots && m >= MATERIAL_CHAIN {
            self.set("ChainmailFootsteps")
        } else {
            self.set("WoodFootsteps")
        }
    }
    fn armoured(&mut self, otherwise: &str) {
        let m = self.mat(6);
        if self.worn[6].is_some() {
            if m >= MATERIAL_IRON {
                self.set("PlateFootsteps")
            } else if m >= MATERIAL_CHAIN {
                self.set("ChainmailFootsteps")
            } else {
                self.set(otherwise)
            }
        } else {
            self.set("UnarmoredFootsteps")
        }
    }
    fn update_interior_armor(&mut self) {
        if self.quality.is_none() {
            return;
        }
        match self.floor_type {
            FLOOR_WOOD => self.wood_floor(),
            FLOOR_STONE => self.armoured("PathFootsteps"),
            _ => self.armoured("TileFootsteps"),
        }
    }
    fn update_sway_weights(&mut self) {
        self.weights = [0.0; 3];
        for i in 0..6 {
            let m = self.mat(i);
            if m <= -1 {
                continue;
            }
            let w = SWAY_WEIGHTS[i];
            if m >= MATERIAL_IRON {
                self.weights[0] += w;
            } else if m >= MATERIAL_CHAIN {
                self.weights[1] += w;
            } else {
                self.weights[2] += w;
            }
        }
    }
    fn determine_exterior_now(&mut self) {
        match self.last_m.clone() {
            Some(m) if !m.inside => self.determine_exterior(&m),
            _ => self.pending_exterior = true,
        }
    }
    fn refresh_slots(&mut self, worn: Option<Worn>) {
        let Some(w) = worn else { return };
        self.worn = w;
        self.update_sway_weights();
        if self.last_m.as_ref().is_some_and(|m| m.inside) {
            self.update_interior_armor();
        } else {
            self.floor_type = FLOOR_TILE;
            self.last_tile = 0;
            self.determine_exterior_now();
        }
    }
    fn check_armor_footsteps(&mut self) {
        self.armoured("LeatherFootsteps");
    }
    fn hard_fall_clip(&self, damage: bool) -> Option<String> {
        let i = damage as usize;
        let t = if self.worn[6].is_some() {
            let m = self.mat(6);
            if m >= MATERIAL_IRON {
                "PlateHardLanding"
            } else if m >= MATERIAL_CHAIN {
                "ChainmailHardLanding"
            } else {
                "LeatherHardLanding"
            }
        } else {
            "UnarmoredHardLanding"
        };
        self.table(t).get(i).cloned()
    }
    fn determine_interior(&mut self, m: &Frame) {
        if let (true, Some(w)) = (m.in_dungeon, m.water_surface_y) {
            if m.swimming {
                self.set("DeepWaterFootsteps")
            } else if m.centre_y - 0.57 < w {
                self.set("ShallowWaterFootsteps")
            } else {
                self.check_armor_footsteps()
            }
        }
    }
    fn determine_exterior(&mut self, m: &Frame) {
        let tile_now = m.tile.unwrap_or(0);
        let floor = if m.deck {
            Some("deck")
        } else if m.on_static_geometry && (tile_now == 0 || SHALLOW_WATER_TILES.contains(&tile_now)) {
            Some("floor")
        } else {
            None
        };
        if floor != self.last_floor {
            self.last_floor = floor;
            self.last_tile = FLOOR_LEFT;
        }
        match floor {
            Some("deck") => return self.wood_floor(),
            Some(_) => return self.check_armor_footsteps(),
            None => {}
        }
        let season = m.season.unwrap_or(SEASON_SUMMER);
        let c = m.climate.unwrap_or(OCEAN);
        let t = tile_now;
        if self.last_tile != t || self.last_climate != c || self.last_season != season {
            self.last_season = season;
            self.last_climate = c;
            self.last_tile = t;
            let has = |l: &[i32]| l.contains(&t);
            if t == 0 {
                self.set(if m.water_walking { "ShallowWaterFootsteps" } else { "DeepWaterFootsteps" });
            } else if has(&SHALLOW_WATER_TILES) {
                self.set("ShallowWaterFootsteps");
            } else if has(&PATH_TILES) {
                self.check_armor_footsteps();
            } else if season == SEASON_WINTER && is_snowy_climate(c) {
                self.set(if c == SWAMP && has(&SWAMP_SNOW_ALT_TILES) { "MudFootsteps" } else { "SnowFootsteps" });
            } else if is_grassy_climate(c) || is_rocky_climate(c) {
                if has(&TEMPERATE_DIRT_TILES) {
                    self.set("GravelFootsteps")
                } else if has(&TEMPERATE_STONE_TILES) {
                    self.check_armor_footsteps()
                } else {
                    self.set("GrassFootsteps")
                }
            } else if is_sandy_climate(c) {
                if has(&DESERT_GRAVEL_TILES) {
                    self.set("GravelFootsteps")
                } else if has(&DESERT_STONE_TILES) {
                    self.check_armor_footsteps()
                } else {
                    self.set("SandFootsteps")
                }
            } else if is_swampy_climate(c) {
                if has(&SWAMP_BOG_TILES) {
                    self.set("MudFootsteps")
                } else if has(&SWAMP_GRASS_TILES) {
                    self.set("GrassFootsteps")
                } else {
                    self.set("MudFootsteps")
                }
            }
        }
        if self.current.as_ref().is_none_or(|c| self.table(c).is_empty()) {
            self.set("PathFootsteps");
        }
    }

    fn play(&self, out: &mut Vec<Cue>, clip: Option<String>, volume: f64) -> bool {
        let Some(c) = clip else { return false };
        out.push(Cue::OneShot { clip: Clip::Key(sound_key(&c)), volume, pitch: 1.0 });
        true
    }
    fn roll_step(&mut self, d: &mut impl Dice) -> Option<String> {
        let set = self.table(self.current.as_deref()?);
        if set.is_empty() {
            return None;
        }
        let c = roll_random_audio_clip(&set, self.last_footstep.as_deref(), d).to_string();
        self.last_footstep = Some(c.clone());
        Some(c)
    }
    fn roll_sway(&mut self, table: &str, d: &mut impl Dice) -> Option<String> {
        let set = self.table(table);
        if set.is_empty() {
            return None;
        }
        let c = roll_random_audio_clip(&set, self.last_sway.as_deref(), d).to_string();
        self.last_sway = Some(c.clone());
        Some(c)
    }
    fn sway_reroll(&self, d: &mut impl Dice) -> f64 {
        let f = self.s.sway_frequency;
        (f + 0.1) + d.roll() * ((f + 0.4) - (f + 0.1)) - self.weights[2] * 0.02
    }

    fn fixed_update(&mut self, m: &Frame, d: &mut impl Dice, out: &mut Vec<Cue>) {
        if m.paused {
            return;
        }
        self.refresh += 1;
        if self.refresh >= REFRESH_SLOTS_TICKS {
            self.refresh = 0;
            if self.s.allow_footsteps || self.s.allow_sway {
                self.refresh_slots(m.worn);
            }
        }
        let swimming = m.swimming;
        if !m.grounded && !swimming {
            return;
        }
        if m.standing_still {
            return;
        }
        let dt = FIXED_DELTA_TIME;
        let (step, sway, vol) = if m.running {
            (1.5, 1.8, 1.25)
        } else if m.slow {
            (0.7, 0.5, 0.6)
        } else {
            (1.0, 1.0, 1.0)
        };
        self.timers[0] += step * dt;
        for t in &mut self.timers[1..] {
            *t += sway * dt;
        }
        self.volume_scale = vol;
        if m.riding || !self.s.allow_footsteps {
            self.timers[0] = 0.0;
        }
        if !self.s.allow_sway {
            self.timers[1..].fill(0.0);
        }
        if swimming {
            let p = m.pos;
            let l = self.last_position.unwrap_or(p);
            self.distance += ((p[0] - l[0]).powi(2) + (p[1] - l[1]).powi(2) + (p[2] - l[2]).powi(2)).sqrt();
            self.last_position = Some(p);
            if self.distance > SWIM_INTERVAL {
                if m.inside {
                    self.determine_interior(m)
                } else {
                    self.determine_exterior(m)
                }
                let c = self.roll_step(d);
                self.play(out, c, self.volume_scale * self.s.footstep_volume);
                self.distance = 0.0;
            }
            self.timers = [0.0; 4];
        }
        if self.timers[0] >= self.step_interval {
            if m.inside {
                self.determine_interior(m)
            } else {
                self.determine_exterior(m)
            }
            if self.s.allow_footsteps {
                let c = self.roll_step(d);
                self.play(out, c, self.volume_scale * self.s.footstep_volume);
            }
            self.timers[0] = 0.0;
        }
        // timers: [footstep, plate, chain, leather]; weights: [plate, chain, leather]
        if self.weights[2] <= 0.0 {
            self.timers[3] = 0.0;
        }
        if self.weights[1] <= 0.0 {
            self.timers[2] = 0.0;
        }
        if self.weights[0] <= 0.0 {
            self.timers[1] = 0.0;
        }
        let sv = self.volume_scale * self.s.sway_volume;
        if self.timers[3] >= self.leather_sway_interval {
            if self.s.allow_sway {
                let c = self.roll_sway("LeatherSwaying", d);
                self.play(out, c, sv);
            }
            self.timers[3] = 0.0;
            self.leather_sway_interval = self.sway_reroll(d);
        }
        if self.timers[2] >= self.chain_sway_interval {
            if self.s.allow_sway {
                let c = self.roll_sway("ChainmailSwaying", d);
                self.play(out, c, sv);
            }
            self.timers[2] = 0.0;
            self.leather_sway_interval = self.sway_reroll(d); // the mod re-rolls the LEATHER interval here
        }
        if self.timers[1] >= self.plate_sway_interval {
            if self.s.allow_sway {
                let c = self.roll_sway("PlateSwaying", d);
                self.play(out, c, sv);
            }
            self.timers[1] = 0.0;
            self.leather_sway_interval = self.sway_reroll(d); // and here
        }
    }

    /// The host's frame: the fixed step under an accumulator (at most five ticks a frame).
    pub fn update(&mut self, dt: f64, m: &Frame, d: &mut impl Dice) -> Vec<Cue> {
        let mut out = vec![];
        if !self.s.enabled {
            self.acc = 0.0;
            return out;
        }
        self.last_m = Some(m.clone());
        if self.quality.is_none() {
            return out;
        }
        if self.last_position.is_none() {
            self.last_position = Some(m.pos);
        }
        if self.pending_exterior && !m.inside {
            self.pending_exterior = false;
            self.determine_exterior(m);
        }
        self.acc += if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let mut ticks = (self.acc / FIXED_DELTA_TIME + 1e-9).floor() as i64;
        if ticks > MAX_TICKS_PER_FRAME {
            ticks = MAX_TICKS_PER_FRAME;
            self.acc = 0.0;
        } else {
            self.acc -= ticks as f64 * FIXED_DELTA_TIME;
        }
        if self.acc < 1e-9 {
            self.acc = 0.0;
        }
        for _ in 0..ticks {
            self.fixed_update(m, d, &mut out);
        }
        out
    }

    fn with_last(&mut self, inside: bool, dungeon: bool, keep_none: bool) {
        self.last_m = match self.last_m.take() {
            Some(mut m) => {
                m.inside = inside;
                m.in_dungeon = dungeon;
                Some(m)
            }
            None if keep_none => None,
            None => Some(Frame { inside, in_dungeon: dungeon, ..Default::default() }),
        };
    }

    /// OnTransitionInterior: `building_type` -1 (BuildingTypes.None) skips the floor walk.
    pub fn on_transition_interior<S: AsRef<str>>(&mut self, building_type: i32, materials: &[S]) {
        self.with_last(true, false, false);
        self.floor_type = if building_type == -1 { FLOOR_TILE } else { interior_floor_type(materials) };
        self.update_interior_armor();
    }
    /// OnTransitionExterior and OnTransitionDungeonExterior.
    pub fn on_transition_exterior(&mut self) {
        self.with_last(false, false, true);
        self.floor_type = FLOOR_TILE;
        self.last_tile = 0;
        self.pending_exterior = true;
    }
    /// OnTransitionDungeonInterior.
    pub fn on_transition_dungeon_interior(&mut self) {
        self.with_last(true, true, false);
        self.floor_type = FLOOR_TILE;
        self.update_interior_armor();
    }
    /// The inventory closed (and every other refresh the host asks for).
    pub fn refresh_equipment(&mut self, worn: Worn) {
        if self.owns_stride() && (self.s.allow_footsteps || self.s.allow_sway) {
            self.refresh_slots(Some(worn));
        }
    }
    /// The three PlayerFootsteps sounds the mod takes over; each answers its play, or None (the classic plays).
    pub fn apply_player_fall_damage(&self) -> Option<Cue> {
        self.landing(self.hard_fall_clip(true))
    }
    pub fn hard_fall_alert(&self) -> Option<Cue> {
        self.landing(self.hard_fall_clip(false))
    }
    pub fn play_large_splash(&self) -> Option<Cue> {
        self.landing(self.table("WaterLandingSound").first().cloned())
    }
    fn landing(&self, clip: Option<String>) -> Option<Cue> {
        if !self.owns_stride() {
            return None;
        }
        let mut out = vec![];
        self.play(&mut out, clip, LANDING_VOLUME_SCALE * self.s.footstep_volume);
        out.pop()
    }
    /// The current set's table name, for the status line.
    pub fn current_set(&self) -> Option<&str> {
        self.current.as_deref()
    }
}

/// ModCompatibilityChecking + ReportModCompatibilityIssues' gate: the warning fires when this mod and its warnings are
/// on and Better Ambience's "Better Footsteps" is on.
pub fn compat_warning_due(s: &Settings, better_ambience_on: bool, better_footsteps_on: bool) -> bool {
    s.enabled && s.compat_warnings && better_ambience_on && better_footsteps_on
}
/// The warning box's lines.
pub const COMPAT_WARNING_LINES: [&str; 8] = [
    "! WARNING !",
    "Compatibility Issue Detected",
    "Immersive Footsteps:",
    "",
    "Disable the 'Better Footsteps' setting for the Better Ambience mod.",
    "Otherwise footstep sounds will be constantly overlapping each other.",
    "",
    "(These automatic warnings can be disabled in Immersive Footsteps settings)",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_names_parse_as_the_mod_reads_them() {
        assert_eq!(formatted_texture_archive(&unity_material_name(67, 14)), "67_14");
        assert_eq!(formatted_texture_archive("nope"), "");
        assert_eq!(clip_names(QUALITY_LOW).len(), 105);
        assert_eq!(clip_folder("HQ_Plate_Swaying_2"), "High_Quality/Armor_Swaying");
        assert_eq!(clip_folder("LQ_Grass_Footstep_1"), "Low_Quality/Climate");
        assert_eq!(clip_folder("LQ_Plate_Footstep_1"), "Low_Quality/Armor");
    }
}
