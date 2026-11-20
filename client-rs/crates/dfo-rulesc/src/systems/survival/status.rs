//! `src/systems/survival/status.js`: what survival shows. The HUD's chips (each need's stage, its cost level and its
//! place on its ladder, the stiff morning, drink, the hearty meal and the boons), the temperature readout, and the
//! status box's lines. The needs themselves are dfo-travel's (`survival`, `needs`, `rest`).

use serde_json::{json, Value};

use crate::js::{jsmath, round};
use dfo_travel::felt::SurvivalEnv;
use dfo_travel::needs::warmed_by_fire;
use dfo_travel::rest::is_stiff;
use dfo_travel::survival::{
    boon_mods, hearty_meal_left, hunger_minutes, hunger_stage, rules_for_tier, sleep_stage, survival_of,
    temperature_word, thirst_stage, waking_held, wet_stage, Survival, SurvivalRules, BOONS_RULES, CASUAL_RULES,
    PECKISH_AT,
};

/// A need's ladder of HUD words, mildest first (`HUD_NEED_WORDS`).
pub fn hud_need_words(key: &str) -> &'static [(&'static str, &'static str)] {
    match key {
        "hunger" => &[("peckish", "Peckish"), ("hungry", "Hungry"), ("starving", "Starving")],
        "thirst" => &[("thirsty", "Thirsty"), ("parched", "Parched"), ("dehydrated", "Dehydrated")],
        "sleep" => &[("tired", "Tired"), ("drowsy", "Drowsy"), ("exhausted", "Exhausted")],
        "wet" => &[("damp", "Damp"), ("wet", "Wet"), ("soaked", "Soaked"), ("drenched", "Drenched")],
        "temp" => &[
            ("warm", "Warm"),
            ("hot", "Hot"),
            ("scorching", "Scorching"),
            ("cold", "Cold"),
            ("freezing", "Freezing"),
            ("deadly cold", "Deadly cold"),
        ],
        _ => &[],
    }
}

fn word_of(key: &str, stage: &str) -> Option<&'static str> {
    hud_need_words(key).iter().find(|w| w.0 == stage).map(|w| w.1)
}

const COLD_WORDS: [&str; 3] = ["cold", "freezing", "deadly cold"];

fn ladder(key: &str, stage: &str) -> Vec<&'static str> {
    let all: Vec<&'static str> = hud_need_words(key).iter().map(|w| w.0).collect();
    if key == "temp" {
        all.into_iter().filter(|w| COLD_WORDS.contains(w) == COLD_WORDS.contains(&stage)).collect()
    } else {
        all
    }
}

/// What [`need_level`] reads beside the stage.
#[derive(Clone, Copy, Debug, Default)]
pub struct LevelAt {
    pub felt: f64,
    pub warmed: bool,
    pub held: bool,
}

/// Whether a need's stage costs the player now (`needLevel`): "danger" or "warn".
pub fn need_level(key: &str, stage: &str, rules: Option<&SurvivalRules>, at: LevelAt) -> &'static str {
    let r = rules.unwrap_or(&BOONS_RULES);
    let tires = r.stamina_floor < 1.0;
    let takes = r.attributes;
    let danger = match key {
        "hunger" => tires && stage == "starving",
        "thirst" => tires && (stage == "parched" || stage == "dehydrated"),
        "sleep" => !at.held && (takes || (tires && stage == "exhausted")),
        "temp" => tires && !at.warmed && (at.felt >= r.hot_from || at.felt <= r.cold_from),
        "stiff" => takes,
        _ => false,
    };
    if danger {
        "danger"
    } else {
        "warn"
    }
}

/// A level said in words (`levelSaid`).
pub fn level_said(word: &str, level: &str) -> String {
    match level {
        "danger" => format!("{word} - it costs you"),
        "warn" => format!("{word} - no cost to you yet"),
        _ => word.to_string(),
    }
}

/// A boon's HUD word and glyph (`HUD_BOON_WORDS`).
pub fn hud_boon_word(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        "fed" => ("Well fed", "hunger"),
        "quenched" => ("Quenched", "thirst"),
        "rested" => ("Well rested", "sleep"),
        "thriving" => ("Thriving", "thriving"),
        "hearth" => ("Hearth", "hearth"),
        _ => return None,
    })
}

fn tier_of(s: &Survival, rules: Option<&SurvivalRules>) -> SurvivalRules {
    rules.copied().unwrap_or(if s.boons.is_some() { BOONS_RULES } else { CASUAL_RULES })
}

fn warmed_by(s: &Survival, word: &str) -> bool {
    crate::js::truthy(s.other.get("warmed")) && COLD_WORDS.contains(&word)
}

/// The rules a tier names (src/systems/survival/difficulty.js `rulesForTier`), for the host's switch.
pub fn rules_of(tier: &str) -> Option<SurvivalRules> {
    rules_for_tier(tier)
}

/// What the chips read beside the record.
#[derive(Clone, Debug, Default)]
pub struct ChipsAt {
    pub vampire: bool,
    pub endurance: f64,
    pub rules: Option<SurvivalRules>,
    /// The live felt temperature and the body's surroundings, when the host has them.
    pub live: Option<(f64, SurvivalEnv)>,
}

fn ceil_hours(minutes: f64) -> String {
    format!("{}h", crate::js::number_to_string(jsmath::ceil(minutes / 60.0)))
}

/// The HUD's survival chips (`survivalHudChips`); none without a record.
pub fn survival_hud_chips(survival: Option<&Value>, now: f64, o: &ChipsAt) -> Vec<Value> {
    let Some(v) = survival.filter(|v| crate::js::truthy(Some(v))) else { return Vec::new() };
    let s = survival_of(v, now);
    let tier = tier_of(&s, o.rules.as_ref());
    let mut out = Vec::new();
    let mut push = |key: &str, stage: &str, at: LevelAt| {
        let Some(text) = word_of(key, stage) else { return };
        let l = ladder(key, stage);
        let pos = l.iter().position(|w| *w == stage).map_or(0, |i| i + 1);
        out.push(json!({ "key": key, "text": text, "level": need_level(key, stage, Some(&tier), at), "tier": pos, "of": l.len() }));
    };
    if !o.vampire {
        push("hunger", hunger_stage(hunger_minutes(&s, now)), LevelAt::default());
        push("thirst", thirst_stage(s.thirst), LevelAt::default());
        push("sleep", sleep_stage(s.sleep_debt), LevelAt { held: waking_held(&s, now), ..Default::default() });
    }
    push("wet", wet_stage(s.wet), LevelAt::default());
    let felt = match &o.live {
        Some((felt, _)) => Some(*felt),
        None => s.felt,
    };
    if let Some(felt) = felt.filter(|f| f.is_finite()) {
        let word = temperature_word(felt);
        let warmed = match &o.live {
            Some((_, env)) => warmed_by_fire(Some(&tier), env, felt),
            None => warmed_by(&s, word),
        };
        push("temp", word, LevelAt { felt, warmed, held: false });
    }
    if is_stiff(&s, now) {
        out.push(json!({ "key": "stiff", "text": "Stiff", "level": need_level("stiff", "stiff", Some(&tier), LevelAt::default()) }));
    }
    let meal = if o.vampire { 0.0 } else { hearty_meal_left(&s, now) };
    let meal_chip = (meal > 0.0).then(|| {
        json!({ "key": "boon:meal", "text": "Well Fed", "level": "boon", "glyph": "hunger", "foot": ceil_hours(meal) })
    });
    let drunk = (s.drunk > o.endurance / 2.0).then(|| {
        let very = s.drunk > o.endurance - 10.0;
        json!({ "key": "drunk", "text": if very { "Very drunk" } else { "Drunk" }, "level": if very { "danger" } else { "warn" },
            "tier": if very { 2 } else { 1 }, "of": 2 })
    });
    out.extend(drunk);
    let had_meal = meal_chip.is_some();
    out.extend(meal_chip);
    if tier.boons {
        for id in s.boons.iter().flatten() {
            let Some((w, glyph)) = hud_boon_word(id) else { continue };
            if had_meal && id == "fed" {
                continue;
            }
            let mut chip = json!({ "key": format!("boon:{id}"), "text": w, "level": "boon", "glyph": glyph });
            if let Some(r) = s.well_rested.filter(|r| id == "rested" && *r > 0.0) {
                chip["foot"] = json!(ceil_hours(r));
            }
            out.push(chip);
        }
    }
    out
}

/// The temperature bar's scale.
pub const TEMP_SCALE_MIN: f64 = -60.0;
pub const TEMP_SCALE_MAX: f64 = 60.0;

/// A whole number of degrees with its sign (src/systems/survival/temperature.js `signedDegrees`).
pub fn signed_degrees(n: f64) -> String {
    let v = round(if n.is_nan() { 0.0 } else { n });
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "-"
    } else {
        ""
    };
    format!("{sign}{}\u{b0}", crate::js::number_to_string(v.abs()))
}

/// The temperature readout (`temperatureReadout`); None without a felt temperature.
pub fn temperature_readout(
    survival: Option<&Value>,
    felt: Option<f64>,
    rules: Option<&SurvivalRules>,
    env: Option<&SurvivalEnv>,
) -> Option<Value> {
    let felt = felt.filter(|f| f.is_finite())?;
    let empty = json!({});
    let raw = survival.filter(|v| v.is_object()).unwrap_or(&empty);
    let tier = rules.copied().unwrap_or(if raw.get("boons").is_some_and(Value::is_array) {
        BOONS_RULES
    } else {
        CASUAL_RULES
    });
    let word = temperature_word(felt);
    let label = word_of("temp", word);
    let warmed = match env {
        Some(env) => warmed_by_fire(Some(&tier), env, felt),
        None => crate::js::truthy(raw.get("warmed")) && COLD_WORDS.contains(&word),
    };
    let level = if label.is_some() {
        need_level("temp", word, Some(&tier), LevelAt { felt, warmed, held: false })
    } else {
        "ok"
    };
    let at = jsmath::min(1.0, jsmath::max(0.0, (felt - TEMP_SCALE_MIN) / (TEMP_SCALE_MAX - TEMP_SCALE_MIN)));
    let side = if COLD_WORDS.contains(&word) {
        "cold"
    } else if label.is_some() {
        "hot"
    } else {
        "mild"
    };
    Some(json!({ "felt": felt, "text": signed_degrees(felt), "word": word, "label": label.unwrap_or("Comfortable"),
        "level": level, "side": side, "warmed": warmed, "at": at }))
}

const STAT_KEYS_ORDER: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// What a boon gives, in words (`boonEffect`).
pub fn boon_effect(id: &str) -> String {
    if id == "hearth" {
        return "regain stamina beside a lit fire".into();
    }
    let mods = boon_mods(id);
    STAT_KEYS_ORDER
        .iter()
        .filter_map(|k| mods.iter().find(|m| m.0 == *k).filter(|m| m.1 != 0.0))
        .map(|(k, v)| format!("+{} {}{}", crate::js::number_to_string(*v), k[..1].to_uppercase(), &k[1..]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Well rested's bank in hours, in words (`restedLeft`).
pub fn rested_left(well_rested: Option<f64>) -> String {
    let h = jsmath::ceil(jsmath::max(0.0, well_rested.unwrap_or(0.0)) / 60.0);
    if h > 0.0 {
        format!("{} {}", crate::js::number_to_string(h), if h == 1.0 { "hour" } else { "hours" })
    } else {
        String::new()
    }
}

/// The status box's widest line.
pub const STATUS_LINE_MAX: usize = 53;

fn status_text(key: &str, stage: &str) -> Option<&'static str> {
    Some(match (key, stage) {
        ("hunger", "fed") => "You are well fed.",
        ("hunger", "peckish") => "You could eat.",
        ("hunger", "hungry") => "You could do with a decent meal.",
        ("hunger", "starving") => "You are starving.",
        ("thirst", "fine") => "You are not thirsty.",
        ("thirst", "thirsty") => "You are thirsty.",
        ("thirst", "parched") => "You are parched.",
        ("thirst", "dehydrated") => "You are dehydrated.",
        ("sleep", "rested") => "You are well rested.",
        ("sleep", "tired") => "You are tired.",
        ("sleep", "drowsy") => "You are drowsy.",
        ("sleep", "exhausted") => "You are exhausted.",
        ("wet", "damp") => "Your clothes are damp.",
        ("wet", "wet") => "Your clothes are wet.",
        ("wet", "soaked") => "You are soaked through.",
        ("wet", "drenched") => "You are drenched.",
        _ => return None,
    })
}

/// A boon's status line (`STATUS_TEXT.boon`).
pub fn boon_line(id: &str) -> Option<String> {
    if id == "hearth" {
        return Some("The fire's warmth restores your stamina.".into());
    }
    let (w, _) = hud_boon_word(id)?;
    if boon_mods(id).is_empty() {
        return None;
    }
    Some(format!("{w}: {}.", boon_effect(id)))
}

/// The status box's lines (`survivalStatusLines`).
pub fn survival_status_lines(
    survival: &Value,
    now: f64,
    vampire: bool,
    endurance: f64,
    rules: Option<&SurvivalRules>,
) -> Vec<String> {
    let s = survival_of(survival, now);
    let kept = tier_of(&s, rules).boons;
    let boons: Vec<String> = if kept { s.boons.clone().unwrap_or_default() } else { Vec::new() };
    let mut lines: Vec<Option<String>> = Vec::new();
    if vampire {
        lines.push(Some("You have no need for food or sleep.".into()));
    } else {
        let hunger = hunger_stage(hunger_minutes(&s, now));
        lines.push(if hunger == "fed" && hunger_minutes(&s, now) < PECKISH_AT / 2.0 {
            Some("You are invigorated from your last meal.".into())
        } else {
            status_text("hunger", hunger).map(str::to_string)
        });
        lines.push(status_text("thirst", thirst_stage(s.thirst)).map(str::to_string));
        let sleep = sleep_stage(s.sleep_debt);
        lines.push(if sleep == "rested" && kept && !boons.iter().any(|b| b == "rested") {
            Some("You are not tired.".into())
        } else {
            status_text("sleep", sleep).map(str::to_string)
        });
    }
    lines.push(status_text("wet", wet_stage(s.wet)).map(str::to_string));
    if let Some(felt) = s.felt.filter(|f| f.is_finite()) {
        let word = temperature_word(felt);
        lines.push(Some(if warmed_by(&s, word) {
            "The fire keeps the cold at bay.".into()
        } else if word == "comfortable" {
            "You are comfortable.".into()
        } else {
            format!("You feel {word}.")
        }));
        lines.push(Some(format!(
            "Felt temperature: {} (comfortable from -10 to +10).",
            signed_degrees(felt).replacen('\u{b0}', "", 1)
        )));
    }
    if is_stiff(&s, now) {
        lines.push(Some("You are stiff and sore from a hard night.".into()));
    }
    if s.drunk > endurance / 2.0 {
        lines.push(Some(if s.drunk > endurance - 10.0 { "You are very drunk." } else { "You are drunk." }.into()));
    }
    for id in &boons {
        lines.push(boon_line(id));
        if id == "rested" {
            let r = rested_left(s.well_rested);
            lines.push((!r.is_empty()).then(|| format!("Rested for another {r}.")));
        }
    }
    lines.into_iter().flatten().filter(|l| !l.is_empty()).collect()
}
