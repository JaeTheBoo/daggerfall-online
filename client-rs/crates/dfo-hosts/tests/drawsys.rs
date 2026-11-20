//! The drawn systems against the JS (conformance/assets/drawsys.mjs): lightning, heat haze, the gathering blow's
//! chunks, the frame clock, mount looks, the render scale, Seasons of the Iliac Bay and the vein crack. Values that
//! pass through `exp`, `sin` or `hypot` are compared to 1e-12 (V8's libm and Rust's may differ in the last bit);
//! the rest bit for bit. Skips when the fixture is missing.

use dfo_hosts::frame_clock::FrameClock;
use dfo_hosts::gather_blow as gb;
use dfo_hosts::heat_haze as hz;
use dfo_hosts::lightning as lt;
use dfo_hosts::mount_fx::MountFx;
use dfo_hosts::render_scale::render_scale_of;
use dfo_hosts::seasons as ss;
use dfo_hosts::vein_crack as vc;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/drawsys.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs drawsys)");
            None
        }
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32hash(a: &[f32]) -> String {
    fnv(&a.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>())
}
#[track_caller]
fn close(a: f64, b: &Value) {
    let b = f(b);
    assert!(a == b || (a - b).abs() <= 1e-12 * b.abs().max(1.0), "{a} vs {b}");
}
fn kind_of(v: &Value) -> Option<lt::StrikeKind> {
    match v.as_str() {
        Some("cg") => Some(lt::StrikeKind::Cg),
        Some("ic") => Some(lt::StrikeKind::Ic),
        _ => None,
    }
}

#[test]
fn lightning_matches_js() {
    let Some(fx) = fixture() else { return };
    let l = &fx["lightning"];
    for s in l["strikes"].as_array().unwrap() {
        let st = lt::strike_of(s["seed"].as_u64().unwrap() as u32, kind_of(&s["force"]));
        assert_eq!(Some(st.kind), kind_of(&s["kind"]));
        let strokes = s["strokes"].as_array().unwrap();
        assert_eq!(st.strokes.len(), strokes.len());
        for (a, b) in st.strokes.iter().zip(strokes) {
            assert_eq!(a.t, f(&b["t"]));
            assert_eq!(a.peak, f(&b["peak"]));
        }
        for (age, want) in [0.0, 0.01, 0.05, 0.1, 0.3, 0.7, 0.99].iter().zip(s["flicker"].as_array().unwrap()) {
            close(lt::flicker_at(&st, *age), want);
        }
    }
    for p in l["paths"].as_array().unwrap() {
        let path = lt::bolt_path(p["seed"].as_u64().unwrap() as u32, v3(&p["top"]), f(&p["ground"]));
        assert_eq!(path.len() as u64, p["n"].as_u64().unwrap());
        assert_eq!(f32hash(&path), p["hash"].as_str().unwrap(), "seed {}", p["seed"]);
    }
    for c in l["local"].as_array().unwrap() {
        let s = lt::local_strike(c["seed"].as_u64().unwrap() as u32, c["far"].as_bool().unwrap());
        close(s.dx, &c["dx"]);
        close(s.dz, &c["dz"]);
        assert_eq!(s.distance, f(&c["distance"]));
        assert_eq!(Some(s.kind), kind_of(&c["kind"]));
    }
    for c in l["columns"].as_array().unwrap() {
        let (b, g) = lt::strike_column(v3(&c["eye"]), f(&c["x"]), f(&c["z"]), f(&c["base"]), f(&c["h"]));
        close(b, &c["out"]["baseY"]);
        close(g, &c["out"]["groundY"]);
    }
    let mut lights = lt::StormLights::default();
    for fr in l["frames"].as_array().unwrap() {
        let i = &fr["in"];
        let distant: Vec<lt::DistantStrike> = i["distant"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| lt::DistantStrike {
                x: f(&d["x"]),
                z: f(&d["z"]),
                seed: d["seed"].as_u64().unwrap() as u32,
                kind: kind_of(&d["kind"]),
                strength: d["strength"].as_f64().unwrap_or(1.0),
                color: d.get("color").map(v3),
                flash_color: d.get("flashColor").map(v3),
            })
            .collect();
        let player = (!i["player"].is_null()).then(|| lt::StormPlayer {
            strikes: i["player"]["strikes"].as_u64().unwrap() as u32,
            last_roll: i["player"]["lastClipClass"] == "roll",
        });
        let (bolts, flash) = lights.frame(&lt::StormFrame {
            seconds: f(&i["seconds"]),
            eye: v3(&i["eye"]),
            eye_height: 1.7,
            distant: &distant,
            player,
            shown: i["shown"].as_bool().unwrap(),
            test: i["test"].as_f64().unwrap_or(0.0),
        });
        let want = fr["bolts"].as_array().unwrap();
        assert_eq!(bolts.len(), want.len(), "{i}");
        for (b, w) in bolts.iter().zip(want) {
            assert_eq!(f32hash(&b.segs), w["hash"].as_str().unwrap());
            close(b.bright, &w["bright"]);
            assert_eq!(b.color, (!w["color"].is_null()).then(|| v3(&w["color"])));
        }
        match (flash, fr["flash"].is_null()) {
            (None, true) => {}
            (Some(fl), false) => {
                let w = &fr["flash"];
                close(fl.at[0], &w["x"]);
                close(fl.at[1], &w["y"]);
                close(fl.at[2], &w["z"]);
                assert_eq!(fl.range, f(&w["range"]));
                for k in 0..3 {
                    close(fl.color[k], &w["color"][k]);
                }
            }
            other => panic!("flash {other:?} at {i}"),
        }
    }
}

#[test]
fn heat_haze_matches_js() {
    let Some(fx) = fixture() else { return };
    let h = &fx["haze"];
    assert_eq!(fnv(&hz::haze_noise()), h["noise"].as_str().unwrap());
    for d in h["day"].as_array().unwrap() {
        assert_eq!(hz::daylight_strength(f(&d["m"])), f(&d["s"]));
        assert_eq!(hz::is_day_minute(f(&d["m"])), d["day"].as_bool().unwrap());
    }
    for r in h["rules"].as_array().unwrap() {
        let got = hz::meets_rules(
            r["ext"].as_bool().unwrap(),
            r["c"].as_i64().unwrap() as i32,
            true,
            r["w"].as_str().unwrap(),
            r["sub"].as_bool().unwrap(),
        );
        assert_eq!(got, r["ok"].as_bool().unwrap(), "{r}");
    }
    let mut haze = hz::HeatHaze::default();
    for t in h["trace"].as_array().unwrap() {
        let i = &t["in"];
        let settings =
            hz::HazeSettings { allow_subtropical: i["sub"].as_bool().unwrap_or(false), ..Default::default() };
        let look = haze.tick(&hz::HazeFrame {
            dt: f(&i["dt"]),
            time: f(&i["time"]),
            exterior: i["exterior"].as_bool().unwrap(),
            climate: i["climate"].as_i64().unwrap() as i32,
            weather: i["weather"].as_str().unwrap(),
            minute_of_day: f(&i["minuteOfDay"]),
            foot: v3(&i["foot"]),
            grounded: i["grounded"].as_bool().unwrap(),
            settings,
        });
        let o = &t["out"];
        assert_eq!(look.visible, o["visible"].as_bool().unwrap());
        close(look.intensity, &o["intensity"]);
        assert_eq!(look.center, v3(&o["center"]));
        assert_eq!(look.radius, f(&o["radius"]));
        assert_eq!(look.half_height, f(&o["halfHeight"]));
        assert_eq!(look.seconds, f(&o["seconds"]));
    }
}

fn mulberry(seed: u32) -> impl FnMut() -> f64 {
    lt::seeded_rng(seed)
}

#[test]
fn gather_blow_matches_js() {
    let Some(fx) = fixture() else { return };
    let g = &fx["gather"];
    for r in g["feel"].as_array().unwrap() {
        let got = gb::gather_blow_row(r["kind"].as_str().unwrap(), r["clean"].as_bool().unwrap());
        match got {
            None => assert!(r["row"].is_null()),
            Some(b) => {
                assert_eq!(b.pitch, f(&r["row"]["cam"]["pitch"]));
                assert_eq!(b.eye, f(&r["row"]["cam"]["eye"]));
                assert_eq!(b.hands_y, f(&r["row"]["hands"]["y"]));
            }
        }
    }
    assert_eq!(gb::chunks_for(true, false) as u64, g["counts"][0].as_u64().unwrap());
    assert_eq!(gb::chunks_for(false, true) as u64, g["counts"][1].as_u64().unwrap());
    assert_eq!(gb::chunks_for(false, false) as u64, g["counts"][2].as_u64().unwrap());
    let slope = |x: f64, z: f64| 0.6 * x - 0.2 * z;
    for s in g["sheds"].as_array().unwrap() {
        let ground: Option<&dyn Fn(f64, f64) -> f64> = if s["ground"].is_null() { None } else { Some(&slope) };
        let mut r = mulberry(s["seed"].as_u64().unwrap() as u32);
        let chunks = gb::shed_chunks(
            v3(&s["at"]),
            v3(&s["eye"]),
            s["n"].as_u64().unwrap() as usize,
            &mut r,
            f(&s["floor"]),
            ground,
        );
        for ((c, w), steps) in chunks.iter().zip(s["chunks"].as_array().unwrap()).zip(s["steps"].as_array().unwrap()) {
            for k in 0..3 {
                close(c.p[k], &w["p"][k]);
                close(c.v[k], &w["v"][k]);
            }
            close(c.land, &w["land"]);
            close(c.floor, &w["floor"]);
            let mut c = *c;
            for (dt, st) in [0.016, 0.05, 0.3, 0.0, 0.4, 1.0, 0.2, 0.5].iter().zip(steps.as_array().unwrap()) {
                assert_eq!(gb::step_chunk(&mut c, *dt), st["alive"].as_bool().unwrap());
                for k in 0..3 {
                    close(c.p[k], &st["p"][k]);
                }
                close(c.t, &st["t"]);
                close(c.rest, &st["rest"]);
                close(gb::chunk_sink(&c, 0.1), &st["sink"]);
            }
        }
    }
    for b in g["boxes"].as_array().unwrap() {
        let got = gb::chunk_box(v3(&b["at"]), f(&b["fl"]), f(&b["h"]), f(&b["w"]));
        for k in 0..6 {
            close(got[k], &b["out"][k]);
        }
    }
}

#[test]
fn frame_clock_matches_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["clock"];
    let mut clock = FrameClock::default();
    for (op, out) in c["ops"].as_array().unwrap().iter().zip(c["out"].as_array().unwrap()) {
        match op[0].as_str().unwrap() {
            "b" => clock.begin(f(&op[1]), f(&op[2])),
            "e" => clock.end(f(&op[1])),
            "a" => clock.abort(),
            _ => clock.lend(f(&op[1])),
        }
        let w = &out["cpu"];
        let Some(cpu) = clock.cpu() else {
            assert!(w.is_null(), "{op}");
            continue;
        };
        assert_eq!(cpu.mean_ms, f(&w["meanMs"]), "{op}");
        assert_eq!(cpu.worst_ms, f(&w["worstMs"]));
        assert_eq!(cpu.frames as u64, w["frames"].as_u64().unwrap());
        assert_eq!(cpu.in_frame_ms, f(&w["inFrameMs"]));
        assert_eq!(cpu.before_ms, f(&w["beforeMs"]));
        assert_eq!(cpu.stream_ms, f(&w["streamMs"]));
        assert_eq!(clock.interval(), f(&out["interval"]));
        assert_eq!(clock.mark(), out["mark"].as_f64());
        assert_eq!(clock.last_busy(), f(&out["busy"]));
        assert_eq!(clock.frames_begun(), out["begun"].as_u64().unwrap());
    }
    for a in c["at"].as_array().unwrap() {
        let got = clock.sample_at(f(&a["s"]));
        match (got, a["out"].is_null()) {
            (None, true) => {}
            (Some(s), false) => {
                assert_eq!(s.ms, f(&a["out"]["ms"]));
                assert_eq!(s.in_frame_ms, f(&a["out"]["inFrameMs"]));
                assert_eq!(s.before_ms, f(&a["out"]["beforeMs"]));
                assert_eq!(s.stream_ms, f(&a["out"]["streamMs"]));
            }
            other => panic!("{other:?} for {a}"),
        }
    }
}

#[test]
fn mount_fx_matches_js() {
    let Some(fx) = fixture() else { return };
    let mut m = MountFx::default();
    for t in fx["mount"]["trace"].as_array().unwrap() {
        let id = t["id"].as_str().unwrap();
        let feet = v3(&t["feet"]);
        let got = m.step(
            id,
            t["look"].as_str(),
            Some(feet),
            t["yaw"].as_f64().unwrap_or(f64::NAN),
            t["pace"].as_u64().unwrap() as u8,
            f(&t["dt"]),
            id != "b",
        );
        assert_eq!(got.is_some(), t["r"].as_bool().unwrap(), "{t}");
        if let Some(b) = got {
            let w = &t["burst"];
            assert_eq!(b.key, w["key"].as_str().unwrap());
            assert_eq!(b.feet, v3(&w["feet"]));
            close(b.dir[0], &w["dir"][0]);
            close(b.dir[1], &w["dir"][1]);
            assert_eq!(b.pace as u64, w["pace"].as_u64().unwrap());
            assert_eq!(b.mane, w["mane"].as_bool().unwrap());
            assert_eq!((b.h, b.w), (f(&w["h"]), f(&w["w"])));
        }
        assert_eq!(m.len() as u64, t["size"].as_u64().unwrap());
        if id == "b" {
            m.sweep();
            assert_eq!(m.len() as u64, t["swept"].as_u64().unwrap());
        }
    }
}

#[test]
fn render_scale_matches_js() {
    let Some(fx) = fixture() else { return };
    for r in fx["renderScale"].as_array().unwrap() {
        assert_eq!(render_scale_of(r["v"].as_str()), r["out"].as_f64(), "{r}");
    }
}

#[test]
fn vein_crack_matches_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["crack"].as_array().unwrap() {
        assert_eq!(vc::crack_seed_of(c["k"].as_str().unwrap()), f(&c["seed"]));
        let set = vc::batch_crack(1.4, 3.25).unwrap();
        assert_eq!(set, [f(&c["set"][0]), f(&c["set"][1])]);
    }
    assert_eq!(vc::batch_crack(0.0, 0.5), None);
    let module = naga::front::wgsl::parse_str(&format!(
        "{}\n@fragment fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {{ return \
         vec4<f32>(vein_crack_shade(uv, vec2<f32>(32.0), vec2<f32>(0.5, 0.25))); }}",
        vc::FLAT_CRACK_WGSL
    ));
    assert!(module.is_ok(), "{:?}", module.err());
}

struct Stub {
    season: i32,
    log: Vec<String>,
}

impl ss::SeasonDeps for Stub {
    fn current_season(&self) -> i32 {
        self.season
    }
    fn record_count(&mut self, archive: u32) -> Option<usize> {
        match archive {
            508 => Some(0),
            510 => None,
            _ => Some(3),
        }
    }
    fn load(&mut self, prefix: &str) -> Vec<ss::SeasonTex> {
        if prefix == "D" {
            return vec![];
        }
        (1..=2).map(|r| ss::SeasonTex { name: format!("{prefix}{r}.png"), width: 8 * r, height: 16 }).collect()
    }
    fn refresh(&mut self) {
        self.log.push("refresh".into());
    }
    fn warn(&mut self, m: &str) {
        self.log.push(m.into());
    }
}

#[test]
fn seasons_match_js() {
    let Some(fx) = fixture() else { return };
    let s = &fx["seasons"];
    for p in s["parse"].as_array().unwrap() {
        assert_eq!(ss::parse_record_from_filename(p["n"].as_str().unwrap(), "I"), p["r"].as_i64().unwrap(), "{p}");
    }
    let names: Vec<&str> = s["parse"].as_array().unwrap().iter().map(|p| p["n"].as_str().unwrap()).collect();
    let want: Vec<&str> = s["forPrefix"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(ss::files_for_prefix(&names, "i"), want);
    for c in s["sets"].as_array().unwrap() {
        let tex: Vec<ss::SeasonTex> = c["t"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| ss::SeasonTex {
                name: t["name"].as_str().unwrap().into(),
                width: t["width"].as_u64().unwrap() as u32,
                height: t["height"].as_u64().unwrap() as u32,
            })
            .collect();
        let got = ss::seasonal_record_set(
            c["p"].as_str().unwrap(),
            c["a"].as_u64().unwrap() as u32,
            c["n"].as_u64().unwrap() as usize,
            &tex,
        );
        match got {
            Ok(r) => {
                let names: Vec<&str> = r.iter().map(|t| t.name.as_str()).collect();
                let want: Vec<&str> = c["records"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
                assert_eq!(names, want);
            }
            Err(e) => assert_eq!(e, c["reason"].as_str().unwrap()),
        }
    }
    for z in s["sizes"].as_array().unwrap() {
        let (w, h) = ss::seasonal_billboard_size(z["w"].as_u64().unwrap() as u32, z["h"].as_u64().unwrap() as u32);
        assert_eq!((w, h), (f(&z["out"]["w"]), f(&z["out"]["h"])));
    }
    for m in s["managed"].as_array().unwrap() {
        let season = m["s"].as_i64().unwrap() as i32;
        let want: Vec<u32> = m["a"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!(ss::managed_archives_for_season(season), want.as_slice());
        for (a, p) in [504, 505, 506, 507, 508, 509, 510, 511].iter().zip(m["p"].as_array().unwrap()) {
            assert_eq!(ss::archive_prefix(season, *a), p.as_str());
        }
    }
    let mut helper = ss::SeasonHelper::new();
    let mut deps = Stub { season: 0, log: vec![] };
    for st in s["helper"].as_array().unwrap() {
        deps.season = st["season"].as_i64().unwrap() as i32;
        let r: Value = match st["name"].as_str().unwrap() {
            "apply" | "again" | "summer" => helper.apply(&mut deps, false).into(),
            "month" => helper.on_terrain_or_month(&mut deps).into(),
            "load" => {
                helper.on_load(&mut deps);
                Value::Null
            }
            "travel" => {
                helper.on_post_fast_travel(&mut deps);
                Value::Null
            }
            "terrains" | "terrains2" => helper.on_update_terrains_end(&mut deps).into(),
            _ => helper.tick(&mut deps).map_or(Value::Null, Value::from),
        };
        assert_eq!(r, st["r"], "{}", st["name"]);
        assert_eq!(helper.generation, st["gen"].as_u64().unwrap());
        let log: Vec<String> = deps.log.drain(..).collect();
        let want: Vec<&str> = st["log"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(log, want, "{}", st["name"]);
        for (a, row) in [504, 505, 506, 507, 508, 509, 510].iter().zip(st["look"].as_array().unwrap()) {
            for (r, want) in row.as_array().unwrap().iter().enumerate() {
                assert_eq!(helper.lookup(*a, r).map(|(t, _)| t.name.as_str()), want.as_str());
            }
        }
        for (a, want) in [504, 505, 506, 508].iter().zip(st["manages"].as_array().unwrap()) {
            assert_eq!(helper.manages(*a), want.as_bool().unwrap());
        }
    }
}

#[test]
fn seasons_texture_door_matches_js() {
    let Some(fx) = fixture() else { return };
    let s = &fx["seasons"];
    for k in s["keys"].as_array().unwrap() {
        assert_eq!(ss::seasons_asset_key(k["p"].as_str().unwrap()).as_deref(), k["k"].as_str(), "{k}");
    }
    let stored: Vec<&str> = s["stored"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(ss::seasons_source_names(&stored).len() as u64, s["kept"].as_u64().unwrap());
    let loose = ss::loose_files_for_prefix(&stored, "I");
    assert_eq!(loose.iter().map(|(_, b)| *b).collect::<Vec<_>>(), ["I1.png", "i2.png"]);
}
