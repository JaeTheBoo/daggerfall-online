//! Mounts' client rules against the real JS (conformance/powers/mounts.mjs): every case bit for bit.

mod common;

use std::cell::{Cell, RefCell};

use common::{check, f, num};
use dfo_motor::jsmath;
use dfo_motor::ride::TransportMode;
use dfo_powers::mounts::cart::{self, DeploymentPose, TrailingPoseCache};
use dfo_powers::mounts::follow::{self as fol, Bogie, FollowVisual, Phys, WagonPose};
use dfo_powers::mounts::law::{self, Hit, V3};
use dfo_powers::mounts::{dismount_on_transition, is_on_foot, quat, wire};
use serde_json::{json, Map, Value};

fn v3(v: &Value) -> V3 {
    let a = v.as_array().expect("a vector");
    [f(&a[0]), f(&a[1]), f(&a[2])]
}
fn list(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(x)).collect())
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn i(v: &Value) -> i64 {
    f(v) as i64
}
fn tm(v: &Value) -> TransportMode {
    match v.as_str().unwrap_or("") {
        "Horse" => TransportMode::Horse,
        "Cart" => TransportMode::Cart,
        "Ship" => TransportMode::Ship,
        "Dragon" => TransportMode::Dragon,
        _ => TransportMode::Foot,
    }
}
fn tm_str(m: TransportMode) -> Value {
    json!(format!("{m:?}"))
}
/// The fixture's raw JSON with its tagged -0 put back as a number.
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), untag(x))).collect()),
        x => x.clone(),
    }
}
fn range(e: law::RangeError) -> Value {
    json!(match e {
        law::RangeError::Value => "throw:value",
        law::RangeError::SceneMapRatio => "throw:sceneMapRatio",
    })
}
fn behind(b: Option<fol::Behind>) -> Value {
    b.map_or(Value::Null, |b| json!({ "target": nums(&b.target), "pathForward": nums(&b.path_forward) }))
}
fn pose_json(w: &WagonPose) -> Value {
    let mut m = Map::new();
    m.insert("position".into(), nums(&w.position));
    m.insert("rotation".into(), nums(&w.rotation));
    m.insert("active".into(), json!(w.active));
    m.insert("lastValidPosition".into(), nums(&w.last_valid_position));
    m.insert("lastValidRotation".into(), nums(&w.last_valid_rotation));
    m.insert("hasLastValid".into(), json!(w.has_last_valid));
    for (k, v) in [("up", w.up), ("hitch", w.hitch), ("axle", w.axle)] {
        if let Some(v) = v {
            m.insert(k.into(), nums(&v));
        }
    }
    if let Some(s) = w.steer {
        m.insert("steer".into(), num(s));
    }
    Value::Object(m)
}
fn bogie(v: &Value) -> Option<Bogie> {
    v.is_object().then(|| Bogie { wheelbase: f(&v["wheelbase"]), steer_limit: f(&v["steerLimit"]) })
}
fn opt_v3(v: &Value) -> Option<V3> {
    v.is_array().then(|| v3(v))
}

/// The fixture's fake world: planes `[a, b, c, x0, x1, z0, z1]` (y = a + b x + c z inside the box) and wall discs.
struct World {
    planes: Vec<Vec<f64>>,
    walls: Vec<Vec<f64>>,
    t: Cell<f64>,
    threats: RefCell<Vec<V3>>,
}
impl World {
    fn new(spec: &Value) -> Self {
        let rows = |k: &str| spec[k].as_array().unwrap().iter().map(list).collect();
        World { planes: rows("planes"), walls: rows("walls"), t: Cell::new(0.0), threats: RefCell::new(Vec::new()) }
    }
}
impl Phys for World {
    fn now(&self) -> f64 {
        self.t.get()
    }
    fn raycast_all(&self, o: V3, dir: V3, max: f64) -> Vec<Hit> {
        let mut out = Vec::new();
        if dir[1].is_nan() || dir[1] >= 0.0 {
            return out;
        }
        for p in &self.planes {
            if o[0] < p[3] || o[0] > p[4] || o[2] < p[5] || o[2] > p[6] {
                continue;
            }
            let y = p[0] + p[1] * o[0] + p[2] * o[2];
            let d = o[1] - y;
            if d >= 0.0 && d <= max {
                out.push(Hit { point: [o[0], y, o[2]], distance: d, normal: Some([-p[1], 1.0, -p[2]]) });
            }
        }
        out
    }
    fn sphere_cast_clear(&self, o: V3, radius: f64, dir: V3, distance: f64) -> bool {
        for k in [0.25, 0.5, 0.75, 1.0] {
            let s = distance * k;
            let (x, z) = (o[0] + dir[0] * s, o[2] + dir[2] * s);
            for w in &self.walls {
                let (dx, dz, rr) = (x - w[0], z - w[1], w[2] + radius);
                if dx * dx + dz * dz < rr * rr {
                    return false;
                }
            }
        }
        true
    }
    fn threats(&self) -> Vec<V3> {
        self.threats.borrow().clone()
    }
}

#[derive(Default)]
struct Visual {
    grounded: Option<(V3, V3)>,
    applied: Option<(V3, V3, f64)>,
}
impl FollowVisual for Visual {
    fn is_interactive(&self) -> bool {
        true
    }
    fn try_get_grounded_pose(&self) -> Option<(V3, V3)> {
        self.grounded
    }
    fn apply_following_pose(&mut self, p: V3, fw: V3, speed: f64) {
        self.applied = Some((p, fw, speed));
    }
}

fn follow_controller(a: &[Value]) -> Value {
    let world = World::new(&a[0]);
    let frames = a[1].as_array().unwrap();
    let (fd, avoid, accel) = (f(&a[2]), b(&a[3]), b(&a[4]));
    let mut c = fol::HorseFollowController::default();
    let mut vis = Visual::default();
    let origin = Some(([0.0; 3], [0.0, 0.0, 1.0]));
    let mut out = vec![json!(c.tick(&world, origin, Some(&mut vis), fd, avoid, accel, 0.1))];
    c.begin(&world, v3(&a[5]), v3(&a[6]), v3(&frames[0]["p"]), v3(&frames[0]["f"]));
    for (k, fr) in frames.iter().enumerate() {
        world.t.set(f(&fr["t"]));
        *world.threats.borrow_mut() = fr["threats"].as_array().unwrap().iter().map(v3).collect();
        vis.grounded = fr["grounded"].as_array().map(|g| (v3(&g[0]), v3(&g[1])));
        vis.applied = None;
        let ok = c.tick(
            &world,
            Some((v3(&fr["p"]), v3(&fr["f"]))),
            Some(&mut vis),
            fd,
            avoid,
            accel && k % 50 < 40,
            f(&fr["dt"]),
        );
        let applied = vis.applied.map_or(Value::Null, |(p, fw, s)| json!([nums(&p), nums(&fw), num(s)]));
        out.push(json!([
            ok,
            nums(&c.position),
            nums(&c.heading),
            num(c.actual_horizontal_speed),
            c.combat_evading,
            c.recovered_this_tick,
            c.path.points.len(),
            c.has_evade_target,
            nums(&c.evade_target),
            applied
        ]));
        if k == 100 {
            c.offset([10.0, 0.0, -10.0]);
            out.push(json!([nums(&c.position), c.path.points.len()]));
        }
    }
    out.push(json!([c.clear_combat_evasion(&world), c.combat_evading]));
    c.reset_transient();
    let again = c.tick(&world, origin, Some(&mut vis), fd, avoid, accel, 0.1);
    out.push(json!([c.initialized, nums(&c.position), again]));
    Value::Array(out)
}
fn hitched_pose(a: &[Value]) -> Value {
    let world = World::new(&a[0]);
    let (bg, length, seed, seed_fwd) = (bogie(&a[2]), f(&a[3]), opt_v3(&a[4]), opt_v3(&a[5]));
    let mut hitch = fol::WagonHitch::default();
    let mut w = WagonPose::default();
    let mut out = Vec::new();
    for fr in a[1].as_array().unwrap() {
        world.t.set(f(&fr["t"]));
        let (p, fw, dt) = (v3(&fr["p"]), v3(&fr["f"]), f(&fr["dt"]));
        let jumped = hitch.observe(p, fol::hitch_jump_reach(dt));
        if jumped {
            w.active = false;
        }
        w = fol::hitched_pose_step(&world, &w, p, fw, length, dt.max(0.0), seed, bg, seed_fwd);
        out.push(json!([jumped, pose_json(&w)]));
    }
    hitch.offset([1.0, 1.0, 1.0]);
    let last = hitch.last.map_or(Value::Null, |p| nums(&p));
    out.push(json!([last, hitch.observe([0.0; 3], law::TELEPORT_DISTANCE)]));
    hitch.clear();
    out.push(json!([Value::Null]));
    Value::Array(out)
}

fn follow_path(a: &[Value]) -> Value {
    let mut path = fol::HorseFollowPath::default();
    let mut out = Vec::new();
    for fr in a[0].as_array().unwrap() {
        let (p, fw, d) = (v3(&fr[0]), v3(&fr[1]), f(&fr[2]));
        let rec = path.record(p, fw);
        out.push(json!([rec, path.points.len(), behind(path.try_get_point_behind(p, d))]));
    }
    path.offset([1.5, -2.0, 3.0]);
    let pts: Vec<Value> = path.points.iter().map(|p| nums(p)).collect();
    out.push(json!([pts, nums(&path.last_player_position)]));
    path.clear();
    out.push(json!([path.points.len(), behind(path.try_get_point_behind([0.0; 3], 1.0))]));
    Value::Array(out)
}

fn trailing_cache(a: &[Value]) -> Value {
    let ratio = f(&a[0]);
    let mut cache = TrailingPoseCache::default();
    let mut player = [0.0, 0.0];
    let mut out = Vec::new();
    for op in a[1].as_array().unwrap() {
        let t = f(&op[1]);
        match op[0].as_str().unwrap() {
            "store" => {
                let w = list(&op[2]);
                cache.store([w[0], w[1]], v3(&op[3]), t);
            }
            "forget" => cache.forget(),
            "move" => {
                let p = list(&op[2]);
                player = [p[0], p[1]];
            }
            _ => {
                let bh = &op[2];
                let pose = DeploymentPose { wx: f(&bh["wx"]), wz: f(&bh["wz"]), heading: v3(&bh["heading"]) };
                let (p, warn) = cache.dismount_pose(|| pose, player, ratio, t);
                out.push(json!([
                    { "wx": num(p.wx), "wz": num(p.wz), "heading": nums(&p.heading) },
                    warn.map_or_else(Vec::new, |w| vec![w])
                ]));
            }
        }
    }
    Value::Array(out)
}

fn view_of(v: &Value) -> Option<wire::HccView> {
    let v = v.as_object()?;
    let s = |x: &Value| x.as_str().map(str::to_string);
    let wagon = v.get("wagon").filter(|w| w.is_object()).map(|w| wire::WagonShown {
        kind: f(&w["kind"]),
        position: list(&w["position"]),
        rotation: list(&w["rotation"]),
        tier: f(&w["tier"]),
        angle: w.get("angle").map(f),
        model: s(&w["model"]),
        hitched: b(&w["hitched"]),
        look: ["o", "w", "f", "c"].map(|k| f(&w["look"][k])),
        entry: s(&w["entry"]),
        guild: s(&w["guild"]),
        passengers: w.get("passengers").cloned(),
    });
    let horse = v.get("horse").filter(|h| h.is_object()).map(|h| wire::HorseShown {
        position: list(&h["position"]),
        forward: list(&h["forward"]),
        walking: b(&h["walking"]),
    });
    Some(wire::HccView {
        wagon,
        horse,
        name: v.get("name").and_then(Value::as_str).map(str::to_string),
        look: v.get("look").map_or(0.0, f),
        go: v.get("go").map(list),
        declined: v.get("declined").and_then(Value::as_array).cloned(),
    })
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "isOnFoot" => json!(is_on_foot(tm(&a[0]))),
        "dismountOnTransition" => tm_str(dismount_on_transition(tm(&a[0]), a[1].as_str().unwrap())),
        "quatLookRotation" => nums(&quat::quat_look_rotation(v3(&a[0]), v3(&a[1]))),
        "quatFromBasis" => nums(&quat::quat_from_basis(v3(&a[0]), v3(&a[1]), v3(&a[2]))),
        "horizontalForward" => nums(&law::horizontal_forward(v3(&a[0]))),
        "horizontalRight" => nums(&law::horizontal_right(v3(&a[0]))),
        "normalizeHeading" => nums(&law::normalize_heading(v3(&a[0]))),
        "angleBetween" => num(law::angle_between(v3(&a[0]), v3(&a[1]))),
        "isWithinHorizontalDistance" => json!(law::is_within_horizontal_distance(v3(&a[0]), v3(&a[1]), f(&a[2]))),
        "horizontalDistance" => num(law::horizontal_distance(v3(&a[0]), v3(&a[1]))),
        "vdist" => num(law::vdist(v3(&a[0]), v3(&a[1]))),
        "castWorldCoordinate" => law::cast_world_coordinate(f(&a[0])).map_or_else(range, num),
        "sceneToWorld" => {
            law::scene_to_world(v3(&a[0]), v3(&a[1]), f(&a[2]), f(&a[3]), f(&a[4])).map_or_else(range, |r| nums(&r))
        }
        "worldToScene" => law::world_to_scene(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), v3(&a[4]), f(&a[5]))
            .map_or_else(range, |r| nums(&r)),
        "applyLocalOffsetToWorld" => {
            law::apply_local_offset_to_world(f(&a[0]), f(&a[1]), v3(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]))
                .map_or_else(range, |r| nums(&r))
        }
        "normalizeSaveData" => {
            law::normalize_save_data(&untag(&a[0]), f(&a[1])).map_or_else(range, |d| serde_json::to_value(d).unwrap())
        }
        "normalizeHorseName" => json!(law::normalize_horse_name(a[0].as_str())),
        "resolveHorseNameInput" => json!(law::resolve_horse_name_input(a[0].as_str(), a[1].as_str())),
        "reconcileHorseNameOwnership" => json!(law::reconcile_horse_name_ownership(a[0].as_str(), b(&a[1]))),
        "formatHorseSubject" => json!(law::format_horse_subject(a[0].as_str(), b(&a[1]))),
        "formatHorseAndWagonSubject" => json!(law::format_horse_and_wagon_subject(a[0].as_str(), b(&a[1]))),
        "horseTargetLabel" => json!(law::horse_target_label(a[0].as_str())),
        "hccText" => Value::Array(law::HCC_TEXT.iter().map(|(k, v)| json!([k, v])).collect()),
        "hccConsts" => json!([
            law::LOG_PREFIX,
            law::HCC_VENDOR,
            law::WAGON_SAVE_VERSION,
            law::ACTIVATION_REACH,
            law::HITCHED_HORSE_LOCAL_Z,
            law::DEPLOY_CLEARANCE,
            fol::HITCH_JUMP_SPEED,
            wire::kind::FOLLOWING
        ]),
        "resolvePersistenceDisabledState" | "resolvePersistenceEnabledState" => {
            let r = if name == "resolvePersistenceDisabledState" {
                law::resolve_persistence_disabled_state(tm(&a[0]), b(&a[1]), b(&a[2]))
            } else {
                law::resolve_persistence_enabled_state(tm(&a[0]), b(&a[1]), b(&a[2]))
            };
            json!({ "WagonMode": r.wagon_mode, "HorseMode": r.horse_mode, "TransportMode": tm_str(r.transport_mode),
                    "RequiresHorseMessage": r.requires_horse_message })
        }
        "isPhysicalTransportStateValid" => {
            json!(law::is_physical_transport_state_valid(b(&a[0]), b(&a[1]), i(&a[2]), i(&a[3]), tm(&a[4])))
        }
        "canRefreshDirectCartTransport" => {
            json!(law::can_refresh_direct_cart_transport(tm(&a[0]), b(&a[1]), b(&a[2]), i(&a[3]), i(&a[4])))
        }
        "isWagonInventoryAccessible" => json!(law::is_wagon_inventory_accessible(b(&a[0]), b(&a[1]), b(&a[2]))),
        "isDungeonExitWagonAccessAllowed" => {
            json!(law::is_dungeon_exit_wagon_access_allowed(b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3])))
        }
        "interiorAccessRequiresMapPixelMatch" => json!(law::interior_access_requires_map_pixel_match(i(&a[0]))),
        "isUsableDungeonEntranceDoorPosition" => {
            json!(law::is_usable_dungeon_entrance_door_position(v3(&a[0]), opt_v3(&a[1])))
        }
        "isHitchedTeamFollowing" => json!(law::is_hitched_team_following(i(&a[0]), i(&a[1]))),
        "isAutonomousHorseFollowing" => json!(law::is_autonomous_horse_following(i(&a[0]), i(&a[1]))),
        "isDirectHitchedTeamMount" => json!(law::is_direct_hitched_team_mount(i(&a[0]), i(&a[1]), b(&a[2]))),
        "resolveHorseActivation" => json!(law::resolve_horse_activation(i(&a[0]), i(&a[1]), b(&a[2]), b(&a[3]))),
        "hccActionRows" => {
            serde_json::to_value(law::hcc_action_rows(a[0].as_str().unwrap(), i(&a[1]), i(&a[2]), b(&a[3]))).unwrap()
        }
        "shouldReconcileAfterTravelOptions" => {
            json!(law::should_reconcile_after_travel_options(b(&a[0]), b(&a[1]), b(&a[2]), i(&a[3]), i(&a[4])))
        }
        "resolveQuickMountMode" => tm_str(law::resolve_quick_mount_mode(i(&a[0]), b(&a[1]), b(&a[2]))),
        "isHorseCommandMode" => json!(law::is_horse_command_mode(a[0].as_str().unwrap())),
        "isHorseNamingMode" => json!(law::is_horse_naming_mode(a[0].as_str().unwrap())),
        "resolveInteriorEntryMode" => tm_str(law::resolve_interior_entry_mode(
            tm(&a[0]),
            b(&a[1]),
            tm(&a[2]),
            b(&a[3]),
            b(&a[4]),
            b(&a[5]),
            i(&a[6]),
        )),
        "isCartInteriorDeployment" => json!(law::is_cart_interior_deployment(b(&a[0]), tm(&a[1]))),
        "shouldDeployIndependentHorseForInterior" => {
            json!(law::should_deploy_independent_horse_for_interior(b(&a[0]), tm(&a[1]), i(&a[2]), b(&a[3])))
        }
        "clampInteriorWagonAccessDistance" => num(law::clamp_interior_wagon_access_distance(f(&a[0]))),
        "isWithinInteriorEntranceDistance" => json!(law::is_within_interior_entrance_distance(f(&a[0]), f(&a[1]))),
        "isPhysicalTeamWithinMountDistances" => {
            let (p, w, h) = (v3(&a[0]), v3(&a[1]), v3(&a[2]));
            let near = a[3].is_object().then(|| {
                let (fw, len) = (v3(&a[3]["f"]), f(&a[3]["len"]));
                move |to: V3| {
                    let t = jsmath::min(len, jsmath::max(0.0, (to[0] - w[0]) * fw[0] + (to[2] - w[2]) * fw[2]));
                    [w[0] + fw[0] * t, w[1], w[2] + fw[2] * t]
                }
            });
            let near_ref = near.as_ref().map(|n| n as &dyn Fn(V3) -> V3);
            json!(law::is_physical_team_within_mount_distances(p, w, h, near_ref))
        }
        "pickGround" | "pickGroundReject20" => {
            let hits: Vec<Hit> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| Hit { point: v3(&h["point"]), distance: f(&h["distance"]), normal: opt_v3(&h["normal"]) })
                .collect();
            let rej = |h: &Hit| h.distance > 20.0;
            let r = if name == "pickGround" {
                law::pick_ground(&hits, f(&a[1]), None)
            } else {
                law::pick_ground(&hits, f(&a[1]), Some(&rej))
            };
            r.map_or(Value::Null, |k| json!(k))
        }
        "isPreferredGround" => {
            json!(law::is_preferred_ground(f(&a[0]), f(&a[1]), f(&a[2]), b(&a[3]), f(&a[4]), f(&a[5])))
        }
        "followPath" => follow_path(a),
        "calculateFollowSpeed" => num(fol::calculate_follow_speed(f(&a[0]), f(&a[1]), b(&a[2]), f(&a[3]))),
        "acceleratedFollowSpeed" => num(fol::accelerated_follow_speed(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "observedPlayerSpeed" => num(fol::observed_player_speed(v3(&a[0]), v3(&a[1]), f(&a[2]), !b(&a[3]))),
        "hitchJumpReach" => num(fol::hitch_jump_reach(f(&a[0]))),
        "isQualifyingThreatState" => {
            json!(fol::is_qualifying_threat_state(b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]), b(&a[4])))
        }
        "shouldEnterCombatEvasion" => json!(fol::should_enter_combat_evasion(b(&a[0]), f(&a[1]) as usize)),
        "followController" => follow_controller(a),
        "hitchAxle" => {
            let (axle, dir) = fol::hitch_axle(v3(&a[0]), v3(&a[1]), f(&a[2]), v3(&a[3]));
            json!({ "axle": nums(&axle), "dir": nums(&dir) })
        }
        "yawBetween" => num(fol::yaw_between(v3(&a[0]), v3(&a[1]))),
        "yawed" => nums(&fol::yawed(v3(&a[0]), f(&a[1]))),
        "clampSteer" => num(fol::clamp_steer(f(&a[0]), f(&a[1]))),
        "bogieAxle" => {
            let r = fol::bogie_axle(v3(&a[0]), opt_v3(&a[1]), v3(&a[2]), f(&a[3]), bogie(&a[4]).unwrap(), v3(&a[5]));
            json!({ "axle": nums(&r.axle), "kingpin": nums(&r.kingpin), "dir": nums(&r.dir), "steer": num(r.steer) })
        }
        "steerToward" => num(fol::steer_toward(v3(&a[0]), v3(&a[1]), v3(&a[2]), bogie(&a[3]).unwrap())),
        "hitchedPose" => hitched_pose(a),
        "solveTwoWheelPose" => cart::solve_two_wheel_pose(v3(&a[0]), v3(&a[1]), v3(&a[2]), v3(&a[3]), f(&a[4]))
            .map_or(Value::Null, |(p, r)| json!({ "position": nums(&p), "rotation": nums(&r) })),
        "trailingPoseCache" => trailing_cache(a),
        "toFixed1" => json!(cart::to_fixed1(f(&a[0]))),
        "hccWireRecord" => wire::hcc_wire_record(view_of(&a[0]).as_ref(), &|p| [p[0] + 1000.5, p[1], p[2] - 77.25])
            .unwrap_or(Value::Null),
        "hccRecordKey" => json!(wire::hcc_record_key(Some(&untag(&a[0])))),
        "validHccRecord" => {
            wire::valid_hcc_record(&untag(&a[0])).map_or(Value::Null, |r| serde_json::to_value(r).unwrap())
        }
        "easeToward" => nums(&wire::ease_toward(opt_v3(&a[0]), v3(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "easeTowardDefaults" => nums(&wire::ease_toward(opt_v3(&a[0]), v3(&a[1]), f(&a[2]), 12.0, 20.0)),
        "hccHorseNameOnWire" => json!(wire::hcc_horse_name_on_wire(a[0].as_str())),
        other => panic!("no runner for {other}"),
    }
}

#[test]
fn mounts_match_the_js() {
    check("mounts.json", 9000, run);
}

#[test]
fn the_runtime_closures() {
    // hitchZ, deploySetback, hitchSetback: the classic wagon keeps the mod's numbers, a longer one its own
    assert_eq!(cart::hitch_z(None), 3.1);
    assert_eq!(cart::hitch_z(Some(-1.0)), 3.1);
    assert_eq!(cart::hitch_z(Some(f64::NAN)), 3.1);
    assert_eq!(cart::hitch_z(Some(7.1)), 7.1);
    assert_eq!(cart::deploy_setback(3.1), 2.5);
    assert_eq!(cart::deploy_setback(7.1), 8.1);
    assert_eq!(cart::hitch_setback(3.0), 2.5);
    assert_eq!(cart::hitch_setback(7.7), 7.7);
    // nearestOnWagon: along the run, clamped to it; the classic wagon's run is its anchor
    let a = [10.0, 1.0, 20.0];
    assert_eq!(cart::nearest_on_wagon(3.1, a, Some([0.0, 0.0, 1.0]), Some([0.0, 0.0, 25.0])), a);
    assert_eq!(cart::nearest_on_wagon(7.1, a, Some([0.0, 0.0, 2.0]), Some([0.0, 0.0, 22.0])), [10.0, 1.0, 22.0]);
    assert_eq!(cart::nearest_on_wagon(7.1, a, Some([0.0, 0.0, 1.0]), Some([0.0, 0.0, 99.0])), [10.0, 1.0, 24.0]);
    assert_eq!(cart::nearest_on_wagon(7.1, a, Some([0.0, 0.0, 1.0]), Some([0.0, 0.0, 0.0])), a);
    assert_eq!(cart::nearest_on_wagon(7.1, a, None, Some([0.0; 3])), a);
    assert_eq!(cart::nearest_on_wagon(7.1, a, Some([0.0, 5.0, 0.0]), Some([0.0; 3])), a);
    // poleEnd: no bogie or resting straight keeps the place; a turned bogie swings the horse about the kingpin
    let fw = [0.0, 0.0, 2.0];
    assert_eq!(cart::pole_end(a, fw, 7.1, None, 30.0), (a, fw));
    assert_eq!(cart::pole_end(a, fw, 7.1, Some(2.0), 0.0), (a, fw));
    assert_eq!(cart::pole_end(a, fw, 7.1, Some(2.0), f64::NAN), (a, fw));
    assert_eq!(cart::pole_end(a, fw, 2.0, Some(2.0), 30.0), (a, fw));
    let (at, s) = cart::pole_end(a, fw, 7.1, Some(2.0), 90.0);
    assert!((s[0] - 1.0).abs() < 1e-12 && s[2].abs() < 1e-12);
    assert!((at[0] - 15.1).abs() < 1e-12 && (at[2] - 14.9).abs() < 1e-12);
}
