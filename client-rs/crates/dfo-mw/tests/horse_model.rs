//! src/world/horseModel.js against the JS: `node conformance/portb-render.fixture.mjs` writes
//! conformance/fixtures/portb-render/horse.json off the repo's own bake (src/assets/horse/courser.json).
use dfo_mw::horse_model::*;
use serde_json::Value;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load() -> Option<(Value, HorseBake)> {
    let Ok(text) = std::fs::read_to_string(root().join("conformance/fixtures/portb-render/horse.json")) else {
        eprintln!("skipped: no fixture (node conformance/portb-render.fixture.mjs)");
        return None;
    };
    let bytes = std::fs::read(root().join("..").join(HORSE_MODEL_PATH)).expect("the bake is in the repo");
    Some((serde_json::from_str(&text).unwrap(), HorseBake::from_json(&bytes).unwrap()))
}

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u32 = 0x811c9dc5;
    for b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    h as u64
}
fn fnv32(v: &[f32]) -> u64 {
    fnv(v.iter().flat_map(|x| x.to_le_bytes()))
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn gait(v: &Value) -> Gait {
    Gait::from_name(v.as_str().unwrap()).unwrap()
}

#[test]
fn gaits_and_rates_match_the_js() {
    let Some((fx, bake)) = load() else { return };
    for c in fx["gaitFor"].as_array().unwrap() {
        let got = gait_for(num(&c[0]), gait(&c[1]), c[2].as_bool().unwrap());
        assert_eq!(got, gait(&c[3]), "{c}");
    }
    for c in fx["rates"].as_array().unwrap() {
        assert_eq!(gait_rate(&bake, gait(&c[0]), num(&c[1])), num(&c[2]), "{c}");
    }
}

#[test]
fn a_ride_steps_and_poses_as_the_js() {
    let Some((fx, bake)) = load() else { return };
    let shape = horse_palette_shape(&bake);
    assert_eq!(shape.width as f64, num(&fx["shape"]["width"]));
    assert_eq!(shape.height as f64, num(&fx["shape"]["height"]));
    let mut pal = vec![0f32; shape.width * shape.height * 4];
    let mut scratch = horse_pose_scratch(&bake);
    let mut g = HorseGait::default();
    for (i, s) in fx["steps"].as_array().unwrap().iter().enumerate() {
        let seed = if i == 19 { 7.0 } else { 0.0 };
        step_horse_gait(&mut g, &bake, num(&s["speed"]), num(&s["dt"]), seed, i < 24);
        write_horse_palette(&bake, &g, &mut pal, &mut scratch);
        assert_eq!(g.gait, gait(&s["gait"]), "step {i}");
        assert_eq!(g.from, s["from"].as_str().map(|n| Gait::from_name(n).unwrap()), "step {i}");
        assert_eq!(g.fade, num(&s["fade"]), "step {i}");
        for k in HORSE_GAITS {
            assert_eq!(g.clock[k as usize], num(&s["clock"][k.name()]), "step {i} clock {}", k.name());
            assert_eq!(gait_share(&g, k), num(&s["share"][k as usize]), "step {i}");
        }
        let sample: Vec<f32> = s["sample"].as_array().unwrap().iter().map(|v| num(v) as f32).collect();
        assert_eq!(&pal[12..36], &sample[..], "step {i}");
        assert_eq!(fnv32(&pal), s["pal"].as_u64().unwrap(), "step {i} palette");
    }
}

#[test]
fn clips_sample_as_the_js() {
    let Some((fx, bake)) = load() else { return };
    let nb = bake.bones.len();
    for c in fx["locals"].as_array().unwrap() {
        let (mut t, mut q) = (vec![0f32; nb * 3], vec![0f32; nb * 4]);
        gait_locals(&bake, gait(&c[0]), num(&c[1]), &mut t, &mut q);
        assert_eq!(fnv32(&t), c[2].as_u64().unwrap(), "{} t", c[0]);
        assert_eq!(fnv32(&q), c[3].as_u64().unwrap(), "{} q", c[0]);
    }
}

#[test]
fn stream_hide_texels_and_mips_match_the_js() {
    let Some((fx, bake)) = load() else { return };
    let st = horse_skin_stream(&bake);
    let s = &fx["stream"];
    assert_eq!(st.floats as f64, num(&s["floats"]));
    assert_eq!(st.stream.len() as f64, num(&s["len"]));
    let head: Vec<f32> = s["head"].as_array().unwrap().iter().map(|v| num(v) as f32).collect();
    assert_eq!(&st.stream[..head.len()], &head[..]);
    assert_eq!(fnv32(&st.stream), s["hash"].as_u64().unwrap());
    for (r, w) in st.ranges.iter().zip(s["ranges"].as_array().unwrap()) {
        assert_eq!((r.part.as_str(), r.alpha), (w["part"].as_str().unwrap(), w["alpha"].as_bool().unwrap()));
        assert_eq!((r.first as f64, r.count as f64), (num(&w["first"]), num(&w["count"])));
    }
    let hide = horse_hide(&bake);
    let h = &fx["hide"];
    assert_eq!(
        [hide.length, hide.front, hide.top, hide.crown, hide.height],
        ["length", "front", "top", "crown", "height"].map(|k| num(&h[k]))
    );
    let map = horse_texel_map(&bake, 96, 64);
    let m = &fx["texelMap"];
    assert_eq!(map.hide.iter().map(|&v| v as f64).sum::<f64>(), num(&m["count"]));
    assert_eq!(fnv(map.hide.iter().copied()), m["hide"].as_u64().unwrap());
    assert_eq!(fnv32(&map.up), m["up"].as_u64().unwrap());
    assert_eq!(fnv32(&map.planes), m["planes"].as_u64().unwrap());
    let mut pic = vec![0u8; 13 * 7 * 4];
    for (i, p) in pic.iter_mut().enumerate() {
        *p = ((i * 37 + (i >> 3) * 11) & 255) as u8;
    }
    for i in (3..pic.len()).step_by(16) {
        pic[i] = 0;
    }
    for (lv, w) in rgba_mips(13, 7, &pic).iter().zip(fx["mips"].as_array().unwrap()) {
        assert_eq!((lv.width as f64, lv.height as f64), (num(&w[0]), num(&w[1])));
        assert_eq!(fnv(lv.rgba.iter().copied()), w[2].as_u64().unwrap());
    }
}
