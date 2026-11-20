//! The audio logic matches the JS on the cases conformance/assets/audiomix.mjs records from src/systems/audio.js,
//! gmSynth.js, song/songPlayer.js and song/songManager.js; DAGGER.SND decodes to the same samples as `pcm8ToFloat32`.
use std::path::PathBuf;

use dfo_assets::hmi::{HmiEvent, HmiEventKind, MidiBsaFile};
use dfo_audio::mix::*;
use dfo_audio::songs::*;
use dfo_audio::synth::*;
use serde_json::Value;

fn fixture(part: &str) -> Option<Value> {
    dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets")
        .join(format!("{part}.json"));
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-12 * b.abs().max(1.0),
        "{what}: {a} != {b}"
    );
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

#[test]
fn positional_gain_voice_cap_and_ceiling_match() {
    let fx = fixture_or_skip!("audiomix");
    for c in fx["distance"].as_array().unwrap() {
        let r = Rolloff {
            ref_distance: f(&c["refDistance"]),
            max_distance: f(&c["maxDistance"]),
            model: DistanceModel::parse(c["distanceModel"].as_str().unwrap()),
            rolloff_factor: f(&c["rolloffFactor"]),
        };
        close(distance_gain(f(&c["d"]), &r), f(&c["gain"]), &c.to_string());
    }
    for c in fx["voices"].as_array().unwrap() {
        let live: Vec<VoiceLevel> = c["live"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| VoiceLevel {
                level: f(&v["level"]),
                flat: v["flat"].as_bool().unwrap(),
            })
            .collect();
        let (play, steal) = voice_room(
            &live,
            f(&c["level"]),
            REAL_VOICES,
            c["flat"].as_bool().unwrap(),
        );
        assert_eq!(play, c["play"].as_bool().unwrap(), "{c}");
        assert_eq!(
            steal.map_or(-1, |s| s as i64),
            c["steal"].as_i64().unwrap(),
            "{c}"
        );
    }
    let lim = &fx["limiter"];
    for c in lim["amps"].as_array().unwrap() {
        close(limit_amplitude(f(&c["s"])), f(&c["a"]), "limitAmplitude");
    }
    let curve: Vec<f32> = lim["curve"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| f(v) as f32)
        .collect();
    assert_eq!(limiter_curve(17), curve);
    close(limiter_trim(), f(&lim["trim"]), "limiterTrim");
}

#[test]
fn the_fm_bank_matches() {
    let fx = fixture_or_skip!("audiomix");
    let s = &fx["synth"];
    for (i, (hz, (fm, drum))) in s["hz"]
        .as_array()
        .unwrap()
        .iter()
        .zip(
            s["fm"]
                .as_array()
                .unwrap()
                .iter()
                .zip(s["drums"].as_array().unwrap()),
        )
        .enumerate()
    {
        let n = i as i64 - 1;
        close(note_to_hz(n as f64), f(hz), "noteToHz");
        let got = fm_spec(n);
        let want = [
            got.car,
            got.modr,
            got.index,
            got.idx_decay,
            got.attack,
            got.decay,
            got.sustain,
            got.release,
            got.gain,
        ];
        for (k, g) in [
            "car", "mod", "index", "idxDecay", "attack", "decay", "sustain", "release", "gain",
        ]
        .iter()
        .zip(want)
        {
            assert_eq!(g, f(&fm[k]), "fmSpec({n}).{k}");
        }
        assert_eq!(got.program as i64, fm["program"].as_i64().unwrap());
        assert_eq!(got.family, fm["family"].as_str().unwrap());
        let d = percussion_spec(n);
        assert_eq!(d.note as i64, drum["note"].as_i64().unwrap(), "drum {n}");
        assert_eq!(
            d.kind == DrumKind::Noise,
            drum["kind"] == "noise",
            "drum {n}"
        );
        for (g, k) in [
            (d.hz, "hz"),
            (d.attack, "attack"),
            (d.decay, "decay"),
            (d.gain, "gain"),
            (d.drop, "drop"),
        ] {
            assert_eq!(g, f(&drum[k]), "drum {n} {k}");
        }
        assert_eq!(d.key as i64, drum["key"].as_i64().unwrap());
    }
    for c in s["velocity"].as_array().unwrap() {
        close(velocity_gain(f(&c["v"])), f(&c["g"]), "velocityGain");
    }
    for c in s["pan"].as_array().unwrap() {
        close(pan_position(f(&c["v"])), f(&c["p"]), "panPosition");
    }
    for c in s["bend"].as_array().unwrap() {
        close(bend_cents(f(&c["v"])), f(&c["c"]), "bendCents");
    }
    assert_eq!(MUSIC_GAIN, f(&s["musicGain"]));
}

fn event(v: &Value) -> HmiEvent {
    let u = |k: &str| v[k].as_u64().unwrap();
    let kind = match v["type"].as_str().unwrap() {
        "noteOn" => HmiEventKind::NoteOn {
            note: u("note") as u8,
            velocity: u("velocity") as u8,
            duration: u("duration") as u32,
        },
        "noteOff" => HmiEventKind::NoteOff {
            note: u("note") as u8,
            velocity: u("velocity") as u8,
        },
        "programChange" => HmiEventKind::ProgramChange {
            program: u("program") as u8,
        },
        "pitchBend" => HmiEventKind::PitchBend {
            value: u("value") as u16,
        },
        "controller" => HmiEventKind::Controller {
            controller: u("controller") as u8,
            value: u("value") as u8,
        },
        "hmi" => HmiEventKind::Hmi {
            subtype: u("subtype") as u8,
            data: vec![],
        },
        t => panic!("no case for {t}"),
    };
    HmiEvent {
        tick: u("tick"),
        channel: v["channel"].as_u64().map(|c| c as u8),
        track: 0,
        kind,
    }
}

fn sustain_json(m: &std::collections::BTreeMap<u8, Vec<(u64, u64)>>) -> Value {
    Value::Object(
        m.iter()
            .map(|(ch, spans)| {
                (
                    ch.to_string(),
                    spans
                        .iter()
                        .map(|(a, b)| serde_json::json!([a, b]))
                        .collect(),
                )
            })
            .collect(),
    )
}

#[test]
fn the_song_players_scheduling_maths_matches() {
    let fx = fixture_or_skip!("audiomix");
    let s = &fx["scheduling"];
    let events: Vec<HmiEvent> = s["events"].as_array().unwrap().iter().map(event).collect();
    let mut state = fresh_channel_state();
    for w in s["windows"].as_array().unwrap() {
        let got = events_in_window(&events, f(&w["from"]), f(&w["to"]));
        assert_eq!(got.len() as u64, w["count"].as_u64().unwrap());
        let first = if got.is_empty() {
            -1
        } else {
            (got.as_ptr() as usize - events.as_ptr() as usize) as i64
                / std::mem::size_of::<HmiEvent>() as i64
        };
        assert_eq!(first, w["first"].as_i64().unwrap());
        apply_channel_events(&mut state, got);
        for (c, ch) in state.iter().enumerate() {
            let want = &w["state"][c.to_string()];
            assert_eq!(
                ch.program as u64,
                want["program"].as_u64().unwrap(),
                "window {} ch {c}",
                w["from"]
            );
            close(ch.volume, f(&want["volume"]), "volume");
            close(ch.pan, f(&want["pan"]), "pan");
            close(ch.bend, f(&want["bend"]), "bend");
        }
    }
    let sustain = sustain_intervals(&events, 7000);
    assert_eq!(sustain_json(&sustain), s["sustain"]);
    let held: Vec<u64> = events
        .iter()
        .filter_map(|e| match e.kind {
            HmiEventKind::NoteOn { duration, .. } => Some(sustained_duration(
                e.tick,
                duration as u64,
                sustain.get(&e.channel.unwrap()).map(Vec::as_slice),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(serde_json::json!(held), s["held"]);
    for c in s["noteSeconds"].as_array().unwrap() {
        let d = match &c["d"] {
            Value::Null => None,
            Value::String(_) => Some(f64::INFINITY),
            v => Some(f(v)),
        };
        assert_eq!(note_seconds(d), f(&c["s"]), "{c}");
    }
}

#[test]
fn every_songs_pedal_map_matches() {
    let fx = fixture_or_skip!("audiomix");
    let bytes = std::fs::read(
        std::fs::read_dir(dfo_assets::arena2_path().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("MIDI.BSA")
            })
            .unwrap()
            .path(),
    )
    .unwrap();
    let bsa = MidiBsaFile::new(&bytes).unwrap();
    let want = fx["sustain"].as_object().unwrap();
    assert_eq!(want.len(), bsa.count());
    for i in 0..bsa.count() {
        let song = bsa.song(i).unwrap().unwrap();
        let name = bsa.song_name(i).unwrap();
        assert_eq!(
            sustain_json(&sustain_intervals(&song.events, song.duration_ticks)),
            want[name],
            "{name}"
        );
    }
}

fn env_name(e: Environment) -> &'static str {
    use Environment::*;
    match e {
        City => "city",
        Wilderness => "wilderness",
        Castle => "castle",
        DungeonExterior => "dungeonExterior",
        DungeonInterior => "dungeonInterior",
        Graveyard => "graveyard",
        MagesGuild => "magesGuild",
        FighterTrainers => "fighterTrainers",
        Interior => "interior",
        Palace => "palace",
        Shop => "shop",
        Tavern => "tavern",
        TempleGood => "templeGood",
        TempleNeutral => "templeNeutral",
        TempleBad => "templeBad",
    }
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap()
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}
fn names(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect()
}

#[test]
fn playlists_places_and_song_choice_match() {
    let fx = fixture_or_skip!("audiomix");
    let c = &fx["songChoice"];
    for p in c["playlists"].as_array().unwrap() {
        let env = Environment::parse(p["environment"].as_str().unwrap());
        let list = playlist_for_environment(
            env,
            b(&p["arrested"]),
            b(&p["night"]),
            Weather::parse(p["weather"].as_str().unwrap()),
            b(&p["fm"]),
        );
        assert_eq!(list.songs(), names(&p["list"]).as_slice(), "{p}");
    }
    for p in c["picks"].as_array().unwrap() {
        let list = names(&p["list"]);
        // the tables are 'static: find the list by its contents (every case lists one of them)
        let songs = all_playlists()
            .into_iter()
            .map(Playlist::songs)
            .find(|s| *s == list.as_slice())
            .unwrap();
        let pick = match (&p["dungeonKey"], b(&p["tavern"])) {
            (Value::Number(k), _) => Pick::Dungeon(k.as_u64().unwrap() as u32),
            (_, true) => Pick::Tavern,
            _ => Pick::Day,
        };
        let (name, index) = select_song(songs, i(&p["gameDays"]), pick).unwrap();
        assert_eq!(name, p["pick"]["name"].as_str().unwrap(), "{p}");
        assert_eq!(index as i64, i(&p["pick"]["index"]), "{p}");
    }
    for k in c["keys"].as_array().unwrap() {
        assert_eq!(
            dungeon_key(i(&k["unknown2"]), i(&k["region"])) as i64,
            i(&k["key"]),
            "{k}"
        );
    }
    for e in c["environments"].as_array().unwrap() {
        let place = Place {
            inside: b(&e["inside"]),
            inside_dungeon: b(&e["insideDungeon"]),
            inside_dungeon_castle: b(&e["insideDungeonCastle"]),
            in_location_rect: b(&e["inLocationRect"]),
            location_type: i(&e["locationType"]),
            building_type: i(&e["buildingType"]),
            faction_id: i(&e["factionId"]),
        };
        assert_eq!(
            music_environment(&place).map(env_name),
            e["environment"].as_str(),
            "{e}"
        );
    }
    for (fid, t) in c["temples"].as_array().unwrap().iter().enumerate() {
        let got = temple_alignment(fid as i64).map(|a| match a {
            Alignment::Good => "good",
            Alignment::Neutral => "neutral",
            Alignment::Bad => "bad",
        });
        assert_eq!(got, t.as_str(), "faction {fid}");
    }
    for e in c["buildings"].as_array().unwrap() {
        let fid = i(&e["factionId"]);
        let got = environment_for_building(i(&e["buildingType"]), fid, temple_alignment(fid))
            .map(env_name);
        assert_eq!(got, e["environment"].as_str(), "{e}");
    }
}

fn all_playlists() -> Vec<Playlist> {
    use Playlist::*;
    vec![
        Dungeon,
        DungeonFm,
        Sunny,
        SunnyFm,
        Cloudy,
        CloudyFm,
        Overcast,
        OvercastFm,
        Rain,
        RainFm,
        Snow,
        SnowFm,
        TempleGood,
        TempleNeutral,
        TempleBad,
        TempleGoodFm,
        TempleNeutralFm,
        TempleBadFm,
        Tavern,
        TavernFm,
        Night,
        NightFm,
        Castle,
        CastleFm,
        Court,
        CourtFm,
        Shop,
        ShopFm,
        MagesGuild,
        MagesGuildFm,
        Interior,
        InteriorFm,
        Knight,
        KnightFm,
        Palace,
        PalaceFm,
    ]
}

#[test]
fn the_song_manager_walks_the_same_songs() {
    let fx = fixture_or_skip!("audiomix");
    let mut m = SongManager::new(false, Box::new(|| 0.37));
    for (n, s) in fx["manager"].as_array().unwrap().iter().enumerate() {
        let c = &s["ctx"];
        let ctx = MusicContext {
            environment: Environment::parse(c["environment"].as_str().unwrap()).unwrap(),
            weather: Weather::parse(c["weather"].as_str().unwrap()),
            night: b(&c["night"]),
            game_days: i(&c["gameDays"]),
            location_index: i(&c["locationIndex"]),
            arrested: b(&c["arrested"]),
            dungeon_key: c["dungeonKey"].as_u64().map(|k| k as u32),
        };
        m.commands.clear();
        let answer = match s["op"].as_str().unwrap() {
            "next" => {
                m.play_next_song();
                None
            }
            "previous" => {
                m.play_previous_song();
                None
            }
            "toggle" => {
                m.toggle_play();
                None
            }
            _ => m.update(ctx, b(&s["songEnded"])),
        };
        assert_eq!(answer, s["answer"].as_str(), "step {n}");
        assert_eq!(m.current_song, s["current"].as_str(), "step {n}");
        assert_eq!(m.current_song_index as i64, i(&s["index"]), "step {n}");
        let plays: Vec<String> = m
            .commands
            .iter()
            .map(|c| match c {
                MusicCommand::Play(n) => format!("play {n}"),
                MusicCommand::Stop => "stop".into(),
            })
            .collect();
        assert_eq!(serde_json::json!(plays), s["plays"], "step {n}");
    }
}

#[test]
fn dagger_snd_decodes_to_the_js_samples() {
    let fx = fixture_or_skip!("snd");
    let path = std::fs::read_dir(dfo_assets::arena2_path().unwrap())
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("DAGGER.SND")
        })
        .unwrap()
        .path();
    let bytes = std::fs::read(path).unwrap();
    let snd = dfo_assets::snd::SndFile::new(&bytes).unwrap();
    for (n, w) in fx["records"].as_array().unwrap().iter().enumerate() {
        let samples = pcm8_to_f32(snd.sound(n).unwrap().wave_data);
        let raw: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(fnv(&raw), w["samples"].as_str().unwrap(), "#{n}");
    }
}
