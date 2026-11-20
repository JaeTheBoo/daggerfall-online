//! A mount look painted on the horse matches the JS (conformance/assets/mountpaint.mjs): the drawn horse's anatomy
//! and facing in every view, and every look's bytes and alphas over every pixel. Without the fixture the test passes
//! empty.
use dfo_mobiles::mount_paint::{mount_anatomy, mount_facing, paint_mount_hide, paint_mount_point, MountPixel};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/mountpaint.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn nums<T: TryFrom<u64>>(v: &Value) -> Vec<T> {
    v.as_array().unwrap().iter().map(|b| T::try_from(b.as_u64().unwrap()).ok().unwrap()).collect()
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn paints_match() {
    let Some(fx) = fixture() else { return };
    let (w, h) = (fx["w"].as_u64().unwrap() as usize, fx["h"].as_u64().unwrap() as usize);
    for (c, cs) in fx["cases"].as_array().unwrap().iter().enumerate() {
        let src: Vec<u8> = nums(&cs["src"]);
        let (hide_at, points): (Vec<usize>, Vec<usize>) = (nums(&cs["hideAt"]), nums(&cs["points"]));
        let (top, dir) = (f(&cs["top"]), cs["dir"].as_i64().unwrap());
        let (hide_w, hide_h) = (f(&cs["hideW"]), f(&cs["hideH"]));
        let down = |i: usize| ((i / w) as f64 - top) * dir as f64;
        let an = mount_anatomy(&src, w, h, &hide_at, &points, down, hide_w, hide_h, dir);
        let a = &cs["anatomy"];
        assert_eq!(an.edge, nums::<u8>(&a["edge"]), "case {c} edge");
        assert_eq!(an.leg, nums::<u8>(&a["leg"]), "case {c} leg");
        assert_eq!(an.hem, nums::<u8>(&a["hem"]), "case {c} hem");
        assert_eq!(an.far, nums::<u8>(&a["far"]), "case {c} far");
        assert_eq!((an.lo, an.hi), (f(&a["lo"]), f(&a["hi"])), "case {c} light");
        let views = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];
        let mut face = 0;
        for (v, want) in views.iter().zip(cs["facings"].as_array().unwrap()) {
            let (fc, heart) = mount_facing(&an, w, &hide_at, &points, down, hide_w, hide_h, *v);
            assert_eq!(fc as i64, want["face"].as_i64().unwrap(), "case {c} view {v:?} face");
            for k in 0..3 {
                let x = f(&want["heart"][k]);
                assert!(heart[k] == x || (heart[k].is_nan() && x.is_nan()), "case {c} view {v:?} heart");
            }
            if *v == Some(2) {
                face = fc;
            }
        }
        let pixels = cs["pixels"].as_array().unwrap();
        for paint in cs["paints"].as_array().unwrap() {
            let look = paint["look"].as_str().unwrap();
            let mut out = src.clone();
            let mut alphas = String::new();
            for px in pixels {
                let i = px[1].as_u64().unwrap() as usize;
                let p = MountPixel {
                    t: f(&px[2]),
                    up: f(&px[3]),
                    ur: f(&px[4]),
                    edge: f64::from(an.edge[i]),
                    leg: an.leg[i] != 0,
                    hem: an.hem[i] != 0,
                    far: f64::from(an.far[i]),
                    heart: f(&px[5]),
                    px: (i % w) as f64,
                    py: (i / w) as f64,
                    seed: f(&paint["seed"]),
                    legs: paint["legs"].as_bool().unwrap(),
                    flat: paint["flat"].as_bool().unwrap(),
                    face,
                };
                let paint_one = if px[0] == 0 { paint_mount_hide } else { paint_mount_point };
                alphas.push(if paint_one(&mut out, i * 4, look, &p) != 0 { '1' } else { '0' });
            }
            let at = format!("case {c} {look} flat {} seed {}", paint["flat"], paint["seed"]);
            assert_eq!(alphas, paint["alphas"].as_str().unwrap(), "{at} alphas");
            assert_eq!(out, nums::<u8>(&paint["out"]), "{at} bytes");
        }
    }
}
