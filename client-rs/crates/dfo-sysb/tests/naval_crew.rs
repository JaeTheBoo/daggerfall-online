//! The crew exchange against the JS: conformance/fixtures/sysb/naval_crew.json.

mod common;

use common::{check, f, num};
use dfo_sea::cargo::{Port, Town};
use dfo_sysb::naval::crew_trade::*;
use serde_json::{json, Value};

fn hands() -> Vec<Hand> {
    let h = |name: &str, role: &str, hall: bool, fights: f64, boardings: f64, prior: f64| Hand {
        name: name.into(),
        role: role.into(),
        hall,
        fights,
        boardings,
        prior,
    };
    vec![
        h("Ada", "Deckhand", false, 0.0, 0.0, 0.0),
        h("Bo", "First Mate", false, 9.0, 0.0, 0.0),
        h("Cy", "Gunner", true, 0.0, 0.0, 0.0),
        h("Di", "Deckhand", false, 3.0, 1.0, 0.0),
        h("Ed", "Deckhand", true, 0.0, 0.0, 0.0),
        h("Fa", "Bard", false, 0.0, 0.0, 4.0),
        h("Gi", "Deckhand", false, 3.0, 1.0, 0.0),
    ]
}
fn names(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

#[test]
fn naval_crew_matches_js() {
    let w = dfo_society::guild_words::English;
    let hs = hands();
    check("naval_crew.json", 600, |name, a| match name {
        "yardHandPrice" => num(yard_hand_price(f(&a[0]))),
        "crewPayMost" => num(crew_pay_most(f(&a[0]))),
        "crewRowOf" => {
            let p = &a[0];
            let port = Port {
                key: p["key"].as_str().unwrap().into(),
                crown: p.get("crown").and_then(Value::as_str).map(Into::into),
                ether: p.get("ether").and_then(Value::as_bool).unwrap_or(false),
            };
            let town = a[4].as_object().map(|o| Town { ask: f(&o["ask"]), pay: f(&o["pay"]) });
            let r = crew_row_of(&port, f(&a[1]), &a[2], f(&a[3]), town, f(&a[5])).unwrap();
            json!([r.id, num(r.sell), num(r.buy), num(r.sells), num(r.buys)])
        }
        "crewSpare" => {
            let aw = names(&a[2]);
            let (n, why) = crew_spare(f(&a[0]), f(&a[1]), &hs, &|s| aw.iter().any(|x| x == s), a[3].as_bool().unwrap());
            json!({ "n": num(n), "why": why.map(|y| spare_why_text(&w, y, &hs)) })
        }
        "signOffOrder" => {
            let aw = names(&a[0]);
            let o = sign_off_order(&hs, &|s| aw.iter().any(|x| x == s));
            json!(o.iter().map(|i| hs[*i].name.clone()).collect::<Vec<_>>())
        }
        "handsNamed" => json!(hands_named(&hs)),
        "crewRoom" => num(crew_room(f(&a[0]), f(&a[1]))),
        "bought" => json!(bought_text(&w, f(&a[0]), f(&a[1]))),
        "sold" => json!(sold_text(&w, f(&a[0]), f(&a[1]))),
        "short" => json!(short_text(&w, f(&a[0]))),
        "buyAt" => json!(buy_at_text(&w, f(&a[0]), f(&a[1]))),
        "sellAt" => json!(sell_at_text(&w, f(&a[0]), f(&a[1]))),
        "ashore" => json!(ashore_text(&w, a[0].as_str().unwrap())),
        "signedOn" => json!(signed_on_text(&w, a[0].as_str().unwrap())),
        "paidOff" => json!(paid_off_text(&w, a[0].as_str().unwrap())),
        "text" => json!(match a[0].as_str().unwrap() {
            "noneToday" => none_today_text(&w),
            "noneWanted" => none_wanted_text(&w),
            "full" => full_text(&w),
            "noCrew" => no_crew_text(&w),
            "crossed" => crossed_text(&w),
            "fighting" => fighting_text(&w),
            "lastMan" => last_man_text(&w),
            "charter" => charter_text(&w),
            "title" => title_text(&w),
            "noneToBuy" => none_to_buy_text(&w),
            _ => none_taken_text(&w),
        }),
        _ => panic!("unknown case {name}"),
    });
}
