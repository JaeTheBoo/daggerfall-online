//! Elite foes, raid leaders, the Colossus and staff bosses, ported from `src/systems/eliteFoes.js`: who may be made
//! elite, what a promotion does to a foe's health and damage, the seeded picks of a dungeon's elites, the glow, the
//! sizes, and a staff boss's capped hits.
//!
//! Elite loot (`eliteLoot`, `tieredGear`, `grantEliteLoot`) rolls items through the loot system and is not ported.

use dfo_motor::jsmath;

use crate::js::{is_safe_integer, round, to_int32, JsMath};

/// An elite's health, times.
pub const ELITE_FOE_HEALTH_MULT: f64 = 5.0;
/// An elite's damage, times.
pub const ELITE_FOE_DAMAGE_MULT: f64 = 3.0;
/// In an Elite Dungeon.
pub const ELITE_FOE_ELITE_DUNGEON_HEALTH_MULT: f64 = 7.0;
/// In an Elite Dungeon.
pub const ELITE_FOE_ELITE_DUNGEON_DAMAGE_MULT: f64 = 4.0;
/// In a Super Dungeon.
pub const ELITE_FOE_SUPER_DUNGEON_HEALTH_MULT: f64 = 9.0;
/// In a Super Dungeon.
pub const ELITE_FOE_SUPER_DUNGEON_DAMAGE_MULT: f64 = 4.5;
/// An elite's size.
pub const ELITE_FOE_SIZE: f64 = 1.25;
/// The chance an overworld foe is elite.
pub const ELITE_FOE_OVERWORLD_CHANCE: f64 = 0.05;
/// An Elite Dungeon's fewest elites.
pub const ELITE_FOE_DUNGEON_MIN: f64 = 3.0;
/// Its most.
pub const ELITE_FOE_DUNGEON_MAX: f64 = 4.0;
/// The chance a normal dungeon holds one.
pub const ELITE_FOE_NORMAL_DUNGEON_CHANCE: f64 = 0.2;
/// The name's prefix.
pub const ELITE_FOE_PREFIX: &str = "Elite ";
/// The lowest level made elite.
pub const ELITE_FOE_MIN_LEVEL: f64 = 3.0;
/// The Renown elites open at.
pub const ELITE_FOE_MIN_RENOWN: f64 = 5.0;
/// The glow's pad.
pub const ELITE_FOE_PAD: [f64; 4] = [0.08, 0.03, 0.08, 0.24];
/// A corpse's glow.
pub const ELITE_CORPSE_GLOW: f64 = 0.85;
/// A corpse's pad.
pub const ELITE_CORPSE_PAD: [f64; 4] = [0.08, 0.03, 0.08, 0.03];
/// A raid leader's size.
pub const RAID_LEADER_SIZE: f64 = 1.5;
/// The Colossus's health, times.
pub const COLOSSUS_HEALTH: f64 = 3.0;
/// A staff boss's glow over an elite's.
pub const STAFF_BOSS_GLOW: f64 = 2.0;
/// A staff boss's health, times.
pub const STAFF_BOSS_HEALTH_MULT: f64 = 10.0;
/// A staff boss's damage, times.
pub const STAFF_BOSS_DAMAGE_MULT: f64 = ELITE_FOE_DAMAGE_MULT;
/// The least metal that hurts a staff boss (silver).
pub const STAFF_BOSS_MIN_METAL: f64 = 2.0;
/// A staff boss's armour.
pub const STAFF_BOSS_ARMOR: f64 = 10.0;
/// The share of a spell's damage a staff boss takes.
pub const STAFF_BOSS_SPELL_TAKEN: f64 = 0.1;
/// The most of its health one hit takes, shared among its fighters.
pub const STAFF_BOSS_HIT_SHARE: f64 = 0.01;
/// The most fighters counted.
pub const STAFF_BOSS_FIGHTERS_MAX: f64 = 100.0;
/// The City Watch's mobile type: never made elite.
pub const KNIGHT_CITY_WATCH: f64 = 146.0;

/// The fields of a foe that the promotions read and write.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Foe {
    /// Its level.
    pub level: f64,
    /// Its mobile type.
    pub mobile_type: f64,
    /// Its team (`PlayerAlly` is never elite).
    pub team: String,
    /// Its mobile's team.
    pub mobile_team: String,
    /// Its most health.
    pub max_health: f64,
    /// Its health.
    pub health: f64,
    /// Its health multiple.
    pub health_mult: Option<f64>,
    /// Its damage multiple.
    pub damage_scale: Option<f64>,
    /// Elite.
    pub elite_foe: bool,
    /// A raid leader's name.
    pub raid_leader: Option<String>,
    /// The Colossus.
    pub colossus: bool,
    /// A staff boss's size.
    pub staff_boss: Option<f64>,
    /// An event's foe.
    pub event_foe: bool,
    /// The least metal that hurts it.
    pub min_metal_to_hit: Option<f64>,
    /// Its armour by part.
    pub armor_values: Option<Vec<f64>>,
    /// Its armour.
    pub armor: Option<f64>,
}

/// `eliteRenownOpen`: elites open offline, or online from Renown 5.
pub fn elite_renown_open(online: bool, renown: f64) -> bool {
    !online || (is_safe_integer(renown) && renown >= ELITE_FOE_MIN_RENOWN)
}

/// `eliteEligible`.
pub fn elite_eligible(f: &Foe, check_level: bool) -> bool {
    (!check_level || f64::from(to_int32(f.level)) >= ELITE_FOE_MIN_LEVEL)
        && f.mobile_type != KNIGHT_CITY_WATCH
        && f.team != "PlayerAlly"
        && f.mobile_team != "PlayerAlly"
}

/// `elitesAllowed`: online, in a room, or with loot rarity on.
pub fn elites_allowed(online_page: bool, in_room: bool, loot_rarity_on: bool) -> bool {
    online_page || in_room || loot_rarity_on
}

fn scaled(health: f64, x: f64) -> f64 {
    1f64.js_max(round((if health == 0.0 || health.is_nan() { 1.0 } else { health }) * x))
}

fn prior_scale(f: &Foe) -> f64 {
    f.damage_scale.filter(|d| d.is_finite() && *d > 0.0).unwrap_or(1.0)
}

/// `promoteEliteFoe`: makes a foe elite; on the owner's side its health grows, on every side its damage. False for a
/// foe that may not be elite.
pub fn promote_elite_foe(f: &mut Foe, own: bool, elite_dungeon: bool, super_dungeon: bool, check_level: bool) -> bool {
    if f.elite_foe {
        return true;
    }
    if own && !elite_eligible(f, check_level) {
        return false;
    }
    f.elite_foe = true;
    if own {
        let hm = if super_dungeon {
            ELITE_FOE_SUPER_DUNGEON_HEALTH_MULT
        } else if elite_dungeon {
            ELITE_FOE_ELITE_DUNGEON_HEALTH_MULT
        } else {
            ELITE_FOE_HEALTH_MULT
        };
        f.max_health = scaled(f.max_health, hm);
        f.health = f.max_health;
        f.health_mult = Some(f.health_mult.unwrap_or(1.0) * hm);
    }
    let dm = if super_dungeon {
        ELITE_FOE_SUPER_DUNGEON_DAMAGE_MULT
    } else if elite_dungeon {
        ELITE_FOE_ELITE_DUNGEON_DAMAGE_MULT
    } else {
        ELITE_FOE_DAMAGE_MULT
    };
    f.damage_scale = Some(prior_scale(f) * dm);
    true
}

/// `promoteRaidLeader`: an elite with a name (its loot is the loot system's).
pub fn promote_raid_leader(f: &mut Foe, own: bool, name: &str) {
    promote_elite_foe(f, own, false, false, false);
    if f.raid_leader.is_none() {
        f.raid_leader = Some(name.to_string());
    }
}

/// `promoteColossus`: a raid leader with three times the health.
pub fn promote_colossus(f: &mut Foe, own: bool, name: &str) {
    promote_raid_leader(f, own, name);
    if f.colossus {
        return;
    }
    f.colossus = true;
    if own {
        f.max_health = 1f64.js_max(round(f.max_health * COLOSSUS_HEALTH));
        f.health = f.max_health;
        f.health_mult = Some(f.health_mult.unwrap_or(1.0) * COLOSSUS_HEALTH);
    }
}

/// `promoteStaffBoss`: a staff event's boss: sized 1.5..3, health by `hp` (whole, to a million) or `health_x` (to 100),
/// silver to hurt, light armour.
pub fn promote_staff_boss(f: &mut Foe, own: bool, size_pct: f64, health_x: f64, hp: f64) {
    if f.staff_boss.is_some() {
        return;
    }
    f.staff_boss = Some(1.5f64.js_max(3f64.js_min(size_pct / 100.0)));
    f.elite_foe = true;
    f.event_foe = true;
    if own {
        let base = if f.max_health == 0.0 || f.max_health.is_nan() { 1.0 } else { f.max_health };
        let hx = if is_safe_integer(hp) && hp >= 1.0 {
            1e6f64.js_min(hp) / base
        } else if health_x.is_finite() && health_x >= 1.0 {
            100f64.js_min(health_x)
        } else {
            STAFF_BOSS_HEALTH_MULT
        };
        f.max_health = scaled(f.max_health, hx);
        f.health = f.max_health;
        f.health_mult = Some(f.health_mult.unwrap_or(1.0) * hx);
    }
    f.damage_scale = Some(prior_scale(f) * STAFF_BOSS_DAMAGE_MULT);
    f.min_metal_to_hit = Some(f.min_metal_to_hit.unwrap_or(-1.0).js_max(STAFF_BOSS_MIN_METAL));
    f.armor_values = Some(
        (0..7)
            .map(|i| f.armor_values.as_ref().and_then(|a| a.get(i).copied()).unwrap_or(100.0).js_min(STAFF_BOSS_ARMOR))
            .collect(),
    );
    f.armor = Some(f.armor.unwrap_or(100.0).js_min(STAFF_BOSS_ARMOR));
}

/// `eliteHash`: FNV-1a over the parts' words, each closed by a comma.
pub fn elite_hash(parts: &[&str]) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for p in parts {
        for c in p.encode_utf16() {
            h ^= u32::from(c);
            h = h.wrapping_mul(16_777_619);
        }
        h ^= 44;
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// `eliteRng`: a seeded die.
pub fn elite_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(1_831_565_813);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// A dungeon foe as the elite pick reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DungeonFoe {
    /// An ally.
    pub allied: bool,
    /// Passive.
    pub passive: bool,
    /// A champion already.
    pub champion: bool,
    /// Its kind's level (a class enemy's is the caller's).
    pub kind_level: f64,
}

/// An elite picked: its index and its trait seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElitePick {
    /// The foe's index.
    pub i: usize,
    /// `eliteSeed`.
    pub seed: u32,
}

/// `pickDungeonElites`: the foes a dungeon makes elite, drawn from its key (3 or 4 in an Elite Dungeon, one in five
/// normal dungeons has one; `count` overrides).
pub fn pick_dungeon_elites(foes: &[DungeonFoe], key: &str, elite: bool, count: Option<f64>) -> Vec<ElitePick> {
    if foes.is_empty() {
        return vec![];
    }
    let mut rng = elite_rng(elite_hash(&[if elite { "elite-dungeon" } else { "normal-dungeon" }, key]));
    let want = match count.filter(|c| c.fract() == 0.0 && c.is_finite()) {
        Some(c) => c.max(0.0),
        None if elite => {
            ELITE_FOE_DUNGEON_MIN + (rng() * (ELITE_FOE_DUNGEON_MAX - ELITE_FOE_DUNGEON_MIN + 1.0)).floor()
        }
        None => {
            if rng() < ELITE_FOE_NORMAL_DUNGEON_CHANCE {
                1.0
            } else {
                0.0
            }
        }
    };
    let mut pool: Vec<usize> = foes
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.allied && !e.passive && !e.champion && e.kind_level >= ELITE_FOE_MIN_LEVEL)
        .map(|(i, _)| i)
        .collect();
    let mut out = Vec::new();
    while (out.len() as f64) < want && !pool.is_empty() {
        let at = (rng() * pool.len() as f64).floor() as usize;
        let i = pool.remove(at);
        out.push(ElitePick { i, seed: elite_hash(&["elite-trait", key, &i.to_string()]) });
    }
    out
}

/// `rollOverworldElite`: one draw in 0..1.
pub fn roll_overworld_elite(draw: f64, renown_open: bool) -> bool {
    draw < ELITE_FOE_OVERWORLD_CHANCE && renown_open
}

/// `eliteGlow`: an elite's pulse at `now` seconds (a staff boss's two over), 0 for any other foe.
pub fn elite_glow(elite: bool, staff_boss: bool, now_s: f64, phase: f64) -> f64 {
    if !elite {
        return 0.0;
    }
    let k = 0.775 + 0.225 * jsmath::sin(now_s * 3.2 + phase);
    if staff_boss {
        STAFF_BOSS_GLOW + k
    } else {
        k
    }
}

/// A sprite batch's glow (`setBatchEliteGlow`): its glow, pad and clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BatchGlow {
    /// The glow (negative for a corpse).
    pub glow: f64,
    /// The pad.
    pub pad: Option<[f64; 4]>,
    /// The clock, seconds within the hour.
    pub time: Option<f64>,
}

/// `setBatchEliteGlow`.
pub fn set_batch_elite_glow(b: &mut BatchGlow, k: f64, now_s: f64) {
    let v = if k > 0.0 { k } else { 0.0 };
    b.glow = v;
    b.pad = (v > 0.0).then_some(ELITE_FOE_PAD);
    if v > 0.0 {
        b.time = Some(now_s % 3600.0);
    }
}

/// `markEliteCorpseBatch`: a corpse's steady glow from its phase.
pub fn mark_elite_corpse_batch(b: &mut BatchGlow, phase: f64, boss: bool) {
    b.glow = -((if boss { STAFF_BOSS_GLOW } else { 0.0 }) + 0.05 + 0.95 * 1f64.js_min(0f64.js_max(phase)));
    b.pad = Some(ELITE_CORPSE_PAD);
}

/// `eliteSize`: a staff boss's own, a raid leader's, an elite's, else 1.
pub fn elite_size(f: &Foe) -> f64 {
    if let Some(s) = f.staff_boss {
        s
    } else if f.raid_leader.is_some() {
        RAID_LEADER_SIZE
    } else if f.elite_foe {
        ELITE_FOE_SIZE
    } else {
        1.0
    }
}

/// `eliteCorpseSize`: an elite's corpse grown as the foe was.
pub fn elite_corpse_size(size: Option<(f64, f64)>, f: &Foe) -> Option<(f64, f64)> {
    match size {
        Some((w, h)) if f.elite_foe => Some((w * elite_size(f), h * elite_size(f))),
        other => other,
    }
}

/// `staffBossHit`: a hit capped at its share of the boss's health split among its fighters.
pub fn staff_boss_hit(damage: f64, max_health: f64, fighters: f64) -> f64 {
    let m = if max_health > 0.0 { max_health } else { 1.0 };
    damage.js_min(1f64.js_max(round(m * STAFF_BOSS_HIT_SHARE / 1f64.js_max(fighters))))
}

/// `staffBossTaken`: what a staff boss takes from a hit (a spell's a tenth).
pub fn staff_boss_taken(damage: f64, max_health: f64, fighters: f64, spell: bool) -> f64 {
    if !(damage > 0.0) {
        return damage;
    }
    staff_boss_hit(
        if spell { 1f64.js_max(round(damage * STAFF_BOSS_SPELL_TAKEN)) } else { damage },
        max_health,
        fighters,
    )
}
