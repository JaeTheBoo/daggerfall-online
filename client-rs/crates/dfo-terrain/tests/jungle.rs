//! The jungle's ground against the JS's (conformance/assets/jungleground.mjs): Bantha's area, the jungle's field and
//! depth, the trails and the haze, each sweep hash for hash. Skips without the fixture.

use dfo_terrain::jungle::bantha::bantha_area_has;
use dfo_terrain::jungle::haze::*;
use dfo_terrain::jungle::region::*;
use dfo_terrain::jungle::trails::*;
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
fn b(v: bool) -> f64 {
    v as u8 as f64
}

const PIXELS: [(i32, i32); 7] = [(860, 300), (902, 272), (700, 279), (400, 100), (-40, 120), (-32, 118), (990, 356)];

fn field(beyond: bool) -> JungleField {
    let stub: Option<Box<dyn Fn(i32, i32) -> bool>> =
        beyond.then(|| Box::new(|x: i32, y: i32| (x + 40) * (x + 40) + (y - 120) * (y - 120) < 81) as _);
    JungleField::new(1000, 500, Box::new(bantha_area_has), stub, JUNGLE_FIELD_REACH, JUNGLE_BEYOND_MAX)
}

#[test]
fn the_jungle_ground_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/jungleground.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("jungleground: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let same = |path: &str, got: Value| assert_eq!(&got, fx.pointer(path).unwrap(), "{path}");

    let mut has = Vec::new();
    for y in 265..365 {
        for x in (580..1000).step_by(3) {
            has.push(b(bantha_area_has(x, y)));
        }
    }
    same("/area", json!(f64s(&has)));

    let (mut f, mut bay) = (field(true), field(false));
    let mut at = Vec::new();
    for (px, py) in PIXELS {
        for d in -3..=3 {
            at.push(f.at(px + d, py - d));
            at.push(bay.at(px + d, py + d));
        }
    }
    same("/at", json!(f64s(&at)));

    let (mut nines, mut signed, mut depths) = (Vec::new(), Vec::new(), Vec::new());
    for (px, py) in PIXELS {
        let nine = jungle_nine(&mut f, px, py);
        nines.push(nine.map_or(Value::Null, |n| json!(f64s(&n))));
        let Some(nine) = nine else { continue };
        for i in 0..=8 {
            for j in 0..=8 {
                let (x, z) = (i as f64 * 102.4 + 0.3, j as f64 * 102.4 - 0.2);
                signed.push(jungle_signed_at(&nine, x, z));
                depths.push(jungle_depth_at(px, py, &nine, x, z));
            }
        }
    }
    same("/nines", json!(nines));
    same("/signed", json!(f64s(&signed)));
    same("/depths", json!(f64s(&depths)));

    let mut shares = Vec::new();
    let mut d = -2500.0;
    while d <= 4500.0 {
        shares.extend([jungle_share(d), jungle_air_share(d), haze_share(d)]);
        d += 37.5;
    }
    same("/shares", json!(f64s(&shares)));
    let draws: Vec<f64> =
        (0..200).map(|k| jungle_floor_draw(k as f64 * 13.37 - 900.0, 400.0 - k as f64 * 7.91)).collect();
    same("/draws", json!(f64s(&draws)));

    let dist: Vec<f64> = (0..400).map(|k| trail_distance(k as f64 * 17.3 - 3000.0, k as f64 * -9.7 + 1200.0)).collect();
    same("/trailDistance", json!(f64s(&dist)));
    let (mut blocks, mut room, mut clear) = (Vec::new(), Vec::new(), Vec::new());
    for (px, py) in PIXELS {
        blocks.push(json!(f64s(&trail_blocks(px, py))));
        for k in 0..40 {
            let (x, z) = ((k as f64 * 97.3) % 819.2, (k as f64 * 53.1) % 819.2);
            room.push(trail_room(px, py, x, z));
            clear.push(b(trail_clear(px, py, x, z, (k % 5) as f64 * 1.5)));
        }
    }
    same("/blocks", json!(blocks));
    same("/room", json!(f64s(&room)));
    same("/clear", json!(f64s(&clear)));
    let reach: Vec<Value> = PIXELS
        .iter()
        .map(|&(px, py)| jungle_nine(&mut f, px, py).map_or(Value::Null, |n| json!(trails_reach(&n))))
        .collect();
    same("/reach", json!(reach));

    let mut shape = vec![0u8; 128 * 128];
    for y in 50..70 {
        for x in 40..75 {
            shape[y * 128 + x] = 1;
        }
    }
    let rects = [
        TrailRect { x_min: 40, x_max: 70, y_min: 50, y_max: 80, shape: None },
        TrailRect { x_min: 40, x_max: 75, y_min: 50, y_max: 70, shape: Some(shape) },
    ];
    let cleared: Vec<Value> = rects
        .iter()
        .map(|r| {
            let mut o = Vec::new();
            for y in (0..=128).step_by(2) {
                for x in (0..=128).step_by(2) {
                    o.push(b(corner_cleared(r, x, y)));
                }
            }
            json!(f64s(&o))
        })
        .collect();
    same("/cleared", json!(cleared));
    let mut paints = Vec::new();
    for (px, py) in PIXELS {
        for (whole, rect) in [(false, None), (true, None), (true, Some(&rects[1]))] {
            let mut tile_data: Vec<u8> =
                (0..129 * 129).map(|i| if i % 11 == 0 { 0 } else { 2 + (i % 3) as u8 }).collect();
            let tilemap: Vec<u8> = (0..128 * 128).map(|i| if i % 7 == 0 { 5 } else { 0 }).collect();
            let nine = jungle_nine(&mut f, px, py).or(whole.then_some([3.0; 9]));
            let paths = paint_jungle_trails(&mut tile_data, &tilemap, None, px, py, nine.as_ref(), whole, rect);
            paints.push(json!({ "tiles": fnv(&tile_data), "paths": paths.map(|p| fnv(&p)) }));
        }
    }
    same("/paints", json!(paints));

    // haze
    let mut day = Vec::new();
    let mut h = -6.0;
    while h <= 30.0 {
        day.push(haze_day_factor(h));
        h += 0.35;
    }
    same("/haze/day", json!(f64s(&day)));
    let drift: Vec<f64> = (0..150)
        .map(|k| {
            let wind = match k % 3 {
                0 => None,
                1 => Some([3.0, -4.0]),
                _ => Some([0.0, 0.0]),
            };
            let k = k as f64;
            haze_drift(k * 91.7 - 5000.0, 3000.0 - k * 41.3, k * 13.1, wind)
        })
        .collect();
    same("/haze/drift", json!(f64s(&drift)));
    let mut mean = Vec::new();
    let mut a = -2.0;
    while a <= 4.0 {
        let mut bb = -2.0;
        while bb <= 4.0 {
            mean.push(haze_mean(a, bb));
            bb += 0.25;
        }
        a += 0.5;
    }
    same("/haze/mean", json!(f64s(&mean)));
    let mut s = HazeState::default();
    let eyes = [[0.0, 30.0, 0.0], [3.0, 31.0, 4.0], [400.0, 20.0, 0.0], [402.0, 20.0, 1.0]];
    let mut steps = Vec::new();
    for (k, eye) in eyes.iter().enumerate() {
        let kf = k as f64;
        step_haze(&mut s, 0.016 * (kf + 1.0), *eye, 0.2 * kf, 0.004 + 0.001 * kf, 20.0 + kf);
        steps.extend([s.share, s.density, s.floor]);
        steps.extend(haze_uniforms(&s).map(|v| v as f64));
    }
    same("/haze/steps", json!(f64s(&steps)));
    let u = haze_uniforms(&s);
    let off = haze_uniforms(&HazeState::default());
    let mut looks = Vec::new();
    for uu in [&u, &off] {
        for k in 0..60 {
            let kf = k as f64;
            let eye = [kf * 3.1, 10.0 + (k % 9) as f64 * 7.0, -kf * 2.3];
            let p = [kf * 31.1 - 500.0, (k % 13) as f64 * 11.0, kf * 17.9 - 300.0];
            looks.extend([
                haze_transmittance(uu, eye, p),
                haze_density_at(uu, p[1]),
                haze_column(uu, eye[1]),
                b(haze_hides(uu, eye, [p[0], p[1], p[2], p[0] + 20.0, p[1] + 15.0, p[2] + 9.0], [1.0, 2.0, -3.0])),
            ]);
        }
    }
    same("/haze/looks", json!(f64s(&looks)));
    let factor = |ff: Option<f64>| ff.map(|ff: f64| libm::exp(-(-libm::log(ff) / 300.0) * 300.0));
    let ffs = [None, Some(0.5), Some(0.0001), Some(1.0)];
    let fogs: Vec<f64> = ffs.iter().map(|&ff| factor(ff).unwrap_or(1.0)).collect();
    same("/haze/fogFactors", json!(f64s(&fogs)));
    let mut colours = Vec::new();
    for fog in [[0.5, 0.6, 0.7], [0.9, 0.2, 0.1], [0.0, 0.0, 0.0]] {
        for ff in ffs {
            colours.extend(haze_color_of(fog).map(|v| v as f64));
            colours.extend(fog_color_with(fog, factor(ff), &u, 25.0).map(|v| v as f64));
            colours.extend(haze_sky_uniform(fog, &u, 25.0).map(|v| v as f64));
        }
    }
    same("/haze/colours", json!(f64s(&colours)));
    let weather: Vec<f64> = ["sunny", "rain", "thunder", "ashfall", "nope"].map(haze_weather_factor).to_vec();
    same("/haze/weather", json!(f64s(&weather)));
}
