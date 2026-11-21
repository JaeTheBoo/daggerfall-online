//! A puppet's pose: a foe its owner's machine runs, drawn here from the owner's stream (src/scenes/exteriorFoes.js puppetStep and
//! the puppet arm of its update). The feet ease toward the streamed feet, a far jump snaps, the yaw is the stream's, and
//! the pose is picked from the streamed state. Whether a puppet's blow or cast lands, its leap gate and its owner's
//! blow budget are rules (dfo-scenerules); this module only draws what the stream says.

use dfo_mobiles::{Intent, State};

/// The ease's time (the stream's interval), in seconds.
pub const PUPPET_EASE_S: f64 = 0.2;
/// Farther than this from the streamed feet (metres), the puppet jumps there.
pub const PUPPET_SNAP: f64 = 3.0;
/// Closer than this (metres), an eased puppet that the stream calls still stands still.
pub const PUPPET_STILL: f64 = 0.02;

/// Eases `feet` toward the streamed feet `target` (already led along its way and in this frame's coordinates) and
/// answers whether the puppet walks this frame. With no target yet, it stands where it is and does not walk.
pub fn puppet_ease(feet: &mut [f64; 3], target: Option<[f64; 3]>, streamed_moving: bool, dt: f64) -> bool {
    let Some(t) = target else { return false };
    let (dx, dy, dz) = (t[0] - feet[0], t[1] - feet[1], t[2] - feet[2]);
    let d2 = dx * dx + dy * dy + dz * dz;
    if d2 > PUPPET_SNAP * PUPPET_SNAP {
        *feet = t;
    } else {
        let k = (dt / PUPPET_EASE_S).min(1.0);
        feet[0] += dx * k;
        feet[1] += dy * k;
        feet[2] += dz * k;
    }
    streamed_moving || d2 > PUPPET_STILL * PUPPET_STILL
}

/// What the stream says of a puppet this frame, for its pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PuppetState {
    pub moving: bool,
    /// The stream's strike count moved this frame.
    pub strike_edge: bool,
    /// That strike was a ranged one.
    pub ranged: bool,
    /// The hurt one-shot is held (a health drop the sprite has not shown yet) or the owner's blow staggered it.
    pub hurting: bool,
    /// A cast the stream named that this machine did not land: its one-shot alone.
    pub casting: bool,
    /// The owner's wind-up holds the arm.
    pub hold: bool,
    /// The owner's revenant kneels, or burns away.
    pub kneels: bool,
    /// The owner's revenant rises, sworn.
    pub spared: bool,
}

/// The pose a puppet shows: the animation driven by the stream, or a held pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PuppetPose {
    /// The mobile's update, with its intent and whether the arm is held (the wind-up).
    Animate { intent: Intent, hold: bool },
    /// A held pose: the state and the frame (-1 is the state's last).
    Held { state: State, frame: i32 },
}

/// The puppet's pose: a kneeling (or burning) one holds Hurt's last frame, a spared one stands Idle, any other
/// animates from the stream.
pub fn puppet_pose(s: &PuppetState) -> PuppetPose {
    if s.kneels {
        return PuppetPose::Held { state: State::Hurt, frame: -1 };
    }
    if s.spared {
        return PuppetPose::Held { state: State::Idle, frame: 0 };
    }
    PuppetPose::Animate {
        intent: Intent {
            moving: s.moving,
            striking: s.strike_edge && !s.ranged,
            ranged_striking: s.strike_edge && s.ranged,
            hurting: s.hurting,
            casting: s.casting,
            attack_roll: 0,
        },
        hold: s.hold,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eases_snaps_and_stands() {
        let mut f = [0.0, 0.0, 0.0];
        assert!(!puppet_ease(&mut f, None, true, 0.1));
        assert_eq!(f, [0.0; 3]);
        // half the ease's time: half the way
        assert!(puppet_ease(&mut f, Some([2.0, 0.0, 0.0]), false, 0.1));
        assert_eq!(f, [1.0, 0.0, 0.0]);
        // a long frame never overshoots
        puppet_ease(&mut f, Some([2.0, 0.0, 0.0]), false, 1.0);
        assert_eq!(f, [2.0, 0.0, 0.0]);
        // farther than the snap: there at once
        assert!(puppet_ease(&mut f, Some([2.0, 0.0, 5.5]), false, 0.01));
        assert_eq!(f, [2.0, 0.0, 5.5]);
        // inside the stillness, and the stream says still: no walk
        assert!(!puppet_ease(&mut f, Some([2.01, 0.0, 5.5]), false, 0.01));
        assert!(puppet_ease(&mut f, Some([2.01, 0.0, 5.5]), true, 0.01));
    }

    #[test]
    fn poses() {
        let s = PuppetState { strike_edge: true, ranged: true, moving: true, ..Default::default() };
        match puppet_pose(&s) {
            PuppetPose::Animate { intent, hold } => {
                assert!(intent.ranged_striking && !intent.striking && intent.moving && !hold);
            }
            p => panic!("{p:?}"),
        }
        let k = PuppetState { kneels: true, spared: true, ..Default::default() };
        assert_eq!(puppet_pose(&k), PuppetPose::Held { state: State::Hurt, frame: -1 });
        let sp = PuppetState { spared: true, ..Default::default() };
        assert_eq!(puppet_pose(&sp), PuppetPose::Held { state: State::Idle, frame: 0 });
    }
}
