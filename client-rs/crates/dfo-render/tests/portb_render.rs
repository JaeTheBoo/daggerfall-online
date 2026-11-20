//! The render helper's ports against the JS: `node conformance/portb-render.fixture.mjs` writes
//! conformance/fixtures/portb-render/*.json. Each test skips when its fixture is missing.
use dfo_render::character_sprite::*;
use dfo_render::graht_oak_art::*;
use dfo_render::vfx_gpu::*;
use serde_json::Value;

fn fixture(part: &str) -> Option<Value> {
    let p = format!("{}/../../conformance/fixtures/portb-render/{part}.json", env!("CARGO_MANIFEST_DIR"));
    match std::fs::read_to_string(&p) {
        Ok(t) => Some(serde_json::from_str(&t).expect("fixture is JSON")),
        Err(_) => {
            eprintln!("skipped: no {part} fixture (node conformance/portb-render.fixture.mjs)");
            None
        }
    }
}

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u32 = 0x811c9dc5;
    for b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    h as u64
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}
fn opt3(v: &Value) -> Option<[f64; 3]> {
    v.is_array().then(|| v3(v))
}
fn m4(v: &[f64]) -> M4 {
    std::array::from_fn(|i| v[i] as f32)
}

/// src/world/mat4.js perspective with the handedness law's mirror, as the fixture builds its lens.
fn lens() -> M4 {
    let f = 1.0 / (std::f64::consts::PI / 3.0 / 2.0).tan();
    let (near, far) = (0.1, 2000.0);
    let mut o = [0f64; 16];
    o[0] = -(f / (16.0 / 9.0));
    o[5] = f;
    o[10] = (far + near) / (near - far);
    o[11] = -1.0;
    o[14] = (2.0 * far * near) / (near - far);
    m4(&o)
}

/// JSON equality with numbers by value (4 and 4.0 are one number).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn depth_json(d: &Option<PictureDepth>) -> Value {
    match d {
        None => Value::Null,
        Some(PictureDepth::Window) => serde_json::json!({ "window": true }),
        Some(PictureDepth::Ray { dir, near, range, base }) => {
            serde_json::json!({ "dir": dir, "near": near, "range": range, "base": base })
        }
    }
}

#[test]
fn sprite_pictures_match_the_js() {
    let Some(fx) = fixture("sprite") else { return };
    assert_eq!(PICTURE_NEAR, num(&fx["near"]));
    let proj = lens();
    let room = |n: f64| n.clamp(8.0, 64.0);
    let none = |_: f64| 0.0;
    for (ci, c) in fx["cases"].as_array().unwrap().iter().enumerate() {
        let eye = v3(&c["eye"]);
        let b = &c["box"];
        let bfx = b.get("fx").map(|f| BodyFx {
            elite: f.get("elite").map_or(0.0, num),
            glint_alpha: f.get("glint").map_or(0.0, |g| num(&g[3])),
            dissolve: f.get("dissolve").map_or(0.0, |g| num(&g[0])),
        });
        let sb = SpriteBox {
            center: v3(&b["center"]),
            half_w: num(&b["halfW"]),
            half_h: num(&b["halfH"]),
            anchor: b.get("anchor").and_then(opt3),
            up: b.get("up").and_then(opt3),
            fx: bfx,
        };
        let opt = c["opt"].as_u64().unwrap();
        let env = SpriteEnv {
            canvas_height: 720.0,
            retro_span: (opt == 1).then_some([200.0, 720.0]),
            room: if opt == 2 { Some(&room) } else { None },
            edge: None,
            world_image: None,
            billboard_look: c["billboard"].as_bool().unwrap(),
            sharp: false,
            glow_pad: &none,
        };
        let view = look_at(eye, sb.center, [0.0, 1.0, 0.0]);
        let got = if c["which"] == "rig" {
            Some(rig_sprite_box(&env, &sb, &proj, &view, eye, 9.0))
        } else {
            body_picture(&env, &sb, &proj, &view, eye)
        };
        let want = &c["got"];
        let Some(p) = got else {
            assert!(want.get("proj").is_none(), "case {ci}: JS drew a picture");
            assert_eq!(num(&want["ret"]["pw"]), 0.0, "case {ci}");
            continue;
        };
        assert!(want.get("proj").is_some(), "case {ci}: JS drew nothing");
        let f32s = |v: &Value| v.as_array().unwrap().iter().map(|x| num(x) as f32).collect::<Vec<_>>();
        assert_eq!(p.proj.to_vec(), f32s(&want["proj"]), "case {ci} proj");
        assert_eq!(p.view.to_vec(), f32s(&want["view"]), "case {ci} view");
        assert_eq!((p.pw, p.ph), (num(&want["pw"]), num(&want["ph"])), "case {ci} size");
        let q = &want["quad"];
        assert_eq!(p.quad.at, v3(&q["at"]), "case {ci} at");
        assert_eq!((p.quad.half_w, p.quad.half_h), (num(&q["halfW"]), num(&q["halfH"])), "case {ci} half");
        assert_eq!(p.quad.right, v3(&q["right"]), "case {ci} right");
        assert_eq!(p.quad.up, v3(&q["up"]), "case {ci} up");
        assert!(same(&depth_json(&p.quad.depth), &q["depth"]), "case {ci} depth {:?} {}", p.quad.depth, q["depth"]);
    }
    for u in fx["ups"].as_array().unwrap() {
        assert_eq!(picture_up(v3(&u[0])), v3(&u[1]));
    }
    for d in fx["depths"].as_array().unwrap() {
        let r = num(&d[3]);
        let got = picture_depth(v3(&d[0]), v3(&d[1]), v3(&d[2]), r, PICTURE_NEAR, 2.0 * r);
        assert!(same(&depth_json(&got), &d[4]), "{got:?} {}", d[4]);
    }
}

#[test]
fn graht_pictures_match_the_js() {
    let Some(fx) = fixture("graht") else { return };
    for (k, pic) in [("bark", bark_picture()), ("leaves", leaves_picture()), ("cards", cards_picture())] {
        let w = &fx["pics"][k];
        assert_eq!((pic.width as f64, pic.height as f64), (num(&w["w"]), num(&w["h"])), "{k}");
        assert_eq!(fnv(pic.data.iter().copied()), w["hash"].as_u64().unwrap(), "{k} picture");
        for (lv, m) in mip_chain(&pic).iter().zip(w["mips"].as_array().unwrap()) {
            assert_eq!((lv.width as f64, lv.height as f64), (num(&m[0]), num(&m[1])), "{k} mip");
            assert_eq!(fnv(lv.data.iter().copied()), m[2].as_u64().unwrap(), "{k} mip {}", lv.width);
        }
    }
    for n in fx["noise"].as_array().unwrap() {
        assert_eq!(vnoise(num(&n[0]), num(&n[1]), 8.0, 16.0, 64.0, 128.0, 11), num(&n[2]), "{n}");
    }
}

#[test]
fn vfx_fade_matches_the_js() {
    let Some(fx) = fixture("vfx") else { return };
    let packed: Vec<f32> = fx["packed"].as_array().unwrap().iter().map(|v| num(v) as f32).collect();
    let count = fx["count"].as_u64().unwrap() as usize;
    for c in fx["cases"].as_array().unwrap() {
        let mut out = vec![0f32; packed.len()];
        vfx_fade(&packed, count, num(&c[0]), num(&c[1]) as i32, &mut out);
        assert_eq!(fnv(out.iter().flat_map(|x| x.to_le_bytes())), c[2].as_u64().unwrap(), "{}", c[0]);
    }
}
