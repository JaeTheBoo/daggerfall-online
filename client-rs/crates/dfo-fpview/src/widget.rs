//! Weapon Widget's movement modules, ported from src/combat/weapon/weaponWidgetMotion.js (the mod's Offset, Bob and
//! Inertia, and GetWeaponRect's transform), and its swing clock from src/combat/weapon/weaponWidget.js's widgetAnimTickTime. The
//! Offset module is the sheathe pose: a sheathed weapon eases off the bottom of the screen and slides back when drawn.
//!
//! Full paths of the JS this module ports: `src/combat/weapon/weaponWidget.js`.
use crate::machine::{melee_anim_time, SwingCtx, CLASSIC_UPDATE_INTERVAL};
use dfo_mw::jsmath::{hypot, v8math::sin};

/// PlaySheatheSound's clip (SoundClips 417).
pub const SHEATHE_CLIP: u32 = 417;
/// The Offset module's own hidden target: two sprite heights and widths away.
pub const HIDDEN_TARGET: [f64; 2] = [2.0, 2.0];
const BOW_TYPE: i32 = 14;

/// Unity's Mathf.MoveTowards.
pub fn move_towards(a: f64, b: f64, max_delta: f64) -> f64 {
    if (b - a).abs() <= max_delta {
        b
    } else {
        a + js_sign(b - a) * max_delta
    }
}

fn js_sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// Vector2.MoveTowards.
pub fn move_towards2(a: [f64; 2], b: [f64; 2], max_delta: f64) -> [f64; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let d = hypot(&[dx, dy]);
    if d <= max_delta || d == 0.0 {
        return b;
    }
    [a[0] + (dx / d) * max_delta, a[1] + (dy / d) * max_delta]
}

/// Mathf.Round: half to even.
pub fn round_half_even(v: f64) -> f64 {
    let f = v.floor();
    let r = v - f;
    if r > 0.5 {
        f + 1.0
    } else if r < 0.5 || f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

/// Snapping.Snap(value, interval).
pub fn snap(v: f64, interval: f64) -> f64 {
    if interval > 0.0 {
        round_half_even(v / interval) * interval
    } else {
        v
    }
}

fn inverse_lerp(a: f64, b: f64, v: f64) -> f64 {
    if a == b {
        0.0
    } else {
        ((v - a) / (b - a)).clamp(0.0, 1.0)
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// GetAnimTickTime: the melee tick (a bow's is the classic one); with the Swings module on it is remapped into
/// [0.046, 0.352] seconds.
pub fn widget_anim_tick_time(weapon_type: i32, live_speed: f64, swing: bool, ctx: Option<&SwingCtx>) -> f64 {
    let t = if weapon_type == BOW_TYPE { CLASSIC_UPDATE_INTERVAL } else { melee_anim_time(live_speed, ctx) };
    if !swing {
        return t;
    }
    lerp(0.045917998999357224, 0.35204100608825684, inverse_lerp(0.0, 2.0, t / 0.19897900521755219))
}

/// The settings fields the movement modules read, with the mod's multipliers already applied (readWidgetSettings).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSettings {
    pub bob_shape: f64,
    pub move_smooth_speed: f64,
    pub bob_while_idle: bool,
    pub bob_length: f64,
    pub bob_size_x_mod: f64,
    pub bob_size_y_mod: f64,
    pub bob_offset: f64,
    pub bob_smooth_speed: f64,
    pub inertia_scale: f64,
    pub inertia_speed: f64,
    pub inertia_forward_scale: f64,
    pub inertia_forward_speed: f64,
}

/// The Offset module's input: `hidden_target` is where a hidden weapon goes ([`HIDDEN_TARGET`] unless a caller
/// slides it elsewhere).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetIn {
    pub offset_current: [f64; 2],
    pub offset_target: [f64; 2],
    pub animating: bool,
    pub shown: bool,
    pub equip_countdown: f64,
    pub hidden_target: [f64; 2],
}

/// The Offset module's next current and target; the delta is the current, in units of the sprite's own rect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetOut {
    pub offset_current: [f64; 2],
    pub offset_target: [f64; 2],
}

/// offsetStep: off screen while hidden or equipping, back when shown, eased at `offset_speed_live`.
pub fn offset_step(o: &OffsetIn, dt: f64, offset_speed_live: f64) -> OffsetOut {
    let mut target = o.offset_target;
    let mut current = o.offset_current;
    if !o.animating {
        target = if o.shown { [0.0, 0.0] } else { o.hidden_target };
        if o.equip_countdown > 0.0 {
            target = o.hidden_target;
            current = o.hidden_target;
        }
    }
    OffsetOut { offset_current: move_towards2(current, target, dt * offset_speed_live), offset_target: target }
}

/// The motor's frame as the Bob and Inertia modules read it. None fields read as the JS's missing ones; the
/// default is grounded, as a JS frame without `grounded` is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorFrame {
    pub grounded: bool,
    pub crouching: bool,
    pub riding: bool,
    pub standing: bool,
    pub speed_ratio: Option<f64>,
    pub base_speed: Option<f64>,
    pub local_vel: Option<[f64; 3]>,
}

impl Default for MotorFrame {
    fn default() -> Self {
        MotorFrame {
            grounded: true,
            crouching: false,
            riding: false,
            standing: false,
            speed_ratio: None,
            base_speed: None,
            local_vel: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BobIn {
    pub move_smooth: f64,
    pub bob_smooth: [f64; 2],
    pub time: f64,
    pub screen: [f64; 2],
    pub double_scale_idle: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BobOut {
    pub move_smooth: f64,
    /// Also the position delta, in screen pixels.
    pub bob_smooth: [f64; 2],
}

fn finite_or(v: Option<f64>, d: f64) -> f64 {
    v.filter(|x| x.is_finite()).unwrap_or(d)
}

/// bobStep: the sprite sways as you walk.
pub fn bob_step(b: &BobIn, s: &MotionSettings, m: &MotorFrame, dt: f64) -> BobOut {
    let move_mul = if m.grounded { 1.0 } else { 0.0 };
    let next_move = move_towards(b.move_smooth, move_mul, dt * s.move_smooth_speed);
    let mut sp = finite_or(m.speed_ratio, 1.0);
    if m.crouching {
        sp *= 0.5;
    }
    if m.riding {
        sp *= 0.5;
    }
    if m.standing {
        sp = if s.bob_while_idle { 0.1 } else { 0.0 };
    }
    let base_speed = finite_or(m.base_speed, 1.0);
    let rate = base_speed * 1.25 * sp * s.bob_length;
    let rate2 = rate * 2.0;
    let amp = 0.01;
    let size = [b.screen[0] * amp * sp * s.bob_size_x_mod, b.screen[1] * amp * sp * s.bob_size_y_mod];
    let (x_min, y_max) = if b.double_scale_idle { (0.0, 0.0) } else { (-1.0, 1.0) };
    let target = [
        (x_min + sin(s.bob_offset + b.time * rate)) * -size[0],
        (y_max - sin(s.bob_offset + s.bob_shape + b.time * rate2)) * size[1],
    ];
    let eased = move_towards2(b.bob_smooth, target, dt * s.bob_smooth_speed);
    BobOut { move_smooth: next_move, bob_smooth: [eased[0] * next_move, eased[1] * next_move] }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InertiaIn {
    pub inertia_current: [f64; 2],
    pub inertia_target: [f64; 2],
    pub inertia_forward_current: [f64; 2],
    pub inertia_forward_target: [f64; 2],
    pub screen: [f64; 2],
    pub flip: bool,
    pub look: [f64; 2],
    pub cursor_active: bool,
    pub swing_held: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InertiaOut {
    pub inertia_current: [f64; 2],
    pub inertia_target: [f64; 2],
    pub inertia_speed_mod: f64,
    pub inertia_forward_current: [f64; 2],
    pub inertia_forward_target: [f64; 2],
    /// The position delta in screen pixels.
    pub delta: [f64; 2],
    /// The scale delta (the forward pair).
    pub scale: [f64; 2],
}

/// inertiaStep: the look and the body's motion lag the sprite, and forward motion scales it.
pub fn inertia_step(n: &InertiaIn, s: &MotionSettings, m: &MotorFrame, dt: f64) -> InertiaOut {
    let lv = m.local_vel.unwrap_or([0.0; 3]);
    let mx = (lv[0] / 10.0).clamp(-1.0, 1.0);
    let my = if m.grounded { 0.0 } else { (lv[1] / 10.0).clamp(-1.0, 1.0) };
    let mz = (lv[2] / 10.0).clamp(-1.0, 1.0);
    let sign = if n.flip { -1.0 } else { 1.0 };
    let target = if !n.cursor_active && n.swing_held {
        [-mx * 0.5 * s.inertia_scale, 0.0]
    } else {
        [(n.look[0] + mx) * sign * 0.5 * -s.inertia_scale, (n.look[1] + my) * 0.5 * s.inertia_scale]
    };
    let speed_mod = if s.inertia_scale > 0.0 {
        hypot(&[n.inertia_current[0] - target[0], n.inertia_current[1] - target[1]]) / s.inertia_scale
    } else {
        0.0
    };
    let mul = |t: [f64; 2]| if t[0] != 0.0 || t[1] != 0.0 { 3.0 } else { 1.0 };
    let current = move_towards2(n.inertia_current, target, dt * s.inertia_speed * speed_mod * mul(target));
    let fwd_mul = mul(n.inertia_forward_target);
    let fwd_target = [mz * s.inertia_forward_scale, mz * s.inertia_forward_scale];
    let fwd_current = move_towards2(n.inertia_forward_current, fwd_target, dt * s.inertia_forward_speed * fwd_mul);
    let k = n.screen[0] * 0.25;
    InertiaOut {
        inertia_current: current,
        inertia_target: target,
        inertia_speed_mod: speed_mod,
        inertia_forward_current: fwd_current,
        inertia_forward_target: fwd_target,
        delta: [current[0] - fwd_current[0] * k, current[1] - fwd_current[1] * k],
        scale: fwd_current,
    }
}

/// GetWeaponRect's transform options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectOpts {
    pub position: [f64; 2],
    pub scale: [f64; 2],
    pub offset: [f64; 2],
    pub flip: bool,
    pub scale_it: bool,
    pub with_offset: bool,
    pub step_interval: f64,
    pub screen_height: f64,
    pub weapon_offset_height: f64,
}

/// widgetTransformRect over a base rect `[x, y, w, h]`: position (mirrored for a flipped sprite), scale, the
/// offset in the rect's own size, the Step snap, and the floor: the rect never rises above its resting place.
pub fn widget_transform_rect(base: [f64; 4], o: &RectOpts) -> [f64; 4] {
    let [mut x, mut y, mut w, mut h] = base;
    let side = if o.flip { -1.0 } else { 1.0 };
    x += side * o.position[0];
    y += o.position[1];
    if o.scale_it {
        w *= o.scale[0];
        h *= o.scale[1];
    }
    if o.with_offset {
        x += side * (w * o.offset[0]);
        y += h * o.offset[1];
    }
    if o.step_interval > 0.0 {
        x = snap(x, o.step_interval);
        y = snap(y, o.step_interval);
    }
    // clamp: Math.max(lo, Math.min(hi, v)), lo winning when the two cross; a NaN y stays NaN as in the JS.
    if !y.is_nan() {
        y = (o.screen_height - h - o.weapon_offset_height).max(o.screen_height.min(y));
    }
    [x, y, w, h]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheathed_weapon_eases_down_and_comes_back() {
        let mut o = OffsetIn {
            offset_current: [0.0; 2],
            offset_target: [0.0; 2],
            animating: false,
            shown: false,
            equip_countdown: 0.0,
            hidden_target: HIDDEN_TARGET,
        };
        for _ in 0..100 {
            let n = offset_step(&o, 0.1, 5.0);
            o.offset_current = n.offset_current;
            o.offset_target = n.offset_target;
        }
        assert_eq!(o.offset_current, HIDDEN_TARGET);
        o.shown = true;
        for _ in 0..100 {
            o.offset_current = offset_step(&o, 0.1, 5.0).offset_current;
        }
        assert_eq!(o.offset_current, [0.0, 0.0]);
    }
}
