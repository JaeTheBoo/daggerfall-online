//! An Elite Breach's call (src/scenes/eliteGates/egCall.js): the war horn heard as the call reaches its company, the
//! strip at the top of the screen that says the call and takes the answer, and the call's portal (the Portal Stone's
//! pool, which the app stands; its destination is the Spire, never told on the wire).

use dfo_audio::cues::{Clip, Cue};
use dfo_audio::made::level;
use dfo_events::elite::law::{eg_count_text, eg_phase, eg_times, BreachRec};
use dfo_events::elite::text;
use std::f64::consts::PI;

/// The made sound's key, its rate, its length and its level (RMS).
pub const EG_HORN_KEY: &str = "eg:horn";
pub const EG_HORN_RATE: f64 = 22050.0;
pub const EG_HORN_SECONDS: f64 = 2.4;
pub const EG_HORN_RMS: f64 = 0.09;
/// The call: two notes a fourth apart (Hz), and where the second begins (s).
pub const EG_HORN_NOTES: [f64; 2] = [196.0, 261.63];
pub const EG_HORN_STEP_S: f64 = 0.7;
const HORN_PARTIALS: [f64; 7] = [1.0, 0.62, 0.48, 0.3, 0.22, 0.14, 0.09];
const VIBRATO_HZ: f64 = 5.2;
const VIBRATO_DEPTH: f64 = 0.006;

/// buildEgHorn: the horn's call, the first note swelling in, the second slurred up out of it and held, a slow
/// vibrato on both. No noise: every screen sounds the same call.
pub fn build_eg_horn(seconds: f64) -> Vec<f32> {
    let rate = EG_HORN_RATE;
    let n = (rate * seconds).round() as usize;
    let mut out = vec![0f32; n];
    let mut cycles = 0.0;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f64 / rate;
        let glide = ((t - EG_HORN_STEP_S) / 0.06).clamp(0.0, 1.0);
        let f = (EG_HORN_NOTES[0] + (EG_HORN_NOTES[1] - EG_HORN_NOTES[0]) * glide)
            * (1.0 + VIBRATO_DEPTH * (2.0 * PI * VIBRATO_HZ * t).sin());
        cycles += f / rate;
        let angle = cycles * 2.0 * PI;
        let v: f64 = dfo_js::sum(HORN_PARTIALS.iter().enumerate().map(|(k, p)| p * ((k as f64 + 1.0) * angle).sin()));
        let attack = (t / 0.12).min(1.0);
        let release = ((seconds - t) / 0.5).min(1.0);
        let breath = if t < EG_HORN_STEP_S { 0.8 } else { 1.0 };
        *o = (v * attack * release * breath) as f32;
    }
    level(&mut out, EG_HORN_RMS);
    out
}

/// soundEgHorn: the horn once (the app registers [`build_eg_horn`] under [`EG_HORN_KEY`] first).
pub fn sound_eg_horn() -> Cue {
    Cue::OneShot { clip: Clip::key(EG_HORN_KEY), volume: 1.0, pitch: 1.0 }
}

/// What the strip shows: its line, whether a press answers, the time left (ms). `button` the button's own word,
/// "Answer" when None.
#[derive(Clone, Debug, PartialEq)]
pub struct CallPrompt {
    pub text: String,
    pub answerable: bool,
    pub left: f64,
    pub button: Option<&'static str>,
}

/// The call as the relay says it: its opening moment and its company's names.
#[derive(Clone, Debug, Default)]
pub struct EgCall {
    pub op: f64,
    pub co: Vec<String>,
}

/// What the prompt reads of the player's moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallMoment<'a> {
    pub me: Option<&'a str>,
    pub now: f64,
    pub in_spire: bool,
    pub answered: bool,
    pub exterior: bool,
    pub window_up: bool,
    pub wk: f64,
}

/// egCallPromptModel: what the strip says, or None when it stands for nothing (no call naming me, in the Spire,
/// answered, the window over, or a window over the screen).
pub fn eg_call_prompt_model(call: Option<&EgCall>, m: CallMoment) -> Option<CallPrompt> {
    let call = call?;
    let me = m.me?;
    if !call.co.iter().any(|c| c == me) || m.in_spire || m.answered || m.window_up {
        return None;
    }
    let rec = BreachRec { opened_at: call.op, woke_at: m.wk, ..Default::default() };
    let t = eg_times(&rec);
    let phase = eg_phase(&rec, m.now);
    let prompt = |text: String, answerable: bool, left: f64| Some(CallPrompt { text, answerable, left, button: None });
    if phase == "rising" || phase == "sealed" {
        return prompt(text::sealed(&eg_count_text(t.open_at - m.now)), false, t.open_at - m.now);
    }
    if phase != "open" {
        return None;
    }
    let left = t.admit_until - m.now;
    if m.exterior {
        prompt(text::answer(&eg_count_text(left)), true, left)
    } else {
        prompt(text::INDOORS.to_string(), false, left)
    }
}

/// EG_CALL_KEYS: the keys that answer the call (Enter, and the pad's A).
pub const EG_CALL_KEYS: [&str; 3] = ["Enter", "NumpadEnter", "JoystickButton0"];
/// The strip's look (EG_CALL_PROMPT_CSS): its ground, its gold edge, its ink, the button's ground and its hover.
pub const STRIP_BG: [u8; 4] = [20, 18, 12, 240];
pub const STRIP_EDGE: [u8; 3] = [0xb8, 0x91, 0x3a];
pub const STRIP_INK: [u8; 3] = [0xf1, 0xe7, 0xcf];
pub const BUTTON_BG: [u8; 3] = [0x3a, 0x30, 0x20];
pub const BUTTON_HOVER: [u8; 3] = [0xd8, 0xb0, 0x4a];
/// The strip stands this far below the top of the screen (px), centred; the button is this tall (44 on touch).
pub const STRIP_TOP_PX: f32 = 8.0;
pub const BUTTON_MIN_H: [f32; 2] = [32.0, 44.0];

/// The strip's button word.
pub fn button_word(p: &CallPrompt) -> &'static str {
    p.button.unwrap_or("Answer")
}

/// EG_CALL_DEST: the portal's destination as the Portal Stone's pool keeps one.
pub const EG_CALL_DEST_NAME: &str = "the Spire";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horn_matches_the_js() {
        let h = build_eg_horn(EG_HORN_SECONDS);
        assert_eq!(h.len(), 52_920);
        assert_eq!(h[0], 0.0);
        assert!((h[1000] - -0.064_419_22).abs() < 1e-7);
        assert_eq!(crate::events::fnv_f32(&h), 1_015_547_231);
    }

    #[test]
    fn prompt_says_the_window() {
        let call = EgCall { op: 0.0, co: vec!["Ann".into()] };
        let me = CallMoment { me: Some("Ann"), exterior: true, ..Default::default() };
        let t = eg_times(&BreachRec::default());
        let sealed = eg_call_prompt_model(Some(&call), CallMoment { now: t.risen_at - 1.0, ..me }).unwrap();
        assert!(!sealed.answerable);
        assert!(sealed.text.starts_with("The breach opens in "));
        let open = eg_call_prompt_model(Some(&call), CallMoment { now: t.open_at, ..me }).unwrap();
        assert!(open.answerable);
        assert_eq!(open.left, t.admit_until - t.open_at);
        assert_eq!(button_word(&open), "Answer");
        let inside = eg_call_prompt_model(Some(&call), CallMoment { now: t.open_at, exterior: false, ..me }).unwrap();
        assert_eq!((inside.text.as_str(), inside.answerable), (text::INDOORS, false));
        assert!(eg_call_prompt_model(Some(&call), CallMoment { me: Some("Bo"), ..me }).is_none());
        assert!(eg_call_prompt_model(Some(&call), CallMoment { now: t.admit_until, ..me }).is_none());
    }
}
