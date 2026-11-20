//! The open Eltheric Ocean as a wild zone, ported from `src/systems/wild/etherWild.js`: past Veilhaven's peace the
//! sea is open PvP, its rings the sea's depth bands; the dead rise at the nearest port isle.
//!
//! The sea's isles are the world crate's (`src/world/ethericSea.js`); the callers pass Veilhaven's pixel and
//! `islesNear`.

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::mask::{wild_ring_at, WildMask};
use super::zone::WILD_RINGS;

// shortcut: private copy of src/world/ethericSea.js:ETHER_BOX, VEIL_X, LEAGUE_PX and BANDS' `from` (owned by the world crate), dedupe at merge.
/// `src/world/ethericSea.js` `ETHER_BOX`: x0, x1, y0, y1 (x1 and y1 out).
pub const ETHER_BOX: (f64, f64, f64, f64) = (64.0, 8128.0, -7680.0, -2688.0);
/// `src/world/ethericSea.js` `VEIL_X`.
pub const VEIL_X: f64 = ETHER_BOX.1 - 16.0;
const PIXEL_M: f64 = 819.2;
const LEAGUE_M: f64 = 4828.0;
/// The sea's depth bands' starts, leagues west of the Veil (`BANDS[].from`).
pub const BAND_FROM: [f64; 4] = [0.0, 12.0, 45.0, 140.0];

/// `ETHER_PEACE_PX`: Veilhaven's peace round its isle, pixels.
pub const ETHER_PEACE_PX: f64 = 12.0;
/// `ETHER_RISE_PX`: the first reach a rise looks for a port in.
pub const ETHER_RISE_PX: f64 = 60.0;

/// `src/world/ethericSea.js` `inEther`.
pub fn in_ether(x: f64, y: f64) -> bool {
    x >= ETHER_BOX.0 && x < ETHER_BOX.1 && y >= ETHER_BOX.2 && y < ETHER_BOX.3
}
/// `src/world/ethericSea.js` `inVeil`.
pub fn in_veil(x: f64, y: f64) -> bool {
    in_ether(x, y) && x >= VEIL_X
}
/// `src/world/ethericSea.js` `etherBandAt`'s index: the depth band (0..3) at column `x`.
pub fn ether_band_index(x: f64) -> usize {
    let leagues = m::max(0.0, VEIL_X - x) / (LEAGUE_M / PIXEL_M);
    let mut b = 0;
    for (i, from) in BAND_FROM.iter().enumerate() {
        if leagues >= *from {
            b = i;
        }
    }
    b
}

/// An isle of the sea, as the rise reads it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Isle {
    pub px: f64,
    pub py: f64,
    pub kind: String,
}

/// `etherRisePort(x, y)`: the nearest port isle to a death at sea, looking out from `ETHER_RISE_PX` and doubling;
/// Veilhaven (`haven`) past it. `isles_near(x, y, reach)` is `src/world/ethericSea.js` `islesNear` (nearest first).
pub fn ether_rise_port(x: f64, y: f64, haven: &Isle, isles_near: &mut dyn FnMut(f64, f64, f64) -> Vec<Isle>) -> Isle {
    let far = m::hypot2(haven.px - x, haven.py - y);
    if !far.is_finite() {
        return haven.clone();
    }
    let mut r = ETHER_RISE_PX;
    loop {
        let port = isles_near(x, y, m::min(r, far + 1.0))
            .into_iter()
            .find(|i| i.kind == "port" && m::hypot2(i.px - x, i.py - y) <= r);
        if let Some(p) = port {
            return p;
        }
        if r > far {
            return haven.clone();
        }
        r *= 2.0;
    }
}

/// `etherRiseSite(x, y)`: the rise's site - the port's pixel, as a city.
pub fn ether_rise_site(port: &Isle) -> Value {
    serde_json::json!({ "mapPixel": { "x": super::js::jnum(port.px), "y": super::js::jnum(port.py) }, "kind": "city" })
}

/// `etherInPeace(x, y)`: in the Veil, round Veilhaven, or the lane east of it.
pub fn ether_in_peace(x: f64, y: f64, haven: (f64, f64)) -> bool {
    if in_veil(x, y) {
        return true;
    }
    if m::hypot2(x - haven.0, y - haven.1) <= ETHER_PEACE_PX {
        return true;
    }
    in_ether(x, y) && x >= haven.0 && (y - haven.1).abs() <= ETHER_PEACE_PX
}

/// `etherWildRingAt(x, y)`: the sea's ring at a pixel - its depth band - 0 in peace or off the sea.
pub fn ether_wild_ring_at(x: f64, y: f64, haven: (f64, f64)) -> u32 {
    if !x.is_finite() || !y.is_finite() || !in_ether(x, y) || ether_in_peace(x, y, haven) {
        return 0;
    }
    (ether_band_index(x) as u32 + 1).clamp(1, WILD_RINGS)
}

/// `wildRingAtPlace(loc, mask)`: a location's ring, by its map table's longitude and latitude (MapsFile's pixel), on
/// the sea when `ether`.
pub fn wild_ring_at_place(
    longitude: Option<f64>,
    latitude: Option<f64>,
    ether: bool,
    mask: Option<&WildMask>,
    haven: (f64, f64),
) -> u32 {
    let (Some(lon), Some(lat)) = (longitude.filter(|v| v.is_finite()), latitude.filter(|v| v.is_finite())) else {
        return 0;
    };
    let px = (lon / 128.0).trunc();
    let py = 499.0 - (lat / 128.0).trunc();
    if ether {
        ether_wild_ring_at(px, py, haven)
    } else {
        wild_ring_at(px, py, mask)
    }
}
