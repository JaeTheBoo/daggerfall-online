//! The bloodline in the world against the JS: the household and its kin words, the tree, the union's children,
//! heirlooms and remains, the host's rule parts and its words.

#![recursion_limit = "256"]
#[path = "legacy_util.rs"]
mod util;

use dfo_items::ItemRules;
use dfo_tail::legacy::family as f;
use dfo_tail::legacy::heirloom as hl;
use dfo_tail::legacy::host::{self, text as tx};
use dfo_tail::legacy::household as hh;
use dfo_tail::legacy::jsv::{self, g, Value};
use dfo_tail::legacy::tree;
use dfo_tail::legacy::union_kin as uk;
use serde_json::json;
use util::{cases, dec, fx, same};

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|x| !x.is_null())
}

#[test]
fn the_household() {
    for (i, c) in cases("household").iter().enumerate() {
        let fam = &c["fam"];
        let me = f::person_of(fam, Some(&c["me"])).unwrap();
        let held = c["held"].as_array().unwrap();
        let taken: Vec<String> = jsv::arr(Some(&c["taken"])).iter().map(|x| jsv::s_raw(Some(x))).collect();
        let mut synced = fam.clone();
        assert_eq!(
            json!(hh::sync_houses(&mut synced, &c["me"], held, &taken, c["whole"] == json!(true))),
            c["changed"]
        );
        same(&synced, &c["synced"], &format!("syncHouses {i}"));
        let mut homed = fam.clone();
        assert_eq!(json!(hh::set_family_home(&mut homed, &c["homeTo"])), c["setOk"]);
        same(&homed, &c["homed"], "setFamilyHome");
        let people = jsv::list(Some(fam), "people");
        let due: Vec<Vec<Value>> = people.iter().map(|p| hh::deeds_due(fam, Some(p))).collect();
        same(&json!(due), &c["due"], "deedsDue");
        same(hh::family_home(fam).unwrap_or(&Value::Null), &c["home"], "familyHome");
        let homes: Vec<Value> = people.iter().map(|p| hh::home_of(fam, p)).collect();
        same(&json!(homes), &c["homes"], "homeOf");
        let residents: Vec<Value> = hh::household_of(fam)
            .into_iter()
            .map(|(ix, home)| {
                let key =
                    if jsv::truthy(g(Some(&home), "buildingKey")) { home["buildingKey"].clone() } else { json!(77) };
                let at = json!({ "mapId": home["mapId"], "buildingKey": key });
                json!({ "ix": ix, "home": home, "res": hh::resident_of(fam, &people[ix], &at) })
            })
            .collect();
        same(&json!(residents), &c["residents"], &format!("householdOf {i}"));
        let kin: Vec<Vec<&str>> =
            people.iter().map(|v| people.iter().map(|o| hh::kin_of(fam, Some(v), Some(o))).collect()).collect();
        same(&json!(kin), &c["kin"], "kinOf");
        let lines: Vec<String> = people.iter().map(|o| hh::kin_line(fam, Some(me), Some(o))).collect();
        same(&json!(lines), &c["lines"], "kinLine");
        for (o, gr) in people.iter().zip(c["greet"].as_array().unwrap()) {
            same(&hh::kin_greeting(fam, Some(me), Some(o), gr[0] == json!(true)), &gr[1], "kinGreeting");
        }
        same(&tree::layout_tree(fam), &c["tree"], &format!("layoutTree {i}"));
    }
    let r = cases("resIds");
    for c in &r[..2] {
        assert_eq!(json!(hh::family_res_id(&c[0], &c[1])), c[2]);
    }
    for c in &r[2..r.len() - 1] {
        same(&hh::family_res_of(Some(&c[0])), &c[1], "familyResOf");
    }
    let ins =
        [json!({ "legacy": { "personId": 3 } }), json!({ "legacy": { "personId": 2.5 } }), Value::Null, json!({})];
    let is: Vec<bool> = ins.iter().map(|x| hh::is_family_res(Some(x))).collect();
    same(&json!(["isFamilyRes", is]), &r[r.len() - 1], "isFamilyRes");
}

#[test]
fn trees() {
    for (i, c) in cases("trees").iter().enumerate() {
        same(&tree::layout_tree(&c["fam"]), &c["out"], &format!("layoutTree {i}"));
    }
}

#[test]
fn union_children() {
    for (i, c) in cases("unionKin").iter().enumerate() {
        let mut after = c["fam"].clone();
        let spouse = c["spouse"].as_u64().unwrap() as usize;
        let (added, changed) = uk::union_kin_heard(&mut after, spouse, &c["cards"]);
        same(&after, &c["out"], &format!("unionKinHeard {i}"));
        same(&json!(added), &c["added"], "unionKinHeard's added");
        assert_eq!(json!(changed), c["changed"]);
        let people = jsv::list(Some(&after), "people");
        let raised: Vec<String> = people.iter().map(uk::raised_word).collect();
        same(&json!(raised), &c["raised"], "raisedWord");
        let sp = &c["fam"]["people"][spouse];
        let born: Vec<String> = people.iter().map(|k| uk::kin_born_line(k, sp)).collect();
        same(&json!(born), &c["born"], "kinBornLine");
        same(&json!(uk::union_kin_of(&after, &c["sid"])), &c["kinOf"], "unionKinOf");
    }
}

#[test]
fn heirlooms() {
    let rules = ItemRules::default();
    for (i, c) in cases("heirloom").iter().enumerate() {
        let items = c["items"].as_array().unwrap();
        let eligible: Vec<bool> = items.iter().map(hl::heirloom_eligible).collect();
        same(&json!(eligible), &c["eligible"], "heirloomEligible");
        let pick = hl::pick_heirloom(&rules, items);
        let pix = pick.and_then(|p| items.iter().position(|x| std::ptr::eq(x, p)));
        assert_eq!(json!(pix), c["pick"], "pickHeirloom {i}");
        let marked = pick.map_or(Value::Null, |p| {
            hl::mark_heirloom(&rules, p, &json!("fam-9"), &c["house"], &c["of"], &json!("Ysa Hlaalu"))
        });
        same(&marked, &c["marked"], &format!("markHeirloom {i}"));
        let mut att = marked.clone();
        hl::attune_heirloom(&mut att);
        same(&att, &c["attuned"], "attuneHeirloom");
        same(&json!([hl::is_heirloom(opt(&marked)), hl::is_heirloom(items.first())]), &c["isHeirloom"], "isHeirloom");
        let entity = &c["entity"];
        same(&hl::legacy_fold(&rules, entity), &c["fold"], &format!("legacyFold {i}"));
        let blessed: Vec<Value> = [json!(3), json!(7), json!("3"), json!(35)]
            .iter()
            .map(|k| jsv::num(hl::blessed_in(Some(entity), k)))
            .collect();
        same(&json!(blessed), &c["blessed"], "blessedIn");
        let w = opt(&marked).or(items.first());
        let dmg: Vec<Value> = [10.0, 33.0, 0.0].iter().map(|&d| jsv::num(hl::heirloom_weapon_damage(w, d))).collect();
        same(&json!(dmg), &c["damage"], "heirloomWeaponDamage");
        assert_eq!(json!(hl::heirloom_line(opt(&att))), c["line"], "heirloomLine {i}");
        let person = &c["person"];
        assert_eq!(json!(hl::best_skill_of(Some(person))), c["best"], "bestSkillOf");
        same(&hl::blessing_of(person, &json!("Ysa")), &c["blessing"], "blessingOf");
    }
    let r = fx()["remainsItem"].as_array().unwrap();
    for c in &r[..2] {
        let it = hl::mint_remains_item(&rules, &c[0], &c[1], &c[2]);
        same(&it, &c[3], "mintRemainsItem");
        assert_eq!(
            json!([hl::is_remains_item(Some(&it)), hl::is_remains_item(Some(&json!({ "templateIndex": 1810 })))]),
            json!([c[4], c[5]])
        );
    }
    same(&host::gold_stack(&rules, 37.0), &r[2][1], "goldStack");
}

#[test]
fn the_hosts_rules() {
    let rules = ItemRules::default();
    for (i, c) in cases("host").iter().enumerate() {
        let fam = &c["fam"];
        same(&host::fall_outcome(fam, Some(&c["settings"])), &c["fall"], &format!("fallOutcome {i}"));
        let mut settled = fam.clone();
        let fid = host::settle_pending(&mut settled, c["heirIx"].as_u64().unwrap() as usize);
        same(&settled, &c["settled"], "settlePending");
        same(&fid.unwrap_or(Value::Null), &c["fid"], "settlePending's fallen");
        let p = f::person_of(fam, Some(&c["pid"])).unwrap();
        let mut rng = f::family_rng(dec(&c["seed"]));
        let rem =
            host::remains_of(&rules, fam, p, &c["d"], dec(&c["chance"]), c["items"].as_array().unwrap(), &mut rng);
        same(&rem, &c["remains"], &format!("remainsOf {i}"));
        let mut hunted = fam.clone();
        hunted["remains"] = json!([rem]);
        host::hunt_heir(&mut hunted, &c["pid"], "Hunter");
        same(&hunted, &c["hunted"], "huntHeir");
        let (due, pieces) = host::estate_due(&c["est"]);
        assert_eq!(jsv::num(due), c["due"]);
        same(&json!(pieces), &c["pieces"], "payEstateOf's pieces");
        let mut paid = c["est"].clone();
        host::mark_estate_paid(&mut paid);
        same(&paid, &c["paid"], "payEstateOf's record");
    }
    for c in cases("stand") {
        let rows = c["rows"].as_array().unwrap();
        let feet_of = |pl: Option<&Value>| -> Option<Vec<f64>> {
            let a = g(pl, "at")?.as_array()?;
            Some(a.iter().map(dec).collect())
        };
        let stood = host::remains_to_stand(rows, &feet_of);
        assert_eq!(json!(stood.len()), c["n"]);
        let ids: Vec<&Value> = stood.iter().map(|(id, _)| id).collect();
        same(&json!(ids), &c["ids"], "the remains stood");
        let feet: Vec<Value> = stood.iter().map(|(_, f3)| json!(f3.map(jsv::num))).collect();
        same(&json!(feet), &c["stood"], "where they stand");
    }
}

#[test]
fn the_hosts_words() {
    let s = |x: &str| Some(json!(x));
    let ours = json!({
        "founded": [tx::founded(s("of Sentinel").as_ref(), "bloodline"), tx::founded(s("").as_ref(), "enduring"), tx::founded(Some(&Value::Null), "x")],
        "seat": tx::seat("Wayrest"), "seatMoved": tx::seat_moved("Wayrest"), "seatNowhere": tx::SEAT_NOWHERE,
        "named": tx::named(s("of Sentinel").as_ref()),
        "elder": tx::elder("Ysa", 68.0), "born": tx::born("Ysa", "Wayrest"), "hunted": tx::hunted("Foe", "Ysa"),
        "lore": tx::lore("A", "B", "C"), "noHeir": tx::NO_HEIR, "heir": tx::HEIR, "kin": tx::KIN,
        "deadLoad": tx::dead_load("Ysa"), "retiredLoad": tx::retired_load("Ysa"), "fight": tx::FIGHT,
        "unTombed": tx::UN_TOMBED, "pending": tx::PENDING, "notSaved": tx::NOT_SAVED, "estate": tx::estate(1200.0),
        "bequest": tx::bequest("Sword"), "deed": [tx::deed("Wayrest", "Ysa"), tx::deed("", "Ysa")],
        "deedWaits": [tx::deed_waits("Wayrest", "Ysa"), tx::deed_waits("", "Ysa")],
        "remainsName": tx::remains_name("Ysa"), "remainsFound": tx::remains_found("Ysa"),
        "remainsTaken": tx::remains_taken("Ysa"), "remainsReturned": tx::remains_returned("Ysa"),
        "rested": [tx::rested("Ysa", "Archery", None), tx::rested("Ysa", "Archery", Some(0.0)), tx::rested("Ysa", "Archery", Some(2.0))],
        "attuned": tx::attuned("Sword", 3.0),
        "ended": [tx::ended(s("Hlaalu").as_ref()), tx::ended(s("").as_ref())],
        "kinSlain": tx::kin_slain("Ysa"), "kinKilled": tx::kin_killed("Ysa"), "playAs": tx::play_as("Ysa"),
        "notNow": tx::NOT_NOW, "notStored": tx::NOT_STORED, "notBorn": tx::not_born("Ysa"), "claimed": tx::claimed("A", "B"),
        "retiredKin": tx::retired_kin("Ysa"), "minor": tx::minor("Ysa"), "spouseKin": tx::spouse_kin("Ysa"),
        "wedElsewhere": tx::wed_elsewhere("Ysa"), "lineRefused": tx::line_refused("Too big."),
        "raiseRefused": tx::RAISE_REFUSED, "raiseUnheard": tx::RAISE_UNHEARD,
    });
    same(&ours, &fx()["text"], "LEGACY_TEXT");
    let c = &fx()["tables"]["consts"];
    same(&json!(host::LINE_REFUSALS), &c["LINE_REFUSALS"], "LINE_REFUSALS");
    assert_eq!(c["PUSH_TRIES"], json!(host::PUSH_TRIES));
    assert_eq!(c["REZ_HOLD_MS"], jsv::num(host::REZ_HOLD_MS));
    same(
        &json!({ "archive": host::REMAINS_FLAT.0, "record": host::REMAINS_FLAT.1 }),
        &c["REMAINS_FLAT"],
        "REMAINS_FLAT",
    );
    same(
        &json!({ "colour": host::REMAINS_MARK_COLOUR, "h": jsv::num(host::REMAINS_MARK_H), "pulse": false, "reach": jsv::num(host::REMAINS_MARK_REACH) }),
        &c["REMAINS_MARK"],
        "REMAINS_MARK",
    );
    assert_eq!(c["HEIRLOOM_GEN_MAX"], jsv::num(hl::HEIRLOOM_GEN_MAX));
    assert_eq!(c["REMAINS_TEMPLATE"], json!(hl::REMAINS_TEMPLATE));
    assert_eq!(c["BLESSING_SKILL_MAX"], jsv::num(hl::BLESSING_SKILL_MAX));
}
