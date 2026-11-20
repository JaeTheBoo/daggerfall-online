//! Matches conformance/assets/water.mjs: each pixel's water bed (the carve, the sheet's depths, the carved ground, the
//! halo at stride 1), the sheet's quads, the corner tables, the frame's uniforms and the underwater state and fog laws
//! against the JS, inside and past the Bay. Skips without ARENA2, the fixture or the continent's bake.
use std::path::PathBuf;

use dfo_assets::woods::WoodsFile;
use dfo_terrain::bed::{bed_near_edge, build_water_indices, pixel_bed, water_frame};
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::deep::*;
use dfo_terrain::water::water_mask_table;
use dfo_terrain::{build_grid, build_pixel, HeightSource};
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

fn fnv_u32(v: &[u32]) -> String {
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

fn check_pixel(ground: &impl HeightSource, want: &Value) {
    let (px, py, stride) = (
        want["px"].as_i64().unwrap() as i32,
        want["py"].as_i64().unwrap() as i32,
        want["stride"].as_u64().unwrap() as usize,
    );
    let at = format!("pixel ({px}, {py}) stride {stride}");
    let t = build_pixel(ground, px, py).unwrap();
    let grid = build_grid(ground, px, py, &t.samples, stride);
    let idx = build_water_indices(&t.tilemap_bytes, stride);
    match (&idx, &want["indices"]) {
        (None, Value::Null) => {}
        (Some(i), w) => {
            assert_eq!(i.len() as u64, w["count"].as_u64().unwrap_or(u64::MAX), "{at}: index count");
            assert_eq!(fnv_u32(i), w["hash"], "{at}: indices");
        }
        (None, w) => panic!("{at}: no water, the JS has {w}"),
    }
    assert_eq!(stride == 1 && bed_near_edge(&t.tilemap_bytes), want["halo"].as_bool().unwrap(), "{at}: halo");
    let bed = pixel_bed(ground, px, py, &grid, &t.tilemap_bytes, stride);
    match (&bed, &want["bed"]) {
        (None, Value::Null) => {}
        (Some(b), w) => {
            assert!(!w.is_null(), "{at}: a bed the JS has not");
            assert_eq!(fnv_f32(&b.depths), w["carve"], "{at}: carve");
            assert_eq!(fnv_f32(&b.sheet_depths), w["sheetDepths"], "{at}: sheet depths");
            assert_eq!(fnv_f32(&b.ground.positions), w["positions"], "{at}: carved positions");
            assert_eq!(fnv_f32(&b.ground.normals), w["normals"], "{at}: carved normals");
        }
        (None, w) => panic!("{at}: no bed, the JS has {w}"),
    }
}

#[test]
fn matches_the_js_water_builders() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("water: no ARENA2, skipped");
        return;
    };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/water.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("water: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(fnv(&water_mask_table(false)), fx["tables"]["law"]);
    assert_eq!(fnv(&water_mask_table(true)), fx["tables"]["drawn"]);

    let bytes = read_arena2(&arena2, "WOODS.WLD");
    let woods = WoodsFile::new(&bytes).unwrap();
    let pixels = fx["pixels"].as_array().unwrap();
    assert!(pixels.iter().filter(|w| !w["bed"].is_null()).count() >= 4, "the fixture holds coasts and seas");
    for want in pixels {
        check_pixel(&woods, want);
    }
    match Continent::load_default() {
        Ok(continent) => {
            let land = GroundWoods { bay: &woods, continent: &continent };
            let past = fx["past"].as_array().unwrap();
            assert!(
                past.iter().any(|w| w["indices"]["count"].as_u64().is_some_and(|n| n < 98304)),
                "a coast past the Bay"
            );
            for want in past {
                check_pixel(&land, want);
            }
        }
        Err(e) => eprintln!("water: no continent bake ({e}), the pixels past the Bay skipped"),
    }

    for u in fx["uniforms"].as_array().unwrap() {
        let wind = u["wind"].as_array().map(|w| [w[0].as_f64().unwrap(), w[1].as_f64().unwrap()]);
        let f = water_frame(12.5, wind, 0.4, None, false);
        let d = u["windDir"].as_array().unwrap();
        assert_eq!(f.wind_dir, [d[0].as_f64().unwrap() as f32, d[1].as_f64().unwrap() as f32], "{wind:?}: direction");
        assert_eq!(f.wind_strength, u["windStrength"].as_f64().unwrap() as f32, "{wind:?}: strength");
    }
    let ys: Vec<f64> = (-40..=40).map(|i| i as f64 * 0.137).collect();
    let flags: Vec<Value> =
        ys.iter().map(|&c| serde_json::json!([head_underwater(c, 0.3), head_clear_of_surface(c, 0.3)])).collect();
    assert_eq!(Value::Array(flags), fx["swim"]["flags"]);
    let levels: Vec<Value> = ys.iter().map(|&c| world_y_to_block_water_level(c).into()).collect();
    assert_eq!(Value::Array(levels), fx["swim"]["levels"]);
    let lines: Vec<f64> = ys
        .iter()
        .flat_map(|&c| {
            [
                swim_check_y(c),
                forged_swim_water_line_y(0.3, false, c),
                forged_swim_water_line_y(0.3, true, c),
                presentation_water_line_for_fog(0.3, c),
                surface_ascent_ceiling(c),
            ]
        })
        .collect();
    assert_eq!(fnv_f64(&lines), fx["swim"]["lines"]);
    let mut st = SwimState::default();
    for (i, want) in fx["steps"].as_array().unwrap().iter().enumerate() {
        let centre = (i as f64 - 30.0).abs() * 0.15 - 3.0;
        let a = st.step(&SwimInput {
            now: i as f64 * 0.1,
            ocean_y: 0.0,
            centre_y: centre,
            camera_y: centre + 0.7,
            descend: i > 10 && i < 25,
            ascend: i > 35,
            on_shore: i > 55,
            grounded: i > 50,
            usable_column_here: i < 50,
        });
        assert_eq!(
            serde_json::json!([a.in_water, a.swimming, a.head_submerged, a.underwater, a.on_shore]),
            *want,
            "step {i}"
        );
    }
    let look: Vec<f64> = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0]
        .iter()
        .flat_map(|&v| {
            let c = underwater_fog_color(v, DEFAULT_UNDERWATER_FOG_COLOR);
            [
                underwater_vision_distance(v),
                underwater_fog_density_max(v, 1.0 - v),
                daylight_factor(false, v, 0.9),
                c[0],
                c[1],
                c[2],
                c[3],
            ]
        })
        .collect();
    assert_eq!(fnv_f64(&look), fx["look"]);
}

fn fnv_f64(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
