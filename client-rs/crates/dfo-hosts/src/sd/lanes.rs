//! A Hollow in every theatre on this screen (src/scenes/superDungeon/sdLanes.js), its display side: which lane's
//! Hollow every one-Hollow reader shows (the omen, the banner, the compass mark, the Rift). The lanes' hosts, their
//! records and their scans are the world host's wiring and the hub's law.

use dfo_motor::jsmath::hypot2;

/// The focus: the lane I stand in (`standing`, its Hollow or its Hour), else the one whose Hollow stands nearest my
/// map pixel `here`, else the Bay's (lane 0). `hollows` is every lane's host there is, the Bay's first, each with its
/// Hollow's map pixel while one stands. A standing lane with no host yet falls back to the Bay's.
pub fn sd_focus(standing: Option<u32>, here: Option<[f64; 2]>, hollows: &[(u32, Option<[f64; 2]>)]) -> u32 {
    if let Some(lane) = standing {
        return if hollows.iter().any(|h| h.0 == lane) { lane } else { 0 };
    }
    let mut best = (0, f64::INFINITY);
    for &(lane, site) in hollows {
        let Some(s) = site else { continue };
        let d = match here {
            Some(p) => hypot2(s[0] - p[0], s[1] - p[1]),
            None if lane == 0 => 0.0,
            None => f64::INFINITY,
        };
        if d < best.1 {
            best = (lane, d);
        }
    }
    best.0
}
