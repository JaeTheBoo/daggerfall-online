//! World of Daggerfall's placement against the JS (conformance/assets/wod.mjs): the vendored prefabs and region
//! packs read, the number grammar, every object classified and transformed, and the same tiles picked, flattened and
//! placed over the same stubs, hash for hash. Skips without the fixture.

use dfo_scene::wod::data::{load_location_prefab, ntfs_compare, try_parse_int32, try_parse_single, validate_value};
use dfo_scene::wod::data::{LocationInstance, LocationPrefab};
use dfo_scene::wod::host::{wod_light_colors, WodWorld};
use dfo_scene::wod::loader::{apply_picks, distance_from_rect, pick_locations_scan, PickEnv, Rect, TileInfo};
use dfo_scene::wod::objects::{
    classify_object, object_matrix, object_normal_matrix, rock_seat_drop, wod_light_position, wod_light_properties,
    Classified,
};
use dfo_scene::wod::pack::{decode_region_pack, encode_region_pack};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32h(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|&x| (x as f32).to_le_bytes()).collect::<Vec<u8>>())
}
fn f64h(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn i32h(v: &[i32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn strh(v: &[String]) -> String {
    fnv(v.join("\n").as_bytes())
}

const NUMBERS: [&str; 24] = [
    "0",
    "-0",
    " 42 ",
    "+7",
    "2147483647",
    "2147483648",
    "-2147483648",
    "-2147483649",
    "007",
    "1.5",
    "625450-103",
    "",
    " ",
    "1,234.5",
    ".5",
    "5.",
    "1e3",
    "-1.25E-2",
    "3.4e39",
    "1e",
    "abc",
    "\t9\n",
    "0x10",
    "00000000000000000000001",
];
const NAMES: [&str; 12] =
    ["41130", "-5", "210.3", "216.0", "479.1", "357.6", "199.2", "1.2.3", "1.", "x", "201.4", " 12 "];

/// wod.mjs tileOf.
fn tile_of(x: i32, y: i32) -> TileInfo {
    TileInfo {
        map_pixel_x: x,
        map_pixel_y: y,
        has_location: (x + y) % 7 == 0,
        world_height: ((x * 3 + y) % 5) as f64,
        // JS `%` on a negative left side answers negative: the index then reads undefined, no region
        region_index: usize::try_from((x + 2 * y) % 5).ok().map(|k| [31, 3, 17, 29, 5][k]),
    }
}
fn paths_of(x: i32, y: i32) -> i32 {
    if (x * 31 + y * 17) % 11 == 0 {
        257
    } else {
        0
    }
}
fn clear_of(_: &str, _: &LocationPrefab, r: Rect) -> bool {
    r.x % 3 != 0
}
/// wod.mjs samplesOf.
fn samples_of(px: i32, py: i32) -> Vec<f32> {
    (0..129 * 129)
        .map(|k: i32| {
            let h = (k + px * 7 + py * 13).wrapping_mul(2654435761u32 as i32) as u32;
            (0.005 + (h % 1000) as f64 / 40000.0) as f32
        })
        .collect()
}

fn vendor() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/world-of-daggerfall")
}
fn sorted_names(dir: &Path, ext: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(ext))
        .collect();
    v.sort_by(|a, b| ntfs_compare(a, b));
    v
}

#[test]
fn world_of_daggerfall_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/wod.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("wod: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");

    // the prefabs
    let mut texts = Vec::new();
    for (n, want) in
        sorted_names(&vendor().join("LocationPrefab"), ".txt").iter().zip(fx["prefabs"].as_array().unwrap())
    {
        let name = n.trim_end_matches(".txt").to_string();
        let t = std::fs::read_to_string(vendor().join("LocationPrefab").join(n)).unwrap();
        let p = load_location_prefab(&t).unwrap().unwrap();
        let o = &p.obj;
        let mut classes = Vec::new();
        for x in o {
            match classify_object(x.kind, &x.name) {
                Classified::Model { model_id } => classes.extend([0.0, model_id.map_or(-1.0, |m| m as f64)]),
                Classified::Flat { archive, record, visible, light, animal, treasure, spawners } => {
                    classes.extend([1.0, archive, record, visible as u8 as f64, light as u8 as f64]);
                    classes.extend([animal as u8 as f64, treasure as u8 as f64]);
                    for s in spawners {
                        classes.extend([s.spawn_type as f64, s.enemy_id as f64, s.quest_id as f64]);
                    }
                }
            }
        }
        let mats: Vec<f64> = o
            .iter()
            .flat_map(|x| object_matrix([x.pos.x, x.pos.y, x.pos.z], x.rot, x.scale).map(|v| v as f64))
            .collect();
        let norms: Vec<f64> = o
            .iter()
            .flat_map(|x| object_normal_matrix(x.rot, x.scale).map_or(vec![-1.0], |m| m.map(|v| v as f64).to_vec()))
            .collect();
        let got = json!({
            "name": name,
            "size": [p.height, p.width, o.len()],
            "ints": i32h(&o.iter().flat_map(|x| [x.kind, x.object_id]).collect::<Vec<_>>()),
            "names": strh(&o.iter().map(|x| x.name.clone()).collect::<Vec<_>>()),
            "floats": f32h(&o.iter().flat_map(|x| [x.pos.x, x.pos.y, x.pos.z, x.scale.x, x.scale.y, x.scale.z,
                x.rot.x, x.rot.y, x.rot.z, x.rot.w]).map(|v| v as f64).collect::<Vec<_>>()),
            "valid": o.iter().map(|x| if validate_value(x.kind, &x.name) { '1' } else { '0' }).collect::<String>(),
            "classes": f64h(&classes),
            "matrices": f32h(&mats),
            "normals": f32h(&norms),
        });
        assert_eq!(&got, want, "prefab {name}");
        texts.push((name, Some(t)));
    }

    // the packs
    let mut regions: Vec<i32> = sorted_names(&vendor().join("Locations"), ".bin")
        .iter()
        .map(|n| n.trim_end_matches(".bin").parse().unwrap())
        .collect();
    regions.sort();
    let bytes_of = |r: i32| std::fs::read(vendor().join("Locations").join(format!("{r}.bin"))).unwrap();
    for (r, want) in regions.iter().zip(fx["packs"].as_array().unwrap()) {
        let b = bytes_of(*r);
        let d = decode_region_pack(&b).unwrap();
        let mut k = 0;
        let files: Vec<(String, Vec<LocationInstance>)> = d
            .files
            .iter()
            .map(|(f, n)| {
                let inst = (0..*n as usize)
                    .map(|_| {
                        let i = LocationInstance {
                            name: d.name[k].clone(),
                            prefab: d.prefab[k].clone(),
                            kind: d.kind[k],
                            world_x: d.world_x[k],
                            world_y: d.world_y[k],
                            terrain_x: d.terrain_x[k],
                            terrain_y: d.terrain_y[k],
                            location_id: d.location_id[k],
                        };
                        k += 1;
                        i
                    })
                    .collect();
                (f.clone(), inst)
            })
            .collect();
        let ints: Vec<i32> = [&d.kind, &d.world_x, &d.world_y, &d.terrain_x, &d.terrain_y, &d.location_id]
            .iter()
            .flat_map(|c| c.iter().copied())
            .collect();
        let strings: Vec<String> = d.name.iter().chain(&d.prefab).cloned().collect();
        let got = json!({
            "region": r,
            "count": d.count,
            "files": strh(&d.files.iter().map(|(f, n)| format!("{f}:{n}")).collect::<Vec<_>>()),
            "strings": strh(&strings),
            "ints": i32h(&ints),
            "roundTrip": encode_region_pack(d.region, &files).unwrap() == b,
        });
        assert_eq!(&got, want, "pack {r}");
    }

    // the readers' grammar and the small laws
    let nums: Vec<f64> = NUMBERS.iter().flat_map(|s| [try_parse_int32(s) as f64, try_parse_single(s) as f64]).collect();
    assert_eq!(json!(f64h(&nums)), fx["numbers"]);
    let valid: String =
        NAMES.iter().flat_map(|n| (0..3).map(move |t| if validate_value(t, n) { '1' } else { '0' })).collect();
    assert_eq!(json!(valid), fx["validate"]);
    let mut names: Vec<String> =
        ["b", "A", "Bandits_1", "rocks", "ROCKS_2", "a_b", "a-b", "Z"].iter().map(|s| s.to_string()).collect();
    names.sort_by(|a, b| ntfs_compare(a, b));
    assert_eq!(json!(strh(&names)), fx["ntfs"]);
    let mut lights = Vec::new();
    for r in -2..=35 {
        let p = wod_light_properties(r);
        lights.extend([p.range, p.intensity]);
        lights.extend(p.color);
        lights.extend(wod_light_position([1.5, 2.0, -3.0], r, 2.6, 1.5));
    }
    assert_eq!(json!(f64h(&lights)), fx["lights"]);
    let seat = [
        rock_seat_drop(10.0, 9.0),
        rock_seat_drop(10.0, 12.0),
        rock_seat_drop(f64::NAN, 1.0),
        rock_seat_drop(3.0, 2.6),
    ];
    assert_eq!(json!(f64h(&seat)), fx["seat"]);
    let lc: Vec<f64> =
        wod_light_colors(4, 1, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], [9.0, 8.0, 7.0]).iter().map(|&v| v as f64).collect();
    assert_eq!(json!(f32h(&lc)), fx["lightColors"]);
    let rect = Rect { x: 5, y: 6, width: 4, height: 3 };
    let ds: Vec<f64> = [[1, 1], [0, 0], [20, 3], [5, 30], [127, 127], [7, 9]]
        .iter()
        .map(|&[x, y]| distance_from_rect(rect, x as f32, y as f32) as f64)
        .collect();
    assert_eq!(json!(f32h(&ds)), fx["distances"]);

    // the tiles
    for mountains in [false, true] {
        let want = &fx["tiles"][if mountains { "mountains" } else { "plain" }];
        let mut w = WodWorld::new(true, mountains);
        for r in w.open(texts.clone(), &regions) {
            w.land(r, &bytes_of(r)).unwrap();
        }
        assert_eq!(json!(w.session.count), want["count"]);
        assert_eq!(json!(w.session.regions), want["regions"]);
        assert_eq!(json!(fnv(&w.mountain_pixels())), want["mountainPixels"]);
        for row in want["rows"].as_array().unwrap() {
            let (x, y) = (row[0].as_i64().unwrap() as i32, row[1].as_i64().unwrap() as i32);
            let tile = tile_of(x, y);
            let picks = w.picks_for(&tile, Some(&paths_of), Some(&clear_of));
            let plain = w.picks_for(&tile, None, None);
            // the pixel walk answers the whole-list scan
            let get = |n: &str| {
                w.prefabs.get(n).and_then(|p| p.as_ref()).filter(|_| mountains || !n.starts_with("WOD_Mountain_"))
            };
            let env = PickEnv { get_prefab: &get, paths_point: None, site_clear: None };
            let scan: Vec<usize> = pick_locations_scan(&tile, &w.session, &env).iter().map(|p| p.index).collect();
            assert_eq!(scan, plain.iter().map(|p| p.pick.index).collect::<Vec<_>>(), "scan ({x}, {y})");
            let mut samples = samples_of(x, y);
            let raw: Vec<_> = picks.iter().map(|p| p.pick.clone()).collect();
            let (averages, rect) = apply_picks(&mut samples, &raw, 0.0);
            let pl = WodWorld::placements(&picks, &averages);
            let mut pk = Vec::new();
            for p in &picks {
                let r = p.pick.rect;
                pk.extend([p.pick.index as i32, p.pick.flatten as i32, r.x, r.y, r.width, r.height, p.location_id]);
            }
            let mut av: Vec<f64> = averages.iter().map(|&a| a as f64).collect();
            if let Some(r) = rect {
                av.extend([r.x_min, r.x_max, r.y_min, r.y_max].map(|v| v as f64));
            }
            let mut out: Vec<f64> = Vec::new();
            for m in &pl.models {
                out.extend([m.model_id as f64, m.object_id as f64, m.pick as f64]);
                out.extend(m.matrix.map(|v| v as f64));
                if let Some(n) = m.normal_matrix {
                    out.extend(n.map(|v| v as f64));
                }
            }
            for l in [&pl.flats, &pl.lights, &pl.animals] {
                out.push(-1.0);
                for f in l {
                    out.extend([f.archive, f.record]);
                    out.extend(f.base.map(|v| v as f64));
                    out.extend([f.scale.x, f.scale.y, f.scale.z].map(|v| v as f64));
                }
            }
            for s in &pl.spawners {
                let sp = s.spawner;
                out.extend([sp.spawn_type, sp.enemy_id, sp.quest_id].map(|v| v as f64));
                out.extend([s.archive, s.record]);
                out.extend(s.base.map(|v| v as f64));
                out.extend([s.scale_y as f64, s.treasure as u8 as f64, s.location_id as f64, s.object_id as f64]);
            }
            out.push(pl.stopped as u8 as f64);
            let samples_bytes: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
            let got = json!([
                x,
                y,
                i32h(&pk),
                i32h(&plain.iter().map(|p| p.pick.index as i32).collect::<Vec<_>>()),
                f32h(&av),
                fnv(&samples_bytes),
                f32h(&out),
            ]);
            assert_eq!(&got, row, "tile ({x}, {y}) mountains {mountains}");
        }
    }
}
