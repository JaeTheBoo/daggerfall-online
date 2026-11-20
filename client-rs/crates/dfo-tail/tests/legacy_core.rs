//! The legacy leaves against the JS: the tables, age and Arkay's toll, the leaf rules, the family's law, the union
//! child's card, the deaths taken back, the birth's places, standing and the house's news.

#[path = "legacy_util.rs"]
mod util;

use dfo_tail::legacy::jsv::{self, g, Value};
use dfo_tail::legacy::{age, influence as inf, law, leaf, places, revived as rv, tables};
use serde_json::json;
use util::{arg, cases, dec, fx, same, same_bits};

#[track_caller]
fn same_num(got: f64, want: &Value, what: &str) {
    assert!(same_bits(got, dec(want)), "{what}: {got} vs {want}");
}

#[test]
fn tables() {
    let t = &fx()["tables"];
    let careers: Vec<Value> = tables::CLASS_CAREERS.iter().map(|c| json!(c)).collect();
    same(&json!(careers), &t["CLASS_CAREERS"], "careers");
    let races: serde_json::Map<String, Value> = tables::RACES.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    same(&Value::Object(races), &t["RACES"], "races");
    assert_eq!(t["FACES_PER_RACE"], json!(tables::FACES_PER_RACE as i64));
    same(&json!(tables::STAT_KEYS_ORDER), &t["STAT_KEYS_ORDER"], "stat keys");
    assert_eq!(t["SKILL_COUNT"], json!(tables::SKILL_COUNT as i64));
    for (race, by) in t["PERSON_TEXTURES"].as_object().unwrap() {
        for (sex, want) in by.as_object().unwrap() {
            same(&json!(tables::person_textures(race, sex == "female")), want, "textures");
            same(
                &json!(tables::person_face_records(race, sex == "female")),
                &t["PERSON_FACE_RECORDS"][race][sex],
                "faces",
            );
        }
    }
    for (race, want) in t["heads"].as_object().unwrap() {
        same(&json!([tables::heads_of(race, false), tables::heads_of(race, true)]), want, "heads");
    }
    assert_eq!(t["FRIEND_AT"], json!(tables::FRIEND_AT as i64));
    for (k, v) in t["EVENTS"].as_object().unwrap() {
        assert_eq!(tables::event_regard(k).map(jsv::num), Some(v.clone()), "{k}");
    }
    same(&json!([tables::LEGAL_REP_MIN, tables::LEGAL_REP_MAX]), &t["LEGAL"], "legal");
    assert_eq!(t["HOUSES_PER_REGION"], json!(tables::HOUSES_PER_REGION));
    let c = &t["consts"];
    assert_eq!(c["YEAR_MINUTES"], jsv::num(age::YEAR_MINUTES));
    let spans: serde_json::Map<String, Value> = age::SPANS.iter().map(|(k, v)| (k.to_string(), jsv::num(*v))).collect();
    same(&Value::Object(spans), &c["SPANS"], "spans");
    same(
        &json!([
            law::BLOOD_MAX,
            law::HEARTH_MAX,
            law::ESTATE_MAX,
            law::ESTATE_SHARE,
            law::REMAINS_GOLD_MAX,
            law::REMAINS_GOLD_SHARE
        ]),
        &json!([
            c["BLOOD_MAX"],
            c["HEARTH_MAX"],
            c["ESTATE_MAX"],
            c["ESTATE_SHARE"],
            c["REMAINS_GOLD_MAX"],
            c["REMAINS_GOLD_SHARE"]
        ]),
        "law",
    );
    assert_eq!(c["UNION_KIN_MAX"], json!(law::UNION_KIN_MAX));
    same(&json!(law::KIN_CAUSES), &c["KIN_CAUSES"], "causes");
    assert_eq!(c["REZ_HOLD_S"], jsv::num(rv::REZ_HOLD_S));
    same(&json!(leaf::TOLL_SHARES), &c["TOLL_SHARES"], "toll shares");
    assert_eq!(c["NEWS_MAX"], json!(inf::NEWS_MAX));
    assert_eq!(c["HOUSE_NEWS_DAYS"], jsv::num(inf::HOUSE_NEWS_DAYS));
    assert_eq!(c["HOUSE_NAME_MAX"], json!(leaf::HOUSE_NAME_MAX));
}

#[test]
fn ages() {
    for c in cases("age") {
        let person = &c["person"];
        let lived = arg(&c["lived"]);
        let share = dec(&c["share"]);
        let race = g(Some(person), "race");
        same_num(age::span_of(race), &c["span"], "span");
        same_num(age::start_age_of(race), &c["start"], "start");
        same_num(age::toll_years(race, share), &c["toll"], "toll");
        same_num(age::age_of(Some(person), lived), &c["ageOf"], "ageOf");
        assert_eq!(json!(age::is_elder(Some(person), lived)), c["elder"]);
        assert_eq!(json!(age::is_spent(Some(person), lived)), c["spent"]);
        let mut copy = person.clone();
        let paid = age::pay_toll(&mut copy, share, lived, c["ageless"] == json!(true));
        same(&paid, &c["paid"], "paid");
        same(g(Some(&copy), "toll").unwrap_or(&Value::Null), &c["after"], "toll after");
        assert_eq!(json!(age::toll_line("Ysolde", &paid)), c["line"]);
    }
}

#[test]
fn leaves() {
    let l = &fx()["leaf"];
    for c in l["casual"].as_array().unwrap() {
        assert_eq!(json!(leaf::is_casual(Some(&c[0]))), c[1]);
    }
    for c in l["houseWord"].as_array().unwrap() {
        assert_eq!(json!(leaf::house_word(arg(&c[0]))), c[1], "{}", c[0]);
    }
    for c in l["faces"].as_array().unwrap() {
        same(&leaf::face_pose(&c["p"], arg(&c["currentId"])), &c["out"], "facePose");
    }
    let dials = &l["settings"]["dials"];
    let dial = |k: &str| dials.get(k).cloned().unwrap_or(Value::Null);
    same(&leaf::legacy_settings(&dial), &l["settings"]["out"], "settings");
    assert_eq!(json!(leaf::legacy_on(&dial)), l["settings"]["on"]);
    for c in l["houseNameOk"].as_array().unwrap() {
        assert_eq!(
            json!([leaf::house_name_ok(Some(&c[0])), leaf::house_given_ok(Some(&c[0]))]),
            json!([c[1], c[2]]),
            "{}",
            c[0]
        );
    }
    for c in l["readHouse"].as_array().unwrap() {
        same(&leaf::read_house(Some(&c[0])), &c[1], "readHouse");
    }
}

#[test]
fn the_law() {
    for c in cases("law") {
        let stored = Some(&c["stored"]).filter(|s| !s.is_null());
        same(&json!(law::lineage_law_findings(&c["rec"], stored)), &c["out"], "findings");
    }
    for c in cases("bloodGift") {
        same_num(law::blood_gift(arg(&c[0])), &c[1], "bloodGift");
    }
    for c in cases("kinCard") {
        same(&law::kin_card(&c[0]), &c[1], "kinCard");
    }
    for c in cases("readUnionKin") {
        same(&law::read_union_kin(Some(&c[0])), &c[1], "readUnionKin");
    }
}

#[test]
fn deaths_taken_back() {
    for c in cases("revived") {
        let mut a = c["fam"].clone();
        assert_eq!(json!(rv::drop_revived(&mut a)), c["dropped"]);
        same(&a, &c["droppedOut"], "dropRevived");
        let mut b = c["mine"].clone();
        assert_eq!(json!(rv::take_revived(&mut b, Some(&c["other"]))), c["took"]);
        same(&b, &c["tookOut"], "takeRevived");
        let mut p = c["fam"]["people"][0].clone();
        rv::stamp_revived(&mut p, dec(&c["at"]));
        same(&p, &c["stamped"], "stampRevived");
        same(&json!(rv::revived_of(Some(&c["fam"]["people"][0]))), &c["revivedOf"], "revivedOf");
    }
}

#[test]
fn the_birth_places() {
    let names: Vec<String> = (0..70).map(|k| format!("Region{k}")).collect();
    let mut past_bay = 0;
    for c in cases("places") {
        let r = &c["region"];
        let name = &c["regionName"];
        let px = &c["pixel"];
        if px["x"].as_f64().unwrap_or(0.0) >= 1000.0 {
            past_bay += 1;
        }
        same(&places::town_at(r, name, Some(px)), &c["townAt"], "townAt");
        same(&places::nearest_town(r, name, px), &c["nearest"], "nearestTown");
        let hits = c["hits"].as_array().unwrap();
        let nearest_of = |_: &Value, accept: &dyn Fn(&Value) -> bool| {
            hits.iter().find(|h| accept(h)).cloned().unwrap_or(Value::Null)
        };
        let any = Some(&c["anyPixel"]).filter(|p| !p.is_null());
        same(&places::nearest_town_anywhere(&nearest_of, &names, any), &c["anywhere"], "nearestTownAnywhere");
        let search = c["search"].as_str().unwrap();
        assert_eq!(
            json!(places::birth_search(search, &json!(3), Some(&c["place"]))),
            c["birth"],
            "birthSearch {search}"
        );
        assert_eq!(json!(places::load_search(search, &json!(12))), c["load"], "loadSearch {search}");
        let is: Vec<bool> = jsv::list(Some(r), "mapTable").iter().map(|e| places::is_town_entry(Some(e))).collect();
        same(&json!(is), &c["isTown"], "isTownEntry");
    }
    assert!(past_bay > 0, "a pixel past the Bay");
}

#[test]
fn standing() {
    for c in cases("influence") {
        let regs: Vec<(String, f64)> = c["regards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e[0].as_str().unwrap().into(), e[1].as_f64().unwrap()))
            .collect();
        same(&inf::member_standing(&c["entity"], Some(&regs)), &c["standing"], "memberStanding");
        same(&inf::read_standing(Some(&c["raw"])), &c["read"], "readStanding");
        let parent = Some(&c["parent"]).filter(|p| !p.is_null());
        let mut child =
            json!({ "legalRep": c["entity"]["legalRep"], "factionRep": { "dict": c["entity"]["factionRep"]["dict"] } });
        assert_eq!(json!(inf::inherit_standing(&mut child, parent)), c["moved"]);
        same(&child["legalRep"], &c["child"]["legalRep"], "inherited law");
        same(&child["factionRep"]["dict"], &c["child"]["dict"], "inherited guilds");
        let mut got: Vec<Value> = Vec::new();
        let mut push = |id: &str, d: f64| got.push(json!([id, jsv::num(d)]));
        let n = if c["withRegards"] == json!(true) {
            inf::inherit_regards(Some(&mut push), parent)
        } else {
            inf::inherit_regards(None, parent)
        };
        assert_eq!(json!(n), c["inherited"]);
        same(&json!(got), &c["got"], "inherited regards");
    }
    for c in cases("readStandingOdd") {
        same(&inf::read_standing(Some(&c[0])), &c[1], "readStanding odd");
    }
}

#[test]
fn the_news() {
    for c in cases("news") {
        same(&json!(inf::read_news(Some(&c["a"]))), &c["read"], "readNews");
        same(&json!(inf::merge_news(Some(&c["a"]), Some(&c["b"]))), &c["merged"], "mergeNews");
        let fam = &c["fam"];
        let mut noted = fam.clone();
        let was = inf::note_news(
            &mut noted,
            c["kind"].as_str().unwrap(),
            c["who"].as_str().unwrap(),
            dec(&c["t"]),
            Some(&c["m"]),
        );
        assert_eq!(json!(was), c["was"]);
        same(&noted, &c["noted"], "noteNews");
        let mut reader = c["reader"].clone();
        assert_eq!(json!(inf::hear_news(fam, &mut reader, dec(&c["heardT"]))), c["heardFresh"]);
        same(&reader, &c["readerOut"], "hearNews");
        same(&inf::read_heard(Some(&c["rawHeard"])), &c["readHeard"], "readHeard");
        same(&inf::merge_heard(Some(&c["rawHeard"]), g(Some(&reader), "heard")), &c["mergeHeard"], "mergeHeard");
        let heard = g(Some(&reader), "heard").filter(|h| !h.is_null());
        same(&json!(inf::news_for(fam, &c["mapId"], dec(&c["forT"]), heard)), &c["newsFor"], "newsFor");
        let keys: Vec<String> = jsv::list(Some(fam), "news").iter().map(inf::news_key).collect();
        same(&json!(keys), &c["keys"], "newsKey");
    }
}
