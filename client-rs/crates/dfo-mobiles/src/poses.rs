//! Static poses for the neutral rig (src/characters/poses.js): each limb's swing, bend, spread, humeral roll and
//! hand turns, the torso's lean and how much of the gait's arm motion rides on top. Angles in radians.

/// An arm's joints. `roll` is the humeral rotation; zero where the JS row leaves it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmPose {
    pub sw: f64,
    pub bd: f64,
    pub spread: f64,
    pub roll: f64,
    pub hand_roll: f64,
    pub hand_pitch: f64,
    pub hand_yaw: f64,
}
/// A leg's swing and bend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegPose {
    pub sw: f64,
    pub bd: f64,
}
/// One whole pose. `twist` is zero where the JS row leaves it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub name: &'static str,
    pub lean: f64,
    pub twist: f64,
    pub gait_arm: f64,
    pub gait_elbow: f64,
    pub run_elbow: f64,
    pub arm_l: ArmPose,
    pub arm_r: ArmPose,
    pub leg_l: LegPose,
    pub leg_r: LegPose,
}

const fn arm(sw: f64, bd: f64, spread: f64, roll: f64, hand_pitch: f64, hand_yaw: f64) -> ArmPose {
    ArmPose { sw, bd, spread, roll, hand_roll: 0.0, hand_pitch, hand_yaw }
}
const fn leg(sw: f64, bd: f64) -> LegPose {
    LegPose { sw, bd }
}

/// src/characters/poses.js POSES, in its order.
pub const POSES: [Pose; 4] = [
    // one-handed melee ready, left-handed: the low ready
    Pose {
        name: "melee1H",
        lean: 0.03,
        twist: 0.0,
        gait_arm: 0.55,
        gait_elbow: 0.35,
        run_elbow: 0.55,
        arm_l: arm(-0.04, 0.08, 0.06, 0.0, 0.0, 0.0),
        arm_r: arm(-0.05, 0.12, 0.04, 0.0, 0.0, 0.0),
        leg_l: leg(0.08, 0.08),
        leg_r: leg(-0.14, 0.1),
    },
    // two-handed melee ready: both hands on the hilt, locked through the gait
    Pose {
        name: "melee2H",
        lean: 0.06,
        twist: 0.0,
        gait_arm: 0.0,
        gait_elbow: 0.0,
        run_elbow: 0.0,
        arm_l: arm(-0.23, 0.6, -0.25, 0.0, 0.0, 0.0),
        arm_r: arm(-0.1, 0.33, -0.42, 0.0, 0.0, 0.0),
        leg_l: leg(0.12, 0.18),
        leg_r: leg(-0.18, 0.14),
    },
    // ranged aim: bow arm out, draw fist on the nock, bladed stance
    Pose {
        name: "rangedAim",
        lean: 0.05,
        twist: 0.65,
        gait_arm: 0.0,
        gait_elbow: 0.0,
        run_elbow: 0.0,
        arm_l: arm(-1.5, 0.0, -0.285, 0.0, 0.0, 0.0),
        arm_r: arm(-0.69, 1.035, -0.875, -1.315, 0.0, 0.0),
        leg_l: leg(0.1, 0.1),
        leg_r: leg(-0.16, 0.1),
    },
    // first-person one-handed ready: the weapon raised into the eye's frame, the gait's pump off
    Pose {
        name: "fpMelee1H",
        lean: 0.02,
        twist: 0.0,
        gait_arm: 0.0,
        gait_elbow: 0.0,
        run_elbow: 0.0,
        arm_l: arm(-1.56, 0.14, 0.11, 0.0, 0.91, -0.11),
        arm_r: arm(-0.15, 0.35, -0.1, 0.0, 0.0, 0.0),
        leg_l: leg(0.08, 0.08),
        leg_r: leg(-0.12, 0.08),
    },
];

/// A pose by its JS name.
pub fn pose(name: &str) -> Option<&'static Pose> {
    POSES.iter().find(|p| p.name == name)
}
