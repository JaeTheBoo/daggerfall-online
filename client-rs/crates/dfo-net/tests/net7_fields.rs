//! The window fields held to the JS: `conformance/net7.fixture.mjs` read each record as the JS window reads it
//! (fixtures/net7/fields.json); [`dfo_net::window_fields`] reads the same records to the same answers, past the Bay too.

use dfo_economy::trade_modes::{CostOptions, Counter, Skills};
use dfo_intent::WorldSource;
use dfo_intent::{Item, MapMarkKind, Player};
use dfo_items::{ItemRules, Rri};
use dfo_net::intent::NetWorld;
use dfo_net::window_fields::{
    armour_figure, doll_armour, fill_item, loot_facts, map_marks, remote_title, shelf_price, MarksBox, Remote,
    BAY_SHEET,
};
use serde_json::Value;
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net7/fields.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net7")).unwrap()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn items_read_as_the_pack_and_the_shelf_read_them() {
    let fx = fixture();
    let rules = ItemRules::new(Rri::default());
    let c = &fx["counter"];
    let counter = Counter {
        rules: &rules,
        online: c["online"] == true,
        condition_prices: c["cond"] == true,
        wagon_wear_prices: c["wear"] == true,
    };
    for case in fx["items"].as_array().unwrap() {
        let js = &case["item"];
        let mut it = Item::default();
        fill_item(&mut it, js);
        let icon = &case["icon"];
        let dye = (!icon["dyeTarget"].is_null())
            .then(|| icon["dye"].as_f64())
            .flatten()
            .filter(|d| d.fract() == 0.0 && (0.0..=255.0).contains(d))
            .map(|d| d as u8);
        assert_eq!(it.dye, dye, "{js}");
        assert_eq!(it.page.map(i64::from), case["page"].as_i64(), "{js}");
        let cond = (case["showsCondition"] == true)
            .then(|| (js["currentCondition"].as_f64().unwrap_or(0.0) as i32, f(&js["maxCondition"]) as i32));
        assert_eq!(it.condition, cond, "{js}");
        for (ctx, want) in fx["ctxs"].as_array().unwrap().iter().zip(case["prices"].as_array().unwrap()) {
            let opts = CostOptions {
                quality: f(&ctx["quality"]),
                price_adjustment: ctx["priceAdjustment"].as_f64(),
                guild: ctx["guildFactionId"].as_f64(),
                ..CostOptions::default()
            };
            let skills =
                Skills { mercantile: f(&ctx["skills"]["mercantile"]), personality: f(&ctx["skills"]["personality"]) };
            assert_eq!(shelf_price(&counter, js, &opts, skills), want.as_i64(), "{js} at {ctx}");
        }
    }
}

#[test]
fn the_dolls_numbers_and_figure() {
    for case in fixture()["armour"].as_array().unwrap() {
        let doll: [i32; 7] = serde_json::from_value(case["doll"].clone()).unwrap();
        if let Some(mods) = case.get("mods") {
            let mods: [f64; 7] = serde_json::from_value(mods.clone()).unwrap();
            assert_eq!(doll_armour(&case["armorValues"], &mods), doll, "{case}");
        }
        assert_eq!(f64::from(armour_figure(&doll, false)), f64::from(f(&case["stock"]) as f32), "{case}");
        assert_eq!(f64::from(armour_figure(&doll, true)), f64::from(f(&case["redone"]) as f32), "{case}");
        assert_eq!(format!("{:.1}", armour_figure(&doll, false)), case["stockText"].as_str().unwrap(), "{case}");
        assert_eq!(format!("{:.1}", armour_figure(&doll, true)), case["redoneText"].as_str().unwrap(), "{case}");
    }
    // a part's display mod rides on its number
    let av = serde_json::json!([100, 90]);
    assert_eq!(doll_armour(&av, &[1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 2.0]), [1, 1, 0, 0, 0, 0, 2]);
}

#[test]
fn the_remote_lists_title() {
    fn s(v: &Value) -> Option<&str> {
        v.as_str()
    }
    for case in fixture()["remote"].as_array().unwrap() {
        let r = Remote {
            fate: case["fate"].is_object().then(|| s(&case["fate"]["name"])),
            using_bag: case["usingBag"] == true,
            using_wagon: case["usingWagon"] == true,
            choose_one: case["chooseOne"].is_object().then(|| s(&case["chooseOne"]["title"])),
            loot: case["loot"].is_object().then(|| (case["loot"]["storage"] == true, s(&case["loot"]["title"]))),
        };
        assert_eq!(remote_title(&r), case["title"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn the_maps_circles_past_the_bay_too() {
    let fx = fixture();
    let m = &fx["marks"];
    let every = MarksBox { x0: -(2f64.powi(30)), y0: -(2f64.powi(30)), w: f64::INFINITY, h: f64::INFINITY };
    let got = map_marks(m["bounties"].as_array().unwrap(), m["lairs"].as_array().unwrap(), every);
    let same_marks = |got: &[dfo_intent::MapMark], want: &Value| {
        let want = want.as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{want:?}");
        for (g, w) in got.iter().zip(want) {
            let kind = if w["kind"] == "Revenant" { MapMarkKind::Revenant } else { MapMarkKind::Bounty };
            assert_eq!(
                (g.kind, g.cx, g.cy, g.r, g.label.as_str()),
                (kind, f(&w["cx"]), f(&w["cy"]), f(&w["r"]), w["label"].as_str().unwrap())
            );
        }
    };
    same_marks(&got, &m["out"]);
    // over a finite box the bounds drop a mark before the cap counts it
    for c in m["boxed"].as_array().unwrap() {
        let b = &c["box"];
        let b = MarksBox { x0: f(&b["x0"]), y0: f(&b["y0"]), w: f(&b["w"]), h: f(&b["h"]) };
        same_marks(&map_marks(c["bounties"].as_array().unwrap(), m["lairs"].as_array().unwrap(), b), &c["out"]);
    }
    // the world keeps them across sheets, as it keeps the door, over the box of the sheet shown: the Bay's own, then
    // the continent's frame, where a hunt past the Bay stays
    for (c, sheet) in m["boxed"].as_array().unwrap().iter().zip([Some(BAY_SHEET), None]) {
        let b = &c["box"];
        let b = sheet.unwrap_or(MarksBox { x0: f(&b["x0"]), y0: f(&b["y0"]), w: f(&b["w"]), h: f(&b["h"]) });
        let mut world = NetWorld::new();
        world.set_map_marks(c["bounties"].as_array().unwrap(), m["lairs"].as_array().unwrap(), b);
        world.set_player(Some(Player::default()));
        same_marks(&world.player().unwrap().map_marks, &c["out"]);
    }
}

#[test]
fn loot_facts_read_as_the_loot_filter_reads_them() {
    let fx = fixture();
    let rules = ItemRules::new(Rri::default());
    let bag = dfo_sysa::materials_bag::MaterialsBag::new(&rules, fx["loot"]["survival"] == true);
    let rows = fx["loot"]["rows"].as_array().unwrap();
    assert!(rows.iter().filter(|r| r["material"] == true).count() >= 3, "the fixture mints materials");
    for r in rows {
        let got = loot_facts(&r["item"], &bag);
        assert_eq!(got.rarity, r["rarity"].as_str().unwrap(), "{}", r["item"]);
        assert_eq!(got.material_item, r["material"] == true, "{}", r["item"]);
    }
}
