//! DAGGER.SND's clips by name (src/systems/soundClips.js, DFU's SoundClips): the record indices the game plays, the
//! torches and animals that sound, and the swing and hit a weapon makes.

/// SoundClips' named records (`SOUND`): each its DAGGER.SND record index; `NONE` is "no clip". [`sound::NAMED`]
/// lists them by their JS names.
pub mod sound {
    macro_rules! sounds {
        ($($c:ident $js:literal = $v:literal,)*) => {
            $(pub const $c: i32 = $v;)*
            /// Every clip by its JS name.
            pub const NAMED: &[(&str, i32)] = &[$(($js, $v)),*];
        };
    }
    sounds! {
        NONE "None" = -1,
        ARENA_FIRE_DAEMON "ArenaFireDaemon" = 11,
        ARENA_FANFARE_LEVEL_UP "ArenaFanfareLevelUp" = 32,
        MAKE_ITEM "MakeItem" = 364,
        MAKE_POTION "MakePotion" = 365,
        ARROW_SHOOT "ArrowShoot" = 3,
        BODY_FALL "BodyFall" = 15,
        PLAYER_DOOR_BASH "PlayerDoorBash" = 7,
        ACTIVATE_LOCK_UNLOCK "ActivateLockUnlock" = 316,
        DRAW_WEAPON "DrawWeapon" = 78,
        EQUIP_SHORT_BLADE "EquipShortBlade" = 377,
        EQUIP_LONG_BLADE "EquipLongBlade" = 378,
        EQUIP_TWO_HANDED_BLADE "EquipTwoHandedBlade" = 379,
        EQUIP_STAFF "EquipStaff" = 380,
        EQUIP_MACE_OR_HAMMER "EquipMaceOrHammer" = 413,
        EQUIP_FLAIL "EquipFlail" = 414,
        EQUIP_AXE "EquipAxe" = 415,
        EQUIP_BOW "EquipBow" = 416,
        EQUIP_LEATHER "EquipLeather" = 417,
        DUNGEON_DOOR_CLOSE "DungeonDoorClose" = 24,
        DUNGEON_DOOR_OPEN "DungeonDoorOpen" = 25,
        NORMAL_DOOR_CLOSE "NormalDoorClose" = 93,
        NORMAL_DOOR_OPEN "NormalDoorOpen" = 94,
        HORSE_CLOP "HorseClop" = 97,
        AMBIENT_WIND_MOAN "AmbientWindMoan" = 65,
        AMBIENT_WIND_MOAN_DEEP "AmbientWindMoanDeep" = 66,
        AMBIENT_WIND_BLOW1 "AmbientWindBlow1" = 70,
        AMBIENT_WIND_BLOW1A "AmbientWindBlow1a" = 71,
        AMBIENT_WIND_BLOW1B "AmbientWindBlow1b" = 72,
        ANIMAL_HORSE "AnimalHorse" = 99,
        ANIMAL_DOG "AnimalDog" = 100,
        ANIMAL_CAT "AnimalCat" = 101,
        ANIMAL_PIG "AnimalPig" = 102,
        ANIMAL_COW "AnimalCow" = 103,
        HORSE_AND_CART "HorseAndCart" = 104,
        HORSE_CLOP2 "HorseClop2" = 298,
        SWING_LOW_PITCH "SwingLowPitch" = 105,
        SWING_HIGH_PITCH "SwingHighPitch" = 106,
        ENEMY_WEREWOLF_MOVE "EnemyWerewolfMove" = 142,
        ENEMY_WEREWOLF_BARK "EnemyWerewolfBark" = 143,
        ENEMY_WEREWOLF_ATTACK "EnemyWerewolfAttack" = 144,
        ENEMY_WEREBOAR_MOVE "EnemyWereboarMove" = 157,
        ENEMY_WEREBOAR_BARK "EnemyWereboarBark" = 158,
        ENEMY_WEREBOAR_ATTACK "EnemyWereboarAttack" = 159,
        ENEMY_FEMALE_VAMPIRE_BARK "EnemyFemaleVampireBark" = 199,
        ENEMY_FEMALE_VAMPIRE_ATTACK "EnemyFemaleVampireAttack" = 200,
        ENEMY_VAMPIRE_BARK "EnemyVampireBark" = 205,
        ENEMY_VAMPIRE_ATTACK "EnemyVampireAttack" = 206,
        FALL_DAMAGE "FallDamage" = 91,
        FALL_HARD "FallHard" = 92,
        HIT1 "Hit1" = 108,
        HIT2 "Hit2" = 109,
        HIT3 "Hit3" = 110,
        HIT4 "Hit4" = 111,
        HIT5 "Hit5" = 112,
        SPLASH_LARGE "SplashLarge" = 342,
        SWING_MEDIUM_PITCH "SwingMediumPitch" = 347,
        BURNING "Burning" = 420,
        PARRY6 "Parry6" = 433,
        WOOD_ELF_MALE_PAIN1 "WoodElfMalePain1" = 405,
        BRETON_MALE_PAIN3 "BretonMalePain3" = 392,
        REDGUARD_MALE_PAIN3 "RedguardMalePain3" = 395,
        NORD_MALE_PAIN3 "NordMalePain3" = 398,
        DARK_ELF_MALE_PAIN3 "DarkElfMalePain3" = 401,
        HIGH_ELF_MALE_PAIN3 "HighElfMalePain3" = 404,
        WOOD_ELF_MALE_PAIN3 "WoodElfMalePain3" = 407,
        KHAJIIT_MALE_PAIN3 "KhajiitMalePain3" = 410,
        ARGONIAN_MALE_PAIN3 "ArgonianMalePain3" = 42,
        BRETON_FEMALE_PAIN3 "BretonFemalePain3" = 45,
        REDGUARD_FEMALE_PAIN3 "RedguardFemalePain3" = 48,
        NORD_FEMALE_PAIN3 "NordFemalePain3" = 51,
        DARK_ELF_FEMALE_PAIN3 "DarkElfFemalePain3" = 54,
        HIGH_ELF_FEMALE_PAIN3 "HighElfFemalePain3" = 57,
        WOOD_ELF_FEMALE_PAIN3 "WoodElfFemalePain3" = 60,
        KHAJIIT_FEMALE_PAIN3 "KhajiitFemalePain3" = 424,
        ARGONIAN_FEMALE_PAIN3 "ArgonianFemalePain3" = 427,
        IGNITE "Ignite" = 16,
        LEVEL_UP "LevelUp" = 96,
        DICE_ROLL "DiceRoll" = 300,
        BUTTON_CLICK "ButtonClick" = 360,
        GOLD_PIECES "GoldPieces" = 361,
        PAGE_TURN "PageTurn" = 362,
        PARCHMENT_SCRATCHING "ParchmentScratching" = 363,
        SELECT_CLASS_DRUMS "SelectClassDrums" = 374,
        OPEN_BOOK "OpenBook" = 384,
        SPOOKY_MID "SpookyMid" = 1,
        ARROW_HIT "ArrowHit" = 4,
        CAST_SPELL1 "CastSpell1" = 81,
        CAST_SPELL2 "CastSpell2" = 82,
        CAST_SPELL3 "CastSpell3" = 83,
        CAST_SPELL4 "CastSpell4" = 84,
        CAST_SPELL5 "CastSpell5" = 85,
        SPELL_IMPACT_MAGIC "SpellImpactMagic" = 86,
        SPELL_IMPACT_POISON "SpellImpactPoison" = 87,
        SPELL_IMPACT_FIRE "SpellImpactFire" = 89,
        PAIN_SOUND "PainSound" = 299,
        GROAN "Groan" = 458,
    }
}

/// RDBLayout.IsTorchFlat: the lights archive's records that burn.
pub const TORCH_ARCHIVE: u32 = 210;
pub const TORCH_RECORDS: [u32; 8] = [0, 1, 6, 16, 17, 18, 19, 20];
pub const TORCH_MAX_DISTANCE: f64 = 5.0;
pub const TORCH_VOLUME: f64 = 0.7;

/// Whether a flat is a burning torch.
pub fn is_torch_flat(archive: u32, record: u32) -> bool {
    archive == TORCH_ARCHIVE && TORCH_RECORDS.contains(&record)
}

/// GameObjectHelper.AddAnimalAudioSource: the animals' archive.
pub const ANIMALS_ARCHIVE: u32 = 201;

/// An animal flat's sound by its record (0/1 horse, 3/4 cow, 5/6 pig, 7/8 cat, 9/10 dog), or none.
pub fn animal_sound_by_record(record: u32) -> Option<i32> {
    Some(match record {
        0 | 1 => sound::ANIMAL_HORSE,
        3 | 4 => sound::ANIMAL_COW,
        5 | 6 => sound::ANIMAL_PIG,
        7 | 8 => sound::ANIMAL_CAT,
        9 | 10 => sound::ANIMAL_DOG,
        _ => return None,
    })
}

/// A hit on a foe plays at this volume scale (EnemySounds.cs), positional at the foe.
pub const ENEMY_HIT_VOLUME: f64 = 1.1;
/// A hit on the player plays flat at this scale (PlayerFootsteps.cs).
pub const PLAYER_HIT_VOLUME: f64 = 1.0;

/// What swings: no weapon (or Hand Wraps, or claws) swings as a fist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swinger {
    Fist,
    /// A weapon's template index, and a custom class's own swing clip (a mod's weapon registers one).
    Weapon {
        template: u32,
        custom: Option<i32>,
    },
}

/// GetSwingSound (DaggerfallUnityItem.cs): the swing's pitch by template; a bow looses an arrow; anything else none.
pub fn swing_sound_for(w: Swinger) -> i32 {
    let Swinger::Weapon { template, custom } = w else { return sound::SWING_HIGH_PITCH };
    if let Some(c) = custom {
        return c;
    }
    match template {
        126 | 127 | 121 | 122 | 123 | 125 => sound::SWING_LOW_PITCH,
        118 | 120 | 119 | 117 | 128 | 115 | 124 => sound::SWING_MEDIUM_PITCH,
        113 | 114 | 116 => sound::SWING_HIGH_PITCH,
        129 | 130 => sound::ARROW_SHOOT,
        _ => sound::NONE,
    }
}

/// PlayHitSound (EnemySounds.cs): a weapon's hit Hit1 + [0, 5), a fist's (Hand Wraps too) Hit1 + [2, 4). `roll` is
/// [0, 1).
pub fn hit_sound_for(weapon: bool, roll: f64) -> i32 {
    sound::HIT1 + if weapon { (roll * 5.0).floor() as i32 } else { 2 + (roll * 2.0).floor() as i32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swings_and_hits() {
        assert_eq!(swing_sound_for(Swinger::Fist), 106);
        assert_eq!(swing_sound_for(Swinger::Weapon { template: 126, custom: None }), 105);
        assert_eq!(swing_sound_for(Swinger::Weapon { template: 124, custom: None }), 347);
        assert_eq!(swing_sound_for(Swinger::Weapon { template: 130, custom: None }), 3);
        assert_eq!(swing_sound_for(Swinger::Weapon { template: 131, custom: None }), -1);
        assert_eq!(swing_sound_for(Swinger::Weapon { template: 131, custom: Some(417) }), 417);
        assert_eq!(hit_sound_for(true, 0.999), 112);
        assert_eq!(hit_sound_for(false, 0.0), 110);
        assert_eq!(hit_sound_for(false, 0.99), 111);
        assert!(is_torch_flat(210, 16) && !is_torch_flat(210, 2));
        assert_eq!(animal_sound_by_record(2), None);
    }
}
