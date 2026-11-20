//! Windfall's wind model matches the JS (conformance/assets/windfall.mjs): the response tables, the planner, the
//! settings reader, and 2,600 scripted frames of the model bit for bit, with the save record, the console's modes,
//! its gust and its status text. Without the fixture the test passes empty.
use dfo_hosts::weather::Weather;
use dfo_hosts::windfall_model::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/windfall.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
/// Equal as JS doubles; null (Infinity or NaN in JSON) matches a non-finite value.
fn same(a: f64, v: &Value, at: &str) {
    if v.is_null() {
        assert!(!a.is_finite(), "{at}: {a} vs non-finite");
    } else {
        assert_eq!(a.to_bits(), f(v).to_bits(), "{at}: {a} vs {v}");
    }
}

fn weather(w: &str) -> Weather {
    *Weather::ALL.iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(w)).unwrap()
}

fn profile(v: &Value) -> Profile {
    Profile {
        strength: f(&v["strength"]),
        sway_amplitude: f(&v["swayAmplitude"]),
        sway_frequency: f(&v["swayFrequency"]),
        shiver_amplitude: f(&v["shiverAmplitude"]),
        shiver_frequency: f(&v["shiverFrequency"]),
    }
}

#[test]
fn tables_and_planner_match() {
    let Some(fx) = fixture() else { return };
    for r in fx["response"].as_array().unwrap() {
        let (a, rec) = (i(&r[0]) as i32, i(&r[1]) as i32);
        assert_eq!(response_byte(a, rec) as i64, i(&r[2]));
        same(windfall_response(a, rec, None), &r[3], "response");
        same(windfall_response(a, rec, Some("I")), &r[4], "response I");
        same(windfall_response(a, rec, Some("H")), &r[5], "response H");
        same(windfall_response(a, rec, Some("Z")), &r[6], "response Z");
    }
    for r in fx["atlas"].as_array().unwrap() {
        assert_eq!(response_byte_for_atlas(i(&r[1]) as i32, i(&r[2]) as i32, r[0].as_str().unwrap()) as i64, i(&r[3]));
    }
    for h in fx["hashes"].as_array().unwrap() {
        let v: Vec<i64> = h[0].as_array().unwrap().iter().map(i).collect();
        assert_eq!(planner_stable_hash(&v) as i64, i(&h[1]));
    }
    for p in fx["plans"].as_array().unwrap() {
        let plan = build_natural_plan(i(&p[0]) as i32, f(&p[1]), 1440);
        let w = &p[2];
        same(plan.daily_roll, &w["dailyRoll"], "dailyRoll");
        same(plan.escalation_roll, &w["escalationRoll"], "escalationRoll");
        assert_eq!(plan.planned_source as i64, i(&w["plannedSource"]));
        assert_eq!((plan.start_minute, plan.end_minute), (i(&w["startMinute"]), i(&w["endMinute"])));
    }
    for c in fx["chances"].as_array().unwrap() {
        let a: Vec<f64> = c[0].as_array().unwrap().iter().map(f).collect();
        same(effective_chance(a[0], a[1], a[2], a[3], a[4], a[5]), &c[1], "chance");
    }
    for c in fx["cooldowns"].as_array().unwrap() {
        let a: Vec<i64> = c[0].as_array().unwrap().iter().map(i).collect();
        same(cooldown_multiplier(a[0], a[1] as i32, a[2], a[3] as i32), &c[1], "cooldown");
    }
    let map = &fx["settingMap"];
    let s = windfall_settings(|k| map[k].as_f64().unwrap_or(f64::NAN), |k| map[k].as_bool() == Some(true));
    let c = &fx["custom"];
    assert_eq!(s.enabled, c["enabled"].as_bool().unwrap());
    for (got, k) in [
        (s.overall_frequency, "overallFrequency"),
        (s.natural_windstorm_frequency, "naturalWindstormFrequency"),
        (s.gust_frequency, "gustFrequency"),
        (s.gust_strength, "gustStrength"),
        (s.wind_direction_degrees, "windDirectionDegrees"),
    ] {
        same(got, &c[k], k);
    }
    assert_eq!(s.normal, profile(&c["normal"]));
    assert_eq!(s.gust, profile(&c["gust"]));
    assert_eq!(s.storm, profile(&c["storm"]));
    assert_eq!(s.windy, profile(&c["windy"]));
    for (k, v) in s.season.iter().enumerate() {
        same(*v, &c["season"][k], "season");
    }
    same(s.region[7], &c["region"]["woodlands"], "woodlands");
    assert!(s.region[0].is_nan() && c["region"]["ocean"].is_null());
    same(s.weather[4], &c["weather"]["rain"], "rain");
    same(s.presentation.leaf_amount, &c["presentation"]["leafAmount"], "leafAmount");
    same(s.presentation.audio_volume, &c["presentation"]["audioVolume"], "audioVolume");
    assert!(s.presentation.leaves_enabled && !s.presentation.audio_enabled);
    let b = &fx["builtIn"];
    assert_eq!(WINDFALL_BUILT_IN.normal, profile(&b["normal"]));
    assert_eq!(WINDFALL_BUILT_IN.storm, profile(&b["storm"]));
    same(WINDFALL_BUILT_IN.presentation.leaf_amount, &b["presentation"]["leafAmount"], "built-in leaves");
    let ns = Windfall::new_save_data();
    assert_eq!(ns.last_natural_wind_context_key, i(&fx["newSave"]["lastNaturalWindContextKey"]));
}

#[test]
fn frames_match() {
    let Some(fx) = fixture() else { return };
    let map = &fx["settingMap"];
    let custom = windfall_settings(|k| map[k].as_f64().unwrap_or(f64::NAN), |k| map[k].as_bool() == Some(true));
    const WEATHERS: [&str; 9] =
        ["sunny", "cloudy", "overcast", "fog", "rain", "thunder", "snow", "sandstorm", "ashfall"];
    let mut wf = Windfall::default();
    for row in fx["trace"].as_array().unwrap() {
        let n = i(&row["i"]);
        let at = format!("frame {n}");
        let mut extra = None;
        match row["op"].as_str() {
            Some("save") => {
                let d = wf.save_data();
                assert_eq!(d.last_natural_wind_absolute_day, i(&row["extra"]["lastNaturalWindAbsoluteDay"]), "{at}");
                assert_eq!(d.last_natural_wind_context_key, i(&row["extra"]["lastNaturalWindContextKey"]), "{at}");
            }
            Some("restore") => wf.restore_save_data(Some(&SaveData {
                version: 1,
                last_natural_wind_absolute_day: 1002,
                last_natural_wind_context_key: 12345,
            })),
            Some("badrestore") => wf.restore_save_data(Some(&SaveData {
                version: 1,
                last_natural_wind_absolute_day: 4,
                last_natural_wind_context_key: i32::MIN as i64,
            })),
            Some("debug0") => wf.set_debug_mode(DebugMode::Auto),
            Some("debug2") => wf.set_debug_mode(DebugMode::Windy),
            Some("debug3") => wf.set_debug_mode(DebugMode::Storm),
            Some("gust") => extra = Some((wf.trigger_gust(), wf.take_events())),
            _ => {}
        }
        if let Some(((peak, dur, normal), ev)) = extra {
            same(peak, &row["extra"]["peak"], "gust peak");
            same(dur, &row["extra"]["duration"], "gust duration");
            assert_eq!(normal, row["extra"]["normal"].as_bool().unwrap());
            assert_eq!(ev.len(), row["extra"]["events"].as_array().unwrap().len());
        }
        let day = 1 + n / 400;
        let heading = if n % 300 < 150 {
            None
        } else {
            Some([dfo_mw::jsmath::v8math::cos(n as f64 * 0.01), dfo_mw::jsmath::v8math::sin(n as f64 * 0.01)])
        };
        let settings = if (1500..2100).contains(&n) { custom } else { WINDFALL_BUILT_IN };
        let fr = Frame {
            dt: [1.0 / 60.0, 0.25, 0.5, 1.7, 0.0][(n % 5) as usize],
            outside: (n / 61) % 5 != 3,
            weather: weather(WEATHERS[((n / 97) % 9) as usize]),
            date: (405, 2 + day % 3, day),
            minute_of_day: (n * 7) % 1440,
            absolute_day: 1000 + day,
            season: ((n / 200) % 4) as i32,
            climate: 223 + ((n / 150) % 11) as i32,
            map_pixel: (100 + (n / 500) * 9, -7 + (n / 700) * 8),
            heading,
            settings: Some(&settings),
        };
        let o = wf.tick(&fr);
        let w = &row["o"];
        assert_eq!(o.on, w["on"].as_bool().unwrap(), "{at} on");
        same(o.strength, &w["strength"], &format!("{at} strength"));
        same(o.gust, &w["gust"], &format!("{at} gust"));
        same(o.current_gust, &w["currentGust"], &format!("{at} currentGust"));
        assert_eq!(o.profile, profile(&w["profile"]), "{at} profile");
        same(o.sway_phase, &w["swayPhase"], &format!("{at} swayPhase"));
        same(o.shiver_phase, &w["shiverPhase"], &format!("{at} shiverPhase"));
        same(o.direction[0], &w["direction"][0], &format!("{at} dir x"));
        same(o.direction[1], &w["direction"][1], &format!("{at} dir z"));
        assert_eq!(o.presentation as i64, i(&w["presentation"]), "{at} presentation");
        assert_eq!((o.windy_day, o.storm), (w["windyDay"].as_bool().unwrap(), w["storm"].as_bool().unwrap()), "{at}");
        let ev = w["events"].as_array().unwrap();
        assert_eq!(o.events.len(), ev.len(), "{at} events");
        for (e, we) in o.events.iter().zip(ev) {
            same(e.peak, &we["peak"], &format!("{at} event peak"));
            assert_eq!((e.windy, e.storm), (we["windy"].as_bool().unwrap(), we["storm"].as_bool().unwrap()));
        }
        let (wt, _, gust, dir, next, lnd, lnc, src, base, key) = wf.peek();
        let p = &row["peek"];
        same(wt, &p["windTime"], &format!("{at} windTime"));
        same(gust, &p["gust"], &format!("{at} peek gust"));
        same(dir, &p["direction"], &format!("{at} direction"));
        same(next, &p["nextGustTime"], &format!("{at} nextGustTime"));
        same(base, &p["baseline"], &format!("{at} baseline"));
        assert_eq!(
            (lnd, lnc as i64, src as i64, key as i64),
            (i(&p["lastNaturalDay"]), i(&p["lastNaturalContext"]), i(&p["naturalSource"]), i(&p["contextKey"])),
            "{at}"
        );
        if let Some(st) = row["status"].as_str() {
            assert_eq!(wf.status_text(), st, "{at} status");
        }
    }
}
