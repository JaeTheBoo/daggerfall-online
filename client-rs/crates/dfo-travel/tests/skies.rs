//! Holds Dynamic Skies' data and pure rules to the JS: each case in conformance/fixtures/travel/skies.json is
//! `[name, args, answer]`, written by conformance/travel_skies.fixture.mjs from the real module. Numbers must match
//! exactly.

mod common;

use std::collections::HashMap;
use std::path::PathBuf;

use common::{cases, check, f, num};
use serde_json::{json, Map, Value};

use dfo_travel::clock::{GameDate, LunarPhase};
use dfo_travel::skies::{self as ds, DayPart, LightningFlash, LunarPhaseState, Moon};
use dfo_travel::weather::SeededRng;

fn vendor(dir: &str, name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../vendor/dynamic-skies")
        .join(dir)
        .join(format!("{name}.json"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn val<T: serde::Serialize>(x: T) -> Value {
    serde_json::to_value(x).unwrap()
}
fn v3(a: &Value) -> [f64; 3] {
    [f(&a[0]), f(&a[1]), f(&a[2])]
}
fn nums(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|&x| num(x)).collect())
}
fn throws<T: serde::Serialize>(x: Option<T>) -> Value {
    x.map_or_else(|| json!({ "throws": true }), val)
}
fn date(v: &Value) -> GameDate {
    GameDate {
        year: f(&v["year"]),
        month: f(&v["month"]),
        day: f(&v["day"]),
        hour: f(&v["hour"]),
        minute: f(&v["minute"]),
        second: f(&v["second"]),
    }
}
fn phase_of(p: f64) -> LunarPhase {
    use LunarPhase::*;
    [None, New, OneWax, HalfWax, ThreeWax, Full, ThreeWane, HalfWane, OneWane][(p + 1.0) as usize]
}
fn part_of(p: f64) -> DayPart {
    ds::DAY_PARTS[p as usize].1
}
fn state(s: &LunarPhaseState) -> Value {
    json!({ "phase": s.phase as i32, "progress": num(s.progress), "interpolatedX": num(s.interpolated_x), "moonRatio": num(s.moon_ratio) })
}
fn pairs<T: serde::Serialize + Copy>(t: &[(&str, T)]) -> Value {
    Value::Object(t.iter().map(|(k, v)| ((*k).to_string(), val(*v))).collect::<Map<_, _>>())
}

fn constants() -> Value {
    let phases = (0..8).map(|p| {
        let ph = phase_of(f64::from(p));
        (p.to_string(), val(ds::lunar_phase_x(ph)))
    });
    json!({
        "mod": val(ds::DYNAMIC_SKIES_MOD),
        "weatherPreset": pairs(&ds::WEATHER_PRESET),
        "fogPresetForWeather": pairs(&ds::FOG_PRESET_FOR_WEATHER),
        "timescale": ds::TIMESCALE_FACTOR,
        "fogModes": Value::Object(ds::UNITY_FOG_MODES.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "materialDefaults": val(ds::material_defaults()),
        "textureSlots": val(ds::TEXTURE_SLOTS),
        "textureImports": pairs(&ds::TEXTURE_IMPORTS),
        "slotDefaultTexel": pairs(&ds::SLOT_DEFAULT_TEXEL),
        "dayParts": Value::Object(ds::DAY_PARTS.iter().map(|(k, p)| (k.to_string(), json!(*p as i32))).collect()),
        "lunarPhaseX": Value::Object(phases.collect()),
        "fogInterval": ds::FOG_COLOR_INTERVAL_SECONDS,
        "maxDelta": ds::MAX_DELTA_SECONDS,
        "textures": val(ds::DYNAMIC_SKIES_TEXTURES),
    })
}

fn lightning(seed: f64, special: bool, ops: &[Value]) -> Value {
    let mut rng = SeededRng::new(seed as u32);
    let (dur, ts) = if special { (0.5, 2.0) } else { (0.2, 1.0) };
    let mut lf = LightningFlash::new(move || rng.next_f64(), dur, ts);
    let pos = |v: &Value| (!v.is_null()).then(|| v3(v));
    ops.iter()
        .map(|op| {
            match op[0].as_str().unwrap() {
            "start" => json!(lf.start_flash(pos(&op[1]))),
            "stop" => {
                lf.stop_all();
                Value::Null
            }
            _ => lf.tick(f(&op[1]), pos(&op[2])).map_or(Value::Null, |l| {
                json!({ "x": num(l.x), "y": num(l.y), "z": num(l.z), "range": num(l.range), "color": nums(&l.color) })
            }),
        }
        })
        .collect()
}

#[test]
fn skies_match_the_js() {
    let sparse = cases("skies.json").iter().find(|c| c[0] == "sparse").unwrap()[1][0].as_str().unwrap().to_string();
    let curve = ds::parse_light_curve(&vendor("LightCurveSettings", "LightCurve")).unwrap();
    check("skies.json", 1900, |name, a| match name {
        "const" => constants(),
        "sparse" => Value::Null,
        "parseHtmlColor" => a[0].as_str().and_then(ds::parse_html_color).map_or(Value::Null, |c| nums(&c)),
        "srgb" => nums(&[ds::srgb_to_linear(f(&a[0])), ds::linear_to_srgb(f(&a[0]))]),
        "parseSkyboxSetting" => throws(ds::parse_skybox_setting(a[0].as_str().unwrap())),
        "parseFogSetting" => throws(ds::parse_fog_setting(a[0].as_str().unwrap())),
        "parseLightCurve" => throws(ds::parse_light_curve(a[0].as_str().unwrap())),
        "fogSettingsFromPresets" => {
            let texts: HashMap<String, String> =
                a[0].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
            throws(ds::fog_settings_from_presets(&texts, f(&a[1])))
        }
        "fogPresetKey" => json!(ds::fog_preset_key(a[0].as_str().unwrap())),
        "initMaterial" => val(ds::init_material(f(&a[0]))),
        "applySkyboxSettings" => {
            let n = a[0].as_str().unwrap();
            let text = if n == "sparse" { sparse.clone() } else { vendor("SkyboxSettings", n) };
            let mut mat = ds::init_material(f(&a[1]));
            ds::apply_skybox_settings(&mut mat, &ds::parse_skybox_setting(&text).unwrap());
            val(mat)
        }
        "dayPartOfHour" => json!(ds::day_part_of_hour(f(&a[0])) as i32),
        "dayPart" => {
            let p = part_of(f(&a[0]));
            json!([ds::weather_index_of(p), ds::day_time_of(p)])
        }
        "lunarPhase" => {
            let p = phase_of(f(&a[0]));
            json!([ds::lunar_phase_length(p), ds::next_lunar_phase(p) as i32])
        }
        "phaseDayOffset" => num(ds::phase_day_offset(f(&a[0]))),
        "interpolateAngle" => num(ds::interpolate_angle(f(&a[0]), f(&a[1]), f(&a[2]))),
        "lunarPhaseState" => {
            let d = date(&a[0]);
            let (m, s) = (ds::lunar_phase_state(&d, true), ds::lunar_phase_state(&d, false));
            json!([state(&m), state(&s), val(ds::orbit_parameters(&m, &s))])
        }
        "applyLunarPhases" => {
            let mut mat = ds::init_material(0.0);
            let (m, s) = ds::apply_lunar_phases(&mut mat, &date(&a[0]));
            json!([{ "masser": state(&m), "secunda": state(&s) }, val(mat)])
        }
        "rotateWorldPosition" => nums(&ds::rotate_world_position(v3(&a[0]), v3(&a[1]))),
        "ellipsePosition" => nums(&ds::ellipse_position([f(&a[0][0]), f(&a[0][1])], f(&a[1]))),
        "orbitPosition" => nums(&ds::orbit_position(v3(&a[0]), [f(&a[1][0]), f(&a[1][1])], f(&a[2]))),
        "rotateArbitraryAxis" => nums(&ds::rotate_arbitrary_axis(v3(&a[0]), f(&a[1]), v3(&a[2]))),
        "moonDirection" => {
            let mut mat = ds::init_material(0.0);
            if !a[0].is_null() {
                ds::apply_lunar_phases(&mut mat, &date(&a[0]));
            }
            let which = if a[1] == "Moon" { Moon::Masser } else { Moon::Secunda };
            let wt = (!a[2].is_null()).then(|| f(&a[2]));
            nums(&ds::moon_direction(&mat, which, wt))
        }
        "sun" => {
            let m = f(&a[0]);
            json!([
                num(ds::world_time_seconds(m)),
                nums(&ds::sun_light_direction(m)),
                num(ds::sun_curve_time(m)),
                nums(&ds::sun_light_color(m, &curve, f(&a[1])).unwrap()),
            ])
        }
        "mathfSmoothStep" => num(ds::mathf_smooth_step(f(&a[0]), f(&a[1]), f(&a[2]))),
        "fogColorNow" => {
            let s = ds::SkyboxSetting { fog_day_color: a[0].as_str().map(str::to_string), ..Default::default() };
            ds::fog_color_now(&s, f(&a[1]), f(&a[2])).map_or(Value::Null, |c| nums(&c))
        }
        "lightning" => lightning(f(&a[0]), a[1] == true, a[2].as_array().unwrap()),
        "windDirectionRoll" => {
            let mut r = SeededRng::new(f(&a[0]) as u32);
            nums(&[ds::wind_direction_roll(r.next_f64()), ds::wind_direction_roll(r.next_f64())])
        }
        "pixelSnowSettings" => {
            let o = &a[0];
            let opt = |k: &str| o.get(k).map(f);
            val(ds::pixel_snow_settings(opt("MinParticleSize"), opt("MaxParticleSize"), opt("MaxParticles")))
        }
        other => panic!("unknown case {other}"),
    });
}
