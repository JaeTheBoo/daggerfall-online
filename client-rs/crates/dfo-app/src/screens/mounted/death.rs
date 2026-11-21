//! The death screen's sequence (src/ui/deathScreen.js `DeathScreen`) over the classic death (dfo-rulesd
//! `PlayerDeathSequence`): the eye sinks (classic) or the body falls back and looks up (the Enhanced skins), the world
//! fades toward black, and the reset comes on Enter or on its own. Online the body lies `DEATH_AUTO_RISE_S` (the
//! open zone's hold in the zone) and then rises; offline the classic skin ends three seconds in and the Enhanced
//! skins wait for Enter. The reset is the world's: the screen only asks for it.

use dfo_arena::wild::zone::WILD_DEATH_HOLD_S;
use dfo_rulesd::systems::player_death::{PlayerDeathSequence, DEATH_TIME_BEFORE_RESET};

/// `DEATH_AUTO_RISE_S`: online, the screen rises on its own after this.
pub const DEATH_AUTO_RISE_S: f64 = 10.0;
/// `DEATH_RISE_MIN_S`: online, Enter rises after this.
pub const DEATH_RISE_MIN_S: f64 = 0.0;
/// `FALL_REST_EYE`: the eye of a body lying on its back, metres.
pub const FALL_REST_EYE: f64 = 0.25;
/// `FALL_TIME`: seconds from standing to the ground.
pub const FALL_TIME: f64 = 0.75;
/// `FALL_LOOK_UP`: the pitch at rest, radians.
pub const FALL_LOOK_UP: f64 = 1.3;
/// `FALL_LOOK_TIME`: the head tips back a beat slower than the body drops.
pub const FALL_LOOK_TIME: f64 = 1.25;

/// `fallCurve(elapsed)`: the fall's share of the drop and of the look up, with the landing's jolt.
pub fn fall_curve(elapsed: f64) -> (f64, f64) {
    let e = elapsed.max(0.0);
    let p = (e / FALL_TIME).clamp(0.0, 1.0);
    let mut drop = p * p;
    let after = e - FALL_TIME;
    if after > 0.0 && after < 0.28 {
        drop -= 0.07 * (after / 0.28 * std::f64::consts::PI).sin();
    }
    let q = (e / FALL_LOOK_TIME).clamp(0.0, 1.0);
    let mut look = 1.0 - (1.0 - q).powi(3);
    if after > 0.0 && after < 0.35 {
        look += 0.06 * (after / 0.35 * std::f64::consts::PI).sin();
    }
    (drop, look)
}

pub struct DeathScreen {
    seq: PlayerDeathSequence,
    /// The Enhanced skins' fall in place of the classic sink.
    fall: bool,
    online: bool,
    /// The screen's own clock, s (the sequence's stops short of its reset).
    clock: f64,
    fell_at_ms: f64,
    eye_height: f64,
    /// The pitch the player had, kept on the first tilt.
    pitch_from: Option<f64>,
    /// A death in the open zone: the seconds it had already lain before a rejoin (`wildDeath().served`).
    pub wild: Option<f64>,
}

impl DeathScreen {
    /// `eye` and `capsule` the body's heights, metres; `wall_ms` the wall clock at the fall.
    pub fn new(eye: f64, capsule: f64, fall: bool, online: bool, wall_ms: f64) -> DeathScreen {
        // shortcut: the cry's race and the CombatVoices setting are not read here; the classic cry is chosen.
        let seq = PlayerDeathSequence::new(eye, capsule, None, false);
        DeathScreen {
            seq,
            fall,
            online,
            clock: 0.0,
            fell_at_ms: wall_ms,
            eye_height: eye,
            pitch_from: None,
            wild: None,
        }
    }

    /// The cry the fall plays (`deathSound`).
    pub fn sound(&self) -> i64 {
        self.seq.death_sound
    }

    /// How far the eye has gone down, metres.
    pub fn drop(&self) -> f64 {
        if !self.fall {
            return self.seq.drop();
        }
        fall_curve(self.seq.elapsed).0 * (self.eye_height - FALL_REST_EYE).max(0.0)
    }

    /// `tiltView`: the fall's pitch from the player's own `pitch`, which is kept on the first call; None on the classic
    /// skin or once reset.
    pub fn tilt(&mut self, pitch: f64) -> Option<f64> {
        if !self.fall || self.seq.reset {
            return None;
        }
        let from = *self.pitch_from.get_or_insert(pitch);
        Some(from + (FALL_LOOK_UP - from) * fall_curve(self.seq.elapsed).1)
    }

    /// The reset ran: the rise or the end was asked.
    pub fn is_reset(&self) -> bool {
        self.seq.reset
    }

    /// The world's fade to black, 0..1.
    pub fn fade(&self) -> f64 {
        self.seq.fade()
    }

    /// `holdSeconds`: the online wait, the body's or the open zone's less what a rejoin had served.
    pub fn hold_seconds(&self) -> f64 {
        self.wild.map_or(DEATH_AUTO_RISE_S, |served| WILD_DEATH_HOLD_S - served)
    }

    /// `canRise`: offline always, online once the minimum has passed.
    pub fn can_rise(&self) -> bool {
        !self.online || self.clock + self.wild.unwrap_or(0.0) >= DEATH_RISE_MIN_S
    }

    /// `respawnIn`: whole seconds before an online rise; None offline.
    pub fn respawn_in(&self) -> Option<f64> {
        self.online.then(|| (self.hold_seconds() - self.clock).ceil().max(0.0))
    }

    /// One frame of `dt` s at the wall clock `wall_ms`: true on the frame the reset is due.
    pub fn tick(&mut self, dt: f64, wall_ms: f64) -> bool {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        if !self.fall && !self.online {
            return self.seq.tick(dt);
        }
        self.clock += dt;
        if self.online {
            self.clock = self.clock.max((wall_ms - self.fell_at_ms) / 1000.0);
        }
        if self.online && self.clock >= self.hold_seconds() {
            return self.seq.tick(DEATH_TIME_BEFORE_RESET + 1.0);
        }
        let room = DEATH_TIME_BEFORE_RESET - 1e-3 - self.seq.elapsed;
        self.seq.tick(dt.min(room).max(0.0))
    }

    /// `input('confirm')`: Enter resets once the screen may rise; true when the reset is due.
    pub fn confirm(&mut self) -> bool {
        self.can_rise() && self.seq.tick(DEATH_TIME_BEFORE_RESET + 1.0)
    }

    /// The line under the title (the classic face's hint).
    pub fn hint(&self) -> String {
        match self.respawn_in() {
            Some(n) if self.can_rise() => format!("RISING IN {n}   ENTER now"),
            Some(n) => format!("RISING IN {n}"),
            // shortcut: this client has no quickload, so no F11 is offered (FIX-E's law); a Legacy rise is not read.
            None => "ENTER end".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_the_body_lies_ten_seconds_or_rises_on_enter() {
        let mut d = DeathScreen::new(1.7, 1.8, false, true, 1000.0);
        assert_eq!(d.hint(), "RISING IN 10   ENTER now");
        assert!(!d.tick(1.0, 2000.0));
        assert!(d.drop() > 0.0, "the classic eye sinks");
        // the wall clock wins over a slow frame
        assert!(!d.tick(0.016, 6000.0));
        assert_eq!(d.respawn_in(), Some(5.0));
        assert!(d.tick(0.016, 11_000.0), "the hold ran out");
        assert!(!d.tick(0.016, 12_000.0) && !d.confirm(), "once");
        let mut e = DeathScreen::new(1.7, 1.8, false, true, 0.0);
        assert!(e.confirm(), "Enter rises at once");
    }

    #[test]
    fn offline_the_classic_ends_in_three_seconds_and_the_enhanced_waits() {
        let mut c = DeathScreen::new(1.7, 1.8, false, false, 0.0);
        assert_eq!((c.hint().as_str(), c.respawn_in()), ("ENTER end", None));
        assert!(!c.tick(2.0, 0.0) && c.tick(1.5, 0.0));
        let mut f = DeathScreen::new(1.7, 1.8, true, false, 0.0);
        for _ in 0..100 {
            assert!(!f.tick(0.5, 0.0));
        }
        assert!((f.drop() - 1.45).abs() < 1e-9, "the body lies on its back");
        assert!((f.tilt(0.2).unwrap() - FALL_LOOK_UP).abs() < 1e-9, "and looks up");
        assert!(f.confirm() && f.tilt(0.2).is_none());
    }

    #[test]
    fn the_open_zone_holds_less_what_a_rejoin_served() {
        let mut d = DeathScreen::new(1.7, 1.8, true, true, 0.0);
        d.wild = Some(4.0);
        assert_eq!(d.respawn_in(), Some(WILD_DEATH_HOLD_S - 4.0));
        let (drop, look) = fall_curve(FALL_TIME + 0.14);
        assert!(drop < 1.0 && look > 0.9, "the landing's jolt");
    }
}
