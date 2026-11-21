//! Dynamic Snow (demifiend000's Snowfall mod) as the JS port stands it: the law the snow lies by
//! (src/systems/snowfall.js: `law`), the ground it lies on (src/systems/snowfall/snowGroundLaw.js: `ground`) and the runtime
//! that stands it round the player in three tiers and a far track mask (src/systems/snowfallRuntime.js: `runtime`).
//!
//! The arithmetic is the JS's: single precision where the mod computes in float (each step rounded to f32), double
//! where it computes in double, so the meshes and masks match the JS's bytes. The runtime keeps its meshes and masks
//! as arrays and says what changed; a surface pass uploads and draws them.
//!
//! The JS hands the runtime's builds to a worker thread (src/systems/snowfall/snowBuildClient.js) and checks that worker against a shadow
//! (src/systems/snowfall/snowBuildVerify.js). Here every build runs on the caller's thread over the ground it borrows, so there is no
//! held copy that could go stale and nothing for that check to compare.

pub mod ground;
pub mod law;
pub mod runtime;

use crate::seafloor::{clamp01, f32r, round_to_int};

/// src/systems/mathf.js lerpF (Mathf.Lerp in single precision): a + (b - a) x Clamp01(t), each step rounded to a float.
pub fn lerp_f(a: f64, b: f64, t: f64) -> f64 {
    f32r(a + f32r(f32r(b - a) * clamp01(t)))
}

/// The mod's SmoothStep, in float.
pub fn smooth_step_f(edge0: f64, edge1: f64, value: f64) -> f64 {
    let t = clamp01(f32r(f32r(value - edge0) / f32r(edge1 - edge0)));
    f32r(f32r(t * t) * f32r(3.0 - f32r(2.0 * t)))
}

/// Vector2.Distance as Unity computes it: the squares summed in float, the root in double, cast to float.
pub(crate) fn distance_f(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = f32r(ax - bx);
    let dy = f32r(ay - by);
    f32r(f32r(f32r(dx * dx) + f32r(dy * dy)).sqrt())
}

/// Mathf.RoundToInt (a half to even), as the masks' bytes take it.
pub(crate) fn round_byte(v: f64) -> u8 {
    round_to_int(v) as u8
}

/// A scene point in global metres (WorldX / SceneMapRatio), as the track field and the corpses keep places.
pub trait ToGlobal {
    fn to_global(&self, x: f64, z: f64) -> [f64; 2];
}

/// JS's Number.prototype.toFixed: the exact decimal of the double, a tie rounded away from zero (Rust's own
/// formatting takes a tie to even).
pub fn to_fixed(x: f64, digits: usize) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let exact = format!("{:.*}", digits + 40, x.abs());
    let dot = exact.find('.').unwrap();
    let tail = &exact[dot + 1 + digits..];
    // a tie (the digits past the last kept are exactly 5): toFixed takes the larger magnitude
    let tie = tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0');
    let out = if tie { bump_decimal(&exact[..dot + 1 + digits]) } else { format!("{:.*}", digits, x.abs()) };
    // a negative keeps its sign even when it rounds to zero (-0 itself is not below zero)
    if x < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A decimal string's last digit raised by one, carried left.
fn bump_decimal(s: &str) -> String {
    let mut b: Vec<u8> = s.trim_end_matches('.').bytes().collect();
    let mut i = b.len();
    loop {
        if i == 0 {
            b.insert(0, b'1');
            break;
        }
        i -= 1;
        if b[i] == b'.' {
            continue;
        }
        if b[i] == b'9' {
            b[i] = b'0';
        } else {
            b[i] += 1;
            break;
        }
    }
    String::from_utf8(b).unwrap()
}

#[cfg(test)]
mod tests {
    use super::to_fixed;

    #[test]
    fn to_fixed_takes_ties_away_from_zero() {
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(1.005, 2), "1.00"); // 1.005 is below the half as a double
        assert_eq!(to_fixed(-0.125, 2), "-0.13");
        assert_eq!(to_fixed(9.995, 2), "9.99");
        assert_eq!(to_fixed(0.0, 3), "0.000");
        assert_eq!(to_fixed(99.5, 0), "100");
    }
}
