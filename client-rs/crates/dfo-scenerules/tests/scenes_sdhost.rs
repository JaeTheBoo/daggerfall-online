//! The Hollow host's heard records and owed lines against the JS: conformance/fixtures/scenerules/scenes_sdhost.json.

mod common;

use common::{check, f};
use dfo_events::super_dungeon::law::{sd_phase, SdRecord};
use dfo_scenerules::scenes::super_dungeon::sd_host::*;
use serde_json::{json, Value};

fn host(s: &Value) -> Value {
    let ready_at = f(&s["readyAt"]);
    let province = s["province"].as_str().unwrap_or("").to_string();
    let region = |r: f64| if r == 17.0 { "Daggerfall".to_string() } else { String::new() };
    let mut h = SdHeard::default();
    let mut hour_said = 0.0;
    let mut out = Vec::new();
    for op in s["ops"].as_array().unwrap() {
        let mut says = Vec::new();
        if op[0] == "heard" {
            h.heard(&op[1], f(&op[2]));
        } else {
            let t = f(&op[1]);
            let read = |_: &Value| if t >= ready_at { HollowRead::None } else { HollowRead::Pending };
            says.extend(h.say_owed(t, &mut { read }, &region, &province));
            let rec = h.record().cloned();
            let typed: Option<SdRecord> = rec.clone().and_then(|r| serde_json::from_value(r).ok());
            let phase = sd_phase(typed.as_ref(), t).to_string();
            if sd_hour_due(&phase, rec.as_ref(), hour_said, t) {
                let hh = read(&Value::Null);
                if hh != HollowRead::Pending {
                    hour_said = f(&rec.as_ref().unwrap()["s"]);
                    let r = region(f(&rec.as_ref().unwrap()["r"]));
                    says.push(sd_hour_text(&hh, &r, &province));
                }
            }
        }
        out.push(json!({ "says": says, "record": h.record() }));
    }
    Value::Array(out)
}

#[test]
fn scenes_sdhost_matches_js() {
    check("scenes_sdhost.json", 18, |name, a| match name {
        "sdFadeReadout" => json!(sd_fade_readout(f(&a[0]), a[1] == json!(true))),
        "sdHost" => host(&a[0]),
        _ => panic!("no case {name}"),
    });
}

#[test]
fn cast_out_latch_and_found_send() {
    let mut l = CastOutLatch::default();
    assert!(l.again(5.0, 0.0));
    l.acted(5.0, 100.0);
    assert!(!l.again(5.0, 2099.0));
    assert!(l.again(5.0, 2100.0));
    assert!(l.again(6.0, 101.0));
    l.stay_over();
    assert!(l.again(5.0, 101.0));
    let door = Some([0.0, 0.0, 0.0]);
    assert_eq!(
        sd_found_send(0.0, "12,-7", (0.0, f64::NEG_INFINITY), 3.0, door, Some([25.0, 9.0, 0.0])),
        Some((12.0, -7.0))
    );
    assert_eq!(sd_found_send(0.0, "12,-7", (0.0, f64::NEG_INFINITY), 3.0, door, Some([25.1, 0.0, 0.0])), None);
    assert_eq!(sd_found_send(14_999.0, "1,2", (3.0, 0.0), 3.0, door, door), None);
    assert_eq!(sd_found_send(15_000.0, "1,2", (3.0, 0.0), 3.0, door, door), Some((1.0, 2.0)));
    assert!(is_hollow(Some(&json!({ "superTier": true, "sdSlot": 4 }))));
    assert!(!is_hollow(Some(&json!({ "superTier": true, "sdSlot": 4.5 }))));
}
