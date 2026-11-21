//! The held foe's blow schedule: src/scenes/hostCombat.js `tellCues`. A telegraphed blow plays three cues, each once:
//! WIND as it winds up (the kind's bark, or a person's low swing), RELEASE `RELEASE_LEAD` seconds before its landing
//! (the low swing), and LAND at the first strike frame after it landed (the kind's attack sound). A blow that breaks
//! plays neither of the last two; a feint plays no WIND; a perfect dodge rings the bright parry at the landing.
//!
//! The foe's state comes in as a [`TellFoe`] the host reads off its record each frame; the cue memory a foe keeps
//! (`f._tellCue`) is a [`TellCue`]. The cues come back as [`Cue`]s the host plays positionally; the threat mark and the
//! "Perfect" word come back as flags (`markFoeThreat`, the wind-up listener, `showWord` are the host's).

use dfo_actors::ai::tells::RELEASE_LEAD;
use dfo_actors::enemy::sounds::{ignore_human_sounds, sounds_of, ATTRACT_RADIUS};

/// src/ai/tells.js `TELL.WIND_PITCH`: the kind's bark as it winds up.
pub const WIND_PITCH: f64 = 0.85;
/// `TELL.WIND_CLASS_PITCH`: a person's wind-up, a low swing.
pub const WIND_CLASS_PITCH: f64 = 0.6;
/// `TELL.WIND_CLASS_VOLUME`.
pub const WIND_CLASS_VOLUME: f64 = 0.6;
/// `TELL.RELEASE_PITCH`.
pub const RELEASE_PITCH: f64 = 0.45;
/// `TELL.PERFECT_PITCH`: a perfect dodge's parry ring.
pub const PERFECT_PITCH: f64 = 1.25;
/// src/systems/soundClips.js `SOUND.SwingMediumPitch`, `SOUND.SwingLowPitch`, `SOUND.Parry6`.
pub const SWING_MEDIUM_PITCH: i64 = 347;
pub const SWING_LOW_PITCH: i64 = 105;
pub const PARRY6: i64 = 433;

/// A telegraphed blow, as the foe's tactics hold it (`ai._tac.blow`, or a charge's `dash.blow`).
#[derive(Clone, Debug, PartialEq)]
pub struct TellBlow {
    /// The blow's identity: JS compares the blow object itself; the host numbers each new blow.
    pub id: u64,
    /// When it lands (the tactics clock, s).
    pub land: f64,
    pub feint: bool,
    /// `windPitch`: a signature's deeper WIND, `None` when the blow has none.
    pub wind_pitch: Option<f64>,
    /// The blow's shape (`aimed` and `pyre` strike nothing at the landing).
    pub kind: String,
    /// A feint's cut (`cut != null`): its plain blow sounds at its strike.
    pub cut: bool,
}

/// `ai._blowHold`: `false`, `'spent'`, or anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowHold {
    No,
    Spent,
    Other,
}

/// What `tellCues` reads of a foe this frame.
#[derive(Clone, Debug)]
pub struct TellFoe<'a> {
    /// The blow held: a wind-up's, or a charge's still to land; `None` otherwise.
    pub blow: Option<&'a TellBlow>,
    /// The tactics' target is the player (`s.key === LOCAL_TARGET`).
    pub at_me: bool,
    pub mobile_type: i64,
    pub quiet_voice: bool,
    /// The sprite's strike counter (`f.mobile?.meleeSeq ?? 0`).
    pub melee_seq: f64,
    /// `ai._blowLandedAt`.
    pub landed_at: Option<f64>,
    pub hold: BlowHold,
    /// `ai._perfectAt`.
    pub perfect_at: Option<f64>,
    pub feet: [f64; 3],
}

/// One cue to play at a metre above the feet, linear to `max_distance`.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub clip: i64,
    pub at: [f64; 3],
    pub volume: f64,
    pub max_distance: f64,
    pub pitch: f64,
}

/// A frame's answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cues {
    pub played: Vec<Cue>,
    /// A wind-up at the player began: the target bar marks the foe and the host's listener hears it.
    pub threat: bool,
    /// A perfect dodge: the HUD says "Perfect".
    pub perfect: bool,
}

/// A foe's cue memory (`f._tellCue`).
#[derive(Clone, Debug, Default)]
pub struct TellCue {
    blow: Option<TellBlow>,
    released: bool,
    land: bool,
    seq: f64,
}

impl TellCue {
    /// `tellCues(f, audio, hearing, now)`: once a frame per live foe, after its sprite's update.
    pub fn step(&mut self, f: &TellFoe, hearing: f64, now: f64) -> Cues {
        let mut out = Cues::default();
        let b = f.blow;
        if b.is_none() && self.blow.is_none() && !self.land {
            return out;
        }
        let at = [f.feet[0], f.feet[1] + 1.0, f.feet[2]];
        let mut play = |clip: Option<i64>, pitch: f64, volume: f64| {
            if let Some(clip) = clip {
                out.played.push(Cue { clip, at, volume, max_distance: ATTRACT_RADIUS * hearing, pitch });
            }
        };
        let row = sounds_of(f.mobile_type);
        let muted = ignore_human_sounds(f.mobile_type);
        if let Some(b) = b {
            if self.blow.as_ref().map(|c| c.id) != Some(b.id) {
                self.blow = Some(b.clone());
                self.released = false;
                self.land = false;
                if f.at_me {
                    out.threat = true;
                }
                if !b.feint {
                    if muted || f.quiet_voice {
                        let pitch = match b.wind_pitch {
                            Some(w) if w != 0.0 && !w.is_nan() => WIND_CLASS_PITCH * (w / WIND_PITCH),
                            _ => WIND_CLASS_PITCH,
                        };
                        play(Some(SWING_MEDIUM_PITCH), pitch, WIND_CLASS_VOLUME);
                    } else {
                        play(row.and_then(|r| r.1), b.wind_pitch.unwrap_or(WIND_PITCH), 1.0);
                    }
                }
            }
            if !self.released && now >= b.land - RELEASE_LEAD {
                self.released = true;
                play(Some(SWING_LOW_PITCH), RELEASE_PITCH, 1.0);
            }
            self.seq = f.melee_seq;
        } else if let Some(c) = self.blow.take() {
            let landed = f.landed_at.is_some_and(|t| t >= c.land - 1e-6);
            self.land =
                (landed && c.kind != "aimed" && c.kind != "pyre" && matches!(f.hold, BlowHold::No | BlowHold::Spent))
                    || c.cut;
            if landed && f.perfect_at.is_some_and(|t| t >= c.land - 1e-6) {
                play(Some(PARRY6), PERFECT_PITCH, 1.0);
                out.perfect = true;
            }
        }
        if self.land && f.melee_seq != self.seq {
            self.land = false;
            if !muted {
                play(row.and_then(|r| r.2), 1.0, 1.0);
            }
        }
        out
    }
}
