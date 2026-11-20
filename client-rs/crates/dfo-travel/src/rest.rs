//! Rest's recovery rates (src/systems/rest/rest.js): what an hour's rest gives back. The sheet's numbers (the Medical
//! skill, the live Endurance, the maxima) come in as arguments.

/// A career's flags that rest reads.
pub const NO_REGEN_SPELL_POINTS: u32 = 8;

/// When a career heals fast (DFU's RapidHealingFlags).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RapidHealing {
    None = 0,
    InLight = 1,
    InDarkness = 2,
    Always = 4,
}
impl RapidHealing {
    /// The career's stored number; anything else heals at the common rate.
    pub fn of(n: i64) -> RapidHealing {
        match n {
            1 => RapidHealing::InLight,
            2 => RapidHealing::InDarkness,
            4 => RapidHealing::Always,
            _ => RapidHealing::None,
        }
    }
}

/// The Endurance's part in healing (src/combat/formulas.js healingRateModifier).
pub fn healing_rate_modifier(endurance: f64) -> f64 {
    (endurance / 10.0).floor() - 5.0
}

/// Health an hour's rest gives back: at least 1. `day` and `inside` say where the sun stands for a career that heals in
/// light or in darkness.
pub fn health_recovery_rate(
    medical: f64,
    endurance: f64,
    max_health: f64,
    rapid: RapidHealing,
    day: bool,
    inside: bool,
) -> f64 {
    let add = match rapid {
        RapidHealing::Always => 100.0,
        RapidHealing::InLight if day && !inside => 100.0,
        RapidHealing::InDarkness if !(day && !inside) => 100.0,
        _ => 60.0,
    };
    (healing_rate_modifier(endurance) + ((medical + add) * max_health) / 1000.0).floor().js_max(1.0)
}

/// Fatigue an hour's rest gives back.
pub fn fatigue_recovery_rate(max_fatigue: f64) -> f64 {
    (max_fatigue / 8.0).floor().js_max(1.0)
}

/// Magicka an hour's rest gives back: none for a career that does not regain it, except online, where every career
/// does.
pub fn spell_point_recovery_rate(career_flags: u32, max_magicka: f64, online: bool) -> f64 {
    if career_flags & NO_REGEN_SPELL_POINTS == NO_REGEN_SPELL_POINTS && !online {
        return 0.0;
    }
    (max_magicka / 8.0).floor().js_max(1.0)
}

// ---- where a character rests, and what the ground costs (src/systems/survival/rest.js) ----

use crate::js::JsMath;
use crate::survival::{Survival, SurvivalRules};

/// Where a rest is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestKind {
    Bed,
    Camp,
    Rough,
}
/// A bed, an owned house or a ship is a bed; a fire is a camp; anything else is the ground.
pub fn rest_kind(bed: bool, house_owned: bool, ship: bool, by_fire: bool) -> RestKind {
    if bed || house_owned || ship {
        RestKind::Bed
    } else if by_fire {
        RestKind::Camp
    } else {
        RestKind::Rough
    }
}
/// What a rest costs: the share of recovery, the encounters' weight, the stiff hours after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestCost {
    pub recovery: f64,
    pub encounters: f64,
    pub stiff_hours: f64,
}
pub fn rest_cost(kind: RestKind, rules: &SurvivalRules) -> RestCost {
    match kind {
        RestKind::Bed | RestKind::Camp => RestCost { recovery: 1.0, encounters: 1.0, stiff_hours: 0.0 },
        RestKind::Rough => RestCost {
            recovery: rules.rough_recovery,
            encounters: rules.rough_encounters,
            stiff_hours: rules.rough_stiff_hours,
        },
    }
}
pub const REST_TOO_COLD: &str = "It is too cold to sleep here. Find a fire or shelter.";
pub const REST_TOO_HOT: &str = "It is too hot to sleep here.";
/// The line that refuses a sleep in this weather (a tier with the rest gate), or none.
pub fn rest_block(temp_word: &str, by_fire: bool, inside_building: bool) -> Option<&'static str> {
    if (temp_word == "freezing" || temp_word == "deadly cold") && !by_fire && !inside_building {
        Some(REST_TOO_COLD)
    } else if temp_word == "scorching" {
        Some(REST_TOO_HOT)
    } else {
        None
    }
}
/// A rough night's stiff morning. Answers whether it stiffened.
pub fn stiffen(s: &mut Survival, now: f64, kind: RestKind, rules: &SurvivalRules) -> bool {
    let hours = rest_cost(kind, rules).stiff_hours;
    if hours.is_nan() || hours <= 0.0 {
        return false;
    }
    s.stiff_until = Some(s.stiff_until.unwrap_or(0.0).js_max(now + hours * 60.0));
    true
}
pub fn is_stiff(s: &Survival, now: f64) -> bool {
    s.stiff_until.is_some_and(|t| t.is_finite() && now < t)
}

// ---- a night's rest (src/systems/rest/restAct.js) ----

pub const NIGHT_HOURS: f64 = 8.0;
pub const NIGHT_MINUTES: f64 = NIGHT_HOURS * 60.0;
/// The character's own minutes between two nights.
pub const NIGHT_INTERVAL_MINUTES: f64 = 120.0;
pub const OWN_MINUTES_PER_REAL_MINUTE: f64 = 12.0;
pub const REST_CHANNEL_SECONDS: f64 = 6.0;

/// Is a night due on the character's own clock (`rest_night_at`: the last night's stamp)? A clock run back is due.
pub fn night_due(rest_night_at: Option<f64>, own_now: f64) -> bool {
    match rest_night_at {
        Some(at) if at.is_finite() && own_now.is_finite() => own_now < at || own_now - at >= NIGHT_INTERVAL_MINUTES,
        _ => true,
    }
}
/// The real minutes before a night can pass again, the home's held wait (`held_wait_ms`) included.
pub fn night_real_minutes_left(rest_night_at: Option<f64>, own_now: f64, held_wait_ms: f64) -> f64 {
    let held = (held_wait_ms / 60_000.0).ceil();
    if night_due(rest_night_at, own_now) {
        return held;
    }
    let at = rest_night_at.unwrap_or(own_now);
    1f64.js_max(held).js_max(((NIGHT_INTERVAL_MINUTES - (own_now - at)) / OWN_MINUTES_PER_REAL_MINUTE).ceil())
}
/// The stamp a night leaves.
pub fn night_stamp(own_now: f64) -> Option<f64> {
    own_now.is_finite().then(|| own_now.floor())
}
/// "A night can pass again in 3 minutes."
pub fn next_night_text(minutes: f64) -> String {
    format!(
        "A night can pass again in {} {}.",
        crate::js::num_str(minutes),
        if minutes == 1.0 { "minute" } else { "minutes" }
    )
}
/// Does a rest restore in full (no rules, or a rest whose recovery is whole)?
pub fn rest_priced_whole(kind: RestKind, rules: Option<&SurvivalRules>) -> bool {
    rules.is_none_or(|r| rest_cost(kind, r).recovery >= 1.0)
}

/// The vitals a rest restores, and their maxima (`max_magicka` none for a character without magicka).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vitals {
    pub health: Option<f64>,
    pub fatigue: Option<f64>,
    pub magicka: Option<f64>,
    pub max_health: f64,
    pub max_fatigue: f64,
    pub max_magicka: Option<f64>,
}
fn fill(cur: Option<f64>, max: f64, frac: f64) -> f64 {
    let c = cur.unwrap_or(0.0);
    max.js_min(crate::js::round(c + (max - c).js_max(0.0) * frac))
}
/// The top-up a night's rest gives: whole, or (a priced rest) none for a night and half for a short rest.
pub fn top_up_rest(v: &mut Vitals, kind: RestKind, rules: Option<&SurvivalRules>, night: bool) {
    let frac = if rest_priced_whole(kind, rules) {
        1.0
    } else if night {
        0.0
    } else {
        0.5
    };
    if frac <= 0.0 {
        return;
    }
    v.health = Some(fill(v.health, v.max_health, frac));
    v.fatigue = Some(fill(v.fatigue, v.max_fatigue, frac));
    if let Some(mm) = v.max_magicka.filter(|m| m.is_finite()) {
        v.magicka = Some(fill(v.magicka, mm, frac));
    }
}
/// One vital's channel: from, to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HealSpan {
    pub from: f64,
    pub to: f64,
}
/// The channel's plan: each vital from now to its top-up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelHeal {
    pub health: HealSpan,
    pub fatigue: HealSpan,
    pub magicka: Option<HealSpan>,
}
pub fn open_channel_heal(v: &Vitals, kind: RestKind, rules: Option<&SurvivalRules>) -> ChannelHeal {
    let frac = if rest_priced_whole(kind, rules) { 1.0 } else { 0.5 };
    let field = |cur: Option<f64>, max: f64| {
        let from = cur.filter(|c| c.is_finite()).unwrap_or(0.0);
        HealSpan { from, to: max.js_min(crate::js::round(from + (max - from).js_max(0.0) * frac)) }
    };
    ChannelHeal {
        health: field(v.health, v.max_health),
        fatigue: field(v.fatigue, v.max_fatigue),
        magicka: v.max_magicka.filter(|m| m.is_finite()).map(|mm| field(v.magicka, mm)),
    }
}
/// The channel `frac` (0..1) of the way: each vital rises to its share, never falls.
pub fn step_channel_heal(v: &mut Vitals, plan: &ChannelHeal, frac: f64) {
    let f = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
    let step = |cur: &mut Option<f64>, p: Option<&HealSpan>| {
        let Some(p) = p.filter(|p| p.to > p.from) else { return };
        let want = crate::js::round(p.from + (p.to - p.from) * f);
        if cur.unwrap_or(0.0) < want || cur.is_some_and(f64::is_nan) {
            *cur = Some(want);
        }
    };
    step(&mut v.health, Some(&plan.health));
    step(&mut v.fatigue, Some(&plan.fatigue));
    step(&mut v.magicka, plan.magicka.as_ref());
}
