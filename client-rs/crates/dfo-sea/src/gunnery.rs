//! The guns: a battery's lay and a volley's balls (`src/systems/naval/navalGunnery.js`, its tables in
//! `src/systems/naval/navalShips.js` and `src/systems/naval/shotKinds.js`). A receiver flies a peer's volley from its word with [`fly_from_word`], as
//! `src/scenes/naval/navalHost.js` `fireFromWord` does; the balls it flies hit nothing.

use dfo_motor::jsmath::{asin, atan2, hypot, sqrt, tan};

use crate::ballistics::{
    elevation_for_range, flat_unit, landing, launch_velocity, max_range, scatter, volley_random, DEG, SHOT_GRAVITY,
};
use crate::wire::Volley;

/// A gun's row (`src/systems/naval/navalShips.js` GUNS).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gun {
    pub speed: f64,
    pub min_el: f64,
    pub max_el: f64,
    pub reload: f64,
    pub yaw_spread: f64,
    pub pitch_spread: f64,
    pub radius: f64,
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
}

const fn gun(v: [f64; 10]) -> Gun {
    Gun {
        speed: v[0],
        min_el: v[1],
        max_el: v[2],
        reload: v[3],
        yaw_spread: v[4],
        pitch_spread: v[5],
        radius: v[6],
        hull: v[7],
        sail: v[8],
        crew: v[9],
    }
}

/// GUNS, by kind.
pub const GUNS: [(&str, Gun); 5] = [
    ("long", gun([62.0, -8.0, 15.0, 9.0, 1.6, 0.9, 0.11, 14.0, 3.0, 1.0])),
    ("swivel", gun([55.0, -10.0, 14.0, 4.0, 1.3, 0.8, 0.07, 5.0, 2.0, 2.0])),
    ("heavy", gun([68.0, -6.0, 15.0, 12.0, 2.0, 1.0, 0.15, 30.0, 4.0, 2.0])),
    ("chain", gun([58.0, -6.0, 16.0, 7.0, 2.2, 1.2, 0.13, 3.0, 16.0, 1.0])),
    ("barrel", gun([0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.5, 45.0, 6.0, 3.0])),
];

/// A gun's row by its kind.
pub fn gun_of(kind: &str) -> Option<Gun> {
    GUNS.iter().find(|g| g.0 == kind).map(|g| g.1)
}

/// A load's factors (`src/systems/naval/shotKinds.js` SHOT): speed, spread, sweep, reload, and its harm to hull, canvas and crew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Load {
    pub speed: f64,
    pub spread: f64,
    pub sweep: f64,
    pub reload: f64,
    pub hull: f64,
    pub sail: f64,
    pub crew: f64,
}

/// SHOT, by load.
pub const SHOT: [(&str, Load); 4] = [
    ("round", Load { speed: 1.0, spread: 1.0, sweep: 0.0, reload: 1.0, hull: 1.0, sail: 1.0, crew: 1.0 }),
    ("grape", Load { speed: 0.82, spread: 2.4, sweep: 0.45, reload: 0.9, hull: 0.2, sail: 0.6, crew: 4.0 }),
    ("chain", Load { speed: 0.9, spread: 1.6, sweep: 0.3, reload: 1.15, hull: 0.22, sail: 4.0, crew: 0.6 }),
    ("heated", Load { speed: 1.0, spread: 1.1, sweep: 0.0, reload: 1.6, hull: 0.85, sail: 0.8, crew: 1.0 }),
];

fn load_row(s: &str) -> Load {
    SHOT.iter().find(|l| l.0 == s).map_or(SHOT[0].1, |l| l.1)
}

/// A bore's own load.
pub fn natural_shot(gun_kind: &str) -> &'static str {
    if gun_kind == "chain" {
        "chain"
    } else {
        "round"
    }
}

/// A known load, or `round`.
pub fn shot_id(s: &str) -> &'static str {
    SHOT.iter().find(|l| l.0 == s).map_or("round", |l| l.0)
}

/// The load a gun fires for a deck's `shot` (`None` for a barrel).
pub fn load_of(gun_kind: &str, shot: Option<&str>) -> Option<&'static str> {
    if gun_kind == "barrel" {
        return None;
    }
    Some(match shot {
        None => natural_shot(gun_kind),
        Some(s) => shot_id(s),
    })
}

/// The gun as it fires `shot`: its row with the load's factors over its natural load's.
pub fn shot_gun(gun_kind: &str, gun: Gun, shot: Option<&str>) -> Gun {
    let own = natural_shot(gun_kind);
    let s = shot.map_or(own, shot_id);
    if gun_kind == "barrel" || s == own {
        return gun;
    }
    let (a, o) = (load_row(s), load_row(own));
    Gun {
        speed: gun.speed * (a.speed / o.speed),
        yaw_spread: gun.yaw_spread * (a.spread / o.spread),
        pitch_spread: gun.pitch_spread * (a.spread / o.spread),
        radius: gun.radius + (a.sweep - o.sweep).max(0.0),
        reload: gun.reload * (a.reload / o.reload),
        hull: gun.hull * (a.hull / o.hull),
        sail: gun.sail * (a.sail / o.sail),
        crew: gun.crew * (a.crew / o.crew),
        ..gun
    }
}

/// The part of a hull's build the guns and the helm read (`src/systems/naval/navalShips.js` HULL_BUILDS, the port's own hulls).
///
/// The mod's own builds (MOD_BUILDS) stand in only while a hull's own model failed to load; that switch is the
/// drawing thread's, and this table is the hulls that stand by default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HullBuild {
    pub gun: Option<&'static str>,
    pub broadside: &'static [[f64; 3]],
    pub bow: Option<(&'static str, &'static [[f64; 3]])>,
    pub stern: Option<(&'static str, &'static [[f64; 3]])>,
    pub bow_z: f64,
    pub aft_z: f64,
    pub half_width: f64,
    pub sail_way: f64,
}

/// HULL_BUILDS by hull: Rowboat, Large Boat, Small Ship, Large Galley, Carrack.
pub const HULL_BUILDS: [HullBuild; 5] = [
    HullBuild {
        gun: None,
        broadside: &[],
        bow: None,
        stern: None,
        bow_z: 2.94,
        aft_z: -2.14,
        half_width: 1.08,
        sail_way: 1.0,
    },
    HullBuild {
        gun: Some("swivel"),
        broadside: &[[2.65, 2.62, -2.3], [2.65, 2.62, 0.3], [2.65, 2.62, 2.3]],
        bow: Some(("swivel", &[[-0.35, 2.62, 6.25]])),
        stern: None,
        bow_z: 6.24,
        aft_z: -6.24,
        half_width: 2.03,
        sail_way: 1.0,
    },
    HullBuild {
        gun: Some("long"),
        broadside: &[
            [5.949, 2.2435, -7.595],
            [5.949, 2.2435, -4.417],
            [5.949, 2.2435, -0.714],
            [5.949, 2.2435, 2.8105],
            [5.949, 2.2435, 6.5135],
        ],
        bow: Some(("chain", &[[-1.15, 7.45, 19.15], [1.15, 7.45, 19.15]])),
        stern: Some(("barrel", &[[0.0, 5.4, -20.6]])),
        bow_z: 21.93,
        aft_z: -19.91,
        half_width: 5.86,
        sail_way: 1.0,
    },
    HullBuild {
        gun: Some("long"),
        broadside: &[[9.3, 11.1, -20.0], [9.3, 11.1, -8.0], [9.3, 11.1, 4.0], [9.3, 11.1, 16.0]],
        bow: Some(("heavy", &[[-1.6, 8.3, 45.0], [0.0, 8.3, 46.0], [1.6, 8.3, 45.0]])),
        stern: None,
        bow_z: 51.27,
        aft_z: -41.89,
        half_width: 11.17,
        sail_way: 0.5,
    },
    HullBuild {
        gun: Some("long"),
        broadside: &[
            [6.785, 3.4982, -9.2435],
            [6.785, 3.4982, -5.6075],
            [6.785, 3.4982, -1.3762],
            [6.785, 3.4982, 2.6505],
            [6.785, 3.4982, 6.8825],
        ],
        bow: Some(("chain", &[[-1.15, 9.95, 20.45], [1.15, 9.95, 20.45]])),
        stern: Some(("barrel", &[[0.0, 8.9, -23.6]])),
        bow_z: 26.14,
        aft_z: -23.31,
        half_width: 6.7,
        sail_way: 1.0,
    },
];

/// A hull's build; an unknown hull reads the Rowboat's, as `hullBuild` does.
pub fn hull_build(hull: i64) -> &'static HullBuild {
    usize::try_from(hull).ok().and_then(|h| HULL_BUILDS.get(h)).unwrap_or(&HULL_BUILDS[0])
}

/// A battery: its gun kind and its muzzles in the root's frame (`batteryOf`), or `None` where the hull has none.
pub fn battery_of(hull: i64, side: &str) -> Option<(&'static str, Vec<[f64; 3]>)> {
    let b = hull_build(hull);
    match side {
        "starboard" | "port" => {
            let gun = b.gun?;
            if b.broadside.is_empty() {
                return None;
            }
            let s = if side == "port" { -1.0 } else { 1.0 };
            Some((gun, b.broadside.iter().map(|m| [m[0] * s, m[1], m[2]]).collect()))
        }
        "bow" | "stern" => {
            let (gun, muzzles) = if side == "bow" { b.bow? } else { b.stern? };
            Some((gun, muzzles.to_vec()))
        }
        _ => None,
    }
}

/// `src/world/quat.js` quatRotate: `v` turned by the unit quaternion `q` ([x, y, z, w]).
pub fn quat_rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = q;
    let uv = [y * v[2] - z * v[1], z * v[0] - x * v[2], x * v[1] - y * v[0]];
    let uuv = [y * uv[2] - z * uv[1], z * uv[0] - x * uv[2], x * uv[1] - y * uv[0]];
    [v[0] + 2.0 * (w * uv[0] + uuv[0]), v[1] + 2.0 * (w * uv[1] + uuv[1]), v[2] + 2.0 * (w * uv[2] + uuv[2])]
}

/// A ship's root pose, as the aim reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub velocity: Option<[f64; 3]>,
    pub hull: i64,
}

/// What a battery lays on (`aimSolution`'s look and options): with no look, a range, a world point, the height the
/// lay meets; with a look, `at` (a point on a ship the look met) or else `look` (the camera's ray, laid on the sea).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lay {
    pub range: Option<f64>,
    pub target: Option<[f64; 3]>,
    pub target_y: Option<f64>,
    pub shot: Option<String>,
    pub at: Option<[f64; 3]>,
    pub look: Option<Look>,
}

/// The camera's ray as the aim reads it: where the eye is and where it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub origin: [f64; 3],
    pub dir: [f64; 3],
}

/// The most the zone moves out a degree of the look's pitch (m), `AIM_SLOPE`.
pub const AIM_SLOPE: f64 = 30.0;
/// The bow's arc and the stern's either side of the keel line (degrees), `BOW_ARC` and `STERN_ARC`.
pub const BOW_ARC: f64 = 35.0;
pub const STERN_ARC: f64 = 40.0;

/// How far out on the flat a look lays (m from the eye's foot) for its pitch (radians, down negative) and the eye's
/// height over the sea (`lookReach`): where it meets the sea while that point moves less than AIM_SLOPE a degree,
/// and past that straight on at AIM_SLOPE.
pub fn look_reach(pitch: f64, h: f64) -> f64 {
    let slope = AIM_SLOPE / DEG;
    let hh = dfo_motor::jsmath::max(0.5, h);
    let p0 = asin(dfo_motor::jsmath::min(1.0, sqrt(hh / slope)));
    let dip = -pitch;
    if dip >= p0 {
        hh / tan(dip)
    } else {
        hh / tan(p0) + slope * (p0 - dip)
    }
}

/// The ship's forward and starboard in the world, flat and unit (`shipAxes`).
pub fn ship_axes(rotation: [f64; 4]) -> ([f64; 3], [f64; 3]) {
    let f = flat_unit(quat_rotate(rotation, [0.0, 0.0, 1.0])).unwrap_or([0.0, 0.0, 1.0]);
    (f, [f[2], 0.0, -f[0]])
}

/// The look's bearing off the bow in degrees, starboard positive; a look straight up or down has none (`bearingOf`).
pub fn bearing_of(look_dir: [f64; 3], rotation: [f64; 4]) -> f64 {
    let Some(l) = flat_unit(look_dir) else { return 0.0 };
    let (f, r) = ship_axes(rotation);
    atan2(l[0] * r[0] + l[2] * r[2], l[0] * f[0] + l[2] * f[2]) / DEG
}

/// The battery a bearing lays (`sideForBearing`).
pub fn side_for_bearing(bearing: f64) -> &'static str {
    let a = bearing.abs();
    if a <= BOW_ARC {
        "bow"
    } else if a >= 180.0 - STERN_ARC {
        "stern"
    } else if bearing > 0.0 {
        "starboard"
    } else {
        "port"
    }
}

/// One battery's aim (`aimSolution`).
#[derive(Debug, Clone, PartialEq)]
pub struct Solution {
    pub side: String,
    pub gun: &'static str,
    pub barrel: bool,
    pub shot: Option<&'static str>,
    pub elevation: f64,
    pub range: f64,
    pub max_range: f64,
    pub dir: [f64; 3],
    pub muzzles: Vec<[f64; 3]>,
    pub launches: Vec<([f64; 3], [f64; 3])>,
    /// Each launch's `(t, point)` where it meets the sea, or `None`.
    pub landings: Vec<Option<(f64, [f64; 3])>>,
    pub width: f64,
    pub look_point: Option<[f64; 3]>,
}

fn side_dir(side: &str) -> [f64; 3] {
    match side {
        "starboard" => [1.0, 0.0, 0.0],
        "port" => [-1.0, 0.0, 0.0],
        "bow" => [0.0, 0.0, 1.0],
        _ => [0.0, 0.0, -1.0],
    }
}

/// The aim for one battery (`aimSolution`).
pub fn aim_solution(ship: &Pose, side: &str, sea_y: f64, lay: &Lay) -> Option<Solution> {
    let (gun_kind, local) = battery_of(ship.hull, side)?;
    let load = load_of(gun_kind, lay.shot.as_deref());
    let gun = shot_gun(gun_kind, gun_of(gun_kind)?, load);
    let to_world = |p: &[f64; 3]| {
        let r = quat_rotate(ship.rotation, *p);
        [ship.position[0] + r[0], ship.position[1] + r[1], ship.position[2] + r[2]]
    };
    let muzzles: Vec<[f64; 3]> = local.iter().map(to_world).collect();
    let dir = flat_unit(quat_rotate(ship.rotation, side_dir(side))).unwrap_or([0.0, 0.0, 1.0]);
    if gun_kind == "barrel" {
        let drops = muzzles.iter().map(|m| Some((0.0, [m[0] + dir[0] * 1.5, sea_y, m[2] + dir[2] * 1.5]))).collect();
        return Some(Solution {
            side: side.into(),
            gun: gun_kind,
            barrel: true,
            shot: None,
            elevation: 0.0,
            range: 1.5,
            max_range: 1.5,
            dir,
            muzzles,
            launches: vec![],
            landings: drops,
            width: 1.0,
            look_point: None,
        });
    }
    let n = muzzles.len() as f64;
    let c = muzzles.iter().fold([0.0; 3], |s, m| [s[0] + m[0] / n, s[1] + m[1] / n, s[2] + m[2] / n]);
    let dy = c[1] - sea_y;
    let (hi, lo) = (gun.max_el * DEG, gun.min_el * DEG);
    let far = max_range(gun.speed, dy, hi, SHOT_GRAVITY);
    let mut want = lay.range;
    let mut look_point = None;
    let mut lay_dy = dy;
    if lay.at.is_none() && lay.look.is_none() {
        if let Some(t) = lay.target {
            want = Some((t[0] - c[0]) * dir[0] + (t[2] - c[2]) * dir[2]);
        }
        if let Some(ty) = lay.target_y.filter(|y| y.is_finite()) {
            lay_dy = c[1] - ty;
        }
    }
    if let Some(at) = lay.at {
        look_point = Some(at);
        want = Some((at[0] - c[0]) * dir[0] + (at[2] - c[2]) * dir[2]);
        lay_dy = c[1] - at[1];
    } else if let Some(look) = lay.look {
        // the sea: the look's reach out along its own bearing, measured out from the guns along the fire
        let d = look.dir;
        let l = hypot(&d);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        let s = d[1] / l;
        let reach = look_reach(
            asin(if s < -1.0 {
                -1.0
            } else if s > 1.0 {
                1.0
            } else {
                s
            }),
            look.origin[1] - sea_y,
        );
        let flat = flat_unit(d).unwrap_or(dir);
        let p = [look.origin[0] + flat[0] * reach, sea_y, look.origin[2] + flat[2] * reach];
        look_point = Some(p);
        want = Some((p[0] - c[0]) * dir[0] + (p[2] - c[2]) * dir[2]);
    }
    let elevation = match want {
        None => lo,
        Some(w) if w <= 0.0 => lo,
        Some(w) => elevation_for_range(w, gun.speed, lay_dy, lo, hi, SHOT_GRAVITY),
    };
    let launches: Vec<([f64; 3], [f64; 3])> =
        muzzles.iter().map(|&p0| (p0, launch_velocity(dir, elevation, gun.speed, ship.velocity))).collect();
    let landings: Vec<Option<(f64, [f64; 3])>> =
        launches.iter().map(|l| landing(l.0, l.1, sea_y, SHOT_GRAVITY)).collect();
    let reached: Vec<&(f64, [f64; 3])> = landings.iter().flatten().collect();
    let mean = if reached.is_empty() {
        0.0
    } else {
        reached.iter().fold(0.0, |s, l| s + hypot(&[l.1[0] - c[0], l.1[2] - c[2]])) / reached.len() as f64
    };
    Some(Solution {
        side: side.into(),
        gun: gun_kind,
        barrel: false,
        shot: load,
        elevation,
        range: mean,
        max_range: far,
        dir,
        muzzles,
        launches,
        landings,
        width: dfo_motor::jsmath::max(2.0, 2.0 * mean * tan(gun.yaw_spread * DEG)),
        look_point,
    })
}

/// A volley's gun-to-gun ripple (s).
pub const RIPPLE_S: f64 = 0.09;

/// One ball of a volley: when it leaves, from where, how fast.
#[derive(Debug, Clone, PartialEq)]
pub struct Launch {
    pub delay: f64,
    pub p0: [f64; 3],
    pub v0: [f64; 3],
    pub gun: &'static str,
    pub shot: Option<&'static str>,
    pub weight: f64,
    pub index: usize,
}

/// The balls of one volley (`volleyLaunches`): each muzzle's lay bent on the volley's own draw.
pub fn volley_launches(
    solution: &Solution,
    seed: f64,
    skill: f64,
    carry: Option<[f64; 3]>,
    weight: f64,
) -> Vec<Launch> {
    if solution.barrel {
        return vec![];
    }
    let w = if weight.is_finite() && weight > 0.0 { weight } else { 1.0 };
    let shot = load_of(solution.gun, solution.shot);
    let Some(row) = gun_of(solution.gun) else { return vec![] };
    let gun = shot_gun(solution.gun, row, shot);
    let mut rand = volley_random(seed);
    let k = {
        let v = 1.5 - skill;
        if v < 0.4 {
            0.4
        } else if v > 1.5 {
            1.5
        } else {
            v
        }
    };
    let c = carry.unwrap_or([0.0; 3]);
    solution
        .muzzles
        .iter()
        .enumerate()
        .map(|(index, p0)| {
            let (dir, el) =
                scatter(solution.dir, solution.elevation, gun.yaw_spread * k, gun.pitch_spread * k, &mut rand);
            let delay = index as f64 * RIPPLE_S;
            Launch {
                delay,
                p0: [p0[0] + c[0] * delay, p0[1] + c[1] * delay, p0[2] + c[2] * delay],
                v0: launch_velocity(dir, el, gun.speed, carry),
                gun: solution.gun,
                shot,
                weight: w,
                index,
            }
        })
        .collect()
}

/// `src/systems/naval/navalAI.js` quatOfYaw: the root's rotation for a yaw about +y.
pub fn quat_of_yaw(yaw: f64) -> [f64; 4] {
    [0.0, dfo_motor::jsmath::sin(yaw / 2.0), 0.0, dfo_motor::jsmath::cos(yaw / 2.0)]
}

/// A peer's volley flown from its word (`src/scenes/naval/navalHost.js` `fireFromWord`), from the word's pose: `v.pos` already in the
/// scene frame. `weight` is the broadside's ([`ship_battery_weight`]). The balls hit nothing on this client.
///
/// Not ported: the JS flies from the shooter's drawn copy when it has one (set back by her way over the volley's
/// age) and lays the guns with her drawn heel (`heeled`); both are the drawing thread's.
pub fn fly_from_word(v: &Volley, sea_y: f64, weight: f64) -> Vec<Launch> {
    let pose = Pose { position: v.pos, rotation: quat_of_yaw(v.yaw), velocity: Some(v.vel), hull: v.hull };
    let lay = Lay { range: Some(1.0), shot: v.shot.map(str::to_string), ..Lay::default() };
    let Some(mut solution) = aim_solution(&pose, v.side, sea_y, &lay) else { return vec![] };
    if solution.barrel {
        return vec![];
    }
    let Some(g) = gun_of(solution.gun) else { return vec![] };
    let (lo, hi) = (g.min_el * DEG, g.max_el * DEG);
    solution.elevation = if v.elevation < lo {
        lo
    } else if v.elevation > hi {
        hi
    } else {
        v.elevation
    };
    volley_launches(&solution, v.seed as f64, v.skill, Some(v.vel), weight)
}

/// The broadside counts of the mod's own builds (`src/systems/naval/navalShips.js` MOD_BUILDS) a port hull stands in for, by hull.
const MOD_BROADSIDES: [(i64, f64); 3] = [(1, 3.0), (2, 6.0), (4, 7.0)];

/// The weight of metal each ball of a broadside throws: the mod's broadside over the port hull's ports
/// (`playerBatteryWeight`), a player's boat's and any carrack's; 1 for every other battery (`shipBatteryWeight`).
pub fn ship_battery_weight(hull: i64, side: &str, player: bool) -> f64 {
    if !(player || hull == 4) || !(side == "starboard" || side == "port") {
        return 1.0;
    }
    match MOD_BROADSIDES.iter().find(|m| m.0 == hull) {
        Some(&(_, n)) => n / dfo_motor::jsmath::max(1.0, hull_build(hull).broadside.len() as f64),
        None => 1.0,
    }
}
