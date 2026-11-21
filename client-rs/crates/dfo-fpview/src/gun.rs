//! The guns' first-person frame, ported from src/combat/gun/gunViewmodel.js (the Thunderlock's viewmodel: the three
//! Weapon Widget modules on the gun's rig and the frame's rect), src/combat/gun/gunPlacement.js placeSprite, src/combat/gun/gunSheet.js
//! unionDrawRect and src/combat/gun/gunHold.js's test of which weapons the arms hold in a gun stance.
//!
//! Full paths of the JS this module ports: `src/combat/gun/pistolLane.js`.
// The two hands' machines and rigs are parallel arrays, stepped by index as the JS does.
#![allow(clippy::needless_range_loop)]
use crate::widget::{
    bob_step, inertia_step, offset_step, widget_transform_rect, BobIn, InertiaIn, MotionSettings, MotorFrame, OffsetIn,
    RectOpts,
};

/// The Thunderlock's Offset module's hidden target (src/combat/gun/gunFeel.js GUN_FEEL.hiddenTarget).
pub const GUN_HIDDEN_TARGET: [f64; 2] = [0.0, 0.55];

/// ALIGN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// A screen rect.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The settings the gun's modules run on: Weapon Widget's switches and magnitudes (gunWidgetSettings' answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunSettings {
    pub offset: bool,
    pub bob: bool,
    pub inertia: bool,
    pub offset_speed: f64,
    pub motion: MotionSettings,
}

/// The fields the three modules carry between frames (createGunRig).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunRig {
    pub time: f64,
    pub position: [f64; 2],
    pub scale: [f64; 2],
    pub offset: [f64; 2],
    pub offset_current: [f64; 2],
    pub offset_target: [f64; 2],
    pub move_smooth: f64,
    pub bob_smooth: [f64; 2],
    pub inertia_current: [f64; 2],
    pub inertia_target: [f64; 2],
    pub inertia_speed_mod: f64,
    pub inertia_forward_current: [f64; 2],
    pub inertia_forward_target: [f64; 2],
}

impl Default for GunRig {
    fn default() -> Self {
        GunRig {
            time: 0.0,
            position: [0.0; 2],
            scale: [1.0, 1.0],
            offset: [0.0; 2],
            offset_current: [0.0; 2],
            offset_target: [0.0; 2],
            move_smooth: 0.0,
            bob_smooth: [0.0; 2],
            inertia_current: [0.0; 2],
            inertia_target: [0.0; 2],
            inertia_speed_mod: 1.0,
            inertia_forward_current: [0.0; 2],
            inertia_forward_target: [0.0; 2],
        }
    }
}

/// What a frame hands the gun's rig (gunRigStep's options).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunFrame {
    pub screen: [f64; 2],
    pub motion: MotorFrame,
    pub look: [f64; 2],
    pub flip: bool,
    /// The machine's Idle: Bob and Inertia run only then.
    pub idle: bool,
    /// False is the reload lower.
    pub shown: bool,
    pub hidden_target: [f64; 2],
    pub live_speed: f64,
    pub cursor_active: bool,
    pub swing_held: bool,
}

/// gunRigStep: one frame of Offset, Bob and Inertia, writing the three channels.
pub fn gun_rig_step(rig: &mut GunRig, s: &GunSettings, dt: f64, f: &GunFrame) {
    rig.time += dt;
    rig.position = [0.0, 0.0];
    rig.scale = [1.0, 1.0];
    rig.offset = [0.0, 0.0];
    if s.offset {
        let o = offset_step(
            &OffsetIn {
                offset_current: rig.offset_current,
                offset_target: rig.offset_target,
                animating: false,
                shown: f.shown,
                equip_countdown: 0.0,
                hidden_target: f.hidden_target,
            },
            dt,
            (f.live_speed / 100.0) * s.offset_speed,
        );
        rig.offset_current = o.offset_current;
        rig.offset_target = o.offset_target;
        rig.offset = [rig.offset[0] + o.offset_current[0], rig.offset[1] + o.offset_current[1]];
    }
    if s.bob && f.idle {
        let b = bob_step(
            &BobIn {
                move_smooth: rig.move_smooth,
                bob_smooth: rig.bob_smooth,
                time: rig.time,
                screen: f.screen,
                double_scale_idle: false,
            },
            &s.motion,
            &f.motion,
            dt,
        );
        rig.move_smooth = b.move_smooth;
        rig.bob_smooth = b.bob_smooth;
        rig.position = [rig.position[0] + b.bob_smooth[0], rig.position[1] + b.bob_smooth[1]];
    }
    if s.inertia && f.idle {
        let i = inertia_step(
            &InertiaIn {
                inertia_current: rig.inertia_current,
                inertia_target: rig.inertia_target,
                inertia_forward_current: rig.inertia_forward_current,
                inertia_forward_target: rig.inertia_forward_target,
                screen: f.screen,
                flip: f.flip,
                look: f.look,
                cursor_active: f.cursor_active,
                swing_held: f.swing_held,
            },
            &s.motion,
            &f.motion,
            dt,
        );
        rig.inertia_current = i.inertia_current;
        rig.inertia_target = i.inertia_target;
        rig.inertia_speed_mod = i.inertia_speed_mod;
        rig.inertia_forward_current = i.inertia_forward_current;
        rig.inertia_forward_target = i.inertia_forward_target;
        rig.scale = [rig.scale[0] + i.scale[0], rig.scale[1] + i.scale[1]];
        rig.position = [rig.position[0] + i.delta[0], rig.position[1] + i.delta[1]];
    }
}

// src/player/motor.js's speeds: DF_WALK_BASE, DF_CROUCH_BASE and the classic-to-Unity ratio.
const WALK_BASE: f64 = 150.0;
const CROUCH_BASE: f64 = 50.0;
const TO_UNITY: f64 = 39.5;
// The JS's literal, not FRAC_1_SQRT_2: the walk speed must match it bit for bit.
#[allow(clippy::approx_constant)]
const DIAGONAL_FACTOR: f64 = 0.7071;
fn walk_speed(live: f64) -> f64 {
    let drag = 0.5 * (100.0 - if live >= 30.0 { live } else { 30.0 });
    (live + WALK_BASE - drag) / TO_UNITY
}

/// The body's motion as the game's motor moves it (gunMotion): `strafe` -1 left, 1 right; `vertical` the eye's climb
/// or fall in the air.
pub fn gun_motion(
    walking: bool,
    running: bool,
    crouching: bool,
    live_speed: f64,
    strafe: f64,
    vertical: Option<f64>,
) -> MotorFrame {
    let base = walk_speed(live_speed);
    let moving = walking || strafe != 0.0;
    let state_speed = if running {
        (live_speed + if crouching { CROUCH_BASE } else { WALK_BASE }) / TO_UNITY * (1.35 + 50.0 / 200.0)
    } else if crouching {
        (live_speed + CROUCH_BASE) / TO_UNITY
    } else {
        base
    };
    let speed = if moving { state_speed } else { 0.0 };
    let axis = if walking && strafe != 0.0 { speed * DIAGONAL_FACTOR } else { speed };
    MotorFrame {
        grounded: vertical.is_none(),
        crouching,
        riding: false,
        standing: !moving && vertical.is_none(),
        speed_ratio: Some(if base > 0.0 { state_speed / base } else { 1.0 }),
        base_speed: Some(base),
        local_vel: Some([strafe * axis, vertical.unwrap_or(0.0), if walking { axis } else { 0.0 }]),
    }
}

/// placeSprite: a frame `frame_w` x `frame_h` drawn `width_pct` of the canvas wide, aligned, its foot on the bottom
/// raised by `offset_height`. A flipped right-aligned sprite stands on the left.
#[allow(clippy::too_many_arguments)]
pub fn place_sprite(
    canvas_w: f64,
    canvas_h: f64,
    frame_w: f64,
    frame_h: f64,
    width_pct: f64,
    align: Align,
    offset: f64,
    flip: bool,
    offset_height: f64,
) -> Rect {
    let w = canvas_w * width_pct;
    let h = w * (frame_h / frame_w);
    let a = if flip && align == Align::Right { Align::Left } else { align };
    let x = match a {
        Align::Left => canvas_w * offset,
        Align::Center => canvas_w / 2.0 - w / 2.0,
        Align::Right => canvas_w * (1.0 - offset) - w,
    };
    Rect { x, y: canvas_h - h - offset_height, w, h }
}

/// unionDrawRect: the anchor's drawn rect grown back to the union box it sits in.
pub fn union_draw_rect(anchor_rect: Rect, anchor: Rect, union: Rect) -> Rect {
    let scale = anchor_rect.w / anchor.w;
    Rect {
        x: anchor_rect.x - (anchor.x - union.x) * scale,
        y: anchor_rect.y - (anchor.y - union.y) * scale,
        w: union.w * scale,
        h: union.h * scale,
    }
}

/// The gun's pose on the screen (the art's `pose`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunPose {
    pub width_pct: f64,
    pub align: Align,
    pub offset: f64,
    pub raise: f64,
}

/// gunFrameRect: FPSWeapon's rect over the anchor box, the three channels over it, then the kick, then the union.
/// Answers (the full image's rect, the gun's own box inside it).
pub fn gun_frame_rect(
    canvas: [f64; 2],
    anchor: Rect,
    union: Rect,
    rig: &GunRig,
    kick: [f64; 2],
    flip: bool,
    pose: GunPose,
) -> (Rect, Rect) {
    let [cw, ch] = canvas;
    let anc = if flip { Rect { x: 2.0 * union.x + union.w - anchor.x - anchor.w, ..anchor } } else { anchor };
    let offset_height = pose.raise * (ch / 200.0);
    let base = place_sprite(cw, ch, anchor.w, anchor.h, pose.width_pct, pose.align, pose.offset, flip, offset_height);
    let [x, y, w, h] = widget_transform_rect(
        [base.x, base.y, base.w, base.h],
        &RectOpts {
            position: rig.position,
            scale: rig.scale,
            offset: rig.offset,
            flip,
            scale_it: true,
            with_offset: true,
            step_interval: 0.0,
            screen_height: ch,
            weapon_offset_height: offset_height,
        },
    );
    let (sx, sy) = (cw / 320.0, ch / 200.0);
    let anchor_rect = Rect { x: x + kick[0] * sx * if flip { -1.0 } else { 1.0 }, y: y + kick[1] * sy, w, h };
    (union_draw_rect(anchor_rect, anc, union), anchor_rect)
}

/// How the arms hold a weapon (its row's `holdAs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldAs {
    Rifle,
    Pistol,
}

/// src/combat/gun/gunHold.js holdsGun: the weapon is a gun the arms hold in a stance of its own. The pistol's is
/// [`crate::pistol_stance`]; the rifle's (src/combat/gun/rifleStance.js) is not in this port.
pub fn holds_gun(hold_as: Option<HoldAs>) -> bool {
    hold_as.is_some()
}

/// The Pistolet's recoil spring (src/combat/gun/gunFeel.js createRecoil): a punch up (and back), sprung home, sub-stepped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recoil {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub stiff: f64,
    pub damp: f64,
    pub back: f64,
}

impl Recoil {
    pub fn punch(&mut self, amount: f64) {
        self.y += amount;
        self.x -= amount * self.back;
    }
    /// One frame: the kick in screen terms (+y down).
    pub fn step(&mut self, dt: f64) -> [f64; 2] {
        let n = (dt / 0.004).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as u64 {
            self.vx += (-self.stiff * self.x - self.damp * self.vx) * h;
            self.vy += (-self.stiff * self.y - self.damp * self.vy) * h;
            self.x += self.vx * h;
            self.y += self.vy * h;
        }
        [self.x, -self.y]
    }
}

/// The Pistolet's feel the hands read (src/combat/gun/gunFeel.js PISTOLET_FEEL): the spring, the kick, the targets, the reload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PistolFeel {
    pub kick: f64,
    pub back: f64,
    pub stiff: f64,
    pub damp: f64,
    pub hidden_target: [f64; 2],
    pub sheath_target: [f64; 2],
    pub reload_ms: f64,
}
pub const PISTOLET_FEEL: PistolFeel = PistolFeel {
    kick: 3.0,
    back: 0.0,
    stiff: 400.0,
    damp: 36.0,
    hidden_target: [0.0, 0.7],
    sheath_target: [0.0, 1.0],
    reload_ms: 1400.0,
};
/// The reload's close is heard this long before the cooldown ends.
pub const RELOAD_CLOSE_LEAD: f64 = 0.42;
/// The muzzle's light by the fire cycle's frame: the Pistolet's and the Thunderlock's.
pub const MUZZLE_CURVE: [f64; 6] = [0.0, 1.0, 0.82, 0.3, 0.12, 0.04];
pub const THUNDERLOCK_MUZZLE_CURVE: [f64; 7] = [0.0, 1.0, 0.3, 0.12, 0.04, 0.0, 0.0];
/// The curve read: 0 while not firing.
pub fn muzzle_glow(firing: bool, frame: usize, curve: &[f64]) -> f64 {
    if firing {
        curve.get(frame).copied().unwrap_or(0.0)
    } else {
        0.0
    }
}

/// A pistol's machine as the hands read it (the player weapon's pistol machine; the server decides the shot).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PistolMachine<'a> {
    pub state: &'a str,
    pub frame: u32,
    pub shots: u32,
    pub cooled_ms: f64,
    pub cooldown_ms: Option<f64>,
}

/// One pistol hand's frame state (createPistolHands' hand).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PistolHand {
    pub rig: GunRig,
    pub recoil: Recoil,
    pub guard: f64,
    pub kick: [f64; 2],
    pub frame: u32,
    pub firing: bool,
    pub opened: bool,
    pub closed: bool,
}

impl Default for PistolHand {
    fn default() -> Self {
        let f = PISTOLET_FEEL;
        PistolHand {
            rig: GunRig::default(),
            // createRecoil's defaults are GUN_FEEL's; every step lays the Pistolet's spring over them first
            recoil: Recoil { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, stiff: f.stiff, damp: f.damp, back: f.back },
            guard: 0.0,
            kick: [0.0, 0.0],
            frame: 0,
            firing: false,
            opened: false,
            closed: false,
        }
    }
}

/// The frame the pistol hands step on (pistolHandsStep's options).
pub struct PistolStep<'a> {
    /// R, L.
    pub machines: [PistolMachine<'a>; 2],
    /// The hands drawn (index 0 R, 1 L).
    pub drawn: &'a [usize],
    pub guard: bool,
    pub spring: PistolFeel,
    pub rest_frame: u32,
    pub settings: GunSettings,
    pub screen: [f64; 2],
    pub motion: MotorFrame,
    pub look: [f64; 2],
    pub live_speed: f64,
    pub cursor_active: bool,
    pub away: bool,
    /// Whether each hand is drawn on the left.
    pub flip: [bool; 2],
    /// The other hand strikes (a blade's blow, a spell's cast): this pistol lowers.
    pub lowered: [bool; 2],
}

/// pistolHandsStep: each hand's guard, kick and frame, then its rig.
pub fn pistol_hands_step(hands: &mut [PistolHand; 2], dt: f64, o: &PistolStep) {
    let dual = o.drawn.len() == 2;
    for h in 0..2 {
        let (m, other) = (o.machines[h], o.machines[1 - h]);
        let s = &mut hands[h];
        s.recoil.stiff = o.spring.stiff;
        s.recoil.damp = o.spring.damp;
        s.recoil.back = o.spring.back;
        let tuck = (dual && o.guard && other.state == "Firing" && m.state != "Firing")
            || (m.state != "Firing" && o.lowered[h]);
        s.guard = crate::two_hands::guard_step(s.guard, tuck, dt);
        s.kick = s.recoil.step(dt);
        s.firing = m.state == "Firing";
        s.frame = if s.firing { m.frame } else { o.rest_frame };
    }
    for h in 0..2 {
        let m = o.machines[h];
        gun_rig_step(
            &mut hands[h].rig,
            &o.settings,
            dt,
            &GunFrame {
                screen: o.screen,
                motion: o.motion,
                look: o.look,
                flip: o.flip[h],
                idle: m.state == "Idle",
                shown: m.state != "Cooling" && !o.away,
                hidden_target: if o.away { o.spring.sheath_target } else { o.spring.hidden_target },
                live_speed: o.live_speed,
                cursor_active: o.cursor_active,
                swing_held: false,
            },
        );
    }
}

/// pistolReloadVoice: each reload's two clacks ("open" at 0.9, "close" at 0.95), as (hand, clip, volume).
pub fn pistol_reload_voice(
    hands: &mut [PistolHand; 2],
    machines: &[PistolMachine; 2],
    cooldown_ms: f64,
) -> Vec<(usize, &'static str, f64)> {
    let mut out = Vec::new();
    for h in 0..2 {
        let (s, m) = (&mut hands[h], machines[h]);
        if m.state == "Cooling" && !s.opened {
            s.opened = true;
            out.push((h, "open", 0.9));
        }
        if m.state == "Cooling"
            && !s.closed
            && m.cooled_ms >= (m.cooldown_ms.unwrap_or(cooldown_ms) - RELOAD_CLOSE_LEAD * 1000.0).max(0.0)
        {
            s.closed = true;
            out.push((h, "close", 0.95));
        }
        if m.state != "Cooling" {
            s.opened = false;
            s.closed = false;
        }
    }
    out
}

/// holdToCorner: a frame never lifts off the screen's corner (its foot and its outer side).
pub fn hold_to_corner(fr: (Rect, Rect), canvas: [f64; 2], flip: bool) -> (Rect, Rect) {
    let (mut rect, mut anchor_rect) = fr;
    let dx = if flip { (-rect.x).min(0.0) } else { (canvas[0] - (rect.x + rect.w)).max(0.0) };
    let dy = (canvas[1] - (rect.y + rect.h)).max(0.0);
    if dx != 0.0 {
        rect.x += dx;
        anchor_rect.x += dx;
    }
    if dy != 0.0 {
        rect.y += dy;
        anchor_rect.y += dy;
    }
    (rect, anchor_rect)
}

/// pistolHandRect: where hand `h` is drawn: the gun's frame with its kick and guard, held to the corner.
#[allow(clippy::too_many_arguments)]
pub fn pistol_hand_rect(
    hand: &PistolHand,
    canvas: [f64; 2],
    anchor: Rect,
    union: Rect,
    width_pct: f64,
    offset: f64,
    raise: f64,
    height_px: f64,
    flip: bool,
) -> (Rect, Rect) {
    let [_, guard_y] =
        crate::two_hands::guard_offset(hand.guard, flip, 0.0, 0.0, crate::two_hands::Hand::R, Some(height_px));
    let fr = gun_frame_rect(
        canvas,
        anchor,
        union,
        &hand.rig,
        [hand.kick[0], hand.kick[1] + guard_y],
        flip,
        GunPose { width_pct, align: Align::Right, offset, raise },
    );
    hold_to_corner(fr, canvas, flip)
}

/// pistolDrawOrder: the pair's order, the drawn hands only.
pub fn pistol_draw_order(order: &[usize], drawn: &[usize]) -> Vec<usize> {
    order.iter().copied().filter(|h| drawn.contains(h)).collect()
}

/// pistolWidgetSettings(PISTOL_PANEL, switches): the modules' settings the pistol page opens on - the three modules on
/// and the owner's Bob and Inertia (src/combat/gun/gunFeel.js PISTOLET_FEEL.widget), through readWidgetSettings' multipliers, with no
/// Diverse Weapons preset over them. `switches` (offset, bob): the player's own two switches; Inertia stays on.
pub fn pistol_widget_settings(switches: Option<(bool, bool)>) -> GunSettings {
    // PISTOLET_FEEL.widget, read as LoadSettings reads it: Offset.Speed x10, Bob.Length /100, SizeX/Y x2,
    // SpeedMove x4, SpeedState x500, Shape x0.5, Inertia.Scale/Speed x500, ForwardDepth/ForwardSpeed x0.2.
    let (offset, bob) = switches.unwrap_or((true, true));
    GunSettings {
        offset,
        bob,
        inertia: true,
        offset_speed: 1.0 * 10.0,
        motion: MotionSettings {
            bob_shape: 0.0 * 0.5,
            move_smooth_speed: 1.0 * 4.0,
            bob_while_idle: true,
            bob_length: 146.0 / 100.0,
            bob_size_x_mod: 1.0 * 2.0,
            bob_size_y_mod: 0.7 * 2.0,
            // the mod's declared Bob.Offset: the panel leaves it
            bob_offset: 0.0,
            bob_smooth_speed: 1.0 * 500.0,
            inertia_scale: 2.0 * 500.0,
            inertia_speed: 2.0 * 500.0,
            inertia_forward_scale: 0.0 * 0.2,
            inertia_forward_speed: 1.0 * 0.2,
        },
    }
}

/// The pistols' lane (src/combat/gun/pistolLane.js createPistolLane): each hand's frame state and the shots it has seen.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PistolLane {
    pub hands: [PistolHand; 2],
    /// The pair whose shots are counted (a new pair starts at none).
    pub of: Option<u64>,
    pub shots: [u32; 2],
}

impl PistolLane {
    /// Is hand `h` drawn on the screen's left: a pair's left hand (crossed for a left-handed player), or one pistol on
    /// the Handedness side; a blade-and-gun pair's pistol on its own hand's side (`in_pair`).
    pub fn flip_of(drawn: &[usize], in_pair: bool, h: usize, left_handed: bool) -> bool {
        if drawn.len() == 2 || in_pair {
            (h == 1) != left_handed
        } else {
            left_handed
        }
    }
    /// The hands that fired since the last frame, each punched at the kick. `pair` names the pistols.
    pub fn fired(&mut self, pair: u64, machines: &[PistolMachine; 2], kick: f64) -> Vec<usize> {
        if self.of != Some(pair) {
            self.of = Some(pair);
            self.shots = [0, 0];
        }
        let mut out = Vec::new();
        for h in 0..2 {
            if machines[h].shots == self.shots[h] {
                continue;
            }
            self.shots[h] = machines[h].shots;
            self.hands[h].recoil.punch(kick);
            out.push(h);
        }
        out
    }
    /// The room's flash: the brightest drawn pistol's.
    pub fn glow(machines: &[PistolMachine; 2], drawn: &[usize]) -> f64 {
        drawn
            .iter()
            .map(|h| muzzle_glow(machines[*h].state == "Firing", machines[*h].frame as usize, &MUZZLE_CURVE))
            .fold(0.0, f64::max)
    }
    /// The hand the room's light is thrown from: the brightest drawn pistol's flash, `start` (the last to fire, else
    /// the lead) on a tie.
    pub fn brightest(machines: &[PistolMachine; 2], drawn: &[usize], start: usize) -> usize {
        let g = |h: usize| muzzle_glow(machines[h].state == "Firing", machines[h].frame as usize, &MUZZLE_CURVE);
        drawn.iter().fold(start, |best, h| if g(*h) > g(best) { *h } else { best })
    }
    /// A drawn pistol is still on screen while they are put away.
    pub fn sliding(&self, drawn: &[usize], feel: &PistolFeel) -> bool {
        drawn.iter().any(|h| self.hands[*h].rig.offset_current[1].abs() < feel.sheath_target[1].abs() - 1e-3)
    }
}
