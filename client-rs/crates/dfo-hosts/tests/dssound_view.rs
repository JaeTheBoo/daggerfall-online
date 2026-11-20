//! Windfall's wind sounds and flows (src/systems/windfallEffects.js) and Better Ambience's camera shake and dungeon fog
//! (src/systems/betterAmbience.js) match the traces conformance/assets/dssound.mjs records.
use std::path::PathBuf;

use dfo_hosts::ambience_view::*;
use dfo_hosts::windfall_effects::*;
use serde_json::Value;

fn fixture(part: &str) -> Option<Value> {
    if !PathBuf::from(std::env::var("ARENA2_PATH").unwrap_or("/home/claude/dfdata/arena2".into())).exists() {
        return None;
    }
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets")
        .join(format!("{part}.json"));
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

macro_rules! fixture_or_skip {
    ($p:expr) => {
        match fixture($p) {
            Some(fx) => fx,
            None => {
                eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
                return;
            }
        }
    };
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}
fn num(x: f64) -> String {
    let s = format!("{:.6}", x + 0.0);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}
fn src_name(s: Src) -> &'static str {
    match s {
        Src::Gust => "gust",
        Src::Ambient => "ambient",
        Src::Ruffle => "ruffle",
    }
}
fn line(c: &SrcCue) -> String {
    match c {
        SrcCue::Play { src, clip, volume, pitch } => {
            format!("play {} {clip} v={} p={}", src_name(*src), num(*volume), num(*pitch))
        }
        SrcCue::Stop(s) => format!("stop {}", src_name(*s)),
    }
}
fn presentation(c: &Value) -> Presentation {
    Presentation {
        audio_enabled: c["audioEnabled"].as_bool().unwrap(),
        audio_volume: f(&c["audioVolume"]),
        regular_wind_volume: f(&c["regularWindVolume"]),
        gust_volume: f(&c["gustVolume"]),
        ruffle_volume: f(&c["ruffleVolume"]),
        leaves_enabled: c["leavesEnabled"].as_bool().unwrap(),
        leaf_amount: f(&c["leafAmount"]),
        ambient_leaf_amount: f(&c["ambientLeafAmount"]),
        snow_flurries_enabled: c["snowFlurriesEnabled"].as_bool().unwrap(),
        snow_flurry_amount: f(&c["snowFlurryAmount"]),
    }
}

/// mulberry32, as src/systems/soundscape/bedDsp.js's.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

#[test]
fn windfall_sounds_and_flows_match() {
    let fx = fixture_or_skip!("dssound");
    let mut w = WindfallEffects::default();
    let mut r = mulberry32(2024);
    for (i, fr) in fx["windfall"]["frames"].as_array().unwrap().iter().enumerate() {
        let mut out = vec![];
        if !fr["configure"].is_null() {
            out.extend(w.configure(presentation(&fr["configure"])));
        }
        for e in fr["ends"].as_array().unwrap() {
            let k = match e.as_str().unwrap() {
                "gust" => 0,
                "ambient" => 1,
                _ => 2,
            };
            w.sources[k].playing = false;
        }
        let g = &fr["f"];
        let wd = g["windDirection"].as_array().unwrap();
        let frame = WindfallFrame {
            has_player: g["hasPlayer"].as_bool().unwrap(),
            outside: g["outside"].as_bool().unwrap(),
            weather: g["weather"].as_i64().unwrap() as i32,
            nature_archive: g["natureArchive"].as_i64().unwrap() as i32,
            season: g["season"].as_i64().unwrap() as i32,
            climate: g["climate"].as_i64().unwrap() as i32,
            windy_day: g["windyDay"].as_bool().unwrap(),
            storm: g["storm"].as_bool().unwrap(),
            gust: f(&g["gust"]),
            wind_direction: [f(&wd[0]), f(&wd[1])],
            dt: f(&g["dt"]),
            player_pos: v3(&g["playerPos"]),
        };
        out.extend(w.update(&frame, &mut r));
        if let Some(e) = fr["event"].as_object() {
            out.extend(w.play_wind_event(
                f(&e["peak"]),
                e["windy"].as_bool().unwrap(),
                e["storm"].as_bool().unwrap(),
                &mut r,
            ));
        }
        let want: Vec<String> = fr["out"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        assert_eq!(out.iter().map(line).collect::<Vec<_>>(), want, "frame {i}");
        assert_eq!(w.leaf_fall_sheet, fr["fall"].as_bool().unwrap(), "frame {i}");
        for (k, wf) in fr["flows"].as_array().unwrap().iter().enumerate() {
            let fl = &w.flows[k];
            assert_eq!(fl.position, v3(&wf["position"]), "frame {i} flow {k}");
            assert_eq!(fl.velocity, v3(&wf["velocity"]), "frame {i} flow {k}");
            assert_eq!(fl.rate, f(&wf["rate"]), "frame {i} flow {k}");
            assert_eq!(fl.noise_strength, f(&wf["noiseStrength"]), "frame {i} flow {k}");
            assert_eq!(fl.clear, wf["clear"].as_bool().unwrap(), "frame {i} flow {k}");
        }
        for fl in &mut w.flows {
            fl.clear = false;
            fl.emit = 0;
            fl.emit_at = None;
        }
    }
}

#[test]
fn shake_view_and_fog_match() {
    let fx = fixture_or_skip!("dssound");
    let v = &fx["view"];
    let mut sh = CameraShaker::default();
    let mut r = mulberry32(5);
    let s = ShakeSettings::default();
    for (i, fr) in v["shake"].as_array().unwrap().iter().enumerate() {
        if let Some(h) = fr["hit"].as_array() {
            damage_shake(&mut sh, &s, f(&h[0]), f(&h[1]), &mut r);
        }
        sh.update(1.0 / 60.0);
        assert_eq!(sh.instances.len() as u64, fr["n"].as_u64().unwrap(), "frame {i}");
        for (a, b) in sh.pos_add_shake.iter().chain(&sh.rot_add_shake).zip(v3(&fr["pos"]).iter().chain(&v3(&fr["rot"])))
        {
            assert!((a - b).abs() < 1e-12, "frame {i}: {a} != {b}");
        }
    }
    let base: Vec<f32> = v["V"].as_array().unwrap().iter().map(|x| f(x) as f32).collect();
    let base: [f32; 16] = base.try_into().unwrap();
    for c in v["views"].as_array().unwrap() {
        let m = shake_view(&base, v3(&c["p"]), v3(&c["r"]));
        for (a, b) in m.iter().zip(c["m"].as_array().unwrap()) {
            assert!((*a as f64 - f(b)).abs() < 1e-6, "{c}");
        }
    }
    let fs = &v["fogSettings"];
    let st = FogSettings {
        enable_fog: fs["enableFog"].as_bool().unwrap(),
        max_fog_distance: f(&fs["maxFogDistance"]),
        min_fog_distance: f(&fs["minFogDistance"]),
        max_fog_start: f(&fs["maxFogStart"]),
        min_fog_start: f(&fs["minFogStart"]),
        enable_ambient_lighting: fs["enableAmbientLighting"].as_bool().unwrap(),
        dungeon_darkness: f(&fs["dungeonDarkness"]),
        ambient_lerp: f(&fs["ambientLerp"]),
    };
    for c in v["fog"].as_array().unwrap() {
        let (col, fog, amb) = dungeon_fog_for(c["n"].as_str().unwrap(), &st);
        assert_eq!(col, v3(&c["fogColor"]), "{}", c["n"]);
        let fog = fog.unwrap();
        assert_eq!(
            (fog.start, fog.end, fog.color),
            (f(&c["fog"]["start"]), f(&c["fog"]["end"]), v3(&c["fog"]["color"]))
        );
        let amb = amb.unwrap();
        let a = &c["ambient"];
        assert_eq!((amb.sky, amb.equator, amb.ground), (v3(&a["sky"]), v3(&a["equator"]), v3(&a["ground"])));
    }
}
