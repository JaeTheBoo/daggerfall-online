//! The places past the Bay match the JS (conformance/assets/places.mjs): every countryside place's template off the
//! baked roll, and on sample pixels of each kind (a capital's slice, the Imperial City's, an Arena place, the
//! countryside's, a Bay town by its pixel) the grid, its names, its climate and the blocks it lays where. Skips without
//! ARENA2, the fixture or the bake.
use std::path::PathBuf;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_scene::build::{all_locations, bay_row_at, load_place, read_arena2, RMB_SIDE};
use dfo_scene::places::{place_at, PlacesBake, Stand, Templates, TownGrid};
use serde_json::Value;

fn fixture() -> Option<(PathBuf, Value, PlacesBake)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/places.json");
    let text = std::fs::read_to_string(p).ok()?;
    let bake = PlacesBake::load_default().ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON"), bake))
}

/// A laid cell: its block's name, x, y, origin x and origin z.
type Cell = (String, usize, usize, f64, f64);

/// The cells BLOCKS.BSA serves, as layoutLocation lays them.
fn laid(blocks: &BlocksFile, g: &TownGrid) -> Vec<Cell> {
    let mut out = Vec::new();
    for y in 0..g.height {
        for x in 0..g.width {
            let name = blocks.check_name(&g.block_names[y * g.width + x]);
            if name.is_empty() || blocks.block_by_name(&name).map_or(true, |b| b.rmb_block.is_none()) {
                continue;
            }
            out.push((name, x, y, x as f64 * RMB_SIDE, y as f64 * RMB_SIDE));
        }
    }
    out
}

#[test]
fn the_places_past_the_bay_match_the_js() {
    let Some((arena2, fx, bake)) = fixture() else {
        eprintln!("skipped: no ARENA2, places fixture or places bake (node conformance/run-all.mjs)");
        return;
    };
    let (maps_b, climate_b, politic_b) = (
        read_arena2(&arena2, "MAPS.BSA").unwrap(),
        read_arena2(&arena2, "CLIMATE.PAK").unwrap(),
        read_arena2(&arena2, "POLITIC.PAK").unwrap(),
    );
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).unwrap();
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let templates = Templates::new(&all_locations(&maps));

    // The bake is the fixture's.
    let b = &fx["bake"];
    assert_eq!(b["arena"].as_u64().unwrap() as usize, bake.arena.len());
    assert_eq!(b["country"].as_u64().unwrap() as usize, bake.country.len());
    for (k, c) in b["capitals"].as_array().unwrap().iter().enumerate() {
        let pin = bake.capitals[k].as_ref();
        assert_eq!(c[0].as_i64(), pin.map(|p| p.px as i64), "capital {k}");
        assert_eq!(c[1].as_i64(), pin.map(|p| p.py as i64), "capital {k}");
    }

    // Every countryside place's template, off the pixel's hash, is the one the JS rolled.
    let mut wrong = 0;
    for (&(px, py), c) in &bake.country {
        let t = templates.country_template(c.kind, px, py).map(|l| l.map_table_data.map_id as u32);
        if t != Some(c.template) {
            wrong += 1;
        }
    }
    assert_eq!(wrong, 0, "countryside templates that differ from the JS's");

    let samples = fx["samples"].as_array().unwrap();
    assert!(samples.iter().any(|s| s["kind"] == "capital" && s["k"] == 0), "the Imperial City is sampled");
    for s in samples {
        let (px, py) = (s["px"].as_i64().unwrap() as i32, s["py"].as_i64().unwrap() as i32);
        let what = format!("{} at ({px}, {py})", s["kind"]);
        let grid = if s["kind"] == "bay" {
            let (r, l) = bay_row_at(&maps, px, py).unwrap();
            let loc = maps.location(r, l).unwrap();
            assert_eq!(s["name"].as_str().unwrap(), loc.name, "{what}");
            let ed = &loc.exterior.exterior_data;
            TownGrid {
                width: ed.width as usize,
                height: ed.height as usize,
                block_names: ed.block_names.clone(),
                climate: loc.climate,
            }
        } else {
            let (stand, grid) = place_at(&bake, &templates, &blocks, px, py).unwrap_or_else(|| panic!("{what}"));
            match (s["kind"].as_str().unwrap(), &stand) {
                ("capital", Stand::Capital { k, s: slice }) => {
                    assert_eq!(s["k"].as_u64().unwrap() as usize, *k, "{what}");
                    assert_eq!(s["s"].as_u64().unwrap() as usize, *slice, "{what}");
                }
                ("arena", Stand::Arena { template, .. }) | ("country", Stand::Country { template, .. }) => {
                    assert_eq!(s["template"].as_u64().unwrap() as u32, *template, "{what}");
                }
                (kind, stand) => panic!("{what}: a {kind} in the JS, {stand:?} here"),
            }
            grid
        };
        assert_eq!(s["width"].as_u64().unwrap() as usize, grid.width, "{what}");
        assert_eq!(s["height"].as_u64().unwrap() as usize, grid.height, "{what}");
        // The Imperial City's plan is its own law, not ported: its names are not compared, only that none of them
        // is a block of the game's (below).
        if s["k"] != 0 {
            let names: Vec<&str> = s["blockNames"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
            assert_eq!(names, grid.block_names, "{what}");
        }
        let c = &s["climate"];
        assert_eq!(c["climateType"].as_i64().unwrap() as i32, grid.climate.climate_type, "{what}");
        assert_eq!(c["groundArchive"].as_i64().unwrap() as i32, grid.climate.ground_archive, "{what}");
        assert_eq!(c["natureArchive"].as_i64().unwrap() as i32, grid.climate.nature_archive, "{what}");
        let want: Vec<Cell> = s["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| {
                let n = |i: usize| b[i].as_f64().unwrap();
                (b[0].as_str().unwrap().to_string(), n(1) as usize, n(2) as usize, n(3), n(4))
            })
            .collect();
        assert_eq!(want, laid(&blocks, &grid), "{what}");
    }
}

#[test]
fn a_place_loads_by_its_pixel_anywhere_in_tamriel() {
    let Some((arena2, fx, bake)) = fixture() else {
        eprintln!("skipped: no ARENA2, places fixture or places bake (node conformance/run-all.mjs)");
        return;
    };
    let samples = fx["samples"].as_array().unwrap();
    // A capital (Mournhold), an Arena place, a countryside town past the Bay and a Bay town: each lays a model of
    // every block BLOCKS.BSA serves on its grid.
    for kind in ["capital", "arena", "country", "bay"] {
        let s = samples.iter().find(|s| s["kind"] == kind && s["k"] != 0 && s["blocks"].as_array().unwrap().len() > 1);
        let s = s.unwrap_or_else(|| panic!("no {kind} sample"));
        let (px, py) = (s["px"].as_i64().unwrap() as i32, s["py"].as_i64().unwrap() as i32);
        let built = load_place(&arena2, &bake, px, py).unwrap().unwrap_or_else(|| panic!("{kind} at ({px}, {py})"));
        assert!(built.scene.meshes.len() > s["blocks"].as_array().unwrap().len(), "{kind}: its models and grounds");
        assert!(!built.textures.is_empty(), "{kind}");
    }
    // The Imperial City's slice stands, and lays none of the game's blocks.
    let ic = bake.capitals[0].as_ref().unwrap();
    let built = load_place(&arena2, &bake, ic.px, ic.py).unwrap().unwrap();
    assert!(built.scene.meshes.is_empty());
    // A pixel past the Bay that nothing stands on: none.
    let empty = (-200..-100).find(|&x| bake.arena_on(x, 300).is_none() && !bake.country.contains_key(&(x, 300)));
    assert!(load_place(&arena2, &bake, empty.unwrap(), 300).unwrap().is_none());
}
