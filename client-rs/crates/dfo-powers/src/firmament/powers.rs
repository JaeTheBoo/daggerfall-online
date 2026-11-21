//! What the Firmament does (src/systems/firmamentPowers.js): the stars' channels laid on a character's sheet, a weapon blow, a
//! spell, what lands on the character, a kill, the magic round and the online layer. The JS registers these on the
//! game's seams and reads the entity itself; here each rule takes what it reads as plain inputs, and the host wires
//! it to its own seams.
//!
//! The combat channels sleep offline, in a duel or an Arena bout, and never answer a blow or a spell at a player;
//! while mentoring they act at the mentor's share. The life channels act wherever the tree is in force.
//!
//! Full paths of the JS this module ports: `src/systems/firmamentPowers.js`.

use super::law::{
    blow_pct, cast_cost_pct, pct_of, stat_def, Blow, Capped, ATTRIBUTES, COMBAT_SKILLS, FIRM_ELEMENTS, LIFE_SKILLS,
};
use super::live::{sky_at_scale, FirmamentLive, NONE};
use super::tree::Ring;
use crate::js::{clamp, jsmath};

/// The registry name the powers answer under (`FIRMAMENT_POWERS`).
pub const FIRMAMENT_POWERS: &str = "firmament";

/// Whose sheet the sky is read for — what the JS reads off the entity.
#[derive(Clone, Copy, Debug, Default)]
pub struct Who<'a> {
    /// `ownPowers(e)`: a player's own entity, never a peer's stand-in.
    pub own: bool,
    /// `servedRecord(e)`: a player's record a game server rolls from.
    pub served: bool,
    /// A served record's sky, as its server handed it (`servedSky`).
    pub served_sky: Option<&'a Capped>,
    /// `mentorPowerScale(e)`: the mentor's share, 1 when not mentoring.
    pub mentor_scale: f64,
}

/// What puts the combat stars to sleep beyond the tree: a refereed bout, and a sheet read with the sky taken off it
/// (`withoutFirmament`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sleep {
    /// `sigilDueling()`: a duel or an Arena bout stands.
    pub dueling: bool,
    /// The sheet is read with the sky taken off (a Wrothgarian strike or spell at a player).
    pub quiet: bool,
}

/// `skyOf(e)`: the tree in force is mine and this is no served record.
fn sky_of(live: &FirmamentLive, who: &Who) -> bool {
    who.own && !who.served && live.in_force()
}

/// `firmamentAwake(e)`: whether the sky's combat channels act for `e` now.
pub fn firmament_awake(live: &FirmamentLive, who: &Who, dueling: bool) -> bool {
    sky_of(live, who) && !dueling
}

/// `fight(e)` / `firmamentFight(e)`: the capped channels that act for `e` in a fight now, at the mentor's share;
/// a served record its server's sky. `NONE` asleep.
pub fn fight(live: &FirmamentLive, who: &Who, sleep: Sleep) -> Capped {
    if !sleep.quiet && firmament_awake(live, who, sleep.dueling) {
        return live.stats_at(who.mentor_scale);
    }
    match who.served_sky.filter(|_| who.served && !sleep.quiet && !sleep.dueling) {
        Some(sky) => sky_at_scale(sky, who.mentor_scale),
        None => NONE.clone(),
    }
}

/// `life(e)`: the capped channels that act for `e` in a life — whole, mentoring or not.
pub fn life(live: &FirmamentLive, who: &Who, quiet: bool) -> Capped {
    if !quiet && sky_of(live, who) {
        live.stats().clone()
    } else {
        NONE.clone()
    }
}

/// `capAt(key, v)`: `v` held inside the channel's budget.
fn cap_at(key: &str, v: f64) -> f64 {
    match stat_def(key) {
        Some(d) => clamp(v, d.min, d.max),
        None => v,
    }
}

/// `attributeGain(entity, a, read)`: a key star's raw points and a small star's share of the permanent value, held
/// to the channel's budget together. `base` is the character's own attribute (NaN where it has none).
fn attribute_gain(a: &str, base: f64, read: impl Fn(&str) -> f64) -> f64 {
    cap_at(a, read(a) + pct_of(base, read(&format!("pct.{a}"))))
}

/// The sheet's channels the sky folds in (the parts of `newMods()` the Firmament writes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirmMods {
    /// Each attribute's gain, by name (zeros left out).
    pub stats: Vec<(&'static str, f64)>,
    /// Each attribute's raised ceiling (gains above zero): a star works on a maxed attribute too.
    pub stat_max: Vec<(&'static str, f64)>,
    /// Each skill's gain, by `SKILLS` name (zeros left out).
    pub skills: Vec<(&'static str, f64)>,
    /// Each element's saving-throw points (zeros left out).
    pub resist: Vec<(&'static str, f64)>,
    /// Armor on every body part (0 for none).
    pub armor: f64,
    /// The carry's multiplier share (`carry / 100`).
    pub weight_mult: f64,
    /// Standing with every social group (0 for none).
    pub standing: f64,
    pub warmth: f64,
    pub dry: f64,
    pub cold_degrees: f64,
    pub heat_degrees: f64,
    pub fatigue_less: f64,
    pub fall_less: f64,
}

/// `firmamentFold(entity)`: the attributes, skills, saving throws, armour, carry, standing and the wardrobe's
/// channels — the combat ones while awake, the life ones while in force. `None` is the empty fold (`EMPTY_MODS`).
/// `attr(a)` is the character's own attribute (NaN where none); `skill(n)` its permanent skill value.
pub fn firmament_fold(
    live: &FirmamentLive,
    who: &Who,
    sleep: Sleep,
    attr: impl Fn(&str) -> f64,
    skill: impl Fn(&str) -> f64,
) -> Option<FirmMods> {
    // a record a server plays reads its server's sky whole
    let served = who.served_sky.filter(|_| who.served);
    let (f, l) = match served {
        Some(sky) => (sky.clone(), sky.clone()),
        None => (fight(live, who, sleep), life(live, who, sleep.quiet)),
    };
    if served.is_none() && f == NONE && l == NONE {
        return None;
    }
    let read = |key: &str| {
        let from = if stat_def(key).is_some_and(|d| d.kind == Ring::Life) { &l } else { &f };
        from.or0(key)
    };
    let mut m = FirmMods::default();
    for a in ATTRIBUTES {
        let v = attribute_gain(a, attr(a), read);
        if v != 0.0 && !v.is_nan() {
            m.stats.push((a, v));
        }
        if v > 0.0 {
            m.stat_max.push((a, v));
        }
    }
    for n in COMBAT_SKILLS.into_iter().chain(LIFE_SKILLS) {
        let share = read(&format!("skillPct.{n}"));
        let from_share = if share != 0.0 && !share.is_nan() { pct_of(skill(n), share) } else { 0.0 };
        let key = format!("skill.{n}");
        let v = cap_at(&key, read(&key) + from_share);
        if v != 0.0 && !v.is_nan() {
            m.skills.push((n, v));
        }
    }
    for e in FIRM_ELEMENTS {
        let v = read(&format!("resist.{e}"));
        if v != 0.0 && !v.is_nan() {
            m.resist.push((e, v));
        }
    }
    m.armor = read("armor");
    m.weight_mult = read("carry") / 100.0;
    m.standing = read("standing");
    m.warmth = read("warmth");
    m.dry = read("dry");
    m.cold_degrees = read("coldDegrees");
    m.heat_degrees = read("heatDegrees");
    m.fatigue_less = read("fatigueLess");
    m.fall_less = read("fallLess");
    Some(m)
}

/// `shareOf(key, damage, pct, keep)`: a percent of `damage`, whole, the fraction carried in `carry` (one carry for
/// each weapon, or the fists). The Stats page's estimate (`keep` false) leaves the carry as it was.
pub fn share_of(carry: &mut f64, damage: f64, pct: f64, keep: bool) -> f64 {
    let exact = (damage * pct) / 100.0 + *carry;
    let whole = if pct >= 0.0 { (exact + 1e-9).floor() } else { (exact - 1e-9).ceil() };
    if keep {
        *carry = exact - whole;
    }
    whole
}

/// The foe a blow lands on, as the blow reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Target {
    /// A player: the sky never answers a blow at one.
    pub is_player: bool,
    /// A ward stands on it.
    pub warded: bool,
}

/// The striker's health, for the wounded condition (below half its maximum).
#[derive(Clone, Copy, Debug, Default)]
pub struct Striker {
    pub health: f64,
    pub max_health: f64,
}

/// `firmamentBlow(weapon, damage, attacker, target, info)`: my weapon's blow at a foe with the sky's percent added,
/// the fraction carried — never below 1 for a blow that landed. `c` is `fight(attacker)`; `blow.skill` the weapon's
/// skill (`HandToHand` with no weapon); `blow.wounded` is read from `striker` here. `room` is the power ceiling's
/// `blowRoom(pct, 'firmament')`. `target` `None` is no target.
#[allow(clippy::too_many_arguments)]
pub fn firmament_blow(
    c: &Capped,
    damage: f64,
    target: Option<Target>,
    striker: Striker,
    blow: Blow,
    room: impl FnOnce(f64) -> f64,
    carry: &mut f64,
    keep: bool,
) -> f64 {
    let Some(t) = target else { return damage };
    if !(damage > 0.0) || t.is_player || t.warded || *c == NONE {
        return damage;
    }
    let wounded = striker.health.is_finite() && striker.max_health > 0.0 && striker.health < striker.max_health / 2.0;
    let pct = room(blow_pct(c, Blow { wounded, ..blow }));
    if pct == 0.0 || pct.is_nan() {
        return damage;
    }
    jsmath::max(1.0, damage + share_of(carry, damage, pct, keep))
}

/// `firmamentSpellPower(caster)`.
pub fn spell_power(c: &Capped) -> f64 {
    c.or0("spellPower")
}

/// `firmamentSpellPierce(caster)`.
pub fn spell_pierce(c: &Capped) -> f64 {
    c.or0("spellPierce")
}

/// `firmamentCastSpeed(entity)`.
pub fn cast_speed(c: &Capped) -> f64 {
    c.or0("castSpeed")
}

/// `firmamentAbsorb(target)`: the chance a destruction spell that strikes me is absorbed.
pub fn absorb(c: &Capped) -> f64 {
    c.or0("absorb")
}

/// `firmamentCastCost(entity, sp, spell)`: my spell's price with the sky's percent off; `schools` the schools of
/// its effects (the school's own channel counts where all are one).
pub fn firmament_cast_cost(c: &Capped, sp: f64, schools: &[&str]) -> f64 {
    if *c == NONE {
        return sp;
    }
    let pct = cast_cost_pct(c, schools);
    if pct == 0.0 || pct.is_nan() {
        sp
    } else {
        (sp * (100.0 - pct)) / 100.0
    }
}

/// The fractions damage taken leaves, one carry a channel (`_takenOwed`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TakenOwed {
    pub blow: f64,
    pub spell: f64,
}

/// `firmamentDamage(entity, dmg)`: a foe's blow by `blowTaken` (`blow` true: a player blow is pending), everything
/// else by `spellTaken` — whole points, the fraction carried. `room` is the power ceiling's
/// `guardRoom(less, 'firmament')`.
pub fn firmament_damage(c: &Capped, dmg: f64, blow: bool, room: impl FnOnce(f64) -> f64, owed: &mut TakenOwed) -> f64 {
    if *c == NONE || !(dmg > 0.0) {
        return dmg;
    }
    let pct = -room(-(if blow { c.or0("blowTaken") } else { c.or0("spellTaken") }));
    if pct == 0.0 || pct.is_nan() {
        return dmg;
    }
    let carry = if blow { &mut owed.blow } else { &mut owed.spell };
    let exact = (dmg * pct) / 100.0 + *carry;
    let whole = if pct >= 0.0 { (exact + 1e-9).floor() } else { (exact - 1e-9).ceil() };
    *carry = exact - whole;
    jsmath::max(0.0, dmg + whole)
}

/// `firmamentEvade(entity)`: a foe's blow, `evade` in a hundred, missing me entirely. `roll` (the door's roll in
/// [0, 1)) is drawn only when there is an evade and a pending blow.
pub fn firmament_evade(c: &Capped, pending_blow: bool, roll: impl FnOnce() -> f64) -> bool {
    let evade = c.or0("evade");
    if evade == 0.0 || evade.is_nan() || !pending_blow {
        return false;
    }
    roll() * 100.0 < evade
}

/// A felled foe, as the kill reads it (`neverCounts`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Foe {
    pub is_player: bool,
    /// A peer's stand-in.
    pub peer: bool,
    /// The city watch.
    pub city_watch: bool,
    /// On the player's side (`team` or `mobileTeam` is `PlayerAlly`).
    pub ally: bool,
}

/// What a power hands to `healMine` and `manaMine`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Restore {
    pub health: Option<f64>,
    pub magicka: Option<f64>,
}

/// `firmamentKill(foe)`: my kill gives `killHeal` and `killMana` percent of my maximums back. `c` is `fight(me)`.
pub fn firmament_kill(foe: Option<Foe>, c: &Capped, max_health: f64, max_magicka: f64) -> Restore {
    let Some(foe) = foe else { return Restore::default() };
    if foe.is_player || foe.peer || foe.city_watch || foe.ally {
        return Restore::default();
    }
    let (kh, km) = (c.or0("killHeal"), c.or0("killMana"));
    Restore {
        health: (kh != 0.0 && !kh.is_nan()).then(|| (max_health * kh) / 100.0),
        magicka: (km != 0.0 && !km.is_nan()).then(|| (max_magicka * km) / 100.0),
    }
}

/// A body's vitals as the round reads them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vitals {
    pub health: f64,
    pub max_health: f64,
    pub magicka: f64,
    pub max_magicka: f64,
}

/// `firmamentRound(entity)`'s regeneration: tenths of a percent of each maximum. The health is what the JS hands to
/// `regenShare` (a made level holds it) before `healMine`; the magicka goes to `manaMine`. The host lays the layer
/// (`firmament_layer`) first and reads `v` after it, as the JS does; it calls this only for its own unserved entity.
pub fn firmament_round(c: &Capped, v: Vitals) -> Restore {
    let (hr, mr) = (c.or0("hpRegen"), c.or0("mpRegen"));
    Restore {
        health: (hr != 0.0 && !hr.is_nan() && v.health > 0.0 && v.health < v.max_health)
            .then(|| (v.max_health * hr) / 1000.0),
        magicka: (mr != 0.0 && !mr.is_nan() && v.magicka < v.max_magicka).then(|| (v.max_magicka * mr) / 1000.0),
    }
}

/// `firmamentLayer(entity)`: the sky's health, magicka and Endurance on the online layer — a key star's raw points
/// and a small star's share of the maximum as it stands without the layer. The answer goes to the sheet's
/// `set_online_layer_extra`. `c` is `fight(entity)`.
pub fn firmament_layer(e: &dfo_sheet::Character, c: &Capped) -> dfo_sheet::character::LayerExtra {
    use dfo_sheet::jsval::JsNum;
    use dfo_sheet::vitals::{max_health, max_magicka, renown_hp_of, renown_mp_of};
    // the live entity's `rawMaxHealth` getter: the stored maximum, 0 where the save held none
    let raw = match &e.max_health {
        JsNum::Undefined => Some(0.0),
        v => v.number().filter(|v| v.is_finite()),
    };
    let base_hp = raw.unwrap_or_else(|| max_health(e) - renown_hp_of(e));
    let base_mp = max_magicka(e) - renown_mp_of(e);
    let own_end = e.stats.as_ref().and_then(|s| s.get(dfo_sheet::Stat::Endurance)).unwrap_or(f64::NAN);
    // an attribute is a combat channel, so the layer reads it off the fight
    let end = attribute_gain("endurance", own_end, |k| c.or0(k));
    // a small star's share is of the body the online floor stands the stored maximum at, never of the layer
    let floored = base_hp + raw.map_or(0.0, |r| dfo_sheet::level::even_hp_of(e, Some(r), own_end + end));
    dfo_sheet::character::LayerExtra {
        hp: cap_at("hp", c.or0("hp") + pct_of(floored, c.or0("hpPct"))),
        mp: cap_at("mp", c.or0("mp") + pct_of(base_mp, c.or0("mpPct"))),
        end,
    }
}
