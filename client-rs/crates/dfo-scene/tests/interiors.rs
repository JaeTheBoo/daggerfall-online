//! Whole dungeons, lairs past the Bay and interiors match the JS (conformance/assets/interiors.mjs): every MAPS.BSA
//! dungeon's block list at each size; a few dungeons and two lairs laid out block by block (models, doors, actions,
//! static doors, flats, markers, water, texture table); every RMB interior; the tavern block's rooms in detail with
//! their lights, and its building doors. Skips without ARENA2 or the fixture.
use std::collections::HashMap;
use std::path::PathBuf;

use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_scene::build::{all_locations, billboard_size, read_arena2};
use dfo_scene::doors::StaticDoor;
use dfo_scene::dungeon::{self, BlockRef, DungeonSite, DungeonSize, CURATED_RECORDS};
use dfo_scene::interior::{self, InteriorLayout, InteriorModel};
use dfo_scene::mat::Mat4;
use dfo_scene::mesh::{model_doors, model_mesh, ModelDoor};
use dfo_scene::rdb::{Action, RdbLayout};
use dfo_scene::rmb;
use serde_json::{json, Value};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(m: &Mat4) -> String {
    fnv(&m.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
/// fnv over JSON.stringify of the value (serde_json's compact form is the same for strings, integers and null).
fn text(v: &Value) -> Value {
    Value::String(fnv(serde_json::to_string(v).unwrap().as_bytes()))
}
fn point(p: Option<[f64; 3]>) -> Value {
    p.map_or(Value::Null, |p| Value::String(f64s(&p)))
}

fn fixture() -> Option<(PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/interiors.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

/// Models read once: their doors and lowest y (the layouts' unit-size pre-pass).
struct Models<'a> {
    arch: Arch3dFile<'a>,
    cache: HashMap<u32, Option<InteriorModel>>,
}

impl Models<'_> {
    fn get(&mut self, id: u32) -> Option<InteriorModel> {
        if !self.cache.contains_key(&id) {
            let m = self.arch.record_index(id).map(|i| {
                let mesh = self.arch.mesh(i).unwrap();
                let positions = model_mesh(&mesh, |_, _| (1.0, 1.0)).positions;
                InteriorModel { lowest_y: interior::lowest_y(&positions), doors: model_doors(&mesh) }
            });
            self.cache.insert(id, m);
        }
        self.cache[&id].clone()
    }
    fn doors(&mut self, id: u32) -> Vec<ModelDoor> {
        self.get(id).map_or_else(Vec::new, |m| m.doors)
    }
}

fn plan_rows(blocks: &[BlockRef]) -> Value {
    json!(blocks.iter().map(|b| json!([b.name, b.x, b.z, u8::from(b.starting)])).collect::<Vec<_>>())
}

fn door_row(d: &StaticDoor) -> Value {
    let mut v = vec![d.door_type as u8 as f64, d.block_index as f64, d.record_index as f64, d.door_index as f64];
    v.extend(d.centre.iter().chain(&d.normal).chain(&d.size));
    json!([f32s(&d.matrix), f64s(&v)])
}

fn action_row(position: usize, a: &Option<Action>) -> Value {
    let Some(a) = a else { return Value::Null };
    let mut v = vec![
        a.sound_index as f64,
        a.duration as f64,
        a.magnitude as f64,
        a.axis_raw as f64,
        a.trigger_flag as f64,
        a.action_flag as f64,
        f64::from(u8::from(a.is_flat)),
    ];
    v.extend(a.rotation.iter().chain(&a.translation));
    v.extend([a.next_object as f64, a.previous_object as f64]);
    json!([position, a.description, f64s(&v)])
}

fn block_rows(l: &RdbLayout) -> Value {
    let models: Vec<Value> =
        l.placements.iter().chain(&l.action_doors).map(|p| json!([p.model_id, f32s(&p.matrix)])).collect();
    let doors: Vec<Value> =
        l.door_info.iter().map(|d| json!([d.position, d.load_id, d.starting_lock, u8::from(d.disabled)])).collect();
    let actions: Vec<Value> = l
        .placement_info
        .iter()
        .map(|o| action_row(o.position, &o.action))
        .chain(l.door_info.iter().map(|d| action_row(d.position, &d.action)))
        .chain(l.flat_info.iter().map(|o| action_row(o.position, &o.action)))
        .collect();
    let flats: Vec<Value> = l.flats.iter().map(|f| json!([f.archive, f.record, f64s(&f.pos)])).collect();
    json!({
        "models": text(&json!(models)),
        "doors": text(&json!(doors)),
        "actions": text(&json!(actions)),
        "exitDoors": text(&json!(l.exit_doors.iter().map(door_row).collect::<Vec<_>>())),
        "flats": text(&json!(flats)),
        "water": [l.water_level, u8::from(l.castle_block)],
        "start": point(l.start_marker),
        "enter": point(l.enter_marker),
    })
}

/// A laid dungeon against its fixture row.
fn check_dungeon(
    blocks: &BlocksFile,
    models: &mut Models,
    site: &DungeonSite,
    plan: &[BlockRef],
    want: &Value,
    what: &str,
) {
    assert_eq!(plan_rows(plan), want["plan"], "{what} plan");
    let d = dungeon::layout_dungeon(blocks, site, plan, |id| models.doors(id)).unwrap();
    assert_eq!(json!(d.texture_table), want["table"], "{what} table");
    assert_eq!(point(d.start_marker), want["start"], "{what} start");
    assert_eq!(point(d.enter_marker), want["enter"], "{what} enter");
    let wb = want["blocks"].as_array().unwrap();
    assert_eq!(wb.len(), d.blocks.len(), "{what} blocks");
    for (w, b) in wb.iter().zip(&d.blocks) {
        assert_eq!(w["name"], json!(b.name), "{what}");
        let o = w["origin"].as_array().unwrap();
        assert_eq!([o[0].as_f64().unwrap(), o[1].as_f64().unwrap()], b.origin, "{what} {} origin", b.name);
        let got = block_rows(&b.layout);
        for k in ["models", "doors", "actions", "exitDoors", "flats", "water", "start", "enter"] {
            assert_eq!(got[k], w[k], "{what} block {} {k}", b.name);
        }
    }
}

fn interior_rows(l: &InteriorLayout) -> Value {
    let placements: Vec<Value> =
        l.placements.iter().map(|p| json!([p.placed.model_id, p.object_type, f32s(&p.placed.matrix)])).collect();
    let doors: Vec<Value> =
        l.action_doors.iter().map(|d| json!([d.placed.model_id, f32s(&d.placed.matrix), d.open_rotation])).collect();
    json!({
        "placements": text(&json!(placements)),
        "actionDoors": text(&json!(doors)),
        "flats": text(&json!(l.flats.iter().map(|f| json!([f.archive, f.record, f64s(&f.pos)])).collect::<Vec<_>>())),
        "markers": text(&json!(l.markers.iter().map(|m| json!([m.record, f64s(&m.pos)])).collect::<Vec<_>>())),
        "doors": text(&json!(l.doors.iter().map(door_row).collect::<Vec<_>>())),
        "spawns": text(&json!(l.spawn_points.iter().map(|p| f64s(p)).collect::<Vec<_>>())),
    })
}

#[test]
fn dungeons_and_interiors_match_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("interiors: no ARENA2 or fixture, skipped");
        return;
    };
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let arch_b = read_arena2(&arena2, "ARCH3D.BSA").unwrap();
    let mut models = Models { arch: Arch3dFile::new(&arch_b).unwrap(), cache: HashMap::new() };
    let (maps_b, climate_b, politic_b) = (
        read_arena2(&arena2, "MAPS.BSA").unwrap(),
        read_arena2(&arena2, "CLIMATE.PAK").unwrap(),
        read_arena2(&arena2, "POLITIC.PAK").unwrap(),
    );
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).unwrap();
    let rows = all_locations(&maps);
    let at = |r: &Value, l: &Value| {
        let (r, l) = (r.as_u64().unwrap() as usize, l.as_u64().unwrap() as usize);
        rows.iter().find(|x| x.region_index == r && x.location_index == l).unwrap()
    };

    // The curated records' table is the JS's.
    let curated: Vec<Value> =
        CURATED_RECORDS.iter().map(|r| json!({"n": r.n, "base": r.base, "types": r.types})).collect();
    assert_eq!(json!(curated), fx["curated"]);

    // Every dungeon's block lists.
    let plans = fx["plans"].as_array().unwrap();
    assert!(plans.len() > 4000, "fixture covers {} dungeons", plans.len());
    let mut bad = Vec::new();
    for p in plans {
        let loc = at(&p["region"], &p["location"]);
        let site = DungeonSite::of_location(loc).unwrap();
        let mut same =
            text(&plan_rows(&dungeon::plan_dungeon(&site, dungeon::online_size(&site, false), false).blocks))
                == p["online"];
        for (k, size) in [("small", DungeonSize::Small), ("medium", DungeonSize::Medium)] {
            if !p[k].is_null() {
                same &= text(&plan_rows(&dungeon::plan_dungeon(&site, size, false).blocks)) == p[k];
            }
        }
        if !same {
            bad.push(loc.name.clone());
        }
    }
    assert!(bad.is_empty(), "{} dungeon plans differ: {:?}", bad.len(), &bad[..bad.len().min(20)]);

    // Dungeons laid out.
    for d in fx["dungeons"].as_array().unwrap() {
        let loc = at(&d["region"], &d["location"]);
        let site = DungeonSite::of_location(loc).unwrap();
        let plan = dungeon::plan_dungeon(&site, dungeon::online_size(&site, false), false);
        check_dungeon(&blocks, &mut models, &site, &plan.blocks, d, &loc.name);
    }

    // Lairs past the Bay.
    let templates = dungeon::lair_templates(&rows);
    let pools = dungeon::lair_pools(&templates);
    for l in fx["lairs"].as_array().unwrap() {
        let (px, py) = (l["px"].as_i64().unwrap() as i32, l["py"].as_i64().unwrap() as i32);
        assert!(!(0..1000).contains(&px), "a lair past the Bay");
        let c = dungeon::lair_cell_of(px, py).unwrap();
        assert_eq!(json!(c), l["c"]);
        let template = dungeon::lair_template_at(&templates, l["kind"].as_u64().unwrap() as u32, c).unwrap();
        assert_eq!(json!(template.map_table_data.map_id as u32), l["template"]);
        let wc = l["worldClimate"].as_i64().unwrap() as i32;
        let site = dungeon::lair_site_of(template, &pools, c, wc, 300).unwrap();
        assert_eq!(json!(site.map_id), l["mapId"]);
        assert_eq!(plan_rows(&site.blocks), l["lairPlan"], "lair plan");
        let plan = dungeon::plan_dungeon(&site, dungeon::online_size(&site, false), false);
        assert_eq!(json!(plan.curated), l["curated"], "lair curated");
        check_dungeon(&blocks, &mut models, &site, &plan.blocks, l, "lair");
    }

    // The tavern block's rooms, lights and building doors.
    let detail = &fx["interiorDetail"];
    let name = detail["block"].as_str().unwrap();
    let index = blocks.block_index(name).unwrap();
    let b = blocks.block(index).unwrap();
    let rmb_block = b.rmb_block.as_ref().unwrap();
    let palette = DfPalette::from_file(&read_arena2(&arena2, "ART_PAL.COL").unwrap(), "ART_PAL.COL").unwrap();
    let t210_b = read_arena2(&arena2, &tex_name(210)).unwrap();
    let t210 = TextureFile::load(&t210_b, &tex_name(210), Some(palette)).unwrap();
    for w in detail["records"].as_array().unwrap() {
        let record = w["record"].as_u64().unwrap() as usize;
        let l = interior::layout_interior(rmb_block, index, record, |id| models.get(id)).unwrap();
        let got = interior_rows(&l);
        for k in ["placements", "actionDoors", "flats", "markers", "doors", "spawns"] {
            assert_eq!(got[k], w[k], "{name}:{record} {k}");
        }
        let lights = interior::interior_lights(&l.flats, |r| billboard_size(&t210, r));
        let want = w["lights"].as_array().unwrap();
        assert_eq!(want.len(), lights.len(), "{name}:{record} lights");
        for (w, li) in want.iter().zip(&lights) {
            let w = w.as_array().unwrap();
            assert_eq!(w[0], json!(f64s(&[li.pos[0], li.pos[1], li.pos[2], li.range])), "{name}:{record} light");
            // Intensity and colour are short literals, which serde_json reads exactly.
            let n: Vec<f64> = w[1..].iter().map(|v| v.as_f64().unwrap()).collect();
            assert_eq!([n[1], n[2], n[3]].map(|c| (c * n[0]) as f32), li.color);
        }
    }
    let doors = rmb::building_doors(rmb_block, index, |id| models.doors(id));
    assert_eq!(json!(doors.iter().map(door_row).collect::<Vec<_>>()), detail["buildingDoors"]);
    assert!(
        doors.iter().all(|d| interior::has_interior(rmb_block, d.record_index)),
        "every building door opens a room"
    );

    // Every interior.
    let all = fx["interiors"].as_array().unwrap();
    assert!(all.len() > 5000, "fixture covers {} interiors", all.len());
    let mut bad = Vec::new();
    for row in all {
        let name = row["name"].as_str().unwrap();
        let record = row["record"].as_u64().unwrap() as usize;
        let index = blocks.block_index(name).unwrap();
        let b = blocks.block(index).unwrap();
        let l = interior::layout_interior(b.rmb_block.as_ref().unwrap(), index, record, |id| models.get(id)).unwrap();
        let r = interior_rows(&l);
        // The JS hashes the record's values in its key order.
        let values = json!(["placements", "actionDoors", "flats", "markers", "doors", "spawns"].map(|k| r[k].clone()));
        if text(&values) != row["hash"] {
            bad.push(format!("{name}:{record}"));
        }
    }
    assert!(bad.is_empty(), "{} interiors differ: {:?}", bad.len(), &bad[..bad.len().min(20)]);
}
