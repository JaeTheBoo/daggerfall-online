//! Eye Of The Beholder, part two, matches the JS (conformance/assets/eotb2.mjs): the worn-armour body's codes,
//! sprites and composed pictures, the shield, the cast's burst, the warmed clips, the quiver and flail on the back,
//! the hand glow, the cart and the body's billboard machine. Without the fixture (`node conformance/run-part.mjs
//! eotb2` not run) each test passes empty.
use dfo_fpview::eotb::body as bd;
use dfo_fpview::eotb::glow as gl;
use dfo_fpview::eotb::holster::{upright_weapon_picture, Picture, Upright};
use dfo_fpview::eotb::holster_flail as fl;
use dfo_fpview::eotb::layered_armor as la;
use dfo_fpview::eotb::layered_shield as ls;
use dfo_fpview::eotb::layered_spell as lp;
use dfo_fpview::eotb::layered_warm as lwm;
use dfo_fpview::eotb::layered_weapon as lw;
use dfo_fpview::eotb::quiver as qv;
use dfo_fpview::eotb::wagon as wg;
use dfo_mw::jsmath::hypot;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture() -> Option<&'static Value> {
    static F: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/eotb2.json");
        let text = std::fs::read_to_string(p).ok()?;
        Some(serde_json::from_str(&text).expect("fixture is JSON"))
    })
    .as_ref()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn of(v: &Value) -> Option<f64> {
    v.as_f64()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn i(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}
fn os(v: &Value) -> Option<&str> {
    v.as_str()
}
fn oi(v: &Value) -> Option<i32> {
    v.as_i64().map(|x| x as i32)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn ov3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}
/// Equal as JS doubles: bit for bit, NaN equal to null.
fn same(a: f64, v: &Value) -> bool {
    if v.is_null() {
        a.is_nan()
    } else {
        a == f(v) || (a == 0.0 && f(v) == 0.0)
    }
}
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in bytes {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn fnv32(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn fnv64(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

// ---- the synthetic pictures, as the part draws them ----

fn blade_picture(w: usize, h: usize, slant: f64, seed: i64) -> Picture {
    let mut c = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let along = y as f64 / h as f64;
            let mid = w as f64 / 2.0 + (along - 0.5) * slant * w as f64;
            let half = if along > 0.75 { 4.0 } else { 1.5 };
            if (x as f64 - mid).abs() <= half {
                let o = (y * w + x) * 4;
                let (xi, yi) = (x as i64, y as i64);
                c[o] = ((xi * 7 + seed) & 255) as u8;
                c[o + 1] = ((yi * 5 + seed * 3) & 255) as u8;
                c[o + 2] = ((xi * yi + seed) & 255) as u8;
                c[o + 3] = 255;
            }
        }
    }
    Picture { width: w, height: h, colors: c }
}

fn shield_color32(w: usize, h: usize, seed: i64) -> Picture {
    let mut c = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let u = (x as f64 + 0.5 - w as f64 / 2.0) / (w as f64 / 2.0);
            let v = (y as f64 + 0.5 - h as f64 / 2.0) / (h as f64 / 2.0);
            if u * u + v * v > 1.0 {
                continue;
            }
            let o = (y * w + x) * 4;
            let boss = u * u + v * v < 0.08;
            let (xi, yi) = (x as i64, y as i64);
            c[o] = if boss { 200 } else { ((90 + xi * 3 + seed) & 255) as u8 };
            c[o + 1] = if boss { 190 } else { ((60 + yi * 2) & 255) as u8 };
            c[o + 2] = ((40 + seed * 5) & 255) as u8;
            c[o + 3] = 255;
        }
    }
    Picture { width: w, height: h, colors: c }
}

fn body_canvas(w: usize, h: usize, seed: i64) -> lw::Canvas {
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (xf, yf, wf, hf) = (x as f64, y as f64, w as f64, h as f64);
            let head = hypot(&[xf - wf / 2.0, yf - hf * 0.15]) < hf * 0.09;
            let trunk = (xf - wf / 2.0).abs() < wf * 0.12 && yf > hf * 0.22 && yf < hf * 0.95;
            if !head && !trunk {
                continue;
            }
            let o = (y * w + x) * 4;
            let (xi, yi) = (x as i64, y as i64);
            data[o] = ((xi * 3 + seed) & 255) as u8;
            data[o + 1] = ((yi * 2 + seed) & 255) as u8;
            data[o + 2] = ((xi + yi) & 255) as u8;
            data[o + 3] = 255;
        }
    }
    lw::Canvas { width: w, height: h, data }
}

fn held_pic(code: &str) -> Picture {
    let c = code.as_bytes();
    let d = code.get(2..3).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    blade_picture(12 + (c[0] % 5) as usize, 36 + (c[1] % 9) as usize, 0.2 + d * 0.05, c[0] as i64 + d as i64)
}
fn shield_pic(code: &str) -> Picture {
    let c = code.as_bytes();
    shield_color32(18 + (c[0] % 4) as usize * 3, 22 + (c[1] % 5) as usize * 2, c[0] as i64)
}

fn layered_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/layered-armor")
}

fn png(path: &std::path::Path) -> Option<lw::Canvas> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut r = png::Decoder::new(file).read_info().expect("png");
    let mut data = vec![0; r.output_buffer_size().expect("size")];
    let info = r.next_frame(&mut data).expect("frame");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    Some(lw::Canvas { width: info.width as usize, height: info.height as usize, data })
}

struct Src {
    cache: RefCell<HashMap<PathBuf, Option<lw::Canvas>>>,
    held: HashMap<(String, String), bool>,
    shield: HashMap<(String, String), bool>,
}
impl Src {
    fn load(&self, p: PathBuf) -> Option<lw::Canvas> {
        self.cache.borrow_mut().entry(p.clone()).or_insert_with(|| png(&p)).clone()
    }
}
impl la::LayeredSource for Src {
    fn strip(&self, key: &str) -> Option<lw::Canvas> {
        self.load(layered_dir().join(format!("{key}.png")))
    }
    fn cloak(&self, key: &str) -> Option<lw::Canvas> {
        self.load(layered_dir().join("cloak").join(format!("{key}.png")))
    }
    fn hood_fix(&self, key: &str) -> Option<lw::Canvas> {
        self.load(layered_dir().join("hoodfix").join(format!("{key}.png")))
    }
    fn weapon(&self, key: &str) -> Option<lw::Canvas> {
        self.load(layered_dir().join(format!("{key}.png")))
    }
    fn held(&self, code: &str, _body: &str) -> Option<lw::Held> {
        lw::held_of(code, &held_pic(code))
    }
    fn shield(&self, code: &str, _body: &str) -> Option<ls::ShieldPicture> {
        ls::shield_picture(&shield_pic(code), code)
    }
    fn held_expected(&self, code: &str, body: &str) -> bool {
        self.held[&(body.to_string(), code.to_string())]
    }
    fn shield_expected(&self, code: &str, body: &str) -> bool {
        self.shield[&(body.to_string(), code.to_string())]
    }
}

#[test]
fn outfit_codes_match() {
    let Some(fx) = fixture() else { return };
    let c = &fx["codes"];
    for p in c["pieces"].as_array().unwrap() {
        let got = la::outfit_pieces(p[0].as_str().unwrap());
        let want = &p[1];
        match got {
            None => assert!(want.is_null(), "{p}"),
            Some(g) => {
                assert_eq!(g.head, want["head"].as_str().unwrap(), "{p}");
                assert_eq!(g.top, want["top"].as_str().unwrap(), "{p}");
                assert_eq!(g.legs, want["legs"].as_str().unwrap(), "{p}");
                assert_eq!(g.cloak, oi(&want["cloak"]), "{p}");
                assert_eq!(g.shield.as_deref(), os(&want["shield"]), "{p}");
                assert_eq!(g.weapon.as_deref(), os(&want["weapon"]), "{p}");
                assert_eq!(g.offhand.as_deref(), os(&want["offhand"]), "{p}");
                assert_eq!(g.spell, oi(&want["spell"]), "{p}");
                assert_eq!(g.stage, oi(&want["stage"]), "{p}");
            }
        }
    }
    for p in c["piece"].as_array().unwrap() {
        assert_eq!(la::piece_code(of(&p[0])), p[1].as_str().unwrap(), "{p}");
    }
    for t in c["tables"].as_array().unwrap() {
        let slots = &t["slots"];
        let piece = |s: i32| -> Option<la::WornPiece> {
            let v = slots.get(s.to_string())?;
            Some(la::WornPiece {
                group: v["group"].as_str(),
                template: v["templateIndex"].as_i64().map_or(-1, |x| x as i32),
                material: of(&v["material"]),
                dye: of(&v["dye"]),
                dye_color: of(&v["dyeColor"]),
            })
        };
        let shield = piece(ls::SHIELD_SLOT).and_then(|p| ls::layered_shield_of(p.group, p.template, p.material));
        assert_eq!(shield.as_deref(), os(&t["shield"]), "{t}");
        assert_eq!(la::cloak_of_slots(piece), oi(&t["cloak"]), "{t}");
        assert_eq!(la::outfit_of_slots(piece, shield.as_deref()), t["out"].as_str().unwrap(), "{t}");
    }
    for g in c["genders"].as_array().unwrap() {
        let choice = g[0].as_i64().map_or(-1, |x| x as i32);
        assert_eq!(la::layered_gender_of(choice, os(&g[1])), os(&g[2]), "{g}");
    }
    for (k, col) in c["colours"].as_array().unwrap().iter().enumerate() {
        let (r, g, bb) = (i(&col[0]) as u8, i(&col[1]) as u8, i(&col[2]) as u8);
        let want: Vec<u8> = col[4].as_array().unwrap().iter().map(|x| i(x) as u8).collect();
        assert_eq!(la::dye_cloth(r, g, bb, i(&col[3])).to_vec(), want, "{col}");
        assert_eq!(la::is_cloth(r, g, bb), b(&c["isCloth"][k]), "{col}");
    }
    for o in c["over"].as_array().unwrap() {
        assert_eq!(la::cloak_over(o[0].as_str().unwrap(), o[1].as_str().unwrap()), b(&o[2]), "{o}");
    }
    for s in c["shieldOf"].as_array().unwrap() {
        assert_eq!(ls::layered_shield_of(os(&s[2]), i(&s[0]), of(&s[1])).as_deref(), os(&s[3]), "{s}");
    }
    for s in c["items"].as_array().unwrap() {
        let want = (!s[1].is_null()).then(|| (i(&s[1]["templateIndex"]), i(&s[1]["material"])));
        assert_eq!(ls::shield_item_of(s[0].as_str().unwrap()), want, "{s}");
    }
    for s in c["cuts"].as_array().unwrap() {
        let want = s[2].as_array().map(|a| a.iter().map(i).collect::<Vec<_>>());
        assert_eq!(ls::shield_cut_of(os(&s[0]), i(&s[1])).map(|a| a.to_vec()), want, "{s}");
    }
}

fn look_of(l: &Value) -> la::LayeredLook<'_> {
    la::LayeredLook {
        gender: os(&l["gender"]),
        outfit: os(&l["outfit"]),
        names_weapon: b(&l["has"]),
        weapon: os(&l["weapon"]),
        offhand: os(&l["offhand"]),
        strike: os(&l["strike"]),
        sheathed: b(&l["sheathed"]),
        armed_table: os(&l["armedTable"]),
        spell_hand: b(&l["spellHand"]),
        cast: oi(&l["cast"]),
    }
}

#[test]
fn layered_sprites_match() {
    let Some(fx) = fixture() else { return };
    let looks = fx["sprites"]["looks"].as_array().unwrap();
    for c in fx["sprites"]["out"].as_array().unwrap() {
        let lk = look_of(&looks[c[0].as_u64().unwrap() as usize]);
        let got = la::layered_sprite(c[1].as_str().unwrap(), i(&c[2]), i(&c[3]), i(&c[4]), &lk, b(&c[5]));
        let w = &c[6];
        match got {
            None => assert!(w.is_null(), "{c}"),
            Some(s) => {
                assert_eq!(s.archive, i(&w["archive"]), "{c}");
                assert_eq!((s.record, s.frame, s.mirror), (i(&w["record"]), i(&w["frame"]), b(&w["mirror"])), "{c}");
                assert_eq!(s.key, w["key"].as_str().unwrap(), "{c}");
                assert_eq!(s.rec, w["rec"].as_str().unwrap(), "{c}");
                assert_eq!(s.pair.map(|p| p.to_string()), os(&w["pair"]).map(str::to_string), "{c}");
            }
        }
    }
}

#[test]
fn layered_pictures_match() {
    let Some(fx) = fixture() else { return };
    let table = |k: &str| -> HashMap<(String, String), bool> {
        fx["expected"][k]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| ((e[0].as_str().unwrap().into(), e[1].as_str().unwrap().into()), b(&e[2])))
            .collect()
    };
    let src = Src { cache: RefCell::new(HashMap::new()), held: table("held"), shield: table("shield") };
    for c in fx["pictures"].as_array().unwrap() {
        let key = c[0].as_str().unwrap();
        let w = &c[1];
        match la::decode_layered(key, &src) {
            Err(e) => assert_eq!(Some(e.as_str()), w["err"].as_str(), "{key}"),
            Ok(img) => {
                assert!(w["err"].is_null(), "{key}: {w}");
                assert_eq!(
                    (img.canvas.width, img.canvas.height),
                    (w["w"].as_u64().unwrap() as usize, w["h"].as_u64().unwrap() as usize),
                    "{key}"
                );
                assert_eq!(fnv(&img.canvas.data), w["data"].as_str().unwrap(), "{key} data");
                assert_eq!(img.held.as_deref().map(fnv), os(&w["held"]).map(str::to_string), "{key} held");
                assert_eq!(img.shield.as_deref().map(fnv), os(&w["shield"]).map(str::to_string), "{key} shield");
                assert_eq!(img.provisional, b(&w["provisional"]), "{key} provisional");
            }
        }
    }
}

#[test]
fn shield_and_spell_match() {
    let Some(fx) = fixture() else { return };
    let s = &fx["shields"];
    let mut pics = Vec::new();
    for p in s["pics"].as_array().unwrap() {
        let code = p[0].as_str().unwrap();
        let img =
            shield_color32(p[1].as_u64().unwrap() as usize, p[2].as_u64().unwrap() as usize, p[3].as_i64().unwrap());
        let sp = ls::shield_picture(&img, code).unwrap();
        let w = &p[4];
        assert_eq!(fnv(&sp.face), w["face"].as_str().unwrap(), "{code} face");
        assert_eq!(fnv(&sp.inside), w["inside"].as_str().unwrap(), "{code} inside");
        assert!(same(sp.gx, &w["gx"]) && same(sp.gy, &w["gy"]), "{code}");
        pics.push(sp);
    }
    for d in s["draws"].as_array().unwrap() {
        let k = d[1].as_u64().unwrap() as usize;
        let view = i(&d[2]);
        let sh: Vec<f64> = d[3].as_array().unwrap().iter().map(f).collect();
        let mut out = body_canvas(120, 100, k as i64 + view as i64);
        let dr = ls::draw_layered_shield(&mut out, &sh, &pics[k], view, f(&d[4]));
        assert_eq!(fnv(&out.data), d[5].as_str().unwrap(), "{d}");
        assert_eq!(fnv(&dr.drawn), d[6].as_str().unwrap(), "{d}");
        assert_eq!(dr.spill.len(), d[7].as_u64().unwrap() as usize, "{d}");
        assert_eq!(fnv64(&dr.spill), d[8].as_str().unwrap(), "{d}");
        let img = ls::Composed { canvas: out, held: Some(vec![1; 120 * 100]), shield: None, provisional: false };
        let p = ls::pad_frame(img, &dr.spill);
        assert_eq!(
            (p.canvas.width, p.canvas.height),
            (d[9].as_u64().unwrap() as usize, d[10].as_u64().unwrap() as usize),
            "{d}"
        );
        assert_eq!(fnv(&p.canvas.data), d[11].as_str().unwrap(), "{d}");
        assert_eq!(fnv(p.shield.as_deref().unwrap_or(&[])), d[12].as_str().unwrap(), "{d}");
        assert_eq!(p.held.as_deref().map(fnv), os(&d[13]).map(str::to_string), "{d}");
    }
    let polys: Vec<lw::Polys> = vec![
        vec![vec![[10.0, 20.0], [50.0, 25.0], [55.0, 70.0], [12.0, 60.0]]],
        vec![vec![[60.0, 10.0], [90.0, 12.0], [80.0, 40.0]], vec![[5.0, 5.0], [8.0, 5.0], [8.0, 9.0]]],
    ];
    for (k, a) in s["arms"].as_array().unwrap().iter().enumerate() {
        let p = &polys[k];
        let mask = ls::outline_mask(&body_canvas(120, 100, k as i64), p);
        let mut out = body_canvas(120, 100, k as i64);
        let m = ls::remove_shield_arm(&mut out, p, None);
        let dimg = body_canvas(120, 100, 9);
        let donor = ls::Donor { img: &dimg, at: [3.0, -2.0], within: (k > 0).then_some(p) };
        let n = ls::fill_from_donor(&mut out, &m, &donor);
        let gimg = body_canvas(120, 100, 4);
        let laid = ls::graft_arm(&mut out, &ls::Graft { img: &gimg, arm: &mask, at: [-5.0, 3.0] });
        assert_eq!(fnv(&mask), a[1].as_str().unwrap(), "{k} mask");
        assert_eq!(fnv(&m), a[2].as_str().unwrap(), "{k} arm");
        assert_eq!(n, a[3].as_u64().unwrap() as usize, "{k} donor");
        assert_eq!(fnv(&laid), a[4].as_str().unwrap(), "{k} laid");
        assert_eq!(fnv(&out.data), a[5].as_str().unwrap(), "{k} out");
    }
    let colors: Vec<u32> = (0..600u32).map(|i| i.wrapping_mul(2654435761)).collect();
    let shm: Vec<u8> = (0..600).map(|i| u8::from(i % 7 == 0)).collect();
    for (k, m) in [false, true].into_iter().enumerate() {
        assert_eq!(fnv32(&ls::without_shield(&colors, Some(&shm), 30, 20, m)), s["without"][k].as_str().unwrap());
    }
    for c in fx["spells"].as_array().unwrap() {
        let (body, rf) = (c[0].as_str().unwrap(), c[1].as_str().unwrap());
        let (el, stage, view) = (i(&c[2]), i(&c[3]), i(&c[4]));
        let fr = lw::weapon_rig_of(body, rf, "l");
        let rec: i32 = rf.split('-').next().unwrap().parse().unwrap();
        let throw = b(&c[6]).then(|| lw::weapon_rig_of(body, &format!("{rec}-2"), "l")).flatten();
        let mut img = body_canvas(140, 110, (el + stage) as i64);
        lp::draw_spell_burst(&mut img, fr, el, stage, view, f(&c[5]), throw);
        assert_eq!(fnv(&img.data), c[7].as_str().unwrap(), "{c}");
    }
}

#[test]
fn warm_quiver_flail_glow_match() {
    let Some(fx) = fixture() else { return };
    for w in fx["warm"].as_array().unwrap() {
        let l = &w["lk"];
        let lk = lwm::WarmLook {
            worn_armour: b(&l["wornArmour"]),
            gender: os(&l["gender"]).map(str::to_string),
            outfit: os(&l["outfit"]).map(str::to_string),
            weapon: os(&l["weapon"]).map(str::to_string),
            offhand: os(&l["offhand"]).map(str::to_string),
            cast: oi(&l["cast"]),
            spell_hand: b(&l["spellHand"]),
        };
        assert_eq!(lwm::warm_sig_of(&lk).as_deref(), os(&w["sig"]), "{w}");
        let fr = lwm::warm_frames_of(&lk, dfo_fpview::eotb::billboard::frame_count, 8);
        assert_eq!(fr.len(), w["n"].as_u64().unwrap() as usize, "{w}");
        for (k, e) in w["frames"].as_array().unwrap().iter().enumerate() {
            let g = &fr[k * 7];
            assert_eq!(g.table, e[0].as_str().unwrap(), "{e}");
            assert_eq!((g.view, g.frame), (i(&e[1]), i(&e[2])), "{e}");
            assert_eq!(g.strike.map(|c| c.to_string()), os(&e[3]).map(str::to_string), "{e}");
        }
    }
    let q = &fx["quiver"];
    let arrow = upright_weapon_picture(&blade_picture(9, 40, 0.1, 3)).unwrap();
    assert_eq!(fnv(&arrow.colors), q["arrow"]["colors"].as_str().unwrap());
    let empty = Upright { width: 0, height: 0, colors: vec![], mirror: vec![], w: 0.0, h: 0.0 };
    let cases = [(Some(&arrow), true), (Some(&arrow), false), (None, true), (Some(&empty), true)];
    for (k, (a, full)) in cases.into_iter().enumerate() {
        let p = qv::quiver_picture(a, full);
        let w = &q["out"][k];
        assert_eq!((p.width, p.height), (w[2].as_u64().unwrap() as usize, w[3].as_u64().unwrap() as usize), "{w}");
        assert_eq!(fnv(&p.colors), w[4].as_str().unwrap(), "{w}");
        assert_eq!(fnv(&p.mirror), w[5].as_str().unwrap(), "{w}");
        assert!(same(p.w, &w[6]) && same(p.h, &w[7]), "{w}");
    }
    for r in q["rides"].as_array().unwrap() {
        assert_eq!(qv::quiver_rides_with(oi(&r[0])), b(&r[1]), "{r}");
    }
    for c in fx["flail"].as_array().unwrap() {
        let img = blade_picture(
            c[0].as_u64().unwrap() as usize,
            c[1].as_u64().unwrap() as usize,
            f(&c[2]),
            c[3].as_i64().unwrap(),
        );
        let p = fl::upright_flail_picture(&img);
        let w = &c[4];
        match p {
            None => assert!(w.is_null(), "{c}"),
            Some(p) => {
                assert_eq!(
                    (p.width, p.height),
                    (w["width"].as_u64().unwrap() as usize, w["height"].as_u64().unwrap() as usize),
                    "{c}"
                );
                assert_eq!(fnv(&p.colors), w["colors"].as_str().unwrap(), "{c}");
                assert_eq!(fnv(&p.mirror), w["mirror"].as_str().unwrap(), "{c}");
                assert!(same(p.w, &w["w"]) && same(p.h, &w["h"]), "{c}");
            }
        }
    }
    let (w, h) = (17usize, 11usize);
    let colors: Vec<u32> = (0..(w * h) as u32).map(|i| i.wrapping_mul(2246822519)).collect();
    let held: Vec<u8> = (0..w * h)
        .map(|i| {
            if i % 5 == 0 {
                1
            } else if i % 7 == 0 {
                2
            } else {
                0
            }
        })
        .collect();
    for e in fx["glow"]["out"].as_array().unwrap() {
        let (idx, col) = gl::held_glow_px(&colors, Some(&held), w, h, b(&e[0]), i(&e[1]) as u8).unwrap();
        assert_eq!(fnv32(&idx), e[2].as_str().unwrap(), "{e}");
        assert_eq!(fnv32(&col), e[3].as_str().unwrap(), "{e}");
    }
    assert!(gl::held_glow_px(&colors, Some(&[0, 0, 0]), w, h, false, 1).is_none());
}

#[test]
fn wagon_matches() {
    let Some(fx) = fixture() else { return };
    let j = &fx["wagon"];
    let mut w = wg::Wagon::default();
    for (k, s) in j["steps"].as_array().unwrap().iter().enumerate() {
        let fr = &s["f"];
        let hit = of(&fr["hit"]);
        let rc = move |_: [f64; 3], _: [f64; 3], _: f64| hit;
        let frame = wg::WagonFrame {
            dt: f(&fr["dt"]),
            show_cart: b(&fr["showCart"]),
            cart: b(&fr["cart"]),
            body_pos: v3(&fr["bodyPos"]),
            body_forward: v3(&fr["bodyForward"]),
            on_exterior_path: b(&fr["onExteriorPath"]),
            raycast: Some(&rc),
        };
        w = wg::update_wagon(&w, &frame);
        let e = &s["w"];
        assert_eq!(w.active, b(&e["active"]), "{k}");
        assert_eq!(w.pos, ov3(&e["pos"]), "{k} pos");
        for (g, key) in [(w.yaw, "yaw"), (w.pitch, "pitch"), (w.roll, "roll"), (w.time, "time")] {
            assert!(same(g, &e[key]), "{k} {key}: {g} vs {}", e[key]);
        }
        assert_eq!(w.offset_last, v3(&e["offsetLast"]), "{k} offsetLast");
    }
    for r in j["rolls"].as_array().unwrap() {
        assert!(same(wg::wobble_roll(f(&r[0]), b(&r[1])), &r[2]), "{r}");
    }
    for l in j["looks"].as_array().unwrap() {
        let (yaw, pitch) = wg::look_at_euler(v3(&l[0]), v3(&l[1]));
        assert!(same(yaw, &l[2]["yaw"]) && same(pitch, &l[2]["pitch"]), "{l}");
    }
}

#[test]
fn body_machine_matches() {
    let Some(fx) = fixture() else { return };
    let j = &fx["body"];
    let st = &j["settings"];
    let get = |k: &str| (k == "Graphics.LayeredGear").then(|| Value::from(3));
    let cfg = bd::read_body_look(Some(&get), None);
    assert_eq!(cfg.worn_armour, b(&st["wornArmour"]));
    assert_eq!(cfg.layered_gender, os(&st["layeredGender"]));
    assert_eq!(
        (cfg.on_foot, cfg.on_horse, cfg.ready_stance),
        (i(&st["onFoot"]), i(&st["onHorse"]), i(&st["readyStance"]))
    );
    assert_eq!(
        (cfg.turn_to_view, cfg.attack_strings, cfg.visibility, cfg.torch_offset),
        (i(&st["turnToView"]), i(&st["attackStrings"]), i(&st["visibility"]), i(&st["torchOffset"]))
    );
    assert!(
        same(cfg.mirror_time, &st["mirrorTime"])
            && same(cfg.scale, &st["scale"])
            && same(cfg.walk_anim_speed_mod, &st["walkAnimSpeedMod"])
    );
    assert_eq!(
        (cfg.graphic, cfg.sync_footsteps, cfg.enabled),
        (b(&st["graphic"]), b(&st["syncFootsteps"]), b(&st["enabled"]))
    );
    for run in j["runs"].as_array().unwrap() {
        let mut m = bd::BodyMachine::new(cfg.clone());
        m.toggle(true, b(&run["fp"]));
        for (k, s) in run["steps"].as_array().unwrap().iter().enumerate() {
            if b(&s["toggled"]) {
                m.toggle(false, false);
                m.toggle(true, true);
            }
            let mo = &s["motion"];
            let motion = bd::Motion {
                forward: f(&mo["forward"]),
                strafe: f(&mo["strafe"]),
                speed: f(&mo["speed"]),
                running: b(&mo["running"]),
                crouching: b(&mo["crouching"]),
                grounded: Some(b(&mo["grounded"])),
                swimming: b(&mo["swimming"]),
                levitating: b(&mo["levitating"]),
                on_exterior_water: b(&mo["onExteriorWater"]),
                height: of(&mo["height"]),
                ..Default::default()
            };
            let cc = &s["concealment"];
            let extra = bd::BodyExtra {
                died: b(&s["died"]),
                transformed: b(&s["transformed"]),
                riding: Some(b(&s["riding"])),
                weapon_ready: b(&s["weaponReady"]),
                spellcasting: b(&s["spellcasting"]),
                using_bow: b(&s["usingBow"]),
                attacking: b(&s["attacking"]),
                swing_n: oi(&s["swingN"]),
                cast_playing: b(&s["castPlaying"]),
                bow_drawback: b(&s["bowDrawback"]),
                swing_held: b(&s["swingHeld"]),
                melee_anim_time: f(&s["animTime"]),
                concealment: (!cc.is_null()).then(|| bd::Concealment {
                    invisible: b(&cc["invisible"]),
                    shade: b(&cc["shade"]),
                    blending: b(&cc["blending"]),
                }),
                ..Default::default()
            };
            let cam = bd::CamIn {
                feet: ov3(&s["feet"]),
                camera_pos: ov3(&s["cameraPos"]),
                yaw: of(&s["yaw"]),
                camera_forward: None,
            };
            m.tick(f(&s["dt"]), bd::body_state(&motion, &extra), &cam);
            let o = &s["out"];
            let at = format!("seed {} step {k}", run["seed"]);
            assert_eq!(m.state_current, o["table"].as_str().unwrap(), "{at} table");
            assert_eq!(m.frame_current, i(&o["frame"]), "{at} frame");
            assert_eq!(m.last_orientation, i(&o["orientation"]), "{at} orientation");
            let shown = m.shown.map(|sh| serde_json::json!({"table": sh.table, "orientation": sh.orientation, "frame": sh.frame, "mirror": sh.mirror, "flip": sh.flip}));
            assert_eq!(shown.unwrap_or(Value::Null), o["shown"], "{at} shown");
            let pending: Vec<Value> = m.pending.iter().map(|p| serde_json::json!({"frame": p.frame, "orientation": p.orientation, "table": p.table, "left": p.left})).collect();
            assert_eq!(Value::from(pending), o["pending"], "{at} pending");
            match (&m.clip, &o["clip"]) {
                (None, w) => assert!(w.is_null(), "{at} clip"),
                (Some(c), w) => {
                    assert_eq!(c.table, w["table"].as_str().unwrap(), "{at} clip");
                    assert_eq!(
                        c.frames,
                        w["frames"].as_array().unwrap().iter().map(i).collect::<Vec<_>>(),
                        "{at} clip frames"
                    );
                    assert_eq!(c.i as i32, i(&w["i"]), "{at} clip i");
                    let kind = if c.kind == bd::ClipKind::Hold { "hold" } else { "forward" };
                    assert_eq!(kind, w["kind"].as_str().unwrap(), "{at}");
                    let phase = match c.phase {
                        bd::Phase::Run => "run",
                        bd::Phase::Draw => "draw",
                        bd::Phase::Hold => "hold",
                        bd::Phase::Release => "release",
                    };
                    assert_eq!(phase, w["phase"].as_str().unwrap(), "{at} phase");
                    assert!(same(c.interval, &w["interval"]), "{at} interval");
                    assert_eq!(c.freeze, b(&w["freeze"]), "{at}");
                }
            }
            assert_eq!(
                (m.mirror_count, m.stroke_count, m.died, m.animating),
                (i(&o["mirrorCount"]), i(&o["strokeCount"]), b(&o["died"]), b(&o["animating"])),
                "{at}"
            );
            assert!(
                same(m.current_angle, &o["currentAngle"]),
                "{at} angle {} vs {}",
                m.current_angle,
                o["currentAngle"]
            );
            assert!(same(m.orientation_timer, &o["orientationTimer"]), "{at} timer");
            assert_eq!(m.orientation_chosen, i(&o["orientationChosen"]), "{at}");
            assert_eq!(m.last_move_direction, ov3(&o["lastMoveDirection"]), "{at} lmd");
            let fs = &o["footstep"];
            assert_eq!((m.vanilla_disabled, m.fell), (b(&fs["owns"]), b(&fs["fell"])), "{at} footstep");
            assert!(same(m.fell_volume, &fs["volumeScale"]), "{at}");
            assert_eq!(
                (m.has_played_footstep, m.footstep_alt),
                (b(&o["hasPlayedFootstep"]), b(&o["footstepAlt"])),
                "{at}"
            );
            let mat = m.material().map(|c| serde_json::json!({"mode": c.mode, "alpha": c.alpha}));
            assert_eq!(mat.unwrap_or(Value::Null), o["material"], "{at} material");
            let l = &o["last"];
            assert_eq!(
                (m.last.stopped, m.last.sheathed, m.last.floating, m.last.grounded),
                (b(&l["stopped"]), b(&l["sheathed"]), b(&l["floating"]), b(&l["grounded"])),
                "{at}"
            );
            assert!(same(m.last.move_speed, &l["moveSpeed"]) && same(m.last.height, &l["height"]), "{at}");
        }
    }
}

/// releaseOutfits' rule is a closure inside createEotbBody, out of the part's reach: held to its JS by hand.
#[test]
fn outfit_stands_by_hand() {
    let lk = bd::OutfitHands { outfit: Some("p6cl~2^k7"), weapon: Some("ls7"), offhand: Some("dg2") };
    let st = |code: &str| bd::outfit_stands(1700, code, 1700, &lk);
    assert!(st("p6cl~2^k7"));
    assert!(st("p6cl^k7@0"));
    assert!(st("p6cl~2@ls7"));
    assert!(st("p6cl^k7@ls7!12"));
    assert!(st("p6cl~2^k7@dg2+ls7"));
    assert!(!st("p6cl~2^k7@ss1"));
    assert!(!st("p6cl~2^k7@ls7+ss1"));
    assert!(!st("lll@ls7"));
    assert!(!bd::outfit_stands(1701, "p6cl~2^k7", 1700, &lk));
}
