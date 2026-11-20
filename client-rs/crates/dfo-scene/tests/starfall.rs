//! The fallen star (`dfo_scene::starfall::{model, art, glass}`) against conformance/assets/starfall.mjs: layout, rim,
//! models under made-up ground, every picture and the sliver's texels, hash for hash.

mod sdcommon;

use dfo_scene::starfall::art::{star_art, STAR_DARK_RECORD, STAR_GOLD_RECORD};
use dfo_scene::starfall::glass::{starglass_art, starglass_texel, Texel};
use dfo_scene::starfall::model::{build_star_model, rim_at, star_layout, StarParts};
use sdcommon::{f64s, fixture, model, picture, same};
use serde_json::{json, Value};

const STARS: [(i64, i64); 5] = [(0, 0), (1, 2), (12345, 7), (100000003, 1), (-5, 3)];
const RIMS: [f64; 12] = [0.0, 2.0, 3.85, 4.0, 5.5, 6.99, 7.0, 7.5, 9.0, 9.6, 10.0, -1.0];

fn ground(i: usize) -> Box<dyn Fn(f64, f64) -> f64> {
    match i {
        0 => Box::new(|_, _| 0.0),
        1 => Box::new(|x, z| 0.02 * x * x - 0.03 * z + 0.01 * x * z),
        _ => Box::new(|x, z| if x > 3.0 { f64::NAN } else { 0.1 * z + 0.5 }),
    }
}

#[test]
fn starfall_matches_the_js() {
    let Some(want) = fixture("starfall") else { return };
    let layout: Vec<Value> = STARS
        .iter()
        .map(|&(n, k)| {
            let l = star_layout(n, k);
            let mut v: Vec<f64> = Vec::new();
            for s in &l.shards {
                v.extend([s.base[0], s.base[1], s.lean[0], s.lean[1], s.h, s.w, s.sides as f64]);
            }
            for s in &l.stones {
                v.extend([s.x, s.z, s.s]);
            }
            v.extend(&l.threads);
            json!(f64s(&v))
        })
        .collect();
    let d = StarParts::default();
    let parts = [
        d,
        StarParts { ground: false, ..d },
        StarParts { stone: false, thread: false, ..d },
        StarParts { thread: false, glass: STAR_GOLD_RECORD, ..d },
        StarParts { ground: false, stone: true, thread: false, glass: STAR_DARK_RECORD },
    ];
    let pic = |i: &dfo_scene::sd::pixel_kit::Img| picture(i.width, i.height, &i.colors);
    let glass = starglass_art();
    let mut texels = String::new();
    for y in -1..=22 {
        for x in -1..=20 {
            texels.push(match starglass_texel(x, y) {
                Some(Texel::Vein) => '2',
                Some(Texel::Glass) => '1',
                None => '0',
            });
        }
    }
    let got = json!({
        "layout": layout,
        "rim": f64s(&RIMS.map(rim_at)),
        "models": STARS.iter().flat_map(|&(n, k)| (0..3).map(move |g| model(&build_star_model(n, k, &*ground(g), d)))).collect::<Vec<_>>(),
        "parts": parts.iter().map(|&p| model(&build_star_model(1, 2, &*ground(1), p))).collect::<Vec<_>>(),
        "art": star_art().iter().map(|(rec, a)| json!([rec, pic(&a.albedo), pic(&a.emission)])).collect::<Vec<_>>(),
        "glass": pic(&glass),
        "texels": texels,
    });
    same("starfall", &got, &want);
}
