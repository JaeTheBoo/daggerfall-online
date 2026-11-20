//! Matches conformance/assets/seafloor.mjs: the hole mask, the floor mesh with its skirts and the floor's height
//! probes over real ground inside and past the Bay and two open-sea grids, all on the part's stub tile, and a sweep
//! of the bathymetry. Skips without ARENA2 or the fixture; the pixel past the Bay without the continent's bake.

use dfo_assets::woods::WoodsFile;
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::seafloor::*;
use dfo_terrain::{build_pixel, HeightSource};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn u32s(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

const SIZE: f64 = 819.2;

/// The part's `stubTile` and `stubBake`.
struct Stub {
    px: i32,
    py: i32,
    fallback: bool,
}

impl FloorTile for Stub {
    fn map_pixel(&self) -> (i32, i32) {
        (self.px, self.py)
    }
    fn uses_local_water_fallback(&self) -> bool {
        self.fallback
    }
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64 {
        (0.0f64).max(((lx - 100.0) * (lx - 100.0) + (lz - 50.0) * (lz - 50.0)).sqrt() - 120.0)
    }
    fn blended_climate(&self, lx: f64, _lz: f64) -> (f64, f64) {
        (climate_base_depth(231) + lx * 0.01, climate_band_signal(231))
    }
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64) {
        (self.px as f64 * SIZE + lx, lz - self.py as f64 * SIZE)
    }
    fn is_carved_water(&self, _: i32, _: i32, fx: f64, fz: f64) -> bool {
        fx + fz > 0.3
    }
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool {
        lx > 0.0 && lz > 0.0 && lx < SIZE && lz < SIZE && (lx + lz) / SIZE > 0.3
    }
    fn bake_is_water_at(&self, _: i32, _: i32, _: f64, fz: f64) -> bool {
        fz < 0.8
    }
}

fn stub_nearby(lx: f64, lz: f64) -> Option<f64> {
    (lx < 0.0 || lz < 0.0 || lx > SIZE || lz > SIZE).then_some(33.5)
}

fn nan(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::NAN)
}

fn check(want: &Value, samples: &[f32], tilemap: &[u8]) {
    let name = want["name"].as_str().unwrap();
    let tile = Stub {
        px: want["px"].as_i64().unwrap() as i32,
        py: want["py"].as_i64().unwrap() as i32,
        fallback: want["fallback"].as_bool().unwrap(),
    };
    assert_eq!(f32s(samples), want["samples"], "{name}: the ground's heights");
    assert_eq!(fnv(tilemap), want["tilemap"], "{name}: the ground's tiles");
    let m = MapData { samples: Some(samples), tilemap: Some(tilemap) };
    let (holes, _) = compute_hole_mask(&m, &tile).expect("heights");
    assert_eq!(fnv(&holes), want["holes"], "{name}: holes");
    let water_depth = want["waterDepth"].as_f64();
    let near: &dyn Fn(f64, f64) -> Option<f64> = &stub_nearby;
    let nearby = want["nearby"].as_bool().unwrap().then_some(near);
    let floor = build_floor_mesh(&m, &tile, Some(&holes), dw_ocean_local_y(), DW_TERRAIN_HEIGHT, water_depth, nearby);
    let got = json!({
        "vertexCount": floor.positions.len() / 3,
        "positions": f32s(&floor.positions),
        "colors": f32s(&floor.colors),
        "uvs": f32s(&floor.uvs),
        "indexCount": floor.indices.len(),
        "indices": u32s(&floor.indices),
        "floorGridIndexCount": floor.floor_grid_index_count,
        "vertexLocalY": f32s(&floor.heights.vertex_local_y),
        "floorQuadWater": fnv(&floor.heights.floor_quad_water),
    });
    assert_eq!(got, want["floor"], "{name}: floor");
    let (mut ys, mut slopes, mut carved) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=12 {
        for j in 0..=12 {
            let (x, z) = (j as f64 * 68.4 - 2.0, i as f64 * 68.4 - 2.0);
            ys.push(nan(sample_mesh_local_y(&floor.heights, x, z)));
            let s = sample_mesh_local_y_and_slope(&floor.heights, x, z);
            slopes.extend([nan(s.map(|s| s.0)), nan(s.map(|s| s.1))]);
            carved.push(nan(carved_floor_local_y(&holes, &floor.heights, x, z)));
        }
    }
    assert_eq!(f64s(&ys), want["probes"]["ys"], "{name}: heights");
    assert_eq!(f64s(&slopes), want["probes"]["slopes"], "{name}: slopes");
    assert_eq!(f64s(&carved), want["probes"]["carved"], "{name}: carved");
}

fn real(ground: &impl HeightSource, want: &Value) {
    let t = build_pixel(ground, want["px"].as_i64().unwrap() as i32, want["py"].as_i64().unwrap() as i32).unwrap();
    check(want, &t.samples, &t.tilemap);
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/seafloor.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).unwrap())
}

#[test]
fn matches_the_js_bathymetry() {
    let Some(fx) = fixture() else {
        eprintln!("seafloor: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    assert_eq!(f64s(&[dw_ocean_local_y(), DW_TERRAIN_HEIGHT]), fx["oceanLocalY"]);

    let mut depths = Vec::new();
    for d in [0.0, 30.0, 128.0, 200.0, 400.0, 1600.0, 1900.0, 2800.0, 5000.0] {
        for wd in [None, Some(1.0), Some(60.0), Some(250.0)] {
            for base in [28.0, 165.0, 210.0] {
                for k in 0..6 {
                    let (x, z) = (-3000.0 + k as f64 * 1777.7, 2500.0 - k as f64 * 931.3);
                    depths.push(sample_depth_meters(x, z, base, d, wd));
                }
            }
        }
    }
    assert_eq!(json!({ "count": depths.len(), "hash": f64s(&depths) }), fx["depths"], "bathymetry");
}

#[test]
fn matches_the_js_seafloor() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("seafloor: no ARENA2, skipped");
        return;
    };
    let Some(fx) = fixture() else {
        eprintln!("seafloor: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };

    let dir = arena2.join("WOODS.WLD");
    let bytes = std::fs::read(&dir).or_else(|_| std::fs::read(arena2.join("woods.wld"))).expect("WOODS.WLD");
    let woods = WoodsFile::new(&bytes).unwrap();
    let (sea, sea_tiles) = (vec![0f32; 129 * 129], vec![0u8; 128 * 128]);
    let cases = fx["cases"].as_array().unwrap();
    assert!(cases.iter().any(|c| c["floor"]["indexCount"].as_u64() > c["floor"]["floorGridIndexCount"].as_u64()));
    let ramp: Vec<f32> = (0..129 * 129).map(|k| (((k % 129) as f64 / 128.0) * 0.04) as f32).collect();
    let mixed: Vec<u8> = (0..128 * 128)
        .map(|k| {
            if k % 7 == 0 {
                0xff
            } else if k % 5 == 0 {
                5
            } else if k % 3 == 0 {
                2
            } else {
                0
            }
        })
        .collect();
    for want in cases {
        let name = want["name"].as_str().unwrap();
        if name == "rampMixed" {
            check(want, &ramp, &mixed);
        } else if name.starts_with("openSea") {
            check(want, &sea, &sea_tiles);
        } else {
            real(&woods, want);
        }
    }
    match Continent::load_default() {
        Ok(continent) => {
            let land = GroundWoods { bay: &woods, continent: &continent };
            for want in fx["past"].as_array().unwrap() {
                real(&land, want);
            }
        }
        Err(e) => eprintln!("seafloor: no continent bake ({e}), the pixel past the Bay skipped"),
    }
}
