//! The intro film's timing and bay against the JS (`conformance/intro.fixture.mjs`).
use dfo_ui_intro::intro_cue::*;
use dfo_ui_intro::intro_map::*;
use serde_json::Value;

fn load(name: &str) -> Value {
    let p = format!("{}/../../conformance/fixtures/intro/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(
        &std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{p}: run node conformance/intro.fixture.mjs")),
    )
    .unwrap()
}

fn close(a: f64, b: &Value, what: &str) {
    let b = b.as_f64().unwrap_or_else(|| panic!("{what}: {b}"));
    assert!((a - b).abs() <= 1e-9 * (1.0 + b.abs()), "{what}: rust {a} js {b}");
}

fn v3(a: [f64; 3], b: &Value, what: &str) {
    for j in 0..3 {
        close(a[j], &b[j], what);
    }
}

#[test]
fn cue_matches_the_js() {
    let f = load("cue.json");
    let land = Land {
        centre: [f["land"]["centre"][0].as_f64().unwrap(), f["land"]["centre"][1].as_f64().unwrap()],
        span: [f["land"]["span"][0].as_f64().unwrap(), f["land"]["span"][1].as_f64().unwrap()],
    };
    let aspects: Vec<f64> = f["aspects"].as_array().unwrap().iter().map(|a| a.as_f64().unwrap()).collect();
    for row in f["rows"].as_array().unwrap() {
        let t = row["t"].as_f64().unwrap();
        let reduced = row["reduced"].as_bool().unwrap();
        let w = |s: &str| format!("t={t} reduced={reduced} {s}");
        let fr = intro_frame_at(land, t, reduced);
        let j = &row["frame"];
        for (k, v) in [
            ("time", fr.time),
            ("landscapeTime", fr.landscape_time),
            ("opening", fr.opening),
            ("cloud", fr.cloud),
            ("shade", fr.shade),
            ("labels", fr.labels),
            ("borders", fr.borders),
            ("prompt", fr.prompt),
        ] {
            close(v, &j[k], &w(k));
        }
        assert_eq!(fr.ready, j["ready"].as_bool().unwrap(), "{}", w("ready"));
        for (k, v) in [
            ("opacity", fr.title.opacity),
            ("scale", fr.title.scale),
            ("blur", fr.title.blur),
            ("impact", fr.title.impact),
        ] {
            close(v, &j["title"][k], &w(k));
        }
        for i in 0..2 {
            close(fr.credits[i], &j["credits"][i], &w("credit"));
        }
        for i in 0..5 {
            close(fr.narration[i], &j["narration"][i], &w("narration"));
        }
        for (i, a) in aspects.iter().enumerate() {
            let c = intro_camera_at(land, t, *a, reduced);
            let jc = &row["cams"][i];
            v3(c.eye, &jc["eye"], &w("eye"));
            v3(c.aim, &jc["aim"], &w("aim"));
            close(c.fov, &jc["fov"], &w("fov"));
        }
        let (e, b) = intro_sun_at(t);
        close(e, &row["sun"]["elevation"], &w("elevation"));
        close(b, &row["sun"]["bearing"], &w("bearing"));
        let a = intro_atmosphere_at(t);
        let ja = &row["air"];
        v3(a.sun, &ja["sun"], &w("sun"));
        v3(a.sun_col, &ja["sunCol"], &w("sunCol"));
        v3(a.sky_amb, &ja["skyAmb"], &w("skyAmb"));
        v3(a.ground_amb, &ja["groundAmb"], &w("groundAmb"));
        for (k, v) in [
            ("night", a.night),
            ("mist", a.mist),
            ("fogA", a.fog_a),
            ("clouds", a.clouds),
            ("borders", a.borders),
            ("marker", a.marker),
            ("warm", a.warm),
            ("flare", a.flare),
        ] {
            close(v, &ja[k], &w(k));
        }
    }
}

#[test]
fn bay_matches_the_js() {
    let n = Noise::new(INTRO_MAP_SEED);
    for p in load("map.json").as_array().unwrap() {
        let (x, y) = (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap());
        close(sea_distance(x, y), &p["sea"], "sea");
        close(octave_noise(&n, x * 40.0, y * 40.0, 5, 2.0, 0.5), &p["oct"], "oct");
        close(ridged(&n, x * 33.0, y * 21.0, 5), &p["ridged"], "ridged");
        close(n.sample(x * 300.0 - 20.0, y * 300.0 - 20.0), &p["raw"], "raw");
    }
}
