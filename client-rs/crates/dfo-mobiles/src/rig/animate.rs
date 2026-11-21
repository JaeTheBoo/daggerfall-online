//! The rig's animation runtime, ported from src/characters/animate.js (and the vertex pack of src/characters/engineRig.js
//! createCharacterRig): joint heights measured once from the rest mesh, the gaits, the additive pose combinator, and
//! the per-frame move of every vertex by gait, pose, clip deltas and root motion.

use dfo_mw::jsmath::v8math;

use super::pieces::Face;

/// src/characters/animate.js rotX: (y, z) turned about the line y = pivot_y, z = 0.
pub fn rot_x(y: f64, z: f64, pivot_y: f64, ang: f64) -> (f64, f64) {
    let (c, sn) = (v8math::cos(ang), v8math::sin(ang));
    let dy = y - pivot_y;
    (pivot_y + c * dy - sn * z, sn * dy + c * z)
}

/// src/characters/animate.js rotZ: (x, y) turned about (px, py).
pub fn rot_z(x: f64, y: f64, px: f64, py: f64, ang: f64) -> (f64, f64) {
    let (c, s) = (v8math::cos(ang), v8math::sin(ang));
    let (dx, dy) = (x - px, y - py);
    (px + c * dx - s * dy, py + s * dx + c * dy)
}

/// src/characters/animate.js rotY: (x, z) turned about (px, pz).
pub fn rot_y(x: f64, z: f64, px: f64, pz: f64, ang: f64) -> (f64, f64) {
    let (c, s) = (v8math::cos(ang), v8math::sin(ang));
    let (dx, dz) = (x - px, z - pz);
    (px + c * dx + s * dz, pz - s * dx + c * dz)
}

/// A gait (src/characters/animate.js IDLE, WALK, RUN, POSE_L).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loco {
    pub stride_amp: f64,
    pub cadence: f64,
    pub counter_frac: f64,
    pub bob_amp: f64,
    pub knee_amp: f64,
    pub knee_base: f64,
    pub elbow_amp: f64,
    pub elbow_base: f64,
    pub lean: f64,
    pub head_pitch: f64,
}

/// src/characters/animate.js POSE_L: zero locomotion for the posed idle.
pub const POSE_L: Loco = Loco {
    stride_amp: 0.0,
    cadence: 0.0,
    counter_frac: 0.0,
    bob_amp: 0.0,
    knee_amp: 0.0,
    knee_base: 0.0,
    elbow_amp: 0.0,
    elbow_base: 0.0,
    lean: 0.0,
    head_pitch: 0.0,
};
pub const IDLE: Loco = Loco {
    stride_amp: 0.05,
    cadence: 1.7,
    counter_frac: 1.0,
    bob_amp: 0.006,
    knee_amp: 0.12,
    knee_base: 0.0,
    elbow_amp: 0.12,
    elbow_base: 0.0,
    lean: 0.0,
    head_pitch: 0.0,
};
pub const WALK: Loco = Loco {
    stride_amp: 0.44,
    cadence: 6.0,
    counter_frac: 1.1,
    bob_amp: 0.024,
    knee_amp: 0.9,
    knee_base: 0.0,
    elbow_amp: 0.35,
    elbow_base: 0.18,
    lean: 0.05,
    head_pitch: 0.0,
};
pub const RUN: Loco = Loco {
    stride_amp: 0.6,
    cadence: 9.6,
    counter_frac: 0.95,
    bob_amp: 0.075,
    knee_amp: 1.5,
    knee_base: 0.18,
    elbow_amp: 0.55,
    elbow_base: 1.42,
    lean: 0.42,
    head_pitch: -0.3,
};

/// A limb's pose channels (an arm reads all, a leg sw and bd).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limb {
    pub sw: f64,
    pub bd: f64,
    pub spread: f64,
    pub hand_roll: f64,
    pub hand_pitch: f64,
    pub hand_yaw: f64,
    pub roll: f64,
}

impl Limb {
    fn add(&mut self, ch: &str, v: f64) {
        match ch {
            "sw" => self.sw += v,
            "bd" => self.bd += v,
            "spread" => self.spread += v,
            "handRoll" => self.hand_roll += v,
            "handPitch" => self.hand_pitch += v,
            "handYaw" => self.hand_yaw += v,
            "roll" => self.roll += v,
            _ => {}
        }
    }
    fn plus(mut self, d: &Limb) -> Limb {
        self.sw += d.sw;
        self.bd += d.bd;
        self.spread += d.spread;
        self.hand_roll += d.hand_roll;
        self.hand_pitch += d.hand_pitch;
        self.hand_yaw += d.hand_yaw;
        self.roll += d.roll;
        self
    }
}

/// A pose (or a clip's deltas): body channels, the gait couplings, and the limbs it names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub lean: f64,
    pub twist: f64,
    pub head_pitch: f64,
    pub root_x: f64,
    pub root_y: f64,
    pub root_z: f64,
    pub gait_arm: f64,
    pub gait_elbow: f64,
    pub run_elbow: f64,
    pub arm_l: Option<Limb>,
    pub arm_r: Option<Limb>,
    pub leg_l: Option<Limb>,
    pub leg_r: Option<Limb>,
}

impl Pose {
    /// A sampled clip's (path, value) list as deltas (anims::sample_clip's answer).
    pub fn from_deltas(d: &[(&str, f64)]) -> Pose {
        let mut p = Pose::default();
        for &(path, v) in d {
            match path.split_once('.') {
                Some((limb, ch)) => {
                    let slot = match limb {
                        "armL" => &mut p.arm_l,
                        "armR" => &mut p.arm_r,
                        "legL" => &mut p.leg_l,
                        "legR" => &mut p.leg_r,
                        _ => continue,
                    };
                    slot.get_or_insert_with(Limb::default).add(ch, v);
                }
                None => match path {
                    "lean" => p.lean = v,
                    "twist" => p.twist = v,
                    "headPitch" => p.head_pitch = v,
                    "rootX" => p.root_x = v,
                    "rootY" => p.root_y = v,
                    "rootZ" => p.root_z = v,
                    _ => {}
                },
            }
        }
        p
    }
}

/// src/characters/animate.js combinePose: base plus clip deltas per channel; the gait couplings zeroed so a strike owns the arms.
/// No base is a neutral one with both arms at zero.
pub fn combine_pose(base: Option<&Pose>, d: &Pose) -> Pose {
    let neutral = Pose { arm_l: Some(Limb::default()), arm_r: Some(Limb::default()), ..Pose::default() };
    let b = base.unwrap_or(&neutral);
    let limb = |bl: Option<Limb>, dl: Option<Limb>| match (bl, dl) {
        (None, None) => None,
        (bl, dl) => Some(dl.map_or(bl.unwrap_or_default(), |d| bl.unwrap_or_default().plus(&d))),
    };
    Pose {
        gait_arm: 0.0,
        gait_elbow: 0.0,
        run_elbow: 0.0,
        lean: b.lean + d.lean,
        twist: b.twist + d.twist,
        head_pitch: b.head_pitch + d.head_pitch,
        root_x: b.root_x + d.root_x,
        root_y: b.root_y + d.root_y,
        root_z: b.root_z + d.root_z,
        arm_l: limb(b.arm_l, d.arm_l),
        arm_r: limb(b.arm_r, d.arm_r),
        leg_l: limb(b.leg_l, d.leg_l),
        leg_r: limb(b.leg_r, d.leg_r),
    }
}

/// The joints createAnimContext measures from the rest mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimContext {
    pub hip_y: f64,
    pub shoulder_y: f64,
    pub ankle_y: f64,
    pub knee_y: f64,
    pub elbow_y: f64,
    pub wrist_y: f64,
    pub arm_x: f64,
    pub neck_y: f64,
    /// The mean x of group 2 (armL) and group 3 (armR).
    pub arm_root_x: [f64; 2],
}

/// src/characters/engineRig.js createCharacterRig's pack: every face fanned into triangles, three vertices each, with its group.
pub fn pack_vertices(faces: &[Face]) -> (Vec<f32>, Vec<u8>) {
    let (mut base, mut vgrp) = (Vec::new(), Vec::new());
    for f in faces {
        for i in 1..3 {
            for k in [0, i, i + 1] {
                base.extend([f.p[k * 3] as f32, f.p[k * 3 + 1] as f32, f.p[k * 3 + 2] as f32]);
                vgrp.push(f.g as u8);
            }
        }
    }
    (base, vgrp)
}

/// src/characters/animate.js createAnimContext.
pub fn create_anim_context(base: &[f32], vgrp: &[u8], arm_x: f64, wrist_y: f64, neck_y: f64) -> AnimContext {
    let range = |g: u8| {
        let (mut mn, mut mx) = (f64::INFINITY, f64::NEG_INFINITY);
        for (i, _) in vgrp.iter().enumerate().filter(|(_, &v)| v == g) {
            let y = base[i * 3 + 1] as f64;
            mn = mn.min(y);
            mx = mx.max(y);
        }
        (mn, mx)
    };
    let mean_x = |g: u8| {
        let (mut sx, mut n) = (0.0, 0usize);
        for (i, _) in vgrp.iter().enumerate().filter(|(_, &v)| v == g) {
            sx += base[i * 3] as f64;
            n += 1;
        }
        if n > 0 {
            sx / n as f64
        } else {
            0.0
        }
    };
    let (ank_l, hip_y) = range(4);
    let (wrist_l, shoulder_y) = range(2);
    AnimContext {
        hip_y,
        shoulder_y,
        ankle_y: ank_l,
        knee_y: hip_y - 0.52 * (hip_y - ank_l),
        elbow_y: shoulder_y - 0.5 * (shoulder_y - wrist_l),
        wrist_y,
        arm_x,
        neck_y,
        arm_root_x: [mean_x(2), mean_x(3)],
    }
}

/// One frame of src/characters/animate.js animateTarget: `pos` written from `base` by gait `l` at phase `wt`, `bob`, `pose`
/// (clip deltas already combined) and whether the body moves. `held` turns the whole hand chain as a gripped object.
#[allow(clippy::too_many_arguments)]
pub fn animate_target(
    ctx: &AnimContext,
    pos: &mut [f32],
    base: &[f32],
    vgrp: &[u8],
    held: bool,
    wt: f64,
    l: &Loco,
    bob: f64,
    pose: Option<&Pose>,
    moving: bool,
) {
    let lean_pivot = ctx.hip_y + 0.1;
    let lean = l.lean + pose.map_or(0.0, |p| p.lean);
    let twist = pose.map_or(0.0, |p| p.twist);
    let head_pitch = l.head_pitch + pose.map_or(0.0, |p| p.head_pitch);
    let (rx, ry, rz) = pose.map_or((0.0, 0.0, 0.0), |p| (p.root_x, p.root_y, p.root_z));
    let mut limb = |g: u8, phase: f64, is_leg: bool, pp: Option<Limb>| {
        let gait_swing = -l.stride_amp * (if is_leg { 1.0 } else { l.counter_frac }) * v8math::sin(wt + phase);
        let gait_bend = if is_leg {
            l.knee_base + l.knee_amp * v8math::sin(wt + phase + 1.2).max(0.0)
        } else {
            l.elbow_base + l.elbow_amp * (0.5 + 0.5 * v8math::sin(wt + phase - 0.6))
        };
        let (swing, bend) = match (pp, is_leg) {
            (Some(pp), false) => {
                let pz = pose.unwrap();
                (
                    pp.sw + if moving { pz.gait_arm * gait_swing } else { 0.0 },
                    pp.bd
                        + if moving {
                            pz.run_elbow + pz.gait_elbow * (gait_bend - l.elbow_base - 0.5 * l.elbow_amp)
                        } else {
                            0.0
                        },
                )
            }
            (Some(pp), true) if !moving => (pp.sw, pp.bd),
            _ if moving => (gait_swing, gait_bend),
            _ => (0.0, 0.0),
        };
        let (joint_y, root_y, bend_sign) =
            if is_leg { (ctx.knee_y, ctx.hip_y, 1.0) } else { (ctx.elbow_y, ctx.shoulder_y, -1.0) };
        let mirror = if g == 2 { -1.0 } else { 1.0 };
        let arm = pp.filter(|_| !is_leg).unwrap_or_default();
        let (roll_a, pitch_a, yaw_a, spr_a, roll_h) =
            (mirror * arm.hand_roll, arm.hand_pitch, mirror * arm.hand_yaw, mirror * arm.spread, mirror * arm.roll);
        let wpx = if g == 2 { -ctx.arm_x } else { ctx.arm_x };
        let root_x = ctx.arm_root_x[(g as usize).saturating_sub(2).min(1)];
        for (i, _) in vgrp.iter().enumerate().filter(|(_, &v)| v == g) {
            let (mut x, mut y, mut z) = (base[i * 3] as f64, base[i * 3 + 1] as f64, base[i * 3 + 2] as f64);
            let by = y;
            if !is_leg && (held || by < ctx.wrist_y) {
                if roll_a != 0.0 {
                    (x, z) = rot_y(x, z, wpx, 0.0, roll_a);
                }
                if pitch_a != 0.0 {
                    (y, z) = rot_x(y, z, ctx.wrist_y, pitch_a);
                }
                if yaw_a != 0.0 {
                    (x, y) = rot_z(x, y, wpx, ctx.wrist_y, yaw_a);
                }
            }
            if held || by < joint_y {
                (y, z) = rot_x(y, z, joint_y, bend_sign * bend);
            }
            if roll_h != 0.0 && (held || by < joint_y) {
                (x, z) = rot_y(x, z, wpx, 0.0, roll_h);
            }
            (y, z) = rot_x(y, z, root_y, swing);
            if !is_leg && spr_a != 0.0 {
                (x, y) = rot_z(x, y, root_x, ctx.shoulder_y, spr_a);
            }
            if !is_leg && twist != 0.0 {
                (x, z) = rot_y(x, z, 0.0, 0.0, twist);
            }
            if !is_leg {
                (y, z) = rot_x(y, z, lean_pivot, lean);
            }
            pos[i * 3] = (x + rx) as f32;
            pos[i * 3 + 1] = (y + bob + ry) as f32;
            pos[i * 3 + 2] = (z + rz) as f32;
        }
    };
    let pick = |f: fn(&Pose) -> Option<Limb>| pose.and_then(f);
    limb(4, 0.0, true, pick(|p| p.leg_l));
    limb(5, std::f64::consts::PI, true, pick(|p| p.leg_r));
    limb(2, std::f64::consts::PI, false, pick(|p| p.arm_l));
    limb(3, 0.0, false, pick(|p| p.arm_r));
    for (i, &g) in vgrp.iter().enumerate() {
        if g > 1 {
            continue;
        }
        let (mut x, mut y, mut z) = (base[i * 3] as f64, base[i * 3 + 1] as f64, base[i * 3 + 2] as f64);
        if g == 1 && head_pitch != 0.0 {
            (y, z) = rot_x(y, z, ctx.neck_y, head_pitch);
        }
        if twist != 0.0 {
            (x, z) = rot_y(x, z, 0.0, 0.0, twist);
        }
        (y, z) = rot_x(y, z, lean_pivot, lean);
        pos[i * 3] = (x + rx) as f32;
        pos[i * 3 + 1] = (y + bob + ry) as f32;
        pos[i * 3 + 2] = (z + rz) as f32;
    }
}
