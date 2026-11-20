//! The Dwarven Dragon's enemy row and frame counts (src/characters/dwarvenDragon.js): the game's own monster, the
//! Iron Atronach's row made a boss. Its pictures, their palette turn and the install into the texture door are
//! drawing (src/characters/dwarvenDragon.js, src/characters/dwarvenDragonShiny.js) and stay with the second track.

/// src/characters/dwarvenDragonId.js: its enemy id and picture archive.
pub const DWARVEN_DRAGON_ID: i64 = 512;
pub const DWARVEN_DRAGON_ARCHIVE: i64 = 1800;
pub const DWARVEN_DRAGON_NAME: &str = "Dwarven Dragon";

/// Frames by record: 0-4 move, 5-9 claw, 10-14 hurt, 15-19 idle, 20-24 hovering.
pub const DWARVEN_DRAGON_FRAMES: [u8; 25] = [8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 8, 8, 8, 8, 8];

/// The row's numbers (`DWARVEN_DRAGON_ROW`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragonRow {
    pub texture: i64,
    pub corpse: (i64, i64),
    pub min_metal_to_hit: i64,
    pub min_damage: i64,
    pub max_damage: i64,
    pub min_health: i64,
    pub max_health: i64,
    pub level: i64,
    pub armor_value: i64,
    pub weight: i64,
    pub map_chance: i64,
    pub soul_pts: i64,
    pub primary_attack_anim_frames: [i64; 9],
    pub move_sound: i64,
    pub bark_sound: i64,
    pub attack_sound: i64,
}

/// The row: behaviour General, affinity Golem, team Magic, it idles, parries with sounds and opens no doors.
pub const DWARVEN_DRAGON_ROW: DragonRow = DragonRow {
    texture: DWARVEN_DRAGON_ARCHIVE,
    corpse: (405, 1),
    min_metal_to_hit: -1,
    min_damage: 20,
    max_damage: 45,
    min_health: 300,
    max_health: 500,
    level: 24,
    armor_value: 0,
    weight: 10000,
    map_chance: 0,
    soul_pts: 0,
    primary_attack_anim_frames: [0, 1, 2, 3, -1, 4, 5, 6, 7],
    move_sound: 222,
    bark_sound: 223,
    attack_sound: 224,
};
