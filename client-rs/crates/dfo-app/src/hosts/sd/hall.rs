//! The Orrery's hall on this screen (src/scenes/superDungeon/sdHall.js createSdHall's hear and frame): the realm's
//! latest word on the hall heard once - each stone's hand set going toward its hour the short way round (the first word
//! puts them there), a turn's clunk at its stone, the snap's toll and line, the Concord's chime and line - and each
//! frame the hands and their crown gears turned on toward their hours.
//!
//! The word is the realm's (`{ s, st, i, a, x, ok, lit, f, by, ls }`), handed in by the online driver; offline none
//! comes and the hands stand at XII. The hall's standing parts are the place's (hosts/dungeon/hour.rs).

use dfo_audio::cues::Cue;
use dfo_render::movers::MeshView;
use dfo_render::{Gpu, Renderer};
use dfo_scene::sd::hall::{build_crown_gear_model, build_hand_model, crown_gear_matrix, dial_centre, hand_matrix};
use dfo_scene::sd::SD_STONE_COUNT;
use dfo_scenerules::scenes::super_dungeon::{sd_hall_named, sd_snap_line};
use serde_json::Value;

use super::{play3d, Keys};

/// SD_HAND_RATE and SD_SNAP_RATE: hours a second a hand turns, and as the Hour snaps back.
pub const SD_HAND_RATE: f64 = 3.0;
pub const SD_SNAP_RATE: f64 = 9.0;
/// SD_HALL_SOUNDS.
const CLUNK: u32 = 433;
const TOLL: u32 = 107;
const CHIME: u32 = 364;
/// The hall's sounds carry this far (m).
const REACH: f64 = 40.0;
/// SD_HALL_TEXT.concord.
pub const CONCORD_TEXT: &str = "The Concord! A bridge of light opens.";

/// The short way from hour `from` to `to` (-6..6).
pub fn way(from: f64, to: f64) -> f64 {
    (((to - from) % 12.0) + 18.0) % 12.0 - 6.0
}
fn sd_hour(h: f64) -> f64 {
    ((h % 12.0) + 12.0) % 12.0
}
fn num(w: &Value, k: &str) -> Option<f64> {
    w.get(k).and_then(Value::as_f64)
}

/// What the hall asks of a frame: its sounds and its lines.
#[derive(Debug, Default, PartialEq)]
pub struct HallOut {
    pub cues: Vec<Cue>,
    pub lines: Vec<String>,
}

/// The hall: the word last heard, each hand's hour shown and wanted, its turning rate, the Concord held.
pub struct HallHost {
    slot: f64,
    word: Option<Value>,
    shown: [f64; SD_STONE_COUNT],
    want: [f64; SD_STONE_COUNT],
    rate: f64,
    ok: bool,
    meshes: Option<(u64, u64)>,
}

impl HallHost {
    /// The hall of slot `slot`.
    pub fn new(slot: f64) -> Self {
        HallHost {
            slot,
            word: None,
            shown: [0.0; SD_STONE_COUNT],
            want: [0.0; SD_STONE_COUNT],
            rate: SD_HAND_RATE,
            ok: false,
            meshes: None,
        }
    }

    /// One frame of `dt` s, `w` the realm's latest word on the hall.
    pub fn frame(&mut self, dt: f64, w: Option<&Value>) -> HallOut {
        let mut out = HallOut::default();
        if let Some(w) = w.filter(|w| self.word.as_ref() != Some(*w) && num(w, "s") == Some(self.slot)) {
            if let Some(st) = w.get("st").and_then(Value::as_array) {
                self.hear(w, st, &mut out);
                self.word = Some(w.clone());
            }
        }
        let step = dt.max(0.0) * self.rate;
        for (s, &w) in self.shown.iter_mut().zip(&self.want) {
            let d = way(*s, w);
            if d != 0.0 {
                *s = if d.abs() <= step { w } else { sd_hour(*s + d.signum() * step) };
            }
        }
        out
    }

    fn hear(&mut self, w: &Value, st: &[Value], out: &mut HallOut) {
        let first = self.word.is_none();
        for (k, v) in self.want.iter_mut().zip(st) {
            *k = v.as_f64().unwrap_or(0.0);
        }
        if first {
            self.shown = self.want;
        }
        let snap = w.get("x").is_some_and(|x| x.as_bool().unwrap_or(x.as_f64().is_some_and(|v| v != 0.0)));
        self.rate = if snap { SD_SNAP_RATE } else { SD_HAND_RATE };
        let play = |i: usize, vol: f64, pitch: f64| play3d(CLUNK, dial_centre(i), vol, REACH, pitch);
        if !first {
            if let Some(i) = num(w, "i").map(|i| i as usize).filter(|&i| i < SD_STONE_COUNT) {
                // shortcut: the partners a turn moved (the slot's orrery gears) clunk with it in the JS; add them when
                // the slot's orrery is read here
                out.cues.push(play(i, 1.0, if num(w, "a").unwrap_or(0.0) > 0.0 { 1.0 } else { 0.85 }));
            }
            if snap {
                out.cues.push(play3d(TOLL, dial_centre(0), 1.0, REACH, 0.5));
                out.lines.push(sd_snap_line(&sd_hall_named(w, |_| None, None)));
            }
        }
        let ok = w.get("ok").is_some_and(|v| v.as_bool().unwrap_or(v.as_f64().is_some_and(|n| n != 0.0)));
        if ok && !self.ok {
            self.ok = true;
            if !first {
                out.cues.push(play3d(CHIME, dial_centre(0), 1.0, REACH, 1.0));
                out.lines.push(CONCORD_TEXT.into());
            }
        }
    }

    /// The hands and their crown gears where they stand.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer, keys: &mut Keys) -> Result<Vec<MeshView>, String> {
        if self.meshes.is_none() {
            self.meshes =
                Some((keys.put(gpu, r, build_hand_model())?.0, keys.put(gpu, r, build_crown_gear_model())?.0));
        }
        let (hand, gear) = self.meshes.expect("put above");
        let v = |k, m| MeshView { mesh: dfo_render::movers::ViewOf::Keyed(k), model: Some(m), ranges: None, keep: 1.0 };
        let hands = self.shown.iter().enumerate().map(|(i, &h)| v(hand, hand_matrix(i, h)));
        let gears = self.shown.iter().enumerate().map(|(i, &h)| v(gear, crown_gear_matrix(i, h)));
        Ok(hands.chain(gears).collect())
    }

    pub fn leave(&mut self, r: &mut Renderer) {
        if let Some((a, b)) = self.meshes.take() {
            r.drop_mesh(a);
            r.drop_mesh(b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_short_way_round() {
        assert_eq!(way(11.0, 1.0), 2.0);
        assert_eq!(way(1.0, 11.0), -2.0);
    }

    #[test]
    fn the_first_word_puts_the_hands_and_a_later_one_turns_them() {
        let mut h = HallHost::new(1.0);
        let out = h.frame(0.0, Some(&json!({ "s": 1, "st": [3, 0, 0, 0, 0, 0] })));
        assert!(out.cues.is_empty() && h.shown[0] == 3.0, "put there, heard silent");
        let out = h.frame(0.1, Some(&json!({ "s": 1, "st": [4, 0, 0, 0, 0, 0], "i": 0, "a": 1 })));
        assert_eq!(out.cues.len(), 1, "its clunk");
        assert!((h.shown[0] - 3.3).abs() < 1e-9, "turning at its rate");
        let out = h.frame(0.1, Some(&json!({ "s": 1, "st": [4, 0, 0, 0, 0, 0], "ok": true })));
        assert_eq!(out.lines, vec![CONCORD_TEXT.to_string()]);
        assert!(h.frame(0.0, Some(&json!({ "s": 2, "st": [] }))).cues.is_empty(), "another slot's word is not mine");
    }
}
