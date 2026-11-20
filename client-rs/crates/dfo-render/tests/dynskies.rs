//! Dynamic Skies against the JS (conformance/assets/dynskies.mjs): a scripted day through the runtime, every frame's
//! answer and whole material, the settings sliders, and the pure helpers. Values made with sin/cos/pow/exp compare to
//! 1e-12; the rest bit for bit. Skips when the fixture is missing.
use dfo_render::dynamic_skies::material::{Material, Prop};
use dfo_render::dynamic_skies::moons::PhaseState;
use dfo_render::dynamic_skies::presets::{parse_html_color, FogRow};
use dfo_render::dynamic_skies::*;
use serde_json::Value;
use std::path::Path;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/dynskies.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).unwrap())
}

fn assets() -> SkyAssets {
    SkyAssets::from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dynamic-skies")).unwrap()
}

/// mulberry32, as the fixture's rng.
fn mulberry(seed: u32) -> Box<dyn FnMut() -> f64> {
    let mut a = seed;
    Box::new(move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    })
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn close(a: f64, b: f64, what: &str) {
    assert!(a == b || (a - b).abs() <= 1e-12 * b.abs().max(1.0), "{what}: {a} vs {b}");
}

fn close_v(a: &[f64], b: &Value, what: &str) {
    let b = b.as_array().unwrap_or_else(|| panic!("{what}: not an array: {b}"));
    assert_eq!(a.len(), b.len(), "{what}: length");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        close(*x, f(y), &format!("{what}[{i}]"));
    }
}

fn opt_v(a: Option<[f64; 3]>, b: &Value, what: &str) {
    match a {
        None => assert!(b.is_null(), "{what}: None vs {b}"),
        Some(a) => close_v(&a, b, what),
    }
}

fn mat_eq(m: &Material, j: &Value, what: &str) {
    let j = j.as_object().unwrap();
    let keys: Vec<&String> = m.0.keys().collect();
    let mut jk: Vec<&String> = j.keys().collect();
    jk.sort();
    assert_eq!(keys, jk, "{what}: material keys");
    for (k, p) in &m.0 {
        let w = format!("{what}.{k}");
        match p {
            Prop::F(x) => close(*x, f(&j[k]), &w),
            Prop::V(v) => close_v(v, &j[k], &w),
            Prop::T(t) => assert_eq!(t.as_deref(), j[k].as_str(), "{w}"),
        }
    }
}

fn phase_eq(p: &PhaseState, j: &Value, what: &str) {
    assert_eq!(p.phase as i64, j["phase"].as_i64().unwrap(), "{what}.phase");
    close(p.progress, f(&j["progress"]), &format!("{what}.progress"));
    close(p.interpolated_x, f(&j["interpolatedX"]), &format!("{what}.interpolatedX"));
    assert_eq!(p.moon_ratio, f(&j["moonRatio"]), "{what}.moonRatio");
}

fn fog_row_eq(r: &FogRow, j: &Value, what: &str) {
    assert_eq!(r.mode, j["mode"].as_str().unwrap(), "{what}.mode");
    assert_eq!(r.density, f(&j["density"]), "{what}.density");
    assert_eq!(r.start, f(&j["start"]), "{what}.start");
    assert_eq!(r.end, f(&j["end"]), "{what}.end");
    assert_eq!(r.exclude_sky, j["excludeSky"].as_bool().unwrap(), "{what}.excludeSky");
}

fn fog_rows_eq(rows: &presets::FogRows, j: &Value, what: &str) {
    for k in ["sunny", "overcast", "rainy", "snowy", "heavy"] {
        fog_row_eq(rows.get(k), &j[k], &format!("{what}.{k}"));
    }
}

fn pos(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

#[test]
fn day_matches_js() {
    let Some(fx) = fixture() else { return };
    let d = &fx["day"];
    let base = f(&d["frames"][0]["frame"]["classicMinutes"]) - f(&d["frames"][0]["frame"]["minuteOfDay"]).floor();
    let mut sky = DynamicSkies::new(&assets(), SkySettings::default(), mulberry(20261120), Some(base)).unwrap();
    let init = &d["init"];
    mat_eq(&sky.mat, &init["mat"], "init");
    let (m, s) = sky.phases.unwrap();
    phase_eq(&m, &init["phases"]["masser"], "init.masser");
    phase_eq(&s, &init["phases"]["secunda"], "init.secunda");
    fog_rows_eq(&sky.fog_settings, &init["fog"], "init.fog");
    assert_eq!(sky.pending_wind_direction, f(&init["pendingWindDirection"]));

    for (i, fr) in d["frames"].as_array().unwrap().iter().enumerate() {
        let w = format!("frame {i}");
        let ev = &fr["ev"];
        if let Some(inside) = ev["inside"].as_bool() {
            sky.set_inside(inside);
        }
        if let Some(jump) = ev.get("jump") {
            sky.weather_jump(jump.as_str());
        }
        if let Some(a) = ev.get("ambient") {
            let hit = sky.on_ambient_effect(pos(&a["pos"]).unwrap(), a["storm"].as_bool().unwrap());
            assert_eq!(hit, a["hit"].as_bool().unwrap(), "{w}: ambient hit");
        }
        let j = &fr["frame"];
        let weather = j["weather"].as_str().unwrap();
        let out = sky.tick(&SkyFrame {
            minute_of_day: f(&j["minuteOfDay"]),
            classic_minutes: f(&j["classicMinutes"]),
            weather,
            seconds: f(&j["seconds"]),
            dt: f(&j["dt"]),
            weather_scale: f(&j["weatherScale"]),
            player_pos: pos(&j["playerPos"]),
        });
        mat_eq(&sky.mat, &fr["mat"], &w);
        close_v(&out.sun_dir, &fr["sunDir"], &format!("{w} sunDir"));
        close_v(&out.light_color, &fr["lightColor"], &format!("{w} lightColor"));
        close_v(&out.clear_color, &fr["clearColor"], &format!("{w} clearColor"));
        opt_v(out.fog_color, &fr["fogColor"], &format!("{w} fogColor"));
        assert_eq!(out.weather, fr["weather"].as_str().unwrap(), "{w} weather");
        phase_eq(&out.phases.0, &fr["phases"]["masser"], &format!("{w} masser"));
        phase_eq(&out.phases.1, &fr["phases"]["secunda"], &format!("{w} secunda"));
        match (&sky.lightning_light, &fr["lightning"]) {
            (None, Value::Null) => {}
            (Some(l), j) if !j.is_null() => {
                close_v(
                    &l.at,
                    &Value::from(vec![j["x"].clone(), j["y"].clone(), j["z"].clone()]),
                    &format!("{w} flash at"),
                );
                assert_eq!(l.range, f(&j["range"]), "{w} flash range");
                close_v(&l.color, &j["color"], &format!("{w} flash color"));
            }
            (a, b) => panic!("{w}: lightning {a:?} vs {b}"),
        }
        assert_eq!(sky.lightning_subscriptions as f64, f(&fr["subscriptions"]), "{w} subscriptions");
        assert_eq!(sky.current_day_part as f64, f(&fr["dayPart"]), "{w} dayPart");
        assert_eq!(sky.day_time, fr["dayTime"].as_bool().unwrap(), "{w} dayTime");
        assert_eq!(sky.hour, f(&fr["hour"]), "{w} hour");
        assert_eq!(sky.minutes, f(&fr["minutes"]), "{w} minutes");
        assert_eq!(sky.pending_wind_direction, f(&fr["pendingWindDirection"]), "{w} wind");
        fog_row_eq(sky.fog_settings_for(&out.weather), &fr["fogRow"], &format!("{w} fogRow"));
        close_v(&sky.moon_direction("Moon"), &fr["masser"], &format!("{w} masser dir"));
        close_v(&sky.moon_direction("Secunda"), &fr["secunda"], &format!("{w} secunda dir"));
    }
}

#[test]
fn settings_match_js() {
    let Some(fx) = fixture() else { return };
    let s = &fx["settings"];
    let j = &s["settings"];
    let settings = SkySettings {
        density_setting: f(&j["densitySetting"]),
        activate_pixel_snow: j["ActivatePixelSnow"].as_bool().unwrap(),
        min_particle_size: f(&j["MinParticleSize"]),
        max_particle_size: f(&j["MaxParticleSize"]),
        max_particles: f(&j["MaxParticles"]),
    };
    let sky = DynamicSkies::new(&assets(), settings, mulberry(7), None).unwrap();
    fog_rows_eq(&sky.fog_settings, &s["fog"], "fog");
    let p = sky.pixel_snow.unwrap();
    assert_eq!(p.min_particle_size, f(&s["pixelSnow"]["minParticleSize"]));
    assert_eq!(p.max_particle_size, f(&s["pixelSnow"]["maxParticleSize"]));
    assert_eq!(p.max_particles, f(&s["pixelSnow"]["maxParticles"]));
    mat_eq(&sky.mat, &s["mat"], "settings");
    assert!(sky.phases.is_none() && s["phases"].is_null());
}

#[test]
fn pure_matches_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["pure"];
    for h in p["hours"].as_array().unwrap() {
        assert_eq!(day_part_of_hour(f(&h["h"])) as f64, f(&h["part"]), "hour {}", h["h"]);
    }
    for s in p["sun"].as_array().unwrap() {
        let m = f(&s["m"]);
        close_v(&sun_light_direction(m), &s["dir"], &format!("sun {m}"));
        assert_eq!(sun_curve_time(m), f(&s["t"]), "sun t {m}");
        assert_eq!(world_time_seconds(m), f(&s["world"]), "world {m}");
    }
    for s in p["smooth"].as_array().unwrap() {
        assert_eq!(mathf_smooth_step(f(&s["a"]), f(&s["b"]), f(&s["t"])), f(&s["v"]));
    }
    for c in p["colors"].as_array().unwrap() {
        match parse_html_color(c["s"].as_str()) {
            None => assert!(c["c"].is_null(), "colour {}", c["s"]),
            Some(v) => close_v(&v, &c["c"], "colour"),
        }
    }
}
