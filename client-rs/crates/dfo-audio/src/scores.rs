//! The songs made in code and the laws that pick them: the sea's six (`src/systems/soundscape/seaScore.js`) and the
//! arena's march and fanfare (`src/systems/arena/arenaScore.js`). A song is HMI-shaped events the music player plays
//! under a name of its own, in the same FM bank as MIDI.BSA's (a music pack replaces it by name as any song).

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::needless_range_loop,
    clippy::type_complexity,
    clippy::manual_range_contains
)]

/// src/systems/gate/gateScore.js SCORE_TPQ: ticks a quarter note.
pub const SCORE_TPQ: i64 = 60;

/// One event of a made song, in HmiFile's vocabulary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongEvent {
    NoteOn { tick: i64, channel: u8, note: i64, velocity: i64, duration: i64 },
    ProgramChange { tick: i64, channel: u8, program: i64 },
    Controller { tick: i64, channel: u8, controller: u8, value: i64 },
}

impl SongEvent {
    pub fn tick(&self) -> i64 {
        match *self {
            SongEvent::NoteOn { tick, .. }
            | SongEvent::ProgramChange { tick, .. }
            | SongEvent::Controller { tick, .. } => tick,
        }
    }
    fn rank(&self) -> u8 {
        matches!(self, SongEvent::NoteOn { .. }) as u8
    }
    /// The conformance trace's words (dssound.mjs `songLine`).
    pub fn line(&self) -> String {
        match self {
            SongEvent::NoteOn { tick, channel, note, velocity, duration } => {
                format!("{tick} n {channel} {note} {velocity} {duration}")
            }
            SongEvent::ProgramChange { tick, channel, program } => format!("{tick} p {channel} {program}"),
            SongEvent::Controller { tick, channel, controller, value } => {
                format!("{tick} c {channel} {controller} {value}")
            }
        }
    }
}

/// A made song as the player takes it.
#[derive(Clone, Debug)]
pub struct MadeSong {
    pub name: &'static str,
    pub beats_per_minute: f64,
    pub seconds_per_tick: f64,
    pub events: Vec<SongEvent>,
    pub duration_ticks: i64,
    pub seamless: bool,
    pub level: f64,
}

/// src/systems/gate/gateScore.js midiNote: "C#4" -> 61.
pub fn midi_note(name: &str) -> i64 {
    let b = name.as_bytes();
    let pc = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("not a note: {name}"),
    };
    let (acc, rest) = match b.get(1) {
        Some(b'#') => (1, &name[2..]),
        Some(b'b') => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    let octave: i64 = rest.parse().unwrap_or_else(|_| panic!("not a note: {name}"));
    12 * (octave + 1) + pc + acc
}

fn sort_events(events: &mut [SongEvent]) {
    events.sort_by(|a, b| a.tick().cmp(&b.tick()).then(a.rank().cmp(&b.rank())));
}

fn clamp_vel(v: f64) -> i64 {
    (crate::made::js_round(v) as i64).clamp(1, 127)
}

// ---- the sea's (src/systems/soundscape/seaScore.js) ----

pub const SEA_SONGS: [(&str, &str); 6] = [
    ("calm", "SEACALM.HMI"),
    ("open", "SEAOPEN.HMI"),
    ("storm", "SEASTORM.HMI"),
    ("night", "SEANIGHT.HMI"),
    ("port", "SEAPORT.HMI"),
    ("fight", "SEAFIGHT.HMI"),
];
pub const SEA_CALM: &str = "SEACALM.HMI";
pub const SEA_OPEN: &str = "SEAOPEN.HMI";
pub const SEA_STORM: &str = "SEASTORM.HMI";
pub const SEA_NIGHT: &str = "SEANIGHT.HMI";
pub const SEA_PORT: &str = "SEAPORT.HMI";
pub const SEA_FIGHT: &str = "SEAFIGHT.HMI";
pub const SEA_CALM_WAY: f64 = 2.5;
pub const SEA_SCORE_HOLD_MS: f64 = 90_000.0;
pub const SEA_SCORE_SETTLE_MS: f64 = 20_000.0;
pub const SEA_FIGHT_TAIL_MS: f64 = 20_000.0;

/// SEA_SHAPE: bpm, bars, beats a bar.
fn sea_shape(key: &str) -> (f64, i64, i64) {
    match key {
        "calm" => (84.0, 64, 3),
        "open" => (100.0, 48, 4),
        "storm" => (126.0, 48, 4),
        "night" => (66.0, 32, 3),
        "port" => (156.0, 64, 3),
        _ => (144.0, 48, 4),
    }
}
fn sea_level(key: &str) -> f64 {
    match key {
        "calm" => 2.8,
        "open" => 2.0,
        "storm" => 2.1,
        "night" => 2.4,
        "port" => 2.1,
        _ => 1.95,
    }
}

/// The sea's voices: (name, channel, program, CC7, CC10) in SEA_MIX's order; the kit on channel 9.
pub const SEA_VOICES: [(&str, u8, i64, i64, i64); 15] = [
    ("fiddle", 0, 40, 104, 56),
    ("flute", 1, 73, 98, 72),
    ("whistle", 2, 78, 90, 78),
    ("accordion", 3, 21, 94, 46),
    ("harp", 4, 46, 100, 40),
    ("pizz", 5, 45, 88, 84),
    ("strings", 6, 48, 86, 70),
    ("cello", 7, 42, 94, 52),
    ("bass", 8, 43, 96, 64),
    ("choir", 10, 52, 80, 64),
    ("horn", 11, 60, 98, 44),
    ("brass", 12, 61, 100, 82),
    ("timpani", 13, 47, 100, 64),
    ("bells", 14, 14, 70, 90),
    ("drive", 15, 42, 94, 52),
];
pub const SEA_KIT_LEVEL: i64 = 100;
const KIT_CH: u8 = 9;

/// EG-ROAR's voice shapes by channel (src/systems/song/songPlayer.js songVoices): attack, decay, sustain, release, index, idxDecay,
/// mod, unison, cents, spread - each None where the bank's own stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceShape {
    pub attack: Option<f64>,
    pub decay: Option<f64>,
    pub sustain: Option<f64>,
    pub release: Option<f64>,
    pub index: Option<f64>,
    pub idx_decay: Option<f64>,
    pub modr: Option<f64>,
    pub unison: Option<u32>,
    pub cents: Option<f64>,
    pub spread: Option<f64>,
}

/// SEA_VOICES (src/systems/soundscape/seaScore.js) by channel.
pub fn sea_voice_shapes() -> Vec<(u8, VoiceShape)> {
    let v = VoiceShape::default;
    vec![
        (
            0,
            VoiceShape {
                attack: Some(0.025),
                decay: Some(0.25),
                sustain: Some(0.8),
                release: Some(0.16),
                index: Some(2.2),
                idx_decay: Some(0.8),
                unison: Some(2),
                cents: Some(5.0),
                spread: Some(0.15),
                ..v()
            },
        ),
        (3, VoiceShape { unison: Some(2), cents: Some(14.0), spread: Some(0.3), ..v() }),
        (
            6,
            VoiceShape {
                attack: Some(0.18),
                release: Some(0.8),
                index: Some(1.6),
                idx_decay: Some(2.0),
                unison: Some(3),
                cents: Some(10.0),
                spread: Some(0.5),
                ..v()
            },
        ),
        (7, VoiceShape { attack: Some(0.07), unison: Some(2), cents: Some(6.0), spread: Some(0.2), ..v() }),
        (
            10,
            VoiceShape {
                modr: Some(1.0),
                index: Some(1.1),
                idx_decay: Some(2.0),
                attack: Some(0.35),
                release: Some(1.0),
                unison: Some(3),
                cents: Some(12.0),
                spread: Some(0.45),
                ..v()
            },
        ),
        (
            11,
            VoiceShape {
                attack: Some(0.06),
                index: Some(2.6),
                unison: Some(2),
                cents: Some(6.0),
                spread: Some(0.25),
                ..v()
            },
        ),
        (
            15,
            VoiceShape {
                attack: Some(0.012),
                decay: Some(0.08),
                sustain: Some(0.75),
                release: Some(0.05),
                unison: Some(2),
                cents: Some(6.0),
                spread: Some(0.2),
                ..v()
            },
        ),
    ]
}

/// SEA_KIT: the kit's own drums by GM key: (key, hz, decay, gain, drop, click, body).
pub const SEA_KIT: [(i64, f64, f64, f64, Option<f64>, Option<f64>, Option<f64>); 4] = [
    (41, 74.0, 0.34, 1.1, Some(0.8), Some(0.3), None),
    (45, 140.0, 0.12, 0.7, None, Some(0.45), None),
    (36, 56.0, 0.32, 1.05, None, Some(0.4), None),
    (38, 1800.0, 0.15, 0.8, None, None, Some(190.0)),
];

fn sea_channel(voice: &str) -> u8 {
    if voice == "kit" {
        return KIT_CH;
    }
    SEA_VOICES.iter().find(|v| v.0 == voice).unwrap_or_else(|| panic!("voice {voice}")).1
}
fn kit_key(k: &str) -> i64 {
    match k {
        "kick" => 36,
        "snare" => 38,
        "bodhran" => 41,
        "bodhranTop" => 45,
        "tom" => 47,
        "crash" => 49,
        "ride" => 51,
        "tambourine" => 54,
        _ => panic!("kit {k}"),
    }
}

/// The chords, as pitch classes from the root: [root, third, fifth].
fn chord(name: &str) -> [i64; 3] {
    match name {
        "Dm" => [2, 5, 9],
        "D" => [2, 6, 9],
        "G" => [7, 11, 2],
        "Gm" => [7, 10, 2],
        "C" => [0, 4, 7],
        "F" => [5, 9, 0],
        "Am" => [9, 0, 4],
        "A" => [9, 1, 4],
        "Em" => [4, 7, 11],
        "Bm" => [11, 2, 6],
        "Bb" => [10, 2, 5],
        _ => panic!("chord {name}"),
    }
}
fn at(pc: i64, octave: i64) -> i64 {
    12 * (octave + 1) + pc
}
fn stack(name: &str, octave: i64, n: usize) -> Vec<i64> {
    let [r, t, f] = chord(name);
    let root = at(r, octave);
    let base = [root, root + (t - r + 12) % 12, root + (f - r + 12) % 12];
    (0..n).map(|i| base[i % 3] + 12 * (i / 3) as i64).collect()
}
fn voicing(name: &str, low: i64) -> Vec<i64> {
    let pcs = chord(name);
    let mut tones = vec![];
    let mut n = low;
    while tones.len() < 3 {
        if pcs.contains(&n.rem_euclid(12)) {
            tones.push(n);
        }
        n += 1;
    }
    tones
}
fn under(note: i64, steps: i64, scale: &[i64]) -> i64 {
    let (mut n, mut left) = (note, steps);
    while left > 0 {
        n -= 1;
        if scale.contains(&n.rem_euclid(12)) {
            left -= 1;
        }
    }
    n
}
const D_MAJOR: [i64; 7] = [2, 4, 6, 7, 9, 11, 1];
fn floored(n: i64) -> i64 {
    if n < 28 {
        n + 12
    } else {
        n
    }
}

type Bars = Vec<Vec<(Option<i64>, f64)>>;

/// src/systems/soundscape/seaScore.js tune: "A4:1.5 D5:.5 | ..." -> bars of (note | rest, beats).
pub fn tune(text: &str) -> Bars {
    text.split('|')
        .map(|bar| {
            bar.split_whitespace()
                .map(|tok| {
                    let (n, b) = tok.split_once(':').expect("a length");
                    let beats: f64 = b.parse().expect("a length");
                    (if n == "r" { None } else { Some(midi_note(n)) }, beats)
                })
                .collect()
        })
        .collect()
}

fn sea_tune(name: &str) -> Bars {
    tune(match name {
        "calmA" => "A4:1.5 D5:.5 C5:.5 A4:.5 | B4:1 A4:.5 G4:1 A4:.5 | F4:1.5 E4:.5 D4:.5 E4:.5 | G4:1 E4:.5 C4:1.5 | A4:1.5 C5:1 A4:.5 | G4:1 E4:.5 G4:1 C5:.5 | B4:1.5 A4:.5 G4:.5 B4:.5 | A4:3 | A4:1 D5:.5 E5:1 F5:.5 | G5:1.5 F5:.5 E5:.5 D5:.5 | F5:1 E5:.5 D5:1 A4:.5 | C5:1.5 G4:1.5 | A4:1 C5:.5 F5:1 E5:.5 | E5:1.5 D5:.5 C5:.5 E5:.5 | D5:1 B4:.5 G4:1 B4:.5 | D5:3",
        "calmB" => "C5:1.5 A4:1.5 | G4:1 E4:.5 G4:1.5 | B4:1 D5:.5 B4:1 G4:.5 | A4:3 | C5:.5 D5:.5 C5:.5 A4:1.5 | G4:.5 A4:.5 G4:.5 E4:1.5 | E4:1 A4:.5 C5:1 B4:.5 | A4:3 | F5:1.5 E5:1 D5:.5 | D5:1.5 B4:1.5 | E5:1 D5:.5 B4:1 G4:.5 | A4:1.5 E5:1.5 | F5:1 E5:.5 D5:1 C5:.5 | E5:1.5 G4:1.5 | B4:1 A4:.5 G4:1 B4:.5 | D5:3",
        "openA" => "D4:.5 G4:1 G4:.5 G4:.5 A4:.5 B4:1 | C5:1 B4:.5 A4:.5 G4:1 E4:1 | D4:1 G4:.5 A4:.5 B4:1 D5:1 | C5:1 A4:1 F#4:1 D4:1 | D4:.5 G4:1 G4:.5 G4:.5 A4:.5 B4:1 | C5:1 A4:.5 C5:.5 F5:1 E5:.5 D5:.5 | D5:1 A4:1 B4:.5 A4:.5 F#4:1 | G4:3 r:1",
        "openB" => "E5:1.5 D5:.5 C5:1 E5:1 | D5:1.5 B4:.5 G4:1 B4:1 | C5:1 E5:1 G5:1 E5:1 | D5:2 A4:1 F#4:1 | E5:1 D5:.5 B4:.5 G4:1 B4:1 | C5:1 B4:.5 A4:.5 G4:1 E4:1 | D4:1 F#4:1 A4:1 C5:1 | B4:1 A4:.5 B4:.5 G4:2",
        "storm" => "D4:2 A4:1.5 G4:.5 | F4:1 D4:1 Bb3:2 | C4:1 E4:1 G4:1.5 F4:.5 | E4:1 D4:3 | D4:1 F4:1 A4:1 D5:1 | Bb4:2 A4:1 G4:1 | F4:1.5 G4:.5 A4:1 Bb4:1 | A4:4",
        "night" => "E5:2 D5:1 | B4:3 | A4:1.5 B4:.5 A4:1 | E4:3 | G4:2 A4:1 | B4:1 D5:2 | E5:1.5 D5:.5 B4:1 | A4:3 | C5:2 B4:1 | D5:3 | E5:2 A5:1 | G5:1.5 F#5:.5 E5:1 | F#5:2 E5:1 | D5:1 C5:1 B4:1 | B4:1.5 A4:.5 G4:1 | A4:3",
        "portA" => "A4:.5 F#4:.5 A4:.5 D5:1 A4:.5 | B4:.5 G4:.5 B4:.5 D5:.5 B4:.5 G4:.5 | A4:.5 F#4:.5 A4:.5 D5:.5 E5:.5 F#5:.5 | E5:1 C#5:.5 A4:1.5 | A4:.5 F#4:.5 A4:.5 D5:1 A4:.5 | B4:.5 G4:.5 B4:.5 D5:.5 E5:.5 F#5:.5 | E5:.5 F#5:.5 E5:.5 C#5:.5 A4:.5 C#5:.5 | D5:1 F#4:.5 D4:1.5",
        "portB" => "F#5:1 E5:.5 F#5:.5 A5:.5 F#5:.5 | G5:1 F#5:.5 E5:.5 D5:.5 B4:.5 | A4:.5 D5:.5 F#5:.5 A5:1 F#5:.5 | E5:1 D5:.5 C#5:1 A4:.5 | B4:.5 D5:.5 F#5:.5 B5:1 A5:.5 | G5:.5 F#5:.5 E5:.5 D5:.5 E5:.5 F#5:.5 | E5:.5 C#5:.5 A4:.5 B4:.5 C#5:.5 E5:.5 | D5:1.5 D4:1.5",
        "fightA" => "D4:1 A4:1.5 A4:.5 A4:1 | G4:.5 A4:.5 Bb4:1 A4:1 G4:1 | F4:1 D4:1 F4:1 Bb4:1 | A4:3 r:1 | D5:1 C5:.5 A4:.5 D5:1 F5:1 | E5:1.5 D5:.5 C5:1 G4:1 | F5:1 D5:1 Bb4:.5 C5:.5 D5:1 | C#5:2 E5:1 A4:1",
        "fightB" => "F5:1.5 E5:.5 F5:1 A5:1 | G5:1.5 F5:.5 E5:1 C5:1 | D5:1 G5:1 F5:1 D5:1 | E5:2 C#5:1 A4:1 | D5:1 F5:1 A5:1.5 G5:.5 | F5:1 D5:1 F5:1 Bb5:1 | E5:1 C#5:1 E5:1 A5:1 | D5:3 r:1",
        _ => panic!("tune {name}"),
    })
}

fn sea_chords(name: &str) -> &'static [&'static str] {
    match name {
        "calmA" => &["Dm", "G", "Dm", "C", "F", "C", "G", "Am", "Dm", "G", "Dm", "C", "F", "C", "G", "Dm"],
        "calmB" => &["F", "C", "G", "Dm", "F", "C", "Am", "Am", "F", "G", "Em", "Am", "F", "C", "G", "Dm"],
        "openA" => &["G", "C", "G", "D", "G", "F", "D", "G"],
        "openB" => &["C", "G", "C", "D", "Em", "C", "D", "G"],
        "storm" => &["Dm", "Bb", "C", "Dm", "Dm", "Gm", "Bb", "A"],
        "stormB" => &["F", "C", "Dm", "Bb", "Gm", "Dm", "A", "A"],
        "night" => &["Am", "G", "D", "Am", "C", "G", "Em", "Am", "C", "G", "Am", "Em", "D", "C", "Em", "Am"],
        "portA" => &["D", "G", "D", "A", "D", "G", "A", "D"],
        "portB" => &["D", "G", "D", "A", "Bm", "G", "A", "D"],
        "fightA" => &["Dm", "C", "Bb", "A", "Dm", "C", "Bb", "A"],
        "fightB" => &["F", "C", "Gm", "A", "Dm", "Bb", "A", "Dm"],
        _ => panic!("chords {name}"),
    }
}
fn prog(parts: &[&str]) -> Vec<&'static str> {
    parts.iter().flat_map(|p| sea_chords(p).iter().copied()).collect()
}

/// The sea's writer: makeSong's `w` (one note a key a moment; a loop's seam wraps).
struct SeaWriter {
    bpb: i64,
    length: i64,
    events: Vec<(i64, u8, i64, i64, i64)>,
    struck: std::collections::HashMap<i64, usize>,
}

impl SeaWriter {
    fn tick(&self, bar: i64, beat: f64) -> i64 {
        (crate::made::js_round((bar as f64 * self.bpb as f64 + beat) * SCORE_TPQ as f64) as i64).rem_euclid(self.length)
    }
    fn note(&mut self, voice: &str, bar: i64, beat: f64, beats: f64, note: i64, velocity: f64) {
        let t = self.tick(bar, beat);
        let channel = sea_channel(voice);
        let v = clamp_vel(velocity);
        let duration = (crate::made::js_round(beats * SCORE_TPQ as f64) as i64).min(self.length - t).max(1);
        let k = (t * 16 + channel as i64) * 128 + note;
        if let Some(&i) = self.struck.get(&k) {
            let e = &mut self.events[i];
            e.3 = e.3.max(v);
            e.4 = e.4.max(duration);
            return;
        }
        self.struck.insert(k, self.events.len());
        self.events.push((t, channel, note, v, duration));
    }
    fn named(&mut self, voice: &str, bar: i64, beat: f64, beats: f64, n: &str, velocity: f64) {
        self.note(voice, bar, beat, beats, midi_note(n), velocity);
    }
    fn hit(&mut self, k: &str, bar: i64, beat: f64, velocity: f64) {
        self.note("kit", bar, beat, 0.25, kit_key(k), velocity);
    }
}

#[derive(Clone, Copy)]
struct Lay {
    octave: i64,
    legato: f64,
    accent: f64,
    late: f64,
    from: usize,
    to: Option<usize>,
    third_under: bool,
}
impl Default for Lay {
    fn default() -> Self {
        Self { octave: 0, legato: 0.92, accent: 8.0, late: 0.0, from: 0, to: None, third_under: false }
    }
}

fn lay(w: &mut SeaWriter, voice: &str, bar0: i64, bars: &Bars, velocity: f64, o: Lay) {
    let to = o.to.unwrap_or(bars.len());
    for b in o.from..to {
        let mut beat = 0.0;
        for (i, &(n, beats)) in bars[b].iter().enumerate() {
            if let Some(n) = n {
                let m = if o.third_under { under(n, 2, &D_MAJOR) } else { n };
                let acc = if i == 0 { o.accent } else { 0.0 };
                w.note(
                    voice,
                    bar0 + (b - o.from) as i64,
                    beat + o.late,
                    beats * o.legato,
                    m + 12 * o.octave,
                    velocity + acc,
                );
            }
            beat += beats;
        }
    }
}

fn make_sea(key: &str, write: impl FnOnce(&mut SeaWriter)) -> MadeSong {
    let (bpm, bars, bpb) = sea_shape(key);
    let length = bars * bpb * SCORE_TPQ;
    let mut w = SeaWriter { bpb, length, events: vec![], struck: Default::default() };
    write(&mut w);
    let mut ev = w.events;
    // a key struck again ends the note before it there (the kit's hits excepted)
    let mut by_key: std::collections::HashMap<i64, Vec<usize>> = Default::default();
    for (i, e) in ev.iter().enumerate() {
        if e.1 != KIT_CH {
            by_key.entry(e.1 as i64 * 128 + e.2).or_default().push(i);
        }
    }
    for list in by_key.values_mut() {
        list.sort_by_key(|&i| ev[i].0);
        for j in 0..list.len().saturating_sub(1) {
            let (a, b) = (list[j], list[j + 1]);
            ev[a].4 = ev[a].4.min(ev[b].0 - ev[a].0).max(1);
        }
    }
    let mut events: Vec<SongEvent> = ev
        .into_iter()
        .map(|(tick, channel, note, velocity, duration)| SongEvent::NoteOn { tick, channel, note, velocity, duration })
        .collect();
    for &(_, channel, program, lv, pan) in &SEA_VOICES {
        events.push(SongEvent::ProgramChange { tick: 0, channel, program });
        events.push(SongEvent::Controller { tick: 0, channel, controller: 7, value: lv });
        events.push(SongEvent::Controller { tick: 0, channel, controller: 10, value: pan });
    }
    events.push(SongEvent::Controller { tick: 0, channel: KIT_CH, controller: 7, value: SEA_KIT_LEVEL });
    sort_events(&mut events);
    let name = SEA_SONGS.iter().find(|s| s.0 == key).unwrap().1;
    MadeSong {
        name,
        beats_per_minute: bpm,
        seconds_per_tick: 60.0 / (bpm * SCORE_TPQ as f64),
        events,
        duration_ticks: length,
        seamless: true,
        level: sea_level(key),
    }
}

fn calm() -> MadeSong {
    make_sea("calm", |w| {
        let p = prog(&["calmA", "calmA", "calmB", "calmA"]);
        for (bar, c) in p.iter().enumerate() {
            let bar = bar as i64;
            let s = stack(c, 3, 6);
            for (i, n) in [s[0], s[2], s[3], s[4], s[3], s[2]].into_iter().enumerate() {
                w.note(
                    "harp",
                    bar,
                    i as f64 * 0.5,
                    1.4,
                    n,
                    if i == 0 {
                        74.0
                    } else if i == 3 {
                        66.0
                    } else {
                        56.0
                    },
                );
            }
            if bar % 2 == 0 {
                w.named("cello", bar, 0.0, 5.6, "D3", 52.0);
                w.named("bass", bar, 0.0, 5.6, "D2", 50.0);
            }
            if bar >= 16 {
                for n in voicing(c, 62) {
                    w.note("strings", bar, 0.0, 2.9, n, if (32..48).contains(&bar) { 60.0 } else { 50.0 });
                }
            }
            if bar >= 48 {
                for n in voicing(c, 57) {
                    w.note("choir", bar, 0.0, 2.9, n, 46.0);
                }
            }
        }
        let (a, b) = (sea_tune("calmA"), sea_tune("calmB"));
        let soft = Lay { legato: 0.96, accent: 6.0, ..Default::default() };
        lay(w, "flute", 0, &a, 84.0, soft);
        lay(w, "flute", 16, &a, 88.0, soft);
        lay(w, "whistle", 32, &b, 82.0, Lay { legato: 0.95, accent: 6.0, ..Default::default() });
        lay(w, "pizz", 32, &b, 50.0, Lay { octave: -1, legato: 0.5, accent: 4.0, ..Default::default() });
        lay(w, "flute", 48, &a, 86.0, soft);
        let echo = Lay { octave: 1, legato: 0.6, accent: 0.0, late: 0.5, from: 8, to: Some(16), ..Default::default() };
        lay(w, "whistle", 56, &a, 54.0, echo);
    })
}

fn bodhran44(w: &mut SeaWriter, bar: i64, v: f64) {
    w.hit("bodhran", bar, 0.0, v);
    w.hit("bodhranTop", bar, 0.5, v - 34.0);
    w.hit("bodhranTop", bar, 1.0, v - 22.0);
    w.hit("bodhranTop", bar, 1.75, v - 36.0);
    w.hit("bodhran", bar, 2.0, v - 6.0);
    w.hit("bodhranTop", bar, 2.5, v - 34.0);
    w.hit("bodhranTop", bar, 3.0, v - 22.0);
    w.hit("bodhran", bar, 3.5, v - 18.0);
}

fn open() -> MadeSong {
    make_sea("open", |w| {
        let p = prog(&["openA", "openB", "openA", "openB", "openA", "openB"]);
        for (bar, c) in p.iter().enumerate() {
            let bar = bar as i64;
            let s = stack(c, 2, 6);
            let (r, f) = (s[0], s[2]);
            let breath = (32..40).contains(&bar);
            w.note("bass", bar, 0.0, 0.9, floored(r - 12), if breath { 66.0 } else { 92.0 });
            w.note("bass", bar, 2.0, 0.9, floored(f - 12), if breath { 60.0 } else { 86.0 });
            w.note("cello", bar, 0.0, 1.8, r, if breath { 58.0 } else { 76.0 });
            w.note("cello", bar, 2.0, 1.8, f, if breath { 54.0 } else { 72.0 });
            if !breath {
                for n in voicing(c, 59) {
                    w.note("accordion", bar, 1.0, 0.7, n, 70.0);
                    w.note("accordion", bar, 3.0, 0.7, n, 66.0);
                }
            }
            if breath {
                for n in voicing(c, 62) {
                    w.note("strings", bar, 0.0, 3.9, n, 62.0);
                }
            }
            if (16..32).contains(&bar) {
                for n in voicing(c, 55) {
                    w.note("horn", bar, 0.0, 3.8, n, 64.0);
                }
            }
            if bar >= 40 {
                for n in voicing(c, 62) {
                    w.note("strings", bar, 0.0, 3.9, n, 58.0);
                }
            }
            if !breath {
                bodhran44(w, bar, if bar >= 40 { 104.0 } else { 96.0 });
            }
        }
        let (a, b) = (sea_tune("openA"), sea_tune("openB"));
        for half in [0, 16, 40] {
            if half < 40 {
                lay(w, "fiddle", half, &a, 98.0, Lay::default());
                lay(w, "fiddle", half + 8, &b, 100.0, Lay::default());
            } else {
                lay(w, "fiddle", half, &b, 104.0, Lay::default());
            }
        }
        let low = Lay { octave: -1, ..Default::default() };
        lay(w, "accordion", 16, &a, 84.0, low);
        lay(w, "accordion", 24, &b, 86.0, low);
        lay(w, "whistle", 32, &a, 80.0, Lay { legato: 0.95, ..Default::default() });
        lay(w, "accordion", 40, &b, 88.0, low);
        lay(w, "whistle", 40, &b, 74.0, Lay { octave: 1, legato: 0.8, accent: 4.0, ..Default::default() });
        w.hit("crash", 40, 0.0, 84.0);
        w.hit("crash", 0, 0.0, 70.0);
    })
}

fn storm() -> MadeSong {
    make_sea("storm", |w| {
        let p = prog(&["storm", "storm", "stormB", "storm", "stormB", "storm"]);
        for (bar, c) in p.iter().enumerate() {
            let bar = bar as i64;
            let breath = (32..40).contains(&bar);
            let s = stack(c, 2, 6);
            let (r, f) = (s[0], s[2]);
            let soft = if breath { 18.0 } else { 0.0 };
            for i in 0..8 {
                let n = if i == 6 { f } else { r };
                let v = (if i % 2 == 0 { 88.0 } else { 72.0 }) + (if i == 0 { 10.0 } else { 0.0 }) - soft;
                w.note("drive", bar, i as f64 * 0.5, 0.42, n, v);
                if i % 2 == 0 {
                    w.note("bass", bar, i as f64 * 0.5, 0.45, floored(r - 12), if breath { 66.0 } else { 90.0 });
                }
            }
            if !breath {
                let root = at(chord(c)[0], 2);
                w.note("timpani", bar, 0.0, 0.9, root, 104.0);
                w.note("timpani", bar, 2.0, 0.9, root, 92.0);
                if bar % 4 == 3 {
                    for i in 0..8 {
                        w.named("timpani", bar, 2.0 + i as f64 * 0.25, 0.24, "A2", 60.0 + i as f64 * 6.0);
                    }
                }
                if bar >= 16 {
                    for n in [r + 12, f + 12, r + 24] {
                        w.note("brass", bar, 0.0, 0.5, n, 96.0);
                        w.note("brass", bar, 1.5, 0.4, n, 84.0);
                    }
                }
            }
            for n in voicing(c, 57) {
                w.note("choir", bar, 0.0, 3.9, n, if breath { 70.0 } else { 62.0 });
            }
            if bar % 8 == 0 && !breath {
                w.hit("crash", bar, 0.0, 92.0);
            }
            if !breath {
                w.hit("kick", bar, 0.0, 90.0);
                w.hit("kick", bar, 2.0, 82.0);
            }
            if (16..24).contains(&bar) || bar >= 40 {
                for i in 0..16 {
                    for &n in voicing(c, 69).iter().take(2) {
                        w.note("drive", bar, i as f64 * 0.25, 0.22, n, 46.0 + if i % 4 == 0 { 10.0 } else { 0.0 });
                    }
                }
            }
        }
        let t = sea_tune("storm");
        lay(w, "horn", 8, &t, 96.0, Lay::default());
        lay(w, "strings", 24, &t, 84.0, Lay { octave: 1, legato: 0.96, ..Default::default() });
        lay(w, "horn", 40, &t, 98.0, Lay::default());
        lay(w, "brass", 40, &t, 92.0, Lay { octave: 1, ..Default::default() });
    })
}

fn night() -> MadeSong {
    make_sea("night", |w| {
        let p = prog(&["night", "night"]);
        for (bar, c) in p.iter().enumerate() {
            let bar = bar as i64;
            let s = stack(c, 3, 6);
            w.note("harp", bar, 0.0, 2.8, s[0], 62.0);
            w.note("harp", bar, 1.0, 1.8, s[2], 48.0);
            w.note("harp", bar, 1.0, 1.8, s[4], 46.0);
            w.note("harp", bar, 2.0, 0.9, s[3], 44.0);
            for n in voicing(c, 57) {
                w.note("choir", bar, 0.0, 2.9, n, 40.0);
            }
            if bar >= 16 {
                w.note("cello", bar, 0.0, 2.9, s[0] - 12, 50.0);
            }
        }
        let t = sea_tune("night");
        let o = Lay { legato: 0.97, accent: 4.0, ..Default::default() };
        lay(w, "flute", 0, &t, 76.0, o);
        lay(w, "flute", 16, &t, 72.0, Lay { to: Some(8), ..o });
        lay(w, "flute", 24, &t, 70.0, Lay { octave: -1, from: 8, ..o });
        w.named("bells", 0, 0.0, 6.0, "A3", 40.0);
        w.named("bells", 16, 0.0, 6.0, "E4", 36.0);
    })
}

fn jig_bar(w: &mut SeaWriter, bar: i64, c: &str, loud: bool) {
    let s = stack(c, 2, 6);
    w.note("bass", bar, 0.0, 0.9, s[0], if loud { 92.0 } else { 84.0 });
    w.note("bass", bar, 1.5, 0.9, s[2], if loud { 84.0 } else { 76.0 });
    for n in voicing(c, 62) {
        w.note("accordion", bar, 0.5, 0.4, n, 66.0);
        w.note("accordion", bar, 1.0, 0.4, n, 58.0);
        w.note("accordion", bar, 2.0, 0.4, n, 66.0);
        w.note("accordion", bar, 2.5, 0.4, n, 58.0);
    }
    let v = if loud { 100.0 } else { 92.0 };
    w.hit("bodhran", bar, 0.0, v);
    w.hit("bodhranTop", bar, 0.5, v - 36.0);
    w.hit("bodhranTop", bar, 1.0, v - 30.0);
    w.hit("bodhran", bar, 1.5, v - 10.0);
    w.hit("bodhranTop", bar, 2.0, v - 36.0);
    w.hit("bodhranTop", bar, 2.5, v - 30.0);
    w.hit("tambourine", bar, 1.5, if loud { 52.0 } else { 42.0 });
}

fn port() -> MadeSong {
    make_sea("port", |w| {
        let p = prog(&["portA", "portA", "portB", "portB", "portA", "portA", "portB", "portB"]);
        for (bar, c) in p.iter().enumerate() {
            jig_bar(w, bar as i64, c, bar >= 32);
        }
        let (a, b) = (sea_tune("portA"), sea_tune("portB"));
        for (i, t) in [&a, &a, &b, &b].into_iter().enumerate() {
            let i = i as i64;
            lay(w, "fiddle", i * 8, t, 96.0, Lay { legato: 0.82, accent: 10.0, ..Default::default() });
            if i >= 2 {
                lay(w, "whistle", i * 8, t, 70.0, Lay { legato: 0.7, accent: 6.0, ..Default::default() });
            }
            lay(w, "whistle", 32 + i * 8, t, 96.0, Lay { legato: 0.78, accent: 10.0, ..Default::default() });
            lay(
                w,
                "fiddle",
                32 + i * 8,
                t,
                82.0,
                Lay { legato: 0.82, accent: 8.0, third_under: true, ..Default::default() },
            );
        }
        w.hit("crash", 32, 0.0, 72.0);
    })
}

fn fight() -> MadeSong {
    make_sea("fight", |w| {
        let p = prog(&["fightA", "fightA", "fightB", "fightA", "fightA", "fightB"]);
        for (bar, c) in p.iter().enumerate() {
            let bar = bar as i64;
            let s = stack(c, 3, 6);
            let (r, t, f) = (s[0], s[1], s[2]);
            for i in 0..8 {
                let v = if i == 0 {
                    96.0
                } else if i % 2 == 0 {
                    84.0
                } else {
                    70.0
                };
                w.note("drive", bar, i as f64 * 0.5, 0.42, if i % 2 == 0 { r - 12 } else { f - 12 }, v);
            }
            for i in 0..4 {
                w.note("bass", bar, i as f64, 0.8, floored(r - 24), if i == 0 { 98.0 } else { 86.0 });
            }
            w.note("timpani", bar, 0.0, 0.9, r - 12, 100.0);
            w.note("timpani", bar, 3.0, 0.4, f - 24, 84.0);
            w.hit("kick", bar, 0.0, 98.0);
            w.hit("kick", bar, 2.0, 90.0);
            w.hit("snare", bar, 1.0, 92.0);
            w.hit("snare", bar, 2.75, 54.0);
            w.hit("snare", bar, 3.0, 96.0);
            if bar % 4 == 3 {
                for i in 0..4 {
                    w.hit("tom", bar, 3.0 + i as f64 * 0.25, 72.0 + i as f64 * 8.0);
                }
            }
            if bar % 8 == 0 {
                w.hit("crash", bar, 0.0, 96.0);
            }
            if bar < 8 || bar >= 32 {
                for n in [r, t, f] {
                    w.note("brass", bar, 0.0, 0.45, n, 92.0);
                    w.note("brass", bar, 1.5, 0.4, n, 82.0);
                }
            }
            if bar >= 24 {
                for n in voicing(c, 57) {
                    w.note("choir", bar, 0.0, 3.9, n, if bar >= 32 { 66.0 } else { 58.0 });
                }
            }
            if (8..32).contains(&bar) {
                for n in voicing(c, 62) {
                    w.note("strings", bar, 0.0, 3.9, n, 52.0);
                }
            }
        }
        let (a, b) = (sea_tune("fightA"), sea_tune("fightB"));
        let d = Lay::default();
        lay(w, "brass", 8, &a, 100.0, d);
        lay(w, "brass", 16, &b, 102.0, d);
        lay(w, "fiddle", 24, &a, 98.0, d);
        lay(w, "strings", 24, &a, 80.0, Lay { octave: 1, legato: 0.96, ..d });
        lay(w, "brass", 32, &a, 104.0, d);
        lay(w, "horn", 32, &a, 92.0, Lay { octave: -1, ..d });
        lay(w, "brass", 40, &b, 106.0, d);
        lay(w, "horn", 40, &b, 94.0, Lay { octave: -1, ..d });
    })
}

/// src/systems/soundscape/seaScore.js seaScoreSongs: the six, by key (calm, open, storm, night, port, fight).
pub fn sea_score_songs() -> Vec<MadeSong> {
    vec![calm(), open(), storm(), night(), port(), fight()]
}

/// src/systems/soundscape/seaScore.js seaScoreFor's context.
#[derive(Clone, Debug, Default)]
pub struct SeaCtx {
    pub sailing: bool,
    pub aboard: bool,
    pub fight: bool,
    pub weather: String,
    pub night: bool,
    pub near_port: bool,
    pub way: f64,
}

/// src/systems/soundscape/seaScore.js seaScoreFor: what a helm hears, or None (not at a helm).
pub fn sea_score_for(c: Option<&SeaCtx>) -> Option<&'static str> {
    let c = c?;
    if c.aboard && c.fight {
        return Some(SEA_FIGHT);
    }
    if !c.sailing {
        return None;
    }
    Some(if c.fight {
        SEA_FIGHT
    } else if c.weather == "thunder" {
        SEA_STORM
    } else if c.near_port {
        SEA_PORT
    } else if c.night {
        SEA_NIGHT
    } else if !(c.way >= SEA_CALM_WAY) || c.weather == "fog" {
        SEA_CALM
    } else {
        SEA_OPEN
    })
}

/// src/systems/soundscape/seaScore.js seaSongMs: a song's own length.
pub fn sea_song_ms(name: &str) -> f64 {
    match SEA_SONGS.iter().find(|s| s.1 == name) {
        Some((k, _)) => {
            let (bpm, bars, beats) = sea_shape(k);
            (bars * beats) as f64 * 60_000.0 / bpm
        }
        None => 0.0,
    }
}

/// src/systems/soundscape/seaScore.js createSeaScore: the hold over the law.
pub struct SeaScore {
    pub current: Option<&'static str>,
    pending: Option<&'static str>,
    since: f64,
    fight_over_at: Option<f64>,
    pending_since: f64,
}

impl Default for SeaScore {
    fn default() -> Self {
        Self {
            current: None,
            pending: None,
            since: f64::NEG_INFINITY,
            fight_over_at: None,
            pending_since: f64::NEG_INFINITY,
        }
    }
}

impl SeaScore {
    fn take(&mut self, song: Option<&'static str>, now: f64) -> Option<&'static str> {
        self.current = song;
        self.since = now;
        self.pending = None;
        self.fight_over_at = None;
        song
    }
    /// The song now (`now` ms).
    pub fn want(&mut self, ctx: Option<&SeaCtx>, now: f64) -> Option<&'static str> {
        let law = sea_score_for(ctx);
        if law == Some(SEA_FIGHT) {
            self.fight_over_at = None;
            self.pending = None;
            return if self.current == law { self.current } else { self.take(law, now) };
        }
        if self.current == Some(SEA_FIGHT) && (law.is_some() || ctx.is_some_and(|c| c.aboard)) {
            let over = *self.fight_over_at.get_or_insert(now);
            if now - over < SEA_FIGHT_TAIL_MS {
                return self.current;
            }
            return self.take(law, now);
        }
        let Some(l) = law else {
            self.take(None, f64::NEG_INFINITY);
            return None;
        };
        if self.current.is_none() || (l == SEA_STORM && self.current != law) {
            return self.take(law, now);
        }
        if law == self.current {
            self.pending = None;
            return self.current;
        }
        if self.pending != law {
            self.pending = law;
            self.pending_since = now;
        }
        let cur = self.current.unwrap();
        if now - self.since >= SEA_SCORE_HOLD_MS.max(sea_song_ms(cur))
            && now - self.pending_since >= SEA_SCORE_SETTLE_MS
        {
            self.take(law, now);
        }
        self.current
    }
}

// ---- the arena's (src/systems/arena/arenaScore.js) ----

pub const ARENA_MARCH: &str = "ARENAMAR.HMI";
pub const ARENA_WIN: &str = "ARENAWIN.HMI";
pub const ARENA_SCORE_SILENCE: &str = "silence";
pub const ARENA_STING_MS: f64 = 9000.0;
/// (voice, channel, program, CC7, CC10) in MIX's order.
const ARENA_VOICES: [(&str, u8, i64, i64, i64); 7] = [
    ("trumpet", 0, 56, 118, 64),
    ("horn", 1, 60, 104, 48),
    ("tuba", 2, 58, 108, 64),
    ("strings", 3, 48, 92, 82),
    ("choir", 4, 52, 96, 70),
    ("timpani", 5, 47, 110, 64),
    ("bells", 6, 14, 88, 76),
];

struct ArenaWriter(Vec<SongEvent>);
impl ArenaWriter {
    fn note(&mut self, voice: &str, bar: i64, beat: f64, beats: f64, note: i64, vel: f64) {
        let channel = if voice == "kit" { KIT_CH } else { ARENA_VOICES.iter().find(|v| v.0 == voice).unwrap().1 };
        self.0.push(SongEvent::NoteOn {
            tick: crate::made::js_round((bar as f64 * 4.0 + beat) * SCORE_TPQ as f64) as i64,
            channel,
            note,
            velocity: clamp_vel(vel),
            duration: (crate::made::js_round(beats * SCORE_TPQ as f64) as i64).max(1),
        });
    }
    fn named(&mut self, voice: &str, bar: i64, beat: f64, beats: f64, n: &str, vel: f64) {
        self.note(voice, bar, beat, beats, midi_note(n), vel);
    }
    fn hit(&mut self, k: &str, bar: i64, beat: f64, vel: f64) {
        let key = match k {
            "kick" => 36,
            "snare" => 38,
            "rim" => 37,
            "crash" => 49,
            "ride" => 51,
            _ => 45,
        };
        self.note("kit", bar, beat, 0.25, key, vel);
    }
}

fn make_arena(name: &'static str, bpm: f64, bars: i64, write: impl FnOnce(&mut ArenaWriter), level: f64) -> MadeSong {
    let mut w = ArenaWriter(vec![]);
    write(&mut w);
    let mut events = w.0;
    for &(_, channel, program, lv, pan) in &ARENA_VOICES {
        events.push(SongEvent::ProgramChange { tick: 0, channel, program });
        events.push(SongEvent::Controller { tick: 0, channel, controller: 7, value: lv });
        events.push(SongEvent::Controller { tick: 0, channel, controller: 10, value: pan });
    }
    events.push(SongEvent::Controller { tick: 0, channel: KIT_CH, controller: 7, value: 108 });
    sort_events(&mut events);
    MadeSong {
        name,
        beats_per_minute: bpm,
        seconds_per_tick: 60.0 / (bpm * SCORE_TPQ as f64),
        events,
        duration_ticks: bars * 4 * SCORE_TPQ,
        seamless: true,
        level,
    }
}

const PROG: [&str; 8] = ["Bb", "Eb", "F", "Bb", "Bb", "Gm", "Cm", "F"];
fn arena_chord(c: &str) -> (&'static str, &'static str, [&'static str; 3]) {
    match c {
        "Bb" => ("Bb1", "F2", ["Bb3", "D4", "F4"]),
        "Eb" => ("Eb2", "Bb1", ["Bb3", "Eb4", "G4"]),
        "F" => ("F1", "C2", ["A3", "C4", "F4"]),
        "Gm" => ("G1", "D2", ["Bb3", "D4", "G4"]),
        _ => ("C2", "G1", ["C4", "Eb4", "G4"]),
    }
}
const CALL: [&[(&str, f64)]; 8] = [
    &[("F4", 1.0), ("Bb4", 1.5), ("Bb4", 0.5), ("Bb4", 1.0)],
    &[("C5", 1.0), ("Bb4", 0.5), ("G4", 0.5), ("Eb5", 2.0)],
    &[("D5", 1.5), ("C5", 0.5), ("A4", 1.0), ("F4", 1.0)],
    &[("Bb4", 3.0), ("F4", 1.0)],
    &[("D5", 1.0), ("F5", 1.5), ("D5", 0.5), ("Bb4", 1.0)],
    &[("G4", 1.0), ("Bb4", 1.0), ("D5", 1.0), ("G5", 1.0)],
    &[("Eb5", 1.5), ("D5", 0.5), ("C5", 1.0), ("A4", 1.0)],
    &[("Bb4", 2.0), ("F4", 1.0), ("Bb4", 1.0)],
];

fn march() -> MadeSong {
    make_arena(
        ARENA_MARCH,
        116.0,
        16,
        |w| {
            for bar in 0..16i64 {
                let (root, fifth, triad) = arena_chord(PROG[(bar % 8) as usize]);
                w.named("tuba", bar, 0.0, 0.9, root, 104.0);
                w.named("tuba", bar, 2.0, 0.9, fifth, 96.0);
                for n in triad {
                    w.named("strings", bar, 1.0, 0.8, n, 74.0);
                    w.named("strings", bar, 3.0, 0.8, n, 70.0);
                }
                w.named("timpani", bar, 0.0, 0.9, if bar % 4 == 2 { "F2" } else { "Bb1" }, 104.0);
                if bar % 4 == 3 {
                    for i in 0..8 {
                        w.named("timpani", bar, 2.0 + i as f64 * 0.25, 0.24, "F2", 70.0 + i as f64 * 5.0);
                    }
                }
                w.hit("kick", bar, 0.0, 104.0);
                w.hit("kick", bar, 2.0, 96.0);
                w.hit("snare", bar, 1.0, 100.0);
                w.hit("snare", bar, 1.75, 70.0);
                w.hit("snare", bar, 3.0, 102.0);
                for i in 0..4 {
                    w.hit("snare", bar, 3.25 + i as f64 * 0.1875, 64.0 + i as f64 * 8.0);
                }
                if bar % 8 == 0 {
                    w.hit("crash", bar, 0.0, 96.0);
                }
                if bar % 8 == 7 {
                    w.named("bells", bar, 3.0, 1.0, "F5", 70.0);
                }
            }
            for half in 0..2i64 {
                for (bb, notes) in CALL.iter().enumerate() {
                    let mut beat = 0.0;
                    for &(n, beats) in notes.iter() {
                        let bar = half * 8 + bb as i64;
                        w.named("trumpet", bar, beat, beats * 0.9, n, 112.0 + if beat == 0.0 { 8.0 } else { 0.0 });
                        if half == 1 {
                            w.note("horn", bar, beat, beats * 0.9, midi_note(n) - 12, 98.0);
                        }
                        beat += beats;
                    }
                }
            }
        },
        1.25,
    )
}

fn win() -> MadeSong {
    make_arena(
        ARENA_WIN,
        96.0,
        8,
        |w| {
            for i in 0..16 {
                w.named("timpani", 0, i as f64 * 0.25, 0.24, "Bb1", 56.0 + i as f64 * 4.0);
            }
            for (n, b, len) in [("F4", 0.0, 0.5), ("Bb4", 0.5, 0.5), ("D5", 1.0, 1.0), ("F5", 2.0, 2.0)] {
                w.named("trumpet", 1, b, len * 0.95, n, 124.0);
                w.note("horn", 1, b, len * 0.95, midi_note(n) - 12, 104.0);
            }
            for (n, b, len) in [("Eb5", 0.0, 1.0), ("D5", 1.0, 1.0), ("C5", 2.0, 1.0), ("D5", 3.0, 1.0)] {
                w.named("trumpet", 2, b, len * 0.95, n, 118.0);
            }
            w.named("trumpet", 3, 0.0, 4.0, "Bb4", 122.0);
            w.named("horn", 3, 0.0, 4.0, "F4", 108.0);
            for n in ["Bb3", "D4", "F4"] {
                w.named("strings", 1, 0.0, 11.0, n, 96.0);
                w.named("choir", 1, 0.0, 11.0, n, 100.0);
            }
            w.named("tuba", 1, 0.0, 11.0, "Bb1", 112.0);
            w.named("timpani", 1, 0.0, 1.0, "Bb1", 116.0);
            w.hit("crash", 1, 0.0, 108.0);
            w.hit("kick", 1, 0.0, 110.0);
            w.named("timpani", 3, 0.0, 1.0, "Bb1", 116.0);
            w.hit("crash", 3, 0.0, 104.0);
            w.named("bells", 3, 0.0, 4.0, "Bb5", 96.0);
        },
        1.45,
    )
}

/// src/systems/arena/arenaScore.js arenaScoreSongs: the march, then the fanfare.
pub fn arena_score_songs() -> Vec<MadeSong> {
    vec![march(), win()]
}

/// src/systems/arena/arenaScore.js arenaScoreFor: the floor's song for a bout's phase, or None (no bout).
pub fn arena_score_for(phase: Option<&str>, verdict_at: f64, now: f64) -> Option<&'static str> {
    match phase {
        None | Some("") | Some("done") => None,
        Some("call" | "walk" | "count" | "fight") => Some(ARENA_MARCH),
        _ if verdict_at.is_finite() && now - verdict_at < ARENA_STING_MS => Some(ARENA_WIN),
        _ => Some(ARENA_SCORE_SILENCE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_name_their_keys() {
        assert_eq!(midi_note("C4"), 60);
        assert_eq!(midi_note("Bb1"), 34);
        assert_eq!(midi_note("F#5"), 78);
    }
}
