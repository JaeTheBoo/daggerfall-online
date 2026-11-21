//! The Brass Remnant's blows on this screen (src/scenes/superDungeon/sdRemnantBlows.js createSdRemnantBlows), the side
//! it shows: each blow in flight heard at its word and at its landing (SD_BLOW_CUES), the Reset's and the End's calls,
//! the Hearts heard rising, struck and broken, and its fall's thud and line once a fight.
//!
//! The floor's telegraphs and the burning brass a Volley leaves are dfo-rulesl `sd_shapes` over dfo-events'
//! `sd_volley_pools`, held in [`BlowsHost::shapes`] for the gate telegraph pass.
//! Its judging of each blow on my feet (sdBlowVerdict through `strike`), the burning brass's bite and the owed blows are
//! the server's (CLIENT-DECIDES).

use dfo_audio::cues::Cue;
use dfo_events::super_dungeon::fight::{sd_body_at, sd_end_again, SdFightState};
use dfo_events::super_dungeon::remnant::{
    blow_shape, sd_blow, sd_blow_of, SdAtk, SD_BODY_GOLD, SD_BODY_HOUR, SD_BODY_REMNANT,
};
use dfo_events::super_dungeon::strike::{sd_volley_pools, SdBrassPool};
use dfo_hosts::events::gate_telegraph::TelegraphShape;
use dfo_hosts::halls::remnant_voice::SD_VOICE_AWAY_MS;
use dfo_rulesl::sd_shapes::{sd_pool_shapes, sd_telegraph_shapes};

use super::{arena_point, play3d};

/// A cue: DAGGER.SND clip, pitch, volume, reach (m, a linear fall), where it sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowCue {
    pub clip: u32,
    pub pitch: f64,
    pub volume: f64,
    pub reach: f64,
    pub at: At,
}
/// Where a blow's cue sounds: its body, each of its marks, or the arena's heart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Body,
    Marks,
    Heart,
}
const fn cue(clip: u32, pitch: f64, volume: f64, reach: f64, at: At) -> BlowCue {
    BlowCue { clip, pitch, volume, reach, at }
}
/// src/world/gate/gateBoss.js's clips: BODY_FALL, BURNING, THUNDER_ROLL, SWING_LOW, CRYSTAL_CLIPS.
const BODY_FALL: u32 = 15;
const BURNING: u32 = 420;
const THUNDER_ROLL: u32 = 350;
const SWING_LOW: u32 = 105;
const CRYSTAL_RISE: u32 = 68;
const CRYSTAL_HIT: u32 = 433;
const CRYSTAL_SHATTER: u32 = 342;

/// SD_BLOW_CUES.windup.
pub fn windup_cue(key: &str) -> Option<BlowCue> {
    Some(match key {
        "stomp" => cue(BODY_FALL, 0.5, 1.3, 60.0, At::Body),
        "hand" => cue(CRYSTAL_HIT, 0.42, 1.4, 80.0, At::Body),
        "volley" => cue(CRYSTAL_HIT, 0.7, 1.3, 60.0, At::Body),
        "pulse" => cue(THUNDER_ROLL, 0.4, 1.4, 120.0, At::Heart),
        "reset" => cue(THUNDER_ROLL, 0.3, 2.0, 160.0, At::Heart),
        "end" => cue(THUNDER_ROLL, 0.236, 2.2, 200.0, At::Heart),
        _ => return None,
    })
}
/// SD_BLOW_CUES.land.
pub fn land_cue(key: &str) -> Option<BlowCue> {
    Some(match key {
        "stomp" => cue(BODY_FALL, 0.28, 2.0, 80.0, At::Body),
        "hand" => cue(SWING_LOW, 0.4, 1.6, 80.0, At::Body),
        "volley" => cue(BODY_FALL, 0.8, 1.4, 50.0, At::Marks),
        "pulse" => cue(CRYSTAL_SHATTER, 0.5, 1.6, 120.0, At::Heart),
        "reset" => cue(BURNING, 0.4, 2.2, 160.0, At::Heart),
        "end" => cue(BURNING, 0.3, 2.2, 200.0, At::Heart),
        _ => return None,
    })
}
/// SD_BLOW_CUES.fall.
pub const FALL: BlowCue = cue(BODY_FALL, 0.22, 2.4, 160.0, At::Body);
/// gateBoss.js BOSS_CUES' crystals, as the Hearts are heard.
const HEART_RISE: BlowCue = cue(CRYSTAL_RISE, 0.7, 1.3, 60.0, At::Body);
const HEART_HIT: BlowCue = cue(CRYSTAL_HIT, 1.55, 0.9, 30.0, At::Body);
const HEART_BREAK: BlowCue = cue(CRYSTAL_SHATTER, 1.9, 1.7, 80.0, At::Body);
const HEART_RING: BlowCue = cue(CRYSTAL_HIT, 0.55, 1.4, 80.0, At::Body);
/// SD_HEART_LATE_MS: the Hearts' rise heard only this soon after the Reset's call.
pub const SD_HEART_LATE_MS: f64 = 2000.0;
/// The blow's landing heard only this late past its active span (ms).
const LAND_LATE_MS: f64 = 400.0;

/// SD_BLOWS_TEXT: the Reset's call (its Hearts counted), the End's and the fall's.
pub fn reset_text(n: usize) -> String {
    if n > 0 {
        format!("The Reset! Break all {n} Hearts!")
    } else {
        "The Reset! Break its Hearts!".into()
    }
}
pub const END_TEXT: &str = "The Hour Ends.";
pub const FELL_TEXT: &str = "The Brass Remnant is undone.";
/// The Reset's call goes under the Hearts' thread (net/superDungeon/sdFightLink.js SD_HEARTS_KEY).
pub const HEARTS_KEY: &str = "hearts";

/// sdBlowsInFlight: every blow in flight, with its body (-1 the Remnant, 0 and 1 the Echoes, 2 the Hour's own).
fn in_flight(s: &SdFightState) -> Vec<(i32, &SdAtk)> {
    let mut out = Vec::new();
    if s.fi.is_nan() || s.fi <= 0.0 || (s.lost != 0.0 && !s.lost.is_nan()) || s.fell.is_some() {
        return out;
    }
    out.extend(s.rem.atk.as_ref().map(|a| (-1, a)));
    for (k, e) in s.ec.iter().flatten().enumerate() {
        if e.h > 0.0 {
            out.extend(e.body.atk.as_ref().map(|a| (k as i32, a)));
        }
    }
    out.extend(s.clk.as_ref().map(|a| (2, a)));
    out
}

#[derive(Clone, Copy, Default)]
struct Mark {
    i: f64,
    cued: bool,
    landed: bool,
}
/// The Hearts as last heard: the fight, the Reset, each one's health and place, its call.
struct Hearts {
    fi: f64,
    i: f64,
    h: Vec<f64>,
    p: Vec<[f64; 3]>,
    called: f64,
}

/// What a frame of the blows hands the host: its cues and its lines (text, thread key, said to the whole Hour).
#[derive(Default, Debug, PartialEq)]
pub struct BlowsOut {
    pub cues: Vec<Cue>,
    pub lines: Vec<(String, Option<&'static str>)>,
}

/// The blows' memory: each blow's cue and landing heard, the fight they are of, the Hearts, the fall said, the End said.
#[derive(Default)]
pub struct BlowsHost {
    marks: Vec<Mark>,
    marks_fi: f64,
    prev: Option<f64>,
    hearts: Option<Hearts>,
    fell_fi: f64,
    end_said: f64,
    /// The burning brass the Volleys left, live until each one's `until`.
    pub pools: Vec<SdBrassPool>,
    /// The floor's shapes this frame (the arena's frame), for the telegraph pass.
    pub shapes: Vec<TelegraphShape>,
}

/// `in_flight`'s body as SD_BODY numbers it: the Remnant, the echoes from Gold, the Hour.
fn body_of(b: i32) -> f64 {
    match b {
        -1 => SD_BODY_REMNANT,
        2 => SD_BODY_HOUR,
        k => SD_BODY_GOLD + f64::from(k),
    }
}

impl BlowsHost {
    /// One frame of the fight `s` at `t` (the relay's ms).
    pub fn frame(&mut self, s: &SdFightState, t: f64) -> BlowsOut {
        let mut out = BlowsOut::default();
        if s.fi != self.marks_fi {
            self.marks_fi = s.fi;
            self.marks.clear();
            self.pools.clear();
        }
        let t0 = self.prev.unwrap_or(t);
        self.prev = Some(t);
        self.hear_hearts(s, t, t - t0 > SD_VOICE_AWAY_MS, &mut out);
        self.shapes.clear();
        for (b, atk) in in_flight(s) {
            self.blow(s, b, atk, t, &mut out);
            self.shapes.extend(sd_telegraph_shapes(Some(atk), body_of(b), s.ph, t));
        }
        self.pools.retain(|p| t < p.until);
        self.shapes.extend(sd_pool_shapes(&self.pools, t));
        if let Some(f) = s.fell.as_ref().filter(|_| self.fell_fi != s.fi) {
            self.fell_fi = s.fi;
            if t - f.at < 5000.0 {
                let [x, z] = sd_body_at(Some(&s.rem), f.at);
                out.cues.push(sound(FALL, arena_point(x, 3.0, z)));
                out.lines.push((FELL_TEXT.into(), None));
            }
        }
        out
    }

    fn blow(&mut self, s: &SdFightState, b: i32, atk: &SdAtk, t: f64, out: &mut BlowsOut) {
        let Some(def) = sd_blow_of(atk.a) else { return };
        let k = match self.marks.iter().position(|m| m.i == atk.i) {
            Some(k) => k,
            None => {
                self.marks.push(Mark { i: atk.i, ..Default::default() });
                if self.marks.len() > 32 {
                    self.marks.remove(0);
                }
                self.marks.len() - 1
            }
        };
        let again = sd_end_again(Some(atk), Some(s));
        let at_of = |c: BlowCue| -> Vec<[f64; 3]> {
            match (c.at, b) {
                (At::Marks, _) => (atk.tg.as_ref().and_then(|v| v.as_array()).into_iter().flatten())
                    .filter_map(|q| Some(arena_point(q.get(0)?.as_f64()?, 1.0, q.get(1)?.as_f64()?)))
                    .collect(),
                (At::Heart, _) | (_, 2) => vec![arena_point(0.0, 4.0, 0.0)],
                _ => {
                    let body = if b < 0 {
                        Some(&s.rem)
                    } else {
                        s.ec.as_ref().and_then(|e| e.get(b as usize)).map(|e| &e.body)
                    };
                    let [x, z] = body.map_or([0.0; 2], |body| sd_body_at(Some(body), t));
                    vec![arena_point(x, 3.0, z)]
                }
            }
        };
        let m = &mut self.marks[k];
        if !m.cued {
            m.cued = true;
            if t < atk.at && !again {
                if let Some(c) = windup_cue(def.key) {
                    out.cues.extend(at_of(c).into_iter().map(|p| sound(c, p)));
                }
                if def.key == "reset" {
                    let n = s.cx.as_ref().map_or(0, |c| c.c.len());
                    out.lines.push((reset_text(n), Some(HEARTS_KEY)));
                }
            }
        }
        if def.key == "end" && self.end_said != s.fi && t < atk.at {
            self.end_said = s.fi;
            out.lines.push((END_TEXT.into(), None));
        }
        let m = &mut self.marks[k];
        if !m.landed && t >= atk.at {
            m.landed = true;
            let active = blow_shape(atk).map_or(0.0, |b| b.active.max(0.0));
            if t - atk.at < LAND_LATE_MS + active {
                if let Some(c) = land_cue(def.key).filter(|_| !again) {
                    out.cues.extend(at_of(c).into_iter().map(|p| sound(c, p)));
                }
                if def.key == "volley" {
                    self.pools.extend(sd_volley_pools(Some(atk)));
                }
            }
        }
    }

    /// The Hearts heard: their rise with the Reset's call (live alone), a blow on one, one broken; the last broken in
    /// the stun's word, the ones a landed Reset took back heard ringing.
    fn hear_hearts(&mut self, s: &SdFightState, t: f64, away: bool, out: &mut BlowsOut) {
        let x = s.cx.as_ref().filter(|_| s.fell.is_none() && (s.lost == 0.0 || s.lost.is_nan()));
        let Some(x) = x else {
            if let Some(h) = self.hearts.take().filter(|h| s.cx.is_none() && s.fi == h.fi && !away) {
                let stunned = s.stun_at >= h.called;
                let broken = stunned && s.su > t;
                let taken = !stunned && t - (h.called + sd_blow("reset").windup) < SD_HEART_LATE_MS;
                for (k, p) in h.p.iter().enumerate().filter(|(k, _)| h.h[*k] > 0.0) {
                    let _ = k;
                    if broken {
                        out.cues.extend([sound(HEART_BREAK, *p), sound(HEART_RING, *p)]);
                    } else if taken {
                        out.cues.push(sound(HEART_RING, *p));
                    }
                }
            }
            self.hearts = None;
            return;
        };
        let fresh = self.hearts.as_ref().is_none_or(|h| h.fi != s.fi || h.i != x.i);
        if away || fresh {
            let reset = sd_blow("reset");
            let called =
                s.rem.atk.as_ref().filter(|a| a.a == reset.id).map_or(f64::NEG_INFINITY, |a| a.at - reset.windup);
            let p: Vec<_> = x.c.iter().map(|q| arena_point(q[0], 1.2, q[1])).collect();
            if !away && t - called <= SD_HEART_LATE_MS {
                out.cues.extend(p.iter().map(|&p| sound(HEART_RISE, p)));
            }
            self.hearts = Some(Hearts { fi: s.fi, i: x.i, h: x.c.iter().map(|q| q[2]).collect(), p, called });
            return;
        }
        let h = self.hearts.as_mut().expect("fresh above");
        for (k, q) in x.c.iter().enumerate() {
            let was = h.h.get(k).copied().unwrap_or(0.0);
            if let Some(v) = h.h.get_mut(k) {
                *v = q[2];
            }
            let Some(&p) = h.p.get(k) else { continue };
            if q[2] < was {
                if q[2] > 0.0 {
                    out.cues.push(sound(HEART_HIT, p));
                } else {
                    out.cues.extend([sound(HEART_BREAK, p), sound(HEART_RING, p)]);
                }
            }
        }
    }

    /// Out of the Hour: its marks forgotten.
    pub fn leave(&mut self) {
        *self = BlowsHost::default();
    }
}

fn sound(c: BlowCue, at: [f64; 3]) -> Cue {
    play3d(c.clip, at, c.volume, c.reach, c.pitch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::sd_fight_empty;

    fn fighting(key: &str, at: f64) -> SdFightState {
        let mut s = sd_fight_empty();
        s.fi = 1.0;
        s.rem.atk = Some(SdAtk { a: sd_blow(key).id, i: 7.0, at, ..Default::default() });
        s
    }

    #[test]
    fn a_blow_is_heard_at_its_word_and_its_landing_once() {
        let mut h = BlowsHost::default();
        let s = fighting("stomp", 1000.0);
        let first = h.frame(&s, 0.0);
        assert_eq!(first.cues.len(), 1, "its wind-up");
        assert!(h.frame(&s, 500.0).cues.is_empty(), "heard once");
        assert_eq!(h.frame(&s, 1010.0).cues.len(), 1, "its landing");
        assert!(h.frame(&s, 1020.0).cues.is_empty());
    }

    #[test]
    fn the_reset_calls_its_hearts() {
        let mut h = BlowsHost::default();
        let out = h.frame(&fighting("reset", 9000.0), 0.0);
        assert_eq!(out.lines, vec![(reset_text(0), Some(HEARTS_KEY))]);
    }

    #[test]
    fn a_blow_shows_on_the_floor_while_it_lands() {
        let mut h = BlowsHost::default();
        let s = fighting("stomp", 1000.0);
        h.frame(&s, 1000.0);
        assert!(!h.shapes.is_empty(), "its landing's flash");
        h.frame(&s, 1.0e6);
        assert!(h.shapes.is_empty(), "long gone");
    }
}
