//! The music synth: `src/systems/gmSynth.js`'s two-operator FM bank and drum kit, and the song player of
//! `src/systems/song/songPlayer.js` that voices an HMI song through it. The JS plays MIDI.BSA with this bank on
//! WebAudio, not with a SoundFont, so the port renders the same voices sample by sample: the same envelopes (WebAudio's
//! linear and exponential ramps), the same modulation index and its decay, the same channel volume (CC7), pan (CC10),
//! bend and sustain pedal, the same loop with one second of tail. The player's lookahead scheduler is not needed:
//! rendering in order, each event lands on its own sample.
//!
//! Not ported: a song's own voices, kit, press and tone (only songs made in code carry them; MIDI.BSA's carry none),
//! and the reverb send. Drum noise is a seeded generator, so it cannot match `Math.random` sample for sample.

use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;

use dfo_assets::hmi::{HmiEvent, HmiEventKind, HmiFile};

use crate::mix::equal_power;

pub const PERCUSSION_CHANNEL: u8 = 9;
/// The music's trim under the sound effects; MusicVolume scales it.
pub const MUSIC_GAIN: f64 = 0.22;
/// A song's next pass starts this long after the last one has rung out (s).
pub const LOOP_LEAD_SECONDS: f64 = 0.02;

const GM_FAMILIES: [&str; 16] = [
    "piano",
    "chromatic",
    "organ",
    "guitar",
    "bass",
    "strings",
    "ensemble",
    "brass",
    "reed",
    "pipe",
    "synthLead",
    "synthPad",
    "synthEffects",
    "ethnic",
    "percussive",
    "soundEffects",
];

/// One FM voice: carrier and modulator ratios, the modulation index and how fast it decays, the envelope and level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FmSpec {
    pub car: f64,
    pub modr: f64,
    pub index: f64,
    pub idx_decay: f64,
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
    pub gain: f64,
    pub program: u8,
    pub family: &'static str,
}

#[rustfmt::skip]
const FM_SPECS: [[f64; 9]; 16] = [
    // car, mod, index, idxDecay, attack, decay, sustain, release, gain
    [1.0, 1.0, 2.6, 0.3, 0.003, 0.55, 0.18, 0.3, 0.8],     // piano
    [1.0, 3.5, 4.0, 0.22, 0.002, 0.7, 0.04, 0.5, 0.7],     // chromatic
    [1.0, 2.0, 1.2, 2.0, 0.012, 0.06, 0.92, 0.1, 0.55],    // organ
    [1.0, 2.0, 3.2, 0.18, 0.004, 0.45, 0.16, 0.28, 0.7],   // guitar
    [1.0, 1.0, 2.0, 0.16, 0.006, 0.35, 0.45, 0.18, 0.95],  // bass
    [1.0, 1.0, 1.1, 1.2, 0.09, 0.3, 0.78, 0.4, 0.6],       // strings
    [1.0, 1.0, 1.4, 1.4, 0.13, 0.3, 0.82, 0.5, 0.55],      // ensemble
    [1.0, 1.0, 3.4, 0.55, 0.045, 0.22, 0.75, 0.22, 0.65],  // brass
    [1.0, 2.0, 2.4, 0.6, 0.03, 0.2, 0.78, 0.2, 0.55],      // reed
    [1.0, 2.0, 0.8, 1.0, 0.045, 0.15, 0.85, 0.2, 0.6],     // pipe
    [1.0, 1.0, 2.8, 0.7, 0.01, 0.25, 0.7, 0.2, 0.6],       // synthLead
    [1.0, 1.0, 1.0, 2.0, 0.26, 0.4, 0.82, 0.7, 0.5],       // synthPad
    [1.0, 1.41, 3.0, 0.8, 0.11, 0.5, 0.45, 0.55, 0.45],    // synthEffects
    [1.0, 3.0, 2.6, 0.2, 0.006, 0.4, 0.2, 0.28, 0.65],     // ethnic
    [1.0, 3.5, 5.0, 0.12, 0.002, 0.4, 0.02, 0.25, 0.75],   // percussive
    [1.0, 1.73, 2.0, 0.6, 0.02, 0.4, 0.25, 0.35, 0.45],    // soundEffects
];

/// `fmSpec`: the family's voice with the program's own overrides.
pub fn fm_spec(program: i64) -> FmSpec {
    let p = program.clamp(0, 127) as u8;
    let f = FM_SPECS[(p >> 3) as usize];
    let mut s = FmSpec {
        car: f[0],
        modr: f[1],
        index: f[2],
        idx_decay: f[3],
        attack: f[4],
        decay: f[5],
        sustain: f[6],
        release: f[7],
        gain: f[8],
        program: p,
        family: GM_FAMILIES[(p >> 3) as usize],
    };
    // (attack, decay, sustain, release, index and idxDecay where the program names them)
    type Own = (f64, f64, f64, f64, Option<(f64, f64)>);
    let own: Option<Own> = match p {
        6 => Some((0.002, 0.3, 0.04, 0.16, Some((3.8, 0.14)))), // harpsichord
        13 => Some((0.001, 0.22, 0.02, 0.16, None)),            // xylophone
        14 => Some((0.002, 1.6, 0.06, 1.2, Some((5.0, 0.5)))),  // tubular bells
        45 => Some((0.002, 0.22, 0.02, 0.14, Some((2.6, 0.12)))), // pizzicato strings
        46 => Some((0.002, 0.9, 0.05, 0.7, Some((2.2, 0.35)))), // orchestral harp
        47 => Some((0.002, 0.45, 0.02, 0.3, Some((4.2, 0.1)))), // timpani
        55 => Some((0.004, 0.3, 0.03, 0.22, Some((3.6, 0.16)))), // orchestra hit
        119 => Some((0.55, 0.1, 0.9, 0.08, Some((4.0, 1.5)))),  // reverse cymbal
        _ => None,
    };
    if let Some((a, d, su, r, idx)) = own {
        (s.attack, s.decay, s.sustain, s.release) = (a, d, su, r);
        if let Some((i, id)) = idx {
            (s.index, s.idx_decay) = (i, id);
        }
    }
    s
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumKind {
    Tone,
    Noise,
}

/// One drum: a falling sine (`drop` the multiple its pitch falls to; 1 holds) or band-passed noise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrumSpec {
    pub note: u8,
    pub kind: DrumKind,
    pub hz: f64,
    pub attack: f64,
    pub decay: f64,
    pub gain: f64,
    pub drop: f64,
    /// The note asked for (the kit answers with its nearest drum).
    pub key: u8,
}

#[rustfmt::skip]
const DRUMS: [(u8, bool, f64, f64, f64, f64, f64); 53] = [
    // note, noise?, hz, attack, decay, gain, drop (0.5 where the JS names none)
    (35, false, 55.0, 0.002, 0.28, 1.0, 0.5), (36, false, 60.0, 0.002, 0.24, 1.0, 0.5),
    (37, true, 2500.0, 0.001, 0.05, 0.55, 0.5), (38, true, 1800.0, 0.001, 0.16, 0.75, 0.5),
    (39, true, 1500.0, 0.001, 0.12, 0.65, 0.5), (40, true, 2000.0, 0.001, 0.14, 0.75, 0.5),
    (41, false, 90.0, 0.002, 0.28, 0.8, 0.5), (42, true, 7000.0, 0.001, 0.06, 0.45, 0.5),
    (43, false, 110.0, 0.002, 0.26, 0.8, 0.5), (44, true, 6500.0, 0.001, 0.08, 0.4, 0.5),
    (45, false, 130.0, 0.002, 0.24, 0.8, 0.5), (46, true, 6000.0, 0.001, 0.32, 0.45, 0.5),
    (47, false, 165.0, 0.002, 0.22, 0.8, 0.5), (48, false, 195.0, 0.002, 0.21, 0.8, 0.5),
    (49, true, 4500.0, 0.002, 0.9, 0.55, 0.5), (50, false, 230.0, 0.002, 0.2, 0.8, 0.5),
    (51, true, 5500.0, 0.002, 0.5, 0.4, 0.5), (52, true, 4000.0, 0.002, 0.7, 0.5, 0.5),
    (53, false, 2200.0, 0.001, 0.4, 0.45, 1.0), (54, true, 9000.0, 0.001, 0.12, 0.55, 0.5),
    (55, true, 6500.0, 0.002, 0.35, 0.45, 0.5), (56, false, 800.0, 0.001, 0.22, 0.55, 1.0),
    (57, true, 4200.0, 0.002, 0.85, 0.55, 0.5), (58, true, 3000.0, 0.002, 0.45, 0.45, 0.5),
    (59, true, 5200.0, 0.002, 0.55, 0.4, 0.5), (60, false, 400.0, 0.001, 0.13, 0.7, 0.8),
    (61, false, 300.0, 0.001, 0.15, 0.7, 0.8), (62, false, 360.0, 0.001, 0.09, 0.65, 0.8),
    (63, false, 330.0, 0.001, 0.2, 0.7, 0.8), (64, false, 240.0, 0.001, 0.24, 0.7, 0.8),
    (65, false, 520.0, 0.001, 0.18, 0.65, 0.85), (66, false, 420.0, 0.001, 0.2, 0.65, 0.85),
    (67, false, 1050.0, 0.001, 0.18, 0.55, 1.0), (68, false, 850.0, 0.001, 0.2, 0.55, 1.0),
    (69, true, 8000.0, 0.001, 0.07, 0.4, 0.5), (70, true, 8500.0, 0.001, 0.06, 0.4, 0.5),
    (71, false, 2300.0, 0.002, 0.12, 0.4, 1.0), (72, false, 2300.0, 0.002, 0.35, 0.4, 1.0),
    (73, true, 2200.0, 0.002, 0.1, 0.45, 0.5), (74, true, 2200.0, 0.002, 0.3, 0.45, 0.5),
    (75, false, 2400.0, 0.001, 0.06, 0.6, 1.0), (76, false, 2000.0, 0.001, 0.07, 0.55, 1.0),
    (77, false, 1600.0, 0.001, 0.08, 0.55, 1.0), (78, false, 600.0, 0.002, 0.1, 0.5, 0.9),
    (79, false, 500.0, 0.002, 0.25, 0.5, 0.9), (80, false, 6000.0, 0.001, 0.08, 0.35, 1.0),
    (81, false, 6000.0, 0.001, 0.6, 0.35, 1.0), (82, true, 9000.0, 0.001, 0.07, 0.4, 0.5),
    (83, false, 5000.0, 0.001, 0.3, 0.4, 1.0), (84, true, 7500.0, 0.002, 0.7, 0.35, 0.5),
    (85, true, 4000.0, 0.001, 0.05, 0.5, 0.5), (86, false, 90.0, 0.002, 0.16, 0.85, 0.5),
    (87, false, 80.0, 0.002, 0.4, 0.85, 0.5),
];

/// `percussionSpec`: the nearest drum to `note` (the lower one on a tie).
pub fn percussion_spec(note: i64) -> DrumSpec {
    let n = note.clamp(0, 127) as u8;
    let d = DRUMS
        .iter()
        .min_by_key(|d| (d.0 as i64 - n as i64).abs())
        .unwrap();
    DrumSpec {
        note: d.0,
        kind: if d.1 { DrumKind::Noise } else { DrumKind::Tone },
        hz: d.2,
        attack: d.3,
        decay: d.4,
        gain: d.5,
        drop: d.6,
        key: n,
    }
}

pub fn note_to_hz(note: f64) -> f64 {
    440.0 * 2f64.powf((note - 69.0) / 12.0)
}

/// `velocityGain` (and `volumeGain`, the same curve for CC7): (v / 127)^2.
pub fn velocity_gain(v: f64) -> f64 {
    let v = v.clamp(0.0, 127.0) / 127.0;
    v * v
}

/// `panPosition`: CC10 to [-1, 1], 64 the centre.
pub fn pan_position(v: f64) -> f64 {
    (v.clamp(0.0, 127.0) - 64.0) / 63.0
}

/// `bendCents`: a 14-bit bend to cents over a two-semitone range.
pub fn bend_cents(v: f64) -> f64 {
    ((v.clamp(0.0, 16383.0) - 8192.0) / 8192.0) * 2.0 * 100.0
}

/// `musicGain`: the music master, MUSIC_GAIN times the MusicVolume setting (clamped to [0, 1]); 0 while muted.
pub fn music_gain(music_volume: f64, muted: bool) -> f64 {
    if muted {
        0.0
    } else {
        MUSIC_GAIN
            * if music_volume.is_nan() {
                0.0
            } else {
                music_volume.clamp(0.0, 1.0)
            }
    }
}

/// `noteSeconds`: a held length always finite and at least 0.05 s; no length is 0.2 s.
pub fn note_seconds(d: Option<f64>) -> f64 {
    let raw = match d {
        Some(x) if x != 0.0 && !x.is_nan() => x,
        _ => 0.2,
    };
    0.05f64.max(if raw.is_finite() { raw } else { 0.2 })
}

/// One channel's state as the player folds it: program, CC7 gain, CC10 pan, bend in cents.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelState {
    pub program: u8,
    pub volume: f64,
    pub pan: f64,
    pub bend: f64,
}

/// `freshChannelState`: CC7 starts full, so a song that never sends one is not silent.
pub fn fresh_channel_state() -> [ChannelState; 16] {
    [ChannelState {
        program: 0,
        volume: 1.0,
        pan: 0.0,
        bend: 0.0,
    }; 16]
}

/// `applyChannelEvents`: fold programs, bends, CC7 and CC10 onto the state.
pub fn apply_channel_events(state: &mut [ChannelState; 16], events: &[HmiEvent]) {
    for e in events {
        let Some(c) = e.channel else { continue };
        let ch = &mut state[(c & 0x0f) as usize];
        match e.kind {
            HmiEventKind::ProgramChange { program } => ch.program = program,
            HmiEventKind::PitchBend { value } => ch.bend = bend_cents(value as f64),
            HmiEventKind::Controller {
                controller: 7,
                value,
            } => ch.volume = velocity_gain(value as f64),
            HmiEventKind::Controller {
                controller: 10,
                value,
            } => ch.pan = pan_position(value as f64),
            _ => {}
        }
    }
}

/// `eventsInWindow`: the tick-ordered events in [from, to).
pub fn events_in_window(events: &[HmiEvent], from: f64, to: f64) -> &[HmiEvent] {
    let lo = events.partition_point(|e| (e.tick as f64) < from);
    let hi = lo + events[lo..].partition_point(|e| (e.tick as f64) < to);
    &events[lo..hi]
}

/// `sustainIntervals`: per channel, the [down, up) tick spans the CC64 pedal is down (64 and over is down); a pedal
/// left down closes at `end_tick`.
pub fn sustain_intervals(events: &[HmiEvent], end_tick: u64) -> BTreeMap<u8, Vec<(u64, u64)>> {
    let mut by: BTreeMap<u8, Vec<(u64, u64)>> = BTreeMap::new();
    // open pedals in the order they went down, as the JS Map iterates
    let mut open: Vec<(u8, u64)> = Vec::new();
    for e in events {
        let (
            HmiEventKind::Controller {
                controller: 64,
                value,
            },
            Some(ch),
        ) = (&e.kind, e.channel)
        else {
            continue;
        };
        let at = open.iter().position(|o| o.0 == ch);
        match (*value >= 64, at) {
            (true, None) => open.push((ch, e.tick)),
            (false, Some(i)) => by.entry(ch).or_default().push((open.remove(i).1, e.tick)),
            _ => {}
        }
    }
    for (ch, tick) in open {
        by.entry(ch).or_default().push((tick, tick.max(end_tick)));
    }
    by
}

/// `sustainedDuration`: a note whose end falls while the pedal is down rings until it lifts; the pedal never shortens.
pub fn sustained_duration(start: u64, duration: u64, intervals: Option<&[(u64, u64)]>) -> u64 {
    let end = start + duration;
    for &(down, up) in intervals.unwrap_or(&[]) {
        if end >= down && end < up {
            return up - start;
        }
    }
    duration
}

/// An AudioParam's automation as the JS writes it: a start value, then ramps to values at times (linear or
/// exponential), and set-value steps. The value at `t` follows the Web Audio spec.
#[derive(Debug, Clone)]
pub(crate) struct Param {
    pub(crate) start: f64,
    /// (time, value, kind): kind 0 set, 1 linear ramp, 2 exponential ramp.
    pub(crate) events: Vec<(f64, f64, u8)>,
}

impl Param {
    pub(crate) fn value(&self, t: f64) -> f64 {
        let (mut t0, mut v0) = (f64::NEG_INFINITY, self.start);
        for &(t1, v1, kind) in &self.events {
            if t < t1 {
                if kind == 0 || t <= t0 {
                    return v0;
                }
                let x = (t - t0) / (t1 - t0);
                return if kind == 1 {
                    v0 + (v1 - v0) * x
                } else if v0 * v1 <= 0.0 {
                    // the spec holds an exponential ramp that would cross or touch zero
                    v0
                } else {
                    v0 * (v1 / v0).powf(x)
                };
            }
            (t0, v0) = (t1, v1);
        }
        v0
    }
}

enum VoiceKind {
    /// Carrier and modulator phases, the carrier's and modulator's Hz, and the modulator's depth.
    Fm {
        car_phase: f64,
        mod_phase: f64,
        car_hz: f64,
        mod_hz: f64,
        depth: Param,
    },
    Tone {
        phase: f64,
        hz: Param,
    },
    /// A bandpass biquad over noise: coefficients b0, b2, a1, a2 (b1 is 0) and its two states.
    Noise {
        b0: f64,
        b2: f64,
        a1: f64,
        a2: f64,
        x: [f64; 2],
        y: [f64; 2],
        seed: u32,
    },
}

struct Voice {
    channel: usize,
    /// Its bend in cents: set as it starts, moved by its channel's bends while it sounds (not by a loop's reset).
    bend: f64,
    start: f64,
    stop: f64,
    gains: (f64, f64),
    env: Param,
    kind: VoiceKind,
}

/// The song player: voices an HMI song through the FM bank into stereo samples, looping it as the JS player does.
/// Time is the player's own clock in seconds, advanced by `render`.
pub struct SongPlayer {
    pub sample_rate: f64,
    pub looping: bool,
    song: Option<Arc<HmiFile>>,
    sustain: BTreeMap<u8, Vec<(u64, u64)>>,
    state: [ChannelState; 16],
    /// The CC7 gain each channel's bus stands at (the JS channel gain node).
    channel_gain: [f64; 16],
    next: usize,
    origin: f64,
    now: f64,
    voices: Vec<Voice>,
    fader: Param,
    master: Param,
    noise_seed: u32,
}

impl SongPlayer {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            looping: true,
            song: None,
            sustain: BTreeMap::new(),
            state: fresh_channel_state(),
            channel_gain: [1.0; 16],
            next: 0,
            origin: 0.0,
            now: 0.0,
            voices: Vec::new(),
            fader: Param {
                start: 1.0,
                events: Vec::new(),
            },
            master: Param {
                start: music_gain(0.5, false),
                events: Vec::new(),
            },
            noise_seed: 0x9e37_79b9,
        }
    }

    pub fn playing(&self) -> bool {
        self.song.is_some()
    }
    pub fn song(&self) -> Option<&Arc<HmiFile>> {
        self.song.as_ref()
    }
    /// The player's clock (s).
    pub fn now(&self) -> f64 {
        self.now
    }

    /// Start a song from its top (the same song already playing goes on). False for a song with no events.
    pub fn play(&mut self, song: Arc<HmiFile>) -> bool {
        if song.events.is_empty() {
            return false;
        }
        if self.song.as_ref().is_some_and(|s| Arc::ptr_eq(s, &song)) {
            return true;
        }
        self.stop();
        self.sustain = sustain_intervals(&song.events, song.duration_ticks);
        self.song = Some(song);
        self.rewind(0.06);
        true
    }

    /// Silence at once: every voice cut, the song let go.
    pub fn stop(&mut self) {
        self.song = None;
        self.voices.clear();
    }

    /// `rampFader`: the fader to `level` over `seconds` from where it stands (at once for 0).
    pub fn fade_to(&mut self, level: f64, seconds: f64) {
        ramp(&mut self.fader, self.now, level, seconds);
    }

    /// `resyncGain`: the master to the MusicVolume setting over 50 ms.
    pub fn set_volume(&mut self, music_volume: f64, muted: bool) {
        ramp(
            &mut self.master,
            self.now,
            music_gain(music_volume, muted),
            0.05,
        );
    }

    fn rewind(&mut self, lead: f64) {
        self.state = fresh_channel_state();
        self.channel_gain = [1.0; 16];
        self.next = 0;
        self.origin = self.now + lead;
    }

    /// Render interleaved stereo frames into `out` (its length / 2 frames), mixing into what is there.
    pub fn render(&mut self, out: &mut [f32]) {
        let dt = 1.0 / self.sample_rate;
        for frame in out.chunks_exact_mut(2) {
            self.advance();
            let (mut l, mut r) = (0.0, 0.0);
            let now = self.now;
            for v in &mut self.voices {
                if now < v.start || now >= v.stop {
                    continue;
                }
                let s = voice_sample(v, now, dt, v.bend) * self.channel_gain[v.channel];
                l += s * v.gains.0;
                r += s * v.gains.1;
            }
            let g = self.master.value(now) * self.fader.value(now);
            frame[0] += (l * g) as f32;
            frame[1] += (r * g) as f32;
            self.now += dt;
        }
        let now = self.now;
        self.voices.retain(|v| v.stop > now);
    }

    /// Voice every event due by now, and loop once the song and a second of tail have run.
    fn advance(&mut self) {
        let Some(song) = self.song.as_ref() else {
            return;
        };
        let spt = song.seconds_per_tick();
        let due = song
            .events
            .get(self.next)
            .is_some_and(|e| self.origin + e.tick as f64 * spt <= self.now);
        let tail = self.now - self.origin > song.duration_ticks as f64 * spt + 1.0;
        if !due && !tail {
            return;
        }
        let song = Arc::clone(song);
        while let Some(e) = song.events.get(self.next) {
            let when = self.origin + e.tick as f64 * spt;
            if when > self.now {
                break;
            }
            self.next += 1;
            self.event(e, when, spt);
        }
        if tail {
            if !self.looping {
                self.stop();
                return;
            }
            self.rewind(LOOP_LEAD_SECONDS);
        }
    }

    fn event(&mut self, e: &HmiEvent, when: f64, spt: f64) {
        apply_channel_events(&mut self.state, std::slice::from_ref(e));
        let Some(c) = e.channel else { return };
        let ch = (c & 0x0f) as usize;
        match e.kind {
            HmiEventKind::Controller {
                controller: 7,
                value,
            } => self.channel_gain[ch] = velocity_gain(value as f64),
            HmiEventKind::PitchBend { .. } => {
                for v in self
                    .voices
                    .iter_mut()
                    .filter(|v| v.channel == ch && v.stop > when)
                {
                    v.bend = self.state[ch].bend;
                }
            }
            HmiEventKind::NoteOn {
                note,
                velocity,
                duration,
            } if velocity > 0 => {
                let held = sustained_duration(
                    e.tick,
                    duration as u64,
                    self.sustain.get(&c).map(Vec::as_slice),
                );
                self.voice(
                    ch,
                    note,
                    velocity,
                    when,
                    note_seconds(Some(held as f64 * spt)),
                );
            }
            _ => {}
        }
    }

    /// `_voice`: one note, an FM pair or a drum.
    fn voice(&mut self, ch: usize, note: u8, velocity: u8, t0: f64, dur: f64) {
        let amp = velocity_gain(velocity as f64);
        let state = self.state[ch];
        // a centred channel takes no panner: WebAudio up-mixes the mono voice to both speakers whole
        let gains = if state.pan != 0.0 {
            equal_power(state.pan)
        } else {
            (1.0, 1.0)
        };
        if ch as u8 == PERCUSSION_CHANNEL {
            let d = percussion_spec(note as i64);
            let peak = amp * d.gain;
            let env = Param {
                start: 0.0,
                events: vec![
                    (t0, 0.0, 0),
                    (t0 + d.attack, peak, 1),
                    (t0 + d.attack + d.decay, 0.0001, 2),
                ],
            };
            let kind = match d.kind {
                DrumKind::Tone => {
                    let mut hz = Param {
                        start: d.hz,
                        events: vec![(t0, d.hz, 0)],
                    };
                    if d.drop != 1.0 {
                        hz.events.push((t0 + d.decay, d.hz * d.drop, 2));
                    }
                    VoiceKind::Tone { phase: 0.0, hz }
                }
                DrumKind::Noise => {
                    let w0 = TAU * d.hz / self.sample_rate;
                    let alpha = w0.sin() / (2.0 * 1.2);
                    let a0 = 1.0 + alpha;
                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(747796405)
                        .wrapping_add(2891336453);
                    VoiceKind::Noise {
                        b0: alpha / a0,
                        b2: -alpha / a0,
                        a1: -2.0 * w0.cos() / a0,
                        a2: (1.0 - alpha) / a0,
                        x: [0.0; 2],
                        y: [0.0; 2],
                        seed: self.noise_seed | 1,
                    }
                }
            };
            self.voices.push(Voice {
                bend: state.bend,
                channel: ch,
                start: t0,
                stop: t0 + d.attack + d.decay + 0.02,
                gains,
                env,
                kind,
            });
            return;
        }
        let s = fm_spec(state.program as i64);
        let hz = note_to_hz(note as f64);
        let (t_a, t_d) = (t0 + s.attack, t0 + s.attack + s.decay);
        let t_off = t_d.max(t0 + dur);
        let end = t_off + s.release;
        let peak = amp * s.gain;
        let sustain = (peak * s.sustain).max(0.0001);
        let env = Param {
            start: 0.0001,
            events: vec![
                (t0, 0.0001, 0),
                (t_a, peak.max(0.0001), 1),
                (t_d, sustain, 2),
                (t_off, sustain, 0),
                (end, 0.0001, 2),
            ],
        };
        let depth = (s.index * hz).max(1.0);
        let depth = Param {
            start: depth,
            events: vec![
                (t0, depth, 0),
                (t0 + s.idx_decay.max(0.02), (depth * 0.12).max(1.0), 2),
            ],
        };
        let kind = VoiceKind::Fm {
            car_phase: 0.0,
            mod_phase: 0.0,
            car_hz: hz * s.car,
            mod_hz: hz * s.modr,
            depth,
        };
        self.voices.push(Voice {
            bend: state.bend,
            channel: ch,
            start: t0,
            stop: end + 0.02,
            gains,
            env,
            kind,
        });
    }
}

/// `rampFader`'s shape: hold where the param stands now, then a linear ramp (or a step at once for 0 s).
pub(crate) fn ramp(p: &mut Param, now: f64, level: f64, seconds: f64) {
    let at = p.value(now);
    let kind = if seconds > 0.0 { 1 } else { 0 };
    *p = Param {
        start: at,
        events: vec![(now, at, 0), (now + seconds.max(0.0), level, kind)],
    };
}

/// One sample of a voice at `t`, advancing its oscillator by `dt`. `bend` is its bend in cents now.
fn voice_sample(v: &mut Voice, t: f64, dt: f64, bend: f64) -> f64 {
    let env = v.env.value(t);
    match &mut v.kind {
        VoiceKind::Fm {
            car_phase,
            mod_phase,
            car_hz,
            mod_hz,
            depth,
        } => {
            // WebAudio's detune scales an oscillator's whole computed frequency, its modulation included
            let detune = 2f64.powf(bend / 1200.0);
            let m = mod_phase.sin() * depth.value(t);
            let out = car_phase.sin();
            *mod_phase = (*mod_phase + TAU * *mod_hz * detune * dt) % TAU;
            *car_phase = (*car_phase + TAU * (*car_hz + m) * detune * dt).rem_euclid(TAU);
            out * env
        }
        VoiceKind::Tone { phase, hz } => {
            let out = phase.sin();
            *phase = (*phase + TAU * hz.value(t) * dt) % TAU;
            out * env
        }
        VoiceKind::Noise {
            b0,
            b2,
            a1,
            a2,
            x,
            y,
            seed,
        } => {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            let n = *seed as f64 / u32::MAX as f64 * 2.0 - 1.0;
            let out = *b0 * n + *b2 * x[1] - *a1 * y[0] - *a2 * y[1];
            *x = [n, x[0]];
            *y = [out, y[0]];
            out * env
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_follow_webaudio_ramps() {
        let p = Param {
            start: 0.0,
            events: vec![(1.0, 0.0, 0), (2.0, 1.0, 1), (3.0, 0.01, 2)],
        };
        assert_eq!(p.value(0.5), 0.0);
        assert!((p.value(1.5) - 0.5).abs() < 1e-12);
        assert!((p.value(2.5) - 0.1).abs() < 1e-12);
        assert_eq!(p.value(9.0), 0.01);
    }

    #[test]
    fn a_ringing_note_keeps_its_bend_across_the_loop_seam() {
        let ev = |tick, kind| HmiEvent {
            tick,
            channel: Some(0),
            track: 0,
            kind,
        };
        let song = HmiFile {
            name: "T".into(),
            header_resolution: 480,
            beats_per_minute: 120,
            tracks: vec![],
            events: vec![
                ev(0, HmiEventKind::PitchBend { value: 16383 }),
                // tubular bells: a 1.6 s decay and 1.2 s release ring past the 1 s tail
                ev(0, HmiEventKind::ProgramChange { program: 14 }),
                ev(
                    0,
                    HmiEventKind::NoteOn {
                        note: 60,
                        velocity: 100,
                        duration: 1,
                    },
                ),
            ],
            duration_ticks: 1,
            source_name: String::new(),
        };
        let mut p = SongPlayer::new(1000.0);
        p.play(Arc::new(song));
        let mut buf = vec![0f32; 2 * 1500];
        p.render(&mut buf);
        assert!(
            p.voices.len() >= 2,
            "the loop's second note sounds beside the first"
        );
        assert!(
            p.voices.iter().all(|v| (v.bend - 199.98).abs() < 0.01),
            "{:?}",
            p.voices.iter().map(|v| v.bend).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_fade_turns_round_where_it_stands() {
        let mut p = Param {
            start: 1.0,
            events: Vec::new(),
        };
        ramp(&mut p, 0.0, 0.0, 1.0);
        assert!((p.value(0.5) - 0.5).abs() < 1e-12);
        ramp(&mut p, 0.5, 1.0, 1.0);
        assert!((p.value(0.5) - 0.5).abs() < 1e-12);
        assert!((p.value(1.0) - 0.75).abs() < 1e-12);
        ramp(&mut p, 2.0, 0.3, 0.0);
        assert_eq!(p.value(2.0), 0.3);
    }
}
