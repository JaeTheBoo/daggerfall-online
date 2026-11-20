//! Courting, the wedding and the deeds against the JS: what the member may say, what each courtship step changes,
//! the weddings to a resident and to another player, the child a marriage brings, and every line said.

#[path = "legacy_util.rs"]
mod util;

use dfo_tail::legacy::deeds::{self as cd, text as dt};
use dfo_tail::legacy::family::{self as f, Birth};
use dfo_tail::legacy::jsv::{self, g, Value};
use dfo_tail::legacy::marriage::{self as m, text as mt};
use serde_json::json;
use util::{cases, dec, fx, same, Replay};

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|x| !x.is_null())
}

fn ix(i: Option<usize>) -> Value {
    i.map_or(Value::Null, |i| json!(i))
}

#[test]
fn courting_and_weddings() {
    for (i, c) in cases("marriage").iter().enumerate() {
        let at = |k: &str| format!("{k} {i}");
        let fam = &c["fam"];
        let mi = c["mi"].as_u64().unwrap() as usize;
        let res = &c["res"];
        let rid = res["id"].as_str().unwrap();
        let court_in = &c["courtIn"];
        let regard = dec(&c["regard"]);
        same(&json!(m::topics_for(court_in, Some(mi), res, regard)), &c["topics"], &at("topicsFor"));
        same(&json!(cd::deeds_for(court_in, Some(mi), res)), &c["deeds"], &at("deedsFor"));

        let mut member = court_in["people"][mi].clone();
        same(&m::court(&mut member, res, &c["o"]), &c["courted"], &at("court"));
        same(&member, &c["courtOut"], &at("court's member"));

        let mut member = court_in["people"][mi].clone();
        let deed = c["deed"].as_str();
        same(
            &m::warm_courtship(&mut member, rid, Some(&c["n"]), deed, Some(&c["dday"])),
            &c["warmed"],
            &at("warmCourtship"),
        );
        same(&member, &c["warmOut"], &at("warmCourtship's member"));

        let mut member = court_in["people"][mi].clone();
        assert_eq!(json!(m::propose(&mut member, rid)), c["proposed"], "{}", at("propose"));
        same(&member, &c["propOut"], &at("propose's member"));
        let b = m::betrothal_of(&member).map_or(Value::Null, |(id, c)| json!([id, c]));
        same(&b, &c["betrothal"], &at("betrothalOf"));

        let mut wed = fam.clone();
        let spouse = m::wed(&mut wed, mi, res, json!(55), c["takeName"] == json!(true));
        same(&wed, &c["wedOut"], &at("wed"));
        assert_eq!(ix(spouse), c["spouse"], "{}", at("wed's spouse"));

        let mut wedp = fam.clone();
        let ps = m::wed_player(&mut wedp, mi, &c["card"], &c["sidIn"], json!(66));
        same(&wedp, &c["wedP"], &at("wedPlayer"));
        assert_eq!(json!(ps), c["pspouse"]);
        let us = m::union_spouse(&wedp, &c["sid"]).map_or(json!(-1), |i| json!(i));
        assert_eq!(us, c["unionSpouse"], "{}", at("unionSpouse"));

        let mut lost = wedp.clone();
        let last = jsv::list(Some(&lost), "people").len().checked_sub(1);
        assert_eq!(json!(m::player_spouse_lost(&mut lost, last, json!(70), c["why"].as_str().unwrap())), c["lostOk"]);
        same(&lost, &c["lost"], &at("playerSpouseLost"));

        let mut step = c["stepIn"].clone();
        let mut rng = f::family_rng(dec(&c["seed"]));
        let mut banks = Replay::new(&c["stepNames"]);
        let child = m::child_step(
            &mut step,
            mi,
            dec(&c["day"]),
            &mut Birth { rng: &mut rng, banks: &mut banks, at: json!(88), settings: Some(&c["settings"]) },
        );
        banks.done();
        same(&step, &c["step"], &at("childStep"));
        assert_eq!(ix(child), c["child"], "{}", at("childStep's child"));

        let mut member = court_in["people"][mi].clone();
        m::forget_courtship(&mut member, rid);
        same(&member, &c["forget"], &at("forgetCourtship"));

        let other = &fam["people"][c["other"].as_u64().unwrap() as usize];
        assert_eq!(
            json!(m::children_together(fam, &fam["people"][mi], other)),
            c["together"],
            "{}",
            at("childrenTogether")
        );
        assert_eq!(ix(m::spouse_of(fam, mi)), c["spouseOf"], "{}", at("spouseOf"));
        assert_eq!(json!(m::resident_in_house(fam, Some(&res["id"]))), c["inHouse"], "{}", at("residentInHouse"));
        assert_eq!(json!(m::betrothed_elsewhere(court_in, mi, rid)), c["elsewhere"], "{}", at("betrothedElsewhere"));
        assert_eq!(json!(m::courtable(Some(res))), c["courtable"], "{}", at("courtable"));
        let courtship = g(g(Some(&court_in["people"][mi]), "courting"), rid);
        assert_eq!(json!(m::deed_done_on(courtship, "kiss", 4.0)), c["done"], "{}", at("deedDoneOn"));
    }
}

#[test]
fn court_gain() {
    for c in cases("gain") {
        assert_eq!(jsv::num(m::court_gain(opt(&c[0]))), c[1], "courtGain {}", c[0]);
    }
}

#[test]
fn words() {
    let w = &fx()["words"];
    for c in w["split"].as_array().unwrap() {
        let (a, b) = m::split_name(Some(&c[0]));
        assert_eq!(json!([a, b]), c[1]);
    }
    for c in w["day"].as_array().unwrap() {
        assert_eq!(jsv::num(m::day_of(Some(&c[0]))), c[1], "dayOf {}", c[0]);
    }
    let tones = [json!(0), json!(1), json!(2), json!(5), json!(-1)];
    for c in w["labels"].as_array().unwrap() {
        let t = c[0].as_str().unwrap();
        assert_eq!(json!(m::topic_label(t)), c[1]);
        let mut q: Vec<&str> = tones.iter().map(|x| m::topic_question(t, Some(x))).collect();
        q.push(m::topic_question(t, None));
        assert_eq!(json!(q), c[2], "topicQuestion {t}");
    }
    for c in w["courted"].as_array().unwrap() {
        assert_eq!(json!(mt::courted("Ysa", dec(&c[0]))), c[1]);
    }
    let t = &w["texts"];
    let family = [0, 1, 2, 6, 7].map(mt::family);
    let wed = ["of Sentinel", "", "Hlaalu"].map(|h| mt::wed("Ysa", Some(&json!(h))));
    let ours = json!({
        "again": mt::again("Ysa"),
        "cooled": mt::cooled("Ysa"),
        "accepted": [mt::accepted("Ysa", "Wayrest"), mt::accepted("Ysa", "")],
        "wedding": [mt::wedding("Wayrest"), mt::wedding("")],
        "family": family,
        "ask": mt::ask("Ysa"),
        "wed": wed,
        "child": mt::child("A B", "C"),
        "lost": mt::lost("Ysa"),
        "wedPlayer": mt::wed_player("Ysa"),
        "gone": mt::gone("Ysa"),
        "childLine": [
            m::child_line(&json!({ "given": "A", "surname": "B" }), &json!({ "given": "C" })),
            m::child_line(&json!({ "given": "A", "surname": "" }), &json!({ "given": "C" })),
        ],
    });
    same(&ours, t, "MARRIAGE_TEXT");

    let dtones = [json!(0), json!(1), json!(2), json!(9)];
    for c in w["deedLabels"].as_array().unwrap() {
        let k = c[0].as_str().unwrap();
        assert_eq!(json!(cd::deed_label(k)), c[1]);
        let mut q: Vec<&str> = dtones.iter().map(|x| cd::deed_question(k, Some(x))).collect();
        q.push(cd::deed_question(k, None));
        assert_eq!(json!(q), c[2], "deedQuestion {k}");
        let a: Vec<Value> = [1.0, 0.0, -1.0]
            .iter()
            .map(|&t| json!([jsv::num(cd::deed_affection(k, t)), jsv::num(cd::deed_regard(k, t))]))
            .collect();
        assert_eq!(json!(a), c[3], "deed gains {k}");
    }
    for c in w["refusals"].as_array().unwrap() {
        let o = &c[1];
        let regard = if o["regard"].is_null() { f64::NAN } else { dec(&o["regard"]) };
        let r = cd::deed_refusal(c[0].as_str().unwrap(), regard, opt(&o["courtship"]), o["spouse"] == json!(true));
        assert_eq!(json!(r), c[2], "deedRefusal {c}");
    }
    for c in w["tallies"].as_array().unwrap() {
        let o = &c[0];
        let aff = o.get("affection").map(dec);
        let warmed = o.get("warmed").map_or(0.0, dec);
        assert_eq!(json!(cd::deed_tally(dec(&o["regard"]), dec(&o["gained"]), aff, warmed)), c[1], "deedTally {o}");
    }
    let d = &w["deedText"];
    let ours = json!({
        "compliment": dt::compliment("Ysa"),
        "flat": dt::flat("Ysa"),
        "gift": dt::gift("Ysa"),
        "poor": dt::poor("Ysa"),
        "embrace": dt::embrace("Ysa"),
        "kiss": dt::kiss("Ysa"),
        "again": dt::again("Ysa"),
        "notFriend": dt::not_friend("Ysa"),
        "notCourting": dt::not_courting("Ysa"),
    });
    same(&ours, d, "DEED_TEXT");
}
