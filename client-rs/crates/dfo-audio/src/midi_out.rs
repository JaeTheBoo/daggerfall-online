//! The songs on a MIDI device, ported from `src/systems/midiOut.js`: the bytes each channel event becomes, the CC7
//! scaled under the player's volume, a channel's reset and quiet messages, the stall skip's state keys and the
//! Audio row's next pick. Also the intro theme's clock and level (`src/systems/introTheme.js`).

/// One channel event the device may be sent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MidiEvent {
    NoteOn { ch: i32, note: f64, velocity: f64 },
    NoteOff { ch: i32, note: f64, velocity: f64 },
    PolyPressure { ch: i32, note: f64, pressure: f64 },
    Controller { ch: i32, controller: f64, value: f64 },
    ProgramChange { ch: i32, program: f64 },
    ChannelPressure { ch: i32, pressure: f64 },
    PitchBend { ch: i32, value: f64 },
}

pub const MIDI_GAP_S: f64 = 0.001;

fn clamp7(v: f64) -> u8 {
    if v.is_nan() {
        0
    } else {
        v.trunc().clamp(0.0, 127.0) as u8
    }
}

/// midiMessage: an event's bytes; None for a channel outside 0..15.
pub fn midi_message(e: &MidiEvent) -> Option<Vec<u8>> {
    use MidiEvent::*;
    let ch = match *e {
        NoteOn { ch, .. }
        | NoteOff { ch, .. }
        | PolyPressure { ch, .. }
        | Controller { ch, .. }
        | ProgramChange { ch, .. }
        | ChannelPressure { ch, .. }
        | PitchBend { ch, .. } => ch,
    };
    if !(0..=15).contains(&ch) {
        return None;
    }
    let c = ch as u8;
    Some(match *e {
        NoteOn { note, velocity, .. } => vec![0x90 | c, clamp7(note), clamp7(velocity)],
        NoteOff { note, velocity, .. } => vec![0x80 | c, clamp7(note), clamp7(velocity)],
        PolyPressure { note, pressure, .. } => vec![0xa0 | c, clamp7(note), clamp7(pressure)],
        Controller { controller, value, .. } => vec![0xb0 | c, clamp7(controller), clamp7(value)],
        ProgramChange { program, .. } => vec![0xc0 | c, clamp7(program)],
        ChannelPressure { pressure, .. } => vec![0xd0 | c, clamp7(pressure)],
        PitchBend { value, .. } => {
            let v = if value.is_nan() { 0 } else { value.trunc().clamp(0.0, 16383.0) as u16 };
            vec![0xe0 | c, (v & 0x7f) as u8, (v >> 7) as u8]
        }
    })
}

/// scaledVolume: a CC7 under a gain, applied under the square root (GM's CC7 law is the square).
pub fn scaled_volume(raw: f64, scale: f64) -> u8 {
    let g = if scale.is_finite() && scale > 0.0 { scale } else { 0.0 };
    // Math.round: halves go up.
    (clamp7(raw) as f64 * g.sqrt() + 0.5).floor().clamp(0.0, 127.0) as u8
}

/// What a channel is told as a song begins.
pub fn channel_reset_messages(ch: u8) -> [Vec<u8>; 4] {
    [vec![0xb0 | ch, 121, 0], vec![0xc0 | ch, 0], vec![0xb0 | ch, 10, 64], vec![0xe0 | ch, 0, 64]]
}

/// What a channel is told when a song stops.
pub fn channel_quiet_messages(ch: u8) -> [Vec<u8>; 2] {
    [vec![0xb0 | ch, 64, 0], vec![0xb0 | ch, 123, 0]]
}

/// stateKey: the key a control event's last value is kept under for the stall skip.
pub fn state_key(e: &MidiEvent) -> Option<String> {
    use MidiEvent::*;
    match *e {
        Controller { ch, controller, .. } => (controller < 120.0).then(|| format!("c{ch}:{controller}")),
        ProgramChange { ch, .. } => Some(format!("programChange{ch}")),
        PitchBend { ch, .. } => Some(format!("pitchBend{ch}")),
        ChannelPressure { ch, .. } => Some(format!("channelPressure{ch}")),
        _ => None,
    }
}

/// nextMidiOut: the row's next pick after `current` among the outputs' names, by distinct name.
pub fn next_midi_out(current: &str, outputs: &[&str]) -> String {
    let mut names: Vec<&str> = vec![""];
    for n in outputs {
        if !names.contains(n) {
            names.push(n);
        }
    }
    match names.iter().position(|n| *n == current) {
        None => names[1.min(names.len() - 1)].to_string(),
        Some(at) => names[(at + 1) % names.len()].to_string(),
    }
}

// ---- src/systems/introTheme.js ---------------------------------------------------------------------------------------------------

pub const INTRO_THEME_GAIN: f64 = 0.82;
pub const MENU_THEME_GAIN: f64 = 0.26;
pub const THEME_LOAD_TIMEOUT_MS: f64 = 15000.0;
pub const THEME_START_LEAD_S: f64 = 0.06;

/// audibleContextTime: the device time heard at a presentation time. `stamp` the output timestamp (context s,
/// performance ms); else the current time less the output latency.
pub fn audible_context_time(
    stamp: Option<(f64, f64)>,
    current: f64,
    latency: Option<f64>,
    presentation_ms: f64,
) -> f64 {
    match stamp {
        Some((ctx, perf)) if perf > 0.0 && ctx.is_finite() => ctx + (presentation_ms - perf) / 1000.0,
        _ => current - latency.unwrap_or(0.0).max(0.0),
    }
}

/// The intro theme's clock: never goes back, held while the device is not running.
#[derive(Default)]
pub struct IntroClock {
    pub started_at: Option<f64>,
    pub last: f64,
}

impl IntroClock {
    pub fn start(&mut self, current: f64) {
        self.started_at.get_or_insert(current + THEME_START_LEAD_S);
    }
    pub fn time(&mut self, running: bool, audible: f64) -> f64 {
        let Some(s) = self.started_at else { return 0.0 };
        if running {
            self.last = self.last.max((audible - s).max(0.0));
        }
        self.last
    }
}

/// setLevel's target gain: the level under the music volume, both clamped to 0..1.
pub fn intro_level(level: f64, music_volume: f64) -> f64 {
    level.clamp(0.0, 1.0) * music_volume.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_clamp_and_picks_walk_by_name() {
        assert_eq!(midi_message(&MidiEvent::NoteOn { ch: 3, note: 200.0, velocity: -4.0 }), Some(vec![0x93, 127, 0]));
        assert_eq!(midi_message(&MidiEvent::PitchBend { ch: 0, value: 8192.0 }), Some(vec![0xe0, 0, 64]));
        assert_eq!(midi_message(&MidiEvent::ProgramChange { ch: 16, program: 1.0 }), None);
        assert_eq!(scaled_volume(127.0, 0.25), 64);
        assert_eq!(next_midi_out("", &["A", "A", "B"]), "A");
        assert_eq!(next_midi_out("B", &["A", "B"]), "");
        assert_eq!(next_midi_out("gone", &["A"]), "A");
        assert_eq!(state_key(&MidiEvent::Controller { ch: 1, controller: 121.0, value: 0.0 }), None);
    }
}
