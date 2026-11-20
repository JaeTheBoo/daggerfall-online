//! Every MIDI.BSA song decodes to the same header, tracks and event streams as src/formats/hmiFile.js.
mod common;
use dfo_assets::hmi::{HmiEvent, HmiEventKind, MidiBsaFile};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// One event as text, as conformance/assets/hmi.mjs `eventLine` writes it.
fn event_line(e: &HmiEvent) -> String {
    use HmiEventKind::*;
    let (ty, f) = match &e.kind {
        NoteOn {
            note,
            velocity,
            duration,
        } => ("noteOn", format!("{note} {velocity} {duration}")),
        NoteOff { note, velocity } => ("noteOff", format!("{note} {velocity}")),
        PolyPressure { note, pressure } => ("polyPressure", format!("{note} {pressure}")),
        Controller { controller, value } => ("controller", format!("{controller} {value}")),
        ProgramChange { program } => ("programChange", format!("{program}")),
        ChannelPressure { pressure } => ("channelPressure", format!("{pressure}")),
        PitchBend { value } => ("pitchBend", format!("{value}")),
        Meta { meta_type, data } => ("meta", format!("{meta_type} {}", hex(data))),
        Hmi { subtype, data } => ("hmi", format!("{subtype} {}", hex(data))),
        SysEx { status, data } => ("sysEx", format!("{status} {}", hex(data))),
    };
    let ch = e.channel.map_or("-".to_string(), |c| c.to_string());
    format!("{} {ty} {ch} {f} {}\n", e.tick, e.track)
}

fn hash_events(events: &[HmiEvent]) -> String {
    common::fnv(events.iter().map(event_line).collect::<String>().as_bytes())
}

#[test]
fn every_song_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("hmi") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, dfo_assets::hmi::FILENAME);
    let bsa = MidiBsaFile::new(&bytes).unwrap();
    let want = fx["songs"].as_array().unwrap();
    assert_eq!(bsa.count(), want.len());
    let n = |v: &serde_json::Value| v.as_u64().unwrap();
    for (i, w) in want.iter().enumerate() {
        let name = bsa.song_name(i).unwrap();
        assert_eq!(name, w["name"].as_str().unwrap());
        let s = bsa.song(i).unwrap().unwrap();
        assert_eq!(
            s.header_resolution as u64,
            n(&w["headerResolution"]),
            "{name}"
        );
        assert_eq!(s.beats_per_minute as u64, n(&w["beatsPerMinute"]), "{name}");
        assert_eq!(s.track_count() as u64, n(&w["trackCount"]), "{name}");
        assert_eq!(s.duration_ticks, n(&w["durationTicks"]), "{name}");
        assert_eq!(
            s.seconds_per_tick(),
            w["secondsPerTick"].as_f64().unwrap(),
            "{name}"
        );
        assert_eq!(
            s.microseconds_per_quarter_note() as u64,
            n(&w["microsecondsPerQuarterNote"]),
            "{name}"
        );
        assert_eq!(s.source_name, w["sourceName"].as_str().unwrap(), "{name}");
        assert_eq!(s.events.len() as u64, n(&w["eventCount"]), "{name}");
        assert_eq!(
            hash_events(&s.events),
            w["events"].as_str().unwrap(),
            "{name}"
        );
        for (t, wt) in s.tracks.iter().zip(w["tracks"].as_array().unwrap()) {
            let at = format!("{name} track {}", t.index);
            assert_eq!(t.channel as u64, n(&wt["channel"]), "{at}");
            assert_eq!(t.byte_offset as u64, n(&wt["byteOffset"]), "{at}");
            assert_eq!(t.byte_length as u64, n(&wt["byteLength"]), "{at}");
            assert_eq!(t.data_offset as u64, n(&wt["dataOffset"]), "{at}");
            assert_eq!(
                t.header_event_count as u64,
                n(&wt["headerEventCount"]),
                "{at}"
            );
            assert_eq!(
                common::fnv(&t.header),
                wt["header"].as_str().unwrap(),
                "{at}"
            );
            assert_eq!(
                common::fnv(&t.prologue),
                wt["prologue"].as_str().unwrap(),
                "{at}"
            );
            assert_eq!(
                t.stream_event_count as u64,
                n(&wt["streamEventCount"]),
                "{at}"
            );
            assert_eq!(t.end_tick, n(&wt["endTick"]), "{at}");
            assert_eq!(t.events.len() as u64, n(&wt["eventCount"]), "{at}");
            assert_eq!(
                hash_events(&t.events),
                wt["events"].as_str().unwrap(),
                "{at}"
            );
        }
    }
}
