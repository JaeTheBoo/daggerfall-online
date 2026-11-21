//! `src/net/peer/peerBodies.js`, the pure law of a peer's Morrowind body: its constants, a blow paced by its own gaps,
//! the skin's cadence by distance through the lens, the turning eye's margin, the view's sides and the camera the rig
//! reads. The body lanes themselves (`PeerBodies`, the build gate, the look's build options) drive the renderer and
//! the rig and are not ported.

use serde_json::{json, Value};

use super::climb::{peer_climbing, peer_moving};
use super::gather::peer_kneeling;
use super::util::{get, int_of, jnum};
use crate::js::jsmath::{hypot3, max, min, sq, tan};

/// src/net/peer/peerBodies.js `BODIES_MAX`: the most peers in a Morrowind body at once.
pub const BODIES_MAX: usize = 8;
/// src/net/peer/peerBodies.js `BODY_GATE_STALL_MS`: a build holding the gate this long lets the next one go.
pub const BODY_GATE_STALL_MS: f64 = 20000.0;
/// src/net/peer/peerBodies.js `BODY_RETRY_MS`: a body that failed to build is not tried again before this.
pub const BODY_RETRY_MS: f64 = 30000.0;
/// src/net/peer/peerBodies.js `BODY_LINGER_MS`: a peer gone keeps its body this long.
pub const BODY_LINGER_MS: f64 = 15000.0;
/// src/net/peer/peerBodies.js `BODY_RANGE`: past this distance the rig sleeps and the doll stands.
pub const BODY_RANGE: f64 = 120.0;
/// src/net/peer/peerBodies.js `SWAP_MARGIN`: a body farther than this factor beyond a bodiless nearer peer gives up its slot.
pub const SWAP_MARGIN: f64 = 1.25;
/// src/net/peer/peerBodies.js `BODY_REBUILD_MS`: a look change within this of the build keeps the body.
pub const BODY_REBUILD_MS: f64 = 10000.0;
/// src/net/peer/peerBodies.js `PENDING_FRAMES`: a refused strike is asked again this many frames.
pub const PENDING_FRAMES: i32 = 60;
/// src/net/peer/peerBodies.js `PEER_BLOW_MIN_S`: the shortest blow a burst is paced at.
pub const PEER_BLOW_MIN_S: f64 = 0.3;
/// src/net/peer/peerBodies.js `PEER_BLOW_MAX_S`: a gap past this ends the burst.
pub const PEER_BLOW_MAX_S: f64 = 2.2;
/// src/net/peer/peerBodies.js `YAW_EASE`: the drawn yaw eases toward the pose's at this rate a second.
pub const YAW_EASE: f64 = 12.0;
/// src/net/peer/peerBodies.js `POSE_CADENCE`: `[within, every]`: frames between skins by distance, the first row that holds.
pub const POSE_CADENCE: [(f64, i32); 3] = [(10.0, 1), (25.0, 2), (f64::INFINITY, 3)];
/// src/net/peer/peerBodies.js `SKIN_BUDGET`: the most bodies skinned in one frame.
pub const SKIN_BUDGET: usize = 4;
/// src/net/peer/peerBodies.js `SWAP_DWELL_MS`: a bodiless stranger waits this long before taking a stranger's body.
pub const SWAP_DWELL_MS: f64 = 2500.0;
/// src/net/peer/peerBodies.js `SWAP_EVERY_MS`: a body is handed over no oftener than this.
pub const SWAP_EVERY_MS: f64 = 4000.0;
/// src/net/peer/peerBodies.js `SPARE_MS`: a body given up keeps its rig this long.
pub const SPARE_MS: f64 = 60000.0;
/// src/net/peer/peerBodies.js `SPARE_MAX`: at most this many spares.
pub const SPARE_MAX: usize = 4;
/// src/net/peer/peerBodies.js `BODY_SPHERE_SHARE`: a body's view sphere, this share of its height round its middle.
pub const BODY_SPHERE_SHARE: f64 = 0.75;
/// src/net/peer/peerBodies.js `CULL_MARGIN_M`: the margin the skin's view test adds.
pub const CULL_MARGIN_M: f64 = 2.0;
/// src/net/peer/peerBodies.js `TURN_LEAD_FRAMES`: frames of last frame's turn the margin leads by.
pub const TURN_LEAD_FRAMES: f64 = 3.0;
/// src/net/peer/peerBodies.js `TURN_LEAD_MAX`: the most angle it leads by.
pub const TURN_LEAD_MAX: f64 = 1.2;
/// src/net/peer/peerBodies.js `EFFECTS_BANK_MAX_S`: the most unposed time a body's particles step at once.
pub const EFFECTS_BANK_MAX_S: f64 = 0.1;
/// src/characters/weaponStates.js HIT_FRAME_MELEE / MELEE_NUM_FRAMES.StrikeDown: where in a blow its hit lands.
const HIT_FRAME_MELEE: f64 = 2.0;
const STRIKE_DOWN_FRAMES: f64 = 5.0;

/// src/net/peer/peerBodies.js `peerBlowPace`: the burst's pace after a gap of `gap_s` (None: no burst yet, or the gap ends it).
pub fn peer_blow_pace(pace: Option<f64>, gap_s: f64) -> Option<f64> {
    if !(0.0..=PEER_BLOW_MAX_S).contains(&gap_s) {
        return None;
    }
    let g = max(PEER_BLOW_MIN_S, gap_s);
    Some(pace.map_or(g, |p| min(p, g)))
}

/// src/net/peer/peerBodies.js `peerBlow`: a blow's schedule at `pace` - `(seconds, hitAt)`.
pub fn peer_blow(pace: Option<f64>) -> Option<(f64, f64)> {
    pace.map(|p| (p, (p * HIT_FRAME_MELEE) / STRIKE_DOWN_FRAMES))
}

/// src/net/peer/peerBodies.js `turnLeadMargin`: the margin a body `dist` metres off takes when the view turned `turn` radians.
pub fn turn_lead_margin(dist: f64, turn: f64) -> f64 {
    CULL_MARGIN_M + if turn > 0.0 { max(0.0, dist) * tan(min(TURN_LEAD_MAX, turn * TURN_LEAD_FRAMES)) } else { 0.0 }
}

/// src/net/peer/peerBodies.js `poseCadenceFor`: frames between skins for a body at squared distance `d2`.
pub fn pose_cadence_for(d2: f64) -> i32 {
    POSE_CADENCE.iter().find(|(within, _)| d2 <= within * within).map_or(POSE_CADENCE[2].1, |r| r.1)
}

/// src/net/peer/peerBodies.js `lensOf`: the magnification `proj` draws at - its fy (`proj[5]`) over the fy of the frame's own
/// field of view `fov` (radians, src/ui/viewSettings.js fieldOfView) - never under 1.
pub fn lens_of(proj5: Option<f64>, fov: f64) -> f64 {
    let m = proj5.unwrap_or(f64::NAN) * tan(fov / 2.0);
    if m > 1.0 + 1e-6 {
        m
    } else {
        1.0
    }
}

/// src/net/peer/peerBodies.js `cadenceD2`: the squared ground distance from `eye` to `at`, over the lens squared.
pub fn cadence_d2(at: [f64; 3], eye: [f64; 3], lens: f64) -> f64 {
    (sq(at[0] - eye[0]) + sq(at[2] - eye[2])) / (lens * lens)
}

/// src/net/peer/peerBodies.js `peerIsWolf`: the pose's `wb` is 1 (a werewolf).
pub fn peer_is_wolf(shown: Option<&Value>) -> bool {
    int_of(shown, "wb") == 1
}

/// src/net/peer/peerBodies.js `peerCamera`: the camera the rig reads for a peer, as the JS's record (`travel` passed through).
/// `yaw` is the body's eased yaw; `shown.mv === 2` is the run.
pub fn peer_camera(shown: Option<&Value>, feet: [f64; 3], speed: f64, yaw: &Value, travel: &Value) -> Value {
    let moving = peer_moving(shown);
    let running = get(shown, "mv").and_then(Value::as_f64) == Some(2.0);
    json!({
        "pos": [jnum(feet[0]), jnum(feet[1]), jnum(feet[2])],
        "yaw": yaw,
        "pitch": 0,
        "sneaking": peer_kneeling(shown),
        "bob": [0, 0],
        "move": {
            "forward": if moving { 1 } else { 0 },
            "strafe": 0,
            "running": running,
            "speed": if moving { jnum(speed) } else { json!(0) },
            "grounded": !peer_climbing(shown),
            "jumping": false,
            "swimming": false,
            "levitating": false,
            "travel": travel,
        },
    })
}

/// The sides `viewPlanes` makes: the row of proj x view and its sign (left, right, bottom, top, near).
const SIDES: [(usize, f64); 5] = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0)];

/// src/net/peer/peerBodies.js `viewPlanes`: the view's left, right, bottom, top and near planes off `proj` x `view` (column-major),
/// each normalised [a, b, c, d] with the inside positive; None for a pair that is not sixteen numbers each.
pub fn view_planes(proj: &[f64], view: &[f64]) -> Option<[f64; 20]> {
    if proj.len() != 16 || view.len() != 16 {
        return None;
    }
    let mut rows = [0.0; 16];
    for r in 0..4 {
        for c in 0..4 {
            rows[r * 4 + c] = proj[r] * view[c * 4]
                + proj[4 + r] * view[c * 4 + 1]
                + proj[8 + r] * view[c * 4 + 2]
                + proj[12 + r] * view[c * 4 + 3];
        }
    }
    let mut out = [0.0; 20];
    for (i, &(row, sign)) in SIDES.iter().enumerate() {
        let a = rows[12] + sign * rows[row * 4];
        let b = rows[13] + sign * rows[row * 4 + 1];
        let c = rows[14] + sign * rows[row * 4 + 2];
        let d = rows[15] + sign * rows[row * 4 + 3];
        let h = hypot3(a, b, c);
        let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        out[i * 4] = a / l;
        out[i * 4 + 1] = b / l;
        out[i * 4 + 2] = c / l;
        out[i * 4 + 3] = d / l;
    }
    Some(out)
}

/// src/net/peer/peerBodies.js `sphereInView`: does the sphere (x, y, z, r) reach inside the view's planes.
pub fn sphere_in_view(planes: &[f64; 20], x: f64, y: f64, z: f64, r: f64) -> bool {
    // `v < -r` is false for a NaN, which the JS lets through as inside
    planes.chunks(4).all(|p| (p[0] * x + p[1] * y + p[2] * z + p[3]).partial_cmp(&-r) != Some(std::cmp::Ordering::Less))
}
