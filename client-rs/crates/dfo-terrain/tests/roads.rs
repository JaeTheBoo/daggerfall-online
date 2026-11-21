//! Matches conformance/assets/roads.mjs: Basic Roads' network painted into pixels on the Bay and past its edge, with and
//! without a town's DFU rect, and the world host's two repairs to the Bay's data, against the JS. Skips without ARENA2,
//! the fixture or the continent's bake (`node conformance/run-all.mjs` writes both).
use std::path::PathBuf;

use dfo_assets::baseimage::get_color32;
use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_assets::woods::WoodsFile;
use dfo_terrain::bay::{
    dilate_coastal_climate, location_pixels, smooth_location_neighbourhood, SMOOTH_GRADIENT_THRESHOLD,
};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::ether::{ether_climate, EtherWoods};
use dfo_terrain::location::set_location_tiles;
use dfo_terrain::nature::layout_nature_in;
use dfo_terrain::roads::{default_dir, RoadNet};
use dfo_terrain::town::set_town_tiles;
use dfo_terrain::water::puddle_masks;
use dfo_terrain::{build_pixel_with, HeightSource, PixelLocation, RoadJob};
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

fn read_arena2(arena2: &std::path::Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

fn as_i32(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

#[test]
fn matches_the_js_roads() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("roads: no ARENA2, skipped");
        return;
    };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roads.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("roads: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let continent = match Continent::load_default() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("roads: no continent bake ({e}), skipped (node conformance/run-all.mjs)");
            return;
        }
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let net = RoadNet::load(&default_dir()).unwrap();
    for (k, a) in [("roads", &net.roads), ("tracks", &net.tracks), ("rivers", &net.rivers), ("streams", &net.streams)] {
        assert_eq!(fnv(a), fx["net"][k], "network: {k}");
    }

    let woods_bytes = read_arena2(&arena2, "WOODS.WLD");
    let bay = WoodsFile::new(&woods_bytes).unwrap();
    let ground = GroundWoods { bay: &bay, continent: &continent };
    let check = |at: &str, t: &dfo_terrain::PixelTerrain, want: &Value| {
        assert_eq!(fnv(&t.tilemap), want["tilemap"], "{at}: tilemap");
        assert_eq!(fnv(&t.paths), want["paths"], "{at}: paths");
        assert_eq!(fnv(&t.tilemap_bytes), want["tilemapBytes"], "{at}: tilemap bytes");
        assert_eq!(fnv_f32(&t.samples), want["samples"], "{at}: samples");
    };

    let pixels = fx["pixels"].as_array().unwrap();
    assert!(pixels.len() >= 10, "the fixture's picks");
    for want in pixels {
        let (px, py) = (as_i32(&want["px"]), as_i32(&want["py"]));
        for run in want["runs"].as_array().unwrap() {
            let (water, smooth) = (run["water"].as_bool().unwrap(), run["smooth"].as_bool().unwrap());
            let at = format!("{} ({px}, {py}) water {water} smooth {smooth}", want["name"].as_str().unwrap());
            let t = build_pixel_with(&ground, px, py, None, Some(RoadJob { net: &net, water, smooth, past: None }))
                .unwrap();
            check(&at, &t, run);
        }
    }

    let (mb, cb, pb) =
        (read_arena2(&arena2, "MAPS.BSA"), read_arena2(&arena2, "CLIMATE.PAK"), read_arena2(&arena2, "POLITIC.PAK"));
    let mut maps = MapsFile::new(&mb, &cb, &pb).unwrap();
    let bb = read_arena2(&arena2, "BLOCKS.BSA");
    let blocks = BlocksFile::new(&bb).unwrap();
    let towns = fx["towns"].as_array().unwrap();
    assert!(!towns.is_empty());
    for want in towns {
        let loc = maps
            .location(want["region"].as_u64().unwrap() as usize, want["location"].as_u64().unwrap() as usize)
            .unwrap();
        let at = want["name"].as_str().unwrap().to_string();
        assert_eq!(loc.name, at);
        let (px, py) = (as_i32(&want["px"]), as_i32(&want["py"]));
        let mut stamp = vec![0u8; 128 * 128];
        let rect = set_location_tiles(&loc, &blocks, &mut stamp).unwrap();
        let r = &want["rect"];
        assert_eq!(
            (rect.x_min, rect.x_max, rect.y_min, rect.y_max),
            (as_i32(&r["xMin"]), as_i32(&r["xMax"]), as_i32(&r["yMin"]), as_i32(&r["yMax"])),
            "{at}: rect"
        );
        let job = RoadJob { net: &net, water: true, smooth: true, past: None };
        let t = build_pixel_with(
            &ground,
            px,
            py,
            Some(PixelLocation { stamp, rect: &rect, shape: None, level: None }),
            Some(job),
        )
        .unwrap();
        check(&at, &t, want);
    }

    let shaped = fx["shaped"].as_array().unwrap();
    assert!(shaped.len() >= 5);
    for want in shaped {
        let loc = maps
            .location(want["region"].as_u64().unwrap() as usize, want["location"].as_u64().unwrap() as usize)
            .unwrap();
        let at = want["name"].as_str().unwrap().to_string();
        assert_eq!(loc.name, at);
        let (px, py) = (as_i32(&want["px"]), as_i32(&want["py"]));
        let mut stamp = vec![0u8; 128 * 128];
        let (rect, shape) = set_town_tiles(&loc, &blocks, &mut stamp).unwrap();
        let shape = shape.expect("an outline");
        assert_eq!(fnv(&shape), want["shape"], "{at}: outline");
        assert_eq!(fnv(&stamp), want["stamp"], "{at}: stamp");
        let r = &want["rect"];
        assert_eq!(
            (rect.x_min, rect.x_max, rect.y_min, rect.y_max),
            (as_i32(&r["xMin"]), as_i32(&r["xMax"]), as_i32(&r["yMin"]), as_i32(&r["yMax"])),
            "{at}: rect"
        );
        let job = RoadJob { net: &net, water: true, smooth: true, past: None };
        let t = build_pixel_with(
            &ground,
            px,
            py,
            Some(PixelLocation { stamp, rect: &rect, shape: Some(shape), level: None }),
            Some(job),
        )
        .unwrap();
        let town = t.town.as_ref().unwrap();
        assert_eq!(fnv(&town.mask), want["mask"], "{at}: ground mask");
        check(&at, &t, want);
        let ct = dfo_assets::maps::world_climate_settings(ground.climate(&maps, px, py)).climate_type;
        let flats =
            layout_nature_in(&t.samples, &t.tilemap, px, py, ground.height(px, py), ct, Some(&rect), Some(&town.shape));
        assert_eq!(flats.len() as u64, want["flats"].as_u64().unwrap(), "{at}: flats");
        let f: Vec<f64> = flats.iter().flat_map(|f| [f.record as f64, f.x, f.y, f.z]).collect();
        assert_eq!(fnv(&f.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()), want["flatsHash"], "{at}: flats");
    }

    let sea = EtherWoods { under: &ground };
    let sea_climate = |x: i32, y: i32| ether_climate(x, y, || ground.climate(&maps, x, y));
    for a in fx["ether"]["areas"].as_array().unwrap() {
        let (x0, y0, n) = (as_i32(&a["x0"]), as_i32(&a["y0"]), as_i32(&a["n"]));
        let (mut h, mut c, mut l) = (Vec::new(), Vec::new(), Vec::new());
        for j in 0..n {
            for i in 0..n {
                h.push(sea.height_map_value(x0 + i, y0 + j));
                c.push(sea_climate(x0 + i, y0 + j) as u8);
                l.extend(sea.large_map_data(x0 + i, y0 + j).iter().flatten());
            }
        }
        let at = format!("ether area ({x0}, {y0})");
        assert_eq!(fnv(&h), a["heights"], "{at}: heights");
        assert_eq!(fnv(&c), a["climates"], "{at}: climates");
        assert_eq!(fnv(&l), a["large"], "{at}: large map");
    }
    for want in fx["ether"]["pixels"].as_array().unwrap() {
        let (px, py) = (as_i32(&want["px"]), as_i32(&want["py"]));
        let at = format!("ether {} ({px}, {py})", want["name"].as_str().unwrap());
        assert_eq!(sea_climate(px, py), as_i32(&want["climate"]), "{at}: climate");
        assert_eq!(sea.height(px, py) as i32, as_i32(&want["height"]), "{at}: height");
        let t = build_pixel_with(&sea, px, py, None, None).unwrap();
        assert_eq!(fnv_f32(&t.samples), want["samples"], "{at}: samples");
        assert_eq!(fnv(&t.tilemap), want["tilemap"], "{at}: tilemap");
        assert_eq!(fnv(&t.tilemap_bytes), want["tilemapBytes"], "{at}: tilemap bytes");
    }

    let rep = &fx["repairs"];
    let changed = dilate_coastal_climate(&mut maps.climate_pak.buffer, 2);
    assert_eq!(changed as u64, rep["changed"].as_u64().unwrap(), "coastal climates changed");
    assert_eq!(fnv(&maps.climate_pak.buffer), rep["climate"], "coastal climates");
    let mut heights = bay.height_map.clone();
    let n = smooth_location_neighbourhood(&location_pixels(&maps), &mut heights, SMOOTH_GRADIENT_THRESHOLD);
    assert_eq!(n as u64, rep["smoothed"].as_u64().unwrap(), "locations smoothed");
    assert_eq!(fnv(&heights), rep["heights"], "smoothed heights");

    let pal = DfPalette::from_file(&read_arena2(&arena2, "ART_PAL.COL"), "ART_PAL.COL").unwrap();
    for want in fx["puddles"].as_array().unwrap() {
        let name = format!("TEXTURE.{:03}", want["archive"].as_u64().unwrap());
        let bytes = read_arena2(&arena2, &name);
        let tex = TextureFile::load(&bytes, &name, Some(pal.clone())).unwrap();
        let layers: Vec<_> = (0..tex.record_count())
            .map(|r| get_color32(&tex.bitmap(r, 0).unwrap().unwrap(), &pal, Some(0), 0, None, 255).unwrap())
            .collect();
        let masks = puddle_masks(&layers).unwrap();
        let recs = want["records"].as_array().unwrap();
        assert_eq!(masks.len(), recs.len(), "{name}: puddle records");
        for (m, w) in masks.iter().zip(recs) {
            assert_eq!(m.record as u64, w["record"].as_u64().unwrap());
            assert_eq!(m.size as u64, w["size"].as_u64().unwrap(), "{name} record {}: size", m.record);
            assert_eq!(fnv(&m.alpha), w["alpha"], "{name} record {}: mask", m.record);
        }
    }
}
