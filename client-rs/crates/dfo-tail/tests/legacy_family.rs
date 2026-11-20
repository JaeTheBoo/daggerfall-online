//! The family record against the JS: names, the founding, births and siblings, deaths and the mantle, inheritance,
//! and a record read back off the store or a save.

#[path = "legacy_util.rs"]
mod util;

use dfo_tail::legacy::family::{self as f, Birth, Founding};
use dfo_tail::legacy::heirloom;
use dfo_tail::legacy::jsv::{self, Value};
use serde_json::json;
use util::{arg, cases, dec, look_law, no_looks, same, same_bits, Replay};

fn ids(v: &[&Value]) -> Value {
    json!(v.iter().map(|p| p["id"].clone()).collect::<Vec<_>>())
}

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|x| !x.is_null())
}

#[test]
fn names() {
    for c in cases("names") {
        assert_eq!(json!([f::surname_of(Some(&c[0])), f::given_of(Some(&c[0]))]), json!([c[1], c[2]]), "{}", c[0]);
    }
}

#[test]
fn foundings() {
    for c in cases("entities") {
        let e = &c["e"];
        let mut person = f::new_person(c["person"]["id"].clone());
        f::write_player(&mut person, Some(e));
        same(&person, &c["person"], "writePlayer");
        same(&f::permanent_stats(Some(e)), &c["stats"], "permanentStats");
        same(&f::permanent_skills(Some(e)), &c["skills"], "permanentSkills");
        same(&f::groups_of(jsv::g(Some(e), "career")), &c["groups"], "groupsOf");
        assert_eq!(json!(f::is_custom_career(Some(&person))), c["custom"]);
        let seed = dec(&c["seed"]);
        let settings = &c["settings"];
        let mut rng = f::family_rng(seed);
        let mut fam = f::found_family(
            Some(e),
            Founding {
                model: opt(&c["model"]),
                seat: opt(&c["seat"]),
                at: c["at"].clone(),
                settings: Some(settings),
                id: opt(&c["fid"]).cloned(),
                now: 0.0,
            },
            &mut rng,
        );
        if c["fid"].is_null() {
            // minted from Date.now(): the id is the JS's clock, the dice drawn the same
            fam["id"] = c["fam"]["id"].clone();
        }
        same(&fam, &c["fam"], "foundFamily");
        assert_eq!(json!(f::heir_answer(Some(settings), &mut f::family_rng(seed))), c["heir"]);
        let now = 1_760_000_000_000.0 + dec(&c["at"]) / 7.0;
        assert_eq!(json!(f::mint_family_id(now, &mut f::family_rng(seed))), c["mint"]);
        for ch in c["choices"].as_array().unwrap() {
            assert_eq!(json!(f::is_legacy_choice(Some(&ch[0]))), ch[1]);
        }
    }
}

#[test]
fn families() {
    for (i, c) in cases("families").iter().enumerate() {
        let fam = &c["fam"];
        let settings = &c["settings"];
        let seed = dec(&c["seed"]);
        let (pid, qid) = (&c["p"], &c["q"]);
        let p = f::person_of(fam, Some(pid)).unwrap();
        let q = f::person_of(fam, Some(qid)).unwrap();

        let mut kid = fam.clone();
        let mut rng = f::family_rng(seed);
        let mut banks = Replay::new(&c["kidNames"]);
        let made = f::add_child(
            &mut kid,
            Some(pid),
            &mut Birth { rng: &mut rng, banks: &mut banks, at: json!(77), settings: Some(settings) },
        );
        banks.done();
        same(&kid, &c["kid"], &format!("addChild {i}"));
        same(&json!({ "ix": made.0, "changed": made.1, "from": made.2 }), &c["made"], "addChild's answer");

        let mut sibs = fam.clone();
        let mut rng = f::family_rng(seed);
        let mut banks = Replay::new(&c["sibNames"]);
        let made = f::roll_siblings(
            &mut sibs,
            Some(qid),
            &mut Birth { rng: &mut rng, banks: &mut banks, at: json!(78), settings: Some(settings) },
        );
        banks.done();
        same(&sibs, &c["sibs"], &format!("rollSiblings {i}"));
        same(&json!(made), &c["madeSibs"], "rollSiblings' answer");

        let mut banks = Replay::new(&c["nameNames"]);
        let parent = if c["nParent"] == json!(true) { Some(p) } else { None };
        let (given, surname, changed) = f::name_child(
            fam,
            c["nRace"].as_str().unwrap(),
            c["nGender"] == "female",
            &mut f::family_rng(seed),
            &mut banks,
            parent,
        );
        banks.done();
        same(&json!({ "given": given, "surname": surname, "changed": changed }), &c["named"], "nameChild");

        let mut dead = fam.clone();
        f::record_death(&mut dead, Some(qid), json!(99), "slain", json!({ "x": 1 }), json!("Foe"));
        same(&dead, &c["dead"], "recordDeath");
        let mut ended = fam.clone();
        f::end_family(&mut ended, json!(5));
        ended["people"] = json!("same");
        same(&ended, &c["ended"], "endFamily");
        let mut cur = fam.clone();
        f::set_current(&mut cur, qid);
        cur["people"] = json!("same");
        same(&cur, &c["cur"], "setCurrent");
        let mut lean = c["leanIn"].clone();
        assert_eq!(json!(f::lean_record(&mut lean)), c["leaned"]);
        same(&lean, &c["lean"], "leanRecord");
        let mut named = c["named2In"].clone();
        assert_eq!(json!(f::name_at_seat(&mut named)), c["seated"]);
        same(&named, &c["named2"], "nameAtSeat");

        let people = jsv::list(Some(fam), "people");
        let each = |k: for<'a> fn(&'a Value, Option<&Value>) -> Vec<&'a Value>| {
            json!(people.iter().map(|x| ids(&k(fam, Some(x)))).collect::<Vec<_>>())
        };
        same(&each(|f2, x| f::siblings_of(f2, x)), &c["siblings"], "siblingsOf");
        same(&each(|f2, x| f::parents_of(f2, x)), &c["parents"], "parentsOf");
        same(&each(|f2, x| f::children_of(f2, x)), &c["children"], "childrenOf");
        same(&ids(&f::successors(fam)), &c["successors"], "successors");
        same(
            &json!([f::newborn_allowed(Some(q), Some(settings)), f::newborn_allowed(None, Some(settings))]),
            &c["newborn"],
            "newbornAllowed",
        );
        assert_eq!(json!(f::line_continues(fam, Some(q), Some(settings))), c["continues"]);
        same(&f::blood_of(&[Some(p), Some(q)]), &c["blood"], "bloodOf");
        same(&f::hearth_of(Some(p)), &c["hearth"], "hearthOf");
        assert_eq!(json!(f::line_surname_of(Some(fam), Some(p))), c["line"]);
        assert_eq!(json!(f::line_surname_of(Some(fam), None)), c["lineNull"]);
        same(&Value::Object(f::inherit_career(Some(p), &mut f::family_rng(seed))), &c["career"], "inheritCareer");
        same(&Value::Object(f::inherit_career(None, &mut f::family_rng(seed))), &c["careerNone"], "inheritCareer none");
        assert_eq!(f::inherit_race(Some(p), Some(q), &mut f::family_rng(seed)).as_ref(), c.get("race"), "inheritRace");
        assert_eq!(
            f::inherit_race(None, Some(q), &mut f::family_rng(seed + 1.0)).as_ref(),
            c.get("raceNone"),
            "inheritRace none"
        );
        same(&f::born_values(&c["hp"], &c["rolled"]), &c["born"], "bornValues");
    }
}

#[test]
fn estates_and_dice() {
    for c in cases("estate") {
        assert!(same_bits(f::estate_of(arg(&c[0])), dec(&c[1])), "estateOf {}", c[0]);
        assert!(same_bits(heirloom::remains_gold_of(arg(&c[0])), dec(&c[2])), "remainsGoldOf {}", c[0]);
    }
    for c in cases("rng") {
        let mut r = f::family_rng(dec(&c[0]));
        for w in c[1].as_array().unwrap() {
            assert!(same_bits(r(), dec(w)), "familyRng {}", c[0]);
        }
    }
}

#[test]
fn read_back() {
    for (i, c) in cases("read").iter().enumerate() {
        let law = look_law(&c["looks"]);
        same(&f::read_family(Some(&c["rec"]), &law), &c["out"], &format!("readFamily {i}"));
    }
    for c in cases("looks") {
        let pairs = json!([[c[0], c[1]]]);
        let law = look_law(&pairs);
        same(&f::member_look(&c[0], &law), &c[2], "memberLook");
    }
    let _ = no_looks;
}
