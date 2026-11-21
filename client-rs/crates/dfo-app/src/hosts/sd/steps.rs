//! The Unmoored Steps on this screen, the side the client hears (src/scenes/superDungeon/sdSteps.js ride's sounds and
//! the cast-back's word): the Beat's tick each half beat while I stand in its span, the Warp's wind and the vane's clack
//! the second before its breath in the Crumble's span, and the void's moan with the line as the Hour casts me back to
//! the checkpoint of the span I last stood in.
//!
//! The steps' draws are the Hour's host's (hosts/dungeon/hour_hosts.rs). Their colliders, the carry of a step under my
//! feet, the breath's push and the landing of the cast-back are the motor's: the landing is held in `cast_to`.

use dfo_audio::cues::{Clip, Cue};
use dfo_rulesi::sd_steps_ride::{sd_breath_band, Course};
use dfo_scene::sd::realm_to_dungeon;
use dfo_scene::sd::steps_law::{gust_at, SD_BEAT_HALF};
use dfo_worldrules::sd::hall::SD_REALM_ORIGIN;
use dfo_worldrules::sd::steps::{cast_back_to, in_void, span_at, SD_CHECKPOINTS};

/// SD_STEPS_SOUNDS.
const TICK: u32 = 433;
const WIND: u32 = 70;
const MOAN: u32 = 66;
const CLACK: u32 = 433;
/// SD_STEPS_TEXT.cast.
pub const CAST_TEXT: &str = "The Hour casts you back.";
/// SD_GUST_EVERY, s.
const GUST_EVERY: f64 = 6.0;

fn one(clip: u32, volume: f64, pitch: f64) -> Cue {
    Cue::OneShot { clip: Clip::Index(clip), volume, pitch }
}

/// What a frame of the Steps asks: its sounds, its line, the landing of a cast-back (the dungeon's frame).
#[derive(Debug, Default, PartialEq)]
pub struct StepsOut {
    pub cues: Vec<Cue>,
    pub line: Option<&'static str>,
    pub cast_to: Option<[f64; 3]>,
}

/// The Steps' memory: the span I last stood in, the last half beat ticked, the last breath warned, and the breath's
/// band across the course (None: the Hour's, which breathes at every x).
#[derive(Default)]
pub struct StepsHost {
    pub band: Option<(f64, f64)>,
    last_span: i32,
    last_tick: Option<f64>,
    last_warned: Option<f64>,
}

impl StepsHost {
    /// The Steps over `course` (None: the Hour's own, the only course this client stands): the breath blows on its
    /// band alone (`sdBreathBand`; the Hour's breathes at every x).
    pub fn on_course(course: Option<&Course>) -> StepsHost {
        StepsHost { band: course.and_then(|c| sd_breath_band(c, false)), ..StepsHost::default() }
    }

    /// One frame at `t` (the realm's seconds), `feet` mine (the dungeon's frame), `grounded` whether they stand.
    pub fn frame(&mut self, t: f64, feet: [f64; 3], grounded: bool) -> StepsOut {
        let mut out = StepsOut::default();
        let (ry, rz) = (feet[1] - SD_REALM_ORIGIN[1], feet[2] - SD_REALM_ORIGIN[2]);
        let span = span_at(rz, &SD_CHECKPOINTS);
        if grounded {
            self.last_span = span;
        }
        let rx = feet[0] - SD_REALM_ORIGIN[0];
        let on_line = self.band.is_none_or(|(a, b)| rx >= a && rx <= b);
        let gust = (t / GUST_EVERY).floor();
        if gust_at(t).1 && on_line && span == 2 && self.last_warned != Some(gust) {
            self.last_warned = Some(gust);
            out.cues.extend([one(WIND, 0.9, 1.0), one(CLACK, 0.45, 2.2)]);
        }
        if span == 1 {
            let b = (t / SD_BEAT_HALF).floor();
            if self.last_tick.is_some_and(|l| l != b) {
                out.cues.push(one(TICK, 0.35, 1.6));
            }
            self.last_tick = Some(b);
        } else {
            self.last_tick = None;
        }
        if in_void(ry) {
            out.cues.push(one(MOAN, 1.0, 1.0));
            out.line = Some(CAST_TEXT);
            out.cast_to =
                cast_back_to(f64::from(self.last_span), &SD_CHECKPOINTS).map(|p| realm_to_dungeon(p[0], p[1], p[2]));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_void_casts_me_back_to_the_span_i_stood_in() {
        let mut h = StepsHost::default();
        let c = SD_CHECKPOINTS[1];
        let on = realm_to_dungeon(c.x, c.y, c.z);
        assert!(h.frame(0.1, on, true).cast_to.is_none());
        let out = h.frame(0.2, [on[0], -40.0, on[2] + 4.0], false);
        assert_eq!(out.line, Some(CAST_TEXT));
        assert_eq!(out.cast_to, Some(on));
    }

    #[test]
    fn the_beat_ticks_each_half_beat() {
        let mut h = StepsHost::default();
        let c = SD_CHECKPOINTS[1];
        let at = realm_to_dungeon(c.x, c.y, c.z + 0.5);
        assert!(h.frame(0.1, at, true).cues.is_empty());
        assert_eq!(h.frame(SD_BEAT_HALF + 0.1, at, true).cues.len(), 1);
    }

    #[test]
    fn the_breath_warns_on_its_band_alone() {
        assert_eq!(StepsHost::on_course(None).band, None, "the Hour breathes at every x");
        let c = SD_CHECKPOINTS[2];
        let at = realm_to_dungeon(c.x, c.y, c.z + 0.5);
        let t = (0..600).map(|k| k as f64 * 0.01).find(|&t| gust_at(t).1).expect("a warning within the gust");
        let mut off = StepsHost { band: Some((1e6, 1e6 + 1.0)), ..StepsHost::default() };
        assert!(off.frame(t, at, true).cues.is_empty(), "off the band: no wind");
        let mut on = StepsHost::default();
        assert_eq!(on.frame(t, at, true).cues.len(), 2, "the wind and the clack");
    }
}
