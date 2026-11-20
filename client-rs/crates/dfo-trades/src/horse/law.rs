//! Horse Cart and Cargo's law (src/systems/horse/horseCartLaw.js), the part the travel crate does not hold: the
//! enums and constants, the vector helpers the mod reads, the scene/world conversions, the save record and its
//! normalisation, the persistence resolutions, the predicates, the activation decisions and the plaque's rows, the
//! text, the ground pick. The horse's billboard and the wheels' arithmetic are `dfo-hosts::cart`'s; the cargo tier,
//! the name, the follow distance and the fast-travel modes are `dfo_travel::wagon`'s.

use dfo_motor::jsmath::{hypot, sqrt};
use dfo_travel::js::{self, JsMath};
use dfo_travel::v8math::acos;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use dfo_travel::wagon::{horse_mode, normalize_horse_name as travel_normalize_name, wagon_mode};

pub type V3 = [f64; 3];

/// The transports by the port's names.
pub mod transport {
    pub const FOOT: &str = "Foot";
    pub const HORSE: &str = "Horse";
    pub const CART: &str = "Cart";
    pub const SHIP: &str = "Ship";
}
/// WagonInteriorAccessMode.
pub mod interior_access {
    pub const NONE: i64 = 0;
    pub const BUILDING: i64 = 1;
    pub const DUNGEON: i64 = 2;
}
/// LastMountMode.
pub mod last_mount {
    pub const NONE: i64 = 0;
    pub const HORSE: i64 = 1;
    pub const CART: i64 = 2;
}
/// HorseCartStorageContext.
pub mod storage_context {
    pub const NORMAL_INVENTORY: i64 = 0;
    pub const TRADE: i64 = 1;
    pub const DUNGEON_EXIT_SELECTION: i64 = 2;
}
/// HorseActivationDecision.
pub mod horse_activation {
    pub const NONE: i64 = 0;
    pub const RIDE: i64 = 1;
    pub const FOLLOW: i64 = 2;
    pub const WAIT: i64 = 3;
    pub const FOLLOW_HITCHED_TEAM: i64 = 4;
    pub const MOUNT_HITCHED_TEAM: i64 = 5;
}
/// DFU's activate modes by the port's words.
pub mod activate_mode {
    pub const STEAL: &str = "steal";
    pub const GRAB: &str = "grab";
    pub const INFO: &str = "info";
    pub const TALK: &str = "dialogue";
}

pub const MATHF_EPSILON: f64 = 1.401298e-45;
pub const WAGON_MODEL_ID: i64 = 41214;
pub const HORSE_NAME_MAX: usize = 31;
pub const WAGON_FOLLOW_DISTANCE: f64 = 2.5;
pub const DEPLOY_CLEARANCE: f64 = 1.0;
pub const SAMPLE_DISTANCE: f64 = 0.08;
pub const RETAINED_TRAIL_DISTANCE: f64 = 7.0;
pub const TELEPORT_DISTANCE: f64 = 20.0;
pub const MAXIMUM_VISUAL_DISTANCE: f64 = 30.0;
pub const GROUND_RAY_HEIGHT: f64 = 8.0;
pub const GROUND_RAY_DISTANCE: f64 = 40.0;
pub const NORMAL_GROUND_OFFSET: f64 = 1.0;
pub const POSITION_SMOOTHING_RATE: f64 = 12.0;
pub const ROTATION_SMOOTHING_RATE: f64 = 10.0;
pub const DEPLOYED_SPAWN_RETRY_SECONDS: f64 = 2.0;
pub const HORSE_MENU_MOUNT_DISTANCE: f64 = 3.5;
pub const HORSE_WAGON_HITCH_DISTANCE: f64 = 3.5;
pub const FOLLOWING_TEAM_EMERGENCY_SEPARATION: f64 = 15.0;
pub const WAGON_INVENTORY_DISTANCE: f64 = 5.0;
pub const DEFAULT_INTERIOR_ACCESS_DISTANCE: f64 = 50.0;
pub const MIN_INTERIOR_ACCESS_DISTANCE: f64 = 10.0;
pub const MAX_INTERIOR_ACCESS_DISTANCE: f64 = 100.0;
pub const HORSE_DISMOUNT_REAR_OFFSET: f64 = 1.0;
pub const HITCHED_HORSE_LOCAL_X: f64 = 0.0;
pub const HITCHED_HORSE_LOCAL_Z: f64 = 3.1;
pub const LEGACY_LOOSE_HORSE_LOCAL_X: f64 = 3.0;
pub const LEGACY_LOOSE_HORSE_LOCAL_Z: f64 = 0.0;
pub const ACTIVATION_REACH: f64 = 3.2;
pub const DUNGEON_DOOR_USABLE_RADIUS: f64 = 3.7;
pub const WAGON_SAVE_VERSION: i64 = 7;
pub const TOO_FAR_SECONDS: f64 = 1.5;
pub const STATIONARY_PROBE_HEIGHT: f64 = 1000.0;
pub const STATIONARY_PROBE_DISTANCE: f64 = 3000.0;
pub const GROUND_RETRY_SECONDS: f64 = 1.0;
pub const POSE_POSITION_TOLERANCE_SQ: f64 = 1e-4;
pub const POSE_ANGLE_TOLERANCE_DEG: f64 = 0.1;
pub const HORSE_BOX_CENTER: V3 = [0.0, 1.1, 0.0];
pub const HORSE_BOX_SIZE: V3 = [1.1, 2.2, 2.6];
pub const V_FORWARD: V3 = [0.0, 0.0, 1.0];
pub const V_ZERO: V3 = [0.0, 0.0, 0.0];

// ---- vectors ----

pub fn vsqr(v: V3) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}
pub fn vnorm(v: V3) -> V3 {
    let l = sqrt(vsqr(v));
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}
pub fn vsub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn vadd(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn vscale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn vdot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn vlerp(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn vdist(a: V3, b: V3) -> f64 {
    hypot(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}
/// GetHorizontalForward: the forward on the ground plane, +Z when it has no length.
pub fn horizontal_forward(v: V3) -> V3 {
    let p = [v[0], 0.0, v[2]];
    if vsqr(p) <= MATHF_EPSILON {
        V_FORWARD
    } else {
        vnorm(p)
    }
}
/// GetHorizontalRight: (f.z, 0, -f.x).
pub fn horizontal_right(forward: V3) -> V3 {
    let f = horizontal_forward(forward);
    [f[2], 0.0, -f[0]]
}
pub fn horizontal_distance(a: V3, b: V3) -> f64 {
    sqrt((a[0] - b[0]) * (a[0] - b[0]) + (a[2] - b[2]) * (a[2] - b[2]))
}
/// IsWithinHorizontalDistance: a negative or NaN maximum is never within; nor a NaN distance.
pub fn is_within_horizontal_distance(a: V3, b: V3, max: f64) -> bool {
    if !(max >= 0.0) {
        return false;
    }
    let d = horizontal_distance(a, b);
    !(d > max) && d.is_finite()
}
/// NormalizeHeading: NaN or Infinity in x or z, or no length, reads +Z.
pub fn normalize_heading(h: V3) -> V3 {
    if !h[0].is_finite() || !h[2].is_finite() || vsqr(h) <= MATHF_EPSILON {
        return V_FORWARD;
    }
    vnorm(h)
}
/// Vector3.Angle in degrees.
pub fn angle_between(a: V3, b: V3) -> f64 {
    let d = sqrt(vsqr(a) * vsqr(b));
    if !(d > 1e-15) {
        return 0.0;
    }
    (acos((-1.0_f64).js_max(1.0_f64.js_min(vdot(a, b) / d))) * 180.0) / std::f64::consts::PI
}

// ---- scene and world ----

/// CastWorldCoordinate: NaN refused; beyond int32 saturated; else truncated toward zero.
pub fn cast_world_coordinate(v: f64) -> Option<f64> {
    if v.is_nan() {
        return None;
    }
    Some(if v > 2_147_483_647.0 {
        2_147_483_647.0
    } else if v < -2_147_483_648.0 {
        -2_147_483_648.0
    } else {
        v.trunc()
    })
}
fn ratio_ok(r: f64) -> bool {
    r > 0.0 && r.is_finite()
}
/// ConvertSceneToWorld: None where the JS throws (a bad ratio, a NaN coordinate).
pub fn scene_to_world(scene: V3, player_scene: V3, player_wx: f64, player_wz: f64, ratio: f64) -> Option<[f64; 2]> {
    if !ratio_ok(ratio) {
        return None;
    }
    let dx = (scene[0] - player_scene[0]) * ratio;
    let dz = (scene[2] - player_scene[2]) * ratio;
    Some([cast_world_coordinate(player_wx + dx)?, cast_world_coordinate(player_wz + dz)?])
}
/// ConvertWorldToScene: the scene's x and z.
pub fn world_to_scene(
    wx: f64,
    wz: f64,
    player_wx: f64,
    player_wz: f64,
    player_scene: V3,
    ratio: f64,
) -> Option<[f64; 2]> {
    if !ratio_ok(ratio) {
        return None;
    }
    Some([player_scene[0] + (wx - player_wx) / ratio, player_scene[2] + (wz - player_wz) / ratio])
}
/// ApplyLocalOffsetToWorld: a local (right, forward) offset in metres laid on native coordinates.
pub fn apply_local_offset_to_world(ox: f64, oz: f64, forward: V3, lx: f64, lz: f64, ratio: f64) -> Option<[f64; 2]> {
    let f = horizontal_forward(forward);
    let r = horizontal_right(f);
    let off = [r[0] * lx + f[0] * lz, 0.0, r[2] * lx + f[2] * lz];
    Some([cast_world_coordinate(ox + off[0] * ratio)?, cast_world_coordinate(oz + off[2] * ratio)?])
}

// ---- the save record ----

pub const HCC_VENDOR: &str = "horse-cart-and-cargo";

/// WagonSaveData, and the port's two stabled words.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SaveData {
    pub version: f64,
    pub mode: i64,
    pub world_x: f64,
    pub world_z: f64,
    pub heading_x: f64,
    pub heading_z: f64,
    pub horse_mode: i64,
    pub horse_world_x: f64,
    pub horse_world_z: f64,
    pub horse_heading_x: f64,
    pub horse_heading_z: f64,
    pub interior_access_mode: i64,
    pub interior_access_id: f64,
    pub horse_name: String,
    pub last_mount: i64,
    pub wagon_stabled: bool,
    pub horse_stabled: bool,
}
impl Default for SaveData {
    fn default() -> Self {
        SaveData {
            version: WAGON_SAVE_VERSION as f64,
            mode: wagon_mode::NONE,
            world_x: 0.0,
            world_z: 0.0,
            heading_x: 0.0,
            heading_z: 1.0,
            horse_mode: horse_mode::NONE,
            horse_world_x: 0.0,
            horse_world_z: 0.0,
            horse_heading_x: 0.0,
            horse_heading_z: 1.0,
            interior_access_mode: interior_access::NONE,
            interior_access_id: 0.0,
            horse_name: String::new(),
            last_mount: last_mount::NONE,
            wagon_stabled: false,
            horse_stabled: false,
        }
    }
}

/// NormalizeHorseName: a non-string reads ""; trimmed; at most 31 UTF-16 units.
pub fn normalize_horse_name(s: &Value) -> String {
    match s {
        Value::String(s) => travel_normalize_name(s),
        _ => String::new(),
    }
}
/// ResolveHorseNameInput: an empty entry keeps the current name.
pub fn resolve_horse_name_input(current: &Value, input: &Value) -> String {
    let n = normalize_horse_name(input);
    if n.is_empty() {
        normalize_horse_name(current)
    } else {
        n
    }
}
/// ReconcileHorseNameOwnership: no horse, no name.
pub fn reconcile_horse_name_ownership(name: &Value, has_horse: bool) -> String {
    if has_horse {
        normalize_horse_name(name)
    } else {
        String::new()
    }
}

/// JS ToNumber of a JSON value (an object or array: NaN).
pub fn to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
/// `Number(v) || 0`.
fn or_zero(v: &Value) -> f64 {
    let x = to_number(v);
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
/// isEnumValue: an integer among 0..=max.
fn enum_in(v: &Value, max: i64) -> Option<i64> {
    let x = v.as_f64()?;
    (js::is_integer(x) && x >= 0.0 && x <= max as f64).then_some(x as i64)
}
/// `Number.isFinite(v) ? Math.trunc(v) : 0`.
fn whole(v: &Value) -> f64 {
    v.as_f64().filter(|x| x.is_finite()).map_or(0.0, f64::trunc)
}

/// NormalizeSaveData: a loaded record (any JSON, or None) made whole - unknown enums to None, the headings unit, the
/// version 1 and 2 migrations, the interior access dropped unless the wagon is out, a following wagon with no hitched
/// horse read as deployed. `ratio` is the scene's map ratio (the version 2 offset). None where the JS throws.
pub fn normalize_save_data(source: Option<&Value>, ratio: f64) -> Option<SaveData> {
    let base = serde_json::to_value(SaveData::default()).unwrap_or(Value::Null);
    // copySaveData: every field the record holds (null too), else the default's
    let field =
        |k: &str| -> Value { source.and_then(|s| s.get(k)).or_else(|| base.get(k)).cloned().unwrap_or(Value::Null) };
    let mut d = SaveData::default();
    let version = field("Version");
    d.horse_name = normalize_horse_name(&field("HorseName"));
    d.mode = enum_in(&field("Mode"), 3).unwrap_or(wagon_mode::NONE);
    d.horse_mode = enum_in(&field("HorseMode"), 4).unwrap_or(horse_mode::NONE);
    d.last_mount = enum_in(&field("LastMount"), 2).unwrap_or(last_mount::NONE);
    let mut access_id = field("InteriorAccessId");
    match enum_in(&field("InteriorAccessMode"), 2) {
        Some(m) => d.interior_access_mode = m,
        None => {
            d.interior_access_mode = interior_access::NONE;
            access_id = Value::from(0);
        }
    }
    let heading = normalize_heading([or_zero(&field("HeadingX")), 0.0, or_zero(&field("HeadingZ"))]);
    d.heading_x = heading[0];
    d.heading_z = heading[2];
    let world_x = field("WorldX");
    let world_z = field("WorldZ");
    let mut horse_x = field("HorseWorldX");
    let mut horse_z = field("HorseWorldZ");
    let mut hhx = field("HorseHeadingX");
    let mut hhz = field("HorseHeadingZ");
    if !(to_number(&version) >= 2.0) {
        d.horse_mode =
            if d.mode == wagon_mode::DEPLOYED { horse_mode::HITCHED_TO_WAGON } else { horse_mode::WITH_PLAYER };
    } else if version.as_f64() == Some(2.0) {
        if d.horse_mode == horse_mode::LOOSE_STATIONARY {
            let [hx, hz] = apply_local_offset_to_world(
                f64::from(js::to_int32(to_number(&world_x))),
                f64::from(js::to_int32(to_number(&world_z))),
                heading,
                LEGACY_LOOSE_HORSE_LOCAL_X,
                LEGACY_LOOSE_HORSE_LOCAL_Z,
                ratio,
            )?;
            horse_x = Value::from(hx);
            horse_z = Value::from(hz);
            hhx = Value::from(heading[0]);
            hhz = Value::from(heading[2]);
        } else if d.mode != wagon_mode::DEPLOYED {
            d.horse_mode = horse_mode::WITH_PLAYER;
        }
    }
    let hh = normalize_heading([or_zero(&hhx), 0.0, or_zero(&hhz)]);
    d.horse_heading_x = hh[0];
    d.horse_heading_z = hh[2];
    if d.mode != wagon_mode::DEPLOYED && d.mode != wagon_mode::FOLLOWING_PLAYER {
        d.interior_access_mode = interior_access::NONE;
        access_id = Value::from(0);
    }
    if d.mode == wagon_mode::FOLLOWING_PLAYER && d.horse_mode != horse_mode::HITCHED_TO_WAGON {
        d.mode = wagon_mode::DEPLOYED;
    }
    d.world_x = whole(&world_x);
    d.world_z = whole(&world_z);
    d.horse_world_x = whole(&horse_x);
    d.horse_world_z = whole(&horse_z);
    d.interior_access_id = whole(&access_id);
    d.wagon_stabled = field("WagonStabled") == Value::Bool(true);
    d.horse_stabled = field("HorseStabled") == Value::Bool(true);
    d.version = WAGON_SAVE_VERSION as f64;
    Some(d)
}

// ---- the persistence resolutions and the predicates ----

/// A persistence resolution: the two modes, the transport, and whether to say a horse is needed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Resolution {
    pub wagon_mode: i64,
    pub horse_mode: i64,
    pub transport_mode: String,
    pub requires_horse_message: bool,
}
/// ResolvePersistenceDisabledState.
pub fn resolve_persistence_disabled_state(mode: &str, has_cart: bool, has_horse: bool) -> Resolution {
    let m = if (mode == transport::HORSE && !has_horse) || (mode == transport::CART && !has_cart) {
        transport::FOOT
    } else {
        mode
    };
    Resolution {
        wagon_mode: if has_cart { wagon_mode::WITH_PLAYER } else { wagon_mode::NONE },
        horse_mode: if has_horse { horse_mode::WITH_PLAYER } else { horse_mode::NONE },
        transport_mode: m.into(),
        requires_horse_message: false,
    }
}
/// ResolvePersistenceEnabledState.
pub fn resolve_persistence_enabled_state(mode: &str, has_cart: bool, has_horse: bool) -> Resolution {
    let mut r = Resolution {
        wagon_mode: if has_cart { wagon_mode::WITH_PLAYER } else { wagon_mode::NONE },
        horse_mode: if has_horse { horse_mode::WITH_PLAYER } else { horse_mode::NONE },
        transport_mode: mode.into(),
        requires_horse_message: false,
    };
    if mode == transport::HORSE && !has_horse {
        r.transport_mode = transport::FOOT.into();
    } else if mode == transport::CART {
        if !has_cart {
            r.transport_mode = transport::FOOT.into();
        } else if has_horse {
            r.horse_mode = horse_mode::HITCHED_TO_WAGON;
        } else {
            r.transport_mode = transport::FOOT.into();
            r.requires_horse_message = true;
        }
    }
    r
}
pub fn is_wagon_inventory_accessible(persistence: bool, has_cart: bool, reachable: bool) -> bool {
    has_cart && (!persistence || reachable)
}
pub fn is_dungeon_exit_wagon_access_allowed(persistence: bool, has_cart: bool, inside: bool, entrance: bool) -> bool {
    has_cart && inside && (!persistence || entrance)
}
pub fn interior_access_requires_map_pixel_match(m: i64) -> bool {
    m == interior_access::BUILDING
}
/// IsUsableDungeonEntranceDoorPosition: a finite door within 3.7 m.
pub fn is_usable_dungeon_entrance_door_position(player: V3, door: Option<V3>) -> bool {
    match door {
        Some(d) if d.iter().all(|x| x.is_finite()) => horizontal_distance(player, d) <= DUNGEON_DOOR_USABLE_RADIUS,
        _ => false,
    }
}
pub fn is_hitched_team_following(wm: i64, hm: i64) -> bool {
    wm == wagon_mode::FOLLOWING_PLAYER && hm == horse_mode::HITCHED_TO_WAGON
}
pub fn is_autonomous_horse_following(wm: i64, hm: i64) -> bool {
    hm == horse_mode::FOLLOWING_PLAYER || is_hitched_team_following(wm, hm)
}
pub fn is_direct_hitched_team_mount(wm: i64, hm: i64, owns_cart: bool) -> bool {
    owns_cart
        && (wm == wagon_mode::DEPLOYED || wm == wagon_mode::FOLLOWING_PLAYER)
        && hm == horse_mode::HITCHED_TO_WAGON
}
/// IsPhysicalTeamWithinMountDistances: 5 m to the wagon, 3.5 m to the horse, the horse 3.5 m from the wagon;
/// `nearest` the wagon's point nearest a point (a wagon longer than the mod's), else its one point.
pub fn is_physical_team_within_mount_distances(
    player: V3,
    wagon: V3,
    horse: V3,
    nearest: Option<&dyn Fn(V3) -> V3>,
) -> bool {
    let near = |p: V3| nearest.map_or(wagon, |f| f(p));
    is_within_horizontal_distance(player, near(player), WAGON_INVENTORY_DISTANCE)
        && is_within_horizontal_distance(player, horse, HORSE_MENU_MOUNT_DISTANCE)
        && is_within_horizontal_distance(horse, near(horse), HORSE_WAGON_HITCH_DISTANCE)
}
/// IsPhysicalTransportStateValid.
pub fn is_physical_transport_state_valid(has_cart: bool, has_horse: bool, wm: i64, hm: i64, t: &str) -> bool {
    if wm == wagon_mode::FOLLOWING_PLAYER {
        return has_cart && has_horse && hm == horse_mode::HITCHED_TO_WAGON && t == transport::FOOT;
    }
    if !has_horse {
        return hm == horse_mode::NONE && t != transport::HORSE && t != transport::CART;
    }
    if hm == horse_mode::NONE {
        return false;
    }
    if hm == horse_mode::HITCHED_TO_WAGON
        && (!has_cart || ![wagon_mode::WITH_PLAYER, wagon_mode::DEPLOYED, wagon_mode::FOLLOWING_PLAYER].contains(&wm))
    {
        return false;
    }
    if t == transport::CART {
        return has_cart && has_horse && wm == wagon_mode::WITH_PLAYER && hm == horse_mode::HITCHED_TO_WAGON;
    }
    if t == transport::HORSE {
        return has_horse && hm == horse_mode::WITH_PLAYER;
    }
    true
}
pub fn can_refresh_direct_cart_transport(mode: &str, has_cart: bool, has_horse: bool, wm: i64, hm: i64) -> bool {
    mode == transport::CART
        && has_cart
        && has_horse
        && wm == wagon_mode::WITH_PLAYER
        && hm == horse_mode::HITCHED_TO_WAGON
}
/// ResolveQuickMountMode: the last mount when still owned, else the horse, else the cart.
pub fn resolve_quick_mount_mode(last: i64, has_horse: bool, has_cart: bool) -> &'static str {
    if last == last_mount::CART && has_cart {
        transport::CART
    } else if has_horse {
        transport::HORSE
    } else if has_cart {
        transport::CART
    } else {
        transport::FOOT
    }
}
/// ResolveHorseActivation: Talk commands the horse; any other mode rides (or mounts the team).
pub fn resolve_horse_activation(wm: i64, hm: i64, owns_cart: bool, talk: bool) -> i64 {
    use horse_activation as a;
    if talk {
        if hm == horse_mode::LOOSE_STATIONARY {
            return a::FOLLOW;
        }
        if hm == horse_mode::FOLLOWING_PLAYER || is_hitched_team_following(wm, hm) {
            return a::WAIT;
        }
        if is_direct_hitched_team_mount(wm, hm, owns_cart) {
            return a::FOLLOW_HITCHED_TEAM;
        }
        return a::NONE;
    }
    if is_direct_hitched_team_mount(wm, hm, owns_cart) {
        a::MOUNT_HITCHED_TEAM
    } else {
        a::RIDE
    }
}
/// The plaque rows' words.
pub mod action_text {
    pub const RIDE: &str = "Ride";
    pub const DRIVE: &str = "Drive the wagon";
    pub const HITCH: &str = "Hitch up";
    pub const OPEN_WAGON: &str = "Open the wagon";
    pub const FOLLOW: &str = "Follow me";
    pub const FOLLOW_TEAM: &str = "Follow me with the wagon";
    pub const WAIT: &str = "Wait here";
    pub const NAME: &str = "Name";
}
/// A plaque row: the activate mode its press runs, and its label.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionRow {
    pub id: &'static str,
    pub label: &'static str,
}
/// hccActionRows: what the plaque lists over my horse ('horse'), a parked wagon ('deployedWagon') or a following one.
pub fn hcc_action_rows(target: &str, wm: i64, hm: i64, owns_cart: bool) -> Vec<ActionRow> {
    use action_text as t;
    use activate_mode as m;
    let row = |id, label| ActionRow { id, label };
    match target {
        "deployedWagon" => vec![
            row(m::GRAB, if hm == horse_mode::HITCHED_TO_WAGON { t::DRIVE } else { t::HITCH }),
            row(m::STEAL, t::OPEN_WAGON),
        ],
        "followingWagon" => vec![row(m::GRAB, t::DRIVE), row(m::STEAL, t::OPEN_WAGON)],
        "horse" => {
            let ride = resolve_horse_activation(wm, hm, owns_cart, false);
            let mut rows =
                vec![row(m::GRAB, if ride == horse_activation::MOUNT_HITCHED_TEAM { t::DRIVE } else { t::RIDE })];
            let cmd = match resolve_horse_activation(wm, hm, owns_cart, true) {
                horse_activation::FOLLOW => Some(t::FOLLOW),
                horse_activation::FOLLOW_HITCHED_TEAM => Some(t::FOLLOW_TEAM),
                horse_activation::WAIT => Some(t::WAIT),
                _ => None,
            };
            if let Some(c) = cmd {
                rows.push(row(m::TALK, c));
            }
            rows.push(row(m::INFO, t::NAME));
            rows
        }
        _ => Vec::new(),
    }
}
pub fn is_horse_command_mode(m: &str) -> bool {
    m == activate_mode::TALK
}
pub fn is_horse_naming_mode(m: &str) -> bool {
    m == activate_mode::INFO
}
/// ResolveInteriorEntryMode: the mode the player goes through a door in.
pub fn resolve_interior_entry_mode(
    mode: &str,
    has_observed: bool,
    previous: &str,
    wagon_with_player: bool,
    has_cart: bool,
    has_horse: bool,
    hm: i64,
) -> String {
    let resolved = if mode != transport::FOOT {
        mode
    } else if has_observed {
        previous
    } else {
        transport::FOOT
    };
    if wagon_with_player && has_cart && has_horse && (resolved == transport::CART || hm == horse_mode::HITCHED_TO_WAGON)
    {
        return transport::CART.into();
    }
    resolved.into()
}
pub fn is_cart_interior_deployment(pending: bool, entry: &str) -> bool {
    pending && entry == transport::CART
}
pub fn should_deploy_independent_horse_for_interior(pending: bool, entry: &str, hm: i64, has_horse: bool) -> bool {
    has_horse && hm == horse_mode::WITH_PLAYER && !is_cart_interior_deployment(pending, entry)
}
pub fn should_reconcile_after_travel_options(was: bool, is: bool, persistence: bool, wm: i64, hm: i64) -> bool {
    was && !is && persistence && dfo_travel::wagon::horse_travels_with_fast_travel(wm, hm, true)
}
pub fn should_migrate_legacy_save_file(legacy: bool, canonical: bool) -> bool {
    legacy && !canonical
}
/// `Number(v) || 0` clamped to 10..100.
pub fn clamp_interior_wagon_access_distance(v: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    MIN_INTERIOR_ACCESS_DISTANCE.js_max(MAX_INTERIOR_ACCESS_DISTANCE.js_min(v))
}
pub fn is_within_interior_entrance_distance(distance: f64, configured: f64) -> bool {
    !(distance > clamp_interior_wagon_access_distance(configured)) && !distance.is_nan()
}

// ---- text ----

pub fn format_horse_subject(name: &Value, sentence_start: bool) -> String {
    let n = normalize_horse_name(name);
    if !n.is_empty() {
        n
    } else if sentence_start {
        "Your horse".into()
    } else {
        "your horse".into()
    }
}
pub fn format_horse_and_wagon_subject(name: &Value, sentence_start: bool) -> String {
    let n = normalize_horse_name(name);
    if !n.is_empty() {
        format!("{n} and your wagon")
    } else if sentence_start {
        "Your horse and wagon".into()
    } else {
        "your horse and wagon".into()
    }
}
/// HorseTargetLabel: the tooltip over the horse.
pub fn horse_target_label(name: &Value) -> String {
    let n = normalize_horse_name(name);
    if n.is_empty() {
        "Horse".into()
    } else {
        n
    }
}

// ---- the ground pick ----

/// A ray's hit: where, how far along, the surface's normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub point: V3,
    pub distance: f64,
    pub normal: Option<V3>,
}
/// GroundSurfaceSelection.IsPreferred: the hit nearest the origin's height; within a millimetre, the shorter ray.
pub fn is_preferred_ground(origin_y: f64, y: f64, dist: f64, has_best: bool, best_y: f64, best_dist: f64) -> bool {
    if !has_best {
        return true;
    }
    let dc = (y - origin_y).abs();
    let db = (best_y - origin_y).abs();
    if dc < db - 0.001 {
        return true;
    }
    if (dc - db).abs() <= 0.001 {
        return dist < best_dist;
    }
    false
}
/// pickGround: the preferred hit for `reference_y`, or None.
pub fn pick_ground(hits: &[Hit], reference_y: f64) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    for h in hits {
        let (by, bd) = best.map_or((0.0, f64::INFINITY), |b| (b.point[1], b.distance));
        if is_preferred_ground(reference_y, h.point[1], h.distance, best.is_some(), by, bd) {
            best = Some(*h);
        }
    }
    best
}
