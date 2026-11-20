//! The guns' feel (`src/combat/gun/gunFeel.js`): the owner's tuned numbers, the reload, the muzzle light, the recoil
//! spring, the screen shake and the Morrowind arm's kick and reload dip; and the rifle hold's ease
//! (`src/combat/gun/rifleStance.js` rifleStanceStep).

use dfo_motor::jsmath;
use std::f64::consts::PI;

/// One gun's tuned feel: the fields `GUN_FEEL` and `PISTOLET_FEEL` share (the Pistolet's own extras: `scale`,
/// `offset`, `alpha_cut`; the Weapon Widget panel and the sound picks stay with the render and audio threads).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunFeel {
    /// The box as a share of the 320-wide surface (Thunderlock); 0 for the Pistolet, which is native-sized.
    pub width_pct: f64,
    /// The Pistolet's native scale; 0 for the Thunderlock.
    pub scale: f64,
    /// The classic rect's offsetHeight (negative sits lower).
    pub raise: f64,
    /// The alignment offset (the Pistolet's).
    pub offset: f64,
    /// Frames a second of a shot.
    pub fps: f64,
    /// The reload, ms.
    pub reload_ms: f64,
    /// The frame the hit lands on.
    pub hit_frame: f64,
    /// The recoil spring's kick, px.
    pub kick: f64,
    /// The recoil's push back per kick.
    pub back: f64,
    /// The spring's stiffness.
    pub stiff: f64,
    /// The spring's damping.
    pub damp: f64,
    /// The screen shake's peak, px.
    pub shake: f64,
    /// The shake's turn, degrees.
    pub shake_rot: f64,
    /// The shake's frequency.
    pub shake_freq: f64,
    /// The shake's decay a second.
    pub shake_decay: f64,
    /// The room's shake, in the camera shaker's units.
    pub room_shake: f64,
    /// The sound's volume.
    pub sfx_volume: f64,
    /// The sound's pitch jitter.
    pub sfx_vary: f64,
    /// How far the weapon drops while the reload runs.
    pub hidden_target: [f64; 2],
    /// How far it drops when put away.
    pub sheath_target: [f64; 2],
    /// The flash's light.
    pub flash_light: f64,
    /// The flash's gain.
    pub flash_gain: f64,
    /// How far the flash lights the room.
    pub flash_range: f64,
    /// The strip's 1-bit alpha cut (the Pistolet's); 0 for none.
    pub alpha_cut: f64,
}

/// `GUN_FEEL`: the Dwarven Thunderlock's.
pub const GUN_FEEL: GunFeel = GunFeel {
    width_pct: 0.49,
    scale: 0.0,
    raise: -8.0,
    offset: 0.0,
    fps: 14.0,
    reload_ms: 1700.0,
    hit_frame: 1.0,
    kick: 5.0,
    back: 0.0,
    stiff: 400.0,
    damp: 36.0,
    shake: 30.0,
    shake_rot: 4.0,
    shake_freq: 60.0,
    shake_decay: 5.0,
    room_shake: 3.0,
    sfx_volume: 1.0,
    sfx_vary: 0.19,
    hidden_target: [0.0, 0.55],
    sheath_target: [0.0, 1.0],
    flash_light: 0.6,
    flash_gain: 1.9,
    flash_range: 20.0,
    alpha_cut: 0.0,
};

/// `PISTOLET_FEEL`: the Dwarven Pistolet's.
pub const PISTOLET_FEEL: GunFeel = GunFeel {
    width_pct: 0.0,
    scale: 1.05,
    raise: -60.0,
    offset: 0.0,
    fps: 12.0,
    reload_ms: 1400.0,
    hit_frame: 1.0,
    kick: 3.0,
    back: 0.0,
    stiff: 400.0,
    damp: 36.0,
    shake: 20.0,
    shake_rot: 2.5,
    shake_freq: 60.0,
    shake_decay: 5.0,
    room_shake: 2.0,
    sfx_volume: 1.0,
    sfx_vary: 0.19,
    hidden_target: [0.0, 0.7],
    sheath_target: [0.0, 1.0],
    flash_light: 0.6,
    flash_gain: 1.9,
    flash_range: 14.0,
    alpha_cut: 128.0,
};

/// `RELOAD_CLOSE_LEAD`: the reload's second clack lands this long before the gun is ready, seconds.
pub const RELOAD_CLOSE_LEAD: f64 = 0.42;
/// `PISTOLET_TICK_SECONDS`.
pub const PISTOLET_TICK_SECONDS: f64 = 1.0 / PISTOLET_FEEL.fps;
/// `PISTOLET_COOLDOWN_SECONDS`.
pub const PISTOLET_COOLDOWN_SECONDS: f64 = PISTOLET_FEEL.reload_ms / 1000.0;
/// `GUN_TICK_SECONDS`.
pub const GUN_TICK_SECONDS: f64 = 1.0 / GUN_FEEL.fps;
/// `GUN_COOLDOWN_SECONDS`.
pub const GUN_COOLDOWN_SECONDS: f64 = GUN_FEEL.reload_ms / 1000.0;

/// `MUZZLE_CURVE`: the Pistolet's flash light by frame.
pub const MUZZLE_CURVE: [f64; 6] = [0.0, 1.0, 0.82, 0.3, 0.12, 0.04];
/// `THUNDERLOCK_MUZZLE_CURVE`: the Thunderlock's.
pub const THUNDERLOCK_MUZZLE_CURVE: [f64; 7] = [0.0, 1.0, 0.3, 0.12, 0.04, 0.0, 0.0];

/// `muzzleGlow`: the curve at `frame` while firing, 0 otherwise or past its end.
pub fn muzzle_glow(firing: bool, frame: f64, curve: &[f64]) -> f64 {
    if !firing || frame.is_nan() || frame < 0.0 || frame.fract() != 0.0 {
        return 0.0;
    }
    curve.get(frame as usize).copied().unwrap_or(0.0)
}

/// `gunPitch`: the sound's playback rate for one roll in [0, 1).
pub fn gun_pitch(roll: f64, feel: &GunFeel) -> f64 {
    1.0 + (roll * 2.0 - 1.0) * feel.sfx_vary
}

/// `thunderlockReloadSeconds`: the Thunderlock's reload at an effective Speed (a non-number reads 50), at least 1 s.
pub fn thunderlock_reload_seconds(speed: f64) -> f64 {
    let s = if speed.is_finite() { speed } else { 50.0 };
    jsmath::max(1.0, (GUN_FEEL.reload_ms / 1000.0) * (1.0 - 0.004 * (s - 50.0)))
}

/// `createRecoil`: a displacement spring, punched and stepped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recoil {
    /// Sideways displacement.
    pub x: f64,
    /// Upward displacement.
    pub y: f64,
    /// Sideways velocity.
    pub vx: f64,
    /// Upward velocity.
    pub vy: f64,
    /// A punch's default amount.
    pub kick: f64,
    /// Stiffness.
    pub stiff: f64,
    /// Damping.
    pub damp: f64,
    /// Push back per kick.
    pub back: f64,
}

impl Recoil {
    /// A spring at rest with the feel's numbers.
    pub fn new(feel: &GunFeel) -> Self {
        Recoil::with(feel.kick, feel.stiff, feel.damp, feel.back)
    }
    /// A spring at rest with these numbers.
    pub fn with(kick: f64, stiff: f64, damp: f64, back: f64) -> Self {
        Recoil { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, kick, stiff, damp, back }
    }
    /// `punch`: the barrel is up by `amount` at once.
    pub fn punch(&mut self, amount: f64) {
        self.y += amount;
        self.x -= amount * self.back;
    }
    /// `step`: sub-stepped at 4 ms; answers the screen offset (x, +y down).
    pub fn step(&mut self, dt: f64) -> [f64; 2] {
        let n = jsmath::max(1.0, (dt / 0.004).ceil());
        let h = dt / n;
        let mut i = 0.0;
        while i < n {
            self.vx += (-self.stiff * self.x - self.damp * self.vx) * h;
            self.vy += (-self.stiff * self.y - self.damp * self.vy) * h;
            self.x += self.vx * h;
            self.y += self.vy * h;
            i += 1.0;
        }
        [self.x, -self.y]
    }
}

/// `shakeNoise`: three sines, continuous and frame-rate independent.
pub fn shake_noise(p: f64, seed: f64) -> f64 {
    jsmath::sin(p * seed * 1.7) * 0.6
        + jsmath::sin(p * seed * 3.1 + 1.3) * 0.3
        + jsmath::sin(p * seed * 7.3 + 2.7) * 0.1
}

/// `createScreenShake`: trauma squared, decaying.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenShake {
    /// Trauma, 0..1.
    pub trauma: f64,
    /// The shake's clock.
    pub t: f64,
    /// The peak.
    pub amount: f64,
    /// Trauma lost a second.
    pub decay: f64,
    /// The noise's frequency.
    pub freq: f64,
    /// The turn's peak, degrees.
    pub rot: f64,
}

/// One frame of the shake: offsets and a turn in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shake {
    /// Sideways.
    pub x: f64,
    /// Up and down.
    pub y: f64,
    /// The turn, radians.
    pub rot: f64,
}

impl ScreenShake {
    /// A still shake with the feel's numbers.
    pub fn new(feel: &GunFeel) -> Self {
        ScreenShake::with(feel.shake, feel.shake_decay, feel.shake_freq, feel.shake_rot)
    }
    /// A still shake with these numbers.
    pub fn with(amount: f64, decay: f64, freq: f64, rot: f64) -> Self {
        ScreenShake { trauma: 0.0, t: 0.0, amount, decay, freq, rot }
    }
    /// `punch`: trauma added, at most 1.
    pub fn punch(&mut self, a: f64) {
        self.trauma = jsmath::min(1.0, self.trauma + a);
    }
    /// `step`.
    pub fn step(&mut self, dt: f64) -> Shake {
        self.t += dt;
        self.trauma = jsmath::max(0.0, self.trauma - self.decay * dt);
        let k = self.trauma * self.trauma;
        if k == 0.0 {
            return Shake { x: 0.0, y: 0.0, rot: 0.0 };
        }
        let p = self.t * self.freq;
        Shake {
            x: self.amount * k * shake_noise(p, 1.0),
            y: self.amount * k * shake_noise(p, 1.7),
            rot: (self.rot * k * shake_noise(p, 2.3) * PI) / 180.0,
        }
    }
}

/// `ARM_GUN_FEEL`: the Morrowind arm's kick and reload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmGunFeel {
    /// Degrees of muzzle climb a pixel of kick.
    pub kick_deg_per_px: f64,
    /// Metres into the shoulder a pixel of kick.
    pub kick_back_per_px: f64,
    /// The reload's tip down, degrees.
    pub reload_pitch_deg: f64,
    /// The reload's drop, metres.
    pub reload_drop_m: f64,
    /// The share of the reload the gun goes down over.
    pub reload_in: f64,
    /// The share it comes back up over.
    pub reload_out: f64,
    /// The shoulder the pose turns about (right, up, toward the eye), metres.
    pub pivot: [f64; 3],
}

/// `ARM_GUN_FEEL`.
pub const ARM_GUN_FEEL: ArmGunFeel = ArmGunFeel {
    kick_deg_per_px: 0.6,
    kick_back_per_px: 0.005,
    reload_pitch_deg: 20.0,
    reload_drop_m: 0.12,
    reload_in: 0.2,
    reload_out: 0.25,
    pivot: [0.0, -0.22, -0.32],
};

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = jsmath::max(0.0, jsmath::min(1.0, (x - a) / (b - a)));
    t * t * (3.0 - 2.0 * t)
}

/// `reloadDip`: the pump's depth 0..1 at a share of the reload (None outside one).
pub fn reload_dip(share: Option<f64>, f: &ArmGunFeel) -> f64 {
    match share {
        Some(s) if s > 0.0 && s < 1.0 => smooth(0.0, f.reload_in, s) * (1.0 - smooth(1.0 - f.reload_out, 1.0, s)),
        _ => 0.0,
    }
}

/// `ARM_KICK_REST_PX`: under this the arm's kick is at rest.
pub const ARM_KICK_REST_PX: f64 = 1e-3;

/// The arm's pose: pitch (radians, + the muzzle up), back and down (metres).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ArmGunPose {
    /// Radians, + up.
    pub pitch: f64,
    /// Metres toward the eye.
    pub back: f64,
    /// Metres down.
    pub down: f64,
}

/// `armGunPose`: the spring's displacement and the reload's share as one pose.
pub fn arm_gun_pose(kick_px: f64, reload_share: Option<f64>, f: &ArmGunFeel) -> ArmGunPose {
    let k = if kick_px.is_finite() && kick_px.abs() >= ARM_KICK_REST_PX { kick_px } else { 0.0 };
    let d = reload_dip(reload_share, f);
    ArmGunPose {
        pitch: (k * f.kick_deg_per_px - d * f.reload_pitch_deg) * (PI / 180.0),
        back: k * f.kick_back_per_px,
        down: d * f.reload_drop_m,
    }
}

/// `armKickMatrix`: the pose as a column-major view-space matrix, single precision as the JS's Float32Array.
pub fn arm_kick_matrix(pose: ArmGunPose, units_per_metre: f64, pivot: [f64; 3]) -> [f64; 16] {
    let c = jsmath::cos(pose.pitch);
    let s = jsmath::sin(pose.pitch);
    let py = pivot[1] * units_per_metre;
    let pz = pivot[2] * units_per_metre;
    let ty = py - (c * py - s * pz) - pose.down * units_per_metre;
    let tz = pz - (s * py + c * pz) + pose.back * units_per_metre;
    [1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, ty, tz, 1.0].map(jsmath::fround)
}

/// `RIFLE_EASE`: the rifle hold's eases, seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RifleEase {
    /// The hold coming on.
    pub ease_in: f64,
    /// The hold going off.
    pub ease_out: f64,
    /// The aim coming up.
    pub up: f64,
    /// The aim going down.
    pub down: f64,
    /// How long a shot keeps the aim up.
    pub hold: f64,
    /// How long a foe's harm keeps it up.
    pub fight: f64,
}

/// `RIFLE_EASE`.
pub const RIFLE_EASE: RifleEase =
    RifleEase { ease_in: 0.16, ease_out: 0.1, up: 0.12, down: 0.55, hold: 6.0, fight: 12.0 };

/// The rifle hold's state: weight, the aim's share, seconds since the last shot, the free hand's share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RifleStance {
    /// The hold's weight.
    pub w: f64,
    /// The aim's share.
    pub ready: f64,
    /// Seconds since the last shot.
    pub since: f64,
    /// The free hand's share (None reads 1, a fresh state's).
    pub free: Option<f64>,
}

impl Default for RifleStance {
    fn default() -> Self {
        RifleStance { w: 0.0, ready: 0.0, since: f64::INFINITY, free: None }
    }
}

/// What a frame of the rifle hold reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RifleInput {
    /// The gun drawn and nothing else on the hands.
    pub wanted: bool,
    /// A shot in flight.
    pub shooting: bool,
    /// The fight's signal.
    pub combat: bool,
    /// The free hand is free (no spell on it).
    pub free: bool,
    /// The frame's seconds.
    pub dt: f64,
}

impl Default for RifleInput {
    fn default() -> Self {
        RifleInput { wanted: false, shooting: false, combat: false, free: true, dt: 0.0 }
    }
}

/// `rifleStanceStep`: one frame of the hold's eases; answers the new state.
pub fn rifle_stance_step(state: RifleStance, i: RifleInput) -> RifleStance {
    let dt = jsmath::max(0.0, i.dt);
    let since = if i.shooting { 0.0 } else { state.since + dt };
    let toward = |v: f64, goal: f64, tau: f64| goal + (v - goal) * jsmath::exp(-dt / jsmath::max(1e-4, tau));
    let w = toward(
        state.w,
        if i.wanted { 1.0 } else { 0.0 },
        if i.wanted { RIFLE_EASE.ease_in } else { RIFLE_EASE.ease_out },
    );
    let up = i.shooting || i.combat || since < RIFLE_EASE.hold;
    let ready = toward(state.ready, if up { 1.0 } else { 0.0 }, if up { RIFLE_EASE.up } else { RIFLE_EASE.down });
    let f = toward(
        state.free.unwrap_or(1.0),
        if i.free { 1.0 } else { 0.0 },
        if i.free { RIFLE_EASE.ease_in } else { RIFLE_EASE.ease_out },
    );
    RifleStance { w: if w < 1e-3 && !i.wanted { 0.0 } else { w }, ready, since, free: Some(f) }
}
