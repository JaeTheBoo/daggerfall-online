//! The weapon rig's host wiring (src/combat/weapon/weaponRig.js): the swing's ray on the world's action objects
//! (`envAttack`), the ranged weapon's empty-quiver sheathe (`bowArrowGuard`), the sheathe flip and its draw sound
//! (`rawToggleSheath`), the Pistolet's owed pellets, the gun's muzzle ray and the climb's lowering. The drawn parts
//! (sprites, arms, the widget) are dfo-fpview's; the rig's per-frame closure stays the host's, which calls these.

use dfo_motor::jsmath;

/// `WEAPON_REACH` (src/combat/playerWeapon.js: WeaponManager's 2.25 and the sphere cast's 0.25).
pub const WEAPON_REACH: f64 = 2.25 + 0.25;
/// `RAY_DISTANCE` (src/player/activate.js: 3072 x GLOBAL_SCALE).
pub const RAY_DISTANCE: f64 = 3072.0 * 0.025;
/// `MUZZLE_FORWARD` (src/characters/thunderlockIds.js).
pub const MUZZLE_FORWARD: f64 = 0.5;
/// `CLIMB_LOWER_TAU`: the lowering's time constants, down and up.
pub const CLIMB_LOWER_TAU_DOWN: f64 = 0.07;
pub const CLIMB_LOWER_TAU_UP: f64 = 0.14;
/// Lowered this far, the viewmodel is out of sight (`CLIMB_LOWER_GONE`).
pub const CLIMB_LOWER_GONE: f64 = 0.98;
/// The classic lane's climbing hands come up at this lowering (`CLIMB_HANDS_AFTER`).
pub const CLIMB_HANDS_AFTER: f64 = 0.5;

/// src/combat/fpsWeapon.js WEAPON_TYPES the rig's wiring asks about.
const BOW: i64 = 14;
const MELEE: i64 = 15;
const NONE: i64 = -1;
fn is_gun_type(t: i64) -> bool {
    matches!(t, 17..=20)
}

/// An axis-aligned box: min and max corners.
pub type Aabb = ([f64; 3], [f64; 3]);

/// `rayAabb(origin, dir, aabb)` (src/player/activate.js): the slab test's entry distance, from 0.
pub fn ray_aabb(o: [f64; 3], d: [f64; 3], b: &Aabb) -> Option<f64> {
    let (mut t_min, mut t_max) = (0.0, f64::INFINITY);
    for a in 0..3 {
        if d[a].abs() < 1e-9 {
            if o[a] < b.0[a] || o[a] > b.1[a] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d[a];
        let (mut t0, mut t1) = ((b.0[a] - o[a]) * inv, (b.1[a] - o[a]) * inv);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        if t0 > t_min {
            t_min = t0;
        }
        if t1 < t_max {
            t_max = t1;
        }
        if t_min > t_max {
            return None;
        }
    }
    Some(t_min)
}

/// An action object as the swing's ray reads it: its key, kind (`door`, `action`, `relay`, `effect`...), whether it
/// is a special door or carries a model, and its live box (`objectAabb`; None for a chain-only relay).
#[derive(Clone, Debug, PartialEq)]
pub struct EnvObject {
    pub key: String,
    pub kind: String,
    pub special: bool,
    pub model: bool,
    pub aabb: Option<Aabb>,
}

/// `hasMeshCollider(o)`: the action objects DFU gives a MeshCollider (a placed model carrying a record).
pub fn has_mesh_collider(o: &EnvObject) -> bool {
    o.kind == "action" || (o.kind == "door" && o.special) || ((o.kind == "relay" || o.kind == "effect") && o.model)
}

/// The world the swing's ray meets: the host's action system and collider.
pub trait EnvWorld {
    /// `actions.objects.values()`, in the map's order.
    fn objects(&self) -> &[EnvObject];
    /// `collider.raycastHit(eye, dir, max)`: None when the collider has none; Some(the key of the first surface).
    fn raycast_hit(&self, eye: [f64; 3], dir: [f64; 3], max: f64) -> Option<Option<String>>;
    /// `collider.raycast(eye, dir, max)`: the wall's distance, not finite for none.
    fn raycast(&self, eye: [f64; 3], dir: [f64; 3], max: f64) -> f64;
    /// `actions.receive(o, 'Attack')`.
    fn receive_attack(&mut self, key: &str);
    /// `actions.attemptBash(o, roll)`.
    fn attempt_bash(&mut self, key: &str, roll: f64);
}

/// `envAttack(actions, collider, eye, lookDir, rolls)`: WeaponEnvDamage's swing ray. The nearest action object within
/// reach, walls occluding, gets Receive(Attack); a door is then bashed and takes the swing (true).
pub fn env_attack(w: &mut dyn EnvWorld, eye: [f64; 3], dir: [f64; 3], roll: &mut dyn FnMut() -> f64) -> bool {
    let mut best: Option<usize> = None;
    let mut best_d = f64::INFINITY;
    let mut first: Option<Option<Option<String>>> = None;
    for (i, o) in w.objects().iter().enumerate() {
        let Some(b) = &o.aabb else { continue };
        let Some(d) = ray_aabb(eye, dir, b) else { continue };
        if d > WEAPON_REACH || d >= best_d {
            continue;
        }
        if has_mesh_collider(o) {
            let hit = first.get_or_insert_with(|| w.raycast_hit(eye, dir, RAY_DISTANCE));
            if let Some(Some(k)) = hit {
                if *k != o.key && w.objects().iter().any(|x| x.key == *k) {
                    continue;
                }
            }
        }
        let wall = w.raycast(eye, dir, d - 0.05);
        if wall.is_finite() && wall < d - 0.05 {
            continue;
        }
        best = Some(i);
        best_d = d;
    }
    let Some(i) = best else { return false };
    let (key, door) = {
        let o = &w.objects()[i];
        (o.key.clone(), o.kind == "door")
    };
    w.receive_attack(&key);
    if door {
        w.attempt_bash(&key, roll());
        return true;
    }
    false
}

/// What the empty-quiver guard does this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowGuard {
    /// Nothing: drawn with ammunition, sheathed already, or not a ranged weapon.
    Keep,
    /// A blade-and-gun pair's gun ran dry: say the line once, put nothing away.
    SayDry,
    /// Sheathe the weapon and say the line (`youHaveNoArrows` for a bow, else no pellets).
    Sheathe { bow: bool },
}

/// `bowArrowGuard()`: an unsheathed ranged weapon with no ammunition sheathes with the classic line. A mixed pair's
/// gun only says it, once as it runs dry: `dry_said` is the rig's `_dryGunSaid`, updated here.
pub fn bow_arrow_guard(
    sheathed: bool,
    mixed_pair: bool,
    gun_has_ammo: bool,
    weapon_type: i64,
    has_ammo: bool,
    dry_said: &mut bool,
) -> ArrowGuard {
    if sheathed {
        return ArrowGuard::Keep;
    }
    if mixed_pair {
        let dry = !gun_has_ammo;
        let say = dry && !*dry_said;
        *dry_said = dry;
        return if say { ArrowGuard::SayDry } else { ArrowGuard::Keep };
    }
    *dry_said = false;
    if !(weapon_type == BOW || is_gun_type(weapon_type)) || has_ammo {
        return ArrowGuard::Keep;
    }
    ArrowGuard::Sheathe { bow: weapon_type == BOW }
}

/// The sound the sheathe flip plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawSound {
    /// No draw clip: a sheathe, a bare hand, or the werecreature's claws.
    Silent,
    /// The Thunderlock's breech coming home.
    GunClose,
    /// GetEquipSound's clip for the weapon, DrawWeapon when it has none.
    Equip,
}

/// `rawToggleSheath()` over `PlayerWeapon.toggleSheath()`: the new sheathed state and the clip it plays. The draw clip
/// plays only on the unsheathe of a real weapon (not a bare hand); the claws draw silently.
pub fn toggle_sheath(sheathed: bool, weapon_type: i64, claws: bool, thunderlock: bool) -> (bool, DrawSound) {
    let now = !sheathed;
    let drew = !now && weapon_type != MELEE && weapon_type != NONE;
    let sound = if !drew || claws {
        DrawSound::Silent
    } else if thunderlock {
        DrawSound::GunClose
    } else {
        DrawSound::Equip
    };
    (now, sound)
}

/// `pelletsOwed()`: no Pistolet pull while every pellet the pack holds is owed to a shot still to land.
pub fn pellets_owed(pistols: bool, ammo: f64, shots_due: f64, held_hit: bool) -> bool {
    pistols && ammo <= shots_due + if held_hit { 1.0 } else { 0.0 }
}

/// A screen rect (top-left x, y, width, height).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// What drawThunderlock parks for the shot: the rect it drew at, the canvas, the art's muzzle point (fractions of the
/// rect, y from the top), the handedness mirror, the world strip (`viewport`, normalized bottom-left) and its aspect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub rect: Rect,
    pub canvas_w: f64,
    pub canvas_h: f64,
    pub muzzle: (f64, f64),
    pub flip: bool,
    pub viewport: Option<Rect>,
    pub aspect: Option<f64>,
}

/// `muzzleRay(drawn, fovRad, forward)`: the muzzle's pixel as a camera-space offset (right, up, forward), so the shot
/// leaves the drawn barrel at any FOV, aspect and docked HUD. None for anything missing.
pub fn muzzle_ray(drawn: Option<&Drawn>, fov_rad: f64, forward: f64) -> Option<[f64; 3]> {
    let d = drawn?;
    if !(d.canvas_w > 0.0) || !(d.canvas_h > 0.0) || !(fov_rad > 0.0) {
        return None;
    }
    let fx = if d.flip { 1.0 - d.muzzle.0 } else { d.muzzle.0 };
    let px = d.rect.x + fx * d.rect.w;
    let py = d.rect.y + d.muzzle.1 * d.rect.h;
    // src/player/tapRay.js worldRectPx: the normalized bottom-left strip in top-left canvas pixels
    let r = match d.viewport {
        None => Rect { x: 0.0, y: 0.0, w: d.canvas_w, h: d.canvas_h },
        Some(v) => {
            Rect { x: v.x * d.canvas_w, y: (1.0 - v.y - v.h) * d.canvas_h, w: v.w * d.canvas_w, h: v.h * d.canvas_h }
        }
    };
    if !(r.w > 0.0) || !(r.h > 0.0) {
        return None;
    }
    let tan_y = jsmath::tan(fov_rad / 2.0);
    let tan_x = tan_y * d.aspect.filter(|a| *a > 0.0).unwrap_or(r.w / r.h);
    Some([
        (((px - r.x) / r.w) * 2.0 - 1.0) * tan_x * forward,
        (1.0 - ((py - r.y) / r.h) * 2.0) * tan_y * forward,
        forward,
    ])
}

/// `climbLowerStep(lower, climbing, dt)`: one frame of the climb's lowering, snapped home within half a percent.
pub fn climb_lower_step(lower: f64, climbing: bool, dt: f64) -> f64 {
    let target = if climbing { 1.0 } else { 0.0 };
    let tau = if climbing { CLIMB_LOWER_TAU_DOWN } else { CLIMB_LOWER_TAU_UP };
    let next = lower + (target - lower) * (1.0 - jsmath::exp(-jsmath::max(0.0, dt) / tau));
    if (target - next).abs() < 0.005 {
        target
    } else {
        next
    }
}

/// `climbDrop(lower, height)`: the sprite's drop in pixels, a smoothstep of the lowering over the screen's height.
pub fn climb_drop(lower: f64, height: f64) -> f64 {
    let s = jsmath::min(1.0, jsmath::max(0.0, lower));
    if s > 0.0 {
        // Math.round
        (s * s * (3.0 - 2.0 * s) * height + 0.5).floor()
    } else {
        0.0
    }
}

/// `techniqueDipRect(rect, dip, screenH)`'s new y (`climbLowerRect` is `y + climb_drop(lower, h)`).
pub fn technique_dip_y(y: f64, dip: f64, screen_h: f64) -> f64 {
    y + dip * screen_h
}
