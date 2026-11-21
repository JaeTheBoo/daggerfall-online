//! Poisons (src/systems/poisons.js, DFU PoisonEffect): a poison's waiting and active minutes, each minute's harm in
//! the JS's roll order, a drug's lift, the cure, the infliction gate and an enemy's poisoned weapon. CLIENT-DECIDES:
//! where the page runs a foe, the page rolls the weapon's poison and the infection.

use crate::js::to_int32;

/// `POISON_START_VALUE`: the first poison's id.
pub const POISON_START_VALUE: f64 = 128.0;
/// `TOTAL_POISON_VARIANTS`.
pub const TOTAL_POISON_VARIANTS: f64 = 12.0;
/// `POISONS`.
pub mod kind {
    pub const NONE: f64 = -1.0;
    pub const NUX_VOMICA: f64 = 128.0;
    pub const ARSENIC: f64 = 129.0;
    pub const MOONSEED: f64 = 130.0;
    pub const DROTHWEED: f64 = 131.0;
    pub const SOMNALIUS: f64 = 132.0;
    pub const PYRRHIC_ACID: f64 = 133.0;
    pub const MAGEBANE: f64 = 134.0;
    pub const THYRWORT: f64 = 135.0;
    pub const INDULCET: f64 = 136.0;
    pub const SURSUM: f64 = 137.0;
    pub const QUAESTO_VIL: f64 = 138.0;
    pub const AEGROTAT: f64 = 139.0;
}
pub const MIN_MINUTES_TO_POISON: [f64; 12] = [4.0, 10.0, 0.0, 5.0, 0.0, 0.0, 2.0, 0.0, 2.0, 1.0, 2.0, 0.0];
pub const MAX_MINUTES_TO_POISON: [f64; 12] = [4.0, 10.0, 0.0, 10.0, 0.0, 0.0, 2.0, 0.0, 12.0, 4.0, 12.0, 0.0];
pub const MIN_ROUNDS_OF_POISON: [f64; 12] = [3.0, 20.0, 1.0, 5.0, 2.0, 1.0, 5.0, 1.0, 2.0, 2.0, 1.0, 5.0];
pub const MAX_ROUNDS_OF_POISON: [f64; 12] = [10.0, 1000.0, 4.0, 30.0, 10.0, 2.0, 20.0, 3.0, 6.0, 2.0, 4.0, 20.0];
/// src/systems/statMods.js `FATIGUE_MULTIPLIER`.
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// src/systems/diseases.js `YOU_FEEL_SOMEWHAT_BAD`: the alert each active minute says.
pub const YOU_FEEL_SOMEWHAT_BAD: &str = "You feel somewhat bad.";

/// `isDrugType(t)`: Indulcet, Sursum, Quaesto Vil, Aegrotat.
pub fn is_drug_type(t: f64) -> bool {
    (kind::INDULCET..=kind::AEGROTAT).contains(&t)
}

/// A live poison (`{ kind: 'poison', ... }`).
#[derive(Clone, Debug, PartialEq)]
pub struct PoisonEntry {
    pub poison: f64,
    /// `waiting`, `active`, `complete`.
    pub state: &'static str,
    pub minutes_to_start: f64,
    pub minutes_remaining: f64,
    pub last_minute: f64,
    /// The stat mods, in the order first written.
    pub stat_mods: Vec<(&'static str, f64)>,
    pub positive_stats_removed: bool,
    pub ended: bool,
}

/// `startPoison(target, type, minute, rolls)`: both spans rolled, then None when a live poison of the same kind
/// stands (`already`) or the type is none. The caller adds the entry to the target's effects.
pub fn start_poison(
    poison: f64,
    current_minute: f64,
    rolls: &mut dyn FnMut() -> f64,
    already: impl Fn(f64) -> bool,
) -> Option<PoisonEntry> {
    // shortcut: a NaN or fractional type is refused; the JS builds an entry of NaN spans. Match it if one is ever sent.
    if poison == kind::NONE
        || poison.fract() != 0.0
        || !(POISON_START_VALUE..POISON_START_VALUE + TOTAL_POISON_VARIANTS).contains(&poison)
    {
        return None;
    }
    let i = (poison - POISON_START_VALUE) as usize;
    let mut range = |lo: f64, hi: f64| lo + (rolls() * (hi + 1.0 - lo)).floor();
    let minutes_to_start = range(MIN_MINUTES_TO_POISON[i], MAX_MINUTES_TO_POISON[i]);
    let minutes_remaining = range(MIN_ROUNDS_OF_POISON[i], MAX_ROUNDS_OF_POISON[i]);
    if already(poison) {
        return None;
    }
    Some(PoisonEntry {
        poison,
        state: "waiting",
        minutes_to_start,
        minutes_remaining,
        last_minute: current_minute,
        stat_mods: Vec::new(),
        positive_stats_removed: false,
        ended: false,
    })
}

/// `curePoisonEntry(entry)`.
pub fn cure_poison_entry(e: &mut PoisonEntry) {
    e.minutes_remaining = 0.0;
    e.state = "complete";
    e.ended = true;
}

/// Where a poison's minute lands; a sink that is None is not called and spends no roll.
#[derive(Default)]
pub struct Sinks<'a> {
    pub hurt: Option<&'a mut dyn FnMut(f64)>,
    pub drain_fatigue: Option<&'a mut dyn FnMut(f64)>,
    pub drain_magicka: Option<&'a mut dyn FnMut(f64)>,
    pub restore_fatigue: Option<&'a mut dyn FnMut(f64)>,
    pub restore_magicka: Option<&'a mut dyn FnMut(f64)>,
    /// The alert said each active minute (player hosts only).
    pub alert: Option<&'a mut dyn FnMut(&str)>,
}

fn change(mods: &mut Vec<(&'static str, f64)>, stat: &'static str, d: f64) {
    match mods.iter_mut().find(|(k, _)| *k == stat) {
        Some(m) => m.1 += d,
        None => mods.push((stat, 0.0 + d)),
    }
}

fn increment(e: &mut PoisonEntry, s: &mut Sinks, rolls: &mut dyn FnMut() -> f64) {
    if e.state == "waiting" {
        e.minutes_to_start -= 1.0;
        if e.minutes_to_start > 0.0 {
            return;
        }
        e.state = "active";
    }
    let mut range = |lo: f64, hi: f64| lo + (rolls() * (hi - lo)).floor();
    let call = |f: &mut Option<&mut dyn FnMut(f64)>, v: &mut dyn FnMut() -> f64| {
        if let Some(f) = f.as_mut() {
            f(v());
        }
    };
    let m = &mut e.stat_mods;
    match e.poison {
        kind::NUX_VOMICA => call(&mut s.hurt, &mut || range(2.0, 12.0)),
        kind::ARSENIC => {
            call(&mut s.hurt, &mut || 2.0);
            change(m, "endurance", -1.0);
        }
        kind::MOONSEED => call(&mut s.hurt, &mut || range(1.0, 10.0)),
        kind::DROTHWEED => {
            change(m, "strength", -range(5.0, 10.0));
            change(m, "agility", -range(1.0, 5.0));
            change(m, "speed", -range(1.0, 5.0));
        }
        kind::SOMNALIUS => call(&mut s.drain_fatigue, &mut || range(10.0, 100.0) * FATIGUE_MULTIPLIER),
        kind::PYRRHIC_ACID => call(&mut s.hurt, &mut || range(1.0, 30.0)),
        kind::MAGEBANE => {
            change(m, "willpower", -range(1.0, 5.0));
            call(&mut s.drain_magicka, &mut || range(5.0, 15.0));
        }
        kind::THYRWORT => {
            change(m, "willpower", -range(5.0, 20.0));
            change(m, "personality", -range(10.0, 20.0));
        }
        kind::INDULCET => {
            call(&mut s.drain_fatigue, &mut || range(10.0, 100.0) * FATIGUE_MULTIPLIER);
            change(m, "luck", range(4.0, 10.0));
        }
        kind::SURSUM => {
            change(m, "intelligence", -range(10.0, 30.0));
            change(m, "strength", range(5.0, 20.0));
        }
        kind::QUAESTO_VIL => {
            change(m, "willpower", -range(1.0, 4.0));
            call(&mut s.restore_fatigue, &mut || range(5.0, 10.0) * FATIGUE_MULTIPLIER);
        }
        kind::AEGROTAT => {
            change(m, "endurance", -range(1.0, 5.0));
            call(&mut s.restore_magicka, &mut || range(5.0, 10.0));
        }
        _ => {}
    }
    if let Some(a) = s.alert.as_mut() {
        a(YOU_FEEL_SOMEWHAT_BAD);
    }
    e.minutes_remaining -= 1.0;
    if e.minutes_remaining <= 0.0 {
        e.state = "complete";
    }
}

fn complete(e: &mut PoisonEntry) {
    if is_drug_type(e.poison) && !e.positive_stats_removed {
        for m in &mut e.stat_mods {
            if m.1 > 0.0 {
                m.1 = 0.0;
            }
        }
        e.positive_stats_removed = true;
    }
    if !e.stat_mods.iter().any(|m| m.1 < 0.0) {
        cure_poison_entry(e);
    }
}

/// `updatePoisonEntry(entry, minute, sinks, rolls)`: the minutes passed caught up until complete, then the
/// complete rounds.
pub fn update_poison_entry(e: &mut PoisonEntry, current_minute: f64, s: &mut Sinks, rolls: &mut dyn FnMut() -> f64) {
    if e.ended {
        return;
    }
    if e.state != "complete" {
        let mut passed = current_minute - e.last_minute;
        loop {
            let go = passed > 0.0;
            passed -= 1.0;
            if !(go && e.minutes_remaining > 0.0 && e.state != "complete") {
                break;
            }
            increment(e, s, rolls);
        }
        e.last_minute = current_minute;
    } else {
        complete(e);
    }
}

/// `inflictPoison(target, type, bypass, { rolls, minute })`: career immunity vetoes; then the bypass or a non-zero
/// saving throw (`saving_throw`, which spends its own rolls) infects a target above level 1.
#[allow(clippy::too_many_arguments)]
pub fn inflict_poison(
    immune: bool,
    level: f64,
    poison: f64,
    bypass: bool,
    current_minute: f64,
    rolls: &mut dyn FnMut() -> f64,
    saving_throw: &mut dyn FnMut(&mut dyn FnMut() -> f64) -> f64,
    already: impl Fn(f64) -> bool,
) -> Option<PoisonEntry> {
    if immune {
        return None;
    }
    if (bypass || saving_throw(rolls) != 0.0) && level != 1.0 {
        return start_poison(poison, current_minute, rolls, already);
    }
    None
}

/// `rollEnemyWeaponPoison(mobileType, playerLevel, rolls)`: a class foe or an orc, centaur or orc sergeant, 5% (an
/// Assassin 60%), a weapon poison 128..135; None otherwise.
pub fn roll_enemy_weapon_poison(mobile_type: f64, player_level: f64, rolls: &mut dyn FnMut() -> f64) -> Option<f64> {
    if player_level <= 1.0 {
        return None;
    }
    let is_class = to_int32(mobile_type) & 128 != 0 && mobile_type != 65535.0;
    if !is_class && mobile_type != 7.0 && mobile_type != 8.0 && mobile_type != 12.0 {
        return None;
    }
    let chance = if mobile_type == 139.0 { 60.0 } else { 5.0 };
    if !((rolls() * 100.0).floor() < chance) {
        return None;
    }
    Some(POISON_START_VALUE + (rolls() * 8.0).floor())
}
