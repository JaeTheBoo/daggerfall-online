//! The laws of a blow and a spell between players: `src/combat/duelCombat.js`, `src/combat/siegeCombat.js`, `src/combat/pvpTriangle.js`,
//! `src/combat/pvpSpellCrit.js`, `src/combat/pvpBuffs.js`, `src/combat/pvpArmourCasting.js`, `src/combat/pvpGuard.js`, `src/combat/pvpEvade.js`, `src/combat/pvpDeclare.js` and
//! `src/combat/pvpPotions.js`'s clock. The referee on the relay clips every number the page sends; the page still rolls the blow
//! (CLIENT-DECIDES in the crate's README).
//!
//! Full paths of the JS this module ports: `src/combat/pvpBuffs.js`, `src/combat/pvpDeclare.js`,
//! `src/combat/pvpTriangle.js`.

use super::pcaao::{pcaao_part_kept, BlowKind, Modules};
use super::rules::js_round;
use super::stock::weapon_material_modifier;
use super::{clamp_js, ArmorPiece};

/// `PVP_TRIANGLE`: from level `late` the arrows and spells take their late numbers.
pub const PVP_TRIANGLE_LATE: f64 = 40.0;
pub const PVP_ARROW: f64 = 1.28;
pub const PVP_ARROW_LATE: f64 = 1.67;
pub const PVP_SPELL: f64 = 0.96;
pub const PVP_SPELL_LATE: f64 = 0.81;

/// JS `Number(level) || 0` for a level that is a number (NaN reads 0).
fn level_of(level: f64) -> f64 {
    if level.is_nan() {
        0.0
    } else {
        level
    }
}
/// `pvpArrowScale`.
pub fn pvp_arrow_scale(level: f64) -> f64 {
    if level_of(level) >= PVP_TRIANGLE_LATE {
        PVP_ARROW_LATE
    } else {
        PVP_ARROW
    }
}
/// `pvpSpellScale`.
pub fn pvp_spell_scale(level: f64) -> f64 {
    if level_of(level) >= PVP_TRIANGLE_LATE {
        PVP_SPELL_LATE
    } else {
        PVP_SPELL
    }
}

/// `pvpSpellCrit`: `(chance 0..1, mult)` of a caster with live Critical Strike `crit` (no number reads 0) and Luck.
pub fn pvp_spell_crit(crit: f64, luck: f64) -> (f64, f64) {
    let crit = if crit.is_nan() { 0.0 } else { crit.max(0.0) };
    let luck_term = ((luck - 50.0) / 25.0).floor();
    ((100f64.min((crit / (4.0 - luck_term)).trunc())) / 100.0, (crit / 5.0).floor() * 0.05 + 1.0)
}
/// `PVP_CAST_PER_SKILL`.
pub const PVP_CAST_PER_SKILL: f64 = 0.15;
/// `pvpCastHold`: the most one cast lands at a player before the crit, from live Destruction.
pub fn pvp_cast_hold(destruction: f64) -> f64 {
    PVP_CAST_PER_SKILL * if destruction.is_nan() { 0.0 } else { destruction.max(0.0) }
}
/// `pvpCritHarm`: `harm` after one crit roll (drawn only for a harm over 0).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN is no harm, as in the JS
pub fn pvp_crit_harm(harm: f64, crit: f64, luck: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    if !(harm > 0.0) {
        return harm;
    }
    let (chance, mult) = pvp_spell_crit(crit, luck);
    if rolls() < chance {
        harm * mult
    } else {
        harm
    }
}

/// `PVP_BUFF_ROUNDS`: one real minute of magic rounds.
pub const PVP_BUFF_ROUNDS: f64 = 12.0;
/// The harmful effect kinds a buff cap leaves whole.
pub const PVP_HARM_KINDS: [&str; 12] = [
    "continuousDamage",
    "continuousDamageFatigue",
    "continuousDamageSpellPoints",
    "damageFatigue",
    "damageHealth",
    "damageSpellPoints",
    "drainAttribute",
    "paralyze",
    "transferAttribute",
    "transferFatigue",
    "transferHealth",
    "soulTrap",
];
/// A live effect as the buff cap reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buff {
    pub kind: String,
    pub ended: bool,
    pub held_item: bool,
    pub rounds_remaining: f64,
}
/// `capPvpBuffs`: every buff past `rounds` cut to `rounds`; answers how many were cut.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN rounds are never cut, as in the JS
pub fn cap_pvp_buffs(effects: &mut [Buff], rounds: f64) -> usize {
    let mut cut = 0;
    for a in effects.iter_mut() {
        if a.ended || a.held_item || PVP_HARM_KINDS.contains(&a.kind.as_str()) || !(a.rounds_remaining > rounds) {
            continue;
        }
        a.rounds_remaining = rounds;
        cut += 1;
    }
    cut
}

/// `PVP_ARMOUR_CAST`: per cent a worn piece adds to cost and takes off the cast rate, by ArmorTypes (leather, chain,
/// plate).
pub const PVP_ARMOUR_COST: [f64; 3] = [0.0, 3.0, 6.0];
pub const PVP_ARMOUR_SLOW: [f64; 3] = [0.0, 1.5, 3.0];
/// `pvpArmourCast` over the seven armour slots' native material values (`rriNativeMaterialValue`; `None` for an empty
/// slot or a piece that is no armour): `(cost, slow)` per cent.
pub fn pvp_armour_cast(native_materials: &[Option<f64>]) -> (f64, f64) {
    let (mut cost, mut slow) = (0.0, 0.0);
    for m in native_materials.iter().flatten() {
        let kind = (super::to_i32(*m) >> 8).clamp(0, 2) as usize;
        cost += PVP_ARMOUR_COST[kind];
        slow += PVP_ARMOUR_SLOW[kind];
    }
    (cost, slow)
}
/// `pvpArmourCastCost`: a cast's cost in a fight, by its armour's `cost` per cent.
pub fn pvp_armour_cast_cost(in_fight: bool, cost_pct: f64, sp: f64) -> f64 {
    if in_fight {
        sp * (1.0 + cost_pct / 100.0)
    } else {
        sp
    }
}

/// `VIT_GUARD_MAX`, `VIT_DODGE_MAX`, `VIT_EVADE_MAX` (src/net/wire.js).
pub const VIT_GUARD_MAX: f64 = 150.0;
pub const VIT_DODGE_MAX: f64 = 1000.0;
pub const VIT_EVADE_MAX: f64 = 40.0;
/// `pvpDodging`: live Dodging, rounded, held to 0..VIT_DODGE_MAX.
pub fn pvp_dodging(dodging: f64) -> f64 {
    clamp_js(js_round(if dodging.is_nan() { 0.0 } else { dodging }), 0.0, VIT_DODGE_MAX)
}
/// `pvpGearEvade`: a worn power's evade per cent, held to 0..VIT_EVADE_MAX.
pub fn pvp_gear_evade(chance: f64) -> f64 {
    clamp_js(js_round(if chance.is_nan() { 0.0 } else { chance }), 0.0, VIT_EVADE_MAX)
}

/// `PVP_GUARD_KINDS`, in the wire's order.
pub const PVP_GUARD_KINDS: [BlowKind; 3] = [BlowKind::Edged, BlowKind::Blunt, BlowKind::Unarmed];
/// `pvpArmorKept`: the share of a blow the armour lets through, per kind, averaged over the overhaul's twenty-slot
/// body-part table. `armor` is the piece on each of the seven parts; `nat` the natural resistance.
pub fn pvp_armor_kept(armor: &[Option<ArmorPiece>; 7], nat: f64, modules: &Modules) -> [f64; 3] {
    PVP_GUARD_KINDS.map(|kind| {
        let sum: f64 = super::pcaao::PCAAO_BODY_PARTS
            .iter()
            .map(|p| pcaao_part_kept(armor[*p as usize].as_ref(), kind, nat, modules))
            .sum();
        clamp_js(js_round(sum / 20.0), 0.0, VIT_GUARD_MAX)
    })
}

/// `PVP_SHIELD`'s share bounds.
pub const PVP_SHIELD_MIN: f64 = 10.0;
pub const PVP_SHIELD_MAX: f64 = 25.0;
/// `pvpShieldShare`: the Shield's pool over maximum health, per cent, held to 10..25; 0 with no live Shield. `pools`
/// is each live Shield effect's `startingShield ?? shieldRemaining ?? 0`, `shielded` whether any has some left.
pub fn pvp_shield_share(shielded: bool, pools: &[f64], max_health: f64) -> f64 {
    if !shielded {
        return 0.0;
    }
    let pool = pools.iter().copied().fold(f64::NEG_INFINITY, dfo_motor::jsmath::max);
    let mh = if max_health.is_nan() || max_health == 0.0 { 1.0 } else { max_health };
    let of = js_round((100.0 * pool) / mh.max(1.0));
    clamp_js(of, PVP_SHIELD_MIN, PVP_SHIELD_MAX)
}

/// `SIEGE_HIT` kinds and `SIEGE_DMG_WIRE_MAX`.
pub const SIEGE_HIT_MELEE: f64 = 0.0;
pub const SIEGE_HIT_SHAFT: f64 = 1.0;
pub const SIEGE_DMG_WIRE_MAX: f64 = 10_000.0;
/// `siegeBlowKind`: an arrow's is a shaft's, anything else a swing's.
pub fn siege_blow_kind(by: &str) -> f64 {
    if by == "arrow" {
        SIEGE_HIT_SHAFT
    } else {
        SIEGE_HIT_MELEE
    }
}
/// `siegeCastClamp`: a cast's number, whole, never past the wire's.
pub fn siege_cast_clamp(n: f64) -> f64 {
    clamp_js(js_round(if n.is_nan() { 0.0 } else { n }), 0.0, SIEGE_DMG_WIRE_MAX)
}
/// `SIEGE_BARRED_EFFECTS`: Teleport and Levitate.
pub const SIEGE_BARRED_EFFECTS: [f64; 2] = [43.0, 14.0];
/// `siegeSpellBarred` over a spell's effect types.
pub fn siege_spell_barred(effect_types: &[f64]) -> bool {
    effect_types.iter().any(|t| SIEGE_BARRED_EFFECTS.contains(t))
}
pub const SIEGE_SPELL_BARRED_TEXT: &str = "Teleport, Recall and Levitate do nothing on a battlefield.";
pub const SIEGE_DISMOUNT_TEXT: &str = "You can't ride a horse on a battlefield.";
/// `PVP_ELEMENTS`, `PVP_POISON_ELEMENT`.
pub const PVP_ELEMENTS: f64 = 5.0;
pub const PVP_POISON_ELEMENT: f64 = 2.0;
/// `pvpSpellElement`: DFU's 0..4, magic where the spell names none.
pub fn pvp_spell_element(element: Option<f64>) -> f64 {
    match element {
        Some(e) if e.fract() == 0.0 && (0.0..PVP_ELEMENTS).contains(&e) => e,
        _ => PVP_ELEMENTS - 1.0,
    }
}
/// `pvpFirstEffect`: the index of the effect that counts between players (always the first) or `None`: a Damage (4)
/// unless poison and not the bar's, or a Heal Health (10/8). `first` is the first effect's `(type, subType)`.
pub fn pvp_first_effect(first: Option<(f64, Option<f64>)>, element: Option<f64>, pvp_kit: bool) -> Option<usize> {
    let (ty, sub) = first?;
    if ty.fract() != 0.0 {
        return None;
    }
    if ty == 4.0 {
        return (!(element == Some(PVP_POISON_ELEMENT) && !pvp_kit)).then_some(0);
    }
    (ty == 10.0 && sub == Some(8.0)).then_some(0)
}

/// `DUEL_SPELL_TYPES`: Paralyze, Continuous Damage, Damage, Disintegrate, Drain, Silence.
pub const DUEL_SPELL_TYPES: [f64; 6] = [0.0, 1.0, 4.0, 5.0, 7.0, 19.0];
/// `DUEL_SWINGS` (src/net/wire.js).
pub const DUEL_SWINGS: [&str; 6] =
    ["StrikeUp", "StrikeDownRight", "StrikeDownLeft", "StrikeDown", "StrikeLeft", "StrikeRight"];
/// `duelSwingOf`.
pub fn duel_swing_of(state: &str) -> Option<&'static str> {
    DUEL_SWINGS.iter().copied().find(|s| *s == state)
}
pub const DUEL_MELEE_SLACK_M: f64 = 2.0;
pub const DUEL_POS_SLACK_M: f64 = 4.0;
pub const DUEL_MELEE_POS_SLACK_M: f64 = 3.0;
pub const DUEL_TRAIL_MS: f64 = 500.0;
pub const DUEL_WEAR_MULT: f64 = 6.0;
pub const PVP_SKILL_TOP: f64 = 1100.0;
/// `WEAPON_REACH` (src/combat/playerWeapon.js: WeaponManager's 2.25 plus the sphere cast's 0.25).
pub const WEAPON_REACH: f64 = 2.5;
const NATIVES_PER_M: f64 = 40.0;

/// `duelWeaponOf`'s condition: per cent of `max`, 100 where it says none.
pub fn duel_condition(current: f64, max: f64) -> f64 {
    if max > 0.0 && current.is_finite() {
        clamp_js(js_round((100.0 * current) / max).trunc(), 0.0, 100.0)
    } else {
        100.0
    }
}

/// `resolveDuelStrike`'s tail for a swing: the rolled blow climbed by the weapon's mastery `wp`, the gear's `gp` per
/// cent, then a landed blow's flat `gf`.
pub fn duel_scale(dmg: f64, wp: f64, gp: f64, gf: f64) -> f64 {
    let num = |v: f64| if v.is_nan() { 0.0 } else { v };
    let rolled = num(dmg).trunc().max(0.0);
    let climbed = rolled + ((rolled * num(wp).max(0.0)) / 100.0).floor();
    let geared = climbed + ((climbed * num(gp).max(0.0)) / 100.0).floor();
    if geared > 0.0 {
        geared + num(gf).trunc().max(0.0)
    } else {
        0.0
    }
}

/// `duelBlowPlausible`: the striker's claimed feet `p` near where this machine sees it, and a swing within reach of one
/// of my recent feet `mine` (newest last); a shaft or spell within the ring. Points are world-frame natives.
pub fn duel_blow_plausible(melee: bool, p: [f64; 3], mine: &[[f64; 3]], seen: [f64; 3], ring_radius: f64) -> bool {
    let Some(last) = mine.last() else { return false };
    let apart = |a: [f64; 3], b: [f64; 3]| {
        (dfo_motor::jsmath::hypot2(a[0] - b[0], a[2] - b[2]) / NATIVES_PER_M, (a[1] - b[1]).abs())
    };
    let (ground, up) = apart(p, seen);
    let slack = if melee { DUEL_MELEE_POS_SLACK_M } else { DUEL_POS_SLACK_M };
    if ground > slack || up > DUEL_POS_SLACK_M {
        return false;
    }
    if melee {
        return mine.iter().any(|m| {
            let (g, u) = apart(p, *m);
            g <= WEAPON_REACH + DUEL_MELEE_SLACK_M && u <= 3.0
        });
    }
    apart(p, *last).0 <= 2.0 * ring_radius + DUEL_POS_SLACK_M
}

/// `duelWearDamage`: a result's damage held to what this weapon could honestly deal; `top_roll` is the weapon's
/// modifiers over its top roll (`weaponDamageMods(weapon, baseDamageMax(weapon))`), `strength_mod` the striker's
/// `damageModifier`.
pub fn duel_wear_damage(dmg: f64, top_roll: f64, strength_mod: f64, material: f64) -> f64 {
    let d = if dmg.is_finite() && dmg > 0.0 { dmg.trunc() } else { 0.0 };
    if d == 0.0 {
        return 0.0;
    }
    let top = top_roll + strength_mod + weapon_material_modifier(material);
    d.min(top.max(1.0) * DUEL_WEAR_MULT)
}

/// `DECLARE` codes and the queue's bounds (src/combat/pvpDeclare.js, src/net/wild/pvpVitals.js).
pub const DECLARE_HP_POTION: u32 = 1;
pub const DECLARE_MP_POTION: u32 = 2;
pub const DECLARE_OTHER_POTION: u32 = 3;
pub const DECLARE_KIT: u32 = 10;
pub const DECLARES_PER_REPORT: usize = 8;
const DECLARE_QUEUE_MAX: usize = 32;

/// What my game tells the referee it spent (`src/combat/pvpDeclare.js`): the queue of declarations and my cast number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declares {
    queue: Vec<u32>,
    cast_no: u32,
}
impl Declares {
    fn push(&mut self, code: u32) {
        self.queue.push(code);
        if self.queue.len() > DECLARE_QUEUE_MAX {
            self.queue.remove(0);
        }
    }
    /// `declarePotion`: `kind` "health", "magicka" or anything else.
    pub fn potion(&mut self, kind: &str) {
        self.push(match kind {
            "health" => DECLARE_HP_POTION,
            "magicka" => DECLARE_MP_POTION,
            _ => DECLARE_OTHER_POTION,
        });
    }
    /// `declareKitSelf`: the bar spell at `kit_index` in KIT_ORDER (`None` for an unknown id); Damage is never declared.
    pub fn kit_self(&mut self, kit_index: Option<u32>, is_damage: bool) {
        if let (Some(i), false) = (kit_index, is_damage) {
            self.push(DECLARE_KIT + i);
        }
    }
    /// `pendingDeclares`.
    pub fn pending(&self) -> &[u32] {
        &self.queue[..self.queue.len().min(DECLARES_PER_REPORT)]
    }
    /// `declaresSent`.
    pub fn sent(&mut self, n: usize) {
        self.queue.drain(..n.min(self.queue.len()));
    }
    /// The player cast a spell: the cast number turns, 1..1_000_000.
    pub fn cast(&mut self) {
        self.cast_no = if self.cast_no >= 1_000_000 { 1 } else { self.cast_no + 1 };
    }
    /// `pvpCastNo`.
    pub fn cast_no(&self) -> u32 {
        self.cast_no
    }
}

/// `PVP_POTION_MS` and the kinds in the clock's order.
pub const PVP_POTION_MS: f64 = 15_000.0;
pub const POTION_KINDS: [&str; 3] = ["health", "magicka", "other"];

/// The potion clock (`src/combat/pvpPotions.js`): when each kind was last drunk while a clock ran.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PotionClock {
    last: [Option<f64>; 3],
}
impl PotionClock {
    fn left(&self, k: usize, now: f64) -> f64 {
        self.last[k].map_or(0.0, |t| (PVP_POTION_MS - (now - t)).max(0.0))
    }
    /// `pvpPotionRefusal`: the kind with the longest wait among `kinds` (indices into POTION_KINDS) and its whole
    /// seconds, or `None`. `runs` whether a fight or a timed place holds the clock.
    pub fn refusal(&self, runs: bool, kinds: &[usize], now: f64) -> Option<(usize, f64)> {
        if !runs {
            return None;
        }
        let mut best: Option<(usize, f64)> = None;
        for &k in kinds.iter().filter(|k| **k < 3) {
            let l = self.left(k, now);
            if l > best.map_or(0.0, |b| b.1) {
                best = Some((k, l));
            }
        }
        best.map(|(k, l)| (k, (l / 1000.0).ceil()))
    }
    /// `pvpPotionDrunk`'s clock: each kind's clock starts when one runs.
    pub fn drunk(&mut self, runs: bool, kinds: &[usize], now: f64) {
        if !runs {
            return;
        }
        for &k in kinds.iter().filter(|k| **k < 3) {
            self.last[k] = Some(now);
        }
    }
    /// `potionWaits`: each kind still waiting and its whole seconds.
    pub fn waits(&self, runs: bool, now: f64) -> Vec<(usize, f64)> {
        if !runs {
            return Vec::new();
        }
        (0..3).map(|k| (k, (self.left(k, now) / 1000.0).ceil())).filter(|(_, s)| *s > 0.0).collect()
    }
}
