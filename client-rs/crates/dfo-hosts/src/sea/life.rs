//! A ship's life by her range (src/scenes/comeSailAway/farLife.js): past [`NEAR_LIFE_M`] of the eye her rigging, sails and
//! particles step one frame in [`FAR_LIFE_EVERY`], on the time she missed. Every boat the sea draws reads the same law:
//! the Come Sail Away pool's, the peers' and the naval host's. A ship whose tree was reshaped or switched since she last
//! lived lives this frame, whatever her range.

/// Within this of the eye (metres, on the ground plane) a ship lives every frame.
pub const NEAR_LIFE_M: f64 = 600.0;
/// Past it, she lives one frame in this many.
pub const FAR_LIFE_EVERY: u32 = 4;

/// A ship's place in the law (`farLife`): her frame of the stride, the time she has missed, and her tree's stamps
/// when she last lived (-1: none yet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Life {
    pub life_n: u32,
    pub life_dt: f64,
    pub shape: i64,
    pub on: i64,
}

impl Life {
    /// The `n`th ship built: ships built one after another step on frames of their own.
    pub fn new(n: u32) -> Self {
        Life { life_n: n % FAR_LIFE_EVERY, life_dt: 0.0, shape: -1, on: -1 }
    }
}

/// One frame of the law for one ship (`farLifeStep`): the time to step her by (this frame's and every one she missed),
/// or None while she is held. No eye or no place to stand her: she lives.
pub fn far_life_step(life: &mut Life, dt: f64, pos: Option<[f64; 3]>, eye: Option<[f64; 3]>) -> Option<f64> {
    life.life_dt += dt;
    if let (Some(e), Some(p)) = (eye, pos) {
        if (p[0] - e[0]).hypot(p[2] - e[2]) > NEAR_LIFE_M {
            life.life_n = (life.life_n + 1) % FAR_LIFE_EVERY;
            if life.life_n != 0 {
                return None;
            }
        }
    }
    let lived = life.life_dt;
    life.life_dt = 0.0;
    Some(lived)
}

/// One frame of the law for a ship's tree (`farTreeStep`): `shape` and `on` her tree's stamps now (prefabShapeStamp,
/// prefabSwitchStamp). A ship whose stamps changed since she last lived lives this frame.
pub fn far_tree_step(
    life: &mut Life,
    dt: f64,
    shape: i64,
    on: i64,
    pos: Option<[f64; 3]>,
    eye: Option<[f64; 3]>,
) -> Option<f64> {
    let kept = life.shape == shape && life.on == on;
    let lived = far_life_step(life, dt, if kept { pos } else { None }, eye);
    life.shape = shape;
    life.on = on;
    lived
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from a Node run of src/scenes/comeSailAway/farLife.js: farLife(5), then farLifeStep with a far ship, then a near one.
    #[test]
    fn a_far_ship_lives_one_frame_in_four_on_her_own_stride() {
        let mut life = Life::new(5);
        assert_eq!(life.life_n, 1);
        let far = Some([700.0, 0.0, 0.0]);
        let eye = Some([0.0, 0.0, 0.0]);
        let steps: Vec<Option<f64>> = (0..6).map(|_| far_life_step(&mut life, 0.25, far, eye)).collect();
        assert_eq!(steps, vec![None, None, Some(0.75), None, None, None]);
        assert_eq!(far_life_step(&mut life, 0.25, Some([10.0, 0.0, 0.0]), eye), Some(1.0));
        assert_eq!(far_life_step(&mut life, 0.5, far, None), Some(0.5));
    }

    #[test]
    fn a_reshaped_tree_lives_at_once() {
        let mut life = Life::new(1);
        let far = Some([0.0, 0.0, 900.0]);
        let eye = Some([0.0, 0.0, 0.0]);
        // first sight: no stamps yet, she lives
        assert_eq!(far_tree_step(&mut life, 0.1, 3, 1, far, eye), Some(0.1));
        assert_eq!(far_tree_step(&mut life, 0.1, 3, 1, far, eye), None);
        // switched: she lives this frame
        assert_eq!(far_tree_step(&mut life, 0.1, 3, 2, far, eye), Some(0.2));
    }
}
