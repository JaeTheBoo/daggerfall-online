//! Matches conformance/assets/deepwaters.mjs: the Deep Waters bake's global half over all of WOODS.WLD, then for each
//! of the part's pixels the bake's planes and queries, the pixel's DeepWaterTileData, the hole mask read through it,
//! the cap and its index cull, and the surface mesh; a location's blended pixel; a scripted ripple field. Skips
//! without ARENA2 or the fixture (the ripples need only the fixture).

use dfo_assets::woods::WoodsFile;
use dfo_terrain::build_pixel;
use dfo_terrain::deepwaters::bake::*;
use dfo_terrain::deepwaters::cap::{cap_decision, clipped_terrain_indices};
use dfo_terrain::deepwaters::surface::{build_surface_mesh, should_have_surface, SurfaceInput};
use dfo_terrain::deepwaters::tile::DeepWaterTileData;
use dfo_terrain::location::LocationRect;
use dfo_terrain::ripples::Ripples;
use dfo_terrain::seafloor::{compute_hole_mask, FloorTile};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn le<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<_>>())
}
fn f64s(v: &[f64]) -> String {
    le(v, f64::to_le_bytes)
}
fn bools(v: &[bool]) -> String {
    fnv(&v.iter().map(|&b| b as u8).collect::<Vec<_>>())
}

/// The part's `stubClimate`.
fn stub_climate(x: i32, y: i32) -> i32 {
    if (x * 31 + y * 17) % 9 == 0 {
        223
    } else {
        224 + (x + 2 * y) % 9
    }
}

fn fracs() -> Vec<(f64, f64)> {
    (0..=16).flat_map(|i| (0..=16).map(move |j| (j as f64 / 16.0 - 0.03125, i as f64 / 16.0 + 0.01))).collect()
}
fn locals() -> Vec<(f64, f64)> {
    (0..=16).flat_map(|i| (0..=16).map(move |j| (j as f64 * 53.3 - 30.0, i as f64 * 53.3 - 30.0))).collect()
}

/// Every number as an f64: the JS writes 0 where Rust holds 0.0.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        _ => v.clone(),
    }
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/deepwaters.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).unwrap())
}

fn pixel_case(woods: &WoodsFile, bake: &DeepWatersBake<'_, WoodsFile>, want: &Value) {
    let (px, py) = (want["px"].as_i64().unwrap() as i32, want["py"].as_i64().unwrap() as i32);
    let name = format!("({px}, {py})");
    // BAY-OWN: the global bake is the Bay frame's own 1000 x 500 array.
    let i = (py * 1000 + px) as usize;
    let (cls, state) = (bake.global().classes[i], bake.global().state[i]);
    assert_eq!(json!([cls, state]), json!([want["cls"], want["state"]]), "{name}: class and state");
    let t = build_pixel(woods, px, py).unwrap();
    assert_eq!(fnv(&t.tilemap), want["tilemap"], "{name}: tiles");
    let samples_bytes: Vec<u8> = t.samples.iter().flat_map(|f| f.to_le_bytes()).collect();
    assert_eq!(fnv(&samples_bytes), want["samples"], "{name}: samples");
    assert_eq!(fnv(&t.tilemap_bytes), want["tilemapBytes"], "{name}: tilemap bytes");

    let got = json!({
        "sea": bake.sea_bits(px, py).map(|b| fnv(&b)),
        "fine": fnv(&bake.fine_bits(px, py)),
        "full": fnv(&bake.full_bits(px, py).unwrap()),
        "dist": fnv(&bake.dist_bytes(px, py)),
        "edge": fnv(&bake.edge_bytes(px, py)),
    });
    for k in ["sea", "fine", "full", "dist", "edge"] {
        assert_eq!(got[k], want[k], "{name}: plane {k}");
    }
    let f = fracs();
    let q = |g: &dyn Fn(f64, f64) -> f64| f64s(&f.iter().map(|&(x, z)| g(x, z)).collect::<Vec<_>>());
    let qb = |g: &dyn Fn(f64, f64) -> bool| bools(&f.iter().map(|&(x, z)| g(x, z)).collect::<Vec<_>>());
    assert_eq!(q(&|x, z| bake.sample_distance_meters(px, py, x, z)), want["distM"], "{name}: distance");
    assert_eq!(q(&|x, z| bake.sample_edge_distance_meters(px, py, x, z)), want["edgeM"], "{name}: edge distance");
    assert_eq!(qb(&|x, z| bake.is_water_at(px, py, x, z)), want["isWater"], "{name}: isWaterAt");
    assert_eq!(qb(&|x, z| bake.is_carved_water(px, py, x, z)), want["carved"], "{name}: isCarvedWater");
    let has = [
        bake.map_pixel_has_water_cells(px, py),
        bake.map_pixel_has_land_cells(px, py),
        bake.map_pixel_has_fine_water_cells(px, py),
        bake.map_pixel_or_cardinal_neighbor_has_water_cells(px, py),
    ];
    assert_eq!(json!(has), want["has"], "{name}: has");

    let climate = if cls == PIXEL_MIXED || cls == PIXEL_SEA { 223 } else { stub_climate(px, py) };
    let climate_at: &dyn Fn(i32, i32) -> i32 = &stub_climate;
    let tile = DeepWaterTileData::new((px, py), &t.samples, &t.tilemap, climate, Some(climate_at), Some(bake));
    let l = locals();
    let lq = |g: &dyn Fn(f64, f64) -> Vec<f64>| f64s(&l.iter().flat_map(|&(x, z)| g(x, z)).collect::<Vec<_>>());
    let lb = |g: &dyn Fn(f64, f64) -> bool| bools(&l.iter().map(|&(x, z)| g(x, z)).collect::<Vec<_>>());
    let got = json!({
        "climateIndex": climate,
        "biome": tile.biome_climate_index,
        "ocean": tile.is_ocean_connected,
        "fallback": tile.uses_local_water_fallback,
        "edgeDist": lq(&|x, z| vec![tile.distance_to_edge_meters(x, z)]),
        "climate": lq(&|x, z| { let c = tile.blended_climate(x, z); vec![c.0, c.1] }),
        "noise": lq(&|x, z| { let c = tile.noise_world_coords(x, z); vec![c.0, c.1] }),
        "carvedLocal": lb(&|x, z| tile.is_carved_water_local(x, z)),
        "baked": lb(&|x, z| tile.is_baked_water(x, z)),
    });
    assert_eq!(got, want["tile"], "{name}: tile");

    let m = tile.map_data();
    let holes = compute_hole_mask(&m, &tile).map(|(h, any)| json!({ "holes": fnv(&h), "any": any }));
    assert_eq!(json!(holes), want["holes"], "{name}: holes");

    let cap = cap_decision(px, py, &m, &t.tilemap_bytes, Some(bake));
    assert_eq!(
        json!({ "hide": cap.hide, "tilemap": cap.tilemap.as_ref().map(|b| fnv(b)) }),
        want["cap"],
        "{name}: cap"
    );
    let patched = cap.tilemap.as_deref().unwrap_or(&t.tilemap_bytes);
    let cull: Vec<Option<String>> = [1, 4]
        .iter()
        .flat_map(|&s| {
            [false, true].map(|ring| clipped_terrain_indices(patched, s, ring).map(|c| le(&c, u32::to_le_bytes)))
        })
        .collect();
    assert_eq!(json!(cull), want["cull"], "{name}: cull");

    let input = SurfaceInput {
        map_pixel: (px, py),
        map_data: m,
        tilemap_bytes: Some(&t.tilemap_bytes),
        tile: Some(&tile),
        bake: Some(bake),
    };
    let mesh = build_surface_mesh(&input).map(|s| {
        json!({
            "positions": le(&s.positions, f32::to_le_bytes),
            "uvs": le(&s.uvs, f32::to_le_bytes),
            "indices": le(&s.indices, u32::to_le_bytes),
            "cells": s.cells.as_ref().map(|c| fnv(c)),
            "quads": s.indices.len() / 6,
        })
    });
    let got = json!({ "should": should_have_surface(px, py, &m, Some(bake)), "mesh": mesh });
    assert_eq!(got, want["surface"], "{name}: surface");
}

#[test]
fn matches_the_js_ripples() {
    let Some(fx) = fixture() else {
        eprintln!("deepwaters: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let mut r = Ripples::default();
    let mut frames = Vec::new();
    let mut push = |r: &Ripples| {
        frames.push(json!([
            fnv(&r.bytes),
            r.version,
            r.asleep(),
            r.packed[0],
            r.packed[1],
            f64s(&[r.height_at(3.2, -4.1)])
        ]))
    };
    r.recenter(3.1, -4.2);
    r.disturb(3.1, -4.2, 0.08, 1.0);
    r.disturb(4.6, -3.9, 0.05, 0.7);
    push(&r);
    for k in 0..6 {
        r.step(1.0 / 30.0 + k as f64 * 0.004);
        push(&r);
    }
    r.recenter(7.9, -1.3);
    r.step(0.07);
    push(&r);
    r.disturb(8.2, -1.0, 0.1, 0.4);
    r.step(0.5);
    push(&r);
    for _ in 0..400 {
        r.step(0.1);
    }
    push(&r);
    assert_eq!(norm(&json!(frames)), norm(&fx["ripples"]));
}

#[test]
fn matches_the_js_deep_waters() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("deepwaters: no ARENA2, skipped");
        return;
    };
    let Some(fx) = fixture() else {
        eprintln!("deepwaters: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let bytes = std::fs::read(arena2.join("WOODS.WLD"))
        .or_else(|_| std::fs::read(arena2.join("woods.wld")))
        .expect("WOODS.WLD");
    let woods = WoodsFile::new(&bytes).unwrap();

    // A location's pixel: sampled whole, blended to the rect.
    let rect = LocationRect { x_min: 40, x_max: 88, y_min: 36, y_max: 92 };
    let s = WaterSampler::new(&woods, 659, 206, Some(&rect));
    let got = json!({ "fine": fnv(&fine_mask_bits(&s)), "coarse": fnv(&coarse_candidate_bits(&s)) });
    assert_eq!(got, fx["location"], "the location's pixel");

    let g = build_global(&woods, &|_, _| None);
    let [land, sea, mixed, partial] = g.stats;
    let got = json!({
        "state": fnv(&g.state),
        "classes": fnv(&g.classes),
        "partialIndex": le(&g.partial_index, i32::to_le_bytes),
        "partialBits": fnv(&g.partial_bits),
        "stats": { "land": land, "sea": sea, "mixed": mixed, "partial": partial },
    });
    assert_eq!(got, fx["global"], "the global bake");

    let bake = DeepWatersBake::new(&woods, g, Box::new(|_, _| None));
    for want in fx["pixels"].as_array().unwrap() {
        pixel_case(&woods, &bake, want);
    }
    // Past the Bay's frame a query answers (no sea) instead of panicking.
    for (px, py) in [(-1, 3), (3, -1), (1200, 40), (40, 600)] {
        assert_eq!(bake.sea_bits(px, py), None, "({px}, {py})");
        assert_eq!(bake.full_bits(px, py), None, "({px}, {py})");
        let _ = (bake.fine_bits(px, py), bake.dist_bytes(px, py), bake.edge_bytes(px, py));
    }
}
