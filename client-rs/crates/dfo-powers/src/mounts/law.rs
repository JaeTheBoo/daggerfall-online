//! Horse Cart and Cargo's law (src/systems/horse/horseCartLaw.js): the enums and constants, the vector helpers, the
//! scene/world conversions, the save record and its normalisation, the persistence resolutions, the availability and
//! activation decisions, the interior-entry law, the text and the ground pick.
//!
//! Already ported elsewhere and not repeated here: the travel predicates, the follow-distance clamp and the cargo
//! tiers (dfo-travel `wagon`), and the horse billboard's and the wheels' arithmetic (dfo-hosts `cart`).

use dfo_motor::jsmath::{hypot, max, min};
use dfo_motor::ride::TransportMode;
use dfo_travel::v8math::acos;
use serde::Serialize;
use serde_json::Value;

use crate::js;

/// A point or direction `[x, y, z]`, Unity's frame.
pub type V3 = [f64; 3];

/// WagonLocationMode.
pub mod wagon_mode {
    pub const NONE: i64 = 0;
    pub const WITH_PLAYER: i64 = 1;
    pub const DEPLOYED: i64 = 2;
    pub const FOLLOWING_PLAYER: i64 = 3;
    pub const ALL: [i64; 4] = [NONE, WITH_PLAYER, DEPLOYED, FOLLOWING_PLAYER];
}
/// HorseMode.
pub mod horse_mode {
    pub const HITCHED_TO_WAGON: i64 = 0;
    pub const LOOSE_STATIONARY: i64 = 1;
    pub const WITH_PLAYER: i64 = 2;
    pub const NONE: i64 = 3;
    pub const FOLLOWING_PLAYER: i64 = 4;
    pub const ALL: [i64; 5] = [HITCHED_TO_WAGON, LOOSE_STATIONARY, WITH_PLAYER, NONE, FOLLOWING_PLAYER];
}
/// WagonInteriorAccessMode.
pub mod interior_access {
    pub const NONE: i64 = 0;
    pub const BUILDING: i64 = 1;
    pub const DUNGEON: i64 = 2;
    pub const ALL: [i64; 3] = [NONE, BUILDING, DUNGEON];
}
/// LastMountMode.
pub mod last_mount {
    pub const NONE: i64 = 0;
    pub const HORSE: i64 = 1;
    pub const CART: i64 = 2;
    pub const ALL: [i64; 3] = [NONE, HORSE, CART];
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
/// PlayerActivateModes by the port's interaction words (ACTIVATE_MODE).
pub mod activate_mode {
    pub const STEAL: &str = "steal";
    pub const GRAB: &str = "grab";
    pub const INFO: &str = "info";
    pub const TALK: &str = "dialogue";
}

/// Unity's Mathf.Epsilon, kept so the comparisons read as the mod's.
pub const MATHF_EPSILON: f64 = 1.401298e-45;
pub const LOG_PREFIX: &str = "[TrailingWagon]";
pub const HORSE_NAME_MAX: usize = 31;
pub const WAGON_FOLLOW_DISTANCE: f64 = 2.5;
/// How far past its own hitch a wagon laid fresh stands behind the player, m.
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
/// The reach every physical activation tests.
pub const ACTIVATION_REACH: f64 = 3.2;
pub const DUNGEON_DOOR_USABLE_RADIUS: f64 = 3.7;
pub const WAGON_SAVE_VERSION: f64 = 7.0;
pub const TOO_FAR_SECONDS: f64 = 1.5;
/// The record's slot in a save's mod data.
pub const HCC_VENDOR: &str = "horse-cart-and-cargo";

pub const V_FORWARD: V3 = [0.0, 0.0, 1.0];

// ─── vectors ─────────────────────────────────────────────────────────────────────────────────────────────────

/// vsqr.
pub fn vsqr(v: V3) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}
/// vnorm: unit length, or zero for no length.
pub fn vnorm(v: V3) -> V3 {
    let l = vsqr(v).sqrt();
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
/// vdist: Math.hypot of the difference.
pub fn vdist(a: V3, b: V3) -> f64 {
    hypot(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

/// horizontalForward (GetHorizontalForward): on the ground plane, +Z when it has no length.
pub fn horizontal_forward(v: V3) -> V3 {
    let p = [v[0], 0.0, v[2]];
    if vsqr(p) <= MATHF_EPSILON {
        return V_FORWARD;
    }
    vnorm(p)
}
/// horizontalRight (GetHorizontalRight).
pub fn horizontal_right(forward: V3) -> V3 {
    let f = horizontal_forward(forward);
    [f[2], 0.0, -f[0]]
}
/// horizontalDistance.
pub fn horizontal_distance(a: V3, b: V3) -> f64 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
}
/// isWithinHorizontalDistance: a negative or NaN maximum is never within; a NaN distance is not within.
pub fn is_within_horizontal_distance(a: V3, b: V3, max: f64) -> bool {
    if !(max >= 0.0) {
        return false;
    }
    let d = horizontal_distance(a, b);
    !(d > max) && d.is_finite()
}
/// normalizeHeading: a non-finite x or z, or no length, reads +Z.
pub fn normalize_heading(h: V3) -> V3 {
    if !h[0].is_finite() || !h[2].is_finite() || vsqr(h) <= MATHF_EPSILON {
        return V_FORWARD;
    }
    vnorm(h)
}
/// angleBetween: Vector3.Angle, degrees.
pub fn angle_between(a: V3, b: V3) -> f64 {
    let d = (vsqr(a) * vsqr(b)).sqrt();
    if !(d > 1e-15) {
        return 0.0;
    }
    (acos(max(-1.0, min(1.0, vdot(a, b) / d))) * 180.0) / std::f64::consts::PI
}

// ─── scene <-> world ─────────────────────────────────────────────────────────────────────────────────────────

/// What the conversions refuse (the JS throws a RangeError).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeError {
    /// castWorldCoordinate of NaN.
    Value,
    /// A scene-map ratio not finite and positive.
    SceneMapRatio,
}

/// castWorldCoordinate: NaN is refused; beyond int32 saturates; else truncation toward zero (-0 kept).
pub fn cast_world_coordinate(v: f64) -> Result<f64, RangeError> {
    if v.is_nan() {
        return Err(RangeError::Value);
    }
    Ok(if v > 2147483647.0 {
        2147483647.0
    } else if v < -2147483648.0 {
        -2147483648.0
    } else {
        v.trunc()
    })
}
fn ratio_guard(r: f64) -> Result<(), RangeError> {
    if !(r > 0.0) || !r.is_finite() {
        return Err(RangeError::SceneMapRatio);
    }
    Ok(())
}
/// sceneToWorld (ConvertSceneToWorld): `[worldX, worldZ]`.
pub fn scene_to_world(scene: V3, player_scene: V3, pwx: f64, pwz: f64, ratio: f64) -> Result<[f64; 2], RangeError> {
    ratio_guard(ratio)?;
    let dx = (scene[0] - player_scene[0]) * ratio;
    let dz = (scene[2] - player_scene[2]) * ratio;
    Ok([cast_world_coordinate(pwx + dx)?, cast_world_coordinate(pwz + dz)?])
}
/// worldToScene (ConvertWorldToScene): the scene `[x, z]`.
pub fn world_to_scene(
    wx: f64,
    wz: f64,
    pwx: f64,
    pwz: f64,
    player_scene: V3,
    ratio: f64,
) -> Result<[f64; 2], RangeError> {
    ratio_guard(ratio)?;
    Ok([player_scene[0] + (wx - pwx) / ratio, player_scene[2] + (wz - pwz) / ratio])
}
/// applyLocalOffsetToWorld: a (right, forward) offset in scene metres laid on native coordinates; no ratio guard.
pub fn apply_local_offset_to_world(
    ox: f64,
    oz: f64,
    forward: V3,
    local_x: f64,
    local_z: f64,
    ratio: f64,
) -> Result<[f64; 2], RangeError> {
    let f = horizontal_forward(forward);
    let r = horizontal_right(f);
    let off = [r[0] * local_x + f[0] * local_z, 0.0, r[2] * local_x + f[2] * local_z];
    Ok([cast_world_coordinate(ox + off[0] * ratio)?, cast_world_coordinate(oz + off[2] * ratio)?])
}

// ─── the save record ─────────────────────────────────────────────────────────────────────────────────────────

/// WagonSaveData, normalised (with the port's two stabled words). The modes are the enum numbers as the save holds
/// them (f64, so a saved -0 stays -0 as in the JS).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SaveData {
    pub version: f64,
    pub mode: f64,
    pub world_x: f64,
    pub world_z: f64,
    pub heading_x: f64,
    pub heading_z: f64,
    pub horse_mode: f64,
    pub horse_world_x: f64,
    pub horse_world_z: f64,
    pub horse_heading_x: f64,
    pub horse_heading_z: f64,
    pub interior_access_mode: f64,
    pub interior_access_id: f64,
    pub horse_name: String,
    pub last_mount: f64,
    pub wagon_stabled: bool,
    pub horse_stabled: bool,
}

impl Default for SaveData {
    /// newSaveData.
    fn default() -> Self {
        SaveData {
            version: WAGON_SAVE_VERSION,
            mode: wagon_mode::NONE as f64,
            world_x: 0.0,
            world_z: 0.0,
            heading_x: 0.0,
            heading_z: 1.0,
            horse_mode: horse_mode::NONE as f64,
            horse_world_x: 0.0,
            horse_world_z: 0.0,
            horse_heading_x: 0.0,
            horse_heading_z: 1.0,
            interior_access_mode: interior_access::NONE as f64,
            interior_access_id: 0.0,
            horse_name: String::new(),
            last_mount: last_mount::NONE as f64,
            wagon_stabled: false,
            horse_stabled: false,
        }
    }
}

/// JS `Number(v)` of a JSON value (a missing field reads NaN).
fn number_of(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js::number(s),
        Some(a @ Value::Array(_)) => js::number(&js::js_string(a)),
        Some(Value::Object(_)) => f64::NAN,
    }
}
/// `Number(v) || 0`.
fn number_or_zero(v: Option<&Value>) -> f64 {
    let n = number_of(v);
    if n.is_nan() || n == 0.0 {
        0.0
    } else {
        n
    }
}
/// A field's value as a JS number, if it is one.
fn as_num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}
fn enum_value(v: Option<&Value>, all: &[i64]) -> Option<f64> {
    let x = as_num(v)?;
    if js::is_integer(x) && all.iter().any(|&k| k as f64 == x) {
        Some(x)
    } else {
        None
    }
}
fn finite_trunc(v: Option<&Value>) -> f64 {
    match as_num(v) {
        Some(x) if x.is_finite() => x.trunc(),
        _ => 0.0,
    }
}

/// normalizeHorseName: a non-string reads ""; trimmed; at most 31 UTF-16 units.
pub fn normalize_horse_name(s: Option<&str>) -> String {
    let Some(s) = s else { return String::new() };
    let t = js::trim(s);
    if js::js_len(t) > HORSE_NAME_MAX {
        js::js_slice(t, HORSE_NAME_MAX)
    } else {
        t.to_string()
    }
}
/// resolveHorseNameInput: an empty entry keeps the current name.
pub fn resolve_horse_name_input(current: Option<&str>, input: Option<&str>) -> String {
    let n = normalize_horse_name(input);
    if n.is_empty() {
        normalize_horse_name(current)
    } else {
        n
    }
}
/// reconcileHorseNameOwnership: no horse, no name.
pub fn reconcile_horse_name_ownership(name: Option<&str>, has_horse: bool) -> String {
    if has_horse {
        normalize_horse_name(name)
    } else {
        String::new()
    }
}

/// normalizeSaveData: a loaded record (any JSON; null or not an object is a fresh one) made whole - unknown enums to
/// None, the headings unit, the version-1 and version-2 migrations, interior access only for a deployed or following
/// wagon, a following wagon with no hitched horse deployed. `ratio` is the scene-map ratio the version-2 offset uses.
pub fn normalize_save_data(source: &Value, ratio: f64) -> Result<SaveData, RangeError> {
    // copySaveData: a field present and not undefined is copied as it stands; JSON has no undefined
    let src = match source {
        Value::Object(o) => Some(o),
        // a truthy non-object copies nothing (its fields are all undefined)
        _ => None,
    };
    let get = |k: &str| src.and_then(|o| o.get(k));
    let version = get("Version");
    let version_num = match version {
        None => WAGON_SAVE_VERSION,
        v => number_of(v),
    };
    let version_is_2 = match version {
        None => false,
        Some(v) => as_num(Some(v)) == Some(2.0),
    };
    let mut d = SaveData {
        horse_name: normalize_horse_name(get("HorseName").map_or(Some(""), Value::as_str)),
        ..SaveData::default()
    };
    let en = |k: &str, all: &[i64], none: i64| match get(k) {
        None => none as f64,
        v => enum_value(v, all).unwrap_or(none as f64),
    };
    d.mode = en("Mode", &wagon_mode::ALL, wagon_mode::NONE);
    d.horse_mode = en("HorseMode", &horse_mode::ALL, horse_mode::NONE);
    d.last_mount = en("LastMount", &last_mount::ALL, last_mount::NONE);
    let mut access_id = get("InteriorAccessId");
    d.interior_access_mode = match get("InteriorAccessMode") {
        None => interior_access::NONE as f64,
        v => enum_value(v, &interior_access::ALL).unwrap_or_else(|| {
            access_id = None;
            interior_access::NONE as f64
        }),
    };
    let field = |k: &str, dflt: f64| match get(k) {
        None => dflt,
        v => number_or_zero(v),
    };
    let heading = normalize_heading([field("HeadingX", 0.0), 0.0, field("HeadingZ", 1.0)]);
    d.heading_x = heading[0];
    d.heading_z = heading[2];
    let mut horse_heading = [field("HorseHeadingX", 0.0), 0.0, field("HorseHeadingZ", 1.0)];
    let mut horse_world = [get("HorseWorldX").cloned(), get("HorseWorldZ").cloned()];
    if !(version_num >= 2.0) {
        d.horse_mode = if d.mode == wagon_mode::DEPLOYED as f64 {
            horse_mode::HITCHED_TO_WAGON as f64
        } else {
            horse_mode::WITH_PLAYER as f64
        };
    } else if version_is_2 {
        if d.horse_mode == horse_mode::LOOSE_STATIONARY as f64 {
            let wx = f64::from(js::to_int32(match get("WorldX") {
                None => 0.0,
                v => number_of(v),
            }));
            let wz = f64::from(js::to_int32(match get("WorldZ") {
                None => 0.0,
                v => number_of(v),
            }));
            let [hx, hz] = apply_local_offset_to_world(
                wx,
                wz,
                heading,
                LEGACY_LOOSE_HORSE_LOCAL_X,
                LEGACY_LOOSE_HORSE_LOCAL_Z,
                ratio,
            )?;
            horse_world = [Some(Value::from(hx)), Some(Value::from(hz))];
            // `Number(x) || 0` below turns a -0 heading into 0
            let or0 = |x: f64| if x == 0.0 { 0.0 } else { x };
            horse_heading = [or0(heading[0]), 0.0, or0(heading[2])];
        } else if d.mode != wagon_mode::DEPLOYED as f64 {
            d.horse_mode = horse_mode::WITH_PLAYER as f64;
        }
    }
    let hh = normalize_heading(horse_heading);
    d.horse_heading_x = hh[0];
    d.horse_heading_z = hh[2];
    if d.mode != wagon_mode::DEPLOYED as f64 && d.mode != wagon_mode::FOLLOWING_PLAYER as f64 {
        d.interior_access_mode = interior_access::NONE as f64;
        access_id = None;
    }
    if d.mode == wagon_mode::FOLLOWING_PLAYER as f64 && d.horse_mode != horse_mode::HITCHED_TO_WAGON as f64 {
        d.mode = wagon_mode::DEPLOYED as f64;
    }
    d.world_x = finite_trunc(get("WorldX"));
    d.world_z = finite_trunc(get("WorldZ"));
    // a converted horse place is a number already (possibly -0, which trunc keeps)
    d.horse_world_x = finite_trunc(horse_world[0].as_ref());
    d.horse_world_z = finite_trunc(horse_world[1].as_ref());
    d.interior_access_id = finite_trunc(access_id);
    d.wagon_stabled = get("WagonStabled") == Some(&Value::Bool(true));
    d.horse_stabled = get("HorseStabled") == Some(&Value::Bool(true));
    d.version = WAGON_SAVE_VERSION;
    Ok(d)
}

// ─── persistence resolutions and predicates ──────────────────────────────────────────────────────────────────

/// What a persistence-setting resolution answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Persistence {
    pub wagon_mode: i64,
    pub horse_mode: i64,
    pub transport_mode: TransportMode,
    pub requires_horse_message: bool,
}

fn owned_modes(has_cart: bool, has_horse: bool) -> (i64, i64) {
    (
        if has_cart { wagon_mode::WITH_PLAYER } else { wagon_mode::NONE },
        if has_horse { horse_mode::WITH_PLAYER } else { horse_mode::NONE },
    )
}

/// resolvePersistenceDisabledState: the pair always with the player; a mount not owned reads Foot.
pub fn resolve_persistence_disabled_state(mode: TransportMode, has_cart: bool, has_horse: bool) -> Persistence {
    let unowned = (mode == TransportMode::Horse && !has_horse) || (mode == TransportMode::Cart && !has_cart);
    let (wm, hm) = owned_modes(has_cart, has_horse);
    Persistence {
        wagon_mode: wm,
        horse_mode: hm,
        transport_mode: if unowned { TransportMode::Foot } else { mode },
        requires_horse_message: false,
    }
}
/// resolvePersistenceEnabledState: a cart being ridden needs a horse, then hitched; without one, on foot and told.
pub fn resolve_persistence_enabled_state(mode: TransportMode, has_cart: bool, has_horse: bool) -> Persistence {
    let (wm, hm) = owned_modes(has_cart, has_horse);
    let mut r = Persistence { wagon_mode: wm, horse_mode: hm, transport_mode: mode, requires_horse_message: false };
    if mode == TransportMode::Horse && !has_horse {
        r.transport_mode = TransportMode::Foot;
    } else if mode == TransportMode::Cart {
        if !has_cart {
            r.transport_mode = TransportMode::Foot;
        } else if has_horse {
            r.horse_mode = horse_mode::HITCHED_TO_WAGON;
        } else {
            r.transport_mode = TransportMode::Foot;
            r.requires_horse_message = true;
        }
    }
    r
}
/// isWagonInventoryAccessible.
pub fn is_wagon_inventory_accessible(persistence: bool, has_cart: bool, physically_reachable: bool) -> bool {
    has_cart && (!persistence || physically_reachable)
}
/// isDungeonExitWagonAccessAllowed.
pub fn is_dungeon_exit_wagon_access_allowed(persistence: bool, has_cart: bool, inside: bool, entrance: bool) -> bool {
    has_cart && inside && (!persistence || entrance)
}
/// interiorAccessRequiresMapPixelMatch: a building's access needs the wagon on this map pixel; a dungeon's does not.
pub fn interior_access_requires_map_pixel_match(m: i64) -> bool {
    m == interior_access::BUILDING
}
/// isUsableDungeonEntranceDoorPosition: a finite door within 3.7 m of the player.
pub fn is_usable_dungeon_entrance_door_position(player: V3, door: Option<V3>) -> bool {
    match door {
        Some(d) if d.iter().all(|x| x.is_finite()) => horizontal_distance(player, d) <= DUNGEON_DOOR_USABLE_RADIUS,
        _ => false,
    }
}
/// isHitchedTeamFollowing.
pub fn is_hitched_team_following(wm: i64, hm: i64) -> bool {
    wm == wagon_mode::FOLLOWING_PLAYER && hm == horse_mode::HITCHED_TO_WAGON
}
/// isAutonomousHorseFollowing over a record's Mode and HorseMode.
pub fn is_autonomous_horse_following(wm: i64, hm: i64) -> bool {
    hm == horse_mode::FOLLOWING_PLAYER || is_hitched_team_following(wm, hm)
}
/// isDirectHitchedTeamMount: the cart owned and the horse hitched to a deployed or following wagon.
pub fn is_direct_hitched_team_mount(wm: i64, hm: i64, owns_cart: bool) -> bool {
    owns_cart
        && (wm == wagon_mode::DEPLOYED || wm == wagon_mode::FOLLOWING_PLAYER)
        && hm == horse_mode::HITCHED_TO_WAGON
}
/// isPhysicalTeamWithinMountDistances: 5 m to the wagon, 3.5 m to the horse, the horse 3.5 m from the wagon;
/// `nearest(to)` the wagon's point nearest `to` (None: the wagon's one point).
pub fn is_physical_team_within_mount_distances(
    player: V3,
    wagon: V3,
    horse: V3,
    nearest: Option<&dyn Fn(V3) -> V3>,
) -> bool {
    let at = |to: V3| nearest.map_or(wagon, |n| n(to));
    is_within_horizontal_distance(player, at(player), WAGON_INVENTORY_DISTANCE)
        && is_within_horizontal_distance(player, horse, HORSE_MENU_MOUNT_DISTANCE)
        && is_within_horizontal_distance(horse, at(horse), HORSE_WAGON_HITCH_DISTANCE)
}
/// isPhysicalTransportStateValid.
pub fn is_physical_transport_state_valid(has_cart: bool, has_horse: bool, wm: i64, hm: i64, t: TransportMode) -> bool {
    if wm == wagon_mode::FOLLOWING_PLAYER {
        return has_cart && has_horse && hm == horse_mode::HITCHED_TO_WAGON && t == TransportMode::Foot;
    }
    if !has_horse {
        return hm == horse_mode::NONE && t != TransportMode::Horse && t != TransportMode::Cart;
    }
    if hm == horse_mode::NONE {
        return false;
    }
    if hm == horse_mode::HITCHED_TO_WAGON
        && (!has_cart
            || (wm != wagon_mode::WITH_PLAYER && wm != wagon_mode::DEPLOYED && wm != wagon_mode::FOLLOWING_PLAYER))
    {
        return false;
    }
    match t {
        TransportMode::Cart => {
            has_cart && has_horse && wm == wagon_mode::WITH_PLAYER && hm == horse_mode::HITCHED_TO_WAGON
        }
        TransportMode::Horse => has_horse && hm == horse_mode::WITH_PLAYER,
        _ => true,
    }
}
/// canRefreshDirectCartTransport.
pub fn can_refresh_direct_cart_transport(
    mode: TransportMode,
    has_cart: bool,
    has_horse: bool,
    wm: i64,
    hm: i64,
) -> bool {
    mode == TransportMode::Cart
        && has_cart
        && has_horse
        && wm == wagon_mode::WITH_PLAYER
        && hm == horse_mode::HITCHED_TO_WAGON
}
/// resolveQuickMountMode: the last mount when still owned, else the horse, else the cart.
pub fn resolve_quick_mount_mode(last: i64, has_horse: bool, has_cart: bool) -> TransportMode {
    if last == last_mount::CART && has_cart {
        TransportMode::Cart
    } else if (last == last_mount::HORSE && has_horse) || has_horse {
        TransportMode::Horse
    } else if has_cart {
        TransportMode::Cart
    } else {
        TransportMode::Foot
    }
}
/// resolveHorseActivation: Talk commands the horse; any other mode rides (or mounts the team).
pub fn resolve_horse_activation(wm: i64, hm: i64, owns_cart: bool, talk: bool) -> i64 {
    if talk {
        return if hm == horse_mode::LOOSE_STATIONARY {
            horse_activation::FOLLOW
        } else if hm == horse_mode::FOLLOWING_PLAYER || is_hitched_team_following(wm, hm) {
            horse_activation::WAIT
        } else if is_direct_hitched_team_mount(wm, hm, owns_cart) {
            horse_activation::FOLLOW_HITCHED_TEAM
        } else {
            horse_activation::NONE
        };
    }
    if is_direct_hitched_team_mount(wm, hm, owns_cart) {
        horse_activation::MOUNT_HITCHED_TEAM
    } else {
        horse_activation::RIDE
    }
}

/// HCC_ACTION_TEXT: the plaque rows' words.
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

/// A row the plaque lists: the activate mode its press runs, and its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ActionRow {
    pub id: &'static str,
    pub label: &'static str,
}

/// hccActionRows: what the plaque lists over my horse ("horse"), parked wagon ("deployedWagon") or following wagon
/// ("followingWagon"); anything else lists nothing.
pub fn hcc_action_rows(target: &str, wm: i64, hm: i64, owns_cart: bool) -> Vec<ActionRow> {
    use action_text as t;
    use activate_mode as a;
    let row = |id, label| ActionRow { id, label };
    match target {
        "deployedWagon" => vec![
            row(a::GRAB, if hm == horse_mode::HITCHED_TO_WAGON { t::DRIVE } else { t::HITCH }),
            row(a::STEAL, t::OPEN_WAGON),
        ],
        "followingWagon" => vec![row(a::GRAB, t::DRIVE), row(a::STEAL, t::OPEN_WAGON)],
        "horse" => {
            let ride = resolve_horse_activation(wm, hm, owns_cart, false);
            let mut rows =
                vec![row(a::GRAB, if ride == horse_activation::MOUNT_HITCHED_TEAM { t::DRIVE } else { t::RIDE })];
            let cmd = match resolve_horse_activation(wm, hm, owns_cart, true) {
                horse_activation::FOLLOW => Some(t::FOLLOW),
                horse_activation::FOLLOW_HITCHED_TEAM => Some(t::FOLLOW_TEAM),
                horse_activation::WAIT => Some(t::WAIT),
                _ => None,
            };
            if let Some(c) = cmd {
                rows.push(row(a::TALK, c));
            }
            rows.push(row(a::INFO, t::NAME));
            rows
        }
        _ => Vec::new(),
    }
}
/// isHorseCommandMode.
pub fn is_horse_command_mode(m: &str) -> bool {
    m == activate_mode::TALK
}
/// isHorseNamingMode.
pub fn is_horse_naming_mode(m: &str) -> bool {
    m == activate_mode::INFO
}
/// resolveInteriorEntryMode: on foot, the last observed; a wagon with the player and both owned reads Cart when the
/// horse is hitched.
pub fn resolve_interior_entry_mode(
    mode: TransportMode,
    has_observed: bool,
    previous: TransportMode,
    wagon_with_player: bool,
    has_cart: bool,
    has_horse: bool,
    hm: i64,
) -> TransportMode {
    let resolved = if mode != TransportMode::Foot {
        mode
    } else if has_observed {
        previous
    } else {
        TransportMode::Foot
    };
    if wagon_with_player
        && has_cart
        && has_horse
        && (resolved == TransportMode::Cart || hm == horse_mode::HITCHED_TO_WAGON)
    {
        return TransportMode::Cart;
    }
    resolved
}
/// isCartInteriorDeployment.
pub fn is_cart_interior_deployment(has_pending_wagon: bool, entry: TransportMode) -> bool {
    has_pending_wagon && entry == TransportMode::Cart
}
/// shouldDeployIndependentHorseForInterior.
pub fn should_deploy_independent_horse_for_interior(
    has_pending_wagon: bool,
    entry: TransportMode,
    hm: i64,
    has_horse: bool,
) -> bool {
    has_horse && hm == horse_mode::WITH_PLAYER && !is_cart_interior_deployment(has_pending_wagon, entry)
}
/// shouldReconcileAfterTravelOptions.
pub fn should_reconcile_after_travel_options(was: bool, is: bool, persistence: bool, wm: i64, hm: i64) -> bool {
    was && !is && persistence && is_autonomous_horse_following(wm, hm)
}
/// clampInteriorWagonAccessDistance: 10..100, NaN as 0.
pub fn clamp_interior_wagon_access_distance(v: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    max(MIN_INTERIOR_ACCESS_DISTANCE, min(MAX_INTERIOR_ACCESS_DISTANCE, v))
}
/// isWithinInteriorEntranceDistance.
pub fn is_within_interior_entrance_distance(distance: f64, configured: f64) -> bool {
    !(distance > clamp_interior_wagon_access_distance(configured)) && !distance.is_nan()
}

// ─── text ────────────────────────────────────────────────────────────────────────────────────────────────────

/// formatHorseSubject.
pub fn format_horse_subject(name: Option<&str>, sentence_start: bool) -> String {
    let n = normalize_horse_name(name);
    if !n.is_empty() {
        n
    } else if sentence_start {
        "Your horse".into()
    } else {
        "your horse".into()
    }
}
/// formatHorseAndWagonSubject.
pub fn format_horse_and_wagon_subject(name: Option<&str>, sentence_start: bool) -> String {
    let n = normalize_horse_name(name);
    if !n.is_empty() {
        format!("{n} and your wagon")
    } else if sentence_start {
        "Your horse and wagon".into()
    } else {
        "your horse and wagon".into()
    }
}
/// horseTargetLabel: the tooltip over the horse.
pub fn horse_target_label(name: Option<&str>) -> String {
    let n = normalize_horse_name(name);
    if n.is_empty() {
        "Horse".into()
    } else {
        n
    }
}

/// HCC_TEXT: the HUD lines, as `(key, line)`.
pub const HCC_TEXT: [(&str, &str); 37] = [
    ("noLongerOwnHorse", "You no longer own a horse."),
    ("noLongerOwnWagon", "You no longer own a wagon."),
    ("noLongerOwnTeam", "You no longer own this horse-and-wagon team."),
    ("needHorseToPull", "You need a horse to pull the wagon."),
    ("needHorseWhilePersistence", "You need a horse to pull the wagon while physical persistence is enabled."),
    ("notAccessibleFromHere", "Your wagon is not accessible from here."),
    ("within5m", "You must be within 5 metres of your wagon."),
    ("dungeonExitAccess", "Access your wagon by activating the dungeon exit with your wagon parked nearby."),
    ("tooFarFromEntrance", "Your wagon is too far from the entrance."),
    ("wagonNotWithYou", "Your wagon is not with you."),
    ("wagonAndHorseMustBeWithYou", "Your wagon and horse must both be with you."),
    ("wagonNotReadyToUnhitch", "Your wagon is not ready to unhitch yet."),
    ("wagonNotReadyToWait", "Your wagon is not ready to wait yet."),
    ("doNotOwnHorse", "You do not own a horse."),
    ("doNotOwnWagon", "You do not own a wagon."),
    ("doNotOwnHorseOrWagon", "You do not own a horse or wagon."),
    ("onlyHorseAndCart", "Only Horse and Cart are supported by Horse Cart and Cargo."),
    ("onlyHorseAndCartShort", "Only Horse and Cart are supported."),
    ("notReady", "Horse Cart and Cargo is not ready."),
    ("unknownStorageContext", "Unknown wagon-storage context."),
    ("quickMountUnavailable", "Quick mount is unavailable from this transport mode."),
    ("mountOutdoorsOnly", "You can only mount your horse or wagon outdoors."),
    ("summonOutdoorsOnly", "You can only summon your horse and wagon outdoors."),
    ("alreadyWithYou", "Your owned transport is already with you."),
    ("summonedBoth", "Your horse and wagon have been summoned."),
    ("summonedWagon", "Your wagon has been summoned."),
    ("summonedHorse", "Your horse has been summoned."),
    ("sendAwayOutdoorsOnly", "You can only send your horse and wagon away from outdoors."),
    ("sendAwayDismount", "Dismount before you send them away."),
    ("notInTheWorld", "Your horse and wagon travel with you while physical persistence is off."),
    ("alreadyAway", "Your horse and wagon are already stabled."),
    ("sentBoth", "Your horse and wagon go back to the stable."),
    ("sentWagon", "Your wagon goes back to the stable."),
    ("sentHorse", "Your horse goes back to the stable."),
    ("inventoryUnavailable", "The inventory window is not available."),
    ("nameYourHorse", "Name your horse:"),
    ("horseDefaultLabel", "Horse"),
];

/// An HCC_TEXT line by its key.
pub fn hcc_text(key: &str) -> Option<&'static str> {
    HCC_TEXT.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

// ─── the ground pick ─────────────────────────────────────────────────────────────────────────────────────────

/// A surface a downward ray met (Physics.RaycastAll's hit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub point: V3,
    pub distance: f64,
    /// None reads straight up.
    pub normal: Option<V3>,
}

/// isPreferredGround: the hit closest in height to the origin; within a millimetre, the shorter ray.
pub fn is_preferred_ground(
    origin_y: f64,
    cand_y: f64,
    cand_dist: f64,
    has_best: bool,
    best_y: f64,
    best_dist: f64,
) -> bool {
    if !has_best {
        return true;
    }
    let dc = (cand_y - origin_y).abs();
    let db = (best_y - origin_y).abs();
    if dc < db - 0.001 {
        return true;
    }
    if (dc - db).abs() <= 0.001 {
        return cand_dist < best_dist;
    }
    false
}
/// pickGround: the preferred hit for `reference_y` (its index), skipping what `reject` refuses.
pub fn pick_ground(hits: &[Hit], reference_y: f64, reject: Option<&dyn Fn(&Hit) -> bool>) -> Option<usize> {
    let mut best: Option<usize> = None;
    let (mut best_y, mut best_dist) = (0.0, f64::INFINITY);
    for (i, h) in hits.iter().enumerate() {
        if reject.is_some_and(|r| r(h)) {
            continue;
        }
        if !is_preferred_ground(reference_y, h.point[1], h.distance, best.is_some(), best_y, best_dist) {
            continue;
        }
        best = Some(i);
        best_y = h.point[1];
        best_dist = h.distance;
    }
    best
}
