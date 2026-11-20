//! Unleveled Loot against the JS: conformance/fixtures/sysb/swb_unleveled.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_items::{Item, ItemRules};
use dfo_loot::generate::Gen;
use dfo_sysb::js::mulberry32;
use dfo_sysb::swb::unleveled_loot::{self as u, Corpse, Raise, UnleveledLoot, UnleveledWorld};

const NAMES: [&str; 10] = u::UNLEVELED_MATERIAL_NAMES;

fn list(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}

fn state(s: &UnleveledLoot) -> Value {
    json!({ "luckMod": num(s.luck_mod), "matRoll": num(s.mat_roll), "region": num(s.region), "dungeon": num(s.dungeon) })
}

fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|a| a.iter().filter_map(Item::from_value).collect()).unwrap_or_default()
}

fn items_out(i: &[Item]) -> Value {
    i.iter().map(Item::to_value).collect()
}

fn pick<T: Copy>(r: &mut dyn FnMut() -> f64, a: &[T]) -> T {
    a[(r() * a.len() as f64).floor() as usize]
}

/// The fixture's seeded worlds and rolls, step for step.
fn rolls(seed: u32) -> Value {
    let lists = [
        [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.0, 7.0, 7.0],
        [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 1.0, 2.0],
    ];
    let mut r = mulberry32(seed);
    let mut ul = UnleveledLoot::default();
    let mut steps = Vec::new();
    for _ in 0..12 {
        let level = pick(&mut r, &[1.0, 3.0, 10.0, 25.0]);
        let luck = pick(&mut r, &[0.0, 40.0, 50.0, 75.0, 100.0]);
        let shop = r() < 0.3;
        let quality = pick(&mut r, &[0.0, 5.0, 10.0, 15.0, 20.0]);
        let dungeon = r() < 0.4;
        let region = pick(&mut r, &[26.0, 17.0, 60.0, -1.0]);
        let dtype = pick(&mut r, &[0.0, 1.0, 7.0, 13.0, 2.0, 17.0]);
        let w = UnleveledWorld {
            inside_open_shop: shop,
            inside_dungeon: dungeon,
            building_quality: quality,
            region_index: region,
            location_dungeon_type: dtype,
            level,
            luck,
        };
        let op = (r() * 4.0).floor() as u8;
        let l = lists[(r() * 3.0).floor() as usize];
        let ans = match op {
            0 => num(ul.random_material(&w, &mut r, &l)),
            1 => num(ul.random_armor_material(&w, &mut r, &l)),
            2 => {
                ul.pre_transition(&w);
                Value::Null
            }
            _ => {
                ul.exterior_transition();
                Value::Null
            }
        };
        steps.push(json!([
            { "level": level, "luck": luck, "shop": shop, "quality": quality, "dungeon": dungeon, "region": region, "dtype": dtype },
            op, l, ans, state(&ul)
        ]));
    }
    Value::Array(steps)
}

fn dropped(gen: &Gen, a: &[Value]) -> Value {
    let mut r = mulberry32(f(&a[0]) as u32);
    let sw = &a[7];
    let l: Vec<f64> = NAMES.iter().map(|n| f(&sw[n])).collect();
    let luck = if a[5].is_null() { 60.0 } else { f(&a[5]) };
    let level = if a[6].is_null() { 4.0 } else { f(&a[6]) };
    let world = UnleveledWorld { level, luck, region_index: 17.0, ..UnleveledWorld::default() };
    let mut corpse = Corpse {
        mobile_type: f(&a[1]),
        affinity: a[2].as_str().map(str::to_string),
        team: a[3].as_str().map(str::to_string),
        items: items(&a[4]),
    };
    let mut ul = UnleveledLoot::default();
    Raise { gen, r: &mut r, list: &l, world }.unlevel_dropped_loot(&mut ul, &mut corpse);
    json!([items_out(&corpse.items), state(&ul)])
}

#[test]
fn swb_unleveled_matches_js() {
    let mut gen = Gen::new(ItemRules::default());
    let boot = common::cases("swb_unleveled.json").into_iter().find(|c| c[0] == "state").unwrap();
    gen.customs = serde_json::from_value(boot[2]["customs"].clone()).unwrap();
    check("swb_unleveled.json", 380, |name, a| match name {
        "dungeonQuality" => num(u::dungeon_quality(f(&a[0]), f(&a[1]))),
        "shopLevel" => num(u::shop_level(f(&a[0]))),
        "rampMetal" => num(u::ramp_metal(f(&a[0]))),
        "randomHighTier" => num(u::random_high_tier(&mut mulberry32(f(&a[0]) as u32))),
        "materialSwitch" => num(u::material_switch(f(&a[0]), &list(&a[1]))),
        "rolls" => rolls(f(&a[0]) as u32),
        "goldLootPiles" => {
            let mut it = items(&a[0]);
            let mut ul = UnleveledLoot::default();
            let n = ul.gold_loot_piles(&mut it, &mut mulberry32(f(&a[1]) as u32), f(&a[2]), f(&a[3]));
            json!([n, items_out(&it), state(&ul)])
        }
        "droppedLoot" => dropped(&gen, a),
        "state" => json!({ "customs": { "Armor": gen.customs["Armor"], "Weapons": gen.customs["Weapons"] } }),
        _ => panic!("unknown case {name}"),
    });
}
