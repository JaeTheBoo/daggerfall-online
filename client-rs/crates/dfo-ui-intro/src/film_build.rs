//! The intro film's data, built natively (`src/ui/intro/introCity.js` buildIntroCity and src/ui/intro/introTamriel.js
//! buildTamrielField): the set's landmarks merged into one mesh, the houses the plan stands on Daggerfall's blocks, the
//! trees, the ground and the plan as pictures, and the continent's field. Kept in the JS's arithmetic and order, so
//! every array is the JS's byte for byte (tests/film_build.rs holds it to the JS's dump when that is present).

mod set_city;
mod set_landmarks;

use crate::intro_cue::Land;
use crate::intro_film::FilmData;
use dfo_js::hash32;
use dfo_js::jsmath::{hypot, sin};
use dfo_scene::makers::meshkit::Model;
use dfo_scene::makers::mournhold::BLOCK_M;
use dfo_ui_frame::intro_tamriel as tam;
use set_city::{imperial_city_plan, Cell, IMPERIAL_CELLS};

/// The film's salt for its own picks (houses, the woods past the lake).
const SALT: f64 = 0x1a74 as f64;

fn rand(a: f64, b: f64, c: f64) -> f64 {
    hash32(&[SALT, a, b, c]) as f64 / 4294967296.0
}

/// The merged landmarks: positions, normals, uvs, each vertex's material (its picture's record) and the indices.
pub struct Landmarks {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub material: Vec<u8>,
    pub indices: Vec<u32>,
}

/// buildIntroLandmarks: every landmark merged into one mesh in INTRO_LANDMARKS' order.
pub fn build_intro_landmarks() -> Landmarks {
    let meshes: Vec<Model> = set_landmarks::INTRO_LANDMARKS.iter().map(|b| b()).collect();
    let nv: usize = meshes.iter().map(|m| m.positions.len() / 3).sum();
    let ni: usize = meshes.iter().map(|m| m.indices.len()).sum();
    let mut out = Landmarks {
        positions: Vec::with_capacity(nv * 3),
        normals: Vec::with_capacity(nv * 3),
        uvs: Vec::with_capacity(nv * 2),
        material: vec![0; nv],
        indices: vec![0; ni],
    };
    let (mut v, mut i) = (0usize, 0usize);
    for m in &meshes {
        out.positions.extend_from_slice(&m.positions);
        out.normals.extend_from_slice(&m.normals);
        out.uvs.extend_from_slice(&m.uvs);
        for s in &m.sub_meshes {
            for k in 0..(s.primitive_count * 3) as usize {
                let at = s.start_index as usize + k;
                let vi = m.indices[at] as usize;
                out.indices[i + at] = (vi + v) as u32;
                out.material[v + vi] = s.tex[1] as u8;
            }
        }
        v += m.positions.len() / 3;
        i += m.indices.len();
    }
    out
}

type Look = ([f64; 3], f64);

/// DISTRICT_LOOK: each district's stone and its roof (an index into ROOFS).
fn district_look(d: Option<&str>) -> Look {
    match d {
        Some("Market District") => ([182.0, 162.0, 134.0], 0.0),
        Some("Arena District") => ([198.0, 172.0, 128.0], 0.0),
        Some("Temple District") => ([214.0, 208.0, 196.0], 1.0),
        Some("Talos Plaza District") => ([166.0, 160.0, 150.0], 2.0),
        Some("Elven Gardens District") => ([200.0, 200.0, 186.0], 3.0),
        Some("Waterfront District") => ([152.0, 130.0, 102.0], 4.0),
        Some("Arcane University") => ([192.0, 188.0, 204.0], 5.0),
        // City Isle's, and the isle outside the walls no district names
        _ => ([172.0, 162.0, 142.0], 4.0),
    }
}

/// ROOFS: terracotta, blue slate, dark slate, verdigris, weathered shingle, the University's slate.
pub const ROOFS: [[f64; 3]; 6] = [
    [150.0, 74.0, 50.0],
    [72.0, 88.0, 108.0],
    [62.0, 68.0, 80.0],
    [86.0, 128.0, 110.0],
    [96.0, 82.0, 68.0],
    [60.0, 74.0, 116.0],
];
const ROOF_GABLE: f64 = 0.0;
const ROOF_PYRAMID: f64 = 1.0;
const ROOF_FLAT: f64 = 2.0;
pub const BUILDING_FLOATS: usize = 14;
const HOUSE: f64 = 0.0;
const SHOP: f64 = 1.0;
const HALL: f64 = 2.0;
const TOWER: f64 = 3.0;

/// TRADE: a block kind's great building ([kind, w, d, h], none for a street of houses) and its houses' heights.
fn trade(cell: Cell) -> (Option<[f64; 4]>, [f64; 2]) {
    match cell {
        "GENR" => (Some([SHOP, 26.0, 20.0, 13.0]), [8.0, 13.0]),
        "ARMR" => (Some([SHOP, 24.0, 18.0, 12.0]), [8.0, 12.0]),
        "ALCH" => (Some([SHOP, 20.0, 16.0, 12.0]), [8.0, 12.0]),
        "GEMS" => (Some([SHOP, 18.0, 16.0, 12.0]), [8.0, 12.0]),
        "BOOK" => (Some([SHOP, 20.0, 16.0, 13.0]), [8.0, 12.0]),
        "PAWN" => (Some([SHOP, 18.0, 16.0, 11.0]), [7.0, 11.0]),
        "TVRN" => (Some([SHOP, 28.0, 20.0, 14.0]), [8.0, 13.0]),
        "BANK" => (Some([HALL, 32.0, 30.0, 16.0]), [9.0, 13.0]),
        "TEMP" => (Some([HALL, 26.0, 46.0, 19.0]), [8.0, 12.0]),
        "LIBR" => (Some([HALL, 30.0, 24.0, 16.0]), [8.0, 13.0]),
        "FIGH" => (Some([HALL, 30.0, 28.0, 15.0]), [8.0, 12.0]),
        "MAGE" => (Some([TOWER, 15.0, 15.0, 44.0]), [9.0, 14.0]),
        "THIE" => (Some([SHOP, 22.0, 18.0, 11.0]), [7.0, 10.0]),
        _ => (None, [7.0, 12.0]),
    }
}

fn cell_corner(r: usize, c: usize) -> [f64; 2] {
    let half = (IMPERIAL_CELLS / 2) as f64;
    [(c as f64 - half) * BLOCK_M, (r as f64 - half) * BLOCK_M]
}

/// buildIntroDistricts: the houses on every cell of Daggerfall's blocks (BUILDING_FLOATS each), and the gardens'
/// corners.
pub fn build_intro_districts() -> (Vec<f32>, Vec<[f64; 2]>) {
    let plan = imperial_city_plan();
    let mut out: Vec<f64> = Vec::new();
    let mut gardens = Vec::new();
    #[allow(clippy::too_many_arguments)]
    let mut push =
        |x: f64, z: f64, w: f64, d: f64, h: f64, roof_h: f64, turned: f64, seed: f64, look: Look, rk, kind| {
            let roof = if seed < 0.18 {
                4.0
            } else if seed > 0.9 {
                2.0
            } else {
                look.1
            };
            let c = look.0;
            out.extend([x, z, w, d, h, roof_h, turned, seed, c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, roof, rk, kind]);
        };
    for (r, row) in plan.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == "L" || cell == "O" || cell == "I" {
                continue;
            }
            let [x0, z0] = cell_corner(r, c);
            if cell == "G" {
                gardens.push([x0, z0]);
                continue;
            }
            let (great, tall) = trade(cell);
            let look = district_look(set_city::imperial_district_at(x0 + BLOCK_M / 2.0, z0 + BLOCK_M / 2.0));
            let (street, n) = (6.0, 3usize);
            let inner = BLOCK_M - street * 2.0;
            let lot = inner / n as f64;
            let (rf, cf) = (r as f64, c as f64);
            for ly in 0..n {
                for lx in 0..n {
                    let k = ly * n + lx;
                    let kf = k as f64;
                    let seed = rand(rf * 64.0 + cf, kf, 1.0);
                    let cx = x0 + street + (lx as f64 + 0.5) * lot;
                    let cz = z0 + street + (ly as f64 + 0.5) * lot;
                    if let (0, Some([kind, gw, gd, gh])) = (k, great) {
                        let gx = x0 + street + gw.min(inner) / 2.0 + 2.0;
                        let gz = z0 + street + gd.min(inner) / 2.0 + 2.0;
                        let roof_kind = if kind == TOWER {
                            ROOF_PYRAMID
                        } else if kind == HALL && cell == "BANK" {
                            ROOF_FLAT
                        } else {
                            ROOF_GABLE
                        };
                        let roof_h = if kind == TOWER { gw * 1.1 } else { gw.min(gd) * 0.42 };
                        push(gx, gz, gw, gd, gh, roof_h, 0.0, seed, look, roof_kind, kind);
                        if cell == "TEMP" {
                            let s = rand(rf, cf, 7.0);
                            push(
                                gx + gw / 2.0 + 5.0,
                                gz - gd / 2.0 + 6.0,
                                9.0,
                                9.0,
                                34.0,
                                11.0,
                                0.0,
                                s,
                                look,
                                ROOF_PYRAMID,
                                TOWER,
                            );
                        }
                        continue;
                    }
                    if let Some(g) = great {
                        if g[1] > lot && ((lx <= 1 && ly <= 1) || (g[2] > lot * 1.6 && lx <= 1 && ly <= 2)) {
                            continue; // under the great one
                        }
                    }
                    if seed < 0.1 {
                        continue; // a yard
                    }
                    let w = lot * (0.55 + rand(rf, cf, kf * 3.0) * 0.32);
                    let d = lot * (0.55 + rand(rf, cf, kf * 3.0 + 1.0) * 0.32);
                    let h = tall[0] + rand(rf, cf, kf * 5.0) * (tall[1] - tall[0]);
                    let jx = (rand(rf, cf, kf * 7.0) - 0.5) * (lot - w) * 0.8;
                    let jz = (rand(rf, cf, kf * 7.0 + 1.0) - 0.5) * (lot - d) * 0.8;
                    let turned = if rand(rf, cf, kf * 11.0) < 0.5 { 0.0 } else { 1.0 };
                    let roof_h = w.min(d) * (0.32 + rand(rf, cf, kf * 13.0) * 0.14);
                    let kind = if seed < 0.35 { SHOP } else { HOUSE };
                    push(cx + jx, cz + jz, w, d, h, roof_h, turned, seed, look, ROOF_GABLE, kind);
                }
            }
        }
    }
    (out.into_iter().map(|v| v as f32).collect(), gardens)
}

/// How far past the city the film's woods are stood as trees (metres from the middle).
const WOODS_REACH: f64 = 4600.0;

/// buildIntroTrees: the city's own trees, the gardens', and the woods past the lake (x, z, height, seed each).
pub fn build_intro_trees(gardens: &[[f64; 2]]) -> Vec<f32> {
    let mut out: Vec<f64> = Vec::new();
    let tile = 6.4;
    let r = set_city::m::ISLE + 20.0;
    let mut z = -r;
    while z < r {
        let mut x = -r;
        while x < r {
            if x * x + z * z <= r * r {
                let (cx, cz) = (x + tile / 2.0, z + tile / 2.0);
                if set_city::imperial_tree(cx, cz) >= 0 {
                    let s = rand(cx * 10.0, cz * 10.0, 3.0);
                    out.extend([cx + (s - 0.5) * 3.0, cz + (rand(cx, cz, 4.0) - 0.5) * 3.0, 9.0 + s * 9.0, s]);
                }
            }
            x += tile;
        }
        z += tile;
    }
    for &[x0, z0] in gardens {
        for k in 0..9 {
            let k = k as f64;
            let s = rand(x0, z0, k);
            out.extend([
                x0 + 10.0 + rand(x0, z0, k + 20.0) * (BLOCK_M - 20.0),
                z0 + 10.0 + rand(x0, z0, k + 40.0) * (BLOCK_M - 20.0),
                10.0 + s * 8.0,
                s,
            ]);
        }
    }
    let (step, lake) = (34.0, set_city::m::LAKE);
    let mut z = -WOODS_REACH;
    while z < WOODS_REACH {
        let mut x = -WOODS_REACH;
        while x < WOODS_REACH {
            let rr = hypot(&[x, z]);
            if rr >= lake + 40.0 && rr <= WOODS_REACH {
                let grove = sin(x * 0.0021 + 1.3) * sin(z * 0.0017 - 0.4) + sin((x + z) * 0.0009) * 0.6;
                let keep = if grove > 0.15 { 0.85 } else { 0.08 };
                let s = rand(x, z, 9.0);
                if s <= keep * (1.0 - ((rr - lake) / (WOODS_REACH - lake)) * 0.5) {
                    let (jx, jz) = (rand(x, z, 10.0) - 0.5, rand(x, z, 11.0) - 0.5);
                    out.extend([x + jx * step, z + jz * step, 12.0 + s * 14.0, s]);
                }
            }
            x += step;
        }
        z += step;
    }
    out.into_iter().map(|v| v as f32).collect()
}

pub const GROUND_SPAN: f64 = 6000.0;
pub const GROUND_TEXELS: usize = 750;

/// buildIntroGround: the city's tile on a GROUND_TEXELS square over GROUND_SPAN metres (the land past the lake 4).
pub fn build_intro_ground() -> Vec<u8> {
    let m = GROUND_SPAN / GROUND_TEXELS as f64;
    let mut out = vec![0u8; GROUND_TEXELS * GROUND_TEXELS];
    for y in 0..GROUND_TEXELS {
        for x in 0..GROUND_TEXELS {
            let wx = (x as f64 + 0.5) * m - GROUND_SPAN / 2.0;
            let wz = (y as f64 + 0.5) * m - GROUND_SPAN / 2.0;
            out[y * GROUND_TEXELS + x] = set_city::imperial_tile(wx, wz).min(4) as u8;
        }
    }
    out
}

/// buildIntroPlan: a texel a cell, 0 the lake, 1 the land past it, 2 the city's own, 3 Daggerfall's, 4 a garden.
pub fn build_intro_plan() -> Vec<u8> {
    imperial_city_plan()
        .iter()
        .flatten()
        .map(|&cell| match cell {
            "L" => 0,
            "O" => 1,
            "I" => 2,
            "G" => 4,
            _ => 3,
        })
        .collect()
}

/// The whole film: buildIntroCity's city and the continent's field, with the constants the film's passes read.
pub fn build_film_data() -> FilmData {
    let landmarks = build_intro_landmarks();
    let (buildings, gardens) = build_intro_districts();
    let field = tam::build_tamriel_field(&tam::geography(), tam::FIELD_W, tam::FIELD_H, tam::INTRO_MAP_SEED);
    let ic = tam::IMPERIAL_CITY_AT;
    let far = tam::field_colour_at(&field, ic[0] + 1.6, ic[1] + 1.6);
    FilmData {
        landmark_positions: landmarks.positions,
        landmark_normals: landmarks.normals,
        landmark_uvs: landmarks.uvs,
        landmark_material: landmarks.material,
        landmark_indices: landmarks.indices,
        building_count: (buildings.len() / BUILDING_FLOATS) as u32,
        buildings,
        trees: build_intro_trees(&gardens),
        ground: build_intro_ground(),
        plan: build_intro_plan(),
        cells: IMPERIAL_CELLS as u32,
        cell_m: BLOCK_M,
        ground_span: GROUND_SPAN,
        roofs: ROOFS,
        field_w: field.w as u32,
        field_h: field.h as u32,
        field_rgba: field.rgba,
        field_border: field.border,
        far_ground: far.map(f64::from),
        picture: [tam::PICTURE_W as f64, tam::PICTURE_H as f64],
        unit_m: tam::UNIT_M,
        byte_m: tam::BYTE_M,
        shore: tam::SHORE,
        ic,
        rivers: tam::river_segments(),
        cities: tam::city_points(),
        land: Land { centre: tam::tamriel_centre(), span: tam::tamriel_span() },
    }
}
