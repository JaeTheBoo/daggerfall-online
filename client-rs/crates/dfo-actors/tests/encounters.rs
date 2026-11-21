//! Holds `dfo_actors::enemy::encounters` to src/characters/encounterTables.js and src/characters/encounterTableDoor.js: replays
//! conformance/actors/encounters.mjs.

mod common;
use common::*;
use dfo_actors::enemy::encounters::*;

/// The fixture's mod selector.
struct Scripted;
impl EncounterSelector for Scripted {
    fn table(&self, i: usize, _: &EncounterPlace) -> Option<Vec<i64>> {
        i.is_multiple_of(2).then(|| vec![i as i64, i as i64 + 1, 128])
    }
    fn choices(&self, i: usize) -> Vec<Vec<i64>> {
        if i < 10 {
            vec![vec![i as i64], vec![i as i64, 7]]
        } else {
            Vec::new()
        }
    }
}

fn ids(v: &Value) -> Option<Vec<i64>> {
    v.as_array().map(|a| a.iter().map(|x| x.as_i64().unwrap()).collect())
}

fn answer(got: Result<Option<Vec<i64>>, EncounterError>, want: &Value, what: &str) {
    match got {
        Err(_) => assert_eq!(want, "throws", "{what}"),
        Ok(t) => assert_eq!(t, ids(want), "{what}"),
    }
}

#[test]
fn encounters_match_js() {
    let mut door = EncounterDoor::default();
    let base_gen = door.generation();
    let mut modded = false;
    for c in load("encounters") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "tables" => {
                let want: Vec<Vec<i64>> = r.as_array().unwrap().iter().map(|t| ids(t).unwrap()).collect();
                assert_eq!(ENCOUNTER_TABLES.iter().map(|t| t.to_vec()).collect::<Vec<_>>(), want);
            }
            "plain" | "modded" => {
                if f == "modded" && !modded {
                    door.register(Box::new(Scripted));
                    modded = true;
                    assert_eq!(door.generation(), base_gen + 1);
                }
                let index = a[0].as_u64().unwrap() as usize;
                let place = (!a[1].is_null()).then(|| EncounterPlace {
                    local: a[1]["local"].as_bool().unwrap_or(false),
                    dungeon: a[1]["dungeon"].as_bool().unwrap_or(false),
                });
                answer(door.table(index, place, Some(n(&a[2]))), &r["r"], "rolled");
                answer(door.table(index, place, None), &r["bare"], "bare");
                let want: Vec<Vec<i64>> = r["choices"].as_array().unwrap().iter().map(|t| ids(t).unwrap()).collect();
                assert_eq!(door.choices(index), want);
            }
            _ => panic!("unknown case {f}"),
        }
    }
}
