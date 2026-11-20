//! The Hour's shared drawing (`dfo_scene::sd`) against conformance/assets/sd_base.mjs: the stones' places, realmIsland
//! in each option packed as packRealmFaces packs it, the noise, the dither and the paint box.

mod sdcommon;

use dfo_scene::sd::look::SD_RAMP;
use dfo_scene::sd::pixel_kit as k;
use dfo_scene::sd::steps_law::{gust_at, sd_course, Kind};
use dfo_scene::sd::{realm_island, stone_pos, Faces, IslandOpts, Uv};
use sdcommon::{f64s, fixture, model, picture, same};
use serde_json::json;

/// sd_base.mjs paintSampler, call for call.
fn paint_sampler() -> serde_json::Value {
    let mut img = k::image(48, 40);
    let n = k::noise_field(7, 6, 48.0, 40.0, None);
    let mut r = k::rng(99);
    for y in 0..40 {
        for x in 0..48 {
            let (x, y) = (x as f64, y as f64);
            let c = k::ramp(&SD_RAMP.brass, n(x, y), x, y);
            k::put(&mut img, x, y, c);
        }
    }
    k::bevel(&mut img, 3, 4, 10, 7, k::step(&SD_RAMP.brass, 5.0), k::step(&SD_RAMP.brass, 0.0));
    k::bevel(&mut img, 44, 37, 8, 6, [255, 0, 0], [0, 0, 255]);
    k::rivet(&mut img, 20.0, 20.0, [200, 180, 90], [40, 30, 10], [255, 255, 240]);
    for _ in 0..30 {
        let x = r() * 60.0 - 6.0;
        let y = r() * 50.0 - 5.0;
        let c = k::blend_rgb(k::texel_at(&img, x + 1.0, y), [10, 200, 30], r());
        k::put_texel(&mut img, x, y, c, 200);
    }
    k::put(&mut img, 5.0, 5.0, k::scale([100, 50, 25], 2.7));
    let pal = k::palette_of(&[&SD_RAMP.brass, &SD_RAMP.verdigris]);
    let before = k::off_palette(&img, &pal);
    k::quantize(&mut img, &pal);
    json!({ "before": before, "after": k::off_palette(&img, &pal), "img": picture(img.width, img.height, &img.colors) })
}

#[test]
fn hour_shared_drawing_matches_js() {
    let Some(want) = fixture("sd_base") else { return };
    let stones: Vec<f64> = stone_pos().iter().flatten().copied().collect();
    same("stones", &json!(f64s(&stones)), &want["stones"]);

    let shifted = |x: f64, z: f64| -> Uv { [x * 0.1 + 0.5, z * 0.1 + 0.5] };
    let opts = [
        IslandOpts::default(),
        IslandOpts { bands: 3, ..Default::default() },
        IslandOpts { y: 1.5, teeth: false, ..Default::default() },
        IslandOpts { floor: false, ..Default::default() },
        IslandOpts { uv_of: &shifted, ..Default::default() },
    ];
    for (i, o) in opts.iter().enumerate() {
        let mut f = Faces::new();
        let i_f = i as f64;
        realm_island(&mut f, 3.0 - i_f, 40.0 + 2.0 * i_f, 4.0 + i_f * 1.75, 3, o);
        same(&format!("island {i}"), &model(&f.pack()), &want["islands"][i]);
    }

    let noise = k::noise_field(12345, 5, 64.0, 64.0, None);
    let v: Vec<f64> = (0..200).map(|k| noise(k as f64 * 0.71, k as f64 * 1.37 - 20.0)).collect();
    same("noise", &json!(f64s(&v)), &want["noise"]);
    let wide = k::noise_field(3, 4, 96.0, 32.0, None);
    let v: Vec<f64> = (0..200).map(|k| wide(k as f64 * 2.1, k as f64 * 0.3)).collect();
    same("wide", &json!(f64s(&v)), &want["wide"]);
    let v: Vec<f64> = (0..64).map(|i| k::bayer((i % 8) as f64, ((i >> 3) - 3) as f64)).collect();
    same("bayer", &json!(f64s(&v)), &want["bayer"]);
    same("paint", &paint_sampler(), &want["paint"]);

    let c = sd_course();
    let kinds: Vec<&str> = c
        .steps
        .iter()
        .map(|s| match s.kind {
            Kind::Drift => "drift",
            Kind::Beat => "beat",
            Kind::Riser => "riser",
            Kind::Crumble => "crumble",
        })
        .collect();
    let steps: Vec<f64> = c
        .steps
        .iter()
        .flat_map(|s| [s.i as f64, s.span as f64, s.x, s.y, s.z, s.w, s.d, s.amp, s.period, s.phase, s.beat])
        .collect();
    let cps: Vec<f64> = c.checkpoints.iter().flat_map(|q| [q.x, q.y, q.z, q.r]).collect();
    same(
        "course",
        &json!({ "kinds": kinds, "steps": f64s(&steps), "checkpoints": f64s(&cps), "end": c.end }),
        &want["course"],
    );
    let gusts: Vec<serde_json::Value> = (0..40)
        .map(|k| {
            let (p, w) = gust_at(k as f64 * 0.37 - 3.0);
            json!([p, w])
        })
        .collect();
    same("gusts", &json!(gusts), &want["gusts"]);
}
