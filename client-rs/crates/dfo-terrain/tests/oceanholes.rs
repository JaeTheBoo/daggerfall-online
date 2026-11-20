//! The ocean holes' drawing half (`dfo_terrain::ocean_holes`) against conformance/assets/oceanholes.mjs: the pit
//! hash and placement, the floor's fall on a made floor mesh, the opening, the flooded level, the placed bounds, the
//! disc and the miasma puff. Skips without the fixture.

use dfo_terrain::ocean_holes::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn pixels() -> Vec<(i32, i32)> {
    let mut p = Vec::new();
    for y in (-40..1400).step_by(37) {
        for x in (-60..2200).step_by(53) {
            p.push((x, y));
        }
    }
    p
}

/// The JS's made floor: 65 x 65 vertices 64 m apart, bumpy, then a ring of wall vertices.
fn floor_mesh(bump: f64) -> Vec<f64> {
    let mut p = Vec::new();
    for z in 0..65 {
        for x in 0..65 {
            let (wx, wz) = (x as f64 * 64.0, z as f64 * 64.0);
            p.extend([wx, -80.0 + bump * libm::sin(wx * 0.01) * libm::cos(wz * 0.013), wz]);
        }
    }
    for i in 0..40 {
        p.extend([i as f64 * 100.0, -300.0, 4096.0]);
    }
    p
}

fn floor_at(x: f64, z: f64) -> Option<f64> {
    if x > 1000.0 {
        Some(-60.0 - 0.01 * x + 0.02 * z)
    } else if x > 500.0 {
        Some(40.0)
    } else {
        None
    }
}

#[test]
fn ocean_holes_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/oceanholes.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let px = pixels();
    let hashes: Vec<f64> = px
        .iter()
        .flat_map(|&(x, y)| [stable_hash(x, y, 0), stable_hash(x, y, 1094867283), stable_hash(x, y, 0xdeadbeef)])
        .map(f64::from)
        .collect();
    let pits: Vec<String> = px
        .iter()
        .map(|&(x, y)| {
            [0.0, 0.25, 0.5, 1.0, 1.5, f64::NAN]
                .iter()
                .map(|&r| if is_pit_pixel(x, y, r) { '1' } else { '0' })
                .collect()
        })
        .collect();
    let places: Vec<f64> =
        px.iter().flat_map(|&(x, y)| [placement_fraction(x, y, 0), placement_fraction(x, y, 0x41424344)]).collect();
    let depths: Vec<f64> = (0..300)
        .flat_map(|i| [get_floor_pit_depth(i as f64 * 0.17, 1.0), get_floor_pit_depth(i as f64 * 0.31, 2.5)])
        .collect();
    let spots = [
        (0.4, 0.55, 1.0, true, 30.0),
        (0.4, 0.55, 1.0, false, 30.0),
        (0.3, 0.7, 3.0, true, 2.0),
        (0.02, 0.5, 2.0, true, 40.0),
    ];
    let deform: Vec<Value> = spots
        .iter()
        .map(|&(fx, fz, scale, allow, bump)| {
            let o =
                PitSpot { fraction_x: fx, fraction_z: fz, size_x: 4096.0, size_z: 4096.0, scale, allow_flatten: allow };
            let (pos, flat) = deform_seafloor_vertices(&floor_mesh(bump), &o).unwrap();
            let mut grid = vec![0.0; 65 * 65];
            height_grid_from_positions(&pos, &mut grid, 65);
            json!([f64s(&pos), flat, f64s(&grid)])
        })
        .collect();
    let openings: Vec<f64> = [
        (900.0, 300.0, 0.0, -70.0, 1.0),
        (1005.0, 1000.0, 0.0, -90.0, 1.0),
        (480.0, 0.0, -2.0, -50.0, 2.0),
        (2000.0, 1500.0, 0.0, -2000.0, 0.5),
    ]
    .iter()
    .map(|&(x, z, s, f, k)| find_pit_opening_y(&floor_at, x, z, s, f, k))
    .collect();
    let levels: Vec<f64> = [
        (0.0, f64::NEG_INFINITY, 0.0),
        (-12.3, 4.1, -50.0),
        (3.0125, 1.0, 0.0),
        (-100.0, -90.0, 900.0),
        (0.0, 0.0, -2000.0),
        (0.0125, -10.0, 0.0),
    ]
    .iter()
    .map(|&(a, b, c)| abyss_water_level(a, b, c))
    .collect();
    let m = [0.9, 0.1, 0.0, 0.0, -0.1, 0.9, 0.2, 0.0, 0.0, -0.3, 1.1, 0.0, 5.0, 7.0, -3.0, 1.0];
    let tops = [
        bounds_top_y(&floor_mesh(10.0), &m),
        bounds_top_y(&[], &m),
        bounds_top_y(&[1.0, 2.0, 3.0, -1.0, 5.0, 0.5], &m),
    ];
    let disc = create_disc_mesh();
    let le = |v: &[f32]| fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    let (_, _, tex) = create_miasma_texture();
    let fog = ABYSS_FOG_COLOR.map(f64::from);
    let colours: Vec<f64> = [-0.2, 0.0, 0.25, 0.5, 0.51, 0.8, 1.0, 2.0]
        .iter()
        .flat_map(|&s| get_midpoint_color(s, [0.0, 0.0, 0.0, 1.0], fog, [0.3, 0.6, 0.9, 0.5]))
        .collect();
    let sliders: Vec<f64> =
        [-1.0, 0.0, 0.3, 0.5, 1.0, 7.0, f64::NAN].iter().map(|&v| get_scaled_slider_value(v, 0.25)).collect();
    let got = json!({
        "hashes": f64s(&hashes),
        "pits": fnv(pits.join(",").as_bytes()),
        "places": f64s(&places),
        "depths": f64s(&depths),
        "deform": deform,
        "openings": f64s(&openings),
        "levels": f64s(&levels),
        "tops": f64s(&tops),
        "disc": [le(&disc.positions), le(&disc.normals), fnv(&disc.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())],
        "tex": fnv(&tex),
        "colours": f64s(&colours),
        "sliders": f64s(&sliders),
        "surface": f64s(&[ocean_surface_world_y(12.3, 0.4), ENTRANCE_HALF_HEIGHT]),
    });
    for (k, v) in want.as_object().unwrap() {
        assert_eq!(&got[k], v, "{k}");
    }
}

#[test]
fn half_rate_opens_one_pixel_in_48() {
    let n = (0..96).flat_map(|y| (0..96).map(move |x| (x, y))).filter(|&(x, y)| is_pit_pixel(x, y, 0.5)).count();
    assert!((150..235).contains(&n), "{n}");
    assert!(!(0..50).any(|x| is_pit_pixel(x, 3, 0.0)));
}
