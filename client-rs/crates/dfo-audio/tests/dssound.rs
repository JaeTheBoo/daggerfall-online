//! The DRAW/SOUND family's sound side matches the JS on what conformance/assets/dssound.mjs records: the sea and arena
//! songs event for event, the score laws, the made sounds (strided samples and energy, within a tolerance: V8's
//! exp and sin are not libm's), the horse's voices, the lock's tumblers, the animal flats, the MIDI bytes and the
//! Spire's reverb plan.
use std::path::PathBuf;

use dfo_audio::beds::*;
use dfo_audio::crowd::*;
use dfo_audio::cues::{num, Cue};
use dfo_audio::ears::*;
use dfo_audio::eg_reverb::*;
use dfo_audio::horse::*;
use dfo_audio::impact::*;
use dfo_audio::made::Mulberry32;
use dfo_audio::midi_out::*;
use dfo_audio::scores::*;
use dfo_audio::songs::DfRandom;
use serde_json::Value;

fn fixture(part: &str) -> Option<Value> {
    dfo_assets::arena2_path()?;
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

fn fnv(s: &str) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in s.as_bytes() {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn lines(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| s(x).to_string()).collect()
}

/// The synthetic voices dssound.mjs builds.
fn voice(k: usize) -> Vec<f32> {
    let n = 1500 + k * 300;
    (0..n)
        .map(|i| {
            ((i as f64 * 0.031 * (k + 1) as f64).sin() * 0.4 + ((i * 7919 + k * 104729) % 97) as f64 / 97.0 * 0.2 - 0.1)
                as f32
        })
        .collect()
}

fn same_sound(what: &str, x: &[f32], fx: &Value, stride: usize) {
    assert_eq!(x.len() as u64, fx["length"].as_u64().unwrap(), "{what}: length");
    let every = fx["every"].as_array().unwrap();
    let mut worst: f64 = 0.0;
    for (j, e) in every.iter().enumerate() {
        worst = worst.max((x[j * stride] as f64 - f(e)).abs());
    }
    assert!(worst < 2e-4, "{what}: a sample is {worst} off");
    let energy: f64 = x.iter().map(|s| (*s as f64) * (*s as f64)).sum();
    let want = f(&fx["energy"]);
    assert!((energy - want).abs() <= 1e-4 * want.max(1e-9), "{what}: energy {energy} != {want}");
}

#[test]
fn songs_match_event_for_event() {
    let fx = fixture_or_skip!("dssound");
    let mine: Vec<(&str, MadeSong)> = ["calm", "open", "storm", "night", "port", "fight"]
        .into_iter()
        .zip(sea_score_songs())
        .chain(["march", "win"].into_iter().zip(arena_score_songs()))
        .collect();
    for want in fx["songs"].as_array().unwrap() {
        let key = s(&want["key"]);
        let song = &mine.iter().find(|(k, _)| *k == key).unwrap().1;
        let ls: Vec<String> = song.events.iter().map(|e| e.line()).collect();
        assert_eq!(ls.iter().take(24).cloned().collect::<Vec<_>>(), lines(&want["head"]), "{key}: head");
        assert_eq!(ls.len() as u64, want["count"].as_u64().unwrap(), "{key}: count");
        assert_eq!(fnv(&ls.join("\n")), s(&want["hash"]), "{key}: events");
        assert_eq!(song.duration_ticks, want["durationTicks"].as_i64().unwrap(), "{key}");
        assert_eq!(song.beats_per_minute, f(&want["bpm"]), "{key}");
        assert_eq!(song.seconds_per_tick, f(&want["secondsPerTick"]), "{key}");
        assert_eq!(song.seamless, want["seamless"].as_bool().unwrap(), "{key}");
    }
}

#[test]
fn score_laws_and_the_hold_match() {
    let fx = fixture_or_skip!("dssound");
    let mut hold = SeaScore::default();
    for (i, c) in fx["sea"]["cases"].as_array().unwrap().iter().enumerate() {
        let ctx = (!c["ctx"].is_null()).then(|| {
            let x = &c["ctx"];
            SeaCtx {
                sailing: x["sailing"].as_bool().unwrap(),
                aboard: x["aboard"].as_bool().unwrap(),
                fight: x["fight"].as_bool().unwrap(),
                weather: s(&x["weather"]).to_string(),
                night: x["night"].as_bool().unwrap(),
                near_port: x["nearPort"].as_bool().unwrap(),
                way: f(&x["way"]),
            }
        });
        assert_eq!(sea_score_for(ctx.as_ref()), c["law"].as_str(), "case {i}: law");
        assert_eq!(hold.want(ctx.as_ref(), f(&c["now"])), c["held"].as_str(), "case {i}: held");
    }
    for c in fx["sea"]["arena"].as_array().unwrap() {
        let v = if c["v"].is_null() { f64::NAN } else { f(&c["v"]) };
        assert_eq!(arena_score_for(c["phase"].as_str(), v, f(&c["now"])), c["want"].as_str(), "{c}");
    }
}

#[test]
fn made_sounds_match() {
    let fx = fixture_or_skip!("dssound");
    let m = &fx["made"];
    let stride = m["stride"].as_u64().unwrap() as usize;
    let vs: Vec<Vec<f32>> = (0..6).map(voice).collect();
    let voices: Vec<&[f32]> = vs[..5].iter().map(|v| v.as_slice()).collect();
    let arena = synth_arena_sounds(&voices);
    for want in m["arena"].as_array().unwrap() {
        let key = s(&want["key"]);
        let x = &arena.iter().find(|(k, _)| *k == key).unwrap_or_else(|| panic!("{key}")).1;
        same_sound(key, x, want, stride);
    }
    for want in m["beds"].as_array().unwrap() {
        let key = s(&want["key"]);
        let spec = bed_spec(key).unwrap_or_else(|| panic!("{key}"));
        same_sound(key, &bed_samples(spec, spec.rate), want, stride);
    }
    same_sound("wind", &wind_bed_samples(WIND_BED_RATE, 2.0, WIND_BED_SEED, WIND_BED_RMS), &m["wind"], stride);
    same_sound("murmur", &murmur_samples(&voices), &m["town"]["murmur"], stride);
    same_sound("tavern", &tavern_samples(&voices), &m["town"]["tavern"], stride);
    let full = ImpactVoices {
        cast: Some(&vs[0]),
        ignite: Some(&vs[1]),
        burning: Some(&vs[2]),
        splash_large: Some(&vs[3]),
        splash_small_low: Some(&vs[4]),
        lightning_short: Some(&vs[5]),
    };
    let bare = ImpactVoices {
        cast: None,
        ignite: None,
        burning: None,
        splash_large: None,
        splash_small_low: None,
        lightning_short: None,
    };
    for want in m["impact"].as_array().unwrap() {
        let kind = s(&want["kind"]);
        same_sound(kind, &build_impact_sound(kind, &full, IMPACT_SOUND_SEED), &want["full"], stride);
        same_sound(kind, &build_impact_sound(kind, &bare, IMPACT_SOUND_SEED), &want["bare"], stride);
    }
    for c in m["bedGains"].as_array().unwrap() {
        assert_eq!(bed_gain(f(&c["mood"]), f(&c["near"])), f(&c["g"]), "{c}");
    }
    for c in m["windGains"].as_array().unwrap() {
        assert_eq!(wind_gain(f(&c["s"]), f(&c["g"])), f(&c["gain"]), "{c}");
        assert_eq!(wind_pitch_for(f(&c["s"])), f(&c["pitch"]), "{c}");
    }
}

fn gait(name: &str) -> Gait {
    match name {
        "HorseClop" => Gait::Slow,
        "HorseClop2" => Gait::Fast,
        _ => Gait::Cart,
    }
}

#[test]
fn the_horse_says_what_the_js_says() {
    let fx = fixture_or_skip!("dssound");
    for run in fx["horse"]["runs"].as_array().unwrap() {
        let ready = s(&run["ready"]).to_string();
        let has = move |k: &str| {
            ready == "all" || (ready == "some" && k != "horse:spook" && k != "horse:breath-2" && k != "horse:blow-1")
        };
        let mut v = HorseVoice::new();
        let mut d = Mulberry32::new(1234);
        for (i, fr) in run["frames"].as_array().unwrap().iter().enumerate() {
            if fr["mount"].as_bool() == Some(true) {
                v.mount(true);
            }
            let out: Vec<String> = if fr["hush"].as_bool().unwrap() {
                v.hush();
                vec![]
            } else {
                let foes = fr["foes"].as_bool();
                let foes_fn = move || foes.unwrap_or(false);
                let ride = Ride {
                    neigh: fr["neigh"].as_bool().unwrap(),
                    gait: Some(gait(s(&fr["clip"]))),
                    moving: fr["moving"].as_bool().unwrap(),
                    running: fr["running"].as_bool().unwrap(),
                    pitch: f(&fr["pitch"]),
                    paused: fr["paused"].as_bool().unwrap(),
                    breath: fr["breath"].as_f64(),
                    winded: fr["winded"].as_bool().unwrap(),
                    foes_near: foes.map(|_| &foes_fn as &dyn Fn() -> bool),
                    ready: &has,
                };
                v.update(f(&fr["dt"]), &ride, &mut d).iter().map(Cue::line).collect()
            };
            assert_eq!(out, lines(&fr["out"]), "{} frame {i}", s(&run["ready"]));
        }
    }
    for c in fx["horse"]["hooves"].as_array().unwrap() {
        let ready = c["ready"].as_bool().unwrap();
        let kind = c["kind"].as_i64().map(|k| k as i32);
        assert_eq!(hoof_clip_for(gait(s(&c["clip"])), kind, |_| ready).to_string(), s(&c["out"]), "{c}");
    }
}

#[test]
fn the_lock_and_the_animals_match() {
    let fx = fixture_or_skip!("dssound");
    let mut ear = LockEar::default();
    let mut d = Mulberry32::new(19);
    for (i, st) in fx["lock"].as_array().unwrap().iter().enumerate() {
        let out: Vec<String> = st["a"]
            .as_str()
            .and_then(|a| ear.cue(a, st["on"].as_bool().unwrap(), &mut d))
            .iter()
            .map(Cue::line)
            .collect();
        assert_eq!(out, lines(&st["out"]), "lock step {i}");
    }
    let src: Vec<([f64; 3], u32)> = fx["animals"]["src"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let p = a["pos"].as_array().unwrap();
            ([f(&p[0]), f(&p[1]), f(&p[2])], a["sound"].as_u64().unwrap() as u32)
        })
        .collect();
    let mut amb = AnimalAmbience::default();
    let mut rng = DfRandom::srand(1234);
    let mut sources = || src.clone();
    for (i, fr) in fx["animals"]["frames"].as_array().unwrap().iter().enumerate() {
        let e = fr["eye"].as_array().unwrap();
        let out: Vec<String> = amb
            .update(1.0 / 45.0, [f(&e[0]), f(&e[1]), f(&e[2])], &mut sources, &mut rng, 1.0, 1.0)
            .iter()
            .map(Cue::line)
            .collect();
        assert_eq!(out, lines(&fr["out"]), "animal frame {i}");
    }
}

fn midi_event(e: &Value) -> Option<MidiEvent> {
    let ch = e["channel"].as_i64().unwrap() as i32;
    Some(match s(&e["type"]) {
        "noteOn" => MidiEvent::NoteOn { ch, note: f(&e["note"]), velocity: f(&e["velocity"]) },
        "noteOff" => MidiEvent::NoteOff { ch, note: f(&e["note"]), velocity: f(&e["velocity"]) },
        "polyPressure" => MidiEvent::PolyPressure { ch, note: f(&e["note"]), pressure: f(&e["pressure"]) },
        "controller" => MidiEvent::Controller { ch, controller: f(&e["controller"]), value: f(&e["value"]) },
        "programChange" => MidiEvent::ProgramChange { ch, program: f(&e["program"]) },
        "channelPressure" => MidiEvent::ChannelPressure { ch, pressure: f(&e["pressure"]) },
        "pitchBend" => MidiEvent::PitchBend { ch, value: f(&e["value"]) },
        _ => return None,
    })
}

#[test]
fn midi_bytes_volumes_and_picks_match() {
    let fx = fixture_or_skip!("dssound");
    let m = &fx["midi"];
    for c in m["evs"].as_array().unwrap() {
        let e = midi_event(&c["e"]);
        let bytes: Option<Vec<u8>> =
            c["bytes"].as_array().map(|b| b.iter().map(|x| x.as_u64().unwrap() as u8).collect());
        assert_eq!(e.as_ref().and_then(midi_message), bytes, "{c}");
        assert_eq!(e.as_ref().and_then(state_key).as_deref(), c["key"].as_str(), "{c}");
    }
    for c in m["vols"].as_array().unwrap() {
        let sc = if c["sc"].is_null() { f64::NAN } else { f(&c["sc"]) };
        assert_eq!(scaled_volume(f(&c["raw"]), sc) as u64, c["v"].as_u64().unwrap(), "{c}");
    }
    for c in m["picks"].as_array().unwrap() {
        let o: Vec<&str> = c["o"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(next_midi_out(s(&c["cur"]), &o), s(&c["next"]), "{c}");
    }
    let flat = |v: &Value| -> Vec<Vec<u64>> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|m| m.as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect())
            .collect()
    };
    let mine = |ms: &[Vec<u8>]| -> Vec<Vec<u64>> { ms.iter().map(|m| m.iter().map(|b| *b as u64).collect()).collect() };
    assert_eq!(mine(&channel_reset_messages(5)), flat(&m["reset"]));
    assert_eq!(mine(&channel_quiet_messages(5)), flat(&m["quiet"]));
}

#[test]
fn the_spire_reverb_plan_and_zones_match() {
    let fx = fixture_or_skip!("dssound");
    let e = &fx["eg"];
    let sp = &e["spec"];
    let spec = HallSpec {
        frags: sp["frags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| Frag {
                cls: s(&q["cls"]).to_string(),
                x: f(&q["x"]),
                z0: f(&q["z0"]),
                z1: f(&q["z1"]),
                reverb: q["reverb"].as_str().map(String::from),
                hero: q["hero"].as_bool().unwrap_or(false),
            })
            .collect(),
        caves: sp["caves"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| Cave { x: f(&q["x"]), z0: f(&q["z0"]), z1: f(&q["z1"]), half_w: f(&q["halfW"]) })
            .collect(),
        heroes: sp["heroes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| {
                let b: Vec<f64> = q["box"].as_array().unwrap().iter().map(f).collect();
                Hero { f: q["f"].as_u64().unwrap() as usize, bx: [b[0], b[1], b[2], b[3], b[4], b[5]] }
            })
            .collect(),
    };
    let plan = eg_hall_reverb(&spec);
    assert_eq!(plan.base, s(&e["plan"]["base"]));
    assert_eq!(plan.second, e["plan"]["second"].as_str());
    let zones = e["plan"]["zones"].as_array().unwrap();
    assert_eq!(plan.zones.len(), zones.len());
    for (z, w) in plan.zones.iter().zip(zones) {
        assert_eq!(
            (z.x, z.half, z.z0, z.z1, z.preset),
            (f(&w["x"]), f(&w["half"]), f(&w["z0"]), f(&w["z1"]), s(&w["preset"]))
        );
    }
    let mut cur = None;
    for w in e["walk"].as_array().unwrap() {
        cur = eg_reverb_zone_at(&plan.zones, f(&w["x"]), f(&w["z"]), cur, EG_REVERB_HYST_M);
        let want = w["cur"].as_i64().unwrap();
        assert_eq!(cur.map_or(-1, |c| c as i64), want, "{w}");
    }
}

#[test]
fn num_prints_as_the_traces_do() {
    assert_eq!(num(1.0 / 3.0), "0.333333");
}

#[test]
fn immersive_footsteps_walk_as_the_js() {
    use dfo_audio::immersive::{Frame, ImmersiveFootsteps, Settings};
    let fx = fixture_or_skip!("dssound");
    for run in fx["immersive"].as_array().unwrap() {
        let st = &run["settings"];
        let q = run["quality"].as_i64().unwrap() as i32;
        let settings = Settings {
            enabled: st["Enabled"].as_bool().unwrap(),
            quality: q,
            allow_footsteps: st["AllowFootstepSounds"].as_bool().unwrap(),
            footstep_volume: f(&st["FootstepVolumeMulti"]),
            footstep_frequency: f(&st["FootstepFrequency"]),
            allow_sway: st["AllowArmorSwaySounds"].as_bool().unwrap(),
            sway_volume: f(&st["ArmorSwayVolumeMulti"]),
            sway_frequency: f(&st["ArmorSwayFrequency"]),
            compat_warnings: st["AllowCompatibilityWarnings"].as_bool().unwrap(),
        };
        let mut fx = ImmersiveFootsteps::new(settings);
        let mut d = Mulberry32::new(4242 + q as u32);
        let mut worn = [None; 7];
        for step in run["steps"].as_array().unwrap() {
            let i = step["i"].as_u64().unwrap();
            if let Some(w) = step["worn"].as_array() {
                for (k, v) in w.iter().enumerate() {
                    worn[k] = v.as_i64().map(|x| x as i32);
                }
            }
            for c in step["calls"].as_array().unwrap() {
                match s(&c["t"]) {
                    "interior" => {
                        let mats: Vec<&str> = c["materials"].as_array().unwrap().iter().map(s).collect();
                        fx.on_transition_interior(c["b"].as_i64().unwrap() as i32, &mats);
                    }
                    "dungeon" => fx.on_transition_dungeon_interior(),
                    "exterior" => fx.on_transition_exterior(),
                    _ => fx.refresh_equipment(worn),
                }
            }
            let m = &step["m"];
            let p = m["pos"].as_array().unwrap();
            let frame = Frame {
                paused: m["paused"].as_bool().unwrap(),
                grounded: m["grounded"].as_bool().unwrap(),
                standing_still: m["standingStill"].as_bool().unwrap(),
                running: m["isRunning"].as_bool().unwrap(),
                slow: m["movingLessThanHalfSpeed"].as_bool().unwrap(),
                riding: s(&m["transportMode"]) != "Foot",
                swimming: m["swimming"].as_bool().unwrap(),
                pos: [f(&p[0]), f(&p[1]), f(&p[2])],
                inside: m["inside"].as_bool().unwrap(),
                in_dungeon: m["inDungeon"].as_bool().unwrap(),
                centre_y: f(&m["centreY"]),
                water_surface_y: m["waterSurfaceY"].as_f64(),
                season: m["season"].as_i64().map(|x| x as i32),
                climate: m["climateIndex"].as_i64().map(|x| x as i32),
                tile: m["tileMapIndex"].as_i64().map(|x| x as i32),
                water_walking: m["waterWalking"].as_bool().unwrap(),
                worn: Some(worn),
                deck: m["deck"].as_bool().unwrap(),
                on_static_geometry: m["onStaticGeometry"].as_bool().unwrap(),
            };
            let mut out: Vec<String> = fx.update(f(&step["dt"]), &frame, &mut d).iter().map(Cue::line).collect();
            if i == 0 {
                fx.loaded(q);
            }
            if let Some(fall) = step["fall"].as_array() {
                let got = [fx.apply_player_fall_damage(), fx.hard_fall_alert(), fx.play_large_splash()];
                for (g, w) in got.iter().zip(fall) {
                    assert_eq!(g.is_some(), w.as_bool().unwrap(), "q{q} step {i}: a landing");
                }
                out.extend(got.iter().flatten().map(Cue::line));
            }
            assert_eq!(out, lines(&step["out"]), "q{q} step {i}");
        }
    }
}

#[test]
fn better_footsteps_step_as_the_js() {
    use dfo_audio::better_ambience::{BetterFootsteps, Frame, Settings};
    let fx = fixture_or_skip!("dssound");
    let b = &fx["betterFootsteps"];
    let present: std::collections::HashSet<&str> = b["present"].as_array().unwrap().iter().map(s).collect();
    let mut bf = BetterFootsteps::default();
    bf.apply_footsteps(&|n| present.contains(n));
    let settings = Settings {
        footstep_volume: f(&b["settings"]["footstepVolume"]),
        armor_volume: f(&b["settings"]["armorVolume"]),
        ..Settings::default()
    };
    bf.load_settings(&settings);
    let snow_free = |c: i32| c == 225 || c == 229;
    let mut d = Mulberry32::new(606);
    for (i, st) in b["steps"].as_array().unwrap().iter().enumerate() {
        let m = &st["m"];
        let p = m["pos"].as_array().unwrap();
        let a = st["armor"].as_array().unwrap();
        let frame = Frame {
            load_in_progress: m["loadInProgress"].as_bool().unwrap(),
            winter: m["winter"].as_bool().unwrap(),
            climate: m["climateIndex"].as_i64().unwrap() as i32,
            inside: m["inside"].as_bool().unwrap(),
            in_building: m["inBuilding"].as_bool().unwrap(),
            in_dungeon: m["inDungeon"].as_bool().unwrap(),
            on_exterior_water: m["onExteriorWater"].as_bool().unwrap(),
            on_exterior_path: m["onExteriorPath"].as_bool().unwrap(),
            on_static_geometry: m["onStaticGeometry"].as_bool().unwrap(),
            water_surface_y: m["waterSurfaceY"].as_f64(),
            centre_y: f(&m["centreY"]),
            swimming: m["swimming"].as_bool().unwrap(),
            motor_swimming: m["motorSwimming"].as_bool().unwrap(),
            levitating: m["levitating"].as_bool().unwrap(),
            on_foot: m["onFoot"].as_bool(),
            on_exterior_water_any: m["onExteriorWaterAny"].as_bool().unwrap(),
            grounded: m["grounded"].as_bool().unwrap(),
            standing_still: m["standingStill"].as_bool().unwrap(),
            running: m["isRunning"].as_bool().unwrap(),
            slow: m["movingLessThanHalfSpeed"].as_bool().unwrap(),
            pos: [f(&p[0]), f(&p[1]), f(&p[2])],
            armor: (a[0].as_i64().map(|x| x as i32), a[1].as_i64().map(|x| x as i32)),
            paused: false,
        };
        if st["rebase"].as_bool().unwrap() {
            bf.rebase();
        }
        let out: Vec<String> = bf.update(&frame, &snow_free, &mut d).iter().map(Cue::line).collect();
        assert_eq!(out, lines(&st["out"]), "step {i}");
        assert_eq!(bf.current.name(), s(&st["list"]), "step {i}");
    }
}

#[test]
fn the_gathering_ear_hears_as_the_js() {
    use dfo_audio::gather::{Act, ActState, GatherEar};
    const SAYS: [&str; 9] = ["fall", "logs", "rubble", "clean", "haul", "rank", "chop", "creak", "nothing"];
    let fx = fixture_or_skip!("dssound");
    let mut ear = GatherEar::default();
    let mut d = Mulberry32::new(515);
    let p3 = |v: &Value| v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]);
    let mask = |l: String| match l.find(" voice=") {
        Some(k) => format!("{} voice=*", &l[..k]),
        None if l.starts_with("hush ") => "hush".to_string(),
        None => l,
    };
    for fr in fx["gather"].as_array().unwrap() {
        let i = fr["i"].as_u64().unwrap();
        let on = fr["on"].as_bool().unwrap();
        let mut out = vec![];
        for c in fr["calls"].as_array().unwrap() {
            if s(&c["t"]) == "stop" {
                ear.stop(None);
            }
        }
        let st = fr["act"].as_object().map(|a| {
            let x = &a["state"];
            (
                a["id"].as_u64().unwrap(),
                f(&a["landsIn"]),
                ActState {
                    kind: s(&x["kind"]).into(),
                    chops: x["chops"].as_i64().unwrap(),
                    last: s(&x["last"]).into(),
                    creaked: x["creaked"].as_bool().unwrap(),
                    done: x["done"].as_bool().unwrap(),
                    strikes: x["strikes"].as_i64().unwrap(),
                    bruised: x["bruised"].as_bool().unwrap(),
                    spot: x["spot"].as_i64().unwrap(),
                    hits: x["hits"].as_array().unwrap().iter().map(|h| h.as_bool().unwrap()).collect(),
                    gentle: x["gentle"].as_bool().unwrap(),
                    tracing: x["tracing"].as_bool().unwrap(),
                    reached: x["reached"].as_i64().unwrap(),
                    points: x["points"].as_u64().map(|n| n as usize),
                    slips: x["slips"].as_i64().unwrap(),
                    phase: s(&x["phase"]).into(),
                    cancelled: x["cancelled"].as_bool().unwrap(),
                    throw_m: f(&x["throwM"]),
                    weight: f(&x["weight"]),
                    band_at: f(&x["bandAt"]),
                    band_w: f(&x["bandW"]),
                    landed: x["landed"].as_i64().unwrap(),
                },
            )
        });
        let act = st.as_ref().map(|(id, lands_in, state)| Act { id: *id, state, lands_in: *lands_in });
        out.extend(ear.frame(f(&fr["dt"]), act, p3(&fr["at"]), p3(&fr["eye"]), on, &mut d));
        for c in fr["calls"].as_array().unwrap() {
            match s(&c["t"]) {
                "say" => {
                    let name = SAYS.iter().find(|n| **n == s(&c["name"])).unwrap();
                    let of = c["of"].as_u64().map(|id| (id, st.as_ref().unwrap().1));
                    out.extend(ear.say(
                        name,
                        p3(&c["at"]),
                        f(&c["delay"]),
                        of,
                        c["voice"].as_str().map(String::from),
                        on,
                        &mut d,
                    ));
                }
                "hush" => out.extend(ear.hush(s(&c["voice"]))),
                "rebase" => ear.rebase(p3(&c["offset"]).unwrap()),
                _ => {}
            }
        }
        let got: Vec<String> = out.iter().map(Cue::line).map(mask).collect();
        assert_eq!(got, lines(&fr["out"]), "frame {i}");
    }
}

#[test]
fn the_sea_and_the_land_sound_as_the_js() {
    use dfo_audio::scape::{SeaAir, SeaFrame, WorldAir, WorldFrame};
    let fx = fixture_or_skip!("dssound");
    let p3 = |v: &Value| v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]);
    let mut ensure = |_: &str| true;
    let mut sea = SeaAir::new();
    let mut d = Mulberry32::new(901);
    for (i, fr) in fx["scapes"]["sea"].as_array().unwrap().iter().enumerate() {
        let out = if fr["stop"].as_bool().unwrap() {
            sea.stop()
        } else {
            let x = &fr["s"];
            let frame = SeaFrame {
                ear: p3(&x["ear"]).unwrap(),
                fwd: p3(&x["fwd"]).unwrap(),
                bow: p3(&x["bow"]),
                way: f(&x["way"]),
                wind: f(&x["wind"]),
                gust: f(&x["gust"]),
                weather: s(&x["weather"]).into(),
                night: x["night"].as_bool().unwrap(),
                near_land: x["nearLand"].as_bool().unwrap(),
                minute: x["minute"].as_f64(),
                paused: x["paused"].as_bool().unwrap(),
            };
            sea.frame(f(&fr["dt"]), &frame, &mut ensure, &mut d)
        };
        assert_eq!(out.iter().map(Cue::line).collect::<Vec<_>>(), lines(&fr["out"]), "sea frame {i}");
    }
    let mut world = WorldAir::default();
    let mut d = Mulberry32::new(903);
    for (i, fr) in fx["scapes"]["world"].as_array().unwrap().iter().enumerate() {
        let out = if fr["stop"].as_bool().unwrap() {
            world.stop()
        } else {
            let x = &fr["w"];
            let list = |v: &Value| v.as_array().unwrap().iter().map(|p| p3(p).unwrap()).collect::<Vec<_>>();
            let shore = x["shore"].as_object().map(|sh| {
                let dir = sh["dir"].as_array().map(|a| [f(&a[0]), f(&a[1])]);
                (f(&sh["dist"]), dir, sh.get("at").and_then(p3))
            });
            let frame = WorldFrame {
                ear: p3(&x["ear"]).unwrap(),
                climate: x["climate"].as_i64().unwrap() as i32,
                night: x["night"].as_bool().unwrap(),
                hour: f(&x["hour"]),
                weather: s(&x["weather"]).into(),
                wind: f(&x["wind"]),
                winter: x["winter"].as_bool().unwrap(),
                in_town: x["inTown"].as_bool().unwrap(),
                town_blocks: f(&x["townBlocks"]),
                shore,
                smithies: list(&x["smithies"]),
                taverns: list(&x["taverns"]),
                paused: x["paused"].as_bool().unwrap(),
            };
            world.frame(f(&fr["dt"]), &frame, &mut ensure, &mut d)
        };
        assert_eq!(out.iter().map(Cue::line).collect::<Vec<_>>(), lines(&fr["out"]), "world frame {i}");
    }
}

#[test]
fn the_crowd_and_the_wind_loop_as_the_js() {
    let fx = fixture_or_skip!("dssound");
    let mut crowd = ArenaSound::default();
    let mut d = Mulberry32::new(333);
    for (i, fr) in fx["loops"]["arena"].as_array().unwrap().iter().enumerate() {
        crowd.made = fr["made"].as_bool().unwrap();
        let list: Vec<CrowdCue> =
            fr["list"].as_array().unwrap().iter().map(|c| CrowdCue { s: s(&c["s"]), v: f(&c["v"]) }).collect();
        let near = f(&fr["near"]);
        let mut out: Vec<String> = crowd.cue(&list, near, &mut d).iter().map(Cue::line).collect();
        match crowd.bed(f(&fr["mood"]), near) {
            Some(BedCue::Start(g)) => out.extend([format!("loop {KEY_BED} {}", num(0.0)), format!("vol {}", num(g))]),
            Some(BedCue::Volume(g)) => out.push(format!("vol {}", num(g))),
            Some(BedCue::FadeStop) => out.push(format!("fadeStop {}", num(0.4))),
            None => {}
        }
        assert_eq!(out, lines(&fr["out"]), "arena frame {i}");
    }
    let mut wind = WindAudio::default();
    for (i, fr) in fx["loops"]["wind"].as_array().unwrap().iter().enumerate() {
        let wd = fr["wd"].as_object().map(|w| (w["on"].as_bool().unwrap(), f(&w["strength01"]), f(&w["gust"])));
        let out: Vec<String> = match wind.update(wd, f(&fr["dt"]), fr["on"].as_bool().unwrap()) {
            Some(WindCue::Start { gain, pitch }) => {
                vec![format!("loop {WIND_BED_KEY} {}", num(gain)), format!("pitch {}", num(pitch))]
            }
            Some(WindCue::Set { gain, pitch }) => vec![format!("vol {}", num(gain)), format!("pitch {}", num(pitch))],
            Some(WindCue::Stop) => vec!["stop".into()],
            None => vec![],
        };
        assert_eq!(out, lines(&fr["out"]), "wind frame {i}");
        assert_eq!(wind.gain, f(&fr["gain"]), "wind frame {i}");
    }
}
