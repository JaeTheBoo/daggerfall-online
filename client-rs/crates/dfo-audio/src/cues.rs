//! What the port's sound drivers ask of the engine, as data. The JS drivers call `src/systems/audio.js` directly
//! (playOneShot, play3d, setBed, setBed3d, loop, fadeFar); here each driver answers a list of [`Cue`]s and the app plays
//! them on [`crate::engine::AudioEngine`] (see the crate's "dfo-app wiring" notes). Nothing here decides an outcome.
//!
//! [`Cue::line`] is the one text form the conformance traces compare: conformance/assets/dssound.mjs records the JS
//! drivers' calls in the same words.

use std::fmt::Write;

/// A clip: DAGGER.SND's record index, or a key the port registered (a made sound, a loose WAV).
#[derive(Clone, Debug, PartialEq)]
pub enum Clip {
    Index(u32),
    Key(String),
}

impl Clip {
    pub fn key(k: &str) -> Self {
        Clip::Key(k.to_string())
    }
}

impl std::fmt::Display for Clip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Clip::Index(i) => write!(f, "{i}"),
            Clip::Key(k) => f.write_str(k),
        }
    }
}

/// src/systems/audio.js play3d's options, each as the caller gave it (None: the engine's default).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opts3d {
    pub ref_distance: Option<f64>,
    pub max_distance: Option<f64>,
    pub pitch: Option<f64>,
    pub far: Option<&'static str>,
    pub distance_model: Option<&'static str>,
    pub lowpass: Option<f64>,
    /// audio.play3dVoice's key: the sound kept under it, for a later [`Cue::Hush`].
    pub voice: Option<String>,
}

/// One request of the engine.
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// audio.playOneShot(clip, volume, pitch).
    OneShot { clip: Clip, volume: f64, pitch: f64 },
    /// audio.play3d(clip, pos, volume, opts).
    Play3d { clip: Clip, pos: [f64; 3], volume: f64, opts: Opts3d },
    /// audio.setBed(name, clip | null, { volume, pitch }).
    SetBed { name: &'static str, clip: Option<String>, volume: f64, pitch: f64 },
    /// audio.setBed3d(name, clip | null, pos, { volume, refDistance, maxDistance }).
    SetBed3d {
        name: &'static str,
        clip: Option<String>,
        pos: Option<[f64; 3]>,
        volume: f64,
        ref_distance: f64,
        max_distance: f64,
    },
    /// audio.fadeFar(name): the far shots played under `name` let go.
    FadeFar(&'static str),
    /// The sound kept under a voice key fades and stops.
    Hush(String),
}

/// A number as the traces print it: six places, never "-0".
pub fn num(x: f64) -> String {
    let s = format!("{:.6}", x + 0.0);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

fn pos(p: &[f64; 3]) -> String {
    format!("{} {} {}", num(p[0]), num(p[1]), num(p[2]))
}

impl Cue {
    /// The trace's words for this cue (dssound.mjs `line`).
    pub fn line(&self) -> String {
        match self {
            Cue::OneShot { clip, volume, pitch } => format!("one {clip} v={} p={}", num(*volume), num(*pitch)),
            Cue::Play3d { clip, pos: p, volume, opts } => {
                let mut s = format!("3d {clip} {} v={}", pos(p), num(*volume));
                if let Some(r) = opts.ref_distance {
                    let _ = write!(s, " ref={}", num(r));
                }
                if let Some(m) = opts.max_distance {
                    let _ = write!(s, " max={}", num(m));
                }
                if let Some(p) = opts.pitch {
                    let _ = write!(s, " p={}", num(p));
                }
                if let Some(f) = opts.far {
                    let _ = write!(s, " far={f}");
                }
                if let Some(d) = opts.distance_model {
                    let _ = write!(s, " model={d}");
                }
                if let Some(l) = opts.lowpass {
                    let _ = write!(s, " lp={}", num(l));
                }
                if let Some(v) = &opts.voice {
                    let _ = write!(s, " voice={v}");
                }
                s
            }
            Cue::SetBed { name, clip, volume, pitch } => {
                format!("bed {name} {} v={} p={}", clip.as_deref().unwrap_or("-"), num(*volume), num(*pitch))
            }
            Cue::SetBed3d { name, clip, pos: p, volume, ref_distance, max_distance } => format!(
                "bed3d {name} {} {} v={} ref={} max={}",
                clip.as_deref().unwrap_or("-"),
                p.as_ref().map_or("-".to_string(), pos),
                num(*volume),
                num(*ref_distance),
                num(*max_distance)
            ),
            Cue::FadeFar(n) => format!("fadeFar {n}"),
            Cue::Hush(v) => format!("hush {v}"),
        }
    }
}

/// `PEER_SOUND_PROFILE` (src/net/remotePlayers.js): another player's sounds play at them, full inside 6 m and silent
/// past 30, on the linear fall.
pub const PEER_REF_DISTANCE: f64 = 6.0;
pub const PEER_MAX_DISTANCE: f64 = 30.0;

/// `peerInEarshot(f, eye)`: past the far edge nothing is made at all.
pub fn peer_in_earshot(at: [f64; 3], eye: [f64; 3]) -> bool {
    let d = [at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < PEER_MAX_DISTANCE
}

/// `peerSound(audio, clip, at, volume)`: a peer's sound, played at them on the peers' profile.
pub fn peer_sound(clip: u32, at: [f64; 3], volume: f64) -> Cue {
    let opts = Opts3d {
        ref_distance: Some(PEER_REF_DISTANCE),
        max_distance: Some(PEER_MAX_DISTANCE),
        distance_model: Some("linear"),
        ..Default::default()
    };
    Cue::Play3d { clip: Clip::Index(clip), pos: at, volume, opts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_never_print_negative_zero() {
        assert_eq!(num(-0.0), "0.000000");
        assert_eq!(num(-1e-9), "0.000000");
        assert_eq!(num(-0.5), "-0.500000");
    }
}
