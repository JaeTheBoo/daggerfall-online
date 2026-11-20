//! The Way Through (src/scenes/superDungeon/sdThrough.js), its display side: once someone has gone through a
//! Hollow's Rift, a second Rift stands beside me where it stands whole, asked once a second, once a visit; it goes
//! with the Return. Which ring the veil closes on, the rings' draw order, and its light let go far off. The Rift's
//! own look and step are src/scenes/superDungeon/sdEnd.js's; the word that says it is through is the world host's.

use dfo_motor::jsmath::hypot2;
use dfo_scene::sd::dungeon::{sd_through_place, Ring, SdProbe, SD_THROUGH_NEAR_RIFT_M};

/// Its press's key, how often the word is asked (ms), how far off its light is let go (m).
pub const SD_THROUGH_KEY: &str = "sdrift:1";
pub const SD_THROUGH_ASK_MS: f64 = 1000.0;
pub const SD_THROUGH_LIGHT_M: f64 = 30.0;
/// SD_THROUGH_TEXT.
pub const TEXT_TITLE: &str = "The Way Through";
pub const TEXT_TO: &str = "To the Shattered Hour";
pub const TEXT_OPENS: &str = "The Rift stands open. The Way Through opens beside you.";

fn far2(m: &[f64; 16], eye: [f64; 3]) -> f64 {
    (m[12] - eye[0]).powi(2) + (m[13] - eye[1]).powi(2) + (m[14] - eye[2]).powi(2)
}
/// sdVeilModelOf: the nearer to `eye` of the Way Through's window and the Rift's (its window, else its Return's).
pub fn sd_veil_model_of<'a>(
    eye: Option<[f64; 3]>,
    through: Option<&'a [f64; 16]>,
    end: Option<&'a [f64; 16]>,
) -> Option<&'a [f64; 16]> {
    match (through, end, eye) {
        (Some(a), Some(b), Some(e)) => Some(if far2(a, e) <= far2(b, e) { a } else { b }),
        _ => through.or(end),
    }
}
/// sdRingsFarFirst: true when the Way Through is the nearer ring (drawn last, so the Rift first).
pub fn sd_through_nearer(eye: Option<[f64; 3]>, through: Option<&[f64; 16]>, end: Option<&[f64; 16]>) -> bool {
    through.is_some_and(|t| sd_veil_model_of(eye, Some(t), end).is_some_and(|m| std::ptr::eq(m, t)))
}

/// The world host's word on the Hollow's end: whether someone went through, the Rift's own word, whether a Return
/// is still to come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EndWord {
    pub through: bool,
    pub word: bool,
    pub returns: bool,
}
/// What a frame asks of the ring: stand it here (and say its line), or take it out for good.
#[derive(Clone, Debug, PartialEq)]
pub enum ThroughStep {
    Stand(Ring),
    Clear,
}

/// The Way Through's state over a visit.
#[derive(Clone, Debug, Default)]
pub struct SdThrough {
    stood: bool,
    out: bool,
    ask_at: f64,
    me: Option<[f64; 3]>,
    ring_at: Option<[f64; 3]>,
}

impl SdThrough {
    pub fn new() -> Self {
        SdThrough { ask_at: f64::NEG_INFINITY, ..Default::default() }
    }
    /// One frame at `t` (ms): `feet` mine, `yaw` my heading, `word` the host's word (None: none), `rift_at` the
    /// Hollow's Rift's place, `probe` the level's collider.
    pub fn frame(
        &mut self,
        t: f64,
        feet: Option<[f64; 3]>,
        yaw: f64,
        word: Option<EndWord>,
        rift_at: Option<[f64; 3]>,
        probe: Option<&SdProbe>,
    ) -> Option<ThroughStep> {
        if feet.is_some() {
            self.me = feet;
        }
        let f = feet?;
        if self.out || t < self.ask_at {
            return None;
        }
        self.ask_at = t + SD_THROUGH_ASK_MS;
        if self.stood {
            if word.is_some_and(|w| !w.returns) {
                self.out = true;
                self.ring_at = None;
                return Some(ThroughStep::Clear);
            }
            return None;
        }
        let (Some(w), Some(probe)) = (word, probe) else { return None };
        if !w.through || w.word {
            return None;
        }
        let near = rift_at.is_some_and(|a| {
            hypot2(f[0] - a[0], f[2] - a[2]) < SD_THROUGH_NEAR_RIFT_M && (f[1] - a[1]).abs() < SD_THROUGH_NEAR_RIFT_M
        });
        let place = if near { None } else { sd_through_place(f, yaw, probe) }?;
        self.stood = true;
        self.ring_at = Some(place.at);
        Some(ThroughStep::Stand(place))
    }
    /// Whether its light is let go: I stand past SD_THROUGH_LIGHT_M of it.
    pub fn light_let_go(&self) -> bool {
        match (self.ring_at, self.me) {
            (Some(r), Some(m)) => {
                (r[0] - m[0]).powi(2) + (r[1] - m[1]).powi(2) + (r[2] - m[2]).powi(2)
                    > SD_THROUGH_LIGHT_M * SD_THROUGH_LIGHT_M
            }
            _ => false,
        }
    }
    /// Gone with the dungeon.
    pub fn clear(&mut self) {
        self.out = true;
        self.ring_at = None;
    }
}
