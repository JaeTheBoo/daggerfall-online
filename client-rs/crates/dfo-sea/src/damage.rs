//! A ship's hurt as it is shown, and the hurt of a ball (`src/systems/naval/navalDamage.js`).

use crate::gunnery::Gun;
use crate::js::round;

/// Below this over the sea a ball holes her (m).
pub const WATERLINE_BAND: f64 = 1.1;
/// A holed ball's extra share of hull harm.
pub const HOLED_BONUS: f64 = 0.4;
/// A sinking ship's list and pitch at the end (degrees).
pub const SINK_LIST: f64 = 32.0;
pub const SINK_PITCH: f64 = 20.0;
/// A braced deck takes this share.
pub const BRACE_TAKEN: f64 = 0.5;
/// `navalShips.js` SHIP_TOUGHNESS and PLAYER_CREW_TOUGHNESS: a man's worth of harm.
pub const SHIP_TOUGHNESS: f64 = 1.6;
pub const PLAYER_CREW_TOUGHNESS: f64 = 3.2;
/// A fire's harm a second and its seconds: a ball's, and a barrel's (`BARREL.burnPerSecond`, `BARREL.burn`).
pub const FIRE_HP: f64 = 1.4;
pub const FIRE_SECONDS: f64 = 15.0;
pub const BARREL_BURN_PER_SECOND: f64 = 2.5;
pub const BARREL_BURN: f64 = 12.0;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// Where a ball struck her: `holed` at or under the waterline band, else `hull` (`hitZone`).
pub fn hit_zone(point_over_sea: f64) -> &'static str {
    if point_over_sea <= WATERLINE_BAND {
        "holed"
    } else {
        "hull"
    }
}

/// A sinking ship's roll and pitch (degrees) at `k` of her way down, each ship her own side by her seed.
pub fn sink_angles(seed: i64, k: f64) -> (f64, f64) {
    let kk = clamp(if k.is_finite() { k } else { 0.0 }, 0.0, 1.0);
    let s = seed as i32;
    let roll = (if s & 1 != 0 { 1.0 } else { -1.0 }) * SINK_LIST * kk;
    let pitch = (if s & 2 != 0 { -1.0 } else { 1.0 }) * SINK_PITCH * kk;
    (roll, pitch)
}

/// How far under she has gone at `k` (`sinkDepth`).
pub fn sink_depth(under: f64, k: f64) -> f64 {
    let kk = clamp(if k.is_finite() { k } else { 0.0 }, 0.0, 1.0);
    dfo_motor::jsmath::max(0.0, under) * (kk * kk)
}

/// A fire's harm a second and its seconds: a barrel's (`barrel`) or a ball's (`fireOf`).
pub fn fire_of(barrel: bool) -> (f64, f64) {
    if barrel {
        (BARREL_BURN_PER_SECOND, BARREL_BURN)
    } else {
        (FIRE_HP, FIRE_SECONDS)
    }
}

/// The men a ball of `gun` takes in `zone` before toughness (`shotMen`).
pub fn shot_men(gun: &Gun, zone: &str) -> f64 {
    if zone == "rig" {
        if gun.crew > 0.0 {
            1.0
        } else {
            0.0
        }
    } else {
        gun.crew
    }
}

/// The men a ball takes, its `roll` the share past a whole man (`ballMen`).
pub fn ball_men(men: f64, roll: f64, tough: f64) -> f64 {
    if men > 0.0 {
        (men / tough + clamp(roll, 0.0, 0.999999)).floor()
    } else {
        0.0
    }
}

/// One ball's hurt: `(hull, sail, crew)` (`shotDamage`).
///
/// CLIENT-DECIDES (`src/systems/naval/navalDamage.js:123`): the striker's client rolls it and sends it in the `hit`
/// frame. To own it the game server would fly the balls (this crate's ballistics) against hulls it stands.
pub fn shot_damage(gun: &Gun, zone: &str, braced: bool, roll: f64, tough: f64, weight: f64) -> (f64, f64, f64) {
    let k = (if braced { BRACE_TAKEN } else { 1.0 }) * if weight.is_finite() && weight > 0.0 { weight } else { 1.0 };
    let r = clamp(roll, 0.0, 1.0);
    let spread = 0.85 + 0.3 * r;
    let crew = ball_men(shot_men(gun, zone), r, tough);
    if zone == "rig" {
        let sail = round(dfo_motor::jsmath::max(gun.sail * 2.0, gun.hull * 0.5) * k * spread);
        return (0.0, sail, crew);
    }
    let holed = if zone == "holed" { 1.0 + HOLED_BONUS } else { 1.0 };
    (round(gun.hull * holed * k * spread), round(gun.sail * 0.25 * k * spread), crew)
}
