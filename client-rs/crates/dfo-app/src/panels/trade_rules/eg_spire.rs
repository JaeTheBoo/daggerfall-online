//! The Spire's HUD from the breach's folded state (src/ui/eliteGates/egSpireHud.js egSpireHudModel, egCountChip,
//! the EG_PRES_TEXT words of egBeats.js): the count chip, the Reliquaries, how many stand, the last life,
//! the decrees, the objective and its progress, the stage's line, my marks.
//!
//! Partly ported (each gap a named JS rule):
//! - egEclipseChip / egEclipseAt: needs egHallOf's laid hall and the blows; no eclipse chip.
//! - spireRiddleLines / spireOrreryOf, egRestLine, egBridgeLine, egPotionPip, egDoorMarker, egTouchButtons: the client's
//!   own hand-ins (the potions, the door's place, the touch layer) are not on the feed.

use dfo_events::elite::law::{eg_count_text, EG_COUNT_START_MS, EG_LAST_WORD_MS};
use dfo_events::elite::link::{eg_count_at, eg_living_count, eg_member_of, eg_run_of_member};
use dfo_events::elite::lords::{eg_boss_name, EG_BOSS_KEYS, EG_ROLE_LORD};
use dfo_ui_world::elitegates::{eg_chip_tone, eg_layout, CountChip, LordBar, SpireHud};
use serde_json::Value;

use super::eg_hud::{decrees, eg_next_circle_text, eg_progress_text, spec_of, stage_lines};

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

fn ended(e: &Value) -> bool {
    e.get("end").is_some_and(|v| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0))
}

/// egSpireHud.js egCountChip: the figure shown (the last word's when nearer), its tone, held and sealed.
pub fn eg_count_chip(e: &Value, now: f64) -> Option<CountChip> {
    if e["b"].is_null() || e["b"] == Value::Bool(false) || ended(e) {
        return None;
    }
    let left = if num(e, "wk") > 0.0 { eg_count_at(e, now) } else { EG_COUNT_START_MS };
    let last_word = (num(e, "op") + EG_LAST_WORD_MS - now).max(0.0);
    let seal = last_word < left;
    let shown = if seal { last_word } else { left };
    Some(CountChip { text: eg_count_text(shown), tone: eg_chip_tone(shown).into(), held: num(e, "ca") <= 0.0, seal })
}

/// egSpireHud.js egLordBars: every true lord standing awake in this hall's fight (folded by egLink.js foldFight), at
/// most EG_LORD_BARS_MAX, each its name, health share, phase and ward.
pub fn eg_lord_bars(e: &Value) -> Vec<(bool, LordBar)> {
    const MIRROR: i64 = 64;
    const FRIEND: i64 = 2;
    const WARD: i64 = 16;
    let h = num(e, "h");
    if e["b"].is_null() || h <= 0.0 || e["fight"]["h"].as_f64() != Some(h) {
        return Vec::new();
    }
    let court = spec_of(num(e, "seed"), h, num(e, "geo"), num(e, "egv")).is_some_and(|s| s.kind == "court");
    let bodies = e["fight"]["bodies"].as_array().map_or(&[][..], Vec::as_slice);
    bodies
        .iter()
        .filter(|b| {
            let fl = b["fl"].as_i64().unwrap_or(0);
            b["role"].as_f64() == Some(EG_ROLE_LORD)
                && num(b, "ph") > 0.0
                && fl & (MIRROR | FRIEND) == 0
                && num(b, "hp") > 0.0
        })
        .take(2)
        .map(|l| {
            let key = l["k"].as_u64().and_then(|k| EG_BOSS_KEYS.get(k as usize)).copied().unwrap_or("");
            let max = num(l, "max");
            let frac = if max > 0.0 { ((num(l, "hp") / max).clamp(0.0, 1.0) * 1000.0).round() / 1000.0 } else { 0.0 };
            let phase = ["", "I", "II", "III"].get(num(l, "ph") as usize).copied().unwrap_or("");
            let bar = LordBar {
                name: eg_boss_name(key, num(l, "pt")).into(),
                frac,
                phase: phase.into(),
                ward: l["fl"].as_i64().unwrap_or(0) & WARD != 0,
            };
            (court, bar)
        })
        .collect()
}

/// egSpireHud.js egSpireHudModel, as far as the feed carries it (see the module's gaps). `ff` the form factor.
pub fn eg_spire_model(e: &Value, me: Option<&str>, now: f64, ff: &str, witness: bool) -> Option<SpireHud> {
    let h = num(e, "h");
    if e["b"].is_null() || e["b"] == Value::Bool(false) || h <= 0.0 || ended(e) {
        return None;
    }
    let l = eg_layout(ff);
    let spec = spec_of(num(e, "seed"), h, num(e, "geo"), num(e, "egv"));
    let run = me.map(|m| eg_run_of_member(e, m)).filter(Value::is_object);
    let mine = me.map(|m| eg_member_of(e, m)).filter(Value::is_object);
    let dec = decrees(&e["dc"]);
    let truthy = |v: &Value| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0);
    let watching = witness || mine.as_ref().is_some_and(|m| truthy(&m["wit"]));
    let n = e["co"].as_array().map_or(0, Vec::len);
    let trial = e["sg"] == "trial" && !watching;
    let (line, sub) = stage_lines(e, spec.as_ref(), now);
    let stage = if watching {
        // shortcut: egWatchLine and the ping's wait are the client's hand-ins; the fallen's own line stands
        "You have fallen. Forsaking leaves for good.".to_string()
    } else {
        [line, sub, eg_next_circle_text(e)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    };
    let marks: Vec<String> = e
        .pointer("/fight/mk")
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter(|m| me.is_some() && m[0].as_str() == me && m[2].as_f64().unwrap_or(0.0) > now)
                .map(|m| format!("{}s", ((m[2].as_f64().unwrap_or(0.0) - now) / 1000.0).ceil()))
                .collect()
        })
        .unwrap_or_default();
    let lords = eg_lord_bars(e);
    Some(SpireHud {
        ff: ff.into(),
        chip: eg_count_chip(e, now),
        rel: run.as_ref().map_or(String::new(), |r| format!("Reliquaries {}", num(r, "rel"))),
        standing: if l.standing && n > 1 { format!("{} of {n}", eg_living_count(e)) } else { String::new() },
        potion: String::new(),
        recall: match &mine {
            Some(m) if truthy(&m["alive"]) && !truthy(&m["home"]) && !truthy(&m["recall"]) => "Last life".into(),
            _ => String::new(),
        },
        dec_fold: if l.fold && !dec.is_empty() {
            if dec.len() == 1 {
                "1 decree".into()
            } else {
                format!("{} decrees", dec.len())
            }
        } else {
            String::new()
        },
        dec,
        fold_open: false,
        objective: if trial {
            dfo_events::elite::law::eg_objective_of(
                spec.as_ref().map(|s| s.kind.as_str()),
                spec.as_ref().and_then(|s| s.variant.as_deref()),
            )
            .to_string()
        } else {
            String::new()
        },
        progress: if trial { eg_progress_text(&e["fight"]["pg"]) } else { String::new() },
        stage,
        marks_said: marks.join(" - "),
        eclipse: String::new(),
        // egLordBarsOf: in a Court alone
        lord: lords.first().filter(|l| l.0).map(|l| l.1.clone()),
        lord2: lords.first().filter(|l| l.0).and_then(|_| lords.get(1)).map(|l| l.1.clone()),
        gain: None,
        door: None,
        touch: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_breach_in_its_halls_has_a_chip_and_lines() {
        let e = json!({"b": "x", "h": 3, "seed": 7, "sg": "trial", "wk": 0, "ca": 0, "op": 0,
            "co": [["me", 0, 0, 0, 0, 1], ["you", 0, 0, 0, 0, 1]], "dc": [[0, 2]], "fight": {"pg": null}});
        let m = eg_spire_model(&e, Some("me"), 0.0, "upright", false).unwrap();
        assert!(m.chip.as_ref().is_some_and(|c| c.held));
        assert_eq!(m.dec_fold, "1 decree");
        assert!(!m.objective.is_empty());
        assert!(eg_spire_model(&json!({"h": 0}), None, 0.0, "desktop", false).is_none());
    }
}
