//! Outdoor and dungeon foes' display side from src/scenes (src/scenes/exteriorFoes.js and the files that feed it): the puppets'
//! easing, which bodies draw and how. The server decides who fights, hits and dies.
//!
//! Foes and figures the relay or the world stands on this screen, their display side (src/scenes: src/scenes/dragonHost.js,
//! src/scenes/dragonViewHost.js, src/scenes/dragonKeepHost.js, src/scenes/siegeNpcs.js, src/scenes/witchesHost.js, src/scenes/newEraHost.js): which sprite a body shows at an
//! instant, its size, its light, its sounds and its words. Who they are, what they do and every outcome stay the
//! relay's and the rule crates' (dfo-events); see crates/dfo-hosts/HOSTS.md for each file's rule half.

pub mod click_first;
pub mod conceal;
pub mod cues;
pub mod dragon;
pub mod draw;
pub mod new_era;
pub mod puppet;
pub mod roads;
pub mod shaft;
pub mod siege;
pub mod witches;

use dfo_mobiles::unit::{mobile_orientation, Anims};

/// What a sprite-drawn body is doing at an instant: the act's name, the animation table that shows it, the frame
/// (a loop's wraps, a one-shot's is clamped by [`boss_frame`]), and a wind-up's share done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Act {
    pub act: &'static str,
    pub anims: &'static Anims,
    pub frame: f64,
    pub looped: bool,
    pub k: Option<f64>,
}

impl Act {
    pub(crate) fn once(act: &'static str, anims: &'static Anims, frame: f64) -> Act {
        Act { act, anims, frame, looped: false, k: None }
    }
}

/// The record and frame a body draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub record: u16,
    pub frame: u32,
    pub flip: bool,
}

/// src/world/gate/gateBoss.js bossFrame: the record its facing `yaw` shows the camera, and the act's frame of that record's
/// `frame_count` (a loop wraps, a one-shot holds its last).
pub fn boss_frame(
    act: &Act,
    yaw: f64,
    feet: [f64; 3],
    cam: Option<[f64; 3]>,
    frame_count: impl Fn(u16) -> i32,
) -> Drawn {
    let o = mobile_orientation(yaw, feet, cam.unwrap_or(feet));
    let a = act.anims.get(o).unwrap_or(&act.anims[0]);
    let n = f64::from(frame_count(a.record).max(1));
    let frame = if act.looped { ((act.frame % n) + n) % n } else { act.frame.min(n - 1.0).max(0.0) };
    Drawn { record: a.record, frame: frame as u32, flip: a.flip }
}
