//! Port of src/world/horseView.js: a 3D horse is posed where it is seen, on the peer bodies' distance cadence
//! ([`super::bodies::pose_cadence_for`]), and not at all out of the camera's view.

use super::bodies::{cadence_d2, pose_cadence_for};

/// The camera a horse is judged by: its eye and its lens (`lensOf`, 1 when none).
#[derive(Clone, Copy, Debug)]
pub struct HorseCam {
    pub eye: Option<[f64; 3]>,
    pub lens: f64,
}

/// `horsePoseDue`: is a horse's pose due this frame - its cadence at how far it looks from `cam`, staggered by its
/// `phase`? With no eye at all (no camera eye, no frame eye) it is always due.
pub fn horse_pose_due(frame: i64, phase: i64, at: [f64; 3], cam: Option<&HorseCam>, eye: Option<[f64; 3]>) -> bool {
    let Some(from) = cam.and_then(|c| c.eye).or(eye) else { return true };
    let lens = cam.map_or(1.0, |c| c.lens);
    (frame + phase) % i64::from(pose_cadence_for(cadence_d2(at, from, lens))) == 0
}

/// `poseWhereSeen`: `seen` says whether the horse is in the camera's view (the rig's `seen`), `pose` poses it (the
/// rig's `pose`). Out of the view nothing is posed; in it, on its cadence, or at once when it was out last frame
/// (`was_out`). Answers whether it is out of the view (the draw's `fresh`, and the next frame's `was_out`). With no
/// camera every horse is held seen.
#[allow(clippy::too_many_arguments)]
pub fn pose_where_seen(
    seen: impl FnOnce() -> bool,
    pose: impl FnOnce(),
    at: [f64; 3],
    cam: Option<&HorseCam>,
    eye: Option<[f64; 3]>,
    frame: i64,
    phase: i64,
    was_out: bool,
) -> bool {
    let out = cam.is_some() && !seen();
    if !out && (was_out || horse_pose_due(frame, phase, at, cam, eye)) {
        pose();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_follows_the_cadence() {
        assert!(horse_pose_due(3, 0, [0.0; 3], None, None));
        let cam = HorseCam { eye: Some([0.0; 3]), lens: 1.0 };
        let near = pose_cadence_for(0.0) as i64;
        assert!(horse_pose_due(near, 0, [0.0; 3], Some(&cam), None));
        let far = [1.0e6, 0.0, 0.0];
        let every = pose_cadence_for(cadence_d2(far, [0.0; 3], 1.0)) as i64;
        assert!(every > 1);
        assert!(!horse_pose_due(1, 0, far, Some(&cam), None));
        assert!(horse_pose_due(every - 1, 1, far, Some(&cam), None));
    }

    #[test]
    fn out_of_view_is_never_posed() {
        let cam = HorseCam { eye: Some([0.0; 3]), lens: 1.0 };
        let mut posed = false;
        assert!(pose_where_seen(|| false, || posed = true, [0.0; 3], Some(&cam), None, 0, 0, false));
        assert!(!posed);
        let far = [1.0e6, 0.0, 0.0];
        assert!(!pose_where_seen(|| true, || posed = true, far, Some(&cam), None, 1, 0, true));
        assert!(posed);
    }
}
