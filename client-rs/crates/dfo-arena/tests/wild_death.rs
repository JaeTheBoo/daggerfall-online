//! Replays `fixtures/arena-wild/death.json` (the death record, its lines and the zone's words) and `foes.json`.
#[path = "wild_fx.rs"]
mod fx;

use dfo_arena::wild::store_lock::WildStoreLock;
use dfo_arena::wild::text as t;
use dfo_arena::wild::zone::{
    apply_wild_foe, wild_death_lines, wild_death_slain, wild_foe_loot, wild_pile_more, WildDeathState, WildFoe,
    WildHere,
};
use fx::{dec, f, fo, jf, load, so};
use serde_json::{json, Value};

#[test]
fn death_record_and_lines() {
    let d = load("death");
    let mut st = WildDeathState::default();
    let mut here = WildHere::default();
    let mut lock = WildStoreLock::default();
    for (i, s) in d["steps"].as_array().unwrap().iter().enumerate() {
        let step = &s["step"];
        match step["op"].as_str().unwrap() {
            "death" => {
                let dd = dec(&step["d"]);
                st.set(Some(&dd), step.get("lettersGold").map(dec).as_ref(), &here);
            }
            "here" => {
                here.set(step["on"].as_bool().unwrap(), fo(step.get("ring")).unwrap_or(0.0), so(step.get("kind")))
            }
            _ => {
                let fell = step.get("fell").cloned().filter(|v| !v.is_null());
                st.at_hand(fell, so(step.get("name")), &mut lock, f(&step["now"]));
            }
        }
        let got = st.death.as_ref().map_or(Value::Null, |x| fx::enc(&x.to_value()));
        assert_eq!(got, s["death"], "step {i} record");
        assert_eq!(json!(st.killed()), s["killed"], "step {i} killed");
        assert_eq!(st.fell().cloned().unwrap_or(Value::Null), s["fell"], "step {i} fell");
        assert_eq!(wild_death_slain(st.death.as_ref()), s["slain"], "step {i} slain");
        assert_eq!(json!(wild_death_lines(st.death.as_ref())), s["lines"], "step {i} lines");
        assert_eq!(json!(here.here), s["here"]);
        assert_eq!(json!(here.ring), s["ring"]);
        assert_eq!(json!(here.kind), s["kind"]);
    }
    // the hand's blow locked the store a minute past its fall
    assert!(lock.refusal(1000.0 + 60_000.0).is_some());
}

#[test]
fn texts() {
    let d = load("death");
    for (k, v) in d["texts"].as_object().unwrap() {
        assert_eq!(t::wild_text(k).as_deref(), v.as_str(), "{k}");
    }
    for (n, v) in d["fns"].as_object().unwrap() {
        let n: f64 = n.parse().unwrap();
        let got = json!({
            "strangerNear": t::stranger_near(n), "travelWait": t::travel_wait(n), "travelPoor": t::travel_poor(n),
            "travelPaid": t::travel_paid(n), "deathDrop": t::death_drop(n), "deathBurnt": t::death_burnt(n),
            "deathInsured": t::death_insured(n), "insuredSoon": t::insured_soon(n), "insureAct": t::insure_act(n),
            "insureDone": t::insure_done(n), "graceOn": t::grace_on(n), "graceKept": t::grace_kept(n),
            "storeLocked": t::store_locked(n), "policyGold": t::policy_gold(n), "policyLetter": t::policy_letter(n),
            "lastGold": t::last_gold(n), "lastLetter": t::last_letter(n), "deathLettersTenth": t::death_letters_tenth(n),
            "deathLetters": t::death_letters(n, n * 3.0),
            "deathLast": [t::death_last(Some("Ann"), n), t::death_last(None, n)],
            "heldNote": [t::held_note(Some("Ann"), Some("Helm"), n), t::held_note(None, None, n)],
        });
        assert_eq!(&got, v, "n = {n}");
    }
    for (nm, v) in d["named"].as_object().unwrap() {
        let name = match nm.as_str() {
            "null" => None,
            x => Some(x),
        };
        let got = json!({
            "deathAway": t::death_away(name), "deathSlain": t::death_slain(name), "deathPvp": t::death_pvp(name),
            "deathClaim": t::death_claim(name, Some("Helm")), "deathClaim0": t::death_claim(name, None),
            "deathHeld": t::death_held(name, Some("Helm")), "deathHeld0": t::death_held(name, Some("")),
            "heldBack": t::held_back(name), "heldTaken": t::held_taken(name, Some("Helm")),
            "heldTaken0": t::held_taken(name, None), "remainsName": t::remains_name(name),
            "picked": t::picked(name, "Helm"), "chosen": t::chosen(name, "Helm"), "lostPiece": t::lost_piece(name, "Helm"),
            "collected": t::collected(name.unwrap_or("Helm")),
        });
        assert_eq!(&got, v, "name {nm}");
    }
    let m = &d["misc"];
    assert_eq!(t::death_kept(), m["deathKept"]);
    assert_eq!(t::collect_late(), m["collectLate"]);
    assert_eq!(t::burnt_late(), m["burntLate"]);
    assert_eq!(t::insured_line(), m["insuredLine"]);
    assert_eq!(t::insure_in_zone(), m["insureInZone"]);
    assert_eq!(t::insure_offline(), m["insureOffline"]);
    assert_eq!(t::death_shield(), m["deathShield"]);
    assert_eq!(t::grace_off(), m["graceOff"]);
    for (k, v) in d["ether"].as_object().unwrap() {
        assert_eq!(t::ether_text(k).as_deref(), v.as_str(), "ether {k}");
    }
    for (kind, v) in d["words"].as_object().unwrap() {
        let kind = if kind == "null" { None } else { Some(kind.as_str()) };
        assert_eq!(t::zone_name(kind), v["name"], "{kind:?}");
        let rings: Vec<String> = [1.0, 2.0, 3.0, 4.0, 7.0].iter().map(|r| t::zone_ring_name(*r, kind)).collect();
        assert_eq!(json!(rings), v["rings"], "{kind:?}");
        for k in [
            "enter",
            "leave",
            "chipTip",
            "deathHold",
            "walkInto",
            "quiet",
            "truce",
            "dropLate",
            "unstuckOut",
            "revenantOne",
        ] {
            assert_eq!(t::zone_word(k, kind).as_deref(), v[k].as_str(), "{kind:?} {k}");
        }
    }
    for w in d["ways"].as_array().unwrap() {
        assert_eq!(t::ether_way_word(w[0].as_str()), w[1], "{}", w[0]);
    }
    for (k, v) in d["safe"].as_object().unwrap() {
        assert_eq!(t::zone_safe_text(k), v.as_str(), "safe {k}");
    }
}

fn foe_of(v: &Value) -> WildFoe {
    WildFoe {
        wild_foe: v.get("wildFoe") == Some(&json!(true)),
        wild_ring: fo(v.get("wildRing")),
        wild_tier_mult: fo(v.get("wildTierMult")),
        max_health: fo(v.get("maxHealth")),
        health: fo(v.get("health")),
        health_mult: fo(v.get("healthMult")),
        damage_scale: fo(v.get("damageScale")),
    }
}

#[test]
fn foes_and_piles() {
    let d = load("foes");
    for c in d["foes"].as_array().unwrap() {
        let mut e = foe_of(&c["e"]);
        let o = &c["opts"];
        let own = o.get("own").and_then(Value::as_bool).unwrap_or(true);
        let ring = fo(o.get("ring")).unwrap_or(4.0);
        let ok = apply_wild_foe(&mut e, own, ring);
        assert_eq!(json!(ok), c["ok"], "{c}");
        assert_eq!(e, foe_of(&c["after"]), "{c}");
        assert_eq!(jf(wild_foe_loot(&e)), c["loot"], "{c}");
    }
    for p in d["piles"].as_array().unwrap() {
        let seq: Vec<f64> = p["seq"].as_array().unwrap().iter().map(f).collect();
        let mut i = 0;
        let mut rand = || {
            i += 1;
            seq[i - 1]
        };
        let mut items = vec![1];
        wild_pile_more(&mut items, || Some(vec![2, 3]), f(&p["ring"]), &mut rand);
        assert_eq!(json!(items.len()), p["n"], "{p}");
        assert_eq!(json!(i), p["used"], "{p}");
    }
}
