//! The villain meter (src/systems/wild/villainLaw.js), the watch's hunt of a red villain (src/systems/wild/villainHunt.js),
//! the hunt host's numbers and lines (src/scenes/pvpGuardsHost.js) and the sheet's meter line (src/ui/pvpVillainBar.js).

use std::collections::BTreeMap;

use super::js::{floor, is_safe_int, max, min, round, trunc};
use super::text::Text;

/// `VILLAIN` (src/systems/wild/villainLaw.js): the meter's numbers, in monster-kill units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VillainConsts {
    /// The meter's top.
    pub max: f64,
    /// A villain from here.
    pub red: f64,
    /// A kill's points for each level the victim is under its killer...
    pub per_level: f64,
    /// ...from this many levels under.
    pub from_levels: f64,
    /// A kill of an unflagged victim.
    pub unflagged: f64,
    /// A monster kill lowers it this much...
    pub monster: f64,
    /// ...for a monster at or above the killer's level less this.
    pub monster_below: f64,
    /// A helpful quest lowers it this much.
    pub quest: f64,
    /// A raid lowers it this much.
    pub raid: f64,
}

/// `VILLAIN` (src/systems/wild/villainLaw.js).
pub const VILLAIN: VillainConsts = VillainConsts {
    max: 10_000.0,
    red: 5_000.0,
    per_level: 100.0,
    from_levels: 5.0,
    unflagged: 2_000.0,
    monster: 1.0,
    monster_below: 1.0,
    quest: 200.0,
    raid: 500.0,
};

/// The meter held to 0..max, NaN (anything not a number) 0 (src/systems/wild/villainLaw.js `villainClamp`).
pub fn villain_clamp(n: f64) -> f64 {
    if n.is_finite() {
        max(0.0, min(VILLAIN.max, trunc(n)))
    } else {
        0.0
    }
}

/// Is a meter at `n` a villain's (src/systems/wild/villainLaw.js `isVillain`)?
pub fn is_villain(n: f64) -> bool {
    villain_clamp(n) >= VILLAIN.red
}

/// A player kill (src/systems/wild/villainLaw.js `villainKillPoints`'s argument): levels None where unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KillAsk {
    /// The killer's level.
    pub killer: Option<f64>,
    /// The victim's level.
    pub victim: Option<f64>,
    /// The victim's flag at the kill.
    pub flagged: bool,
    /// The victim struck the killer or its party first.
    pub defended: bool,
}

impl Default for KillAsk {
    fn default() -> Self {
        KillAsk { killer: None, victim: None, flagged: true, defended: false }
    }
}

/// What a kill of a player adds to its killer's meter (src/systems/wild/villainLaw.js `villainKillPoints`).
pub fn villain_kill_points(q: &KillAsk) -> f64 {
    if q.defended {
        return 0.0;
    }
    let under = match (q.killer, q.victim) {
        (Some(k), Some(v)) if is_safe_int(k) && is_safe_int(v) => k - v,
        _ => 0.0,
    };
    let levels = if under >= VILLAIN.from_levels { under * VILLAIN.per_level } else { 0.0 };
    levels + if q.flagged { 0.0 } else { VILLAIN.unflagged }
}

/// The meter after a change of `delta`, held to its bounds (src/systems/wild/villainLaw.js `villainAfter`).
pub fn villain_after(n: f64, delta: f64) -> f64 {
    villain_clamp(villain_clamp(n) + if delta.is_finite() { trunc(delta) } else { 0.0 })
}

/// What a monster kill takes off (src/systems/wild/villainLaw.js `villainMonsterLowers`).
pub fn villain_monster_lowers(killer_level: f64, monster_level: f64) -> f64 {
    if killer_level.is_finite() && monster_level.is_finite() && monster_level >= killer_level - VILLAIN.monster_below {
        VILLAIN.monster
    } else {
        0.0
    }
}

/// What a helpful quest takes off (src/systems/wild/villainLaw.js `villainQuestLowers`).
pub fn villain_quest_lowers() -> f64 {
    VILLAIN.quest
}

/// What a raid takes off: none for a villain (src/systems/wild/villainLaw.js `villainRaidLowers`).
pub fn villain_raid_lowers(n: f64) -> f64 {
    if is_villain(n) {
        0.0
    } else {
        VILLAIN.raid
    }
}

/// `VILLAIN_HUNT` (src/systems/wild/villainHunt.js): guards at first, one more each `step_ms`, `max` standing, a hunter keeps `taken`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VillainHuntConsts {
    /// Guards sent at first.
    pub first: f64,
    /// One more each, ms.
    pub step_ms: f64,
    /// The most standing.
    pub max: f64,
    /// The share of a hit a hunter takes.
    pub taken: f64,
}

/// `VILLAIN_HUNT` (src/systems/wild/villainHunt.js).
pub const VILLAIN_HUNT: VillainHuntConsts = VillainHuntConsts { first: 2.0, step_ms: 30_000.0, max: 6.0, taken: 0.05 };

// shortcut: private copy of src/systems/skills.js:SKILLS's ids (owned by the rules-sheet port), dedupe at merge.
const SHORT_BLADE: i32 = 28;
const LONG_BLADE: i32 = 29;
const HAND_TO_HAND: i32 = 30;
const AXE: i32 = 31;
const BLUNT_WEAPON: i32 = 32;
const ARCHERY: i32 = 33;
const CRITICAL_STRIKE: i32 = 34;
const DODGING: i32 = 20;
const DESTRUCTION: i32 = 22;
const RESTORATION: i32 = 23;
const ALTERATION: i32 = 25;

/// A villain's attack skills (src/systems/wild/villainHunt.js `HUNT_ATTACK_SKILLS`), DFU's skill ids.
pub const HUNT_ATTACK_SKILLS: [i32; 7] =
    [SHORT_BLADE, LONG_BLADE, AXE, BLUNT_WEAPON, HAND_TO_HAND, ARCHERY, DESTRUCTION];
/// The skills a guard's weapon reads (src/systems/wild/villainHunt.js `HUNT_WEAPON_SKILLS`).
pub const HUNT_WEAPON_SKILLS: [i32; 6] = [SHORT_BLADE, LONG_BLADE, AXE, BLUNT_WEAPON, HAND_TO_HAND, ARCHERY];
/// A villain's defensive skills (src/systems/wild/villainHunt.js `HUNT_DEFENCE_SKILLS`).
pub const HUNT_DEFENCE_SKILLS: [i32; 3] = [DODGING, RESTORATION, ALTERATION];
/// The attributes a shield's block reads (src/systems/wild/villainHunt.js `HUNT_BLOCK_STATS`).
pub const HUNT_BLOCK_STATS: [&str; 6] = ["agility", "speed", "strength", "endurance", "willpower", "luck"];

/// How many guards to send now, and the arrivals counted (src/systems/wild/villainHunt.js `huntDue`).
pub fn hunt_due(start_at: f64, now: f64, sent: f64, standing: f64) -> (f64, f64) {
    let due = VILLAIN_HUNT.first + max(0.0, floor((now - start_at) / VILLAIN_HUNT.step_ms));
    (max(0.0, min(due - sent, VILLAIN_HUNT.max - standing)), max(sent, due))
}

/// The villain turned into a guard's numbers (src/systems/wild/villainHunt.js `villainMirror`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct VillainMirror {
    /// The villain's level.
    pub level: f64,
    /// The guard's skills, by id.
    pub skill_overrides: BTreeMap<i32, f64>,
    /// The six block attributes.
    pub stats: BTreeMap<String, f64>,
}

/// `Number(x) || 0` for a number.
fn or0(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        0.0
    } else {
        x
    }
}

/// The villain turned into a guard's numbers (src/systems/wild/villainHunt.js `villainMirror`): `level` the villain's
/// (NaN for none), `skill` its live skill by id (skillValue), `stat` its live attribute (liveStat).
pub fn villain_mirror(level: f64, skill: impl Fn(i32) -> f64, stat: impl Fn(&str) -> f64) -> VillainMirror {
    let best = |ids: &[i32]| ids.iter().fold(0.0, |m, &id| max(m, or0(skill(id))));
    let weapon = best(&HUNT_ATTACK_SKILLS);
    let mut skill_overrides = BTreeMap::new();
    for id in HUNT_WEAPON_SKILLS {
        skill_overrides.insert(id, weapon);
    }
    skill_overrides.insert(CRITICAL_STRIKE, best(&[CRITICAL_STRIKE]));
    skill_overrides.insert(DODGING, best(&HUNT_DEFENCE_SKILLS));
    let stats = HUNT_BLOCK_STATS.iter().map(|k| (k.to_string(), trunc(or0(stat(k))))).collect();
    let lv = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    VillainMirror { level: max(1.0, trunc(lv)), skill_overrides, stats }
}

/// A guard's sheet as the hunt dresses it (the entity's `skillOverrides`, `stats` and `villainHunter`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuardSheet {
    /// Its skill overrides, by id.
    pub skill_overrides: BTreeMap<i32, f64>,
    /// Its attributes.
    pub stats: BTreeMap<String, f64>,
    /// The hunter's mark the damage door reads.
    pub villain_hunter: bool,
}

/// Put a mirror on a guard: its skills, the attributes it gains, the hunter's mark (src/systems/wild/villainHunt.js
/// `mirrorOnto`).
pub fn mirror_onto(guard: &mut GuardSheet, mirror: &VillainMirror) {
    for (&id, &v) in &mirror.skill_overrides {
        guard.skill_overrides.insert(id, v);
    }
    for (k, &v) in &mirror.stats {
        if v > guard.stats.get(k).copied().unwrap_or(0.0) {
            guard.stats.insert(k.clone(), v);
        }
    }
    guard.villain_hunter = true;
}

/// What a hit leaves of itself on a hunter: `taken` of it, at least 1 (src/systems/wild/villainHunt.js `hunterTaken`).
pub fn hunter_taken(villain_hunter: bool, damage: f64) -> f64 {
    if villain_hunter && damage > 0.0 {
        max(1.0, round(damage * VILLAIN_HUNT.taken))
    } else {
        damage
    }
}

/// Is the villain hunted here (src/systems/wild/villainHunt.js `villainHunted`)?
pub fn villain_hunted(meter_red: bool, zone: bool, outdoors: bool, settled: bool, alive: bool) -> bool {
    meter_red && zone && outdoors && settled && alive
}

/// Is a point at peace: a settlement's streets, and not a red villain's (src/systems/wild/villainHunt.js `peaceFor`).
pub fn peace_for(settled: bool, red: bool) -> bool {
    settled && !red
}

/// May I strike from where I stand (src/systems/wild/villainHunt.js `streetsStrike`)?
pub fn streets_strike(streets: bool, red: bool) -> bool {
    !streets || red
}

/// How often the hunt polls, ms (src/scenes/pvpGuardsHost.js `PVP_GUARDS_POLL_MS`).
pub const PVP_GUARDS_POLL_MS: f64 = 1000.0;
/// A hunter's pursuit, AI ticks (src/scenes/pvpGuardsHost.js `HUNT_TICKS`).
pub const HUNT_TICKS: f64 = 600.0;

/// The hunt's first line (src/scenes/pvpGuardsHost.js `PVP_GUARDS_TEXT.come`).
pub fn pvp_guards_come() -> Text {
    Text::new("pvp.guards.come", "You are a villain. This town is no safe zone for you, and the guards come for you.")
}
/// The hunt's end (src/scenes/pvpGuardsHost.js `PVP_GUARDS_TEXT.gone`).
pub fn pvp_guards_gone() -> Text {
    Text::new("pvp.guards.gone", "The guards stop the hunt.")
}

/// The sheet's meter line, "3,240 / 5,000" (src/ui/pvpVillainBar.js `villainyLine`), for a whole meter.
pub fn villainy_line(n: f64) -> String {
    let goal = if is_villain(n) { VILLAIN.max } else { VILLAIN.red };
    format!("{} / {}", grouped(n), grouped(goal))
}

/// `n.toLocaleString('en-US')` for a whole number.
fn grouped(n: f64) -> String {
    let digits = format!("{:.0}", n.abs());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}
