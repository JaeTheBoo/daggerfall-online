//! Matches conformance/assets/underwater.mjs: the decoration pools, the seeded stream, the passes, the spacing, the
//! placement over the part's made-up heightmap and floor, the trim, the edge flood, and the underwater look.
//! Skips without the fixture.

use dfo_terrain::seafloor::{dw_ocean_local_y, FloorHeights, MapData};
use dfo_terrain::underwater::decorations::{self as d, water_biome as wb, Placement, Rec, SeededRandom, SpacingGrid};
use dfo_terrain::underwater::look::{refracted_sun, underwater_look_uniforms, LookFrame};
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
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/underwater.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).expect("fixture is JSON")),
        Err(_) => {
            eprintln!("no fixture underwater.json: run `node conformance/run-part.mjs underwater`; skipped");
            None
        }
    }
}

fn eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| eq(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| eq(v, w)))
        }
        _ => a == b,
    }
}

/// The part's made-up ground and floor.
fn samples() -> Vec<f32> {
    let mut s = vec![0f32; 129 * 129];
    for b in 0..129 {
        for a in 0..129 {
            s[b * 129 + a] = if (a * 3 + b * 5) % 17 < 13 { 0.0 } else { 1.0 };
        }
    }
    s
}
fn floor() -> FloorHeights {
    let o = dw_ocean_local_y();
    let mut v = vec![0f32; 65 * 65];
    for i in 0..65 {
        for j in 0..65 {
            v[i * 65 + j] = (o - 6.0 - ((i * 3 + j * 5) % 40) as f64 * 0.6) as f32;
        }
    }
    let mut q = vec![0u8; 64 * 64];
    for i in 0..64 {
        for j in 0..64 {
            q[i * 64 + j] = u8::from((i + j) % 7 != 0);
        }
    }
    FloorHeights { vertex_local_y: v, floor_quad_water: q }
}
fn visual_height(r: Rec) -> f64 {
    if (r.archive * 7 + r.record * 3).is_multiple_of(11) {
        0.0
    } else if r.record.is_multiple_of(13) {
        30.0
    } else {
        0.5 + ((r.archive + r.record) % 5) as f64 * 0.4
    }
}

const PIXELS: [(i32, i32); 5] = [(0, 0), (10, 20), (-3, 7), (500, 400), (1000, 1500)];
const CLIMATES: [i32; 7] = [223, 229, 228, 231, 230, 224, 0];
const FREQS: [f64; 4] = [0.0, 0.3, 1.0, 2.6];
const SEEDS: [i32; 5] = [0, 1, -1, 123456789, -987654321];

fn placed(ps: Option<Vec<d::Placed>>) -> Value {
    ps.map_or(Value::Null, |ps| {
        let v: Vec<f64> = ps
            .iter()
            .flat_map(|p| [p.rec.archive as f64, p.rec.record as f64, p.local[0], p.local[1], p.local[2]])
            .collect();
        json!([ps.len(), f64s(&v)])
    })
}

#[test]
fn underwater_matches_the_js() {
    let Some(want) = fixture() else { return };
    let s = samples();
    let md = MapData { samples: Some(&s), tilemap: None };
    let fl = floor();
    let pools: Vec<Value> = [wb::OPEN_OCEAN, wb::TROPICAL, wb::TEMPERATE, wb::SWAMP, wb::COLD, wb::DESERT, 0, wb::ANY]
        .iter()
        .map(|&b| {
            let p = d::pool_for_biome(b);
            json!([p.len(), f64s(&p.iter().flat_map(|r| [r.archive as f64, r.record as f64]).collect::<Vec<_>>())])
        })
        .collect();
    let streams: Vec<Value> = SEEDS
        .iter()
        .map(|&seed| {
            let mut r = SeededRandom::new(seed);
            let mut out = Vec::new();
            for _ in 0..20 {
                out.extend([r.value(), r.range(0, 3) as f64, r.range(5, 5) as f64, r.range(-4, 900) as f64]);
            }
            json!(f64s(&out))
        })
        .collect();
    let rolls: Vec<Value> = FREQS
        .iter()
        .chain(&[-1.0, 5.999])
        .map(|&f| {
            let mut r = SeededRandom::new(77);
            json!((0..8).map(|_| d::roll_decoration_passes(f, &mut r)).collect::<Vec<_>>())
        })
        .collect();
    let passes: Vec<Value> = [0, 1, 2, 3, 7, 20]
        .iter()
        .map(|&p| json!(CLIMATES.iter().map(|&c| d::decoration_passes_for_biome(p, c)).collect::<Vec<_>>()))
        .collect();
    let mut grid = SpacingGrid::new();
    let spacing: Vec<bool> = [
        [1.0, 0.0, 1.0],
        [3.0, 0.0, 4.0],
        [6.1, 0.0, 1.0],
        [-2.0, 0.0, -2.0],
        [4.99, 0.0, 4.99],
        [10.0, 0.0, 10.0],
        [14.9, 0.0, 10.0],
    ]
    .iter()
    .map(|&p| d::can_place_decoration(p, &mut grid))
    .collect();
    let r = |archive, record| Rec { archive, record };
    let recs = [r(106, 2), r(106, 7), r(106, 0), r(211, 9), r(305, 1), r(502, 31)];
    let mut authored = Vec::new();
    authored.extend(recs.iter().map(|&q| d::authored_visual_height(q, &|_| None, None)));
    let scaled = |q: Rec| Some(q.record as f64 * 0.3);
    let repl = |q: Rec| Some(q.archive as f64 / 100.0);
    authored.extend(recs.iter().map(|&q| d::authored_visual_height(q, &scaled, Some(&repl))));
    authored.extend(recs.iter().map(|&q| d::authored_visual_height(q, &|_| Some(2.2), Some(&|_| None))));
    let mut place = Vec::new();
    let a = |c, floor| Placement { map_data: &md, floor, climate_index: c, visual_height: &visual_height };
    for &(x, y) in &PIXELS {
        for &c in &CLIMATES {
            for &f in &FREQS {
                place.push(placed(d::place_tile_decorations(x, y, &a(c, Some(&fl)), f, 2304)));
            }
        }
    }
    place.push(placed(d::place_tile_decorations(10, 20, &a(223, Some(&fl)), 2.6, 50)));
    place.push(placed(d::place_tile_decorations(10, 20, &a(223, None), 2.6, 50)));
    let trims: Vec<Value> = [0, 3, 10]
        .iter()
        .map(|&cap| {
            let mut ps: Vec<d::Placed> =
                (0..10).map(|i| d::Placed { rec: r(i, 0), local: [i as f64, 0.0, 0.0] }).collect();
            d::trim_decoration_positions(&mut ps, cap, &mut SeededRandom::new(5));
            json!(ps.iter().map(|p| p.rec.archive).collect::<Vec<_>>())
        })
        .collect();
    let caps: Vec<Value> = [-5.0, 0.0, 0.9, 1.0, 63.7, 2304.0, 5000.0, f64::NAN, 4294967297.0]
        .iter()
        .map(|&v| json!([d::decoration_cap(v), d::populate_radius(v)]))
        .collect();
    let floods: Vec<Value> = [(6, 5), (1, 1), (4, 1), (1, 4)]
        .iter()
        .map(|&(w, h)| {
            let mut data = vec![0u8; w * h * 4];
            for i in 0..w * h {
                let k = (i * 37) % 11;
                let px: [u8; 4] = if k < 3 {
                    [0, 0, 0, 255]
                } else if k < 5 {
                    [200, 10, 10, 8]
                } else if k < 7 {
                    [12, 12, 13, 255]
                } else {
                    [90, 120, 40, 255]
                };
                data[i * 4..i * 4 + 4].copy_from_slice(&px);
            }
            let changed = d::clear_edge_black_pixels(w, h, &mut data);
            json!([changed, fnv(&data)])
        })
        .collect();
    let suns = [
        [0.0, 1.0, 0.0],
        [0.6, 0.8, 0.0],
        [0.3, 0.1, -0.948683],
        [0.0, -0.2, 0.979796],
        [0.0, 0.0, 1.0],
        [1e-7, 1.0, 0.0],
    ];
    let mut look = Vec::new();
    let mut push = |u: dfo_terrain::underwater::look::LookUniforms| {
        look.extend(u.keep.iter().chain(&u.body).chain(&u.sun_w).chain(&u.shaft).copied())
    };
    for &to_sun in &suns {
        for depth in [-1.0, 0.0, 3.0, 40.0, 90.0] {
            for (daylight, sun_scale) in [(1.0, 1.0), (0.3, 0.5), (0.0, 1.0), (1.5, -2.0)] {
                push(underwater_look_uniforms(&LookFrame {
                    depth,
                    daylight,
                    to_sun,
                    sun_color: &[1.0, 0.9, 0.8],
                    sun_scale,
                }));
            }
        }
    }
    push(underwater_look_uniforms(&LookFrame {
        depth: 5.0,
        daylight: 0.7,
        to_sun: suns[1],
        sun_color: &[0.5],
        sun_scale: 1.0,
    }));
    let refracted: Vec<f64> = suns.iter().flat_map(|&s| refracted_sun(s).unwrap_or([9.0, 9.0, 9.0])).collect();
    let got = json!({
        "biomes": (0..240).map(|i| d::climate_to_biome(i).to_string()).collect::<Vec<_>>().join(","),
        "pools": pools,
        "streams": streams,
        "rolls": rolls,
        "passes": passes,
        "spacing": spacing,
        "authored": f64s(&authored),
        "clearance": recs.iter().map(|&q| json!([d::seafloor_clearance(q), d::frames_per_second_of(q.archive), d::uses_archive_animation(q)])).collect::<Vec<_>>(),
        "seeds": PIXELS.iter().map(|&(x, y)| d::tile_decoration_seed(x, y)).collect::<Vec<_>>(),
        "place": place,
        "trims": trims,
        "caps": caps,
        "floods": floods,
        "refracted": f64s(&refracted),
        "look": f64s(&look),
    });
    let (go, wo) = (got.as_object().unwrap(), want.as_object().unwrap());
    assert_eq!(go.len(), wo.len());
    for (k, w) in wo {
        let g = &go[k];
        if let (Value::Array(ga), Value::Array(wa)) = (g, w) {
            assert_eq!(ga.len(), wa.len(), "{k}: length");
            for (i, (p, q)) in ga.iter().zip(wa).enumerate() {
                assert!(eq(p, q), "{k}[{i}]: got {p} want {q}");
            }
        }
        assert!(eq(g, w), "{k}: got {g} want {w}");
    }
}
