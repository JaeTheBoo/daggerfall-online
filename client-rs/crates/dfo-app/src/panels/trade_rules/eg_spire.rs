//! The Spire's HUD from the breach's folded state (src/ui/eliteGates/egSpireHud.js egSpireHudModel, egCountChip,
//! the EG_PRES_TEXT words of egBeats.js): the count chip, the Reliquaries, how many stand, the last life,
//! the decrees, the objective and its progress, the stage's line, my marks.
//!
//! Also the eclipse chip (egTelegraph.js egEclipseAt/egEclipseOfBlows/egEclipseChip), the potion pip (egHud.js
//! egPotionPip), the door's marker (egClient.js over egDoorMarker), an Athenaeum's riddles (spireOrrery.js
//! spireOrreryOf/spireRiddleLines) and the rest and Spirebridge words (egRestLine, egBridgeLine).
//! The witness's seat (egWatchLine, egPingWait), the touch buttons (egTouchButtons) and the ping's cooldown come in the
//! hands.

use dfo_events::elite::law::{eg_count_text, EG_COUNT_START_MS, EG_LAST_WORD_MS};
use dfo_events::elite::link::{eg_count_at, eg_living_count, eg_member_of, eg_run_of_member};
use dfo_events::elite::lords::{eg_boss_name, EG_BOSS_KEYS, EG_ROLE_LORD};
use dfo_ui_world::elitegates::{eg_chip_tone, eg_layout, CountChip, LordBar, SpireHud};
use serde_json::Value;

use super::eg_hud::{decrees, eg_next_circle_text, eg_progress_text, eg_stake_text, laid_hall, spec_of, stage_lines};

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
#[cfg(test)]
pub fn eg_spire_model(e: &Value, me: Option<&str>, now: f64, ff: &str, witness: bool) -> Option<SpireHud> {
    eg_spire_model_with(e, me, now, ff, witness, &Hands::default())
}

/// What the client hands egSpireHudModel (its `o`): the potions' waits, my place and facing in the hall, the rest's heal
/// share and whether my Spirebridge may be asked.
#[derive(Debug, Clone, PartialEq)]
pub struct Hands {
    pub potions: Vec<(String, f64)>,
    /// My feet (x, z) in the hall's frame and the camera's yaw.
    pub at: Option<(f64, f64, f64)>,
    pub rest_p: f64,
    pub bridge: bool,
    /// The member a witness watches: numeral, name, health's share (egClient.js watchedOf).
    pub watch: Option<(String, String, Option<f64>)>,
    /// What is left of my ping's cooldown (ms).
    pub ping: f64,
    /// Whether the touch buttons are drawn.
    pub touch: bool,
}

/// egSpireHud.js egWatchLine: the member a witness watches, on its stage line; '' for none.
pub fn eg_watch_line(watch: Option<&(String, String, Option<f64>)>) -> String {
    let Some((numeral, name, pct)) = watch.filter(|w| !w.1.is_empty()) else { return String::new() };
    let who = format!("{numeral} {name}").trim().to_string();
    match pct.filter(|p| p.is_finite()) {
        Some(p) => format!("Watching {who} - health {}%.", (p + 0.5).floor()),
        None => format!("Watching {who}."),
    }
}

/// egSpireHud.js egPingWait.
pub fn eg_ping_wait(s: f64) -> String {
    format!("Your ping is ready in {s}s.")
}

impl Default for Hands {
    fn default() -> Self {
        Hands { potions: Vec::new(), at: None, rest_p: 1.0, bridge: false, watch: None, ping: 0.0, touch: false }
    }
}

/// egHud.js egPotionPip: each kind still waiting and its seconds, words held together, '' when every kind may be drunk.
pub fn eg_potion_pip(waits: &[(String, f64)]) -> String {
    waits
        .iter()
        .map(|(kind, s)| {
            let k = match kind.as_str() {
                "health" => "Health potion",
                "magicka" => "Magicka potion",
                _ => "Potion",
            };
            format!("{k} {s} s").replace(' ', "\u{a0}")
        })
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// egTelegraph.js egEclipseChip: *The Eclipse - n* while it is told, '' when none or striking.
fn eg_eclipse_chip(at: Option<(f64, bool)>) -> String {
    match at {
        Some((secs, false)) => format!("The Eclipse - {}", (secs - 1e-9).ceil().max(1.0)),
        _ => String::new(),
    }
}

/// egTelegraph.js egEclipseAt(spec, t): the laid hall's Eclipse at `t` s, `(secs, live)`.
fn eg_eclipse_at(laid: Option<&Value>, t: f64) -> Option<(f64, bool)> {
    use dfo_events::elite::frag::{eg_hazard, eg_hazard_parts, Hazard};
    let tell = eg_hazard("eclipse").map_or(0.0, |l| l.tell);
    for hz in laid?.get("hazards")?.as_array()? {
        if hz["kind"] != "eclipse" {
            continue;
        }
        if let Some(p) = eg_hazard_parts(&Hazard::from_json(hz), t).into_iter().next() {
            let secs = if p.st == "tell" { (1.0 - p.k) * (tell / 1000.0) } else { 0.0 };
            return Some((secs, p.st == "live"));
        }
    }
    None
}

/// egTelegraph.js egEclipseOfBlows(blows, ms): a lord's own Eclipse (egLords.js EG_ECLIPSE_NM) from the fight's blows.
fn eg_eclipse_of_blows(blows: &Value, ms: f64) -> Option<(f64, bool)> {
    const LIVE_MS: f64 = 600.0;
    for b in blows.as_array()? {
        let truthy = |v: &Value| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0);
        let s0 = &b["s"][0];
        let (at, wu) = (num(b, "at"), num(b, "wu"));
        if !truthy(&b["ch"])
            || b["nm"] != "The Eclipse"
            || truthy(&b["cut"])
            || s0[0] != "h"
            || ms < at - wu
            || ms >= at + LIVE_MS
        {
            continue;
        }
        return Some((((at - ms) / 1000.0).max(0.0), ms >= at));
    }
    None
}

/// egSpireHud.js egBridgeLine: each plank standing in this hall with its seconds, and the ask while mine may be asked.
pub fn eg_bridge_line(e: &Value, now: f64, ready: bool) -> String {
    let h = &e["h"];
    let mut out: Vec<String> = e["fight"]["bridges"]
        .as_array()
        .map(|l| {
            l.iter()
                .filter(|q| &q["h"] == h && now >= num(q, "at") && now < num(q, "until"))
                .map(|q| {
                    let n = q["n"].as_str().filter(|n| !n.is_empty()).unwrap_or("A companion");
                    format!("{n}'s Spirebridge - {}s", ((num(q, "until") - now) / 1000.0).ceil())
                })
                .collect()
        })
        .unwrap_or_default();
    if ready {
        out.push("Spirebridge: B bridges the gap ahead.".into());
    }
    out.join(" ")
}

/// egSpireHud.js egRestLine: the rest card's stake, and what the rest heals when less than whole.
pub fn eg_rest_line(e: &Value, run: Option<&Value>, rest_p: f64) -> String {
    let stake = eg_stake_text(run.map_or(&Value::Null, |r| &r["rw"]));
    let mut less = String::new();
    if rest_p > 0.0 && rest_p < 1.0 {
        let ashen = dfo_events::elite::law::eg_decree_by_key("ashen");
        let ash = ashen
            .and_then(|d| {
                e["dc"].as_array()?.iter().find(|q| q[0].as_f64() == Some(d.id as f64)).and_then(|q| q[1].as_f64())
            })
            .unwrap_or(0.0);
        let why: Vec<String> = [
            match ashen {
                Some(d) if ash > 0.0 => format!("{}{}", d.name, if ash >= 2.0 { " II" } else { "" }),
                _ => String::new(),
            },
            if e["td"] == "hungering" {
                dfo_events::elite::run::eg_tide_name("hungering").unwrap_or("").into()
            } else {
                String::new()
            },
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
        let pct = (rest_p * 100.0).round();
        less = if why.is_empty() {
            format!("The rest heals {pct}%.")
        } else {
            format!("The rest heals {pct}%: {}.", why.join(", "))
        };
    }
    [if stake.is_empty() { String::new() } else { format!("{stake}.") }, less]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// spireOrrery.js spireOrreryOf + spireRiddleLines: an Athenaeum's six riddles, a line each.
fn riddle_lines(seed: f64, laid: Option<&Value>, kind: Option<&str>, h: f64) -> String {
    let c = laid.and_then(|l| l["c"].as_f64()).unwrap_or(0.0);
    let Some((slot, lo, hi)) = dfo_events::elite::spire::spire_orrery_slot(seed, kind, h, c) else {
        return String::new();
    };
    let opts = dfo_events::super_dungeon::brain::OrreryOpts { turns_min: Some(lo), turns_max: Some(hi), fray: None };
    dfo_events::super_dungeon::brain::orrery_of(slot, Some(opts))
        .map(|o| o.riddles.iter().map(|r| r.text.clone()).collect::<Vec<_>>().join("\n"))
        .unwrap_or_default()
}

/// egSpireHudModel with the client's hand-ins.
pub fn eg_spire_model_with(
    e: &Value,
    me: Option<&str>,
    now: f64,
    ff: &str,
    witness: bool,
    hands: &Hands,
) -> Option<SpireHud> {
    let h = num(e, "h");
    if e["b"].is_null() || e["b"] == Value::Bool(false) || h <= 0.0 || ended(e) {
        return None;
    }
    let l = eg_layout(ff);
    let spec = spec_of(num(e, "seed"), h, num(e, "geo"), num(e, "egv"));
    let laid = laid_hall(num(e, "seed"), h, num(e, "geo"), num(e, "egv"));
    let run = me.map(|m| eg_run_of_member(e, m)).filter(Value::is_object);
    let mine = me.map(|m| eg_member_of(e, m)).filter(Value::is_object);
    let dec = decrees(&e["dc"]);
    let truthy = |v: &Value| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0);
    let watching = witness || mine.as_ref().is_some_and(|m| truthy(&m["wit"]));
    let n = e["co"].as_array().map_or(0, Vec::len);
    let trial = e["sg"] == "trial" && !watching;
    let (line, sub) = stage_lines(e, spec.as_ref(), now);
    let stage = if watching {
        // egSpireHudModel witLine: whom I watch, my ping's wait, and the call back or the fallen's line
        let h_circle = dfo_events::elite::law::eg_circle_of_hall(h);
        let back = if mine.as_ref().is_some_and(|m| truthy(&m["recall"])) {
            let mm = e["mm"].as_array().and_then(|l| l.iter().find(|q| q[0].as_str().is_some() && q[0].as_str() == me));
            match mm {
                Some(q) => format!(
                    "Your Memento lies in Hall {}. You will be called back at Redoubt {h_circle}.",
                    q[1].as_f64().unwrap_or(0.0)
                ),
                None => format!("You will be called back at Redoubt {h_circle}."),
            }
        } else {
            "The Spire will not take you back. Forsaking leaves for good.".to_string()
        };
        let ping = if hands.ping > 0.0 { eg_ping_wait((hands.ping / 1000.0).ceil()) } else { String::new() };
        [eg_watch_line(hands.watch.as_ref()), ping, back]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        let rest = if e["sg"] == "rest" { eg_rest_line(e, run.as_ref(), hands.rest_p) } else { String::new() };
        [line, sub, rest, eg_next_circle_text(e), eg_bridge_line(e, now, hands.bridge)]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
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
        potion: eg_potion_pip(&hands.potions),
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
        riddles: if trial {
            riddle_lines(num(e, "seed"), laid.as_ref(), spec.as_ref().map(|s| s.kind.as_str()), h)
        } else {
            String::new()
        },
        stage,
        marks_said: marks.join(" - "),
        eclipse: if e["sg"] == "trial" || e["sg"] == "closing" {
            eg_eclipse_chip(
                eg_eclipse_at(laid.as_ref(), now / 1000.0).or_else(|| eg_eclipse_of_blows(&e["fight"]["blows"], now)),
            )
        } else {
            String::new()
        },
        // egLordBarsOf: in a Court alone
        lord: lords.first().filter(|l| l.0).map(|l| l.1.clone()),
        lord2: lords.first().filter(|l| l.0).and_then(|_| lords.get(1)).map(|l| l.1.clone()),
        gain: None,
        // egClient.js: the way down's marker while the hall closes, from my place to the laid hall's `end`
        door: match (&hands.at, laid.as_ref().map(|l| &l["end"])) {
            (Some((x, z, yaw)), Some(end)) if e["sg"] == "closing" && !watching && end.is_object() => {
                Some(dfo_ui_world::elitegates::eg_door_marker(*x, *z, num(end, "x"), num(end, "z"), *yaw))
            }
            _ => None,
        },
        touch: if hands.touch {
            dfo_ui_world::elitegates::eg_touch_buttons(
                watching,
                e["sg"] == "rest",
                hands.bridge && !watching,
                hands.ping,
            )
        } else {
            Vec::new()
        },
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

    #[test]
    fn the_pip_the_bridge_and_the_rest_say_their_words() {
        assert_eq!(eg_potion_pip(&[("health".into(), 4.0)]), "Health\u{a0}potion\u{a0}4\u{a0}s");
        assert_eq!(eg_potion_pip(&[]), "");
        let e = json!({"h": 2, "fight": {"bridges": [{"h": 2, "n": "Ada", "at": 0, "until": 3000}]}});
        assert_eq!(eg_bridge_line(&e, 1000.0, true), "Ada's Spirebridge - 2s Spirebridge: B bridges the gap ahead.");
        assert_eq!(eg_rest_line(&json!({}), None, 0.5), "The rest heals 50%.");
        assert_eq!(eg_eclipse_chip(Some((2.5, false))), "The Eclipse - 3");
        assert_eq!(eg_eclipse_chip(Some((0.0, true))), "");
    }
}
