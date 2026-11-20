//! siteServed.js and questData.js against the JS (conformance/rulesg/e_site_pack.mjs).
mod common;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_items::{ItemRules, Rri};
use dfo_loot::generate::Gen;
use dfo_rulesc::systems::quest::patches::SHAM_TRAIL_EN;
use dfo_rulesg::quest_pack::QuestPack;
use dfo_rulesg::site_served::{
    chest_served, remains_served, RemainsResident, RobbedTrip, SiteLay, SpoilHome, SpoilsNow,
};

fn shown(out: &SiteLay) -> Value {
    match out {
        SiteLay::Asking => json!("asking"),
        SiteLay::Refused => Value::Null,
        SiteLay::Lay(ps) => Value::Array(
            ps.iter()
                .map(|p| {
                    let coin = match &p.coin {
                        None => Value::Null,
                        Some(None) => json!({ "kind": "spoil" }),
                        Some(Some(k)) => json!({ "kind": "spoil", "key": k }),
                    };
                    json!([p.item, coin])
                })
                .collect(),
        ),
    }
}

/// The stubbed home: asked once (undefined), then its answer, as spoilHome.js reads the stub session's reply.
fn site(answer: &str, run: &dyn Fn(SpoilHome) -> SiteLay) -> Value {
    if answer == "off" {
        let a = shown(&run(None));
        return json!([a, null, a]);
    }
    let req = RefCell::new(Value::Null);
    let asked = Cell::new(false);
    let home = |p: &str, r: &str, t: &Value| {
        *req.borrow_mut() = json!({ "p": p, "r": r, "tm": t });
        if !asked.replace(true) {
            return SpoilsNow::Asking;
        }
        match answer {
            "refused" => SpoilsNow::Refused,
            "own" => SpoilsNow::Own,
            "empty" => SpoilsNow::Roll(Vec::new()),
            _ => SpoilsNow::Roll(stub_answer("roll")["ls"].as_array().unwrap().clone()),
        }
    };
    let first = shown(&run(Some(&home)));
    let second = shown(&run(Some(&home)));
    json!([first, req.into_inner(), second])
}

/// The stub session's reply for `answer` (the fixture's `stubAnswers`).
fn stub_answer(answer: &str) -> Value {
    cases("e_site_pack.json").into_iter().find(|c| c[0] == "stubAnswers").unwrap()[2][answer].clone()
}

#[test]
fn site_served_matches_the_js() {
    let gen = Gen::new(ItemRules::new(Rri::default()));
    check("e_site_pack.json", 380, |name, a| match name {
        "chestServed" => {
            let items = a[2].as_array().unwrap().clone();
            let robbed: Vec<RobbedTrip> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| RobbedTrip { quality: f(&t[0]), kind: t[1].as_str().map(str::to_string) })
                .collect();
            let band = a[1].as_str().unwrap();
            site(a[0].as_str().unwrap(), &|home| chest_served(&gen, home, band, &items, &robbed))
        }
        "remainsServed" => {
            let r = &a[1];
            let res = RemainsResident {
                id: r["id"].as_str(),
                name: r["name"].as_str(),
                cls: f(&r["cls"]),
                female: r["sex"] == "female",
                town: f(&r["town"]),
                home: r.get("home").map(f),
            };
            let key = a[2].as_str().unwrap();
            let own = a[3].as_array().unwrap().clone();
            site(a[0].as_str().unwrap(), &|home| remains_served(&gen, home, &res, key, || own.clone()))
        }
        // the stub's replies, and the pack's cases (quest_pack_matches_the_js checks them)
        "stubAnswers" | "questPack" | "questLines" => {
            cases("e_site_pack.json").into_iter().find(|c| c[0] == name && c[1].as_array().unwrap() == a).unwrap()[2]
                .clone()
        }
        _ => panic!("unknown case {name}"),
    });
}

fn fnv(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn lines_hash(lines: Option<Vec<String>>) -> Value {
    lines.map_or(Value::Null, |l| json!([l.len(), fnv(&l.join("\n"))]))
}

#[test]
fn quest_pack_matches_the_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let pack = QuestPack::load(&root);
    let all = cases("e_site_pack.json");
    let head = all.iter().find(|c| c[0] == "questPack").unwrap();
    let sham = head[1][0].as_str().unwrap_or(SHAM_TRAIL_EN).to_string();
    let want = &head[2];
    assert_eq!(pack.quest_count() as f64, f(&want["count"]));
    let tables: Vec<Value> = pack.tables().iter().map(|(n, t)| json!([n, fnv(t)])).collect();
    assert_eq!(Value::Array(tables), want["tables"]);
    for l in want["lists"].as_array().unwrap() {
        let name = l.as_str().unwrap();
        assert!(pack.read_list_table(name).is_some(), "{name}");
    }
    assert!(pack.quest_tables().is_ok());
    let mut differ = Vec::new();
    let mut n = 0;
    for c in all.iter().filter(|c| c[0] == "questLines") {
        n += 1;
        let name = c[1][0].as_str().unwrap();
        let got = json!([
            lines_hash(pack.get_quest_source_lines(name, true, &sham)),
            lines_hash(pack.get_quest_source_lines(name, false, &sham))
        ]);
        if got != c[2] {
            differ.push(format!("{name}: js {} rust {got}", c[2]));
        }
    }
    assert!(differ.is_empty(), "{} quests differ:\n{}", differ.len(), differ.join("\n"));
    assert_eq!(n, pack.quest_count() + 1);
}
