//! The werewolf's and the vampire's forms (src/systems/lycanthropy.js, src/systems/vampirism.js) and the scene rules
//! that read them: what each form allows, refuses, shows and predicts on the client.
//!
//! - [`lycanthropy`]: the curse's entry, the round (the moon, the urge, the health ceiling), the change, the beast's
//!   refusals, voices and roar, the cure.
//! - [`vampirism`]: the curse's entry, the round (the sun's mod, the thirst), the rest gate, the art, the live race,
//!   the hood and the travel map's door, the cure.
//! - [`scenes`]: the hosts' rules that read a form (the watch, the beast's halt, the hit's feeding, the pose byte,
//!   the crypt a new vampire wakes in).
//!
//! The rules work on [`FormsEntity`], the few fields of the player the JS reads. What the JS does to the rest of the
//! character (the cure-all, unequipping, the spell book, the quests, the clock) comes back as an answer for the host.

pub mod lycanthropy;
pub mod scenes;
pub mod vampirism;

/// `LYCANTHROPY_TYPES`: the werewolf strain.
pub const WEREWOLF: i64 = 1;
/// `LYCANTHROPY_TYPES`: the wereboar strain.
pub const WEREBOAR: i64 = 2;

/// `VAMPIRE_CLANS` (the clans' faction ids).
pub mod clan {
    pub const NONE: i64 = 0;
    pub const VRASETH: i64 = 150;
    pub const HAARVENU: i64 = 151;
    pub const THRAFEY: i64 = 152;
    pub const LYREZI: i64 = 153;
    pub const MONTALION: i64 = 154;
    pub const KHULARI: i64 = 155;
    pub const GARLYTHI: i64 = 156;
    pub const ANTHOTIS: i64 = 157;
    pub const SELENU: i64 = 158;
}

/// The DAGGER.SND clips the forms play (`SOUND`).
pub mod sound {
    pub const WEREWOLF_MOVE: i64 = 142;
    pub const WEREWOLF_BARK: i64 = 143;
    pub const WEREWOLF_ATTACK: i64 = 144;
    pub const WEREBOAR_MOVE: i64 = 157;
    pub const WEREBOAR_BARK: i64 = 158;
    pub const WEREBOAR_ATTACK: i64 = 159;
    pub const FEMALE_VAMPIRE_BARK: i64 = 199;
    pub const FEMALE_VAMPIRE_ATTACK: i64 = 200;
    pub const VAMPIRE_BARK: i64 = 205;
    pub const VAMPIRE_ATTACK: i64 = 206;
}

/// `SKILLS` ids the curses lift.
pub mod skill {
    pub const JUMPING: i64 = 3;
    pub const STEALTH: i64 = 16;
    pub const SWIMMING: i64 = 17;
    pub const CLIMBING: i64 = 18;
    pub const RUNNING: i64 = 21;
    pub const HAND_TO_HAND: i64 = 30;
    pub const CRITICAL_STRIKE: i64 = 34;
}

/// `WEAPON_MATERIALS.Iron`: what hits a man.
pub const IRON: i64 = 0;
/// `WEAPON_MATERIALS.Silver`: what hits a beast or a vampire.
pub const SILVER: i64 = 2;
/// `EQUIP_SLOTS.RightHand`.
pub const RIGHT_HAND_SLOT: i64 = 19;
/// `EQUIP_SLOTS.LeftHand`.
pub const LEFT_HAND_SLOT: i64 = 21;
/// The game act that asks the realm for a curse's spells (src/systems/spell/curseBookAsk.js `bookAct(entity, 'curseSpells', {})`).
pub const CURSE_SPELLS_ACT: &str = "curseSpells";

/// The live lycanthropy entry (the curse's `activeEffects` entry, CustomSaveData_v1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LycanthropyCurse {
    /// [`WEREWOLF`] or [`WEREBOAR`].
    pub infection_type: i64,
    /// In beast form.
    pub is_transformed: bool,
    /// The kill clock's last innocent (`?? 0`).
    pub last_killed_innocent: f64,
    /// The last change's minute (`?? 0`).
    pub last_cast_morph_self: f64,
    /// The last change that healed; `None` for none yet.
    pub last_morph_heal: Option<f64>,
    /// Hircine's Ring was worn at the last round.
    pub wearing_hircine_ring: bool,
    /// The month without a kill has passed.
    pub urge_to_kill_rising: bool,
    /// The round of the last hunt nag (`?? 0`).
    pub last_urge_notify: f64,
    /// The race name while changed: `Werewolf` or `Wereboar`.
    pub race_name_override: Option<String>,
    /// The beast's stat mods, by attribute name.
    pub stat_mods: Vec<(&'static str, f64)>,
    /// The beast's skill mods, by skill id.
    pub skill_mods: Vec<(i64, f64)>,
    /// Real seconds to the next move noise; `None` on a curse saved before it existed.
    pub move_sound_timer: Option<f64>,
}

/// The live vampirism entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VampirismCurse {
    /// The clan (`clan::*`).
    pub clan: i64,
    /// The last feed's minute (`?? 0`).
    pub last_time_fed: f64,
    /// The first clan quest has been offered.
    pub has_started_initial_vampire_quest: bool,
    /// The curse's stat mods, by attribute name.
    pub stat_mods: Vec<(&'static str, f64)>,
    /// The curse's skill mods, by skill id.
    pub skill_mods: Vec<(i64, f64)>,
    /// Fed within a day, as the last round read it; `None` before a round.
    pub satiated: Option<bool>,
}

/// A racial override: the live curse entry, which is also the `racialOverride` marker.
#[derive(Clone, Debug, PartialEq)]
pub enum Curse {
    Lycanthropy(LycanthropyCurse),
    Vampirism(VampirismCurse),
}

/// `racialOverridePending`: the infection's hand-off, the curse not yet made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pending {
    /// The lycanthropy strain, 0 for none.
    pub lycanthropy: i64,
    /// The vampire clan, 0 for none.
    pub clan: i64,
}

/// What a hand holds, as the change reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    /// A pair of Hand Wraps (template 563): they stay on the claws.
    pub hand_wraps: bool,
}

/// One spell in the book, as the curse rules read and write it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookSpell {
    /// `lycanthrope`, `vampire`, or none.
    pub tag: Option<String>,
    pub name: String,
    /// The SPELLS.STD record index.
    pub index: Option<i64>,
}

/// The player's fields the form rules read and write.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormsEntity {
    /// The live racial override, if any.
    pub curse: Option<Curse>,
    /// The infection's hand-off.
    pub pending: Option<Pending>,
    pub health: f64,
    /// `maxHealth` (the live maximum).
    pub max_health: Option<f64>,
    /// `rawMaxHealth` (the stored one).
    pub raw_max_health: Option<f64>,
    /// The lycanthrope's ceiling while the urge rises.
    pub max_health_limiter: Option<f64>,
    /// `renownHp`, the online layer (read through `renownHpOf`).
    pub renown_hp: f64,
    /// `minMetalToHit`, written by the rounds.
    pub min_metal_to_hit: Option<i64>,
    /// `isInBeastForm`, written by the rounds and the change.
    pub is_in_beast_form: Option<bool>,
    /// The clan a cured vampire was.
    pub previous_vampire_clan: Option<i64>,
    /// The enchantments on each ring slot as `(type, param)`; `None` for an empty slot.
    pub rings: [Option<Vec<(i64, i64)>>; 2],
    /// The right and left hands.
    pub hands: [Option<Held>; 2],
    /// A cloak or robe is worn hood up (src/systems/survival/temperature.js cloakState's `hood`).
    pub hood_up: bool,
    /// The career's DamageFromSunlight bit.
    pub career_sun_damage: bool,
    /// The birth race: its key or display name.
    pub race: Option<String>,
    /// The birth race's id, for a save that carries only that.
    pub race_id: Option<f64>,
    /// `gender === 'female'`.
    pub female: bool,
    pub level: f64,
    pub spells: Vec<BookSpell>,
    /// A realm home keeps this character's book: the curse's spells are asked of it ([`CURSE_SPELLS_ACT`]).
    pub realm_book: bool,
}

impl FormsEntity {
    /// `liveLycanthropy(entity)`.
    pub fn lycanthropy(&self) -> Option<&LycanthropyCurse> {
        match &self.curse {
            Some(Curse::Lycanthropy(c)) => Some(c),
            _ => None,
        }
    }
    fn lycanthropy_mut(&mut self) -> Option<&mut LycanthropyCurse> {
        match &mut self.curse {
            Some(Curse::Lycanthropy(c)) => Some(c),
            _ => None,
        }
    }
    /// `liveVampirism(entity)`.
    pub fn vampirism(&self) -> Option<&VampirismCurse> {
        match &self.curse {
            Some(Curse::Vampirism(c)) => Some(c),
            _ => None,
        }
    }
    fn vampirism_mut(&mut self) -> Option<&mut VampirismCurse> {
        match &mut self.curse {
            Some(Curse::Vampirism(c)) => Some(c),
            _ => None,
        }
    }
}

/// `renownHpOf(entity)`: the online layer's health, whole and never negative.
pub fn renown_hp_of(e: &FormsEntity) -> f64 {
    if e.renown_hp.is_finite() && e.renown_hp > 0.0 {
        e.renown_hp.trunc()
    } else {
        0.0
    }
}

/// `String(name).replace(/^!/, '')`: a SPELLS.STD name as the book holds it.
pub fn book_spell_name(name: &str) -> String {
    name.strip_prefix('!').unwrap_or(name).to_string()
}

/// What a new curse asks of the host besides its entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// Run CureAll (`endOldLifeEffects`: poisons, diseases, drained attributes, then the pools filled).
    pub cure_old_life: bool,
    /// Send [`CURSE_SPELLS_ACT`]: the realm writes the spells.
    pub asked_realm: bool,
    /// Spells written into the book here.
    pub granted: usize,
}

/// What a cure asks of the host besides ending the curse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cured {
    /// Send [`CURSE_SPELLS_ACT`] (the realm takes the spells out) instead of removing them here.
    pub asked_realm: bool,
    /// The portrait changed (a beast changed back first).
    pub refresh_head: bool,
}

/// The classic minutes a cure passes (`RaiseTime(60)`: sixty seconds).
pub const CURE_ADVANCE_MINUTES: f64 = 1.0;
