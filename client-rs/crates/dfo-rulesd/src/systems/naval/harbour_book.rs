//! `src/systems/naval/harbourBook.js`, its pure parts: how far past a port's town a sounding reaches to its sea ring,
//! the order a town's pixels are read in, and whether the world is known all round a town's rect (`harbourOf`'s
//! `ready`: points under 400 m apart, both edges read). The book itself sounds with `src/systems/naval/shipLife.js` findHarbour, which no
//! crate ports, and keys a sounding's ground by the host's object identities (`builtGround`): it ports with it.

use dfo_motor::jsmath::{ceil, max, min};
use dfo_seats::fort::SEA_RING;
use dfo_worldrules::spawned::TERRAIN_SIZE;

pub const HARBOUR_RETRY_S: f64 = 10.0;
pub const EDGE_IN: f64 = 0.01;
pub const KEEP_ASKS: usize = 8192;

/// A town's rect in the world's local frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
}

/// `portRingReach(rect)`: the reach from a town's rect out to its sea ring's far edge.
pub fn port_ring_reach(rect: &Rect) -> f64 {
    (f64::from(SEA_RING) + 0.5) * TERRAIN_SIZE - max(rect.max_x - rect.min_x, rect.max_z - rect.min_z) / 2.0
}

/// `HARBOUR_TOWN_ORDER`: the town's own pixel and its eight first, then the rest of its sea ring.
pub fn harbour_town_order() -> Vec<[i64; 2]> {
    let ring = i64::from(SEA_RING);
    let mut out = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            out.push([dx, dy]);
        }
    }
    for dy in -ring..=ring {
        for dx in -ring..=ring {
            if dx.abs().max(dy.abs()) > 1 {
                out.push([dx, dy]);
            }
        }
    }
    out
}

/// `harbourOf(...).ready(r)`: whether every point of a grid under 400 m apart over the rect grown by `r` is known
/// (`known`: built, or a dry pixel).
pub fn harbour_ready(rect: &Rect, r: f64, known: &mut dyn FnMut(f64, f64) -> bool) -> bool {
    let x0 = rect.min_x - r;
    let z0 = rect.min_z - r;
    let sx = rect.max_x - rect.min_x + 2.0 * r;
    let sz = rect.max_z - rect.min_z + 2.0 * r;
    let nx = ceil(sx / 400.0);
    let nz = ceil(sz / 400.0);
    let mut i = 0.0;
    while i <= nx {
        let mut k = 0.0;
        while k <= nz {
            if !known(x0 + min((sx * i) / nx, sx - EDGE_IN), z0 + min((sz * k) / nz, sz - EDGE_IN)) {
                return false;
            }
            k += 1.0;
        }
        i += 1.0;
    }
    true
}
