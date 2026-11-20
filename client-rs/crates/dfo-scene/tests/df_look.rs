//! The Daggerfall look (`dfo_scene::df_look`) against conformance/assets/dflook.mjs: OKLab, the grain, the seeds and
//! whole pictures grained and snapped over a made palette, hash for hash.

mod sdcommon;

use dfo_scene::df_look::{look_seed, oklab, texel_grain, DfLook};
use dfo_scene::festival::{festival_painters, FESTIVAL_ARCHIVE};
use sdcommon::{f64s, fixture, fnv, same};
use serde_json::json;

const SEEDS: [(i32, i32); 5] = [(38291, 0), (38291, 4), (0, 0), (-5, 7), (2147483647, 3)];

fn made_palette() -> [u8; 768] {
    std::array::from_fn(|j| (((j / 3) * [7, 13, 29][j % 3]) % 256) as u8)
}

/// A 40 x 24 gradient, every seventh texel clear.
fn gradient() -> Vec<u8> {
    (0..40 * 24)
        .flat_map(|t| {
            let (x, y) = (t % 40, t / 40);
            [((x * 6) % 256) as u8, ((y * 11) % 256) as u8, ((x * y * 3) % 256) as u8, if t % 7 == 0 { 0 } else { 255 }]
        })
        .collect()
}

#[test]
fn df_look_matches_js() {
    let Some(want) = fixture("dflook") else { return };
    same("off", &json!(fnv(&gradient())), &want["off"]);
    let lab: Vec<f64> = [[0.0, 0.0, 0.0], [255.0, 255.0, 255.0], [10.0, 200.0, 30.0], [128.0, 64.0, 250.0]]
        .iter()
        .flat_map(|[r, g, b]| oklab(*r, *g, *b))
        .collect();
    same("lab", &json!(f64s(&lab)), &want["lab"]);
    let seeds: Vec<i32> = SEEDS.iter().map(|&(a, r)| look_seed(a, r)).collect();
    same("seeds", &json!(seeds), &want["seeds"]);
    let grain: Vec<f64> = seeds
        .iter()
        .flat_map(|&s| [(0, 0), (1, 0), (5, 9), (-1, 3), (63, 2)].map(|(x, y)| texel_grain(s, x, y)))
        .collect();
    same("grain", &json!(f64s(&grain)), &want["grain"]);
    let mut look = DfLook::new(made_palette());
    let g: Vec<String> = seeds.iter().map(|&s| fnv(&look.apply(&gradient(), 40, s))).collect();
    same("gradient", &json!(g), &want["gradient"]);
    let f: Vec<String> = festival_painters()
        .iter()
        .map(|(rec, paint)| {
            let img = paint();
            fnv(&look.apply(&img.colors, img.width, look_seed(FESTIVAL_ARCHIVE as i32, *rec as i32)))
        })
        .collect();
    same("festival", &json!(f), &want["festival"]);
}

#[test]
fn clear_texels_and_alpha_are_kept() {
    let mut look = DfLook::new(made_palette());
    let src = gradient();
    let out = look.apply(&src, 40, 9);
    for (o, s) in out.chunks_exact(4).zip(src.chunks_exact(4)) {
        assert_eq!(o[3], s[3]);
        if s[3] == 0 {
            assert_eq!(o, s);
        }
    }
}
