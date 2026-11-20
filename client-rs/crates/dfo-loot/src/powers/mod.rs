//! The Legendary powers' rules (`src/systems/loot/lootPowers.js`): the affix kinds that do something (elemental,
//! slayer, leech, thorns, focus, potency, wellspring, cast speed) and every Legendary, Rare imprint and Gilded record's
//! power, as the blow, strike, landed-blow, damage-door, death-save, hurt, kill, cast, absorption and magic-round
//! answers, the wardrobe's fold and the HUD's chips.
//!
//! The JS registers each answer into a combat or magic registry at import and keeps its memory (stacks, charges,
//! marks, recoveries, carried fractions) as module state keyed by object identity. Here the memory is a
//! [`PowersState`] the host owns; an entity or a weapon is named by a caller-chosen [`Key`]; the world's words (the
//! clock, the night, the duel, the breach, the player's door) come in a [`Ctx`]; and what a power does outside the
//! wearer (a foe hurt, a line said, gold paid, an item given, a spell cast) comes back as [`Out`] values. The wearer's
//! own health and magicka change in place. [`REGISTRIES`] names the registry each answer feeds.
// The JS's comparisons are kept as written: a NaN reads false through them, as it does there.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod ceiling;

use std::collections::{HashMap, HashSet};

use dfo_combat::damage::rules::{
    enemy_entity_group, health_share, ShareOf, ENEMY_GROUP_ANIMALS, ENEMY_GROUP_DAEDRA, ENEMY_GROUP_HUMANOID,
    ENEMY_GROUP_UNDEAD,
};
use dfo_events::elite::foes::KNIGHT_CITY_WATCH;
use dfo_items::weapons::{weapon_skill_used, PISTOLET_TEMPLATE, THUNDERLOCK_TEMPLATE};
use dfo_items::Item;
use dfo_magic::cost::effect_school;
use dfo_magic::record::SpellEffect;
use serde_json::{json, Value};

use crate::rarity::affix::valid_affix;
use crate::rarity::fold::new_mods;
use crate::rarity::show::{counted_pieces, read_lines};
use crate::rarity::Ladder;
use crate::shared::{js, jsmath, round};
pub use ceiling::Ceiling;

/// All the thorns a wearer's pieces sum to, at most, a blow.
pub const THORNS_CAP: f64 = 10.0;
/// All the focus a wearer's pieces sum to, at most (%).
pub const FOCUS_CAP: f64 = 30.0;
/// All the loot takes off a spell's magicka, focus and powers together, at most (%).
pub const SPELL_CUT_MOST: f64 = 50.0;
/// All the casting speed a wearer's pieces sum to, at most (%).
pub const CAST_SPEED_CAP: f64 = 30.0;
/// All the leech a weapon's lines and gems sum to, at most (%).
pub const LEECH_CAP: f64 = 10.0;
/// All the potency a wearer's pieces sum to, at most (%) (`powerBlows.js`).
pub const POTENCY_CAP: f64 = 30.0;
/// All a damage spell's loot power, at most (%) (`powerBlows.js`).
pub const SPELL_POWER_MOST: f64 = 50.0;
/// All the wellspring a wearer's pieces sum to, at most (% of the magicka a kill).
pub const WELLSPRING_CAP: f64 = 10.0;
/// How long after its shot landed a foe's fall is the shot's (seconds); the Undertow's kill heal reads it too.
pub const TOLL_REFUND_S: f64 = 1.0;
/// How far up or down a reach power reaches (metres; `sigilSetPowers.js` REACH_RISE_M).
pub const REACH_RISE_M: f64 = 2.5;
/// The registry name every answer registers under.
pub const LOOT_POWERS: &str = "lootPowers";
/// The two death saves an Elite Breach holds to its next Redoubt, by their ready field.
pub const LOOT_SPIRE_SAVES: [(&str, &str); 2] = [("grace", "graceReady"), ("vigil", "vigilReady")];
/// The blow powers that read this module's memory or the clock: none rides a served record's blow.
const KEPT_HERE: [&str; 5] = ["flow", "firstblood", "toll", "undertow", "moon"];
const ARCHERY: i64 = 33;

/// Each answer and the JS registry it feeds (`registerX` in the file named), in the JS's order.
pub const REGISTRIES: [(&str, &str); 16] = [
    ("PowersState::blow", "registerWeaponBlowMod (systems/entityMods.js)"),
    ("PowersState::strike", "registerPlayerStrikeListener (combat/formulas.js)"),
    ("PowersState::landed", "registerPlayerBlowLanded (systems/sigil/sigilSetPowers.js)"),
    ("cast_cost", "registerSpellCostMod (systems/spellcost.js)"),
    ("cast_speed", "registerCastSpeedMod (systems/castSpeed.js)"),
    ("spell_power", "registerSpellPowerMod (systems/spell/spellPower.js)"),
    ("spell_pierce", "registerSpellPierceMod (systems/spell/spellPower.js)"),
    ("PowersState::damage_mod", "registerPlayerDamageMod (characters/playerEntity.js)"),
    ("PowersState::death_save", "registerPlayerDeathSave (characters/playerEntity.js)"),
    ("PowersState::hurt", "registerPlayerHurtListener (characters/playerEntity.js)"),
    ("PowersState::kill", "registerPlayerKillListener (systems/playerKills.js)"),
    ("PowersState::absorb_chance", "registerAbsorptionChance (systems/absorption.js)"),
    ("PowersState::round", "registerMagicRoundHook (systems/worldTick.js)"),
    ("find", "registerLegendaryFind (systems/loot/lootRarity.js)"),
    ("wardrobe_fold", "registerEntityFold (systems/entityMods.js)"),
    ("PowersState::redoubt_taken", "registerSpireRedoubt (systems/sigil/sigilSetPowers.js)"),
];

/// An entity's or a weapon's identity: the JS keys its memory by the object itself.
pub type Key = u64;

/// A career's tolerance flags (DFCareer.EffectFlags bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tolerance {
    pub resistance: f64,
    pub immunity: f64,
    pub low_tolerance: f64,
    pub critical_weakness: f64,
}

/// `careerTolerance(career, flag)` (`spellcast.js`): the first of resistant, immune, low tolerance and critical
/// weakness whose byte holds the flag, else normal.
pub fn career_tolerance(c: &Tolerance, flag: i32) -> &'static str {
    let has = |b: f64| js::to_int32(b) & flag == flag;
    if has(c.resistance) {
        "Resistant"
    } else if has(c.immunity) {
        "Immune"
    } else if has(c.low_tolerance) {
        "LowTolerance"
    } else if has(c.critical_weakness) {
        "CriticalWeakness"
    } else {
        "Normal"
    }
}

/// A foe as the powers read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Foe {
    pub key: Key,
    pub is_player: bool,
    /// The gate's Warden's ward: out of every reach.
    pub warded: bool,
    /// `affinity === 'Human'`: a class foe.
    pub human: bool,
    pub career_index: f64,
    pub career: Tolerance,
    /// `healthShare(foe)`: `None` where a relay body's word says nothing (read whole).
    pub share: Option<f64>,
    pub level: f64,
    pub mobile_type: f64,
    /// `team === 'PlayerAlly'`.
    pub team_ally: bool,
    /// `mobileTeam === 'PlayerAlly'`.
    pub mobile_team_ally: bool,
}

/// One live record of the player's door (`door.foes()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoorFoe {
    pub foe: Foe,
    pub dead: bool,
    /// `ai.feet`, or `None` for a record without one.
    pub feet: Option<[f64; 3]>,
    /// `ai.isHostile`.
    pub hostile: Option<bool>,
    /// The entity's health (NaN for none): the thorns never take its last point.
    pub health: f64,
}

/// The scene the player stands in (`playerDoor()`).
#[derive(Default)]
pub struct Door<'a> {
    pub foes: Vec<DoorFoe>,
    /// The host's ray (`door.clear(from, to)`), where it has one.
    pub clear: Option<&'a dyn Fn([f64; 3], [f64; 3]) -> bool>,
    /// Whether the door can cast on the player (`door.castOnPlayer`).
    pub cast_on_player: bool,
}

/// The wearer: the player whose powers answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Me<'a> {
    pub key: Key,
    /// `ownPowers(entity)`: the local player, or a player's record a game server rolls from.
    pub own: bool,
    /// `servedRecord(entity)`: a game server's record (the powers that keep memory here never answer it).
    pub served: bool,
    /// The equip table's pieces, in its order (empty slots left out).
    pub worn: &'a [Item],
    /// Each worn piece's key, beside `worn`.
    pub worn_keys: &'a [Key],
    pub health: f64,
    pub max_health: f64,
    pub magicka: f64,
    pub max_magicka: f64,
    /// `Array.isArray(me.items)`: a pack to give a refunded shot into.
    pub has_items: bool,
    /// A career that cannot regenerate magicka while rest's own gate holds it back.
    pub no_regen: bool,
}

impl Me<'_> {
    fn here(&self) -> bool {
        self.own && !self.served
    }
    fn share(&self) -> f64 {
        health_share(ShareOf::Own { health: Some(self.health), max_health: Some(self.max_health) }).unwrap_or(1.0)
    }
}

/// A weapon in hand: its key and its piece.
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    pub key: Key,
    pub item: &'a Item,
}

/// What the blow's runner says of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlowInfo<'a> {
    /// A fist's wraps: their lines and powers ride a bare-handed blow.
    pub wraps: Option<Held<'a>>,
    /// The Stats page's estimate: nothing is spent or carried.
    pub estimate: bool,
    /// The foe has not noticed the player.
    pub unaware: bool,
    /// `info.blow`: `Some(false)` for an off-hand blow that does not count whole.
    pub blow: Option<bool>,
}

/// The world's words a power reads.
pub struct Ctx<'a> {
    /// The ladder: its switch (`lootRarityOn`) and its records (`powerOf`).
    pub ladder: &'a Ladder<'a>,
    /// The powers' clock (seconds).
    pub now: f64,
    /// `setsDueling()`: the powers sleep in a duel.
    pub dueling: bool,
    /// `isNight(skyMinutes())`.
    pub night: bool,
    /// `spireRoomNow()`: the Elite Breach the player stands in.
    pub spire_room: Option<&'a str>,
    /// `tributeServed()`: a home that holds the rules pays Tribute on the server's kill.
    pub tribute_served: bool,
    /// `playerDoor()`.
    pub door: Option<&'a Door<'a>>,
}

/// What a refunded felling shot gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refund {
    /// A gun's pellet (`createPellets(1)`).
    Pellet,
    /// A bow's arrow (`bowDamageArrow()`).
    Arrow,
}

/// What a power does outside the wearer.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// `door.hurtFoe(record, n, word)`.
    Hurt { foe: Key, n: f64, word: Option<String> },
    /// `showFollowUp(n, word, target)`: a follow-up's number on the HUD (`on`: the struck foe, for its own check).
    Shown { n: f64, word: String, on: Option<Key> },
    /// `oweFoe(entity, n)`: a body the relay runs; its host's claim carries it.
    Owe { foe: Key, n: f64 },
    /// A power's line on the HUD.
    Say(String),
    /// `addGoldPieces(me, g, 'deed')`.
    Gold(f64),
    /// `addItem(me.items, ...)`.
    Give(Refund),
    /// `door.castOnPlayer(bundle)`.
    Cast(Value),
}

/// The Undertow's stacks on a foe: how many, until when they hold, and when the last landed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Undertow {
    pub n: f64,
    pub until: f64,
    pub at: f64,
}

/// The last foe a tolling weapon's shot landed on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LastToll {
    pub foe: Key,
    pub at: f64,
    /// The weapon's template index (a gun's shot refunds a pellet, a bow's an arrow).
    pub template: Option<f64>,
}

/// The Broadside's mark on a foe: the weapon that called it, how much harder the answer strikes, until when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Broadside {
    pub by: Key,
    pub pct: f64,
    pub until: f64,
}

/// The heal and magicka fractions carried to the next gift (`systems/playerHeal.js`); the sets and the paths share it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealCarry {
    pub heal_owed: f64,
    pub mana_owed: f64,
}

impl HealCarry {
    /// `healMine(entity, amount)`: whole points, the fraction carried, never past the maximum. Answers what it healed.
    pub fn heal(&mut self, me: &mut Me, amount: f64) -> f64 {
        if !(me.health > 0.0) || !(amount > 0.0) {
            return 0.0;
        }
        let exact = amount + self.heal_owed;
        let whole = (exact + 1e-9).floor();
        self.heal_owed = exact - whole;
        if whole <= 0.0 {
            return 0.0;
        }
        let max = if me.max_health.is_finite() { me.max_health } else { me.health + whole };
        let before = me.health;
        me.health = js::min(max, me.health + whole);
        me.health - before
    }

    /// `manaMine(entity, amount)`: magicka, the fraction carried, never past its maximum.
    pub fn mana(&mut self, me: &mut Me, amount: f64) {
        if !(amount > 0.0) || !me.magicka.is_finite() {
            return;
        }
        let exact = amount + self.mana_owed;
        let whole = (exact + 1e-9).floor();
        self.mana_owed = exact - whole;
        if whole > 0.0 {
            let max = if me.max_magicka.is_finite() { me.max_magicka } else { me.magicka + whole };
            me.magicka = js::min(max, me.magicka + whole);
        }
    }
}

/// The powers' memory (the JS module's state).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowersState {
    /// A weapon's (or the wearer's fists') per-cent fraction, carried to its next blow.
    pub carry: HashMap<Key, f64>,
    pub flow: f64,
    pub flow_until: f64,
    pub bedrock: f64,
    pub bedrock_until: f64,
    pub charges: f64,
    pub vigil_ready: f64,
    pub grace_ready: f64,
    pub haste_ready: f64,
    pub grace_heal: f64,
    /// A death save spent in an Elite Breach: the save and the breach, held to its next Redoubt.
    pub spire_held: Vec<(String, String)>,
    /// The recoveries whose "ready again" is still to be said, in the order they began.
    pub recovering: Vec<String>,
    /// A foe -> until when its blows are hexed.
    pub hexed: HashMap<Key, f64>,
    /// A tolling weapon -> its landed shots since its last toll.
    pub tolls: HashMap<Key, f64>,
    pub last_toll: Option<LastToll>,
    /// The foes the wearer's blows have landed on (First Blood).
    pub struck: HashSet<Key>,
    pub undertow: HashMap<Key, Undertow>,
    pub broadside: HashMap<Key, Broadside>,
    pub heal: HealCarry,
}

/// A power a worn piece carries: its id, its record, and the worn piece's index.
#[derive(Clone, Debug, PartialEq)]
pub struct WornPower {
    pub id: String,
    pub power: Value,
    pub piece: usize,
}

impl WornPower {
    /// The power's kind (`power.kind`).
    pub fn kind(&self) -> &str {
        self.power.get("kind").and_then(Value::as_str).unwrap_or("")
    }
    fn n(&self, k: &str) -> f64 {
        num(&self.power, k)
    }
    fn group(&self) -> Option<&str> {
        self.power.get("group").and_then(Value::as_str)
    }
}

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn num_or0(v: &Value, k: &str) -> f64 {
    match v.get(k) {
        None | Some(Value::Null) => 0.0,
        Some(x) => x.as_f64().unwrap_or(f64::NAN),
    }
}

/// `linesOf(item, id)`: a piece's valid lines of one kind, gems read as law 6 holds them - none with the switch off.
pub fn lines_of(ladder: &Ladder, item: Option<&Item>, id: &str) -> Vec<Value> {
    let Some(item) = item else { return Vec::new() };
    if !ladder.on || !item.get("affixes").is_some_and(Value::is_array) {
        return Vec::new();
    }
    read_lines(item).into_iter().filter(|a| a.get("id").and_then(Value::as_str) == Some(id) && valid_affix(a)).collect()
}

/// `wornPieces(entity)`: the worn pieces' indices, a Legendary's record counted once.
pub fn worn_pieces(me: &Me) -> Vec<usize> {
    counted_pieces(me.worn)
}

/// `wornSum(entity, id)`: a kind's lines summed over everything worn.
pub fn worn_sum(ladder: &Ladder, me: &Me, id: &str) -> f64 {
    worn_pieces(me)
        .into_iter()
        .fold(0.0, |n, i| n + lines_of(ladder, me.worn.get(i), id).iter().fold(0.0, |m, a| m + num(a, "value")))
}

/// `powerIdsOf(it)`: a Legendary's record, a Rare's imprint, a Gilded's record - the strings among them.
fn power_ids(item: &Item) -> Vec<String> {
    Ladder::power_ids_of(item).into_iter().filter_map(|v| v.and_then(|v| v.as_str().map(str::to_string))).collect()
}

/// `foeGroup(target)`: the kind of foe a slayer's edge reads - a class foe a humanoid, a monster by its career; an
/// atronach, the horse and a player none.
pub fn foe_group(target: Option<&Foe>) -> Option<&'static str> {
    let t = target.filter(|t| !t.is_player)?;
    if t.human {
        return Some("humanoid");
    }
    let g = enemy_entity_group(t.career_index);
    if g == ENEMY_GROUP_UNDEAD {
        Some("undead")
    } else if g == ENEMY_GROUP_DAEDRA {
        Some("daedra")
    } else if g == ENEMY_GROUP_HUMANOID {
        Some("humanoid")
    } else if g == ENEMY_GROUP_ANIMALS {
        Some("animal")
    } else {
        None
    }
}

fn element_flag(element: Option<&str>) -> i32 {
    match element {
        Some("fire") => 8,
        Some("frost") => 16,
        Some("shock") => 32,
        Some("poison") => 4,
        Some("magic") => 2,
        _ => 0,
    }
}

/// `elementShare(target, element)`: none for an immune foe, half for a resistant one, else whole. An element with no
/// flag reads as resisted, as the JS's bit test does.
pub fn element_share(target: Option<&Foe>, element: Option<&str>) -> f64 {
    let c = target.map(|t| t.career).unwrap_or_default();
    match career_tolerance(&c, element_flag(element)) {
        "Immune" => 0.0,
        "Resistant" => 0.5,
        _ => 1.0,
    }
}

/// `wornPowers(entity)`: every power the wearer's pieces carry, one entry an id - none for anyone but the player, with
/// the switch off, or in a duel.
pub fn worn_powers(ctx: &Ctx, me: &Me) -> Vec<WornPower> {
    if !me.own || !ctx.ladder.on || ctx.dueling {
        return Vec::new();
    }
    let mut out: Vec<WornPower> = Vec::new();
    for i in worn_pieces(me) {
        for id in power_ids(&me.worn[i]) {
            if out.iter().any(|p| p.id == id) {
                continue;
            }
            if let Some(power) = ctx.ladder.power_of(&id).filter(|p| !p.is_null()) {
                out.push(WornPower { id, power, piece: i });
            }
        }
    }
    out
}

/// `powerKind(entity, kind)`: the first worn power of a kind.
pub fn power_kind(ctx: &Ctx, me: &Me, kind: &str) -> Option<WornPower> {
    worn_powers(ctx, me).into_iter().find(|p| p.kind() == kind)
}

fn is_weapon(it: &Item) -> bool {
    it.group() == Some("Weapons")
}

/// `blowPowers(entity, weapon)`: armour's and jewellery's powers always; a weapon's when it struck, or when the weapon
/// that struck carries the same power. A served record's blow rides none that keeps memory here.
fn blow_powers(ctx: &Ctx, me: &Me, held: Option<Held>) -> Vec<WornPower> {
    let held_ids = held.map(|h| power_ids(h.item)).unwrap_or_default();
    worn_powers(ctx, me)
        .into_iter()
        .filter(|p| {
            (!is_weapon(&me.worn[p.piece])
                || held.is_some_and(|h| me.worn_keys.get(p.piece) == Some(&h.key))
                || held_ids.contains(&p.id))
                && (me.here() || !KEPT_HERE.contains(&p.kind()))
        })
        .collect()
}

fn ranged(ladder: &Ladder, w: Option<Held>) -> bool {
    w.is_some_and(|w| weapon_skill_used(w.item.template_index(), &ladder.rules.rri) == Some(ARCHERY))
}

fn is_gun(template: Option<f64>) -> bool {
    template.is_some_and(|t| t == THUNDERLOCK_TEMPLATE as f64 || t == PISTOLET_TEMPLATE as f64)
}

fn share_of(f: Option<&Foe>) -> f64 {
    f.and_then(|f| f.share).unwrap_or(1.0)
}

fn flat2(a: [f64; 3], b: [f64; 3]) -> f64 {
    jsmath::hypot2(a[0] - b[0], a[2] - b[2])
}

/// `near(door, feet, metres, except)`: the live foes the wearer's harm may reach near `feet` - never an ally, a foe at
/// peace, one a storey away or one behind a wall.
pub fn near<'d>(door: &'d Door, feet: [f64; 3], metres: f64, except: Option<Key>) -> Vec<&'d DoorFoe> {
    door.foes
        .iter()
        .filter(|f| {
            let Some(at) = f.feet else { return false };
            Some(f.foe.key) != except
                && !f.dead
                && !(f.foe.team_ally || f.hostile == Some(false))
                && (at[1] - feet[1]).abs() <= REACH_RISE_M
                && flat2(at, feet) <= metres
                && door.clear.is_none_or(|c| c(feet, at))
        })
        .collect()
}

fn record_of<'d>(door: Option<&'d Door>, key: Key) -> Option<&'d DoorFoe> {
    door?.foes.iter().find(|f| f.foe.key == key)
}

/// `paidBack(f, n)`: a blow paid back never takes a foe's last point.
pub fn paid_back(f: &DoorFoe, n: f64) -> f64 {
    if !(n > 0.0) {
        return 0.0;
    }
    if !f.health.is_finite() {
        return n;
    }
    js::max(0.0, js::min(n, f.health.ceil() - 1.0))
}

/// `neverCounts(e)`: a kill that never pays - the city watch, and the player's own ally.
fn never_counts(e: &Foe) -> bool {
    e.mobile_type == KNIGHT_CITY_WATCH || e.team_ally || e.mobile_team_ally
}

/// `hasteBundle(p)`: Courier's Haste, Fortify Speed for its rounds and one more, a flat magnitude.
pub fn haste_bundle(p: &Value) -> Value {
    let speed = p.get("speed").cloned().unwrap_or(Value::Null);
    json!({
        "name": "Courier's Haste",
        "rangeType": 0,
        "element": 4,
        "effects": [{
            "type": 9,
            "subType": 6,
            "durationBase": js::number(js::max(1.0, f64::from(js::to_int32(num(p, "rounds")))) + 1.0),
            "durationMod": 0,
            "durationPerLevel": 1,
            "chanceBase": 1,
            "chanceMod": 1,
            "chancePerLevel": 1,
            "magnitudeBaseLow": speed,
            "magnitudeBaseHigh": speed,
            "magnitudeLevelBase": 0,
            "magnitudeLevelHigh": 0,
            "magnitudePerLevel": 1,
        }],
    })
}

/// `spellOfSchool(spell, school)`: every effect the spell carries is that school's.
pub fn spell_of_school(effects: Option<&[SpellEffect]>, school: f64) -> bool {
    let fx: Vec<&SpellEffect> = effects.unwrap_or(&[]).iter().filter(|e| e.kind > -1.0).collect();
    !fx.is_empty() && fx.iter().all(|e| effect_school(e) as f64 == school)
}

/// `lootCastCost(entity, sp, spell)`: the focus worn off the spell's magicka, and the Direnni Staff's, the Archmage's
/// Loop's and Stendarr's Mercy's cuts, all under [`SPELL_CUT_MOST`].
pub fn cast_cost(ctx: &Ctx, me: &Me, sp: f64, spell: Option<&[SpellEffect]>) -> f64 {
    if !me.own {
        return sp;
    }
    let mut pct = js::min(FOCUS_CAP, worn_sum(ctx.ladder, me, "focus"));
    for p in worn_powers(ctx, me) {
        match p.kind() {
            "conduit" => pct += p.n("less"),
            "mastery" => {
                pct += if me.magicka.is_finite() && me.max_magicka > 0.0 && me.magicka < me.max_magicka / 2.0 {
                    p.n("low")
                } else {
                    p.n("less")
                }
            }
            "school" if spell_of_school(spell, p.n("school")) => pct += p.n("less"),
            _ => {}
        }
    }
    pct = js::min(SPELL_CUT_MOST, pct);
    if pct > 0.0 {
        (sp * (100.0 - pct)) / 100.0
    } else {
        sp
    }
}

/// `lootSpellPower(entity, target)`: the potency worn, and Arcane Surge above its line, under [`SPELL_POWER_MOST`].
pub fn spell_power(ctx: &Ctx, me: &Me, target: Option<&Foe>) -> f64 {
    if !me.own || target.is_none_or(|t| t.is_player) {
        return 0.0;
    }
    let mut pct = js::min(POTENCY_CAP, worn_sum(ctx.ladder, me, "potency"));
    if let Some(s) = power_kind(ctx, me, "surge") {
        if me.max_magicka > 0.0 && me.magicka.is_finite() && me.magicka > (me.max_magicka * s.n("above")) / 100.0 {
            pct += s.n("pct");
        }
    }
    js::min(SPELL_POWER_MOST, pct)
}

/// `lootSpellPierce(entity, target)`: Magnus's Gaze's points off a foe's saving throw.
pub fn spell_pierce(ctx: &Ctx, me: &Me, target: Option<&Foe>) -> f64 {
    if !me.own || target.is_none_or(|t| t.is_player) {
        return 0.0;
    }
    power_kind(ctx, me, "pierce").map_or(0.0, |p| p.power.get("points").and_then(Value::as_f64).unwrap_or(0.0))
}

/// `lootCastSpeed(entity)`: the cast-speed lines worn, under [`CAST_SPEED_CAP`].
pub fn cast_speed(ctx: &Ctx, me: &Me) -> f64 {
    if !me.own {
        return 0.0;
    }
    js::min(CAST_SPEED_CAP, worn_sum(ctx.ladder, me, "castSpeed"))
}

/// `lootFind()`: Fortune's Favour's multiplier on the Legendary threshold, 1 without it.
pub fn find(ctx: &Ctx, me: &Me) -> f64 {
    power_kind(ctx, me, "fortune").map_or(1.0, |p| p.power.get("mult").and_then(Value::as_f64).unwrap_or(1.0))
}

fn add_to(m: &mut Value, k: &str, x: f64) {
    let was = m.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    m[k] = js::number(was + x);
}

/// `wardrobeFold(entity)`: the road's and the court's powers folded onto the wearer's mods (`newMods()` shape).
pub fn wardrobe_fold(ctx: &Ctx, me: &Me) -> Value {
    let mut mods = new_mods();
    for p in worn_powers(ctx, me) {
        match p.kind() {
            "climate" => {
                add_to(&mut mods, "heatDegrees", num_or0(&p.power, "heat"));
                add_to(&mut mods, "coldDegrees", num_or0(&p.power, "cold"));
            }
            "longroad" => {
                add_to(&mut mods, "fatigueLess", num_or0(&p.power, "fatigue"));
                add_to(&mut mods, "fallLess", num_or0(&p.power, "fall"));
            }
            "bearing" => {
                let more = num_or0(&p.power, "standing");
                if let Some(s) = mods.get_mut("standing").and_then(Value::as_array_mut) {
                    for g in s.iter_mut() {
                        *g = js::number(g.as_f64().unwrap_or(0.0) + more);
                    }
                }
            }
            "hood" if dfo_travel::felt::hood_up(&me.worn[p.piece]) => {
                let skill = p.power.get("skill").map_or_else(|| "undefined".into(), js::value_to_string);
                let more = num_or0(&p.power, "more");
                if let Some(s) = mods.get_mut("skills").and_then(Value::as_object_mut) {
                    let was = s.get(&skill).and_then(Value::as_f64).unwrap_or(0.0);
                    s.insert(skill, js::number(was + more));
                }
            }
            _ => {}
        }
    }
    mods
}

/// `lootTributeTold(ch)`: the line for a Tribute the home paid on a kill (`g`: `tributeOfChange(ch)`).
pub fn tribute_told(g: f64) -> Option<Out> {
    (g > 0.0).then(|| Out::Say(format!("Tribute: {} gold.", js::number_to_string(g))))
}

impl PowersState {
    fn flow_stacks(&self, now: f64) -> f64 {
        if now < self.flow_until {
            self.flow
        } else {
            0.0
        }
    }
    fn bedrock_stacks(&self, now: f64) -> f64 {
        if now < self.bedrock_until {
            self.bedrock
        } else {
            0.0
        }
    }
    fn undertow_stacks(&self, foe: Key, now: f64) -> f64 {
        self.undertow.get(&foe).filter(|u| now < u.until).map_or(0.0, |u| u.n)
    }
    fn hexed(&self, foe: Key, now: f64) -> bool {
        now < self.hexed.get(&foe).copied().unwrap_or(0.0)
    }
    fn toll_due(&self, weapon: Option<Held>, p: &WornPower) -> bool {
        weapon.is_some_and(|w| self.tolls.get(&w.key).copied().unwrap_or(0.0) == p.n("every") - 1.0)
    }

    /// `shareOf(key, damage, pct, keep)`: a per-cent share of a blow, the fraction carried on its key.
    fn share_of(&mut self, key: Key, damage: f64, pct: f64, keep: bool) -> f64 {
        let exact = (damage * pct) / 100.0 + self.carry.get(&key).copied().unwrap_or(0.0);
        let more = (exact + 1e-9).floor();
        if keep {
            self.carry.insert(key, js::max(0.0, exact - more));
        }
        more
    }

    /// `lootBlow(weapon, damage, attacker, target, info)`: the slayer's per cents of its kind and the elemental's flat
    /// sear of the weapon in hand, the Broadside's answer, and every power that rides the blow - the per cents under
    /// the loot's room in the blow's product.
    #[allow(clippy::too_many_arguments)]
    pub fn blow(
        &mut self,
        ctx: &Ctx,
        ceiling: &mut Ceiling,
        weapon: Option<Held>,
        damage: f64,
        me: &Me,
        target: Option<&Foe>,
        info: &BlowInfo,
    ) -> f64 {
        let Some(t) = target.filter(|t| me.own && !t.is_player && !t.warded) else { return damage };
        if !(damage > 0.0) {
            return damage;
        }
        let group = foe_group(target);
        let (mut pct, mut flat) = (0.0, 0.0);
        let held = weapon.or(info.wraps);
        let item = held.map(|h| h.item);
        for a in lines_of(ctx.ladder, item, "slayer") {
            if group.is_some() && a.get("param").and_then(Value::as_str) == group {
                pct += num(&a, "value");
            }
        }
        for a in lines_of(ctx.ladder, item, "elemental") {
            flat += (num(&a, "value") * element_share(target, a.get("param").and_then(Value::as_str))).floor();
        }
        let now = ctx.now;
        let mark = if me.here() { self.broadside.get(&t.key).copied() } else { None };
        if let Some(m) = mark {
            if now < m.until && held.map(|h| h.key) != Some(m.by) {
                pct += m.pct;
                if !info.estimate {
                    self.broadside.remove(&t.key);
                }
            }
        }
        for p in blow_powers(ctx, me, held) {
            match p.kind() {
                "bane" => {
                    let foes = p.power.get("foes").and_then(Value::as_array);
                    if !t.human && foes.is_some_and(|f| f.iter().any(|x| x.as_f64() == Some(t.career_index))) {
                        pct += p.n("pct");
                    }
                }
                "unaware" if info.unaware => pct += p.n("pct"),
                "sanctified" if group.is_some() && p.group() == group => pct += p.n("pct"),
                "flow" => pct += p.n("pct") * self.flow_stacks(now),
                "venom" => {
                    let twice = if share_of(target) < 0.5 { 2.0 } else { 1.0 };
                    flat += (p.n("flat") * twice * element_share(target, Some("poison"))).floor();
                }
                "moon" if ctx.night => {
                    pct += p.n("pct") + if group == Some("animal") { p.n("beast") } else { 0.0 };
                }
                "rage" if me.share() < p.n("below") / 100.0 => pct += p.n("pct"),
                "execute" if share_of(target) < p.n("below") / 100.0 => pct += p.n("pct"),
                "firstblood" if !self.struck.contains(&t.key) => pct += p.n("pct"),
                "toll" if self.toll_due(held, &p) => pct += p.n("pct"),
                "undertow" => pct += p.n("pct") * self.undertow_stacks(t.key, now),
                _ => {}
            }
        }
        if pct > 0.0 {
            pct = ceiling.blow_room(pct, Some("loot"));
        }
        let mut out = damage;
        if pct > 0.0 {
            out += self.share_of(held.map_or(me.key, |h| h.key), damage, pct, !info.estimate);
        }
        out + flat
    }

    /// `lootStrike(attacker, target, damage, weapon, info)`: the wearer's blow landed - the leech heals, the powers a
    /// landed blow charges move, the follow-ups land, and First Blood is spent on the foe.
    #[allow(clippy::too_many_arguments)]
    pub fn strike(
        &mut self,
        ctx: &Ctx,
        me: &mut Me,
        target: Option<&Foe>,
        damage: f64,
        weapon: Option<Held>,
        info: &BlowInfo,
        rolls: &mut dyn FnMut() -> f64,
        out: &mut Vec<Out>,
    ) {
        let Some(t) = target.filter(|t| me.here() && !t.is_player && !t.warded) else { return };
        if !(damage > 0.0) {
            return;
        }
        let held = weapon.or(info.wraps);
        let lines = lines_of(ctx.ladder, held.map(|h| h.item), "leech");
        let pct = js::min(LEECH_CAP, lines.iter().fold(0.0, |n, a| n + num(a, "value")));
        if pct > 0.0 {
            self.heal.heal(me, (damage * pct) / 100.0);
        }
        let now = ctx.now;
        let whole = info.blow != Some(false);
        for p in blow_powers(ctx, me, held) {
            match p.kind() {
                "conduit" if whole => self.heal.mana(me, p.n("mana")),
                "flow" if whole => {
                    self.flow = js::min(p.n("max"), self.flow_stacks(now) + 1.0);
                    self.flow_until = now + p.n("seconds");
                }
                "toll" => {
                    if let Some(h) = held {
                        let n = self.tolls.get(&h.key).copied().unwrap_or(0.0);
                        self.tolls.insert(h.key, (n + 1.0) % p.n("every"));
                        self.last_toll = Some(LastToll { foe: t.key, at: now, template: h.item.template_index() });
                    }
                }
                "undertow" if held.is_some() && whole => {
                    let n = js::min(p.n("max"), self.undertow_stacks(t.key, now) + 1.0);
                    self.undertow.insert(t.key, Undertow { n, until: now + p.n("seconds"), at: now });
                }
                "broadside" => {
                    if let Some(h) = held.filter(|_| ranged(ctx.ladder, held)) {
                        let mark = Broadside { by: h.key, pct: p.n("pct"), until: now + p.n("seconds") };
                        self.broadside.insert(t.key, mark);
                    }
                }
                _ => {}
            }
        }
        self.follow_ups(ctx, me, target, damage, weapon, info, rolls, out);
        self.struck.insert(t.key);
    }

    /// `lootFollowUps(attacker, target, damage, weapon, info)`: the powers whose share of a landed blow lands again -
    /// Many Endings, Open Hand, Chain Lightning, Earthshaker, Dragonfire and Hammerfall. They keep no memory, so a game
    /// server may roll them on its own blow from the seat's record.
    #[allow(clippy::too_many_arguments)]
    pub fn follow_ups(
        &self,
        ctx: &Ctx,
        me: &Me,
        target: Option<&Foe>,
        damage: f64,
        weapon: Option<Held>,
        info: &BlowInfo,
        rolls: &mut dyn FnMut() -> f64,
        out: &mut Vec<Out>,
    ) {
        let Some(t) = target.filter(|t| me.own && !t.is_player && !t.warded) else { return };
        if !(damage > 0.0) {
            return;
        }
        let held = weapon.or(info.wraps);
        let door = ctx.door;
        for p in blow_powers(ctx, me, held) {
            let name = p.power.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let part = (damage * p.n("share")) / 100.0;
            match p.kind() {
                "chain" if ranged(ctx.ladder, held) => arc(door, t.key, part, p.n("metres"), &name, out),
                "quake" if held.is_some() && !ranged(ctx.ladder, held) => {
                    reach_all(door, t.key, part, p.n("metres"), &name, None, out)
                }
                "echo" => {
                    if rolls() * 100.0 < p.n("chance") {
                        again(door, t.key, damage, &name, out);
                    }
                }
                "fists" if weapon.is_none() => again(door, t.key, part, &name, out),
                "dragonfire" if held.is_some() && p.group().is_some() && foe_group(target) == p.group() => {
                    if part > 0.0 {
                        again(door, t.key, part, &name, out);
                        reach_all(door, t.key, part, p.n("metres"), &name, p.group(), out);
                    }
                }
                "hammerfall" if ranged(ctx.ladder, held) => ring(door, t.key, part, p.n("metres"), &name, out),
                _ => {}
            }
        }
    }

    /// `lootLanded(entity, attacker, took, served)`: a foe's blow took the wearer's health - Dawnward's charge,
    /// Bedrock's stack and the Hex on the foe; then the thorns, unless a game server rolled the blow (it pays them).
    pub fn landed(&mut self, ctx: &Ctx, me: &Me, attacker: Option<&Foe>, took: f64, served: bool, out: &mut Vec<Out>) {
        let Some(a) = attacker.filter(|a| me.here() && !a.is_player) else { return };
        if !(took > 0.0) {
            return;
        }
        let now = ctx.now;
        for p in worn_powers(ctx, me) {
            match p.kind() {
                "dawnward" => self.charges = js::min(p.n("charges"), self.charges + 1.0),
                "bedrock" => {
                    self.bedrock = js::min(p.n("max"), self.bedrock_stacks(now) + 1.0);
                    self.bedrock_until = now + p.n("seconds");
                }
                "hex" => {
                    self.hexed.insert(a.key, now + p.n("seconds"));
                }
                _ => {}
            }
        }
        if !served {
            thorns(ctx, me, attacker, out);
        }
    }

    /// `lootDamageMod(entity, dmg)`: a foe's blow (`blow`: its attacker) turned aside whole by Dawnward's charges or the
    /// Raven's evasion, then lessened by the Hex, Bedrock and Bulwark; any hurt lessened by the Last Stand, then no more
    /// than Unyielding's share of health. `rolls` is the door's roll for `lootPowers` (the server's, else the page's).
    #[allow(clippy::too_many_arguments)]
    pub fn damage_mod(
        &mut self,
        ctx: &Ctx,
        ceiling: &mut Ceiling,
        me: &Me,
        dmg: f64,
        blow: Option<Key>,
        rolls: &mut dyn FnMut() -> f64,
        out: &mut Vec<Out>,
    ) -> f64 {
        if !me.here() || !(dmg > 0.0) {
            return dmg;
        }
        let powers = worn_powers(ctx, me);
        if powers.is_empty() {
            return dmg;
        }
        let now = ctx.now;
        let kind = |k: &str| powers.iter().find(|p| p.kind() == k);
        if blow.is_some() {
            if let Some(dawn) = kind("dawnward") {
                if self.charges >= dawn.n("charges") {
                    self.charges = 0.0;
                    out.push(Out::Say("Dawnward turns the blow aside.".into()));
                    return 0.0;
                }
            }
            if let Some(raven) = kind("evade") {
                if rolls() * 100.0 < raven.n("chance") {
                    out.push(Out::Say("You evade the blow.".into()));
                    return 0.0;
                }
            }
        }
        let mut d = dmg;
        if let (Some(hex), Some(by)) = (kind("hex"), blow) {
            if self.hexed(by, now) {
                d *= 1.0 - ceiling.guard_room(hex.n("less"), Some("loot")) / 100.0;
            }
        }
        if let (Some(bed), Some(_)) = (kind("bedrock"), blow) {
            d *= 1.0 - ceiling.guard_room(bed.n("less") * self.bedrock_stacks(now), Some("loot")) / 100.0;
        }
        if let (Some(wall), Some(_)) = (kind("bulwark"), blow) {
            d = js::max(1.0, d - wall.n("less"));
        }
        if let Some(last) = kind("laststand") {
            if me.share() < last.n("below") / 100.0 {
                d *= 1.0 - ceiling.guard_room(last.n("less"), Some("loot")) / 100.0;
            }
        }
        if let Some(titan) = kind("unyielding") {
            if me.max_health > 0.0 {
                d = js::min(d, js::max(1.0, ((me.max_health * titan.n("most")) / 100.0).ceil()));
            }
        }
        js::max(if dmg > 0.0 && d > 0.0 { 1.0 } else { 0.0 }, round(d))
    }

    fn spire_hold(&mut self, ctx: &Ctx, k: &str) {
        let at = self.spire_held.iter().position(|(s, _)| s == k);
        match (at, ctx.spire_room) {
            (Some(i), Some(room)) => self.spire_held[i].1 = room.to_string(),
            (None, Some(room)) => self.spire_held.push((k.to_string(), room.to_string())),
            (Some(i), None) => {
                self.spire_held.remove(i);
            }
            (None, None) => {}
        }
    }

    /// `lootSpireHeld(k)`: the save was spent in the breach the player still stands in.
    pub fn spire_held(&self, ctx: &Ctx, k: &str) -> bool {
        self.spire_held.iter().any(|(s, room)| s == k && Some(room.as_str()) == ctx.spire_room)
    }

    /// `lootRedoubtTaken()`: both death saves recover at once.
    pub fn redoubt_taken(&mut self) {
        self.grace_ready = 0.0;
        self.vigil_ready = 0.0;
        self.spire_held.clear();
    }

    fn recover(&mut self, k: &str) {
        if !self.recovering.iter().any(|r| r == k) {
            self.recovering.push(k.to_string());
        }
    }

    /// `lootDeathSave(entity)`: Divine Grace leaves the wearer standing and heals once the hurt is told; then it
    /// recovers (in a breach, at its next Redoubt).
    pub fn death_save(&mut self, ctx: &Ctx, me: &Me, out: &mut Vec<Out>) -> bool {
        let Some(p) = power_kind(ctx, me, "grace") else { return false };
        let now = ctx.now;
        if now < self.grace_ready || self.spire_held(ctx, "grace") {
            return false;
        }
        self.grace_ready = now + p.n("recover");
        self.grace_heal = p.n("heal");
        self.recover("grace");
        self.spire_hold(ctx, "grace");
        out.push(Out::Say("Divine Grace! The Nine will not let you fall.".into()));
        true
    }

    /// `lootHurt(entity, { before, after, saved })`: Divine Grace's heal after the door left the wearer at 1; the
    /// Ghost-King's Vigil when a hurt takes the wearer under its line (never a death a save turned aside).
    pub fn hurt(&mut self, ctx: &Ctx, me: &mut Me, before: f64, after: f64, saved: bool, out: &mut Vec<Out>) {
        if !me.here() {
            return;
        }
        let max = me.max_health;
        if self.grace_heal > 0.0 {
            let h = (max * self.grace_heal) / 100.0;
            self.heal.heal(me, h);
            self.grace_heal = 0.0;
        }
        let Some(v) = power_kind(ctx, me, "vigil") else { return };
        if !(max > 0.0) || !(after > 0.0) || saved {
            return;
        }
        let line = (max * v.n("below")) / 100.0;
        if !(before >= line && after < line) {
            return;
        }
        let now = ctx.now;
        if now < self.vigil_ready || self.spire_held(ctx, "vigil") {
            return;
        }
        self.vigil_ready = now + v.n("recover");
        self.recover("vigil");
        self.spire_hold(ctx, "vigil");
        let h = (max * v.n("heal")) / 100.0;
        self.heal.heal(me, h);
        out.push(Out::Say("The Ghost-King's Vigil. You are not alone on the field.".into()));
    }

    /// `lootKill(foe)`: the wearer's kill - the wellspring's magicka; Sanctified's, Orc Rage's and the Undertow's heal,
    /// Soul Siphon's magicka, Tribute's gold, the Hour Tolls' refunded shot and Courier's Haste.
    pub fn kill(&mut self, ctx: &Ctx, me: &mut Me, foe: Option<&Foe>, out: &mut Vec<Out>) {
        let Some(f) = foe.filter(|f| !never_counts(f)) else { return };
        let well = if me.own { js::min(WELLSPRING_CAP, worn_sum(ctx.ladder, me, "wellspring")) } else { 0.0 };
        if well > 0.0 && me.max_magicka > 0.0 {
            let m = (me.max_magicka * well) / 100.0;
            self.heal.mana(me, m);
        }
        let now = ctx.now;
        for p in worn_powers(ctx, me) {
            match p.kind() {
                "sanctified" if p.group().is_some() && foe_group(foe) == p.group() => {
                    let h = (me.max_health * p.n("heal")) / 100.0;
                    self.heal.heal(me, h);
                }
                "rage" => {
                    let h = (me.max_health * p.n("heal")) / 100.0;
                    self.heal.heal(me, h);
                }
                "siphon" => {
                    let m = (me.max_magicka * p.n("pct")) / 100.0;
                    self.heal.mana(me, m);
                }
                "tribute" if !ctx.tribute_served => {
                    let g = p.n("gold") * js::max(1.0, f64::from(js::to_int32(f.level)));
                    out.push(Out::Gold(g));
                    out.push(Out::Say(format!("Tribute: {} gold.", js::number_to_string(g))));
                }
                "toll" => {
                    let refund = js::truthy(p.power.get("refund"));
                    let last = self.last_toll.filter(|l| refund && l.foe == f.key && now - l.at <= TOLL_REFUND_S);
                    if let Some(l) = last.filter(|_| me.has_items) {
                        out.push(Out::Give(if is_gun(l.template) { Refund::Pellet } else { Refund::Arrow }));
                        self.last_toll = None;
                    }
                }
                "undertow" => {
                    if self.undertow.get(&f.key).is_some_and(|u| now - u.at <= TOLL_REFUND_S) {
                        let h = (me.max_health * p.n("heal")) / 100.0;
                        self.heal.heal(me, h);
                        self.undertow.remove(&f.key);
                    }
                }
                "haste" if now >= self.haste_ready && ctx.door.is_some_and(|d| d.cast_on_player) => {
                    self.haste_ready = now + p.n("recover");
                    self.recover("haste");
                    out.push(Out::Cast(haste_bundle(&p.power)));
                }
                _ => {}
            }
        }
    }

    /// `lootAbsorbChance(target)`: Hagraven's Pact's chance (%) a Destruction spell that strikes the wearer is absorbed.
    pub fn absorb_chance(&self, ctx: &Ctx, me: &Me) -> f64 {
        if !me.here() {
            return 0.0;
        }
        power_kind(ctx, me, "absorb").map_or(0.0, |p| p.power.get("chance").and_then(Value::as_f64).unwrap_or(0.0))
    }

    /// `lootRound(entity)`: the magic round - Hist-Sap's regeneration (through `regen_share`, `courtRules.js
    /// regenShare(n, 'hist', me)`), the Wellspring of Artaeum's magicka, and "ready again" for a recovery run out.
    pub fn round(&mut self, ctx: &Ctx, me: &mut Me, regen_share: &mut dyn FnMut(f64) -> f64, out: &mut Vec<Out>) {
        if !me.here() {
            return;
        }
        if let Some(hist) = power_kind(ctx, me, "regen") {
            if me.max_health > 0.0 && me.health > 0.0 && me.health < me.max_health {
                let pct = if me.share() < 0.5 { hist.n("low") } else { hist.n("pct") };
                let held = regen_share((me.max_health * pct) / 100.0);
                if held > 0.0 {
                    self.heal.heal(me, held);
                }
            }
        }
        if let Some(well) = power_kind(ctx, me, "attune") {
            if me.max_magicka > 0.0
                && me.health > 0.0
                && me.magicka.is_finite()
                && me.magicka < me.max_magicka
                && !me.no_regen
            {
                let pct = if me.magicka < me.max_magicka / 2.0 { well.n("low") } else { well.n("pct") };
                let m = (me.max_magicka * pct) / 100.0;
                self.heal.mana(me, m);
            }
        }
        if self.recovering.is_empty() {
            return;
        }
        let now = ctx.now;
        for k in self.recovering.clone() {
            let (at, line) = match k.as_str() {
                "vigil" => (self.vigil_ready, Some("The Ghost-King's Vigil is ready again.")),
                "grace" => (self.grace_ready, Some("Divine Grace is ready again.")),
                _ => (self.haste_ready, None),
            };
            if now < at || self.spire_held(ctx, &k) {
                continue;
            }
            self.recovering.retain(|r| *r != k);
            if let Some(line) = line.filter(|_| power_kind(ctx, me, &k).is_some()) {
                out.push(Out::Say(line.into()));
            }
        }
    }

    /// `lootHudChips(entity, now)`: the HUD's chips - Flow's and Bedrock's stacks and seconds, Dawnward's charges, a
    /// recovery running - each `{ key, set: 'legendary', name, text, state }`.
    pub fn hud_chips(&self, ctx: &Ctx, me: &Me, now: f64) -> Vec<Value> {
        let powers = worn_powers(ctx, me);
        if powers.is_empty() {
            return Vec::new();
        }
        let has = |k: &str| powers.iter().any(|p| p.kind() == k);
        let left = |t: f64| js::max(0.0, (t - now).ceil());
        let time = |n: f64| {
            if n >= 60.0 {
                let s = js::number_to_string(n % 60.0);
                let pad = if s.len() < 2 { "0" } else { "" };
                format!("{}:{pad}{s}", js::number_to_string((n / 60.0).floor()))
            } else {
                format!("{}s", js::number_to_string(n))
            }
        };
        let truthy = |n: f64| n != 0.0 && !n.is_nan();
        let wait = |k: &str, at: f64| {
            if self.spire_held(ctx, k) {
                "Redoubt".to_string()
            } else if truthy(left(at)) {
                time(left(at))
            } else {
                String::new()
            }
        };
        let chip = |key: &str, name: String, text: String, state: &str| json!({ "key": key, "set": "legendary", "name": name, "text": text, "state": state });
        let mut out = Vec::new();
        let flow = self.flow_stacks(now);
        if has("flow") && truthy(flow) {
            out.push(chip(
                "flow",
                format!("Flow {}", js::number_to_string(flow)),
                time(left(self.flow_until)),
                "active",
            ));
        }
        let bed = self.bedrock_stacks(now);
        if has("bedrock") && truthy(bed) {
            let name = format!("Bedrock {}", js::number_to_string(bed));
            out.push(chip("bedrock", name, time(left(self.bedrock_until)), "active"));
        }
        if has("dawnward") && truthy(self.charges) {
            let most = power_kind(ctx, me, "dawnward").and_then(|p| p.power.get("charges").cloned());
            let most = most.map_or_else(|| "undefined".into(), |v| js::value_to_string(&v));
            let text = format!("{}/{most}", js::number_to_string(self.charges));
            out.push(chip("dawnward", "Dawnward".into(), text, "active"));
        }
        let v = wait("vigil", self.vigil_ready);
        if has("vigil") && !v.is_empty() {
            out.push(chip("vigil", "Vigil".into(), v, "recovering"));
        }
        let g = wait("grace", self.grace_ready);
        if has("grace") && !g.is_empty() {
            out.push(chip("grace", "Divine Grace".into(), g, "recovering"));
        }
        if has("haste") && truthy(left(self.haste_ready)) {
            out.push(chip("haste", "Haste".into(), time(left(self.haste_ready)), "recovering"));
        }
        out
    }
}

/// `lootThorns(entity, attacker)`: the thorns worn, summed under the cap, back to the foe whose blow took the wearer's
/// health - through the door, never its last point. Rolled where the foe's blow was rolled.
pub fn thorns(ctx: &Ctx, me: &Me, attacker: Option<&Foe>, out: &mut Vec<Out>) {
    let Some(a) = attacker.filter(|a| me.own && !a.is_player) else { return };
    let n = js::min(THORNS_CAP, worn_sum(ctx.ladder, me, "thorns"));
    if n <= 0.0 {
        return;
    }
    let back = record_of(ctx.door, a.key).filter(|f| !f.dead).map_or(0.0, |f| paid_back(f, n));
    if back > 0.0 {
        out.push(Out::Hurt { foe: a.key, n: back, word: None });
    }
}

/// `again(target, damage, word)`: the struck foe takes the blow again through its record, or owed to its host's claim.
fn again(door: Option<&Door>, target: Key, damage: f64, word: &str, out: &mut Vec<Out>) {
    let f = record_of(door, target);
    let n = js::max(1.0, round(damage));
    if !f.is_some_and(|f| f.dead) {
        out.push(Out::Shown { n, word: word.into(), on: Some(target) });
    }
    match f {
        Some(f) if !f.dead => out.push(Out::Hurt { foe: target, n, word: Some(word.into()) }),
        Some(_) => {}
        None => out.push(Out::Owe { foe: target, n }),
    }
}

fn reach_on(f: &DoorFoe, n: f64, word: &str, out: &mut Vec<Out>) {
    out.push(Out::Shown { n, word: word.into(), on: None });
    out.push(Out::Hurt { foe: f.foe.key, n, word: Some(word.into()) });
}

fn struck_feet(door: Option<&Door>, target: Key) -> Option<[f64; 3]> {
    record_of(door, target).and_then(|s| s.feet)
}

/// Chain Lightning: the nearest other foe within `metres` takes `amount` as shock.
fn arc(door: Option<&Door>, target: Key, amount: f64, metres: f64, word: &str, out: &mut Vec<Out>) {
    let (Some(d), Some(feet)) = (door, struck_feet(door, target)) else { return };
    if !(amount > 0.0) {
        return;
    }
    let mut best: Option<&DoorFoe> = None;
    let mut best_d = metres;
    for f in near(d, feet, metres, Some(target)) {
        let dd = f.feet.map_or(f64::NAN, |at| flat2(at, feet));
        if dd <= best_d {
            best = Some(f);
            best_d = dd;
        }
    }
    if let Some(b) = best {
        let n = (amount * element_share(Some(&b.foe), Some("shock"))).floor();
        if n > 0.0 {
            reach_on(b, n, word, out);
        }
    }
}

/// Earthshaker (and Dragonfire's burst, `group` set): every other foe within `metres` takes `amount`.
fn reach_all(
    door: Option<&Door>,
    target: Key,
    amount: f64,
    metres: f64,
    word: &str,
    group: Option<&str>,
    out: &mut Vec<Out>,
) {
    let (Some(d), Some(feet)) = (door, struck_feet(door, target)) else { return };
    if !(amount > 0.0) {
        return;
    }
    for f in near(d, feet, metres, Some(target)) {
        if group.is_none() || foe_group(Some(&f.foe)) == group {
            reach_on(f, js::max(1.0, round(amount)), word, out);
        }
    }
}

/// Hammerfall: every other foe within `metres` takes `amount` as shock.
fn ring(door: Option<&Door>, target: Key, amount: f64, metres: f64, word: &str, out: &mut Vec<Out>) {
    let (Some(d), Some(feet)) = (door, struck_feet(door, target)) else { return };
    if !(amount > 0.0) {
        return;
    }
    for f in near(d, feet, metres, Some(target)) {
        let n = (amount * element_share(Some(&f.foe), Some("shock"))).floor();
        if n > 0.0 {
            reach_on(f, n, word, out);
        }
    }
}
