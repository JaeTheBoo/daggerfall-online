//! Holds `dfo_actors::enemy::people` to src/characters/exteriorNpcs.js and src/characters/interiorPeople.js: replays conformance/actors/people.mjs.

mod common;
use common::*;
use dfo_actors::enemy::people::*;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| n(v))
}

fn flat(v: &Value) -> BlockFlat {
    BlockFlat {
        x: n(&v["x"]),
        y: n(&v["y"]),
        z: n(&v["z"]),
        archive: n(&v["archive"]) as i64,
        record: n(&v["record"]) as i64,
        faction_id: v["factionID"].as_i64(),
        flags: v["flags"].as_i64(),
        raw_x: n(&v["rawX"]),
        raw_y: n(&v["rawY"]),
        raw_z: n(&v["rawZ"]),
        record_position: opt(&v["recordPosition"]),
    }
}

fn check_stand(g: &PersonStand, w: &Value) {
    for (k, v) in [("x", g.x), ("y", g.y), ("z", g.z), ("rawX", g.raw_x), ("rawY", g.raw_y), ("rawZ", g.raw_z)] {
        check(k, v, &w[k]);
    }
    for (k, v) in [("textureArchive", g.texture_archive), ("textureRecord", g.texture_record), ("flags", g.flags)] {
        assert_eq!(v as f64, n(&w[k]), "{k} {w}");
    }
    assert_eq!(g.faction_id, w["factionID"].as_i64(), "factionID {w}");
    assert_eq!(g.position, opt(&w["position"]));
    assert_eq!(g.context.map(|c| c as i64), w["context"].as_i64());
}

#[test]
fn people_match_js() {
    for c in load("people") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "street" => {
                let flats: Vec<BlockFlat> = a[0].as_array().unwrap().iter().map(flat).collect();
                let got: Vec<usize> = collect_exterior_npcs(&flats)
                    .iter()
                    .map(|f| flats.iter().position(|x| std::ptr::eq(x, *f)).unwrap())
                    .collect();
                let want: Vec<usize> = r.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
                assert_eq!(got, want);
            }
            "record" => check_stand(&exterior_npc_record(&flat(&a[0]), a[1].as_str()), r),
            "interior" => {
                let recs: Vec<PeopleRecord> = a[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| PeopleRecord {
                        x_pos: n(&v["xPos"]),
                        y_pos: n(&v["yPos"]),
                        z_pos: n(&v["zPos"]),
                        texture_archive: n(&v["textureArchive"]) as i64,
                        texture_record: n(&v["textureRecord"]) as i64,
                        faction_id: n(&v["factionID"]) as i64,
                        flags: n(&v["flags"]) as i64,
                        cast_pos: (!v["castPos"].is_null())
                            .then(|| [n(&v["castPos"][0]), n(&v["castPos"][1]), n(&v["castPos"][2])]),
                        position: opt(&v["position"]),
                    })
                    .collect();
                let got = collect_interior_people(&recs);
                for (g, w) in got.iter().zip(r.as_array().unwrap()) {
                    check_stand(g, w);
                }
            }
            "visible" => {
                let b = |i: usize| a[i].as_bool().unwrap();
                let ask = BuildingAsk {
                    building_type: a[0].as_i64(),
                    faction_id: n(&a[1]) as i64,
                    shop: b(2),
                    open: b(3),
                    owned: b(4),
                    hall_anytime: b(5),
                    member: b(6),
                };
                assert_eq!(people_are_visible(&ask, b(7)), r["visible"].as_bool().unwrap(), "visible {a}");
                assert_eq!(
                    update_npc_presence(a[0].as_i64(), b(2), b(3), b(7)),
                    r["presence"].as_bool().unwrap(),
                    "presence {a}"
                );
            }
            _ => panic!("unknown case {f}"),
        }
    }
}
