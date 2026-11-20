//! Every *.VID and *.FLC/*.CEL plays on a 60 Hz host clock to the same blocks, clip times, frames and end tick as
//! src/ui/videoPlayer.js and src/ui/flcPlayer.js (conformance/assets/video.mjs). Skips without ARENA2 or the fixture;
//! write it with `node conformance/run-all.mjs`.
use dfo_assets::flc::FlcFile;
use dfo_video::{FlcPlayer, VideoPlayer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const STEP_HZ: f64 = 60.0;
const MAX_STEPS: u32 = 20000;
const FLC_LOOP_TICKS: u32 = 600;

fn fixture() -> Option<(PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/video.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

fn read_arena2(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// video.mjs's `playVid`.
fn play_vid(bytes: &[u8]) -> Value {
    let Some(mut p) = VideoPlayer::play(bytes, 0.0, 0.5) else { return json!({ "opened": false }) };
    let (mut trace, mut clips, mut error) = (Vec::<String>::new(), 0u32, Value::Null);
    let mut step = 0;
    while step < MAX_STEPS {
        let t = step as f64 / STEP_HZ;
        let (pos, uploads, eof) = (p.vid.stream_position, p.frames_shown(), p.end_of_file());
        let clip = match p.next(t) {
            Ok(c) => c,
            Err(_) => {
                error = "block".into();
                break;
            }
        };
        let v = &p.vid;
        if v.stream_position != pos || clip.is_some() || p.frames_shown() != uploads || v.end_of_file != eof {
            let mut line = format!("{step}:{}:{}:{}", v.current_block, v.last_block_type, p.next_event_time());
            if let Some(c) = clip {
                line += &format!("|c{}:{}:{}", c.at, c.samples.len(), c.sample_rate);
                if clips % 8 == 0 {
                    let raw: Vec<u8> = c.samples.iter().flat_map(|s| s.to_le_bytes()).collect();
                    line += &format!(":{}", fnv(&raw));
                }
                clips += 1;
            }
            if p.frames_shown() != uploads {
                line += &format!("|u{}", p.frames_shown());
                if (p.frames_shown() - 1) % 8 == 0 {
                    line += &format!(":{}", fnv(&p.vid.frame_buffer));
                }
            }
            trace.push(line);
        }
        if p.should_close(false, true, false) {
            break;
        }
        step += 1;
    }
    json!({
        "steps": step,
        "error": error,
        "clips": clips,
        "uploads": p.frames_shown(),
        "endOfFile": p.end_of_file(),
        "lines": trace.len(),
        "trace": fnv(trace.join("\n").as_bytes()),
        "head": trace.iter().take(12).collect::<Vec<_>>(),
    })
}

/// video.mjs's `playFlc`.
fn play_flc(flc: FlcFile, looping: bool, max_ticks: u32) -> Value {
    let mut p = FlcPlayer::new(flc, looping);
    if !p.start() {
        return json!({ "started": false });
    }
    let (mut trace, mut ended, mut tick) = (Vec::<String>::new(), -1i64, 0);
    while tick < max_ticks {
        let before = p.frames_shown();
        if p.tick(1.0 / STEP_HZ).is_err() {
            trace.push(format!("{tick}:error"));
            break;
        }
        if p.frames_shown() != before {
            trace.push(format!("{tick}:{}:{}", p.flc.current_frame, fnv(p.frame().unwrap())));
        }
        if !p.playing {
            ended = tick as i64;
            break;
        }
        tick += 1;
    }
    json!({ "ended": ended, "ticks": tick, "lines": trace.len(), "trace": fnv(trace.join("\n").as_bytes()),
        "head": trace.iter().take(6).collect::<Vec<_>>() })
}

#[test]
fn players_pace_like_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("no ARENA2 or video fixture, skipped");
        return;
    };
    let mut checked = 0;
    for (name, want) in fx.as_object().unwrap() {
        let up = name.to_uppercase();
        let got = if let Some((file, cut)) = name.split_once('@') {
            let bytes = read_arena2(&arena2, file);
            play_vid(&bytes[..cut.parse::<usize>().unwrap()])
        } else if up.ends_with(".VID") {
            play_vid(&read_arena2(&arena2, name))
        } else {
            let bytes = read_arena2(&arena2, name);
            let load = || FlcFile::load(&bytes, name).ok().flatten();
            match (load(), load()) {
                (Some(a), Some(b)) => {
                    json!({ "once": play_flc(a, false, MAX_STEPS), "looped": play_flc(b, true, FLC_LOOP_TICKS) })
                }
                _ => json!({ "error": true }),
            }
        };
        assert_eq!(&got, want, "{name}");
        checked += 1;
    }
    assert!(checked > 30, "only {checked} videos checked");
}
