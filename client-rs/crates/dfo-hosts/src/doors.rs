//! How a door looks as it swings: src/world/actionSystem.js (`addDoor`, `_tickDoor`, `_applyMatrix`), DFU's
//! DaggerfallActionDoor. Both the dungeon's action doors (src/scenes/dungeonContext.js) and a building's inner doors
//! (src/scenes/interiorContext.js) are drawn this way. Whether a door may open (its lock, a bash, a party's token) is a rule
//! and stays out: the caller says which way the door is going and this answers where the door stands.

use dfo_render::camera::{multiply, Mat4};

/// DaggerfallActionDoor's OpenAngle: the hinge turns (0, -90, 0) degrees in the door's own space.
pub const DOOR_OPEN_ANGLE: f32 = -90.0;
/// DaggerfallActionDoor's OpenDuration, seconds, linear.
pub const DOOR_OPEN_DURATION: f32 = 1.5;

/// A tween's state, as DaggerfallActionDoor.currentState names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TweenState {
    Start,
    Forward,
    End,
    Reverse,
}

/// One linear tween, 0 (closed, or the record's start) to 1: the hinge's swing, or a door record's own Move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub state: TweenState,
    pub t: f32,
    /// Seconds end to end.
    pub duration: f32,
}

impl Tween {
    /// A closed door's hinge.
    pub fn door() -> Self {
        Tween { state: TweenState::Start, t: 0.0, duration: DOOR_OPEN_DURATION }
    }

    /// A door record's Move: its ActionDuration is in twentieths of a second.
    pub fn record_move(action_duration: f32) -> Self {
        Tween { state: TweenState::Start, t: 0.0, duration: action_duration / 20.0 }
    }

    /// Start towards open (`true`) or closed. A tween already there stays put.
    pub fn play(&mut self, open: bool) {
        self.state = match (open, self.t) {
            (true, t) if t >= 1.0 => TweenState::End,
            (false, t) if t <= 0.0 => TweenState::Start,
            (true, _) => TweenState::Forward,
            (false, _) => TweenState::Reverse,
        };
    }

    /// Advance by `dt` seconds. Answers the state it settled in on this step (`Start` is the close completing,
    /// when the JS plays the close sound and makes the door solid again), or `None`.
    pub fn step(&mut self, dt: f32) -> Option<TweenState> {
        let dir = match self.state {
            TweenState::Forward => 1.0,
            TweenState::Reverse => -1.0,
            _ => return None,
        };
        self.t = (self.t + if self.duration > 0.0 { dir * dt / self.duration } else { dir }).clamp(0.0, 1.0);
        let done = if dir > 0.0 { self.t >= 1.0 } else { self.t <= 0.0 };
        if !done {
            return None;
        }
        self.state = if dir > 0.0 { TweenState::End } else { TweenState::Start };
        Some(self.state)
    }
}

/// A door record's Move (ActionRotation in degrees, ActionTranslation in scene units) at its tween's `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorMove {
    pub t: f32,
    pub rotation: [f32; 3],
    pub translation: [f32; 3],
}

/// src/world/mat4.js `trs` with no scale: translation times Unity's Ry * Rx * Rz, degrees.
fn trs(t: [f32; 3], deg: [f32; 3]) -> Mat4 {
    let [(sx, cx), (sy, cy), (sz, cz)] = deg.map(|d| d.to_radians().sin_cos());
    #[rustfmt::skip]
    let m = [
        cy * cz + sy * sx * sz, cx * sz, -sy * cz + cy * sx * sz, 0.0,
        -cy * sz + sy * sx * cz, cx * cz, sy * sz + cy * sx * cz, 0.0,
        sy * cx, -sx, cy * cx, 0.0,
        t[0], t[1], t[2], 1.0,
    ];
    m
}

/// Where the door's model stands: its placement `base`, the hinge turned by `swing_t` in the door's own space, and a
/// record's Move on top (its translation in the world, so before; its rotation in the door's space, so after).
pub fn door_matrix(base: &Mat4, swing_t: f32, mv: Option<DoorMove>) -> Mat4 {
    let mut m = multiply(base, &trs([0.0; 3], [0.0, DOOR_OPEN_ANGLE * swing_t, 0.0]));
    if let Some(d) = mv.filter(|d| d.t != 0.0) {
        let mt = trs(d.translation.map(|v| v * d.t), [0.0; 3]);
        let mr = trs([0.0; 3], d.rotation.map(|v| v * d.t));
        m = multiply(&mt, &multiply(&m, &mr));
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_swings_open_in_a_second_and_a_half_and_tells_when_it_has_closed() {
        let mut d = Tween::door();
        d.play(true);
        assert_eq!(d.step(0.75), None);
        assert!((d.t - 0.5).abs() < 1e-6);
        assert_eq!(d.step(1.0), Some(TweenState::End));
        assert_eq!(d.t, 1.0);
        assert_eq!(d.step(1.0), None, "a settled door does not move");
        d.play(false);
        assert_eq!(d.step(2.0), Some(TweenState::Start), "the close completing");
        d.play(false);
        assert_eq!(d.state, TweenState::Start, "a closed door told to close stays settled");
    }

    #[test]
    fn a_record_move_runs_in_twentieths_of_a_second() {
        let mut m = Tween::record_move(40.0);
        m.play(true);
        m.step(1.0);
        assert!((m.t - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_matrix_matches_the_js_for_a_half_swing_and_a_quarter_move() {
        // src/world/actionSystem.js _applyMatrix in Node: base trs(1,2,3, 0,30,0), swing 0.5, a Move of rotation (10,20,40)
        // and translation (0,0.5,2) at 0.25.
        let base = trs([1.0, 2.0, 3.0], [0.0, 30.0, 0.0]);
        let mv = DoorMove { t: 0.25, rotation: [10.0, 20.0, 40.0], translation: [0.0, 0.5, 2.0] };
        let m = door_matrix(&base, 0.5, Some(mv));
        #[rustfmt::skip]
        let js: Mat4 = [
            0.968_531, 0.173_483, 0.178_469, 0.0,
            -0.178_469, 0.983_870, 0.012_150, 0.0,
            -0.173_483, -0.043_619, 0.983_870, 0.0,
            1.0, 2.125, 3.5, 1.0,
        ];
        for (a, b) in m.iter().zip(js) {
            assert!((a - b).abs() < 1e-5, "{m:?}");
        }
    }

    #[test]
    fn an_open_door_turns_ninety_degrees_about_its_own_up() {
        let m = door_matrix(&trs([0.0; 3], [0.0; 3]), 1.0, None);
        // Unity's -90 about Y takes the door's +x to +z.
        assert!((m[2] - 1.0).abs() < 1e-6 && m[0].abs() < 1e-6, "{m:?}");
    }
}
