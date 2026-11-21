//! A staff member's line menu, Iliac Hand's log lines and a few scene hosts' lines against the JS
//! (conformance/assets/scb_windows.mjs: src/scenes/chatSafetyHost.js, src/scenes/iliacTableGame.js, src/scenes/realmHomeHost.js, src/scenes/foragingWait.js,
//! src/scenes/guildHallPress.js). Skips when the fixture is missing.

use dfo_ui_social::chat_safety::{span_text, staff_line_acts};
use dfo_ui_social::iliac_lines::{
    iliac_event_line, iliac_online_line, iliac_online_refusal, iliac_temper_of, last_line_of, IliacEvent, IliacLast,
};
use dfo_ui_social::scene_words::{home_line_text, wait_line, GUILD_BANKER_SHUT};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_windows.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_windows)");
            None
        }
    }
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

#[test]
fn staff_menu_matches_the_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["staffMenu"].as_array().unwrap() {
        let g: Vec<&str> = c["glyphs"].as_array().unwrap().iter().map(s).collect();
        let want: Vec<&str> = c["acts"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(staff_line_acts(&g), want, "{c}");
    }
    assert_eq!(span_text(0), "For good");
    assert_eq!(span_text(2880), "2 days");
    assert_eq!(span_text(60), "1 hour");
}

fn event(e: &Value) -> IliacEvent {
    let truthy = |k: &str| matches!(&e[k], Value::Bool(true)) || e[k].as_f64().is_some_and(|n| n != 0.0);
    IliacEvent {
        t: s(&e["t"]).into(),
        seat: e["seat"].as_i64().or(e["p"].as_i64()).unwrap_or(-99),
        n: truthy("n"),
        turn: e["turn"].as_i64().unwrap_or(0),
        holdings: e["holdings"].as_array().map(|a| a.iter().map(|x| s(x).to_string()).collect()).unwrap_or_default(),
        for_keeps: truthy("forKeeps"),
        ranked: truthy("ranked"),
        idle: truthy("idle"),
        timeout: truthy("timeout"),
        name: e["name"].as_str().map(String::from),
        winner: e["winner"].as_i64().unwrap_or(0),
        how: e["how"].as_str().unwrap_or("").into(),
    }
}

#[test]
fn iliac_lines_match_the_js() {
    let Some(fx) = fixture() else { return };
    let il = &fx["iliac"];
    let names: Vec<&str> = il["names"].as_array().unwrap().iter().map(s).collect();
    for c in il["off"].as_array().unwrap() {
        assert_eq!(iliac_event_line(&event(&c["e"]), &names), s(&c["out"]), "{c}");
    }
    let on: Vec<Option<&str>> = il["onNames"].as_array().unwrap().iter().map(Value::as_str).collect();
    for c in il["on"].as_array().unwrap() {
        let got = iliac_online_line(&event(&c["e"]), &on, c["me"].as_i64().unwrap(), 3);
        assert_eq!(got, s(&c["out"]), "{c}");
    }
    for c in il["lasts"].as_array().unwrap() {
        let l = &c["l"];
        let last = (!l.is_null()).then(|| IliacLast {
            winner: l["winner"].as_i64(),
            how: l["how"].as_str().unwrap_or("").into(),
            names: l["names"]
                .as_array()
                .map(|a| a.iter().map(|n| n.as_str().map(String::from)).collect())
                .unwrap_or_default(),
        });
        assert_eq!(last_line_of(last.as_ref()).as_deref(), c["out"].as_str(), "{c}");
    }
    for c in il["tempers"].as_array().unwrap() {
        assert_eq!(iliac_temper_of(c["s"].as_i64().unwrap()), s(&c["out"]), "{c}");
    }
    for (k, v) in il["refusals"].as_object().unwrap() {
        assert_eq!(iliac_online_refusal(k), Some(s(v)), "{k}");
    }
}

#[test]
fn scene_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["homeLine"].as_array().unwrap() {
        // the JS's position must be a safe integer: 2.5 is no place
        let n = c["n"].as_f64().filter(|n| n.fract() == 0.0).map(|n| n as i64);
        assert_eq!(home_line_text(n), s(&c["out"]), "{c}");
    }
    for c in fx["waitLine"].as_array().unwrap() {
        assert_eq!(wait_line(s(&c["l"])), s(&c["out"]));
    }
    assert_eq!(GUILD_BANKER_SHUT, s(&fx["bankerShut"]));
}
