//! Holds `dfo_actors::enemy::static_npc` to src/characters/staticNpc.js: replays conformance/actors/staticnpc.mjs.

mod common;
use common::*;
use dfo_actors::enemy::static_npc::*;

struct Table(Value);
impl FactionLookup for Table {
    fn faction(&self, id: i32) -> Option<FactionRow> {
        let f = &self.0[id.to_string()];
        (!f.is_null()).then(|| FactionRow {
            race: n(&f["race"]) as i32,
            kind: n(&f["type"]) as i32,
            name: f["name"].as_str().unwrap().into(),
        })
    }
}

/// The JS's own draw, held to the arguments it was drawn with.
struct Recorded<'a> {
    want: (i32, i32, i32),
    name: &'a str,
}
impl NameDraw for Recorded<'_> {
    fn draw(&mut self, seed: i32, bank: i32, gender: i32) -> String {
        assert_eq!((seed, bank, gender), self.want, "the draw's arguments");
        self.name.into()
    }
}

fn i(v: &Value) -> i32 {
    n(v) as i32
}

fn check_data(d: &NpcData, w: &Value) {
    let pairs = [
        ("hash", d.hash),
        ("flags", d.flags),
        ("factionID", d.faction_id),
        ("nameSeed", d.name_seed),
        ("gender", d.gender),
        ("race", d.race),
        ("context", d.context),
        ("mapID", d.map_id),
        ("locationID", d.location_id),
        ("buildingKey", d.building_key),
        ("nameBank", d.name_bank),
        ("billboardArchiveIndex", d.billboard_archive_index),
        ("billboardRecordIndex", d.billboard_record_index),
    ];
    for (k, g) in pairs {
        assert_eq!(g, i(&w[k]), "{k} {w}");
    }
}

#[test]
fn static_npc_matches_js() {
    let cases = load("staticnpc");
    let table = Table(cases[0]["r"].clone());
    let mut drawn = 0;
    for c in &cases[1..] {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "race" => {
                assert_eq!(race_from_faction_race(i(&a[0])), r["fromFaction"].as_i64().map(|v| v as i32));
                assert_eq!(faction_race_from_race(i(&a[0])), i(&r["toFaction"]));
            }
            "data" => {
                let p = &a[0];
                let pn = PersonRecord {
                    raw_x: i(&p["rawX"]),
                    raw_y: i(&p["rawY"]),
                    raw_z: i(&p["rawZ"]),
                    flags: i(&p["flags"]),
                    faction_id: i(&p["factionID"]),
                    texture_archive: i(&p["textureArchive"]),
                    texture_record: i(&p["textureRecord"]),
                    position: n(&p["position"]) as i64 as i32,
                };
                let f: Option<&dyn FactionLookup> = if a[4].as_bool().unwrap() { Some(&table) } else { None };
                let mut d = static_npc_data(&pn, i(&a[1]), i(&a[2]), n(&a[3]) as i64 as i32, f, i(&a[5]), i(&a[6]));
                check_data(&d, &r["d"]);
                d.person_name = a[8].as_str().map(String::from);
                let bank = a[7].as_i64().map(|b| b as i32);
                let mut names =
                    Recorded { want: (d.name_seed, bank.unwrap_or(0), d.gender), name: r["drawn"].as_str().unwrap() };
                assert_eq!(static_npc_name(&d, f, bank, &mut names), r["name"].as_str().unwrap(), "name {a}");
                assert_eq!(is_child_npc_data(Some(&d)), r["child"].as_bool().unwrap(), "child {a}");
                drawn += 1;
            }
            "layout" => {
                let d = layout_npc_data(i(&a[0]), i(&a[1]), i(&a[2]), i(&a[3]), Some(&table), i(&a[4]));
                check_data(&d, r);
            }
            "extFlags" => assert_eq!(exterior_npc_flags(i(&a[0]), a[1].as_str()), i(r), "extFlags {a}"),
            _ => panic!("unknown case {f}"),
        }
    }
    assert_eq!(drawn, 1500);
}
