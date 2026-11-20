//! The pure sound-effect maths of `src/systems/audio.js`: the positional gain, the voice cap, the limiter's ceiling,
//! the 8-bit decode, and the stereo placement of a source about the ear.

/// The most one-shots that sound at once (DFU's Unity project: `m_RealVoiceCount` 32).
pub const REAL_VOICES: usize = 32;
/// How long a stolen or stopped voice takes to fade to nothing (s).
pub const VOICE_FADE_S: f64 = 0.08;

/// The limiter's compressor settings (dB, ratio, seconds), as `LIMITER`.
pub const LIMITER_THRESHOLD_DB: f64 = -3.0;
pub const LIMITER_RATIO: f64 = 20.0;
pub const LIMITER_ATTACK_S: f64 = 0.001;
pub const LIMITER_RELEASE_S: f64 = 0.12;
pub const LIMIT_LINEAR: f64 = 0.75;
pub const LIMIT_CEILING: f64 = 0.98;
pub const LIMIT_RANGE: f64 = 4.0;

/// WebAudio's PannerNode distance models, which the JS sources use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceModel {
    Linear,
    Inverse,
    Exponential,
}

impl DistanceModel {
    /// The JS name; anything else is `inverse`, the JS default arm.
    pub fn parse(s: &str) -> Self {
        match s {
            "linear" => Self::Linear,
            "exponential" => Self::Exponential,
            _ => Self::Inverse,
        }
    }
}

/// A positional source's profile: `play3d`'s options (min 1, max 500, inverse: DaggerfallAudioSource's shape).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rolloff {
    pub ref_distance: f64,
    pub max_distance: f64,
    pub model: DistanceModel,
    pub rolloff_factor: f64,
}

impl Rolloff {
    /// `loop3d`'s default: linear, max 5 m, or a torch's burning is heard almost everywhere.
    pub const LOOP: Self = Self {
        ref_distance: 1.0,
        max_distance: 5.0,
        model: DistanceModel::Linear,
        rolloff_factor: 1.0,
    };
}

impl Default for Rolloff {
    fn default() -> Self {
        Self {
            ref_distance: 1.0,
            max_distance: 500.0,
            model: DistanceModel::Inverse,
            rolloff_factor: 1.0,
        }
    }
}

/// `distanceGain`: the share of a source's level that reaches the ear at distance `d`, as the Web Audio spec writes
/// its distance models.
pub fn distance_gain(d: f64, r: &Rolloff) -> f64 {
    let rf = r.ref_distance.max(1e-6);
    let k = r.rolloff_factor.max(0.0);
    let x = rf.max(if d.is_finite() { d } else { 0.0 });
    match r.model {
        DistanceModel::Linear => {
            let max = rf.max(r.max_distance);
            if max > rf {
                (1.0 - (k * (x.min(max) - rf)) / (max - rf)).max(0.0)
            } else {
                1.0
            }
        }
        DistanceModel::Exponential => (x / rf).powf(-k),
        DistanceModel::Inverse => rf / (rf + k * (x - rf)),
    }
}

/// A one-shot still sounding, as the voice law sees it: its level at the ear and whether it is the player's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceLevel {
    pub level: f64,
    pub flat: bool,
}

/// `voiceRoom`: may a shot at `level` sound while `live` sound (oldest first)? Answers (play, the index to steal).
/// Under `max` it plays. At it, a flat shot (the player's own) always plays and steals the quietest positional voice
/// (the quietest flat one when all are flat); a positional shot plays only as loud as the quietest positional voice
/// or louder, and steals it. The oldest wins a tie.
pub fn voice_room(
    live: &[VoiceLevel],
    level: f64,
    max: usize,
    flat: bool,
) -> (bool, Option<usize>) {
    if live.len() < max {
        return (true, None);
    }
    let quietest = |want_flat: bool| {
        let mut best: Option<usize> = None;
        for (i, v) in live.iter().enumerate() {
            if v.flat == want_flat && best.is_none_or(|b| v.level < live[b].level) {
                best = Some(i);
            }
        }
        best
    };
    let (q, qf) = (quietest(false), quietest(true));
    if flat {
        return match q.or(qf) {
            Some(s) => (true, Some(s)),
            None => (false, None),
        };
    }
    match q {
        Some(s) if level >= live[s].level => (true, Some(s)),
        _ => (false, None),
    }
}

/// `limitAmplitude`: the soft ceiling: the signal itself to LIMIT_LINEAR, then a tanh shoulder to LIMIT_CEILING.
pub fn limit_amplitude(s: f64) -> f64 {
    let a = s.abs();
    if a <= LIMIT_LINEAR {
        return s;
    }
    let room = LIMIT_CEILING - LIMIT_LINEAR;
    s.signum() * (LIMIT_LINEAR + room * ((a - LIMIT_LINEAR) / room).tanh())
}

/// `limiterCurve`: the ceiling sampled over the WaveShaper's [-1, 1], whose input is the signal over LIMIT_RANGE.
pub fn limiter_curve(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| limit_amplitude(LIMIT_RANGE * ((2 * i) as f64 / (n - 1) as f64 - 1.0)) as f32)
        .collect()
}

/// `limiterTrim`: the gain that takes a compressor's make-up gain back out (the Web Audio spec's make-up).
pub fn limiter_trim() -> f64 {
    10f64.powf((0.6 * LIMITER_THRESHOLD_DB * (1.0 - 1.0 / LIMITER_RATIO)) / 20.0)
}

/// `pcm8ToFloat32`: unsigned 8-bit PCM to samples, (b - 128) / 128.
pub fn pcm8_to_f32(bytes: &[u8]) -> Vec<f32> {
    bytes.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect()
}

/// `audioFrame`: the scene is left-handed (x east, y up, z north), WebAudio right-handed; z is negated once here.
pub fn audio_frame(p: [f64; 3]) -> [f64; 3] {
    [p[0], p[1], -p[2]]
}

/// The equal-power stereo gains (left, right) for a pan in [-1, 1]: the Web Audio spec's StereoPannerNode on a
/// mono input.
pub fn equal_power(pan: f64) -> (f64, f64) {
    let x = (pan.clamp(-1.0, 1.0) + 1.0) / 2.0;
    let a = x * std::f64::consts::FRAC_PI_2;
    (a.cos(), a.sin())
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> Option<[f64; 3]> {
    let l = dot(a, a).sqrt();
    (l > 0.0).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

/// The stereo gains (left, right) of a source at `pos` heard by an ear at `ear` facing `forward`, all in scene
/// coordinates: the Web Audio spec's PannerNode azimuth and its equal-power panning, after `audio_frame`.
/// It keeps the side (a source on the right plays on the right) and folds a source behind onto the front; the engine
/// places its sources with [`crate::head::Head`], the stand-in for the JS's HRTF panner.
pub fn panner_gains(ear: [f64; 3], forward: [f64; 3], pos: [f64; 3]) -> (f64, f64) {
    let mut az = azimuth_elevation(ear, forward, pos).0.clamp(-180.0, 180.0);
    if az < -90.0 {
        az = -180.0 - az;
    } else if az > 90.0 {
        az = 180.0 - az;
    }
    equal_power(az / 90.0)
}

/// The Web Audio spec's PannerNode azimuth and elevation (degrees) of a source at `pos` heard by an ear at `ear`
/// facing `forward` with up +y, all in scene coordinates (turned by `audio_frame` here). Azimuth 0 is ahead, +90 the
/// right hand, ±180 behind; elevation +90 is overhead. A source at the ear is ahead, (0, 0).
pub fn azimuth_elevation(ear: [f64; 3], forward: [f64; 3], pos: [f64; 3]) -> (f64, f64) {
    let (ear, fwd, pos) = (audio_frame(ear), audio_frame(forward), audio_frame(pos));
    (|| {
        let to = norm(sub(pos, ear))?;
        let fwd = norm(fwd)?;
        let right = norm(cross(fwd, [0.0, 1.0, 0.0]))?;
        let up = cross(right, fwd);
        let mut el = 90.0 - dot(to, up).clamp(-1.0, 1.0).acos().to_degrees();
        if el > 90.0 {
            el = 180.0 - el;
        } else if el < -90.0 {
            el = -180.0 - el;
        }
        let Some(projected) = norm(sub(to, up.map(|c| c * dot(to, up)))) else {
            return Some((0.0, el));
        };
        let mut az = dot(projected, right).clamp(-1.0, 1.0).acos().to_degrees();
        if dot(projected, fwd) < 0.0 {
            az = 360.0 - az;
        }
        Some((
            if (0.0..=270.0).contains(&az) {
                90.0 - az
            } else {
                450.0 - az
            },
            el,
        ))
    })()
    .unwrap_or((0.0, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_source_on_the_right_plays_on_the_right() {
        // facing north (+z), east (+x) is the right hand in the scene's frame
        let (l, r) = panner_gains([0.0; 3], [0.0, 0.0, 1.0], [5.0, 0.0, 0.0]);
        assert!(r > 0.99 && l < 0.01, "{l} {r}");
        let (l, r) = panner_gains([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 5.0]);
        assert!((l - r).abs() < 1e-9);
        let (l, r) = panner_gains([0.0; 3], [0.0, 0.0, 1.0], [-3.0, 0.0, -3.0]);
        assert!(l > r);
    }
}
