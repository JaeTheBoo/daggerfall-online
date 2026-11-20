//! Holds `dfo_actors::enemy::meaner` to the two Meaner Monsters edits: replays conformance/actors/meaner.mjs.

mod common;
use common::*;
use dfo_actors::enemy::meaner::*;

fn row(v: &Value) -> StatRow {
    let g = |k: &str| n(&v[k]) as i32;
    StatRow {
        level: g("level"),
        min_health: g("minHealth"),
        max_health: g("maxHealth"),
        armor_value: g("armorValue"),
        min_damage: g("minDamage"),
        max_damage: g("maxDamage"),
        min_damage_2: g("minDamage2"),
        max_damage_2: g("maxDamage2"),
        min_damage_3: g("minDamage3"),
        max_damage_3: g("maxDamage3"),
    }
}

#[test]
fn meaner_matches_js() {
    let mut rows = 0;
    for c in load("meaner") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        let id = n(&a[0]) as i64;
        match f {
            "row" => {
                let (base, on) = (row(&a[1]), a[2].as_bool().unwrap());
                assert_eq!(apply_meaner_monsters(id, base, on), row(&r["mod"]), "mod {id} {on}");
                assert_eq!(meaner_monsters_row(id, base, on), row(&r["pcaao"]), "pcaao {id} {on}");
                rows += 1;
            }
            "has" => {
                assert_eq!(meaner_monsters_edit(id).is_some(), r["mod"].as_bool().unwrap(), "has mod {id}");
                assert_eq!(pcaao_meaner_monsters_edit(id).is_some(), r["pcaao"].as_bool().unwrap(), "has pcaao {id}");
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert_eq!(rows, 602);
}
