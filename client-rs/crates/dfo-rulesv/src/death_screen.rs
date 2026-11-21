//! The death screen's sequence and keys (`src/ui/deathScreen.js`): the enhanced skin's fall (`fallCurve`, the eye's
//! drop and the view tipped to the sky), the classic skin's sink (dfo-rulesd `systems::player_death`), the hold before
//! the reset (classic offline: DFU's three seconds; online: the wall clock's ten seconds, or a wild death's hold less
//! the time served), when Enter rises, the seconds left, the gold the respawn states, and the hint the classic face says.
//!
//! Drawing stays out: the classic face's text placement and the enhanced face's layer (dfo-ui-enhanced `talk::death`).
//! The live reads are the caller's: `wild` is `wildDeath()?.served` (dfo-arena `wild::zone`), read each frame;
//! `deathLossShown` of the figure is dfo-sysa `death_penalty`'s; `stateDeathLoss` and the death cry are the host's.
//! Each call that may fire the reset answers [`Reset`]: whether it fired, and the pitch to hand back to the camera.

use dfo_motor::jsmath;
use dfo_rulesd::systems::player_death::{PlayerDeathSequence, DEATH_TIME_BEFORE_RESET, EYE_HEIGHT};
use dfo_sysa::death_penalty::death_gold_loss;

/// `ONLINE_RESPAWN_SECONDS`: the body's minute on the others' screens.
pub const ONLINE_RESPAWN_SECONDS: f64 = 60.0;
/// `DEATH_RISE_MIN_S`: online, Enter rises after this many seconds.
pub const DEATH_RISE_MIN_S: f64 = 0.0;
/// `DEATH_AUTO_RISE_S`: online, the screen rises on its own after this.
pub const DEATH_AUTO_RISE_S: f64 = 10.0;
/// `WILD_DEATH_HOLD_S` (src/systems/wild/wildZone.js), dfo-arena's.
pub use dfo_arena::wild::zone::WILD_DEATH_HOLD_S;
/// `FALL_REST_EYE`: metres, the eye of a body lying on its back.
pub const FALL_REST_EYE: f64 = 0.25;
/// `FALL_TIME`: seconds from standing to the ground.
pub const FALL_TIME: f64 = 0.75;
/// `FALL_LOOK_UP`: radians of pitch at rest.
pub const FALL_LOOK_UP: f64 = 1.3;
/// `FALL_LOOK_TIME`: the head tips back a beat slower than the body drops.
pub const FALL_LOOK_TIME: f64 = 1.25;

fn clamp01(v: f64) -> f64 {
    jsmath::max(0.0, jsmath::min(1.0, v))
}

/// `fallCurve(elapsed)`: the fall's share of its drop and of its look up, at `elapsed` seconds.
pub fn fall_curve(elapsed: f64) -> (f64, f64) {
    let e = jsmath::max(0.0, if elapsed.is_nan() { 0.0 } else { elapsed });
    let p = clamp01(e / FALL_TIME);
    let mut drop = p * p;
    let after = e - FALL_TIME;
    if after > 0.0 && after < 0.28 {
        drop -= 0.07 * jsmath::sin((after / 0.28) * std::f64::consts::PI);
    }
    let q = clamp01(e / FALL_LOOK_TIME);
    let mut look = 1.0 - dfo_motor::camera::pow(1.0 - q, 3.0);
    if after > 0.0 && after < 0.35 {
        look += 0.06 * jsmath::sin((after / 0.35) * std::f64::consts::PI);
    }
    (drop, look)
}

/// `riseHint(hint)`: the classic hint over a death Project Legacy will raise (its first "ENTER end" says rise).
pub fn rise_hint(hint: &str) -> String {
    hint.replacen("ENTER end", "ENTER rise", 1)
}

/// What a call that may end the screen did: `fired` the host's reset is due now; `pitch` the camera's pitch to hand
/// back (the enhanced fall kept it), when there is one.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Reset {
    pub fired: bool,
    pub pitch: Option<f64>,
}

/// How a death screen is opened (`new DeathScreen({...})`).
#[derive(Clone, Debug)]
pub struct DeathInit<'a> {
    /// `eyeHeight`, `capsuleHeight`: None for the sequence's own (1.7, 1.8).
    pub eye_height: Option<f64>,
    pub capsule_height: Option<f64>,
    /// The host's hint (`'ENTER end   F11 load'` by default; a host with no quickload hands `'ENTER end'`).
    pub hint: &'a str,
    /// Whether the death respawns online (`isOnlinePage()` unless the host says).
    pub online: bool,
    /// `rises()`: an offline death Project Legacy will raise.
    pub rises: bool,
    /// `isEnhanced()`: the enhanced skin's fall, or the classic's sink.
    pub enhanced: bool,
    /// `penalty`: false where a made level's law exempts the death's toll.
    pub penalty: bool,
    /// `isCasual(entity)`, `goldPiecesOf(entity)`.
    pub casual: bool,
    pub purse: f64,
    /// The character's race and gender for the cry, and CombatVoices.
    pub race: Option<(f64, &'a str)>,
    pub voices: bool,
    /// The wall clock at the death, ms.
    pub wall_ms: f64,
}

/// `DeathScreen`.
#[derive(Clone, Debug)]
pub struct DeathScreen {
    pub sequence: PlayerDeathSequence,
    pub hint: String,
    /// The enhanced skin's fall.
    pub fall: bool,
    pub online: bool,
    pub rises: bool,
    /// The gold the respawn takes, as figured at the death (`deathLossShown` turns it into what the screen says).
    pub gold_loss_figure: f64,
    /// The screen's own clock, seconds.
    pub clock: f64,
    pub eye_height: f64,
    fell_at: f64,
    /// The pitch the player had, kept by the first tilt.
    view: Option<f64>,
}

impl DeathScreen {
    pub fn new(o: &DeathInit) -> Self {
        let online = o.online;
        let rises = !online && o.rises;
        let respawns = online || rises;
        let eye = o.eye_height.unwrap_or(EYE_HEIGHT);
        DeathScreen {
            sequence: PlayerDeathSequence::new(eye, o.capsule_height.unwrap_or(1.8), o.race, o.voices),
            hint: o.hint.to_string(),
            fall: o.enhanced,
            online,
            rises,
            gold_loss_figure: if respawns && o.penalty && !o.casual { death_gold_loss(o.purse) } else { 0.0 },
            clock: 0.0,
            eye_height: if eye.is_finite() { eye } else { EYE_HEIGHT },
            fell_at: o.wall_ms,
            view: None,
        }
    }

    /// `drop`: how far the eye is below where it stood.
    pub fn drop(&self) -> f64 {
        if !self.fall {
            return self.sequence.drop();
        }
        fall_curve(self.sequence.elapsed).0 * jsmath::max(0.0, self.eye_height - FALL_REST_EYE)
    }

    /// `tiltView(cam)`: the fall's pitch written onto the camera's; the first call keeps the player's own.
    pub fn tilt_view(&mut self, pitch: &mut f64) {
        if !self.fall || self.sequence.reset {
            return;
        }
        let from = *self.view.get_or_insert(if pitch.is_nan() { 0.0 } else { *pitch });
        let (_, look) = fall_curve(self.sequence.elapsed);
        *pitch = from + (FALL_LOOK_UP - from) * look;
    }

    fn sequence_tick(&mut self, dt: f64) -> Reset {
        let fired = self.sequence.tick(dt);
        Reset { fired, pitch: if fired { self.view.take() } else { None } }
    }

    /// `wild`: a death in the open zone, online only; `served` its seconds already lain.
    fn wild(&self, served: Option<f64>) -> Option<f64> {
        if self.online {
            served
        } else {
            None
        }
    }

    /// `holdSeconds`: the online wait, the screen's ten seconds or the zone's hold less what was served.
    pub fn hold_seconds(&self, wild: Option<f64>) -> f64 {
        self.wild(wild).map_or(DEATH_AUTO_RISE_S, |served| WILD_DEATH_HOLD_S - served)
    }

    /// `canRise`: whether Enter rises now.
    pub fn can_rise(&self, wild: Option<f64>) -> bool {
        !self.online || self.clock + self.wild(wild).unwrap_or(0.0) >= DEATH_RISE_MIN_S
    }

    /// `respawnIn`: whole seconds left before an online respawn; None offline.
    pub fn respawn_in(&self, wild: Option<f64>) -> Option<f64> {
        self.online.then(|| jsmath::max(0.0, (self.hold_seconds(wild) - self.clock).ceil()))
    }

    /// `tick(dt)` at wall clock `wall_ms`. Classic offline: DFU's sequence as is. Otherwise the sequence is held a hair
    /// short of its reset, which the online hold (never behind the wall clock) or Enter calls.
    pub fn tick(&mut self, dt: f64, wall_ms: f64, wild: Option<f64>) -> Reset {
        if !self.fall && !self.online {
            return self.sequence_tick(dt);
        }
        let dt = if dt.is_nan() { 0.0 } else { dt };
        self.clock += jsmath::max(0.0, dt);
        if self.online {
            let walled = (wall_ms - self.fell_at) / 1000.0;
            self.clock = jsmath::max(self.clock, if walled.is_nan() { 0.0 } else { walled });
            if self.clock >= self.hold_seconds(wild) {
                return self.sequence_tick(DEATH_TIME_BEFORE_RESET + 1.0);
            }
        }
        let room = DEATH_TIME_BEFORE_RESET - 1e-3 - self.sequence.elapsed;
        self.sequence_tick(jsmath::max(0.0, jsmath::min(dt, room)))
    }

    /// `restoreView()`: a resurrection closes the screen in place; the pitch to hand back.
    pub fn restore_view(&mut self) -> Option<f64> {
        self.view.take()
    }

    /// `input('confirm')`: Enter ends the screen now, where it may rise.
    pub fn confirm(&mut self, wild: Option<f64>) -> Reset {
        if self.can_rise(wild) {
            self.sequence_tick(DEATH_TIME_BEFORE_RESET + 1.0)
        } else {
            Reset::default()
        }
    }

    /// The hint the classic face draws under "YOU HAVE DIED" (its English words).
    pub fn hint_line(&self, wild: Option<f64>) -> String {
        if self.online {
            let n = dfo_js::num_str(self.respawn_in(wild).unwrap_or(0.0));
            return if self.can_rise(wild) { format!("RISING IN {n}   ENTER now") } else { format!("RISING IN {n}") };
        }
        if self.rises {
            rise_hint(&self.hint)
        } else {
            self.hint.clone()
        }
    }
}
