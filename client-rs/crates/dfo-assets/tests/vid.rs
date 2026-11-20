//! Every *.VID plays block by block to the same frames, audio lengths and delays as src/formats/vidFile.js
//! (conformance/assets/vid.mjs's `play`).
mod common;
use dfo_assets::vid::{block, VidFile};
use serde_json::{json, Value};

const VID_MAX_BLOCKS: u32 = 20000;

/// vid.mjs's `play`, the same record from the Rust reader.
fn play(bytes: &[u8]) -> Value {
    let mut v = match VidFile::open(bytes) {
        Ok(Some(v)) => v,
        Ok(None) => return json!({ "opened": false }),
        Err(_) => return json!({ "error": "open" }),
    };
    let video_kinds =
        [block::VIDEO_START_FRAME, block::VIDEO_INCREMENTAL_FRAME, block::VIDEO_INCREMENTAL_ROW_OFFSET_FRAME];
    let (mut trace, mut video, mut calls, mut error) = (Vec::new(), 0u32, 0u32, Value::Null);
    while !v.end_of_file && calls < VID_MAX_BLOCKS {
        calls += 1;
        let before = v.current_block;
        if v.read_next_block().is_err() {
            error = "block".into();
            break;
        }
        let audio = v.audio_buffer.map_or(-1, |a| a.len() as i64);
        let mut line =
            format!("{}:{}:{}:{}:{}", v.last_block_type, v.current_block, audio, v.frame_delay, v.last_delay);
        if v.current_block != before && video_kinds.contains(&v.last_block_type) {
            if video % 8 == 0 {
                line += &format!(":{}", common::fnv(&v.frame_buffer));
            }
            video += 1;
        }
        trace.push(line);
    }
    json!({
        "header": v.header,
        "palette": common::fnv(&v.palette),
        "calls": calls,
        "error": error,
        "endOfFile": v.end_of_file,
        "streamPosition": v.stream_position,
        "video": video,
        "last": common::fnv(&v.frame_buffer),
        "trace": common::fnv(trace.join("\n").as_bytes()),
    })
}

#[test]
fn every_vid_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("vid") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    for (key, want) in fx.as_object().unwrap() {
        let (name, cut) =
            key.split_once('@').map_or((key.as_str(), None), |(n, c)| (n, Some(c.parse::<usize>().unwrap())));
        let mut bytes = common::read_arena2(&arena2, name);
        if let Some(n) = cut {
            bytes.truncate(n);
        }
        assert_eq!(&play(&bytes), want, "{key}");
    }
}
