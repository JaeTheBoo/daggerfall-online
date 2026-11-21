//! dfo-hosts against the JS: conformance/assets/hosts.mjs writes fixtures/assets/hosts.json from src/world,
//! src/systems and src/scenes (`node conformance/run-all.mjs`; the part runs with the ARENA2 parts, though it reads no
//! game data). Skips when the fixture is missing.

use dfo_hosts::banners::*;
use dfo_hosts::clock::*;
use dfo_hosts::marks::*;
use dfo_hosts::weather::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/hosts.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-all.mjs)");
            None
        }
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[track_caller]
fn close(a: f64, b: f64, what: &str) {
    // f32 arrays in the JS (sunDirection, exteriorAmbient) carry f32 rounding; Math.hypot may differ by an ulp.
    let tol = 1e-6 * (1.0 + b.abs());
    assert!((a - b).abs() <= tol, "{what}: rust {a} js {b}");
}

#[track_caller]
fn close3(a: [f64; 3], b: [f64; 3], what: &str) {
    for i in 0..3 {
        close(a[i], b[i], what);
    }
}

#[test]
fn the_clock_lights_the_street_as_the_js_does() {
    let Some(fx) = fixture() else { return };
    for m in fx["minutes"].as_array().unwrap() {
        let minute = f(&m["m"]);
        let w = format!("minute {minute}");
        assert_eq!(day_fraction(minute), f(&m["dayFraction"]), "{w} day fraction");
        assert_eq!(daylight_scale(minute), f(&m["daylight"]), "{w} daylight");
        close3(sun_direction(minute), v3(&m["sunDir"]), &w);
        close3(exterior_ambient(minute, 1.0, 1.0), v3(&m["ambient"]), &w);
        close3(exterior_ambient(minute, 0.6, 0.45), v3(&m["ambientDim"]), &w);
        assert_eq!(sun_scale(minute), f(&m["sunScale"]), "{w}");
        assert_eq!(indirect_light_scale(minute), f(&m["indirect"]), "{w}");
        assert_eq!(is_night(minute), m["night"].as_bool().unwrap(), "{w}");
        assert_eq!(is_city_lights_on(minute), m["cityLights"].as_bool().unwrap(), "{w}");
        let style = if m["window"] == "night" { WindowStyle::Night } else { WindowStyle::Day };
        assert_eq!(window_style_for_time(minute), style, "{w}");
        assert_eq!(sky_frame_for_time(minute), m["skyFrame"].as_i64(), "{w}");
        let (amb, sun) = view_out_light(minute, 0.8, 0.65, 0.9);
        close3(amb, v3(&m["viewOut"]["ambient"]), &w);
        assert_eq!(sun, f(&m["viewOut"]["sun"]), "{w}");
        // dfo-render's own frame pick agrees on whole minutes, in normal weather.
        if minute.fract() == 0.0 {
            let r = dfo_render::sky::sky_frame_for_time(minute as i32, 0);
            assert_eq!(r.map(i64::from), sky_frame_for_time(minute), "{w} dfo-render");
        }
    }
}

fn fog_json(fog: FogSetting, v: &Value) {
    match fog.mode {
        FogMode::Linear { start, end } => {
            assert_eq!(v["mode"], "linear");
            assert_eq!((start, end), (f(&v["start"]), f(&v["end"])));
        }
        FogMode::Exp { density } => {
            assert_eq!(v["mode"], "exp");
            assert_eq!(density, f(&v["density"]));
        }
    }
    assert_eq!(fog.exclude_sky, v["excludeSky"].as_bool().unwrap());
}

#[test]
fn every_weather_word_looks_as_the_js_shows_it() {
    let Some(fx) = fixture() else { return };
    let words = fx["weather"].as_array().unwrap();
    assert_eq!(words.len(), Weather::ALL.len());
    let clear = [0.3, 0.55, 0.8];
    for w in words {
        let word = Weather::from_word(w["w"].as_str().unwrap()).unwrap();
        let fog = fog_for_weather(word);
        fog_json(fog, &w["fog"]);
        assert_eq!(weather_sunlight_scale(word, false), f(&w["sun"]), "{word:?}");
        assert_eq!(weather_sunlight_scale(word, true), f(&w["sunWinter"]), "{word:?} winter");
        let fl = weather_flags(word);
        let j = &w["flags"];
        assert_eq!(
            (fl.raining, fl.storming, fl.snowing, fl.overcast),
            (j["raining"] == true, j["storming"] == true, j["snowing"] == true, j["overcast"] == true),
            "{word:?}"
        );
        let fall = fall_for_weather(word).map(|x| match x {
            Fall::Rain => "rain",
            Fall::Storm => "storm",
            Fall::Snow => "snow",
            Fall::Sand => "sand",
            Fall::Ash => "ash",
        });
        assert_eq!(fall, w["precip"].as_str(), "{word:?}");
        let word_of = |a: Ambience| match a {
            Ambience::Rain => "rain",
            Ambience::Storm => "storm",
            Ambience::ClearNight => "clearNight",
            Ambience::SunnyDay => "sunnyDay",
        };
        assert_eq!(word_of(ambience_for_exterior(word, false)), w["presetDay"]);
        assert_eq!(word_of(ambience_for_exterior(word, true)), w["presetNight"]);
        for (i, d) in [0.0, 100.0, 800.0, 3000.0].into_iter().enumerate() {
            close(fog_factor(fog, d), f(&w["fogAt"][i]), &format!("{word:?} fog at {d}"));
        }
        assert_eq!(outdoor_fog_color(fog, clear), v3(&w["fogColor"]), "{word:?} fog colour");
    }
    for e in fx["fogEase"].as_array().unwrap() {
        let fog = FogSetting { mode: FogMode::Exp { density: f(&e["density"]) }, exclude_sky: true };
        assert_eq!(outdoor_fog_color(fog, clear), v3(&e["color"]), "ease {}", e["density"]);
    }
    for s in fx["fogScaled"].as_array().unwrap() {
        let td = f(&s["td"]);
        fog_json(scale_fog_for_distance(FOG_SUNNY, td), &s["sunny"]);
        fog_json(scale_fog_for_distance(FOG_RAINY, td), &s["rainy"]);
    }
    for w in fx["windows"].as_array().unwrap() {
        let s = match w["style"].as_str().unwrap() {
            "day" => WindowStyle::Day,
            "night" => WindowStyle::Night,
            "fog" => WindowStyle::Fog,
            "custom" => WindowStyle::Custom,
            _ => WindowStyle::Disabled,
        };
        // Float32Array in the JS.
        close3(s.emission(), v3(&w["rgb"]), &format!("{s:?}"));
    }
}

#[test]
fn bodies_splashes_candles_and_torches_as_the_js_places_them() {
    let Some(fx) = fixture() else { return };
    for c in fx["corpses"].as_array().unwrap() {
        let id = c["id"].as_u64().unwrap() as u16;
        let js = c["male"].as_object().map(|o| (o["archive"].as_u64().unwrap(), o["record"].as_u64().unwrap()));
        let rs = corpse_texture(id).map(|t| (t.archive as u64, t.record as u64));
        assert_eq!(rs, js, "corpse of mobile {id}");
        assert_eq!(c["male"], c["female"], "no female corpse of its own, mobile {id}");
    }
    let b = &fx["blood"];
    assert_eq!(
        (BLOOD_ARCHIVE as f64, BLOOD_FPS, IMPACT_RECORD as f64, SPARKLES_RECORD as f64, FORWARD_NUDGE),
        (f(&b["archive"]), f(&b["fps"]), f(&b["impact"]), f(&b["sparkles"]), f(&b["nudge"]))
    );
    for c in b["centre"].as_array().unwrap() {
        assert_eq!(blood_centre(v3(&c["feet"]), f(&c["h"])), v3(&c["at"]));
    }
    let k = &fx["candle"];
    let jc = &k["CANDLE"];
    assert_eq!(
        (CANDLE_ARCHIVE as f64, CANDLE_RECORD as f64, CANDLE_DISTANCE, CANDLE_HEIGHT_FRACTION, CANDLE_RANGE),
        (f(&jc["archive"]), f(&jc["record"]), f(&jc["distance"]), f(&jc["heightFraction"]), f(&jc["range"]))
    );
    assert_eq!((CANDLE_JITTER_RADIUS, CANDLE_MOVE_SPEED), (f(&jc["jitterRadius"]), f(&jc["moveSpeed"])));
    for c in k["bases"].as_array().unwrap() {
        let fwd = (!c["fwd"].is_null()).then(|| v3(&c["fwd"]));
        assert_eq!(candle_base(v3(&c["feet"]), f(&c["h"]), fwd), v3(&c["at"]));
    }
    let mut r = rolls(7);
    for s in k["spheres"].as_array().unwrap() {
        assert_eq!(inside_unit_sphere(&mut r), v3(s));
    }
    let mut r = rolls(11);
    let mut w = CandleWobble::default();
    for (dt, o) in [0.016, 0.05, 0.1, 0.033, 0.2, 0.016, 0.07, 0.12].into_iter().zip(k["wobble"].as_array().unwrap()) {
        w.tick(dt, &mut r);
        assert_eq!(w.offset(), v3(o), "wobble after {dt}");
    }
    let p = &fx["piles"];
    assert_eq!(RANDOM_TREASURE_ARCHIVE as f64, f(&p["archive"]));
    let icons: Vec<u16> = p["icons"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u16).collect();
    assert_eq!(RANDOM_TREASURE_ICONS.to_vec(), icons);
    let m = &p["mine"];
    assert_eq!(
        WILD_MINE_MARK.colour.map(f64::from).map(|c| (c * 1e6).round()),
        v3(&m["colour"]).map(|c| (c * 1e6).round())
    );
    assert_eq!(
        (WILD_MINE_MARK.height, WILD_MINE_MARK.pulse, WILD_MINE_MARK.reach),
        (Some(f(&m["h"]) as f32), m["pulse"] == true, Some(f(&m["reach"])))
    );
    let t = &fx["torches"];
    assert_eq!(
        (PUFF.0 as f64, PUFF.1 as f64, PUFF.2),
        (f(&t["puff"]["archive"]), f(&t["puff"]["record"]), f(&t["puff"]["fps"]))
    );
    assert_eq!(LIGHT_ABOVE_BILLBOARD, f(&t["lightAbove"]));
    assert_eq!(DOUSED_OFFSET as f64, f(&t["dropped"]["DousedOffset"]));
    for (key, rec, want) in [
        ("torch", "Torch", DroppedLight::Torch),
        ("candle", "Candle", DroppedLight::Candle),
        ("holyCandle", "HolyCandle", DroppedLight::HolyCandle),
    ] {
        let tpl = t["templates"][key].as_u64().unwrap() as u32;
        assert_eq!(DroppedLight::of_template(tpl), Some(want));
        assert_eq!(want.record(false) as f64, f(&t["dropped"][rec]));
    }
}

/// hosts.mjs `rolls`: a 32-bit LCG, each roll a double in [0, 1).
fn rolls(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}

fn rarity(w: &str) -> Rarity {
    [Rarity::Common, Rarity::Magic, Rarity::Rare, Rarity::Legendary, Rarity::Aetheric, Rarity::Artifact, Rarity::Gilded]
        .into_iter()
        .find(|r| r.word() == w)
        .unwrap()
}

#[test]
fn the_loot_lines_pick_as_the_js_picks() {
    let Some(fx) = fixture() else { return };
    let l = &fx["loot"];
    assert_eq!(loot_crown([1.0, 2.0, 3.0], Some(1.4)), v3(&l["crown"][0]));
    assert_eq!(loot_crown([1.0, 2.0, 3.0], None), v3(&l["crown"][1]));
    // hosts.mjs's finds, the best tier as bestRarity answers it (an "artifact" word without the flag is common).
    let mark = |c: [f32; 3], h, pulse, reach| Some(FindMark { colour: c, height: Some(h), pulse, reach });
    let find = |root, best: Option<&str>| Find { root, holds: best.is_some(), best: best.map(rarity), mark: None };
    let mut finds = vec![
        find([3.0, 0.0, 4.0], Some("legendary")),
        find([30.0, 0.0, 30.0], Some("rare")),
        find([1.0, 0.0, 1.0], Some("magic")),
        find([0.0, 0.0, 39.0], Some("gilded")),
        find([0.0, 0.0, 41.0], Some("gilded")),
        find([2.0, 0.0, 2.0], None),
        Find {
            root: [5.0, 0.0, 0.0],
            holds: true,
            best: Some(Rarity::Common),
            mark: mark([1.0, 0.2, 0.2], 9.0, true, Some(60.0)),
        },
        Find {
            root: [55.0, 0.0, 0.0],
            holds: true,
            best: Some(Rarity::Common),
            mark: mark([0.2, 1.0, 0.2], 4.0, false, None),
        },
    ];
    finds.extend((0..9).map(|i| find([10.0 + i as f64, 0.0, -3.0], Some("aetheric"))));
    let eye = [0.0, 1.6, 0.0];
    for (got, want) in [
        (pick_loot_lines(&finds, eye, true, LOOT_LINES_MAX, LOOT_LINES_REACH), &l["picked"]),
        (pick_loot_lines(&finds, eye, true, 3, 12.0), &l["pickedTight"]),
    ] {
        let want = want.as_array().unwrap();
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.root, v3(&w["root"]));
            assert_eq!(g.tier.word(), w["tier"]);
            match g.mark {
                Some(m) => {
                    let c = m.colour.map(f64::from);
                    close3(c, v3(&w["colour"]), "mark colour");
                    assert_eq!((m.height, m.pulse), (Some(f(&w["h"]) as f32), w["pulse"] == true));
                }
                None => assert!(w["colour"].is_null()),
            }
        }
    }
    for (w, hex) in [("common", "#e9e4d9"), ("rare", "#e4c34f"), ("gilded", "#ff3b4a")] {
        let c = rarity(w).colour();
        let want: [f32; 3] =
            std::array::from_fn(|i| u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap() as f32 / 255.0);
        assert_eq!(c, want, "{w}");
    }
    let off = pick_loot_lines(&finds, eye, false, 8, 40.0);
    assert!(off.len() == 1 && off[0].mark.is_some(), "rarity off: the one mark in reach alone");
}

const IDENT: Mat4 = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
const BOX: [f64; 6] = [0.0, 0.0, 0.0, 10.0, 6.0, 8.0];
const WALL_P: [f64; 12] = [0., 0., 0., 10., 0., 0., 10., 6., 0., 0., 6., 0.];
const HALF_P: [f64; 12] = [0., 0., 0., 5., 0., 0., 5., 6., 0., 0., 6., 0.];
const QUAD: [u32; 6] = [0, 1, 2, 0, 2, 3];

fn door<'a>(a: [f64; 3], b: [f64; 3]) -> DoorFrame<'a> {
    DoorFrame { box_: BOX, door: (a, b), normal: None, parts: vec![] }
}

#[track_caller]
fn anchors_eq(got: &[Anchor], want: &Value) {
    let want = want.as_array().map(Vec::as_slice).unwrap_or(&[]);
    assert_eq!(got.len(), want.len(), "anchor count");
    for (g, w) in got.iter().zip(want) {
        close3(g.top, v3(&w["top"]), "top");
        assert_eq!((g.right, g.out), (v3(&w["right"]), v3(&w["out"])));
    }
}

#[test]
fn banners_hang_where_the_js_hangs_them() {
    let Some(fx) = fixture() else { return };
    let h = &fx["hall"];
    let s = [4.4, 0.0, 0.0];
    let e = [5.6, 0.0, 0.0];
    anchors_eq(&hall_banner_anchors(&door(s, e)).unwrap(), &h["plain"]);
    anchors_eq(&hall_banner_anchors(&door(e, s)).unwrap(), &h["reversed"]);
    assert!(hall_banner_anchors(&door([4.9, 0.0, 0.0], [5.1, 0.0, 0.0])).is_none() && h["narrow"].is_null());
    anchors_eq(&hall_banner_anchors(&door([8.8, 0.0, 0.0], [10.0, 0.0, 0.0])).unwrap(), &h["atEnd"]);
    let castle = DoorFrame { normal: Some([0.0, 0.0, 1.0]), ..door([4.4, 0.0, 8.0], [5.6, 0.0, 8.0]) };
    anchors_eq(&hall_banner_anchors(&castle).unwrap(), &h["castle"]);
    let wall = Part { positions: &WALL_P, indices: &QUAD, matrix: &IDENT };
    let half = Part { positions: &HALF_P, indices: &QUAD, matrix: &IDENT };
    anchors_eq(&hall_banner_anchors(&DoorFrame { parts: vec![wall], ..door(s, e) }).unwrap(), &h["walled"]);
    anchors_eq(&hall_banner_anchors(&DoorFrame { parts: vec![half], ..door(s, e) }).unwrap(), &h["halfWalled"]);
    let raised = DoorFrame { box_: [2.0, 1.0, 2.0, 12.0, 7.0, 10.0], ..door([6.4, 1.5, 2.0], [7.6, 1.0, 2.0]) };
    anchors_eq(&hall_banner_anchors(&raised).unwrap(), &h["raised"]);

    let d = &fx["doorMath"];
    let turned: Mat4 = [0., 0., -1., 0., 0., 1., 0., 0., 1., 0., 0., 0., 20., 0., 30., 1.];
    let (a, b) = door_corners([1.0, 0.0, 2.0], [3.0, 2.5, 2.0], &turned).unwrap();
    assert_eq!((a, b), (v3(&d["corners"]["a"]), v3(&d["corners"]["b"])));
    assert_eq!(door_normal([0.0, 0.0, 2.0], &turned).unwrap(), v3(&d["normal"]));
    assert_eq!(wall_behind(&[wall], [2.0, 1.0, 0.0], [0.0, -1.0]), d["behindYes"] == true);
    assert_eq!(wall_behind(&[half], [8.0, 1.0, 0.0], [0.0, -1.0]), d["behindNo"] == true);

    let st = &fx["seat"];
    let gates: [(Mat4, [f64; 6]); 3] = [
        ([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 40., 0., 0., 1.], [36.0, 0.0, -2.0, 44.0, 8.0, 2.0]),
        ([0., 0., 1., 0., 0., 1., 0., 0., -1., 0., 0., 0., 0., 0., 40., 1.], [-2.0, 0.0, 36.0, 2.0, 7.0, 44.0]),
        ([0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 0., 0., 0., 0., 1.], [0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
    ];
    for (i, (m, b)) in gates.iter().enumerate() {
        match gate_banner_anchor(m, b, [0.0, 0.0]) {
            Some(a) => anchors_eq(&[a], &Value::Array(vec![st["gates"][i].clone()])),
            None => assert!(st["gates"][i].is_null(), "gate {i}"),
        }
    }
    let centre = town_centre([[2.0, 0.0, 4.0], [10.0, 0.0, -6.0], [30.0, 0.0, 8.0]]);
    assert_eq!(centre.to_vec(), vec![f(&st["centre"][0]), f(&st["centre"][1])]);
    let (p1, p2) = (door(s, e), door([8.8, 0.0, 0.0], [10.0, 0.0, 0.0]));
    anchors_eq(&seat_banner_anchors(&[&p1, &p2, &p1, &p2], Some(&castle), &gates, centre), &st["anchors"]);
    anchors_eq(&seat_banner_anchors(&[&p2], None, &gates[..1], centre), &st["few"]);
}
