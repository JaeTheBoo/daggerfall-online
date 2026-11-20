//! A ram (src/systems/naval/navalRam.js): where a stem meets a hull, the closing way, the blow and the recoil it
//! costs the rammer, and the men it takes.
//!
//! The client decides (src/systems/naval/navalRam.js `ramBlow`, `ramMen`): the rammer's client deals the blow and rolls the men. To own
//! it the game server would stand both hulls and judge the contact.
// The JS's own shape: `!(a >= b)` is true for a NaN where `a < b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

use dfo_motor::jsmath::{hypot2, max, min};
use dfo_sea::captain::STRUCK_AT;
use dfo_sea::damage::ball_men;

use crate::js::round;

pub const RAM_SPEED: f64 = 1.6;
pub const RAM_FULL_SPEED: f64 = 8.0;
pub const RAM_SHARE: f64 = 0.15;
pub const GALLEY_SHARE: f64 = 0.3;
pub const RAM_GLANCE: f64 = 0.4;
pub const RAM_RECOIL: f64 = 0.3;
pub const BOW_RECOIL: f64 = 2.0;
pub const GALLEY_RAM: f64 = 3.0;
pub const RAM_A_MAN: f64 = 40.0;
pub const RAM_REACH: f64 = 1.2;
pub const RAM_MEMORY_S: f64 = 0.6;
pub const RAM_COOLDOWN_S: f64 = 3.0;

/// The hull box a stem meets: centre `c`, her beam axis `ax`, her keel axis `az`, half extents `h`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RamBox {
    pub c: [f64; 3],
    pub ax: [f64; 3],
    pub az: [f64; 3],
    pub h: [f64; 3],
}

/// Where a stem at `p` meets `bx` within `reach` (`ramContact`): whether it is her side, and that face's outward
/// normal on the flat. `None` out of reach.
pub fn ram_contact(bx: &RamBox, p: [f64; 3], reach: f64) -> Option<(bool, [f64; 3])> {
    let l = [p[0] - bx.c[0], p[1] - bx.c[1], p[2] - bx.c[2]];
    let x = l[0] * bx.ax[0] + l[1] * bx.ax[1] + l[2] * bx.ax[2];
    let z = l[0] * bx.az[0] + l[1] * bx.az[1] + l[2] * bx.az[2];
    let (mx, mz) = (x.abs() - bx.h[0], z.abs() - bx.h[2]);
    if mx > reach || mz > reach {
        return None;
    }
    let side = mx >= mz;
    let a = if side { bx.ax } else { bx.az };
    let s = if (if side { x } else { z }) < 0.0 { -1.0 } else { 1.0 };
    let h = hypot2(a[0], a[2]);
    let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
    Some((side, [(s * a[0]) / len, 0.0, (s * a[2]) / len]))
}

/// The closing way (m/s) toward a face with outward `normal` (`ramClosing`): the most over `ways` of the way less
/// `her` own along it; -Infinity for none.
pub fn ram_closing(ways: &[[f64; 3]], her: [f64; 3], normal: [f64; 3]) -> f64 {
    ways.iter()
        .fold(f64::NEG_INFINITY, |most, w| max(most, -((w[0] - her[0]) * normal[0] + (w[2] - her[2]) * normal[2])))
}

/// The blow of a ram in hull points, before her line (`ramBlow`). `mine` and `hers` are read as `Number(x) || 0`.
pub fn ram_blow(closing: f64, side: bool, mine: f64, hers: f64, galley: bool) -> f64 {
    if !(closing >= RAM_SPEED) {
        return 0.0;
    }
    let or0 = |v: f64| if v.is_nan() { 0.0 } else { v };
    let pace = min(1.0, closing / RAM_FULL_SPEED);
    let lesser = max(0.0, min(or0(mine), or0(hers)));
    round((if galley { GALLEY_SHARE } else { RAM_SHARE }) * lesser * pace * if side { 1.0 } else { RAM_GLANCE })
}

/// A hull's line, STRUCK_AT of her whole (`ramLine`).
pub fn ram_line(max_hull: f64) -> f64 {
    max_hull * STRUCK_AT
}
/// The hull a ram may still take, down to her line (`ramRoom`).
pub fn ram_room(hull: f64, max_hull: f64) -> f64 {
    max(0.0, hull - ram_line(max_hull))
}
/// The whole hull points a ram's recoil may take from the rammer (`recoilRoom`).
pub fn recoil_room(hull: f64, max_hull: f64) -> f64 {
    max(0.0, (ram_room(hull, max_hull) - 1.0).floor())
}
/// The share of a blow a stem takes back (`recoilShare`).
pub fn recoil_share(galley: bool) -> f64 {
    RAM_RECOIL * if galley { 1.0 / GALLEY_RAM } else { BOW_RECOIL }
}
/// A `blow` as hard as the rammer can pay for (`ramPaid`).
pub fn ram_paid(blow: f64, room: f64, k: f64) -> f64 {
    if k > 0.0 {
        min(blow, (room / k).floor())
    } else {
        blow
    }
}
/// The men a ram that `dealt` hull takes, as the wire says them (`ramMenSaid`).
pub fn ram_men_said(dealt: f64) -> f64 {
    round(dealt / RAM_A_MAN)
}
/// The whole men a ram takes over her crew's toughness on the `roll` (`ramMen`).
pub fn ram_men(dealt: f64, roll: f64, tough: f64) -> f64 {
    ball_men(dealt / RAM_A_MAN, roll, tough)
}
