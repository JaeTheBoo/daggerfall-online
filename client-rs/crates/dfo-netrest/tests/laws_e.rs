//! The staff's commands and the Royal Tourney's fold and HUD held to the JS: every case of
//! `conformance/fixtures/netrest/laws_e.json`. A sequence case carries each step's JS answer and answers null when
//! every step matches.

mod common;
use common::{check, same, tagged};

use dfo_netrest::laws::{royal as rl, staff_commands as sc};
use serde_json::{json, Value};

const MIN_CASES: usize = 140;

fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn idx(o: Option<usize>) -> Value {
    o.map_or(json!(-1), |i| json!(i))
}

#[test]
fn laws_e() {
    check("laws_e.json", MIN_CASES, |name, a| match name {
        "sc.consts" => json!([sc::STAFF_GLYPHS, sc::STAFF_COMMANDS, sc::TP_MAP_W, sc::TP_MAP_H, sc::STAFF_HELP_LINES]),
        "sc.isStaff" => json!(sc::is_staff(&a[0])),
        "sc.parse" => match sc::parse_staff_command(a[0].as_str().unwrap_or(""), a[1] == true, a[2] == true) {
            None => Value::Null,
            Some(sc::StaffCommand::TpPlace(p)) => json!({"cmd": "tp", "place": p}),
            Some(sc::StaffCommand::TpPixel(x, y)) => json!({"cmd": "tp", "px": x, "py": y}),
            Some(sc::StaffCommand::TpPlayer(p)) => json!({"cmd": "tp", "player": p}),
            Some(sc::StaffCommand::Tpa(p)) => json!({"cmd": "tpa", "player": p}),
            Some(sc::StaffCommand::Toggle(c, on)) => json!({"cmd": c, "on": on}),
            Some(sc::StaffCommand::Plain(c)) => json!({"cmd": c}),
            Some(sc::StaffCommand::Relay(rest)) => json!({"relay": rest}),
            Some(sc::StaffCommand::Error(e)) => json!({"error": e}),
        },
        "sc.findPlace" => {
            idx(sc::find_place(a[0].as_array().map_or(&[][..], |v| v.as_slice()), a[1].as_str().unwrap_or("")))
        }
        "sc.findPlayer" => {
            idx(sc::find_player(a[0].as_array().map_or(&[][..], |v| v.as_slice()), a[1].as_str().unwrap_or("")))
        }
        "rl.consts" => json!([rl::ROYAL_HUD_ROWS, rl::ROYAL_LAST_SHOWN_MS]),
        "rl.seq" => {
            let t = &a[0];
            let tourney = rl::Tourney {
                seat: t["seat"].as_str().unwrap_or("").into(),
                prize: jn(&t["prize"]),
                ends_ms: t.get("endsMs").map(jn),
            };
            let name = |id: &str| match id {
                "p1" => "Aldo".to_string(),
                "7" => "Seven".into(),
                "12" => "Twelve".into(),
                _ => String::new(),
            };
            let mut s = rl::RoyalState::default();
            for step in a[1].as_array().into_iter().flatten() {
                let now = jn(&step[1]);
                rl::fold_royal(&mut s, &step[0], now);
                let h = rl::royal_hud_model(&s, &tourney, "me", now, step[2] == true, &name);
                let got = json!({"bar": h.bar, "sides": h.sides, "self": h.own, "card": null});
                if !same(&got, &step[3]) || !same(&json!(s.heard_at), &step[4]) {
                    return json!(["step", step, got, s.heard_at]);
                }
            }
            Value::Null
        }
        _ => panic!("unknown case {name}"),
    });
}
