//! What a weapon technique feels like, ported from `src/combat/technique/techniqueFx.js`: the camera's springs (pitch,
//! roll, eye height, field of view) and the hands' dip, kicked at each of a technique's moments, and what the moment
//! asks of the host (a shake, a burst, a sound). The springs are critically damped and stepped in closed form, so any
//! frame rate draws the same curve; V8's `Math.exp` keeps the steps bit for bit with the JS.

use dfo_mw::jsmath::v8math;

/// The springs' channels.
pub const PITCH: usize = 0;
pub const ROLL: usize = 1;
pub const EYE: usize = 2;
pub const FOV: usize = 3;
pub const HANDS: usize = 4;
/// Each channel's stiffness (1/s).
pub const FX_K: [f64; 5] = [17.0, 11.0, 14.0, 9.0, 15.0];
const REST_X: f64 = 1e-5;
const REST_V: f64 = 1e-4;
const DEG: f64 = std::f64::consts::PI / 180.0;

/// A moment's camera peaks as the screen shows them: degrees, metres (down negative), degrees wider.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cam {
    pub pitch: f64,
    pub roll: f64,
    pub eye: f64,
    pub fov: f64,
}

/// One row of TECH_FX.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    pub cam: Option<Cam>,
    pub hands: f64,
    pub shake: f64,
    pub burst: Option<&'static str>,
    pub r: Option<f64>,
    /// A DAGGER.SND index, its volume and pitch.
    pub sound: Option<(u32, f64, f64)>,
}

const SWING_LOW: u32 = 105;
const SWING_HIGH: u32 = 106;
const SWING_MEDIUM: u32 = 347;
const FALL_HARD: u32 = 92;

const fn cam(pitch: f64, roll: f64, eye: f64, fov: f64) -> Option<Cam> {
    Some(Cam { pitch, roll, eye, fov })
}
const fn m(
    cam: Option<Cam>,
    hands: f64,
    shake: f64,
    burst: Option<&'static str>,
    r: Option<f64>,
    sound: Option<(u32, f64, f64)>,
) -> Moment {
    Moment { cam, hands, shake, burst, r, sound }
}

/// TECH_FX: a technique's moment (release, hit, loose, shaft, close).
pub fn tech_fx(id: &str, moment: &str) -> Option<Moment> {
    Some(match (id, moment) {
        ("volley", "release") => m(cam(0.9, 0.0, 0.0, -2.0), 0.03, 0.0, None, None, None),
        ("volley", "loose") => m(None, 0.0, 0.0, Some("flare"), None, None),
        ("volley", "shaft") => m(None, 0.0, 0.0, Some("shaft"), None, None),
        ("volley", "close") => m(None, 0.0, 0.5, Some("close"), None, None),
        ("pierce", "release") => m(cam(0.0, 0.0, 0.0, -1.5), 0.0, 0.0, None, None, None),
        ("pierce", "loose") => m(cam(1.4, 0.0, 0.0, -3.5), 0.05, 0.8, Some("tracer"), None, None),
        ("leap", "release") => m(cam(-1.0, 0.0, 0.0, 7.0), 0.0, 0.0, None, None, Some((SWING_LOW, 0.9, 0.8))),
        ("leap", "hit") => {
            m(cam(-3.0, 0.0, -0.12, -4.0), 0.08, 2.6, Some("land"), Some(2.5), Some((FALL_HARD, 0.9, 0.85)))
        }
        ("kick", "release") => m(cam(-0.8, 0.0, 0.0, 6.0), 0.0, 0.0, None, None, Some((SWING_LOW, 0.8, 0.95))),
        ("kick", "hit") => {
            m(cam(-2.2, 0.0, -0.09, 0.0), 0.06, 1.8, Some("land"), Some(2.0), Some((FALL_HARD, 0.75, 1.05)))
        }
        ("whirlwind", "release") => m(cam(0.0, -3.0, 0.0, 0.0), 0.0, 0.0, None, None, Some((SWING_MEDIUM, 1.0, 0.75))),
        ("whirlwind", "hit") => m(cam(0.0, 2.0, 0.0, 0.0), 0.04, 0.9, Some("sweep"), Some(3.0), None),
        ("slam", "release") => m(cam(2.0, 0.0, 0.0, 0.0), 0.0, 0.0, None, None, Some((SWING_LOW, 1.0, 0.7))),
        ("slam", "hit") => {
            m(cam(-3.5, 0.0, -0.14, -3.0), 0.11, 3.2, Some("shock"), Some(3.5), Some((FALL_HARD, 1.0, 0.7)))
        }
        ("crush", "release") => m(cam(1.2, 0.0, 0.0, 0.0), 0.0, 0.0, None, None, Some((SWING_LOW, 0.9, 0.85))),
        ("crush", "hit") => m(cam(-2.2, 0.0, 0.0, 0.0), 0.07, 1.6, Some("star"), None, None),
        ("haymaker", "release") => m(cam(0.0, -2.0, 0.0, -3.0), 0.0, 0.0, None, None, Some((SWING_LOW, 0.9, 0.95))),
        ("haymaker", "hit") => m(cam(-1.2, 1.5, 0.0, 2.0), 0.05, 1.4, Some("punch"), None, None),
        ("cleave", "release") => m(cam(0.0, -2.5, 0.0, 0.0), 0.0, 0.0, None, None, Some((SWING_MEDIUM, 1.0, 0.8))),
        ("cleave", "hit") => m(cam(-0.8, 2.5, 0.0, 0.0), 0.05, 1.1, Some("arc"), Some(3.2), None),
        ("execute", "release") => m(cam(1.6, 0.0, 0.0, 0.0), 0.0, 0.0, None, None, Some((SWING_LOW, 1.0, 0.75))),
        ("execute", "hit") => m(cam(-2.8, 0.0, -0.06, 0.0), 0.09, 2.0, Some("chop"), None, None),
        ("shadowstep", "release") => {
            m(cam(0.0, -2.0, 0.0, 8.0), 0.0, 0.0, Some("vanish"), None, Some((SWING_HIGH, 0.8, 1.25)))
        }
        ("shadowstep", "hit") => m(cam(0.0, 2.0, 0.0, -3.0), 0.05, 1.0, Some("star"), None, None),
        ("lunge", "release") => m(cam(-0.6, 0.0, 0.0, 7.0), 0.0, 0.0, None, None, Some((SWING_MEDIUM, 0.9, 1.1))),
        ("lunge", "hit") => m(cam(-1.4, 0.0, 0.0, -3.0), 0.06, 1.2, Some("trail"), None, None),
        _ => return None,
    })
}

/// The player's "Technique camera motion" off the shelf: 0..1, 1 when it holds nothing usable.
pub fn technique_motion(v: Option<f64>) -> f64 {
    match v {
        Some(x) if x.is_finite() => x.clamp(0.0, 1.0),
        _ => 1.0,
    }
}

/// What a moment asks of the host's door.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub shake: Option<f64>,
    /// The burst's recipe and its radius override.
    pub burst: Option<(&'static str, Option<f64>)>,
    pub sound: Option<(u32, f64, f64)>,
}

/// The springs: position then velocity per channel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TechniqueFx {
    sv: [f64; 10],
    live: bool,
}

impl TechniqueFx {
    fn kick(&mut self, ch: usize, peak: f64) {
        if peak == 0.0 || peak.is_nan() {
            return;
        }
        self.sv[ch * 2 + 1] += peak * FX_K[ch] * std::f64::consts::E;
        self.live = true;
    }

    /// kickFx: a camera and a hands' dip kicked at `m` of their peaks; the roll is negated (the lens mirrors x).
    pub fn kick_fx(&mut self, c: Option<Cam>, hands: f64, m: f64) {
        if !(m > 0.0) {
            return;
        }
        if let Some(c) = c {
            self.kick(PITCH, c.pitch * DEG * m);
            self.kick(ROLL, -c.roll * DEG * m);
            self.kick(EYE, c.eye * m);
            self.kick(FOV, c.fov * m);
        }
        if hands > 0.0 {
            self.kick(HANDS, hands * m);
        }
    }

    /// techniqueCue: None when the technique has no such moment. `motion` the player's setting, `place` whether the
    /// burst has a where, `sounds_on` the port's own sounds.
    pub fn cue(&mut self, id: &str, moment: &str, motion: f64, place: bool, sounds_on: bool) -> Option<Asked> {
        let row = tech_fx(id, moment)?;
        let mut a = Asked::default();
        if motion > 0.0 {
            self.kick_fx(row.cam, row.hands, motion);
            if row.shake != 0.0 {
                a.shake = Some(row.shake * motion);
            }
        }
        if place {
            a.burst = row.burst.map(|b| (b, row.r));
        }
        if sounds_on {
            a.sound = row.sound;
        }
        Some(a)
    }

    /// stepTechniqueFx: every spring stepped `dt` toward rest in closed form.
    pub fn step(&mut self, dt: f64) {
        if !self.live || !(dt > 0.0) {
            return;
        }
        let mut any = false;
        for (i, &k) in FX_K.iter().enumerate() {
            let (x, v) = (self.sv[i * 2], self.sv[i * 2 + 1]);
            if x == 0.0 && v == 0.0 {
                continue;
            }
            let e = v8math::exp(-k * dt);
            let b = v + k * x;
            let mut x1 = (x + b * dt) * e;
            let mut v1 = (v - k * b * dt) * e;
            if x1.abs() < REST_X && v1.abs() < REST_V {
                x1 = 0.0;
                v1 = 0.0;
            } else {
                any = true;
            }
            self.sv[i * 2] = x1;
            self.sv[i * 2 + 1] = v1;
        }
        self.live = any;
    }

    /// The camera's channel: pitch and roll (rad, the camera's own), eye height (m), field of view (degrees).
    pub fn view(&self) -> Cam {
        Cam { pitch: self.sv[PITCH * 2], roll: self.sv[ROLL * 2], eye: self.sv[EYE * 2], fov: self.sv[FOV * 2] }
    }
    /// The hands' dip in screen heights, down.
    pub fn hands(&self) -> f64 {
        self.sv[HANDS * 2]
    }
    pub fn live(&self) -> bool {
        self.live
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kick_peaks_at_its_peak_and_settles() {
        let mut fx = TechniqueFx::default();
        fx.cue("slam", "hit", 1.0, true, true).unwrap();
        let mut peak: f64 = 0.0;
        for _ in 0..600 {
            fx.step(1.0 / 600.0);
            peak = peak.max(fx.hands());
        }
        assert!((peak - 0.11).abs() < 1e-3, "{peak}");
        for _ in 0..600 {
            fx.step(1.0 / 60.0);
        }
        assert!(!fx.live());
        assert_eq!(fx.hands(), 0.0);
    }
}
