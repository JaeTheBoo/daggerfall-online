//! The street's stir against the JS: every case in conformance/fixtures/society_stir.
//! Run `node conformance/society_stir.fixture.mjs` in client-rs first (the fixtures are written by the JS, not kept in
//! git).

use dfo_society::lw_stir::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn must(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/society_stir").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|_| {
        panic!("{name} missing: run `node conformance/society_stir.fixture.mjs` in client-rs first")
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the name of one JSON cannot carry.
fn n(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        v => v.as_f64().unwrap_or_else(|| panic!("not a number: {v}")),
    }
}

fn on(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

fn st(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("not a string: {v}"))
}

fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}"))
}

/// A number as the fixture writes it: finite as JSON's, else its name.
fn jn(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else {
        json!(dfo_sheet::js::number_to_string(x))
    }
}

/// Two JSON values equal as the JS sees them: numbers by value, bit for bit.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn check(got: &Value, want: &Value, what: &str) {
    assert!(same(got, want), "{what}\n got {got}\nwant {want}");
}

fn who_of(r: &Value) -> StirWho {
    let r = arr(r);
    StirWho {
        id: st(&r[0]).to_string(),
        name: st(&r[1]).to_string(),
        job: st(&r[2]).to_string(),
        town: on(&r[3]),
        guard: r[4].as_bool().unwrap(),
        drink: on(&r[5]),
        work: on(&r[6]),
    }
}

fn stay_of(r: &Value) -> SpotStay {
    let r = arr(r);
    SpotStay {
        who: who_of(&r[0]),
        kind: st(&r[1]).to_string(),
        t0: n(&r[2]),
        t1: n(&r[3]),
        duty: r[4].as_bool().unwrap(),
        pair: on(&r[5]),
    }
}

fn inc_row(inc: &Incident) -> Value {
    json!({
        "kind": inc.kind,
        "spot": inc.spot,
        "members": inc.members.iter().map(|m| m.id.clone()).collect::<Vec<_>>(),
        "anchor": inc.anchor,
        "guard": inc.guard.as_ref().map(|g| g.id.clone()),
        "mood": inc.mood,
        "script": inc.script.iter().map(|l| format!("{}{}{}", l.by, if l.loud { '!' } else { '.' }, l.text)).collect::<Vec<_>>(),
        "seed": inc.seed,
        "round": inc.round,
        "t0": inc.t0,
        "from": inc.from,
        "end": inc.end,
        "loudFrom": jn(inc.loud_from),
        "god": inc.god,
    })
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(st).collect())
}

#[test]
fn spot_incidents_lines_and_runs() {
    let f = must("incidents.json");
    let ctx_rows = arr(&f["ctxs"]);
    let places: Vec<Vec<&str>> = ctx_rows.iter().map(|c| strs(&c["places"])).collect();
    let ctxs: Vec<StirCtx> = ctx_rows
        .iter()
        .zip(&places)
        .map(|(c, p)| StirCtx {
            town: c["town"].as_str(),
            region: c["region"].as_str(),
            places: p,
            home: c["home"].as_str(),
        })
        .collect();
    let (mut incs, mut lines, mut runs) = (0, 0, 0);
    for (i, c) in arr(&f["cases"]).iter().enumerate() {
        let stays: Vec<SpotStay> = arr(&c["stays"]).iter().map(stay_of).collect();
        let spot = c["spot"].as_array().map(|s| SpotDoor { building: on(&s[0]), god: s[1].as_str().map(String::from) });
        let line_min = n(&c["lineMin"]);
        let per_s = n(&c["perS"]);
        let got = spot_incidents(
            st(&c["spotKey"]),
            &stays,
            n(&c["day"]),
            n(&c["mapId"]),
            line_min,
            per_s,
            spot.as_ref(),
            c["antics"].as_bool().unwrap(),
        );
        let rows: Vec<Value> = got.iter().map(inc_row).collect();
        check(&json!(rows), &c["want"], &format!("case {i}: spotIncidents"));
        incs += got.len();
        let mut ls = arr(&c["lines"]).iter();
        let mut rs = arr(&c["runs"]).iter();
        for inc in &got {
            for _ in 0..4 {
                let l = arr(ls.next().unwrap());
                let t = n(&l[0]);
                let ctx = &ctxs[l[1].as_u64().unwrap() as usize];
                let said = stir_line(inc, t, line_min, ctx).map(|s| json!([s.who.id, s.text, s.loud, s.index]));
                check(&json!([t, l[1], said, stir_loud(inc, t)]), &json!(l), &format!("case {i}: stirLine"));
                lines += 1;
            }
            if inc.kind == "cutpurse" {
                for _ in 0..4 {
                    let r = arr(rs.next().unwrap());
                    let run = cutpurse_run(inc, n(&r[0]), per_s, n(&r[1]), n(&r[2]))
                        .map(|x| json!([x.thief, x.guard, x.running]));
                    check(&json!([r[0], r[1], r[2], run]), &json!(r), &format!("case {i}: cutpurseRun"));
                    runs += 1;
                }
            }
        }
    }
    assert!(incs > 300 && lines > 1000 && runs > 0, "{incs} incidents, {lines} lines, {runs} runs");
}

#[test]
fn gate_word_humour_and_hands() {
    let f = must("people.json");
    assert_eq!(gate_lines() as f64, n(&f["gateLines"]));
    assert_eq!(plea_unnamed().len() as f64, n(&f["pleaUnnamed"]));
    for g in arr(&f["gate"]) {
        let g = arr(g);
        let w = gate_word(st(&g[0]), n(&g[1]), n(&g[2]), n(&g[3])).map(|w| json!([w.halt, w.round]));
        check(&json!(w), &g[4], &format!("gateWord {g:?}"));
    }
    for c in arr(&f["who"]) {
        let c = arr(c);
        let who = who_of(&c[0]);
        let got = json!([humour_of(&who, n(&c[1])), light_fingered(&who), stranger_of(&who, 1234.0)]);
        check(&got, &json!(c[2..]), &format!("who {}", who.id));
    }
}

#[test]
fn small_voices() {
    let f = must("voices.json");
    let ctx_rows = arr(&f["ctxs"]);
    let places: Vec<Vec<&str>> = ctx_rows.iter().map(|c| strs(&c["places"])).collect();
    let ctxs: Vec<VoiceCtx> = ctx_rows
        .iter()
        .zip(&places)
        .map(|(c, p)| VoiceCtx { town: c["town"].as_str(), weather: c["weather"].as_str(), places: p })
        .collect();
    let mut said = 0;
    for (i, c) in arr(&f["cases"]).iter().enumerate() {
        let c = arr(c);
        let who = who_of(&c[0]);
        let e = c[1].as_array().map(|e| VoiceEntry { kind: st(&e[0]), duty: e[1].as_bool().unwrap(), pair: on(&e[2]) });
        let tavern = c[5].as_bool().unwrap();
        let v = small_voice(&who, e.as_ref(), n(&c[2]), n(&c[3]), &ctxs[c[4].as_u64().unwrap() as usize], || tavern)
            .map(|v| json!([v.text, v.kind]));
        said += usize::from(v.is_some());
        check(&json!(v), &c[6], &format!("voice case {i}"));
    }
    assert!(said > 50, "{said} voices");
}
