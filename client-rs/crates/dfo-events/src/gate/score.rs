//! The court's score: its four songs, made note by note in the shape the song player plays, and the law of which one
//! sounds. Ports `src/systems/gate/gateScore.js`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::js::{round, JsMath};

/// The HMI clock: ticks a quarter note.
pub const SCORE_TPQ: f64 = 60.0;
/// The songs' names.
pub const GATE_SONG_WAR1: &str = "GATEWAR1.HMI";
pub const GATE_SONG_WAR2: &str = "GATEWAR2.HMI";
pub const GATE_SONG_WAR3: &str = "GATEWAR3.HMI";
pub const GATE_SONG_FELL: &str = "GATEFELL.HMI";
/// The law's answer when the court wants nothing sounding.
pub const SCORE_SILENCE: &str = "silence";
pub const SCORE_WRATH_WARN_MS: f64 = 60000.0;
pub const SCORE_STING_MS: f64 = 12500.0;
pub const SCORE_STING_LEAD_MS: f64 = 1560.0;

const VOICES: [&str; 10] = ["ostinato", "bass", "strings", "brass", "choir", "organ", "timpani", "hit", "bells", "kit"];
/// `SCORE_PROGRAMS`, by voice (the kit has none).
pub const SCORE_PROGRAMS: [(&str, u8); 9] = [
    ("ostinato", 57),
    ("bass", 32),
    ("strings", 48),
    ("brass", 61),
    ("choir", 52),
    ("organ", 19),
    ("timpani", 47),
    ("hit", 55),
    ("bells", 14),
];
/// `SCORE_CHANNELS`: a voice's channel, the kit on 9.
pub fn score_channel(voice: &str) -> Option<u8> {
    VOICES.iter().position(|v| *v == voice).map(|i| i as u8)
}
const MIX: [(&str, u8, u8); 9] = [
    ("ostinato", 116, 50),
    ("bass", 98, 64),
    ("strings", 108, 80),
    ("brass", 122, 60),
    ("choir", 114, 70),
    ("organ", 86, 64),
    ("timpani", 112, 64),
    ("hit", 110, 64),
    ("bells", 96, 76),
];
const KIT_LEVEL: u8 = 114;
/// `SCORE_LEVEL`: each song over the player's own level.
pub const SCORE_LEVEL: [(&str, f64); 4] = [("war1", 1.42), ("war2", 1.6), ("war3", 1.64), ("fell", 1.7)];

/// A song's press (src/systems/song/songPlayer.js songPress).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    pub threshold: f64,
    pub knee: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
    pub ceiling: f64,
    pub out: f64,
}
const PRESS: Press =
    Press { threshold: -18.0, knee: 12.0, ratio: 4.0, attack: 0.003, release: 0.25, ceiling: -1.0, out: 0.0 };
/// `SCORE_PRESS`.
pub const SCORE_PRESS: [(&str, Press); 4] = [
    ("war1", Press { out: 5.2, ..PRESS }),
    ("war2", Press { out: 5.0, ..PRESS }),
    ("war3", Press { out: 5.8, ..PRESS }),
    ("fell", Press { out: 5.6, ..PRESS }),
];
fn kit(key: &str) -> i64 {
    match key {
        "kick" => 36,
        "snare" => 38,
        "lowTom" => 41,
        "highFloorTom" => 43,
        "tom" => 45,
        "lowMidTom" => 47,
        "hiMidTom" => 48,
        "crash" => 49,
        "chinese" => 52,
        _ => 87, // surdo
    }
}

/// `midiNote`: a note by name, `D4` 62 (C4 middle C); `None` for no note.
pub fn midi_note(name: &str) -> Option<i64> {
    let b = name.as_bytes();
    let letter = *b.first()?;
    let pc: i64 = match letter {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let (acc, rest) = match b.get(1) {
        Some(b'#') => (1, &name[2..]),
        Some(b'b') => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    let pitch = pc + acc;
    // PITCH has no Cb, B#, E# or Fb: the JS refuses them.
    if matches!((letter, acc), (b'C', -1) | (b'B', 1) | (b'E', 1) | (b'F', -1)) {
        return None;
    }
    let oct: i64 = match rest.as_bytes() {
        [d] if d.is_ascii_digit() => i64::from(d - b'0'),
        [b'-', d] if d.is_ascii_digit() => -i64::from(d - b'0'),
        _ => return None,
    };
    Some(12 * (oct + 1) + pitch)
}
fn n(name: &str) -> i64 {
    midi_note(name).unwrap_or(0)
}

/// One event of a song.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ev {
    NoteOn { tick: i64, channel: u8, note: i64, velocity: i64, duration: i64 },
    ProgramChange { tick: i64, channel: u8, program: u8 },
    Controller { tick: i64, channel: u8, controller: u8, value: u8 },
}
impl Ev {
    pub fn tick(&self) -> i64 {
        match self {
            Ev::NoteOn { tick, .. } | Ev::ProgramChange { tick, .. } | Ev::Controller { tick, .. } => *tick,
        }
    }
    fn rank(&self) -> u8 {
        u8::from(matches!(self, Ev::NoteOn { .. }))
    }
}

/// A song in the shape the player plays (src/formats/hmiFile.js HmiFile).
#[derive(Debug, Clone, PartialEq)]
pub struct Song {
    pub name: &'static str,
    pub press: Press,
    pub beats_per_minute: f64,
    pub seconds_per_tick: f64,
    pub events: Vec<Ev>,
    pub duration_ticks: f64,
    pub seamless: bool,
    pub level: f64,
}

struct Writer {
    events: Vec<Ev>,
    struck: HashMap<i64, usize>,
}
impl Writer {
    fn note(&mut self, voice: &str, bar: f64, beat: f64, beats: f64, note: i64, velocity: f64) {
        let at = round((bar * 4.0 + beat) * SCORE_TPQ) as i64;
        let channel = score_channel(voice).unwrap_or(0);
        let v = 1f64.js_max(127f64.js_min(round(velocity))) as i64;
        let duration = 1f64.js_max(round(beats * SCORE_TPQ)) as i64;
        let key = (at * 16 + i64::from(channel)) * 128 + note;
        if let Some(&i) = self.struck.get(&key) {
            if let Ev::NoteOn { velocity: ref mut pv, duration: ref mut pd, .. } = self.events[i] {
                *pv = (*pv).max(v);
                *pd = (*pd).max(duration);
            }
            return;
        }
        self.struck.insert(key, self.events.len());
        self.events.push(Ev::NoteOn { tick: at, channel, note, velocity: v, duration });
    }
    fn nn(&mut self, voice: &str, bar: f64, beat: f64, beats: f64, name: &str, velocity: f64) {
        self.note(voice, bar, beat, beats, n(name), velocity);
    }
    fn hit(&mut self, key: &str, bar: f64, beat: f64, velocity: f64) {
        self.note("kit", bar, beat, 0.25, kit(key), velocity);
    }
}

fn make_song(name: &'static str, bpm: f64, bars: f64, write: impl FnOnce(&mut Writer), key: &str) -> Song {
    let mut w = Writer { events: Vec::new(), struck: HashMap::new() };
    write(&mut w);
    let mut events = w.events;
    for (voice, level, pan) in MIX {
        let channel = score_channel(voice).unwrap_or(0);
        let program = SCORE_PROGRAMS.iter().find(|p| p.0 == voice).map_or(0, |p| p.1);
        events.push(Ev::ProgramChange { tick: 0, channel, program });
        events.push(Ev::Controller { tick: 0, channel, controller: 7, value: level });
        events.push(Ev::Controller { tick: 0, channel, controller: 10, value: pan });
    }
    events.push(Ev::Controller { tick: 0, channel: 9, controller: 7, value: KIT_LEVEL });
    events.sort_by(|a, b| a.tick().cmp(&b.tick()).then(a.rank().cmp(&b.rank())));
    Song {
        name,
        press: SCORE_PRESS.iter().find(|p| p.0 == key).map_or(PRESS, |p| p.1),
        beats_per_minute: bpm,
        seconds_per_tick: 60.0 / (bpm * SCORE_TPQ),
        events,
        duration_ticks: bars * 4.0 * SCORE_TPQ,
        seamless: true,
        level: SCORE_LEVEL.iter().find(|p| p.0 == key).map_or(1.0, |p| p.1),
    }
}

struct Chord {
    bass: &'static str,
    timp: &'static str,
    pad: [&'static str; 3],
    str_: [&'static str; 3],
    choir: [&'static str; 3],
    ost: [&'static str; 8],
    stab: [&'static str; 3],
}
fn chord(name: &str) -> &'static Chord {
    const DM: Chord = Chord {
        bass: "D2",
        timp: "D2",
        pad: ["D3", "A3", "D4"],
        str_: ["D4", "F4", "A4"],
        choir: ["D3", "A3", "F4"],
        ost: ["D3", "D3", "D3", "D3", "D3", "D3", "Bb2", "A2"],
        stab: ["D3", "A3", "D4"],
    };
    const BBM: Chord = Chord {
        bass: "Bb1",
        timp: "F2",
        pad: ["Bb2", "F3", "Bb3"],
        str_: ["Db4", "F4", "Bb4"],
        choir: ["Bb2", "F3", "Db4"],
        ost: ["Bb2", "Bb2", "Bb2", "Bb2", "Bb2", "Bb2", "C3", "Db3"],
        stab: ["Bb2", "F3", "Bb3"],
    };
    const GM: Chord = Chord {
        bass: "G1",
        timp: "G2",
        pad: ["G2", "D3", "G3"],
        str_: ["D4", "G4", "Bb4"],
        choir: ["G2", "D3", "Bb3"],
        ost: ["G2", "G2", "G2", "G2", "G2", "G2", "Eb3", "D3"],
        stab: ["G2", "D3", "G3"],
    };
    const A: Chord = Chord {
        bass: "A1",
        timp: "A2",
        pad: ["A2", "E3", "A3"],
        str_: ["C#4", "E4", "A4"],
        choir: ["A2", "E3", "C#4"],
        ost: ["A2", "A2", "A2", "A2", "A2", "A2", "F3", "E3"],
        stab: ["A2", "E3", "A3"],
    };
    const EB: Chord = Chord {
        bass: "Eb2",
        timp: "Bb2",
        pad: ["Eb3", "Bb3", "Eb4"],
        str_: ["Eb4", "G4", "Bb4"],
        choir: ["Eb3", "Bb3", "G4"],
        ost: ["Eb3", "Eb3", "Eb3", "Eb3", "Eb3", "Eb3", "B2", "Bb2"],
        stab: ["Eb3", "Bb3", "Eb4"],
    };
    // D major has no strings voicing in the JS; the fall never asks for it.
    const D: Chord = Chord {
        bass: "D2",
        timp: "D2",
        pad: ["D3", "F#3", "A3"],
        str_: ["D3", "F#3", "A3"],
        choir: ["A3", "D4", "F#4"],
        ost: ["D3", "D3", "A3", "D3", "B3", "D3", "A3", "F#3"],
        stab: ["D4", "F#4", "A4"],
    };
    match name {
        "Dm" => &DM,
        "Bbm" => &BBM,
        "Gm" => &GM,
        "A" => &A,
        "Eb" => &EB,
        _ => &D,
    }
}
const WAR_A: [&str; 8] = ["Dm", "Bbm", "Dm", "Bbm", "Gm", "Dm", "A", "A"];
const WAR_C: [&str; 8] = ["Dm", "Eb", "Dm", "Eb", "Bbm", "Gm", "A", "A"];
type Theme = [&'static [(&'static str, f64)]; 8];
const THEME_A: Theme = [
    &[("D4", 2.0), ("C#4", 0.5), ("D4", 0.5), ("A3", 1.0)],
    &[("Db4", 2.0), ("C4", 0.5), ("Bb3", 0.5), ("F3", 1.0)],
    &[("A4", 2.0), ("Bb4", 0.5), ("A4", 0.5), ("E4", 1.0)],
    &[("F4", 2.0), ("Db4", 1.0), ("Bb3", 1.0)],
    &[("G4", 1.5), ("F4", 0.5), ("Eb4", 1.0), ("D4", 1.0)],
    &[("F4", 1.0), ("E4", 1.0), ("D4", 1.0), ("C#4", 1.0)],
    &[("D4", 1.5), ("C#4", 0.5), ("E4", 1.0), ("F4", 1.0)],
    &[("E4", 2.0), ("Bb3", 1.0), ("A3", 1.0)],
];
const THEME_B: Theme = [
    &[("A4", 0.75), ("A4", 0.25), ("A4", 1.0), ("Bb4", 1.0), ("A4", 1.0)],
    &[("Db5", 0.75), ("C5", 0.25), ("Bb4", 1.0), ("F4", 2.0)],
    &[("A4", 0.75), ("A4", 0.25), ("A4", 1.0), ("D5", 1.0), ("C#5", 1.0)],
    &[("Db5", 2.0), ("F4", 1.0), ("Bb4", 1.0)],
    &[("G4", 0.75), ("G4", 0.25), ("Bb4", 1.0), ("D5", 1.0), ("Eb5", 1.0)],
    &[("D5", 1.5), ("C#5", 0.5), ("D5", 1.0), ("A4", 1.0)],
    &[("E5", 0.75), ("E5", 0.25), ("F5", 1.0), ("E5", 1.0), ("C#5", 1.0)],
    &[("A4", 2.0), ("Bb4", 1.0), ("A4", 1.0)],
];
const THEME_C: Theme = [
    &[("D5", 0.5), ("D5", 0.5), ("D5", 0.5), ("Eb5", 0.5), ("D5", 1.0), ("A4", 1.0)],
    &[("Eb5", 1.0), ("D5", 0.5), ("Eb5", 0.5), ("G5", 1.0), ("Bb4", 1.0)],
    &[("F5", 0.5), ("F5", 0.5), ("E5", 0.5), ("F5", 0.5), ("D5", 1.0), ("A4", 1.0)],
    &[("G5", 1.0), ("Eb5", 1.0), ("Bb4", 1.0), ("G4", 1.0)],
    &[("Db5", 1.0), ("F5", 1.0), ("Db5", 1.0), ("Bb4", 1.0)],
    &[("G4", 0.5), ("Bb4", 0.5), ("D5", 0.5), ("G5", 0.5), ("F5", 1.0), ("Eb5", 1.0)],
    &[("E5", 1.0), ("F5", 1.0), ("E5", 1.0), ("C#5", 1.0)],
    &[("A4", 2.0), ("Bb4", 0.5), ("A4", 0.5), ("G#4", 0.5), ("A4", 0.5)],
];
const ACCENT8: [bool; 8] = [true, false, false, true, false, false, true, false];

struct Under {
    pads: bool,
    strings: bool,
    choir: bool,
    organ: f64,
    busy: bool,
    drive: Option<f64>,
    vel: f64,
}
const UNDER: Under = Under { pads: true, strings: false, choir: false, organ: 1.0, busy: false, drive: None, vel: 1.0 };

fn under_bar(w: &mut Writer, bar: f64, name: &str, o: Under) {
    let c = chord(name);
    let from = o.drive.unwrap_or(if o.busy { 3.0 } else { 4.0 });
    for (i, nm) in c.ost.iter().enumerate() {
        if (i as f64) * 0.5 < from {
            w.nn("ostinato", bar, i as f64 * 0.5, 0.4, nm, (if ACCENT8[i] { 108.0 } else { 80.0 }) * o.vel);
        }
    }
    let mut s = (from * 4.0) as usize;
    while s < 16 {
        let nm = if s >= 14 { c.ost[s - 8] } else { c.ost[0] };
        w.nn("ostinato", bar, s as f64 * 0.25, 0.2, nm, (if ACCENT8[s % 8] { 110.0 } else { 78.0 }) * o.vel);
        s += 1;
    }
    w.nn("bass", bar, 0.0, 1.8, c.bass, 104.0 * o.vel);
    w.nn("bass", bar, 2.0, 1.8, c.bass, 96.0 * o.vel);
    if o.pads && o.organ > 0.0 {
        for nm in c.pad {
            w.nn("organ", bar, 0.0, 4.0, nm, 80.0 * o.organ);
        }
    }
    if o.strings {
        for nm in c.str_ {
            w.nn("strings", bar, 0.0, 4.0, nm, 90.0 * o.vel);
        }
    }
    if o.choir {
        for nm in c.choir {
            w.nn("choir", bar, 0.0, 4.0, nm, 96.0 * o.vel);
        }
    }
}

fn theme_bars(w: &mut Writer, bar0: f64, theme: &Theme, voice: &str, velocity: f64, octave: i64) {
    for (b, notes) in theme.iter().enumerate() {
        let mut beat = 0.0;
        for (nm, beats) in notes.iter() {
            let v = velocity + if beat == 0.0 { 10.0 } else { 0.0 };
            w.note(voice, bar0 + b as f64, beat, beats * 0.92, n(nm) + 12 * octave, v);
            beat += beats;
        }
    }
}

fn war1() -> Song {
    make_song(
        GATE_SONG_WAR1,
        132.0,
        32.0,
        |w| {
            for bar in 0..32 {
                let b = bar as f64;
                let name = WAR_A[bar % 8];
                let c = chord(name);
                under_bar(w, b, name, Under { strings: true, choir: bar >= 8, busy: bar % 4 == 3, ..UNDER });
                w.nn("timpani", b, 0.0, 1.0, c.timp, 110.0);
                w.nn("timpani", b, 1.5, 0.5, c.timp, 94.0);
                if bar % 4 == 3 {
                    for (bt, nm) in [(2.5, c.timp), (3.0, c.timp), (3.5, "A2")] {
                        w.nn("timpani", b, bt, 0.45, nm, 106.0);
                    }
                }
                if bar < 8 || bar % 2 == 0 {
                    for nm in c.stab {
                        w.nn("brass", b, 0.0, 0.9, nm, 112.0);
                        w.nn("brass", b, 1.5, 0.45, nm, 98.0);
                    }
                }
                if bar % 4 == 0 {
                    for nm in c.stab {
                        w.nn("hit", b, 0.0, 1.0, nm, 104.0);
                    }
                }
                if bar % 8 == 0 {
                    w.nn("bells", b, 0.0, 4.0, "D3", 96.0);
                }
                w.hit("surdo", b, 0.0, 106.0);
                w.hit("lowTom", b, 0.0, 96.0);
                for bt in [0.75, 1.5] {
                    w.hit("kick", b, bt, 94.0);
                }
                w.hit("snare", b, 2.0, 108.0);
                w.hit("tom", b, 2.0, 88.0);
                if bar % 4 == 3 {
                    for (i, k) in ["lowMidTom", "tom", "highFloorTom", "lowTom"].iter().enumerate() {
                        w.hit(k, b, 3.0 + i as f64 * 0.25, 92.0 + i as f64 * 6.0);
                    }
                } else {
                    for bt in [2.75, 3.5] {
                        w.hit("lowTom", b, bt, 92.0);
                    }
                }
                if bar % 4 == 0 {
                    w.hit("crash", b, 0.0, 92.0);
                }
            }
            theme_bars(w, 8.0, &THEME_A, "brass", 112.0, 0);
            theme_bars(w, 16.0, &THEME_A, "brass", 116.0, 0);
            theme_bars(w, 16.0, &THEME_A, "strings", 92.0, 1);
            theme_bars(w, 24.0, &THEME_A, "brass", 120.0, 0);
            theme_bars(w, 24.0, &THEME_A, "brass", 104.0, -1);
            theme_bars(w, 24.0, &THEME_A, "choir", 100.0, -1);
        },
        "war1",
    )
}

fn war2() -> Song {
    make_song(
        GATE_SONG_WAR2,
        138.0,
        32.0,
        |w| {
            for bar in 0..32 {
                let b = bar as f64;
                let name = WAR_A[bar % 8];
                let c = chord(name);
                under_bar(
                    w,
                    b,
                    name,
                    Under { strings: true, choir: true, drive: Some(if bar % 2 == 1 { 2.0 } else { 3.0 }), ..UNDER },
                );
                w.nn("timpani", b, 0.0, 1.0, c.timp, 110.0);
                w.nn("timpani", b, 1.5, 0.5, c.timp, 94.0);
                w.nn("timpani", b, 2.0, 1.0, c.timp, 104.0);
                for nm in c.stab {
                    w.nn("hit", b, 0.0, 1.0, nm, 104.0);
                    if bar % 2 == 1 {
                        w.nn("hit", b, 2.5, 0.5, nm, 98.0);
                    }
                }
                if bar % 4 == 0 {
                    w.nn("bells", b, 0.0, 4.0, if bar % 8 == 0 { "D3" } else { "A2" }, 92.0);
                }
                w.hit("surdo", b, 0.0, 104.0);
                w.hit("surdo", b, 2.0, 92.0);
                for bt in [0.0, 0.75, 1.5, 2.0, 2.75, 3.5] {
                    w.hit("kick", b, bt, if bt == 0.0 { 110.0 } else { 94.0 });
                }
                for bt in [1.0, 3.0] {
                    w.hit("snare", b, bt, 106.0);
                }
                for bt in [0.5, 2.5] {
                    w.hit("tom", b, bt, 82.0);
                }
                if bar % 4 == 3 {
                    let toms = [
                        "hiMidTom",
                        "hiMidTom",
                        "lowMidTom",
                        "lowMidTom",
                        "highFloorTom",
                        "highFloorTom",
                        "lowTom",
                        "lowTom",
                    ];
                    for (i, k) in toms.iter().enumerate() {
                        w.hit(k, b, 2.0 + i as f64 * 0.25, 84.0 + i as f64 * 5.0);
                    }
                } else {
                    for bt in [3.0, 3.5] {
                        w.hit("lowTom", b, bt, 94.0);
                    }
                }
                if bar % 4 == 0 {
                    w.hit("crash", b, 0.0, 96.0);
                }
            }
            theme_bars(w, 0.0, &THEME_B, "brass", 112.0, -1);
            theme_bars(w, 8.0, &THEME_B, "brass", 116.0, -1);
            theme_bars(w, 8.0, &THEME_B, "strings", 92.0, 0);
            theme_bars(w, 16.0, &THEME_A, "brass", 112.0, 0);
            theme_bars(w, 16.0, &THEME_A, "strings", 94.0, 1);
            theme_bars(w, 24.0, &THEME_B, "brass", 120.0, -1);
            theme_bars(w, 24.0, &THEME_B, "choir", 98.0, -1);
        },
        "war2",
    )
}

fn war3() -> Song {
    make_song(
        GATE_SONG_WAR3,
        150.0,
        32.0,
        |w| {
            for bar in 0..32 {
                let b = bar as f64;
                let name = WAR_C[bar % 8];
                let c = chord(name);
                under_bar(
                    w,
                    b,
                    name,
                    Under { strings: true, choir: false, drive: Some(0.0), organ: 1.2, vel: 1.05, ..UNDER },
                );
                for bt in 0..4 {
                    for nm in c.choir {
                        w.nn("choir", b, bt as f64, 0.9, nm, if bt == 0 { 106.0 } else { 92.0 });
                    }
                }
                for i in 0..8 {
                    w.nn(
                        "timpani",
                        b,
                        i as f64 * 0.5,
                        0.4,
                        if i % 4 == 3 { "A2" } else { c.timp },
                        if i == 0 { 110.0 } else { 96.0 },
                    );
                }
                for nm in c.stab {
                    w.nn("hit", b, 0.0, 1.0, nm, 106.0);
                    w.nn("hit", b, 2.5, 0.5, nm, 100.0);
                    if bar % 2 == 1 {
                        w.nn("hit", b, 3.5, 0.5, nm, 100.0);
                    }
                }
                if bar % 4 == 0 {
                    w.nn("bells", b, 0.0, 2.0, "D3", 98.0);
                    w.nn("bells", b, 2.0, 2.0, "Ab2", 94.0);
                }
                w.hit("surdo", b, 0.0, 106.0);
                w.hit("surdo", b, 2.0, 96.0);
                for bt in 0..4 {
                    w.hit("kick", b, bt as f64, if bt == 0 { 112.0 } else { 98.0 });
                }
                if bar % 4 == 3 {
                    for bt in [0.5, 1.5, 2.5, 3.5] {
                        w.hit("kick", b, bt, 88.0);
                    }
                }
                for bt in [1.0, 3.0] {
                    w.hit("snare", b, bt, 112.0);
                }
                for bt in [0.5, 1.5, 2.5, 3.5] {
                    w.hit("tom", b, bt, 84.0);
                }
                if bar % 2 == 0 {
                    w.hit("crash", b, 0.0, 98.0);
                }
                if bar % 4 == 3 {
                    w.hit("chinese", b, 3.0, 100.0);
                    for (i, k) in ["hiMidTom", "lowMidTom", "highFloorTom", "lowTom"].iter().enumerate() {
                        w.hit(k, b, 2.0 + i as f64 * 0.25, 100.0);
                        w.hit(k, b, 2.125 + i as f64 * 0.25, 88.0);
                    }
                }
            }
            theme_bars(w, 0.0, &THEME_C, "brass", 114.0, -1);
            theme_bars(w, 8.0, &THEME_C, "brass", 118.0, -1);
            theme_bars(w, 8.0, &THEME_C, "strings", 96.0, 0);
            theme_bars(w, 16.0, &THEME_B, "brass", 116.0, -1);
            theme_bars(w, 16.0, &THEME_B, "strings", 94.0, 0);
            theme_bars(w, 24.0, &THEME_C, "brass", 122.0, -1);
            theme_bars(w, 24.0, &THEME_C, "brass", 108.0, -2);
            theme_bars(w, 24.0, &THEME_C, "strings", 100.0, 0);
        },
        "war3",
    )
}

fn fell() -> Song {
    make_song(
        GATE_SONG_FELL,
        92.0,
        12.0,
        |w| {
            for i in 0..16 {
                w.nn("timpani", 0.0, i as f64 * 0.25, 0.24, "D2", 56.0 + i as f64 * 4.0);
            }
            for nm in ["A3", "D4", "F#4"] {
                w.nn("choir", 0.0, 2.0, 2.0, nm, 82.0);
            }
            let d = chord("D");
            for nm in d.stab {
                w.nn("hit", 1.0, 0.0, 1.5, nm, 112.0);
            }
            w.nn("timpani", 1.0, 0.0, 1.0, "D2", 112.0);
            w.hit("crash", 1.0, 0.0, 104.0);
            w.hit("kick", 1.0, 0.0, 112.0);
            w.hit("surdo", 1.0, 0.0, 104.0);
            let call = [("D4", 0.0, 0.5), ("F#4", 0.5, 0.5), ("A4", 1.0, 1.0), ("D5", 2.0, 2.0)];
            let answer = [("A4", 0.0, 1.0), ("B4", 1.0, 1.0), ("A4", 2.0, 1.0), ("F#4", 3.0, 1.0)];
            for (nm, bt, len) in call {
                w.nn("brass", 1.0, bt, len * 0.95, nm, 124.0);
                w.note("strings", 1.0, bt, len * 0.95, n(nm) + 12, 100.0);
            }
            for (nm, bt, len) in answer {
                w.nn("brass", 2.0, bt, len * 0.95, nm, 118.0);
                w.note("strings", 2.0, bt, len * 0.95, n(nm) + 12, 96.0);
            }
            w.nn("brass", 3.0, 0.0, 4.0, "D5", 122.0);
            for nm in d.pad {
                w.nn("organ", 1.0, 0.0, 12.0, nm, 94.0);
                w.note("strings", 3.0, 0.0, 5.0, n(nm) + 12, 100.0);
            }
            for nm in d.choir {
                w.nn("choir", 1.0, 0.0, 12.0, nm, 108.0);
            }
            w.nn("bass", 1.0, 0.0, 12.0, "D2", 118.0);
            w.nn("bells", 1.0, 0.0, 4.0, "D5", 100.0);
            w.nn("bells", 3.0, 0.0, 2.0, "A4", 92.0);
            w.nn("bells", 3.0, 2.0, 2.0, "D5", 96.0);
            w.nn("timpani", 3.0, 0.0, 1.0, "D2", 116.0);
            for i in 0..8 {
                w.nn("timpani", 3.0, 2.0 + i as f64 * 0.25, 0.24, "D2", 76.0 + i as f64 * 5.0);
            }
            w.nn("timpani", 4.0, 0.0, 1.0, "D2", 112.0);
            w.hit("crash", 4.0, 0.0, 102.0);
            w.hit("kick", 4.0, 0.0, 104.0);
            for nm in d.stab {
                w.nn("hit", 4.0, 0.0, 1.0, nm, 108.0);
            }
        },
        "fell",
    )
}

/// The four songs, made once: war1, war2, war3, fell.
pub struct GateSongs {
    pub war1: Song,
    pub war2: Song,
    pub war3: Song,
    pub fell: Song,
}
/// `gateScoreSongs`.
pub fn gate_score_songs() -> &'static GateSongs {
    static S: OnceLock<GateSongs> = OnceLock::new();
    S.get_or_init(|| GateSongs { war1: war1(), war2: war2(), war3: war3(), fell: fell() })
}

/// The court's state as the score reads it (src/net/gate/gateLink.js GateState).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScoreState {
    pub day: Option<f64>,
    /// His fall's moment, when he fell (NaN for a fall that says none).
    pub fell_at: Option<f64>,
    /// Whether the Wrath has landed.
    pub wrath: bool,
    pub wrath_at: f64,
    pub phase: f64,
}

/// `courtScoreFor`: a song's name, SCORE_SILENCE, or `None` (no fight on this screen).
pub fn court_score_for(s: Option<&ScoreState>, now: f64) -> Option<&'static str> {
    let s = s?;
    s.day?;
    if let Some(at) = s.fell_at {
        return Some(if now - at < SCORE_STING_MS { GATE_SONG_FELL } else { SCORE_SILENCE });
    }
    if s.wrath {
        return Some(SCORE_SILENCE);
    }
    if s.wrath_at.is_finite() && s.wrath_at - now <= SCORE_WRATH_WARN_MS {
        return Some(GATE_SONG_WAR3);
    }
    Some(if s.phase >= 3.0 {
        GATE_SONG_WAR3
    } else if s.phase == 2.0 {
        GATE_SONG_WAR2
    } else {
        GATE_SONG_WAR1
    })
}

/// `createCourtScore`: his fall's fanfare, once begun here, plays whole.
#[derive(Debug, Clone, Default)]
pub struct CourtScore {
    sting_at: Option<f64>,
    day: Option<f64>,
}
impl CourtScore {
    pub fn new() -> Self {
        Self::default()
    }
    /// What the court plays for `s` at `now`.
    pub fn want(&mut self, s: Option<&ScoreState>, now: f64) -> Option<&'static str> {
        let Some(law) = court_score_for(s, now) else {
            self.sting_at = None;
            self.day = None;
            return None;
        };
        let s = s?;
        if s.day != self.day {
            self.day = s.day;
            self.sting_at = None;
        }
        if law == GATE_SONG_FELL && self.sting_at.is_none() {
            self.sting_at = Some(now + SCORE_STING_LEAD_MS);
        }
        if let (Some(at), Some(_)) = (self.sting_at, s.fell_at) {
            return Some(if now - at < SCORE_STING_MS { GATE_SONG_FELL } else { SCORE_SILENCE });
        }
        Some(law)
    }
}
