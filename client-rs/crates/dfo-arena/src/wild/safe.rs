//! The zone's safe streets, ported from `src/systems/wild/zoneSafe.js`: a city's, town's or village's streets are a
//! safe zone, a teleport into or out of the zone must start and land in one, and a bank in the zone serves only there.

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};

use super::mask::{wild_inside, WildMask};
use super::text::zone_safe_text;

/// `src/formats/mapsFile.js` `LOCATION_TYPES`: TownCity, TownHamlet, TownVillage.
pub const SETTLEMENT_TYPES: [i64; 3] = [0, 1, 2];

// shortcut: private copy of src/world/streamingWorld.js:NATIVE_PIXEL and WORLD_MAP_RMB_DIM (owned by the world crate), dedupe at merge.
const NATIVE_PIXEL: f64 = 32768.0;
const WORLD_MAP_RMB_DIM: f64 = 4096.0;

/// A location's world rectangle (`src/world/streamingWorld.js` `locationWorldRect`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocRect {
    #[serde(rename = "minX")]
    pub min_x: f64,
    #[serde(rename = "maxX")]
    pub max_x: f64,
    #[serde(rename = "minZ")]
    pub min_z: f64,
    #[serde(rename = "maxZ")]
    pub max_z: f64,
}

/// What the safe streets read of a location at a map pixel: its type, whether it has an exterior, and its world
/// rectangle at that pixel (`locationWorldRect`, the world crate's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneLoc {
    pub location_type: Option<i64>,
    pub has_exterior: bool,
    pub rect: Option<LocRect>,
}

/// `isSettlement(loc)`: a city, hamlet or village with an exterior.
pub fn is_settlement(loc: Option<&ZoneLoc>) -> bool {
    loc.is_some_and(|l| l.has_exterior && l.location_type.is_some_and(|t| SETTLEMENT_TYPES.contains(&t)))
}

/// `src/world/streamingWorld.js` `worldCoordToMapPixel`.
// shortcut: private copy of src/world/streamingWorld.js:worldCoordToMapPixel (owned by the world crate), dedupe at merge.
pub fn world_coord_to_map_pixel(world_x: f64, world_z: f64) -> (f64, f64) {
    (m::floor(world_x / NATIVE_PIXEL), 499.0 - m::floor(world_z / NATIVE_PIXEL))
}

/// `src/world/streamingWorld.js` `isInLocationRect`: within a city block of the rectangle.
// shortcut: private copy of src/world/streamingWorld.js:isInLocationRect (owned by the world crate), dedupe at merge.
pub fn is_in_location_rect(world_x: f64, world_z: f64, rect: Option<&LocRect>) -> bool {
    let Some(r) = rect else { return false };
    let e = WORLD_MAP_RMB_DIM;
    world_x >= r.min_x - e && world_x <= r.max_x + e && world_z >= r.min_z - e && world_z <= r.max_z + e
}

/// `landsSettled(p, locAt)`: does a teleport's exact landing `p` (world units, `[x, y, z]`) stand in a settlement's
/// streets.
pub fn lands_settled(p: Option<[f64; 3]>, loc_at: &dyn Fn(f64, f64) -> Option<ZoneLoc>) -> bool {
    let Some(p) = p.filter(|p| p[0].is_finite() && p[2].is_finite()) else { return false };
    let (x, y) = world_coord_to_map_pixel(p[0], p[2]);
    let loc = loc_at(x, y);
    is_settlement(loc.as_ref()) && is_in_location_rect(p[0], p[2], loc.as_ref().and_then(|l| l.rect.as_ref()))
}

/// `settledAt(p, index)`: does `p` stand in a settlement's streets, by the pixel index of places.
pub fn settled_at(p: Option<[f64; 3]>, index: Option<&dyn Fn(f64, f64) -> Option<ZoneLoc>>) -> bool {
    index.is_some_and(|ix| lands_settled(p, ix))
}

/// A teleport's landing (`zonePortFree`'s `landing`): not given, or given (possibly unknown).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    NotGiven,
    At(Option<[f64; 3]>),
}

/// `zonePortFree(mask, from, to, feet, mode, index, locAt, landing)`: may a teleport go - out of the zone, or from a
/// settlement's streets; and into no zone, or a settlement's streets.
#[allow(clippy::too_many_arguments)]
pub fn zone_port_free(
    mask: Option<&WildMask>,
    from: Option<(f64, f64)>,
    to: Option<(f64, f64)>,
    feet: Option<[f64; 3]>,
    interior: bool,
    index: Option<&dyn Fn(f64, f64) -> Option<ZoneLoc>>,
    loc_at: &dyn Fn(f64, f64) -> Option<ZoneLoc>,
    landing: Landing,
) -> bool {
    let in_zone = |at: Option<(f64, f64)>| at.is_some_and(|(x, y)| wild_inside(mask, x, y));
    let here = !in_zone(from)
        || match feet {
            Some(_) => settled_at(feet, index),
            None => interior && from.is_some_and(|(x, y)| is_settlement(loc_at(x, y).as_ref())),
        };
    here && (!in_zone(to)
        || match landing {
            Landing::At(p) => lands_settled(p, loc_at),
            Landing::NotGiven => to.is_some_and(|(x, y)| is_settlement(loc_at(x, y).as_ref())),
        })
}

/// `zoneBankOpen(inZone, px, locAt)`: a bank serves outside the zone, or in a settlement.
pub fn zone_bank_open(in_zone: bool, px: (f64, f64), loc_at: &dyn Fn(f64, f64) -> Option<ZoneLoc>) -> bool {
    !in_zone || is_settlement(loc_at(px.0, px.1).as_ref())
}

/// A teleport's answer, as `teleportLanding` reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PortAnswer {
    pub native_x: Option<f64>,
    pub native_z: Option<f64>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
}

/// `teleportLanding(a)`: the landing in world units - its native point, else its `x, y, z` - or `None`.
pub fn teleport_landing(a: Option<&PortAnswer>) -> Option<[f64; 3]> {
    let a = a?;
    if let Some(nx) = a.native_x.filter(|v| v.is_finite()) {
        return Some([nx, 0.0, a.native_z.unwrap_or(f64::NAN)]);
    }
    let x = a.x.filter(|v| v.is_finite())?;
    Some([x, a.y.unwrap_or(0.0), a.z.unwrap_or(f64::NAN)])
}

/// Whether I stand in safe streets (`zoneSafeFrame`, `zoneSafe`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoneSafe {
    safe: bool,
}

impl ZoneSafe {
    /// `zoneSafeFrame(here, settled, say, keep)`: the safety now, and the line to say when it changes in the zone.
    pub fn frame(&mut self, here: bool, settled: bool, keep: bool) -> (bool, Option<&'static str>) {
        if keep {
            return (self.safe, None);
        }
        let now = here && settled;
        if now == self.safe {
            return (now, None);
        }
        self.safe = now;
        let say = if now {
            zone_safe_text("enter")
        } else if here {
            zone_safe_text("leave")
        } else {
            None
        };
        (now, say)
    }
    /// `zoneSafe()`.
    pub fn safe(&self) -> bool {
        self.safe
    }
}
