//! Shield Widget, ported from src/combat/shieldWidget.js: the classic shield sprite in the first-person view when a
//! shield is in the left hand. Which of the 600 sprites (template, material group, condition tier), the three stance
//! poses (guard, away, block), the ease between them, the Bob, Inertia and Recoil modules, the Animation module's
//! five-frame slide and the gate that decides whether the sprite draws.
//!
//! The JS drives its two coroutines as generators; here each is a small state machine resumed on the same clock:
//! a wait in seconds counts down in `late_update`, a wait for the frame's end resumes in `end_of_frame`.
//! Impact sounds are queued in `sounds` for the host to play. Display only: what struck the shield and for how much is
//! the server's, handed in through `on_attack_damage_calculated`.
use crate::widget::{move_towards, move_towards2, snap};
use dfo_mw::jsmath::{hypot, v8math::sin};
use std::cell::Cell;

/// The classic surface the sprite's scale is measured against (src/ui/native/nativePanel.js).
pub const NATIVE_W: f64 = 320.0;
pub const NATIVE_H: f64 = 200.0;

/// SHIELD_POSE: the four "when X" poses, in the settings' own order.
pub mod pose {
    pub const HIDE: i32 = 0;
    pub const OFF_SCREEN: i32 = 1;
    pub const CORNER: i32 = 2;
    pub const READY: i32 = 3;
}
/// ANIM_DIRECTION.
pub mod direction {
    pub const BOTH: i32 = 0;
    pub const FORWARD_ONLY: i32 = 1;
    pub const REVERSE_ONLY: i32 = 2;
}
/// SHIELD_RECOIL_CONDITION: what met the player's shield.
pub mod recoil_condition {
    pub const HIT_ON_SHIELD: i32 = 0;
    pub const MISS_ON_SHIELD: i32 = 1;
    pub const ATTACK_ON_SHIELD: i32 = 2;
    pub const ANY_HIT: i32 = 3;
    pub const ANY_MISS: i32 = 4;
    pub const ANY_ATTACK: i32 = 5;
}

pub const BUCKLER: i32 = 109;
pub const ROUND: i32 = 110;
pub const KITE: i32 = 111;
pub const TOWER: i32 = 112;
pub const SHIELD_ARCHIVE_FIRST: i32 = 112360;
pub const SHIELD_FRAMES: i32 = 5;
pub const SHIELD_RECORDS: i32 = 30;
pub const SHIELD_TEXTURE_COUNT: i32 = 600;
/// PlayImpactSound: `SoundClips.Parry1 + Random.Range(0, 9)`.
pub const PARRY_CLIP_FIRST: u32 = 428;
pub const PARRY_CLIP_COUNT: u32 = 9;

/// The widget's settings as LoadSettings derives them (readShieldWidgetSettings).
#[derive(Clone, Debug, PartialEq)]
pub struct ShieldSettings {
    pub enabled: bool,
    pub offset_x: f64,
    pub offset_y: f64,
    pub scale: f64,
    pub offset_speed: f64,
    pub when_sheathed: i32,
    pub when_attacking: i32,
    pub when_casting: i32,
    pub lock_aspect_ratio: bool,
    pub condition_threshold_upper: i32,
    pub condition_threshold_lower: i32,
    pub bob: bool,
    pub inertia: bool,
    pub animated: bool,
    pub step_transforms: bool,
    pub recoil: bool,
    pub bob_length: f64,
    pub bob_offset: f64,
    pub bob_size_x_mod: f64,
    pub bob_size_y_mod: f64,
    pub move_smooth_speed: f64,
    pub bob_smooth_speed: f64,
    pub bob_shape: f64,
    pub bob_while_idle: bool,
    pub inertia_scale: f64,
    pub inertia_speed: f64,
    pub inertia_forward_scale: f64,
    pub inertia_forward_speed: f64,
    pub animation_time: f64,
    pub animation_direction: i32,
    pub step_length: i32,
    pub step_condition: i32,
    pub recoil_scale: f64,
    pub recoil_offset: bool,
    pub recoil_speed: f64,
    pub recoil_condition: i32,
    pub scale_texture_factor: i32,
}

/// JS `x | 0` (ToInt32) of a number; an absent value is 0.
fn to_i32(v: Option<f64>) -> i32 {
    match v {
        Some(x) if x.is_finite() => (x.trunc() as i64 as u64 as u32) as i32,
        _ => 0,
    }
}

/// readShieldWidgetSettings: `read(key)` is the stored value as a JS number (a boolean as 0 or 1), None when unset.
pub fn read_shield_settings(read: &dyn Fn(&str) -> Option<f64>) -> ShieldSettings {
    let num = |k: &str, d: f64| match read(k) {
        Some(v) if v.is_finite() => v,
        _ => d,
    };
    let flag = |k: &str| matches!(read(k), Some(v) if v != 0.0 && !v.is_nan());
    let int = |k: &str| to_i32(read(k));
    ShieldSettings {
        enabled: flag("Enabled"),
        offset_x: num("Shield.OffsetHorizontal", 0.5),
        offset_y: num("Shield.OffsetVertical", 0.5),
        scale: num("Shield.Scale", 1.0),
        offset_speed: num("Shield.Speed", 1.0) * 5000.0,
        when_sheathed: int("Shield.WhenSheathed"),
        when_attacking: int("Shield.WhenAttacking"),
        when_casting: int("Shield.WhenCasting"),
        lock_aspect_ratio: flag("Shield.LockAspectRatio"),
        condition_threshold_upper: int("Shield.ConditionThresholdUpper"),
        condition_threshold_lower: int("Shield.ConditionThresholdLower"),
        bob: flag("Modules.Bob"),
        inertia: flag("Modules.Inertia"),
        animated: flag("Modules.Animation"),
        step_transforms: flag("Modules.Step"),
        recoil: flag("Modules.Recoil"),
        bob_length: int("Bob.Length") as f64 / 100.0,
        bob_offset: num("Bob.Offset", 0.0),
        bob_size_x_mod: num("Bob.SizeX", 1.0) * 2.0,
        bob_size_y_mod: num("Bob.SizeY", 1.0) * 2.0,
        move_smooth_speed: num("Bob.SpeedMove", 1.0) * 4.0,
        bob_smooth_speed: num("Bob.SpeedState", 1.0) * 500.0,
        bob_shape: int("Bob.Shape") as f64 * 0.5,
        bob_while_idle: flag("Bob.BobWhileIdle"),
        inertia_scale: num("Inertia.Scale", 1.0) * 500.0,
        inertia_speed: num("Inertia.Speed", 1.0) * 500.0,
        inertia_forward_scale: num("Inertia.ForwardDepth", 1.0) * 0.2,
        inertia_forward_speed: num("Inertia.ForwardSpeed", 1.0) * 0.2,
        animation_time: 1.0 - num("Animation.Speed", 1.0) * 0.5,
        animation_direction: int("Animation.Direction"),
        step_length: int("Step.Length"),
        step_condition: int("Step.Condition"),
        recoil_scale: num("Recoil.Scale", 1.0) * 2.0,
        recoil_offset: flag("Recoil.Offset"),
        recoil_speed: num("Recoil.Speed", 1.0) * 0.5,
        recoil_condition: int("Recoil.Condition"),
        scale_texture_factor: int("Compatibility.TextureScaleFactor").max(1),
    }
}

/// The base of a template's 150 sprites; a template not one of the four reads as the Buckler's block.
pub fn shield_archive_base(template_index: i32) -> i32 {
    match template_index {
        ROUND => 150,
        KITE => 300,
        TOWER => 450,
        _ => 0,
    }
}

/// The material's record group, five sprites apart. Leather, chain and silver share group 0, as the mod's table says.
pub fn shield_material_offset(native_material_value: i32) -> i32 {
    match native_material_value {
        512 => 5,
        513 => 10,
        515 => 15,
        516 => 20,
        517 => 25,
        518 => 30,
        519 => 35,
        520 => 40,
        521 => 45,
        _ => 0,
    }
}

/// The condition tier: battered at or below the lower threshold, worn at or below the upper.
pub fn shield_condition_offset(condition_percentage: f64, upper: i32, lower: i32) -> i32 {
    if condition_percentage <= lower as f64 {
        100
    } else if condition_percentage <= upper as f64 {
        50
    } else {
        0
    }
}

/// The shield in the left hand, as the widget reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShieldItem {
    pub is_shield: bool,
    pub template_index: i32,
    pub native_material_value: i32,
    pub condition_percentage: f64,
    /// The piece's own template under a look (src/combat/weapon/weaponRig.js shieldItem), when it wears one.
    pub cover_template: Option<i32>,
}

/// The whole sprite index at frame 0.
pub fn shield_texture_index(item: Option<&ShieldItem>, upper: i32, lower: i32) -> i32 {
    let (t, m, c) =
        item.map_or((-1, 0, 100.0), |i| (i.template_index, i.native_material_value, i.condition_percentage));
    shield_archive_base(t) + shield_material_offset(m) + shield_condition_offset(c, upper, lower)
}

/// A sprite index as its archive, record and frame.
pub fn shield_texture_name(index: i32) -> (i32, i32, i32) {
    let per = SHIELD_RECORDS * SHIELD_FRAMES;
    let within = index.rem_euclid(per);
    (SHIELD_ARCHIVE_FIRST + index.div_euclid(per), within / SHIELD_FRAMES, within % SHIELD_FRAMES)
}

/// GetShieldProtectedBodyParts (src/combat/enemyEquipment.js): the body parts a template covers.
pub fn shield_protected_body_parts(template_index: i32) -> &'static [i32] {
    match template_index {
        BUCKLER => &[2, 4],
        ROUND | KITE => &[2, 4, 5],
        TOWER => &[0, 2, 4, 5],
        _ => &[],
    }
}

/// IsPartShielded.
pub fn is_part_shielded(item: &ShieldItem, body_part: i32) -> bool {
    shield_protected_body_parts(item.cover_template.unwrap_or(item.template_index)).contains(&body_part)
}

/// GetShieldAnimationGroup: the FPS-models animator's state prefix (that mod is not in the port; the row is kept).
pub fn shield_animation_group(item: Option<&ShieldItem>) -> &'static str {
    match item.map(|i| i.template_index) {
        Some(BUCKLER) => "ShieldHand_",
        Some(t) if (ROUND..=TOWER).contains(&t) => "ShieldArm_",
        _ => "Unarmed_",
    }
}

/// A screen rect in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The sprite's texture coordinates (flipped for a left-handed player).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimRect {
    pub u0: f64,
    pub v0: f64,
    pub u1: f64,
    pub v1: f64,
}

/// The motor's answers the Bob and Inertia modules read.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ShieldMotor {
    pub speed: f64,
    /// 0 reads as 1, as the JS's `|| 1`.
    pub base_speed: f64,
    pub is_grounded: bool,
    pub is_crouching: bool,
    pub is_riding: bool,
    pub is_standing_still: bool,
    pub move_direction_local: [f64; 3],
}

/// The look's motion and whether the mouse is drawing a swing.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ShieldLook {
    pub x: f64,
    pub y: f64,
    pub cursor_active: bool,
    pub swing_action: bool,
}

/// What a frame hands the widget (lateUpdate's `ctx`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ShieldFrame {
    pub dt: f64,
    pub time: f64,
    /// DaggerfallUI.CustomScreenRect, or None for the native 320x200.
    pub screen_rect: Option<Rect>,
    /// The large HUD's height when it is docked or offsets the weapon, else 0.
    pub large_hud_height: f64,
    pub item: Option<ShieldItem>,
    pub attacking: bool,
    pub sheathed: bool,
    pub casting_anim: bool,
    pub has_ready_spell: bool,
    pub equip_countdown_left_hand: f64,
    pub is_climbing: bool,
    pub is_paused: bool,
    pub load_in_progress: bool,
    /// The player's live Speed, None when there is no player entity.
    pub live_speed: Option<f64>,
    pub motor: ShieldMotor,
    pub look: ShieldLook,
}

/// AnimateShield: steps `frame_current` toward `end`, a fifth of the time a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Animate {
    start: i32,
    end: i32,
    interval: f64,
    begun: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BlockStage {
    Begin,
    Arriving,
    Holding,
}

/// BlockCoroutine: raise into the block pose, wait for it to arrive, kick and ring, hold half a second, fall back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Block {
    magnitude: f64,
    stage: BlockStage,
}

/// A coroutine's wait: seconds left, or the frame's end.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wait {
    Seconds(f64),
    Frame,
}

thread_local! {
    // The steps every widget on this thread has taken: a widget that missed one re-reads its shield.
    static WIDGET_STEPS: Cell<u64> = const { Cell::new(0) };
}

/// The component (createShieldWidget). `texture_size` is the sprite sheet's size lookup, None before it loads.
pub struct ShieldWidget {
    pub texture_size: Box<dyn Fn(i32) -> Option<(f64, f64)>>,
    /// Random.value, for the parry clip's pick.
    pub rolls: Box<dyn FnMut() -> f64>,
    /// Settings Controls/Handedness == 1, read on the first frame.
    pub left_handed: bool,
    /// Impact clips to play (2D, volume 1.1, pitch 1): the host drains it.
    pub sounds: Vec<u32>,
    pub s: ShieldSettings,
    pub shield_texture: i32,
    pub index_current: i32,
    pub frame_current: i32,
    pub position_current: Rect,
    pub position_target: Rect,
    pub cur_anim_rect: AnimRect,
    screen_rect: Rect,
    screen_rect_last: Rect,
    weapon_scale_x: f64,
    weapon_scale_y: f64,
    weapon_offset_height: f64,
    weapon_offset_height_last: f64,
    pub position: [f64; 2],
    pub offset: [f64; 2],
    pub scale: [f64; 2],
    move_smooth: f64,
    bob_smooth: [f64; 2],
    inertia_current: [f64; 2],
    inertia_target: [f64; 2],
    inertia_speed_mod: f64,
    inertia_forward_current: [f64; 2],
    inertia_forward_target: [f64; 2],
    recoil_current: [f64; 2],
    animating: Option<(Animate, Wait)>,
    recoiling: Option<(Block, Wait)>,
    attacked: bool,
    sheathed: bool,
    spelled: bool,
    last_template: i64,
    pub flipped: bool,
    condition_previous: f64,
    last_step: i64,
    stale: bool,
    attack_delay_timer: f64,
    attack_delay_time: f64,
    pub is_in_third_person: bool,
    started: bool,
    awoke: bool,
    ctx: Option<ShieldFrame>,
}

fn add2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
fn non_zero2(a: [f64; 2]) -> bool {
    a[0] != 0.0 || a[1] != 0.0
}
/// JS `Number(x) || 0` for a wait: NaN reads as 0, and a wait is never negative.
fn wait_secs(v: f64) -> Wait {
    Wait::Seconds(if v.is_nan() { 0.0 } else { v.max(0.0) })
}

impl ShieldWidget {
    pub fn new(
        settings: ShieldSettings,
        texture_size: Box<dyn Fn(i32) -> Option<(f64, f64)>>,
        rolls: Box<dyn FnMut() -> f64>,
        left_handed: bool,
    ) -> Self {
        let native = Rect { x: 0.0, y: 0.0, width: NATIVE_W, height: NATIVE_H };
        ShieldWidget {
            texture_size,
            rolls,
            left_handed,
            sounds: Vec::new(),
            s: settings,
            shield_texture: 0,
            index_current: 0,
            frame_current: 0,
            position_current: Rect::default(),
            position_target: Rect::default(),
            cur_anim_rect: AnimRect { u0: 0.0, v0: 0.0, u1: 1.0, v1: 1.0 },
            screen_rect: native,
            screen_rect_last: native,
            weapon_scale_x: 1.0,
            weapon_scale_y: 1.0,
            weapon_offset_height: 0.0,
            weapon_offset_height_last: 0.0,
            position: [0.0, 0.0],
            offset: [0.0, 0.0],
            scale: [1.0, 1.0],
            move_smooth: 0.0,
            bob_smooth: [0.0, 0.0],
            inertia_current: [0.0, 0.0],
            inertia_target: [0.0, 0.0],
            inertia_speed_mod: 1.0,
            inertia_forward_current: [0.0, 0.0],
            inertia_forward_target: [0.0, 0.0],
            recoil_current: [0.0, 0.0],
            animating: None,
            recoiling: None,
            attacked: false,
            sheathed: false,
            spelled: false,
            last_template: -1,
            flipped: false,
            condition_previous: 0.0,
            last_step: -1,
            stale: false,
            attack_delay_timer: 0.0,
            attack_delay_time: 0.1,
            is_in_third_person: false,
            started: false,
            awoke: false,
            ctx: None,
        }
    }

    pub fn animating(&self) -> bool {
        self.animating.is_some()
    }
    pub fn recoiling(&self) -> bool {
        self.recoiling.is_some()
    }

    fn tex_size(&self) -> Option<(f64, f64)> {
        (self.texture_size)(self.shield_texture)
    }
    fn have_texture(&self) -> bool {
        self.shield_texture >= 0 && self.tex_size().is_some()
    }
    fn live_speed(&self) -> f64 {
        self.ctx.as_ref().and_then(|c| c.live_speed).unwrap_or(50.0)
    }
    fn offset_speed_live(&self) -> f64 {
        (self.live_speed() / 100.0) * self.s.offset_speed
    }
    fn animation_time_live(&self) -> f64 {
        self.s.animation_time / (self.live_speed() / 50.0)
    }
    fn sprite_w(&self) -> f64 {
        let w = self.tex_size().map_or(0.0, |t| t.0);
        (w * self.s.scale * self.weapon_scale_x) / self.s.scale_texture_factor as f64
    }
    fn sprite_h(&self) -> f64 {
        let h = self.tex_size().map_or(0.0, |t| t.1);
        (h * self.s.scale * self.weapon_scale_y) / self.s.scale_texture_factor as f64
    }
    fn measure(&mut self) {
        self.weapon_scale_x = self.screen_rect.width / NATIVE_W;
        self.weapon_scale_y =
            if self.s.lock_aspect_ratio { self.weapon_scale_x } else { self.screen_rect.height / NATIVE_H };
    }

    fn play_impact_sound(&mut self) {
        let clip = PARRY_CLIP_FIRST + ((self.rolls)() * PARRY_CLIP_COUNT as f64).floor() as u32;
        self.sounds.push(clip);
    }

    fn start_animating(&mut self, start: i32, end: i32, time: f64) {
        self.animating = Some((Animate { start, end, interval: time / 5.0, begun: false }, Wait::Seconds(0.0)));
        self.resume_animating();
    }
    fn resume_animating(&mut self) {
        let Some((mut a, _)) = self.animating else { return };
        if !a.begun {
            a.begun = true;
            self.frame_current = a.start;
        }
        if self.frame_current != a.end {
            self.frame_current += if a.start > a.end { -1 } else { 1 };
            self.shield_texture = self.index_current + self.frame_current;
            self.animating = Some((a, wait_secs(a.interval)));
        } else {
            self.animating = None;
        }
    }

    fn start_recoiling(&mut self, magnitude: f64) {
        self.recoiling = Some((Block { magnitude, stage: BlockStage::Begin }, Wait::Seconds(0.0)));
        self.resume_recoiling();
    }
    fn resume_recoiling(&mut self) {
        let Some((mut b, _)) = self.recoiling else { return };
        if b.stage == BlockStage::Begin {
            self.set_block();
            b.stage = BlockStage::Arriving;
        }
        if b.stage == BlockStage::Arriving {
            if self.position_current != self.position_target {
                self.recoiling = Some((b, Wait::Frame));
                return;
            }
            self.recoil_current = add2(self.recoil_current, [b.magnitude, b.magnitude]);
            self.play_impact_sound();
            b.stage = BlockStage::Holding;
            self.recoiling = Some((b, Wait::Seconds(0.5)));
            return;
        }
        if self.attacked || self.ctx.as_ref().is_some_and(|c| c.sheathed) {
            self.set_attack();
        } else {
            self.set_guard();
        }
        self.recoiling = None;
    }

    fn step_seconds_waits(&mut self, dt: f64) {
        if let Some((a, Wait::Seconds(w))) = self.animating {
            let w = w - dt;
            if w > 0.0 {
                self.animating = Some((a, Wait::Seconds(w)));
            } else {
                self.resume_animating();
            }
        }
        if let Some((b, Wait::Seconds(w))) = self.recoiling {
            let w = w - dt;
            if w > 0.0 {
                self.recoiling = Some((b, Wait::Seconds(w)));
            } else {
                self.resume_recoiling();
            }
        }
    }

    /// WaitForEndOfFrame: the host calls this after the frame's draw.
    pub fn end_of_frame(&mut self) {
        if matches!(self.animating, Some((_, Wait::Frame))) {
            self.resume_animating();
        }
        if matches!(self.recoiling, Some((_, Wait::Frame))) {
            self.resume_recoiling();
        }
    }

    /// The guard rect, which the Ready pose shares.
    fn guard_rect(&self, ox: f64, oy: f64) -> Rect {
        let r = self.screen_rect;
        Rect {
            x: if self.flipped { r.x + r.width - r.width * 0.5 * ox } else { r.x + r.width * 0.5 * ox },
            y: r.y + r.height - self.weapon_offset_height - r.height * 0.25 * oy,
            width: self.sprite_w(),
            height: self.sprite_h(),
        }
    }

    /// The frame reset SetGuard and SetBlock share: back to frame 0, sliding when animated.
    fn reset_to_frame0(&mut self) {
        if self.frame_current == 0 {
            return;
        }
        if self.s.animated && self.s.animation_direction != direction::FORWARD_ONLY {
            let t = self.animation_time_live();
            self.start_animating(4, 0, t);
        } else {
            self.frame_current = 0;
            self.shield_texture = self.index_current;
        }
    }

    /// SetGuard: the resting pose at the settings' own offsets.
    fn set_guard(&mut self) {
        self.measure();
        self.reset_to_frame0();
        self.position_target = self.guard_rect(self.s.offset_x, self.s.offset_y);
    }

    /// SetAttack: the shield out of the way (sheathed, attacking or casting).
    fn set_attack(&mut self) {
        self.measure();
        let r = self.screen_rect;
        if self.s.animated {
            if self.frame_current != 4 {
                if self.s.animation_direction == direction::REVERSE_ONLY {
                    self.frame_current = 4;
                    self.shield_texture = self.index_current + 4;
                } else {
                    let t = self.animation_time_live();
                    self.start_animating(0, 4, t);
                }
            }
            self.position_target = self.guard_rect(self.s.offset_x, self.s.offset_y);
            return;
        }
        if self.frame_current != 0 {
            self.frame_current = 0;
            self.shield_texture = self.index_current;
        }
        let pose_for = |mode: i32| {
            (!self.spelled && !self.attacked && self.s.when_sheathed == mode)
                || (self.spelled && self.s.when_casting == mode)
                || (self.attacked && self.s.when_attacking == mode)
        };
        let (width, height) = (self.sprite_w(), self.sprite_h());
        if pose_for(pose::CORNER) {
            self.position_target = Rect {
                x: if self.flipped { r.x + r.width } else { r.x },
                y: r.y + r.height - self.weapon_offset_height,
                width,
                height,
            };
        } else if pose_for(pose::OFF_SCREEN) {
            self.position_target = Rect {
                x: if self.flipped { r.x + r.width + width } else { r.x - width },
                y: r.y + r.height - self.weapon_offset_height + height,
                width,
                height,
            };
        }
    }

    /// SetBlock: the guard rect at offsets (1, 0.8). The animated left-handed branch writes the current rect, as the
    /// mod does, so that block snaps instead of easing.
    fn set_block(&mut self) {
        self.measure();
        self.reset_to_frame0();
        let rect = self.guard_rect(1.0, 0.8);
        if self.s.animated && self.flipped {
            self.position_current = rect;
        } else {
            self.position_target = rect;
        }
    }

    fn refresh_shield(&mut self) {
        if self.ctx.as_ref().is_some_and(|c| c.sheathed || c.attacking) {
            self.set_attack();
        } else {
            self.set_guard();
        }
    }

    fn update_shield_textures(&mut self, item: &ShieldItem) {
        self.condition_previous = item.condition_percentage;
        self.index_current =
            shield_texture_index(Some(item), self.s.condition_threshold_upper, self.s.condition_threshold_lower);
        self.shield_texture = self.index_current + self.frame_current;
    }

    /// HitShield: the Recoil module's kick, and the condition watch that repoints the sheet on a downward crossing.
    fn hit_shield(&mut self, damage: f64, item: &ShieldItem) {
        if !self.s.recoil {
            return;
        }
        let c = self.s.recoil_condition;
        let kick = if c == recoil_condition::HIT_ON_SHIELD || c == recoil_condition::ANY_HIT {
            damage > 0.0
        } else if c == recoil_condition::MISS_ON_SHIELD || c == recoil_condition::ANY_MISS {
            damage < 1.0
        } else {
            true
        };
        if kick {
            let magnitude = 0.1 + damage * 0.01;
            if self.s.recoil_offset && !self.attacked {
                self.start_recoiling(magnitude);
            } else {
                self.recoil_current = add2(self.recoil_current, [magnitude, magnitude]);
                self.play_impact_sound();
            }
        }
        let cond = item.condition_percentage;
        let (upper, lower) = (self.s.condition_threshold_upper as f64, self.s.condition_threshold_lower as f64);
        if (cond <= upper && self.condition_previous > upper) || (cond <= lower && self.condition_previous > lower) {
            self.update_shield_textures(item);
            return;
        }
        self.condition_previous = cond;
    }

    /// OnAttackDamageCalculated (PCAAO's message): the server's verdict on a blow, shown as the shield's kick.
    pub fn on_attack_damage_calculated(
        &mut self,
        target_is_player: bool,
        body_part: i32,
        damage: f64,
        item: Option<&ShieldItem>,
    ) {
        if !target_is_player || !self.s.recoil {
            return;
        }
        let Some(item) = item.filter(|i| i.is_shield) else { return };
        if self.s.recoil_condition > recoil_condition::ATTACK_ON_SHIELD || is_part_shielded(item, body_part) {
            self.hit_shield(damage, item);
        }
    }

    /// GetShieldRect: the eased rect, the frame's channels, the clamps and the Step module's snap.
    fn shield_rect(&self) -> Rect {
        let mut r = self.position_current;
        r.x += self.position[0];
        r.y += self.position[1];
        r.width += r.width * self.scale[0];
        r.height += r.height * self.scale[1];
        r.x -= r.width * 0.5;
        r.y -= r.height * 0.5;
        r.x += r.width * self.offset[0];
        r.y += r.height * self.offset[1];
        let sr = self.screen_rect;
        r.y = clamp(r.y, sr.height - r.height - self.weapon_offset_height, sr.height);
        if self.s.animated {
            r.x = if self.flipped {
                clamp(r.x, sr.x + sr.width - r.width, sr.x + sr.width)
            } else {
                clamp(r.x, -r.width, 0.0)
            };
        }
        if self.s.step_transforms {
            let step = self.s.step_length as f64 * (sr.height / 64.0);
            r.x = snap(r.x, step);
            r.y = snap(r.y, step);
        }
        r
    }

    /// LateUpdate: the frame. `settings` is re-read every frame, as the mod does.
    pub fn late_update(&mut self, settings: &ShieldSettings, frame: ShieldFrame) {
        let step = WIDGET_STEPS.with(|c| {
            c.set(c.get() + 1);
            c.get()
        }) as i64;
        if self.last_step != step - 1 {
            self.stale = true;
        }
        self.last_step = step;
        self.ctx = Some(frame);
        self.s = settings.clone();
        let dt = {
            let d = self.ctx.as_ref().map_or(0.0, |c| c.dt);
            if d.is_nan() {
                0.0
            } else {
                d.max(0.0)
            }
        };
        self.step_seconds_waits(dt);
        if !self.started {
            self.flipped = self.left_handed;
            self.cur_anim_rect = if self.flipped {
                AnimRect { u0: 1.0, v0: 0.0, u1: 0.0, v1: 1.0 }
            } else {
                AnimRect { u0: 0.0, v0: 0.0, u1: 1.0, v1: 1.0 }
            };
            self.started = true;
        }
        self.position = [0.0, 0.0];
        self.offset = [0.0, 0.0];
        self.scale = [0.0, 0.0];
        let ctx = self.ctx.clone().expect("set above");
        if !self.have_texture() || ctx.live_speed.is_none() {
            return;
        }
        let attacking = ctx.attacking;
        let item = match ctx.item {
            Some(i) if i.is_shield => i,
            _ => {
                self.last_template = -1;
                return;
            }
        };
        if ctx.equip_countdown_left_hand > 0.0 || ctx.is_climbing || ctx.is_paused || ctx.load_in_progress {
            return;
        }
        self.screen_rect = ctx.screen_rect.unwrap_or(Rect { x: 0.0, y: 0.0, width: NATIVE_W, height: NATIVE_H });
        self.weapon_offset_height = if ctx.large_hud_height.is_finite() { ctx.large_hud_height.trunc() } else { 0.0 };
        if self.screen_rect != self.screen_rect_last || self.weapon_offset_height != self.weapon_offset_height_last {
            self.refresh_shield();
        }
        self.screen_rect_last = self.screen_rect;
        self.weapon_offset_height_last = self.weapon_offset_height;

        // Keyed on the template and material pair: the mod's sum collides (an Iron Tower and a Steel Kite).
        let template = item.template_index as i64 * 1024 + item.native_material_value as i64;
        if self.last_template != template {
            self.update_shield_textures(&item);
            self.refresh_shield();
            self.last_template = template;
            self.attacked = false;
            self.sheathed = false;
            self.spelled = false;
        } else if self.stale {
            self.update_shield_textures(&item);
        }
        self.stale = false;
        if !self.awoke {
            self.awoke = true;
            self.position_current = self.position_target;
        }

        let away = |mode: i32| mode == pose::OFF_SCREEN || mode == pose::CORNER;
        if attacking {
            if !self.attacked {
                self.attacked = true;
                if away(self.s.when_attacking) {
                    self.set_attack();
                } else {
                    self.set_guard();
                }
                self.attack_delay_timer = 0.0;
            }
        } else if self.attacked {
            if self.attack_delay_timer > self.attack_delay_time {
                self.attacked = false;
                self.refresh_shield();
            } else {
                self.attack_delay_timer += dt;
            }
        }

        let casting = ctx.casting_anim || ctx.has_ready_spell;
        if casting && !attacking {
            if !self.spelled {
                self.spelled = true;
                if away(self.s.when_casting) {
                    self.set_attack();
                } else {
                    self.set_guard();
                }
            }
        } else if !attacking && self.spelled {
            self.spelled = false;
            self.refresh_shield();
        }

        if ctx.sheathed && !casting {
            if !self.sheathed {
                self.sheathed = true;
                if away(self.s.when_sheathed) {
                    self.set_attack();
                } else {
                    self.set_guard();
                }
            }
        } else if !casting && self.sheathed {
            self.sheathed = false;
            self.refresh_shield();
        }

        let eased = move_towards2(
            [self.position_current.x, self.position_current.y],
            [self.position_target.x, self.position_target.y],
            dt * self.offset_speed_live(),
        );
        self.position_current =
            Rect { x: eased[0], y: eased[1], width: self.position_target.width, height: self.position_target.height };

        let motor = ctx.motor;
        let base_speed = if motor.base_speed == 0.0 || motor.base_speed.is_nan() { 1.0 } else { motor.base_speed };
        let speed_ratio = (if motor.speed.is_nan() { 0.0 } else { motor.speed }) / base_speed;
        let settled = !attacking && self.position_current == self.position_target && self.animating.is_none();

        if self.s.bob {
            let mut bob_target = [0.0, 0.0];
            if settled {
                let grounded = if motor.is_grounded { 1.0 } else { 0.0 };
                self.move_smooth = move_towards(self.move_smooth, grounded, dt * self.s.move_smooth_speed);
                let mut s = speed_ratio;
                if motor.is_crouching {
                    s *= 0.5;
                }
                if motor.is_riding {
                    s *= 0.5;
                }
                if motor.is_standing_still {
                    s = if self.s.bob_while_idle { 0.1 } else { 0.0 };
                }
                let freq = base_speed * 1.25 * s * self.s.bob_length;
                let freq2 = freq * 2.0;
                let amp = 0.01;
                let size = [
                    self.screen_rect.width * amp * s * self.s.bob_size_x_mod,
                    self.screen_rect.height * amp * s * self.s.bob_size_y_mod,
                ];
                let mut sx = 1.0;
                let sy = 1.0;
                if self.flipped {
                    sx *= -1.0;
                }
                if self.s.inertia && !self.s.animated {
                    sx = 0.0;
                }
                let time = if ctx.time.is_nan() { 0.0 } else { ctx.time };
                bob_target = [
                    (sx + sin(self.s.bob_offset + time * freq)) * -size[0],
                    (sy - sin(self.s.bob_offset + self.s.bob_shape + time * freq2)) * size[1],
                ];
            }
            let b = move_towards2(self.bob_smooth, bob_target, dt * self.s.bob_smooth_speed);
            self.bob_smooth = [b[0] * self.move_smooth, b[1] * self.move_smooth];
            self.position = add2(self.position, self.bob_smooth);
        }

        if self.s.inertia {
            if !settled || self.frame_current != 0 {
                self.inertia_current = [0.0, 0.0];
                self.inertia_target = [0.0, 0.0];
                self.inertia_forward_current = [0.0, 0.0];
                self.inertia_forward_target = [0.0, 0.0];
            } else {
                let md = motor.move_direction_local;
                let mx = clamp(md[0] / 10.0, -1.0, 1.0);
                let my = if motor.is_grounded { 0.0 } else { clamp(md[1] / 10.0, -1.0, 1.0) };
                let mz = clamp(md[2] / 10.0, -1.0, 1.0);
                let look = ctx.look;
                self.inertia_target = if look.cursor_active || look.swing_action {
                    [-mx * 0.5 * self.s.inertia_scale, 0.0]
                } else {
                    [(look.x + mx) * -0.5 * self.s.inertia_scale, (look.y + my) * 0.5 * self.s.inertia_scale]
                };
                let scale = if self.s.inertia_scale == 0.0 || self.s.inertia_scale.is_nan() {
                    1e-6
                } else {
                    self.s.inertia_scale
                };
                self.inertia_speed_mod = hypot(&[
                    self.inertia_current[0] - self.inertia_target[0],
                    self.inertia_current[1] - self.inertia_target[1],
                ]) / scale;
                let mult = if non_zero2(self.inertia_target) { 3.0 } else { 1.0 };
                self.inertia_current = move_towards2(
                    self.inertia_current,
                    self.inertia_target,
                    dt * self.s.inertia_speed * self.inertia_speed_mod * mult,
                );
                self.position = add2(self.position, self.inertia_current);
                // The forward lean reads the old target for its multiplier, then overwrites it: the author's order.
                let fmult = if non_zero2(self.inertia_forward_target) { 3.0 } else { 1.0 };
                self.inertia_forward_target = [mz * self.s.inertia_forward_scale, mz * self.s.inertia_forward_scale];
                self.inertia_forward_current = move_towards2(
                    self.inertia_forward_current,
                    self.inertia_forward_target,
                    dt * self.s.inertia_forward_speed * fmult,
                );
                self.scale = add2(self.scale, self.inertia_forward_current);
            }
        }

        if self.s.recoil {
            if !settled || self.frame_current != 0 {
                self.recoil_current = [0.0, 0.0];
                return;
            }
            if non_zero2(self.recoil_current) {
                let mag = hypot(&self.recoil_current) / 0.5;
                self.recoil_current = move_towards2(self.recoil_current, [0.0, 0.0], dt * self.s.recoil_speed * mag);
            }
            let v = [self.recoil_current[0] * self.s.recoil_scale, self.recoil_current[1] * self.s.recoil_scale];
            self.scale = add2(self.scale, [clamp(v[0], 0.0, 0.5), clamp(v[1], 0.0, 0.5)]);
        }
    }

    /// OnGUI's gate: the rect the sprite draws into this frame, or None when the mod draws nothing.
    pub fn draw_rect(&self) -> Option<Rect> {
        let ctx = self.ctx.as_ref()?;
        if !self.have_texture() || ctx.live_speed.is_none() || self.is_in_third_person {
            return None;
        }
        if !ctx.item.is_some_and(|i| i.is_shield) {
            return None;
        }
        if ctx.equip_countdown_left_hand > 0.0 || ctx.is_climbing || ctx.is_paused || ctx.load_in_progress {
            return None;
        }
        let animating = self.animating.is_some();
        let hidden = |mode: i32| {
            if self.s.animated {
                (mode == pose::HIDE || mode == pose::OFF_SCREEN) && !animating
            } else {
                mode == pose::HIDE
            }
        };
        if self.sheathed && !self.attacked && !self.spelled && hidden(self.s.when_sheathed) {
            return None;
        }
        if self.attacked && hidden(self.s.when_attacking) {
            return None;
        }
        if self.spelled && hidden(self.s.when_casting) {
            return None;
        }
        Some(self.shield_rect())
    }

    /// A rig frame with the widget switched off: a step every widget misses.
    pub fn off_frame() {
        WIDGET_STEPS.with(|c| c.set(c.get() + 1));
    }
}
