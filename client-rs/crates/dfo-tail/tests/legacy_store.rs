//! The store and the line's merges against the JS: two copies of one family made one, the record written over the
//! store's, the birth's handoff, the save picked for a member, and the houses that wait for an heir.

#[path = "legacy_util.rs"]
mod util;

use dfo_tail::legacy::family::{self as f, Birth};
use dfo_tail::legacy::host;
use dfo_tail::legacy::jsv::{self, g, Value};
use dfo_tail::legacy::store as s;
use dfo_tail::legacy::waiting as w;
use serde_json::json;
use util::{cases, dec, fx, no_looks, same, same_storage, Mem, Replay};

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|x| !x.is_null())
}

fn strings(v: &Value) -> Vec<String> {
    jsv::arr(Some(v)).iter().map(|x| jsv::s_raw(Some(x))).collect()
}

#[test]
fn merges_and_the_store() {
    for (i, c) in cases("store").iter().enumerate() {
        let (a, b) = (&c["a"], &c["b"]);
        let pa = jsv::list(Some(a), "people");
        let pb = jsv::list(Some(b), "people");
        let same_m: Vec<Vec<bool>> =
            pa.iter().map(|p| pb.iter().map(|o| s::same_person(Some(p), Some(o))).collect()).collect();
        same(&json!(same_m), &c["same"], "samePerson");
        let mut rk = a.clone();
        let moved: Vec<Value> = s::rekey_clashes(&mut rk, b).into_iter().map(|(x, y)| json!([x, y])).collect();
        same(&json!(moved), &c["moved"], &format!("rekeyClashes {i}"));
        same(&rk, &c["rekeyed"], &format!("rekeyClashes' record {i}"));
        let mut mf = a.clone();
        s::merge_facts(&mut mf, b);
        same(&mf, &c["merged"], &format!("mergeFacts {i}"));
        let mut st = Mem::of(&c["storageIn"]);
        let mut to = a.clone();
        let base = opt(&c["baseRev"]).map(dec);
        let wrote = s::store_family(&mut st, &mut to, base, &no_looks);
        assert_eq!(json!(wrote.is_some()), c["wrote"]);
        same(&to, &c["stored"], &format!("storeFamily {i}"));
        same_storage(&st, &c["storageOut"], "storeFamily's storage");
        same(&host::merge_lines(opt(&c["la"]), opt(&c["lb"]), &no_looks), &c["lines"], &format!("mergeLines {i}"));
        same(&host::merge_family(opt(&c["ma"]), opt(&c["mb"]), c["mcid"].as_str()), &c["mergeFamily"], "mergeFamily");
    }
    for (i, c) in cases("mergeFamily").iter().enumerate() {
        same(
            &host::merge_family(opt(&c["stored"]), opt(&c["saved"]), c["cid"].as_str()),
            &c["out"],
            &format!("mergeFamily {i}"),
        );
    }
}

#[test]
fn the_birth_handoff() {
    for c in cases("births") {
        let pid = &c["pid"];
        let now = dec(&c["now"]);
        let tab = Mem(vec![(s::BIRTH_KEY.into(), serde_json::to_string(&c["b"]).unwrap())]);
        same(&s::read_birth(&tab, pid, now), &c["out"], "readBirth");
        let mut tab = Mem::default();
        let birth = json!({ "familyId": "fam-9", "personId": pid, "region": "R", "loc": "L", "estate": 0 });
        assert_eq!(json!(s::leave_birth(&mut tab, &birth, now)), c["left"]);
        same_storage(&tab, &c["tab"], "leaveBirth");
    }
    let l = &fx()["listed"];
    same(&json!(s::list_families(&Mem::of(&l["storage"]), &no_looks)), &l["out"], "listFamilies");
    let n = &fx()["newest"];
    let info: Vec<(Value, Value)> = jsv::arr(Some(&n["info"])).iter().map(|e| (e[0].clone(), e[1].clone())).collect();
    for (k, cid) in [("a", json!("a")), ("b", json!("b")), ("none", Value::Null), ("z", json!("z"))] {
        same(&s::newest_save_of(&info, Some(&cid)), &n[k], &format!("newestSaveOf {k}"));
    }
}

#[test]
fn houses_that_wait() {
    for (i, c) in cases("waiting").iter().enumerate() {
        let fams = c["fams"].as_array().unwrap();
        let played = strings(&c["played"]);
        let settings = &c["settings"];
        let out: Vec<Value> = w::waiting_houses(fams, &|cid| played.iter().any(|p| p == cid), Some(settings))
            .into_iter()
            .map(|x| json!({ "family": x.family, "fallen": x.fallen, "heirs": x.heirs, "newborn": x.newborn }))
            .collect();
        same(&json!(out), &c["out"], &format!("waitingHouses {i}"));

        let mut storage = Mem::of(&c["storageIn"]);
        let mut tab = Mem::default();
        let mut rng = f::family_rng(dec(&c["seed"]));
        let mut banks = Replay::new(&c["upNames"]);
        let up = w::take_up_line(
            &mut storage,
            &mut tab,
            fams[0]["id"].as_str().unwrap(),
            Some(&c["personId"]),
            5000.0,
            c["newborn"] == json!(true),
            &mut Birth { rng: &mut rng, banks: &mut banks, at: json!(5000), settings: Some(settings) },
            &no_looks,
        );
        banks.done();
        same(&up, &c["up"], &format!("takeUpLine {i}"));
        same_storage(&storage, &c["storageOut"], "takeUpLine's storage");
        let tab_out: Vec<Value> =
            tab.0.iter().map(|(k, v)| json!([k, serde_json::from_str::<Value>(v).unwrap_or(Value::Null)])).collect();
        same(&json!(tab_out), &c["tabOut"], "takeUpLine's tab");

        let titles: Vec<Value> = fams
            .iter()
            .map(|fm| {
                let fallen = f::person_of(fm, g(g(Some(fm), "pending"), "fallenId"));
                let labels: Vec<String> = jsv::list(Some(fm), "people").iter().map(w::heir_button_label).collect();
                json!([
                    w::house_waits_title(Some(fm)),
                    w::house_waits_line(Some(fm), fallen),
                    labels,
                    w::newborn_button_label(jsv::list(Some(fm), "people").first()),
                ])
            })
            .collect();
        same(&json!(titles), &c["titles"], "the waiting words");
        let ids: Vec<String> = fams.iter().map(|fm| jsv::s_raw(g(Some(fm), "id"))).collect();
        let rows = c["rows"].as_array().unwrap();
        same(&json!(w::spare_lines(&ids, rows)), &c["spare"], "spareLines");
        let loadable = strings(&c["loadable"]);
        let load = |id: &str| {
            if loadable.iter().any(|x| x == id) {
                fams.iter().find(|fm| fm["id"] == id).cloned().unwrap_or(Value::Null)
            } else {
                Value::Null
            }
        };
        let spare = w::spare_families(Some(rows), c["rowsOk"] == json!(true), Some(&ids), &load);
        same(&json!(spare), &c["spareFams"], "spareFamilies");
        same(&json!(w::without_line(Some(&ids), &ids[0])), &c["without"], "withoutLine");
    }
    let ww = &fx()["waitWords"];
    let ours = json!([
        w::house_waits_title(None),
        w::house_waits_line(None, None),
        w::newborn_button_label(None),
        w::newborn_button_label(Some(&json!({ "surname": "S" }))),
        w::without_line(None, "x"),
    ]);
    same(&ours, ww, "the waiting words, none");
}
