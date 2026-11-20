//! Matches conformance/assets/world.mjs: the continent's ground past the Bay (groundWoods), the climates, DFU's nature
//! scatter, the water corners, a town's DFU stamp and flattening and the streaming grid, against the JS. Skips without
//! ARENA2, the fixture or the continent's bake (`node conformance/run-all.mjs` writes both).
use std::collections::HashMap;
use std::path::PathBuf;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{world_climate_settings, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::location::{set_location_tiles, set_location_tiles_with};
use dfo_terrain::nature::{layout_nature, NatureFlat};
use dfo_terrain::stream::{Frame, StreamState};
use dfo_terrain::water::{water_mask_table, water_tiles};
use dfo_terrain::{build_grid, build_location_pixel, build_pixel, HeightSource};
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn fnv_f32(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

fn fnv_f64(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

fn flats_hash(flats: &[NatureFlat]) -> String {
    fnv_f64(&flats.iter().flat_map(|f| [f.record as f64, f.x, f.y, f.z]).collect::<Vec<_>>())
}

fn read_arena2(arena2: &std::path::Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

/// The bake's 12 x 12 window about a pixel, as world.mjs windowOf hashes it.
fn window(c: &Continent, x: i32, y: i32) -> (String, String, String) {
    let (mut h, mut k, mut b) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..12 {
        for i in 0..12 {
            let (wx, wy) = (x - 4 + i, y - 4 + j);
            h.push(c.height_byte(wx, wy));
            k.push(c.climate(wx, wy) as u8);
            b.push(c.basin(wx, wy));
        }
    }
    (fnv(&h), fnv(&k), fnv_f64(&b))
}

fn as_i32(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

#[test]
fn matches_the_js_world() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("world: no ARENA2, skipped");
        return;
    };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/world.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("world: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let continent = match Continent::load_default() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("world: no continent bake ({e}), skipped (node conformance/run-all.mjs)");
            return;
        }
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let fit = &fx["fit"];
    assert_eq!(
        continent.fit,
        (fit["ox"].as_f64().unwrap(), fit["oy"].as_f64().unwrap(), fit["ppu"].as_f64().unwrap()),
        "the bake is of another fit: run node conformance/run-all.mjs"
    );

    let woods_bytes = read_arena2(&arena2, "WOODS.WLD");
    let bay = WoodsFile::new(&woods_bytes).unwrap();
    let (mb, cb, pb) =
        (read_arena2(&arena2, "MAPS.BSA"), read_arena2(&arena2, "CLIMATE.PAK"), read_arena2(&arena2, "POLITIC.PAK"));
    let maps = MapsFile::new(&mb, &cb, &pb).unwrap();
    let ground = GroundWoods { bay: &bay, continent: &continent };

    assert_eq!(fnv(&water_mask_table(false)), fx["water"]["law"]);
    assert_eq!(fnv(&water_mask_table(true)), fx["water"]["drawn"]);

    let pixels = fx["pixels"].as_array().unwrap();
    assert!(pixels.len() >= 13);
    for want in pixels {
        let (px, py) = (as_i32(&want["px"]), as_i32(&want["py"]));
        let at = format!("{} ({px}, {py})", want["name"].as_str().unwrap());
        let (h, k, b) = window(&continent, px, py);
        assert_eq!(h, want["window"]["heights"], "{at}: the bake's heights (stale bake? run-all)");
        assert_eq!(k, want["window"]["climates"], "{at}: the bake's climates");
        assert_eq!(b, want["window"]["basin"], "{at}: the bake's basin");
        let climate = ground.climate(&maps, px, py);
        assert_eq!(climate, as_i32(&want["climate"]), "{at}: climate");
        assert_eq!(ground.height(px, py) as i64, want["height"].as_i64().unwrap(), "{at}: height byte");
        let t = build_pixel(&ground, px, py).unwrap();
        for s in want["strides"].as_array().unwrap() {
            let stride = s["stride"].as_u64().unwrap() as usize;
            let at = format!("{at} stride {stride}");
            assert_eq!(fnv_f32(&t.samples), s["samples"], "{at}: samples");
            assert_eq!(fnv(&t.tilemap), s["tilemap"], "{at}: tilemap");
            assert_eq!(fnv(&t.tilemap_bytes), s["tilemapBytes"], "{at}: tilemap bytes");
            let grid = build_grid(&ground, px, py, &t.samples, stride);
            assert_eq!(fnv_f32(&grid.positions), s["positions"], "{at}: positions");
            assert_eq!(fnv_f32(&grid.normals), s["normals"], "{at}: normals");
            if stride == 1 {
                let ct = world_climate_settings(climate).climate_type;
                let flats = layout_nature(&t.samples, &t.tilemap, px, py, ground.height(px, py), ct, None);
                assert_eq!(flats.len() as u64, s["flats"].as_u64().unwrap(), "{at}: flats");
                assert_eq!(flats_hash(&flats), s["flatsHash"], "{at}: flats");
                assert_eq!(fnv(&water_tiles(&t.tilemap_bytes).corners), s["water"], "{at}: water corners");
            }
        }
    }

    let bb = read_arena2(&arena2, "BLOCKS.BSA");
    let blocks = BlocksFile::new(&bb).unwrap();
    for want in fx["towns"].as_array().unwrap() {
        let loc = maps
            .location(want["region"].as_u64().unwrap() as usize, want["location"].as_u64().unwrap() as usize)
            .unwrap();
        let at = want["name"].as_str().unwrap().to_string();
        assert_eq!(loc.name, at);
        let (px, py) = dfo_assets::maps::longitude_latitude_to_map_pixel(
            loc.map_table_data.longitude as i32,
            loc.map_table_data.latitude as i32,
        );
        assert_eq!((px, py), (as_i32(&want["px"]), as_i32(&want["py"])), "{at}: pixel");
        let mut stamp = vec![0u8; 128 * 128];
        let rect = set_location_tiles(&loc, &blocks, &mut stamp).unwrap();
        assert_eq!(fnv(&stamp), want["stamp"], "{at}: stamp");
        let r = &want["rect"];
        assert_eq!(
            (rect.x_min, rect.x_max, rect.y_min, rect.y_max),
            (as_i32(&r["xMin"]), as_i32(&r["xMax"]), as_i32(&r["yMin"]), as_i32(&r["yMax"])),
            "{at}: rect"
        );
        // The same blocks served as the port's own (undried), under names BLOCKS.BSA does not hold, stamp the same.
        let mut own_loc = loc.clone();
        let (mut own, mut bare) = (HashMap::new(), HashMap::new());
        for (i, name) in own_loc.exterior.exterior_data.block_names.iter_mut().enumerate() {
            let Some(index) = blocks.block_index(&blocks.check_name(name)) else { continue };
            let Some(rmb) = blocks.block(index).unwrap().rmb_block else { continue };
            // An own block of the BSA's own name, with no ground under the record limit, shadows the BSA block.
            let mut none = rmb.clone();
            none.fld_header.ground_data.ground_tiles.iter_mut().flatten().for_each(|t| t.texture_record = 63);
            bare.insert(name.clone(), none);
            *name = format!("OWN{i}.RMB");
            own.insert(name.clone(), rmb);
        }
        let mut own_stamp = vec![0u8; 128 * 128];
        assert_eq!(set_location_tiles_with(&own_loc, &blocks, Some(&own), &mut own_stamp), Some(rect), "{at}: own");
        assert_eq!(own_stamp, stamp, "{at}: own stamp");
        assert_eq!(set_location_tiles_with(&loc, &blocks, Some(&bare), &mut own_stamp), None, "{at}: own first");
        let t = build_location_pixel(&ground, px, py, stamp, &rect, None).unwrap();
        assert_eq!(fnv_f32(&t.samples), want["samples"], "{at}: samples");
        assert_eq!(fnv(&t.tilemap), want["tilemap"], "{at}: tilemap");
        assert_eq!(fnv(&t.tilemap_bytes), want["tilemapBytes"], "{at}: tilemap bytes");
        let grid = build_grid(&ground, px, py, &t.samples, 1);
        assert_eq!(fnv_f32(&grid.positions), want["positions"], "{at}: positions");
        assert_eq!(fnv_f32(&grid.normals), want["normals"], "{at}: normals");
        let ct = world_climate_settings(ground.climate(&maps, px, py)).climate_type;
        let flats = layout_nature(&t.samples, &t.tilemap, px, py, ground.height(px, py), ct, Some(&rect));
        assert_eq!(flats.len() as u64, want["flats"].as_u64().unwrap(), "{at}: flats");
        assert_eq!(flats_hash(&flats), want["flatsHash"], "{at}: flats");
    }

    let st = &fx["stream"];
    let f = &st["frame"];
    let frame = Frame {
        x0: f["x0"].as_f64().unwrap(),
        y0: f["y0"].as_f64().unwrap(),
        w: f["w"].as_f64().unwrap(),
        h: f["h"].as_f64().unwrap(),
    };
    let pairs = |v: &Value| v.as_array().unwrap().iter().map(|p| (as_i32(&p[0]), as_i32(&p[1]))).collect::<Vec<_>>();
    let mut s = StreamState::new(3, Some(frame));
    assert_eq!(s.init(-2, 250), pairs(&st["init"]), "stream: init");
    let step = s.update([819.2 * 1.5, 0.0, 0.0]);
    assert_eq!(step.load, pairs(&st["step"]["load"]), "stream: load");
    assert_eq!(step.unload, pairs(&st["step"]["unload"]), "stream: unload");
    let off: Vec<f64> = st["step"]["offset"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(step.offset.unwrap().to_vec(), off, "stream: offset");
    assert_eq!(step.current, (as_i32(&st["step"]["current"]["x"]), as_i32(&st["step"]["current"]["y"])));
}
