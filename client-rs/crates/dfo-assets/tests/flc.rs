//! Every *.FLC and *.CEL decodes to the same header, frame headers, frames and palette as src/formats/flcFile.js
//! (conformance/assets/flc.mjs).
mod common;
mod restcommon;
use dfo_assets::flc::FlcFile;
use serde_json::{json, Value};

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn state(f: &FlcFile, ok: Option<Value>) -> Value {
    let mut v = json!({ "frame": common::fnv(&words(&f.frame_buffer)), "palette": common::fnv(&words(&f.palette)), "current": f.current_frame });
    if let Some(ok) = ok {
        v["ok"] = ok;
    }
    v
}

#[test]
fn every_flc_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("flc") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let mut seen = 0;
    for (name, want) in fx.as_object().unwrap() {
        if let Some(n) = name.strip_prefix("gate:") {
            assert_eq!(FlcFile::load(&[], n).unwrap().is_some(), want.as_bool().unwrap());
            continue;
        }
        seen += 1;
        let bytes = common::read_arena2(&arena2, name);
        let mut f = FlcFile::load(&bytes, name).unwrap().unwrap();
        assert_eq!(f.ready_to_play, want["loaded"].as_bool().unwrap(), "{name}");
        restcommon::same_as(name, &f.header, &want["header"]);
        restcommon::same_as(name, &f.frame_headers, &want["frameHeaders"]);
        assert_eq!(f.color_count as u64, want["colorCount"].as_u64().unwrap());
        assert_eq!(f.frame_delay, want["frameDelay"].as_f64().unwrap());
        let mut frames = vec![state(&f, None)];
        for _ in 0..=f.header.num_of_frames {
            let ok = match f.buffer_next_frame(-1) {
                Ok(b) => json!(b),
                Err(_) => json!("error"),
            };
            let done = ok != json!(true);
            frames.push(state(&f, Some(ok)));
            if done {
                break;
            }
        }
        assert_eq!(common::fnv(&words(&f.frame(true))), want["flipped"].as_str().unwrap(), "{name} flipped");
        restcommon::same(name, &Value::Array(frames), &want["frames"]);
    }
    assert_eq!(seen, 19);
}
