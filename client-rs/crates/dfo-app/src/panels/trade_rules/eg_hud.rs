//! The Elite Breach's tracker card from the breach's folded state (dfo-net ui/inbound_trade.rs fold_eg):
//! src/ui/eliteGates/egHud.js egHudModel, stageLines, egProgressText, egStakeText, egNextCircleText, egCompanyRows.

use dfo_events::elite::law::{
    eg_band_of_hall, eg_boss_of, eg_circle_of_hall, eg_circle_plan, eg_count_text, eg_hall_name, eg_lord_card,
    eg_objective_of, eg_phase, eg_slot_of_hall, eg_times, eg_twist_name, BreachRec, EG_BANDS, EG_COUNT_START_MS,
    EG_DECREES, EG_LAST_WORD_MS, EG_SPEC,
};
use dfo_events::elite::link::{eg_count_at, eg_living_count, eg_member_of, eg_run_of_member};
use dfo_events::elite::pay::{eg_panoply_in, eg_valk_redoubt};
use dfo_events::elite::run::{eg_strata_second, eg_twist_shown, EG_CANTRIPS};
use dfo_events::elite::spire::EG_RELIQUARY_PANOPLY_X;
use dfo_events::elite::text as T;
use dfo_ui_world::elitegates::EgHud;
use serde_json::Value;

/// egHud.js EG_HUD_LOW_MS, EG_HUD_PULSE_MS, EG_HUD_GOLD_MS.
const LOW_MS: f64 = 120_000.0;
const PULSE_MS: f64 = 30_000.0;
const GOLD_MS: f64 = 600_000.0;
/// egHud.js EG_MARK_NAMES.
const MARK_NAMES: [&str; 9] =
    ["The Scent", "Soul-mark", "Fire-touched", "Frost-touched", "Chained", "Caged", "Challenged", "Hunted", "Bound"];
const ROMAN: [&str; 9] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

fn ms(v: f64) -> String {
    eg_count_text(v.max(0.0))
}
fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// A hall's spec as the tracker reads it (egLaw.js egHallOf's kind, variant, twist, name and band).
pub(super) struct Spec {
    pub kind: String,
    pub variant: Option<String>,
    twist: Option<String>,
    name: String,
    band: usize,
}

/// egLaw.js egHallOf(E.seed, E.h, E.geo): the hall laid (dfo-loot's port) under the breach's own law (`egv`, the
/// relay's egSpecGive), EG_SPEC where none is said; laid once a hall (the JS keeps its last 48).
pub(super) fn spec_of(seed: f64, h: f64, geo: f64, law: f64) -> Option<Spec> {
    if h <= 0.0 {
        return None;
    }
    let laid = laid_hall(seed, h, geo, law);
    if let Some(l) = laid {
        let s = |k: &str| l.get(k).and_then(Value::as_str).map(str::to_string);
        let kind = s("kind").unwrap_or_default();
        let name = s("name")
            .or_else(|| s("variant").and_then(|v| eg_hall_name(&v)).or_else(|| eg_hall_name(&kind)).map(str::to_string))
            .unwrap_or_else(|| "The Hall".into());
        let band = l.get("band").and_then(Value::as_u64).map_or_else(|| eg_band_of_hall(h), |b| b as usize);
        return Some(Spec { kind, variant: s("variant"), twist: s("twist"), name, band });
    }
    // the ascent laid no way (the JS throws): the circle's plan stands in
    let plan = eg_circle_plan(seed, eg_circle_of_hall(h) as i64, EG_SPEC);
    let p = plan.get(eg_slot_of_hall(h) as usize - 1)?;
    let name = p.variant.and_then(eg_hall_name).or_else(|| eg_hall_name(p.kind)).unwrap_or("The Hall").to_string();
    Some(Spec {
        kind: p.kind.into(),
        variant: p.variant.map(Into::into),
        twist: p.twist.map(Into::into),
        name,
        band: eg_band_of_hall(h),
    })
}

/// egLaw.js egHallOf's laid hall (the JSON dfo-loot lays), kept for the last 48 halls; `None` where the ascent lays none.
pub(crate) fn laid_hall(seed: f64, h: f64, geo: f64, law: f64) -> Option<Value> {
    type Laid = Vec<((u32, i64, i32, i64), Option<Value>)>;
    static KEPT: std::sync::Mutex<Laid> = std::sync::Mutex::new(Vec::new());
    let law = if law > 0.0 { law } else { EG_SPEC };
    let key = (seed as i64 as u32, h as i64, geo as i32, law as i64);
    {
        let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        match k.iter().find(|(x, _)| *x == key) {
            Some((_, v)) => v.clone(),
            None => {
                let v = dfo_loot::left::eg_hall::hall_of::eg_hall_of(key.0, h, key.2, law);
                if k.len() >= 48 {
                    k.remove(0);
                }
                k.push((key, v.clone()));
                v
            }
        }
    }
}

pub(super) fn decrees(dc: &Value) -> Vec<String> {
    arr(dc)
        .iter()
        .filter_map(|d| {
            let id = d.get(0)?.as_f64()? as usize;
            let rank = d.get(1).and_then(Value::as_f64).unwrap_or(1.0);
            Some(format!("{}{}", EG_DECREES.get(id)?.name, if rank >= 2.0 { " II" } else { "" }))
        })
        .collect()
}

/// egHud.js egProgressText: the objective's progress from the fight's `pg`.
pub fn eg_progress_text(pg: &Value) -> String {
    if !pg.is_object() {
        return String::new();
    }
    if let Some(r) = pg.get("rifts").and_then(Value::as_array) {
        let (a, b) =
            (r.first().and_then(Value::as_f64).unwrap_or(0.0), r.get(1).and_then(Value::as_f64).unwrap_or(0.0));
        return format!("Rifts {} of {} closed", b - a, b);
    }
    let o = |k: &str| pg.get(k).and_then(Value::as_f64);
    match pg.get("obj").and_then(Value::as_str).unwrap_or("") {
        "wellspring" if o("anchors").unwrap_or(0.0) > 0.0 => format!("Anchors standing: {}", num(pg, "anchors")),
        "wellspring" => "The Wellspring is open to blows".into(),
        "holdfast" => format!("Hold {} - the relic {}%", ms(75_000.0 - num(pg, "hold")), o("relic").unwrap_or(100.0)),
        "winch" => format!("The winch {}%", (num(pg, "winch") / 60_000.0 * 100.0).round()),
        "gauntlet" => format!(
            "Casters left: {}. Hold a plate {} s or slay its caster",
            num(pg, "left"),
            dfo_events::elite::run::EG_SILENCE_MS / 1000.0
        ),
        "engine" => format!("Hold the engine {}", ms(45_000.0 - num(pg, "hold"))),
        "orrery" if pg.get("st").is_some_and(Value::is_array) => {
            format!("Stones true: {} of 6 - fray {}", num(pg, "lit"), num(pg, "f"))
        }
        "quiet" => format!("The door opens in {}", ms(num(pg, "quiet"))),
        _ => String::new(),
    }
}

/// egHud.js stageLines: a stage's line and sub.
pub(super) fn stage_lines(e: &Value, spec: Option<&Spec>, now: f64) -> (String, String) {
    let su = num(e, "su");
    let left = if su > 0.0 { su - now } else { 0.0 };
    match e.get("sg").and_then(Value::as_str).unwrap_or("") {
        "wait" => (T::sealed(&ms(left)), "Gather your company.".into()),
        "arrive" => (
            "Gather on the arrival plate.".into(),
            if left > 0.0 { format!("The hall wakes in {}.", ms(left)) } else { String::new() },
        ),
        "trial" => {
            let obj = if spec.and_then(|s| s.variant.as_deref()) == Some("gauntlet") {
                "Silence each caster: stand on its plate, or slay it.".to_string()
            } else {
                eg_objective_of(spec.map(|s| s.kind.as_str()), spec.and_then(|s| s.variant.as_deref())).to_string()
            };
            let prog = eg_progress_text(&e["fight"]["pg"]);
            let court = spec.is_some_and(|s| s.kind == "court");
            let asleep = !arr(&e["fight"]["bodies"]).iter().any(|b| num(b, "role") == 0.0 && truthy(&b["ph"]));
            let woke = arr(&e["fight"]["says"]).iter().any(|s| s["w"] == "wake");
            let dc: Vec<(f64, f64)> =
                arr(&e["dc"]).iter().map(|d| (d[0].as_f64().unwrap_or(-1.0), d[1].as_f64().unwrap_or(0.0))).collect();
            let sub = if !prog.is_empty() {
                prog
            } else if court && asleep && !woke {
                "Step into the ring to wake its lord.".into()
            } else {
                eg_twist_shown(spec.and_then(|s| s.twist.as_deref()), &dc)
                    .and_then(eg_twist_name)
                    .unwrap_or("")
                    .to_string()
            };
            (obj, sub)
        }
        "closing" => (
            format!("{} Step through the door.", T::DOOR),
            if left > 0.0 { format!("{} in {}.", T::PULLED.replacen('.', "", 1), ms(left)) } else { String::new() },
        ),
        "rest" => (
            format!("{} - {}", T::redoubt(&num(e, "rd").to_string()), T::REST),
            if left > 0.0 {
                format!("{} in {} - or take the way home.", T::DESCEND.replacen('.', "", 1), ms(left))
            } else {
                String::new()
            },
        ),
        "end" => (T::ENDED.into(), String::new()),
        _ => (String::new(), String::new()),
    }
}

/// egHud.js egStakeText: a rest's stake from each Reliquary's circle.
pub fn eg_stake_text(rw: &Value) -> String {
    let ws: Vec<f64> = arr(rw).iter().filter_map(Value::as_f64).filter(|w| w.fract() == 0.0 && *w >= 1.0).collect();
    if ws.is_empty() {
        return String::new();
    }
    let valk = ws.iter().filter(|w| eg_valk_redoubt(**w)).count();
    let none: f64 = ws.iter().map(|w| (1.0 - EG_RELIQUARY_PANOPLY_X / eg_panoply_in(*w)).max(0.0)).product();
    let k = (1.0 / (1.0 - none).max(1e-9)).round();
    [
        format!("{} {}", ws.len(), if ws.len() == 1 { "Reliquary" } else { "Reliquaries" }),
        if valk > 0 { format!("{valk} Valkynaz") } else { String::new() },
        if k >= 2.0 { format!("a Panoply piece about 1 in {k}") } else { "a Panoply piece likely".into() },
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" - ")
}

/// egHud.js egNextCircleText: the beacon's words in a rest.
pub fn eg_next_circle_text(e: &Value) -> String {
    let h = num(e, "h");
    if !truthy(&e["b"]) || e["sg"] != "rest" || h <= 0.0 {
        return String::new();
    }
    let dec = decrees(&e["nx"]);
    let c = eg_circle_of_hall(h) + 1.0;
    let Some(key) = eg_boss_of(num(e, "seed"), c as i64) else { return String::new() };
    let sr: Vec<&str> = arr(&e["sr"]).iter().filter_map(Value::as_str).collect();
    let two = eg_strata_second(&sr, key, c);
    let card = |k: &str| {
        let (n, ep) = eg_lord_card(k);
        if ep.is_empty() {
            n.to_string()
        } else {
            format!("{n}, {ep}")
        }
    };
    let mut out = Vec::new();
    if !dec.is_empty() {
        out.push(format!("The next circle bears: {}.", dec.join(", ")));
    }
    out.push(format!("The next Court: {}{}.", card(key), two.map_or(String::new(), |t| format!(" - and {}", card(t)))));
    out.join(" ")
}

/// egHud.js egCompanyRows: each member's numeral, name and state.
pub fn eg_company_rows(co: &[Value]) -> String {
    co.iter()
        .map(|c| {
            let t = arr(c);
            let g = |i: usize| t.get(i).cloned().unwrap_or(Value::Null);
            let (alive, home, wit, forsaken) = (truthy(&g(3)), truthy(&g(4)), truthy(&g(6)), truthy(&g(7)));
            let state = if forsaken {
                " (forsaken)"
            } else if home {
                " - home"
            } else if wit {
                " - watching"
            } else if !alive {
                " - fallen"
            } else {
                ""
            };
            let crack = if alive && !home && g(9).as_f64() == Some(0.0) { " *" } else { "" };
            let n = g(2).as_u64().unwrap_or(0) as usize;
            let num = ROMAN.get(n).map_or(n.to_string(), |r| r.to_string());
            format!("{num} {}{crack}{state}", g(1).as_str().unwrap_or(""))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// egHud.js egHudModel: what the tracker says now, or None. `in_spire`: this screen stands in the breach's rooms.
pub fn eg_hud_model(e: &Value, me: Option<&str>, now: f64, in_spire: bool, witness: bool) -> Option<EgHud> {
    if !e.is_object() {
        return None;
    }
    if in_spire && truthy(&e["b"]) {
        let h = num(e, "h");
        let spec = spec_of(num(e, "seed"), h, num(e, "geo"), num(e, "egv"));
        let left = if num(e, "wk") > 0.0 { eg_count_at(e, now) } else { EG_COUNT_START_MS };
        let last_word = num(e, "op") + EG_LAST_WORD_MS - now;
        let (line, sub) = stage_lines(e, spec.as_ref(), now);
        let co: Vec<Value> = if num(e, "wk") > 0.0 {
            arr(&e["co"]).iter().filter(|c| c[5].as_f64() == Some(1.0)).cloned().collect()
        } else {
            arr(&e["co"]).to_vec()
        };
        let standing = eg_living_count(e);
        let held = num(e, "ca") <= 0.0;
        let seal = last_word < left;
        let shown = if seal { last_word } else { left };
        let ended = e["sg"] == "end";
        let count_cls = if ended {
            ""
        } else if held {
            "held"
        } else if shown < PULSE_MS {
            "pulse"
        } else if shown < LOW_MS {
            "low"
        } else if shown > GOLD_MS {
            "gold"
        } else {
            ""
        };
        let run = me.map(|m| eg_run_of_member(e, m));
        let run_line = run
            .as_ref()
            .map(|r| {
                let cants: Vec<&str> = arr(&r["cant"])
                    .iter()
                    .filter_map(|c| c.as_u64().and_then(|i| EG_CANTRIPS.get(i as usize)).map(|c| c.name))
                    .collect();
                let n = |k: &str| r[k].as_f64().unwrap_or(0.0);
                [
                    format!("Reliquaries {}", n("rel")),
                    format!("lumen {}", n("lumen")),
                    if n("shards") != 0.0 { format!("shards {}", n("shards")) } else { String::new() },
                    if n("tonics") != 0.0 { format!("tonics {}", n("tonics")) } else { String::new() },
                    if cants.is_empty() { String::new() } else { format!("Cantrips: {}", cants.join(", ")) },
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" - ")
            })
            .unwrap_or_default();
        let dec = decrees(&e["dc"]);
        let marks: Vec<String> = arr(&e["fight"]["mk"])
            .iter()
            .filter(|m| me.is_some() && m[0].as_str() == me && m[2].as_f64().unwrap_or(0.0) > now)
            .map(|m| {
                let name = m[1].as_u64().and_then(|i| MARK_NAMES.get(i as usize)).copied().unwrap_or("");
                format!("{name} {}s", ((m[2].as_f64().unwrap_or(0.0) - now) / 1000.0).ceil())
            })
            .collect();
        let mine = me.map(|m| eg_member_of(e, m)).filter(Value::is_object);
        let memento = me.and_then(|m| arr(&e["mm"]).iter().find(|q| q[0].as_str() == Some(m)));
        let c = eg_circle_of_hall(h);
        let wit_line = if witness || mine.as_ref().is_some_and(|m| truthy(&m["wit"])) {
            if mine.as_ref().is_some_and(|m| truthy(&m["recall"])) {
                match memento {
                    Some(q) => format!(
                        "Your Memento lies in Hall {}. You will be called back at Redoubt {c}.",
                        q[1].as_f64().unwrap_or(0.0)
                    ),
                    None => format!("You will be called back at Redoubt {c}."),
                }
            } else {
                format!("{} Forsaking leaves for good.", T::FALLEN)
            }
        } else {
            String::new()
        };
        let rest = e["sg"] == "rest";
        let rw = run.as_ref().map(|r| r["rw"].clone()).unwrap_or(Value::Null);
        let name = if truthy(&e["rh"]) { format!("{} - Rehearsal", T::NAME) } else { T::NAME.to_string() };
        return Some(EgHud {
            kicker: match &spec {
                Some(s) => format!("{name} - {}", EG_BANDS[s.band].name),
                None => name,
            },
            title: match &spec {
                Some(s) => format!("Circle {c} - Hall {}: {}", eg_slot_of_hall(h), s.name),
                None => "The Battlespire".into(),
            },
            count: if ended {
                String::new()
            } else {
                format!("{}{}{}", if held { "Held " } else { "" }, if seal { "Last word " } else { "" }, ms(shown))
            },
            count_cls: count_cls.into(),
            line: if wit_line.is_empty() { line } else { wit_line.clone() },
            sub: if !wit_line.is_empty() {
                String::new()
            } else if rest && !arr(&rw).is_empty() {
                format!("{}. {sub}", eg_stake_text(&rw))
            } else {
                sub
            },
            company: if co.len() > 1 {
                format!("{standing} of {} standing\n{}", co.len(), eg_company_rows(&co))
            } else {
                String::new()
            },
            run: run_line,
            dec: if rest {
                eg_next_circle_text(e)
            } else if dec.is_empty() {
                String::new()
            } else {
                format!("Decrees: {}", dec.join(", "))
            },
            mark: marks.join(" - "),
        });
    }
    // the call: a member of the company called, the breach not yet deep
    let c = e.get("call").filter(|c| c.is_object())?;
    let me = me?;
    if !arr(&c["co"]).iter().any(|r| r[0].as_str() == Some(me)) {
        return None;
    }
    let rec = BreachRec { opened_at: num(c, "op"), ..BreachRec::default() };
    let phase = eg_phase(&rec, now);
    if matches!(phase, "ended" | "deep" | "torn") {
        return None;
    }
    let t = eg_times(&rec);
    let opener = c["o"].as_str().filter(|o| !o.is_empty()).unwrap_or("Your company");
    let n = arr(&c["co"]).len();
    Some(EgHud {
        kicker: if truthy(&c["rh"]) { format!("{} - Rehearsal", T::NAME) } else { T::NAME.into() },
        title: if c["os"].as_str() == Some(me) { "Your breach is opening".into() } else { T::call(opener) },
        line: if phase == "open" { T::answer(&ms(t.admit_until - now)) } else { T::sealed(&ms(t.open_at - now)) },
        sub: if phase == "open" {
            "Answer the call to step through.".into()
        } else {
            "Gather your company. Answer the call once it opens.".into()
        },
        company: if n > 1 { format!("Company of {n}") } else { String::new() },
        ..EgHud::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_tracker_says_the_stage() {
        let e = json!({"b": "B", "seed": 7, "h": 2, "sg": "closing", "su": 10_000, "wk": 1, "ca": 1, "cl": 900_000,
            "op": 0, "co": [["me", "A", 1, 1, 0, 1], ["o", "B", 2, 0, 0, 1]], "dc": [[0, 2]], "ms": [], "mm": [],
            "fight": {"mk": [], "pg": {}, "bodies": [], "says": []}});
        let m = eg_hud_model(&e, Some("me"), 4_000.0, true, false).unwrap();
        assert!(m.title.starts_with("Circle 1 - Hall 2: "), "{}", m.title);
        assert_eq!(m.line, "The way down opens. Step through the door.");
        assert_eq!(m.sub, "The Spire pulls you down in 0:06.");
        assert_eq!(m.dec, "Decrees: Chained Blows II");
        assert!(m.company.starts_with("1 of 2 standing\nI A"));
        assert!(eg_hud_model(&e, Some("me"), 0.0, false, false).is_none());
        assert_eq!(eg_progress_text(&json!({"rifts": [1, 3]})), "Rifts 2 of 3 closed");
        assert_eq!(eg_stake_text(&json!([])), "");
    }
}
