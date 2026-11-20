//! How a ship answers her helm and her canvas (`src/systems/helmWay.js`, `src/systems/naval/navalAI.js` `helm`,
//! `moveShip`, `drift`), and how a peer's boat is led between her words (`src/scenes/comeSailAway/comeSailAwayPeers.js`
//! `glideToward`, `wayOver`). Bit for bit with the JS.
//!
//! CLIENT-DECIDES (`src/systems/naval/navalAI.js:1391` `helm`, `:1471` `moveShip`): the sea's ships are sailed by
//! the client that stands them (see `wire::claim_beats`). To own it the game server would run the captains and say
//! each ship's pose; the readers would then lead her as they lead a peer's boat.

use dfo_motor::jsmath::{atan2, cos, exp, hypot, sin};

use crate::gunnery::hull_build;

const PI: f64 = std::f64::consts::PI;
/// A degree in radians.
pub const DEG: f64 = PI / 180.0;

/// HELM_WAY: the responsive helm's figures.
pub const STEER_FLOOR: f64 = 3.0;
pub const STEER_PEAK: f64 = 14.0;
pub const STEER_PEAK_V: f64 = 4.5;
/// The wind a ship's way is rated at, and the bounds of the share another wind makes of it.
pub const WIND_RATED: f64 = 1.5;
pub const WIND_SHARE: [f64; 2] = [0.3, 2.0];
/// A hull's own helm, by hull.
pub const HULL_HELM: [f64; 5] = [1.0, 1.0, 0.75, 0.25, 0.75];
/// POINT_OF_SAIL: running, the quarter (degrees), head to wind.
pub const POINT_OF_SAIL: (f64, f64, f64) = (0.9, 45.0, 0.55);

pub const OARS_FLOOR: f64 = 0.55;
pub const ACCEL: f64 = 1.0;
pub const DECEL: f64 = 0.6;
pub const CLOSE_HAULED: f64 = 135.0;
pub const TURN_TAU: [f64; 5] = [0.5, 0.6, 1.0, 1.5, 1.2];
pub const TURN_FLOOR: f64 = 1.0;
pub const OARS_TURN: f64 = 6.0;
pub const TURN_SPEED_LOSS: f64 = 0.25;
pub const HEEL_TURN: f64 = 0.15;
pub const HEEL_WIND: f64 = 2.0;
pub const HEEL_MAX: f64 = 12.0;
pub const HEEL_OMEGA: f64 = 2.2;
pub const HEEL_ZETA: f64 = 0.55;
pub const WEAR_BELOW: f64 = 0.45;
pub const TACK_CARRY: f64 = 0.8;
pub const TACK_FROM: f64 = 110.0;
pub const IRONS_DEG: f64 = 30.0;
pub const IRONS_WAY: f64 = 1.0;
pub const PAYOFF_TURN: f64 = 4.0;
pub const SWEEP_TURN: f64 = 10.0;
pub const AGROUND_WAY: f64 = 0.3;
pub const AGROUND_S: f64 = 2.0;
pub const ADRIFT_SPEED: f64 = 0.35;

const LARGE_GALLEY: i64 = 3;
const ROWBOAT: i64 = 0;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
fn js_min(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::min(a, b)
}
fn js_max(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::max(a, b)
}
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// `world/mat4.js` wrapAngle: into (-PI, PI].
pub fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

/// A heading's forward on the water.
pub fn forward_of_yaw(yaw: f64) -> [f64; 3] {
    [sin(yaw), 0.0, cos(yaw)]
}

/// The steerage of a hull making `v` m/s (`steerage`).
pub fn steerage(v: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    let x = js_max(0.0, v) / STEER_PEAK_V;
    STEER_FLOOR + (STEER_PEAK - STEER_FLOOR) * x * exp(1.0 - x)
}

/// The share of her rated way a wind of `wind_len` gives, bounded (`windShare`).
pub fn wind_share(wind_len: f64) -> f64 {
    clamp(wind_len / WIND_RATED, WIND_SHARE[0], WIND_SHARE[1])
}

/// SAIL-FREE: the wind her canvas feels (`seaWind`).
pub fn sea_wind(wind_len: f64) -> f64 {
    if wind_len > 0.0 {
        WIND_RATED * wind_share(wind_len)
    } else {
        0.0
    }
}

/// The player's point of sail's share of her best way, `off_run` degrees off the run (`pointOfSail`).
pub fn point_of_sail(off_run: f64) -> f64 {
    let o = if off_run.is_nan() { 0.0 } else { off_run };
    let d = js_min(180.0, o.abs());
    let (run, quarter, head) = POINT_OF_SAIL;
    if d <= quarter {
        return run + ((1.0 - run) * (1.0 - cos((PI * d) / quarter))) / 2.0;
    }
    head + ((1.0 - head) * (1.0 + cos((PI * (d - quarter)) / (180.0 - quarter)))) / 2.0
}

/// A captain's point of sail's share of her best way, `off_run` radians off the run (`windFactor`).
pub fn wind_factor(off_run: f64) -> f64 {
    let d = off_run.abs() / DEG;
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * clamp(t, 0.0, 1.0);
    if d <= 40.0 {
        return 0.85;
    }
    if d <= 100.0 {
        return lerp(0.85, 1.0, (d - 40.0) / 60.0);
    }
    if d <= 135.0 {
        return lerp(1.0, 0.7, (d - 100.0) / 35.0);
    }
    if d <= 150.0 {
        return lerp(0.7, 0.35, (d - 135.0) / 15.0);
    }
    lerp(0.35, 0.08, (d - 150.0) / 30.0)
}

/// The angle between a heading and where the wind blows to (`offRunOf`).
pub fn off_run_of(yaw: f64, wind: Option<[f64; 3]>) -> f64 {
    let w = wind.unwrap_or([0.0; 3]);
    let wl = hypot(&[w[0], w[2]]);
    if wl < 1e-6 {
        return PI / 2.0;
    }
    wrap_angle(yaw - atan2(w[0], w[2])).abs()
}

/// A hull's length off its build (m).
pub fn hull_length(hull: i64) -> f64 {
    let b = hull_build(hull);
    b.bow_z - b.aft_z
}

/// A captain's ship, as her helm reads and moves her: the fields of `createSeaShip` the helm touches.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaShip {
    pub hull: i64,
    /// Her class's best way (m/s) and handiness (degrees a second).
    pub cls_speed: f64,
    pub cls_turn: f64,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub speed: f64,
    pub turn_now: f64,
    pub sails: f64,
    pub heel: f64,
    pub yaw_rate: f64,
    pub heel_vel: f64,
    pub sweeps: f64,
    pub aground: f64,
    /// A turn through the wind's eye she has committed to: `Some((true, rate))` a tack gone in at `rate`, `Some((false,
    /// _))` a wear.
    pub turn_way: Option<(bool, f64)>,
    /// The lookout's heading off the land (`avoid.heading`), the side it found open (`avoid.dir`), its next sounding.
    pub avoid_heading: Option<f64>,
    pub avoid_dir: f64,
    pub avoid_at: f64,
    /// The way her canvas left allows (`damage.wayShare()`).
    pub way_share: f64,
}

/// The most she turns at `v` m/s (`turnRateAt`).
pub fn turn_rate_at(ship: &SeaShip, v: f64) -> f64 {
    let floor = (if ship.hull == LARGE_GALLEY { OARS_TURN } else { TURN_FLOOR }) * DEG;
    let helm = usize::try_from(ship.hull).ok().and_then(|h| HULL_HELM.get(h)).copied().unwrap_or(1.0);
    js_min(ship.cls_turn * DEG, js_max(floor, helm * steerage(v) * DEG))
}

/// The most she turns now.
pub fn max_turn_rate(ship: &SeaShip) -> f64 {
    turn_rate_at(ship, ship.speed)
}

/// The circle she turns on at her class's way (`turnRadius`).
pub fn turn_radius(ship: &SeaShip) -> f64 {
    js_max(hull_length(ship.hull) * 0.5, ship.cls_speed / turn_rate_at(ship, ship.cls_speed))
}

/// Her world velocity (`velocityOf`).
pub fn velocity_of(ship: &SeaShip) -> [f64; 3] {
    let f = forward_of_yaw(ship.yaw);
    [f[0] * ship.speed, 0.0, f[2] * ship.speed]
}

fn pace_of(ship: &SeaShip, wind: Option<[f64; 3]>) -> f64 {
    let w = wind.unwrap_or([0.0; 3]);
    ship.cls_speed * wind_share(hypot(&[w[0], w[2]])) * ship.way_share
}

/// The helm and the way (`helm`): the turn eased toward `want`, her way toward what the wind and her canvas give
/// (`power` 0 for none), the heel on its spring.
pub fn helm(ship: &mut SeaShip, want: f64, dt: f64, wind: Option<[f64; 3]>, power: f64, lead: f64) {
    let mut max_rate = max_turn_rate(ship);
    let tau = usize::try_from(ship.hull).ok().and_then(|h| TURN_TAU.get(h)).copied().unwrap_or(1.0);
    let mut err = wrap_angle(want - ship.yaw);
    let w = wind.unwrap_or([0.0; 3]);
    let wl0 = hypot(&[w[0], w[2]]);
    if power > 0.0 && ship.hull != LARGE_GALLEY && (ship.sweeps == 0.0 || ship.sweeps.is_nan()) && wl0 > 1e-6 {
        let to_eye = wrap_angle(atan2(w[0], w[2]) + PI - ship.yaw);
        let through = sign(to_eye) == sign(err) && to_eye.abs() < err.abs();
        let off = off_run_of(ship.yaw, wind);
        if let Some((tack, _)) = ship.turn_way {
            if err.abs() < 20.0 * DEG || (!through && tack && off <= CLOSE_HAULED * DEG) {
                ship.turn_way = None;
            }
        }
        if ship.turn_way.is_none() && through {
            ship.turn_way = Some(if ship.speed >= WEAR_BELOW * pace_of(ship, wind) && off >= TACK_FROM * DEG {
                (true, max_rate)
            } else {
                (false, 0.0)
            });
        }
        if matches!(ship.turn_way, Some((false, _))) && through {
            err -= sign(err) * 2.0 * PI;
        }
        if let Some((true, rate)) = ship.turn_way {
            max_rate = js_max(max_rate, js_min(ship.cls_turn * DEG, TACK_CARRY * rate));
        }
        if to_eye.abs() < IRONS_DEG * DEG && ship.speed < IRONS_WAY {
            max_rate = js_max(max_rate, PAYOFF_TURN * DEG);
        }
    } else {
        ship.turn_way = None;
    }
    if ship.avoid_heading.is_some() || ship.aground > 0.0 {
        max_rate = js_max(max_rate, PAYOFF_TURN * DEG);
        ship.turn_way = None;
    }
    if power > 0.0 && ship.sweeps > 0.0 {
        max_rate = js_max(max_rate, SWEEP_TURN * DEG);
    }
    if ship.avoid_dir != 0.0 && !ship.avoid_dir.is_nan() {
        if err.abs() < 30.0 * DEG {
            ship.avoid_dir = 0.0;
        } else if sign(err) != ship.avoid_dir && err.abs() > 90.0 * DEG {
            err -= sign(err) * 2.0 * PI;
        }
    }
    let cmd = clamp(err / (4.0 * tau) + lead, -max_rate, max_rate);
    if dt > 0.0 {
        ship.yaw_rate += (cmd - ship.yaw_rate) * (1.0 - exp(-dt / tau));
    }
    ship.yaw_rate = clamp(ship.yaw_rate, -max_rate, max_rate);
    ship.yaw = wrap_angle(ship.yaw + ship.yaw_rate * dt);
    ship.turn_now = ship.yaw_rate;
    if power > 0.0 {
        let mut best = ship.cls_speed * wind_factor(off_run_of(ship.yaw, wind)) * wind_share(wl0) * ship.way_share;
        if ship.hull == LARGE_GALLEY {
            best = js_max(best, ship.cls_speed * OARS_FLOOR);
        }
        if ship.hull == ROWBOAT {
            best = 0.0;
        }
        let helm_share = if max_rate > 0.0 { js_min(1.0, ship.yaw_rate.abs() / max_rate) } else { 0.0 };
        let sailed = best * ship.sails * (1.0 - TURN_SPEED_LOSS * helm_share);
        let target = js_max(sailed, ship.sweeps) * if ship.aground > 0.0 { AGROUND_WAY } else { 1.0 };
        let way = hull_build(ship.hull).sail_way;
        ship.speed = if ship.speed < target {
            js_min(target, ship.speed + ACCEL * way * dt)
        } else {
            js_max(target, ship.speed - DECEL * way * dt)
        };
    }
    ship.aground = js_max(0.0, ship.aground - dt);
    let cross = w[0] * cos(ship.yaw) - w[2] * sin(ship.yaw);
    let want2 = clamp(
        -HEEL_TURN * ship.speed * (ship.yaw_rate / DEG) + HEEL_WIND * (cross / WIND_RATED) * ship.sails,
        -HEEL_MAX,
        HEEL_MAX,
    );
    let mut t = dt;
    while t > 1e-9 {
        let h = js_min(t, 0.05);
        ship.heel_vel +=
            (HEEL_OMEGA * HEEL_OMEGA * (want2 - ship.heel) - 2.0 * HEEL_ZETA * HEEL_OMEGA * ship.heel_vel) * h;
        ship.heel += ship.heel_vel * h;
        t -= h;
    }
}

/// The ship moves along her heading unless her stem or a shoulder would stand on land (`moveShip`). `is_water` is
/// `None` where the sea has no land.
pub fn move_ship(ship: &mut SeaShip, dt: f64, is_water: Option<&dyn Fn(f64, f64) -> bool>) {
    let f = forward_of_yaw(ship.yaw);
    let step = ship.speed * dt;
    if let Some(is_water) = is_water {
        if step > 0.0 {
            let b = hull_build(ship.hull);
            let nx = ship.pos[0] + f[0] * step;
            let nz = ship.pos[2] + f[2] * step;
            let r = [f[2], -f[0]];
            let sh = b.bow_z * 0.55;
            let w = b.half_width;
            let clear = is_water(nx + f[0] * b.bow_z, nz + f[2] * b.bow_z)
                && is_water(nx + f[0] * sh + r[0] * w, nz + f[2] * sh + r[1] * w)
                && is_water(nx + f[0] * sh - r[0] * w, nz + f[2] * sh - r[1] * w);
            if !clear {
                ship.speed = js_min(ship.speed, AGROUND_WAY * ship.cls_speed);
                ship.aground = AGROUND_S;
                ship.avoid_at = f64::NEG_INFINITY;
                return;
            }
        }
    }
    ship.pos[0] += f[0] * step;
    ship.pos[2] += f[2] * step;
}

/// A prize cast adrift goes where the wind takes her, never onto the land (`drift`).
pub fn drift(ship: &mut SeaShip, dt: f64, wind: Option<[f64; 3]>, is_water: &dyn Fn(f64, f64) -> bool) {
    let w = wind.unwrap_or([0.0; 3]);
    let wl = hypot(&[w[0], w[2]]);
    if wl < 1e-6 {
        return;
    }
    let s = (ADRIFT_SPEED * dt) / wl;
    let x = ship.pos[0] + w[0] * s;
    let z = ship.pos[2] + w[2] * s;
    if is_water(x, z) {
        ship.pos[0] = x;
        ship.pos[2] = z;
    }
}

/// A peer's boat: how fast the shown pose catches the led one.
pub const CSA_PEER_CATCH: f64 = 1.0;
pub const CSA_PEER_CATCH_MPS: f64 = 0.3;
pub const CSA_PEER_CATCH_SHARE: f64 = 0.25;
pub const CSA_PEER_SNAP_M: f64 = 20.0;
pub const CSA_PEER_SNAP_S: f64 = 2.5;

/// How far off her led pose a peer's boat is snapped rather than glided (`peerSnapM`).
pub fn peer_snap_m(v: Option<[f64; 3]>) -> f64 {
    let v = v.unwrap_or([0.0; 3]);
    js_max(CSA_PEER_SNAP_M, hypot(&[v[0], v[2]]) * CSA_PEER_SNAP_S)
}

/// The shown pose eased toward the led one (`glideToward`), `way` her speed.
pub fn glide_toward(shown: [f64; 3], target: [f64; 3], dt: f64, way: f64) -> [f64; 3] {
    let d = js_max(0.0, dt);
    let ex = target[0] - shown[0];
    let ez = target[2] - shown[2];
    let off = hypot(&[ex, ez]);
    let take = if off > 1e-9 {
        js_min(off * (1.0 - exp(-CSA_PEER_CATCH * d)), (CSA_PEER_CATCH_MPS + CSA_PEER_CATCH_SHARE * way) * d) / off
    } else {
        0.0
    };
    [shown[0] + ex * take, shown[1] + (target[1] - shown[1]) * (1.0 - exp(-12.0 * d)), shown[2] + ez * take]
}

/// Where a way `v` turning `turn` degrees a second carries her in `t` seconds, along the turn's arc (`wayOver`).
pub fn way_over(v: [f64; 3], turn: f64, t: f64) -> [f64; 2] {
    let om = (turn * PI) / 180.0;
    if (om * t).abs() < 1e-9 {
        return [v[0] * t, v[2] * t];
    }
    let sn = sin(om * t);
    let cs = 1.0 - cos(om * t);
    [(v[0] * sn + v[2] * cs) / om, (-v[0] * cs + v[2] * sn) / om]
}
