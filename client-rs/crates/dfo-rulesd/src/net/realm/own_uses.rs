//! How a character's home takes a batch of skill uses into its owned copy (src/net/realm/ownUses.js), and the one event
//! applied to the copy (src/net/realm/ownedFields.js applyOwn, which dfo-rulesc left waiting on skillUseGain). The home paces every
//! striker's swings again on one bank, and weighs each relay credit as the page's skillUseGain does. Both are the
//! home's: the page reads the copy the home answers.

use std::collections::BTreeMap;

use dfo_netrest::laws::referee::{draw_swing_credits, home_swing_bank, SwingBank, SWING_PAIR_FLOOR_S};
use dfo_rulesc::net::realm::{own_read::own_read_takes, owned_fields as of};
use serde_json::{json, Map, Value};

use crate::systems::skills::{challenge_tier, skill_use_gain, Spam, UseTally};

const CRITICAL_STRIKE: f64 = 34.0;
const SWING_IDS: [f64; 7] = [28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0];

fn finite(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(f64::is_finite)
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.trunc() == *x && x.abs() <= 9007199254740991.0)
}

/// `ownTallyOf(own)`: the copy's tallies, made whole (a full swing bank) when it has none in shape.
pub fn own_tally_of(own: &mut Value) -> &mut Value {
    let t = own.get("tally");
    let ok = t.is_some_and(|t| {
        t.is_object()
            && t.get("swing").is_some_and(Value::is_object)
            && finite(t.get("swing").and_then(|s| s.get("n")))
            && finite(t.get("swing").and_then(|s| s.get("at")))
            && t.get("spam").is_some_and(Value::is_object)
            && t.get("frac").is_some_and(Value::is_array)
    });
    if !ok {
        own["tally"] = json!({ "swing": { "n": home_swing_bank(), "at": 0 }, "spam": {}, "frac": [] });
    }
    &mut own["tally"]
}

fn tally_in(t: &Value) -> UseTally {
    let frac = t["frac"].as_array().map(|a| a.iter().map(Value::as_f64).collect());
    let mut spam = BTreeMap::new();
    for (k, v) in t["spam"].as_object().into_iter().flatten() {
        if let (Ok(i), Some(v_), Some(at)) =
            (k.parse::<usize>(), v.get("v").and_then(Value::as_f64), v.get("at").and_then(Value::as_f64))
        {
            spam.insert(i, Spam { v: v_, at });
        }
    }
    UseTally { frac, spam, ..Default::default() }
}

fn tally_out(t: &mut Value, u: &UseTally) {
    if let Some(f) = &u.frac {
        t["frac"] = Value::Array(f.iter().map(|x| x.map_or(Value::Null, Value::from)).collect());
    }
    if let Some(m) = t["spam"].as_object_mut() {
        for (k, s) in &u.spam {
            m.insert(k.to_string(), json!({ "v": s.v, "at": s.at }));
        }
    }
}

/// One use of `skill` a relay credit on a target of level `lv` earns, at `m` (`weighed`).
fn weighed(own: &Value, u: &mut UseTally, skill: f64, lv: f64, m: f64) -> f64 {
    let skills = own.get("skills");
    let view = json!({
        "skills": skills.and_then(|s| s.get("val")).cloned().unwrap_or(Value::Null),
        "masteredSkills": skills.and_then(|s| s.get("ma")).filter(|v| !v.is_null()).cloned().unwrap_or(json!([])),
        "_online": true,
    });
    let e: dfo_sheet::Character = serde_json::from_value(view).unwrap_or_default();
    u.challenge = Some((challenge_tier(lv), m));
    if !(skill >= 0.0) || skill.trunc() != skill {
        return 0.0;
    }
    skill_use_gain(&e, u, skill as usize, 1.0, false, m)
}

fn add_use(u: &mut Map<String, Value>, skill: f64, n: f64) {
    let k = dfo_rulesc::js::number_to_string(skill);
    let had = u.get(&k).and_then(Value::as_f64).unwrap_or(0.0);
    u.insert(k, Value::from(had + n));
}

/// `ownUsesOf(own, ev, nowMs)`: the uses one valid use event adds, drawn from the copy's bank and weighed.
pub fn own_uses_of(own: &mut Value, ev: &Value, now_ms: f64) -> Map<String, Value> {
    let Some(m) = safe_int(ev.get("m")) else {
        return ev.get("u").and_then(Value::as_object).cloned().unwrap_or_default();
    };
    let m = m.min(now_ms);
    own_tally_of(own);
    let mut bank = SwingBank {
        n: own["tally"]["swing"]["n"].as_f64().unwrap_or(0.0),
        at: own["tally"]["swing"]["at"].as_f64().unwrap_or(0.0),
    };
    let mut tally = tally_in(&own["tally"]);
    let mut u = Map::new();
    let (c, x) = (ev.get("c").and_then(Value::as_array), ev.get("x").and_then(Value::as_array));
    if c.is_some() || x.is_some() {
        let got =
            c.map_or(0.0, |c| draw_swing_credits(&mut bank, m, c.len() as f64, SWING_PAIR_FLOOR_S, home_swing_bank()));
        let pair = |p: &Value| (p.get(0).and_then(Value::as_f64), p.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN));
        for p in c.into_iter().flatten().take(got as usize) {
            let (s, lv) = pair(p);
            let s = s.unwrap_or(f64::NAN);
            let skills: &[f64] = if s >= 0.0 { &[s, CRITICAL_STRIKE] } else { &[CRITICAL_STRIKE] };
            for &skill in skills {
                let n = weighed(own, &mut tally, skill, lv, m);
                if n > 0.0 {
                    add_use(&mut u, skill, n);
                }
            }
        }
        for p in x.into_iter().flatten() {
            let (skill, lv) = pair(p);
            let skill = skill.unwrap_or(f64::NAN);
            let n = weighed(own, &mut tally, skill, lv, m);
            if n > 0.0 {
                add_use(&mut u, skill, n);
            }
        }
    } else {
        let sw = safe_int(ev.get("sw")).unwrap_or(0.0);
        let got =
            if sw > 0.0 { draw_swing_credits(&mut bank, m, sw, SWING_PAIR_FLOOR_S, home_swing_bank()) } else { 0.0 };
        for (s, n) in ev.get("u").and_then(Value::as_object).into_iter().flatten() {
            let n = n.as_f64().unwrap_or(f64::NAN);
            let swing = s.parse::<f64>().is_ok_and(|s| SWING_IDS.contains(&s));
            let k = if got < sw && swing { (n * got / sw).floor() } else { n };
            if k > 0.0 {
                u.insert(s.clone(), Value::from(k));
            }
        }
    }
    let t = &mut own["tally"];
    t["swing"] = json!({ "n": bank.n, "at": bank.at });
    tally_out(t, &tally);
    u
}

/// `weighedRight(read, ev)`: a use event with only the skills weighed at what `read` held when it was sent.
fn weighed_right(read: &mut Value, ev: &Value) -> Value {
    let Some(w) = ev.get("w").filter(|w| w.is_object()) else { return ev.clone() };
    let Some(all) = ev.get("u").and_then(Value::as_object) else { return ev.clone() };
    let u: Map<String, Value> = all
        .iter()
        .filter(|(s, _)| {
            let n = dfo_rulesc::js::string_to_number(s);
            own_read_takes(Some(read), n, w.get(s.as_str()), ev.get("m"))
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if u.len() == all.len() {
        return ev.clone();
    }
    let mut e = ev.clone();
    e["u"] = Value::Object(u);
    e
}

/// `applyOwn(own, ev, nowMs, read)`: one event applied to the copy in place; the groups it changed.
pub fn apply_own(own: &mut Value, ev: &Value, now_ms: f64, read: Option<&mut Value>) -> Vec<&'static str> {
    if !of::own_event_valid(Some(ev)) {
        return Vec::new();
    }
    let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    match ev.get("k").and_then(Value::as_str) {
        Some("loot") => match ev.get("item").filter(|i| !i.is_null()) {
            None => {
                own["gold"]["c"] = Value::from(num(&own["gold"]["c"]) + num(&ev["gold"]));
                vec!["gold"]
            }
            Some(item) => {
                let k = of::piece_key_of(item);
                let had = own["items"].get(&k).map_or(0.0, num);
                own["items"][k.as_str()] = Value::from(had + of::piece_count_of(item));
                vec!["items"]
            }
        },
        Some("use") => {
            let ev = match read {
                Some(r) => weighed_right(r, ev),
                None => ev.clone(),
            };
            for (s, n) in own_uses_of(own, &ev, now_ms) {
                let Ok(i) = s.parse::<usize>() else { continue };
                let Some(uses) = own["skills"]["uses"].as_array_mut() else { continue };
                while uses.len() <= i {
                    uses.push(Value::from(0));
                }
                uses[i] = Value::from(num(&uses[i]) + num(&n));
            }
            vec!["skills"]
        }
        Some("kill") if ev.get("as").and_then(Value::as_f64) == Some(1.0) => Vec::new(),
        Some("kill") => {
            let add = if ev.get("nb").and_then(Value::as_f64) == Some(1.0) { 0.0 } else { 1.0 };
            own["seen"]["kills"] = Value::from(num(&own["seen"]["kills"]) + add);
            Vec::new()
        }
        Some("death") => {
            own["seen"]["deaths"] = Value::from(num(&own["seen"]["deaths"]) + 1.0);
            Vec::new()
        }
        _ => Vec::new(),
    }
}
