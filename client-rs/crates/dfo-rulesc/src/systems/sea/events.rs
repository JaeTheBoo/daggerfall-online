//! `src/systems/sea/seaEvents.js`: the sea's timed events. The Aether Storm that drifts through the Deep every two hours
//! (where it is, the wrack it leaves, the strikes it deals) and the treasure fleet that sails each period under its
//! pirate escort.
//!
//! Left out: `strikeShip` (it applies `stormHurt` to the host's ship damage, while she is afloat).

use crate::js::{jsmath, round, to_int32};
use crate::systems::naval::ether_ships::{
    ether_hash, ether_ship_names, haunt_spread, BANDS, LEAGUE_PX, VEILHAVEN_PY, VEIL_X,
};
use dfo_arena::wild::ether::ether_band_index;
use dfo_arena::wild::halls::mulberry32;
use std::f64::consts::PI;

const LEAGUE_M: f64 = 4828.0;
/// Metres a map pixel (`PX_M`).
pub const PX_M: f64 = LEAGUE_M / LEAGUE_PX;
/// src/world/ethericSea.js `ETHER_GOODS`.
pub const ETHER_GOODS: [&str; 3] = ["etheramber", "starglass", "voidsilk"];
/// src/net/wire.js `SEA_FLEET_PERIOD_MS`.
pub const SEA_FLEET_PERIOD_MS: f64 = 3.0 * 3_600_000.0;

pub const STORM_PERIOD_MS: f64 = 2.0 * 36e5;
pub const STORM_LIFE_MS: f64 = 50.0 * 6e4;
pub const STORM_R_PX: f64 = 40.0;
pub const STORM_DRIFT_PX: f64 = 60.0;
pub const STORM_ABYSS_LEAGUES: f64 = 60.0;
pub const STORM_SALT: i32 = 22282;
pub const STORM_WRACK_MS: f64 = 9e4;
pub const STORM_STRIKE_CHANCE: f64 = 0.25;
/// `STORM_STRIKE`: the hull and sail shares a strike takes, and the chance it sets a fire.
pub const STORM_STRIKE_HULL: f64 = 0.04;
pub const STORM_STRIKE_SAIL: f64 = 0.08;
pub const STORM_STRIKE_FIRE: f64 = 0.2;

fn band_from(id: &str) -> f64 {
    BANDS.iter().find(|b| b.0 == id).map_or(0.0, |b| b.1)
}

fn columns(from: f64, to: f64) -> (f64, f64) {
    (VEIL_X - to * LEAGUE_PX, VEIL_X - from * LEAGUE_PX)
}

fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

/// `Math.trunc(Number(n)) || 0`.
fn whole(n: f64) -> f64 {
    let k = n.trunc();
    if k == 0.0 || k.is_nan() {
        0.0
    } else {
        k
    }
}

/// A storm: its number, its hours, and its eye's drift from (x0, y0) to (x1, y1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    pub n: f64,
    pub start: f64,
    pub end: f64,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub r: f64,
}

/// The `n`th storm (`stormOf`).
pub fn storm_of(n: f64) -> Storm {
    let k = whole(n);
    let mut r = mulberry32(ether_hash(&[STORM_SALT, to_int32(k)]));
    let (cx0, cx1) = columns(band_from("deep"), band_from("abyss") + STORM_ABYSS_LEAGUES);
    let spread = haunt_spread("deep");
    let x0 = lerp(cx0, cx1 - STORM_DRIFT_PX - STORM_R_PX, r());
    let y0 = lerp(VEILHAVEN_PY - spread, VEILHAVEN_PY + spread, r());
    let a = r() * PI * 2.0;
    Storm {
        n: k,
        start: k * STORM_PERIOD_MS,
        end: k * STORM_PERIOD_MS + STORM_LIFE_MS,
        x0,
        y0,
        x1: x0 + jsmath::cos(a) * STORM_DRIFT_PX,
        y1: y0 + jsmath::sin(a) * STORM_DRIFT_PX,
        r: STORM_R_PX,
    }
}

/// The storm blowing at a moment (`stormAt`), if one is.
pub fn storm_at(now_ms: f64) -> Option<Storm> {
    if !now_ms.is_finite() {
        return None;
    }
    let s = storm_of(jsmath::floor(now_ms / STORM_PERIOD_MS));
    (now_ms >= s.start && now_ms < s.end).then_some(s)
}

/// The next storm after a moment's period (`nextStorm`).
pub fn next_storm(now_ms: f64) -> Storm {
    storm_of(jsmath::floor(now_ms / STORM_PERIOD_MS) + 1.0)
}

/// A storm's eye at a moment (`stormEye`).
pub fn storm_eye(s: &Storm, now_ms: f64) -> (f64, f64) {
    let k = jsmath::max(0.0, jsmath::min(1.0, (now_ms - s.start) / STORM_LIFE_MS));
    (lerp(s.x0, s.x1, k), lerp(s.y0, s.y1, k))
}

/// The storm over a pixel at a moment (`stormHere`).
pub fn storm_here(x: f64, y: f64, now_ms: f64) -> Option<Storm> {
    let s = storm_at(now_ms)?;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let (ex, ey) = storm_eye(&s, now_ms);
    (jsmath::hypot2(x - ex, y - ey) <= s.r).then_some(s)
}

/// Which wrack drop of a storm a moment is (`stormWrackSlot`).
pub fn storm_wrack_slot(s: &Storm, now_ms: f64) -> f64 {
    jsmath::max(0.0, jsmath::floor((now_ms - s.start) / STORM_WRACK_MS))
}

/// A storm's wrack (`wrackOf`): its good, how many (the band's yield, the first for an unknown band), and the
/// stream the rest of its rolls take.
pub fn wrack_of(n: f64, slot: f64, band_id: &str, yields: &[f64]) -> (&'static str, Option<f64>, impl FnMut() -> f64) {
    let mut r = mulberry32(ether_hash(&[STORM_SALT, to_int32(n), to_int32(slot), 119]));
    let good = ETHER_GOODS[(jsmath::floor(r() * 3.0) as usize) % 3];
    let i = BANDS.iter().position(|b| b.0 == band_id).unwrap_or(0);
    (good, yields.get(i).or(yields.first()).copied(), r)
}

/// A strike: hull and sail shares, and a fire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub hull: f64,
    pub sail: f64,
    pub fire: bool,
}

/// Whether the storm strikes a ship this roll (`stormStrikeOf`), and whether it sets her afire.
pub fn storm_strike_of(r: &mut dyn FnMut() -> f64) -> Option<Strike> {
    if !(r() < STORM_STRIKE_CHANCE) {
        return None;
    }
    Some(Strike { hull: STORM_STRIKE_HULL, sail: STORM_STRIKE_SAIL, fire: r() < STORM_STRIKE_FIRE })
}

/// What a strike does to a ship of these maxima (`stormHurt`): (hull, sail, crew, fire).
pub fn storm_hurt(max_hull: f64, max_sail: f64, strike: &Strike) -> (f64, f64, f64, bool) {
    let hull = jsmath::max(1.0, round(max_hull * strike.hull));
    let sail = if max_sail > 0.0 { jsmath::max(1.0, round(max_sail * strike.sail)) } else { 0.0 };
    (hull, sail, 0.0, strike.fire)
}

pub const FLEET_OFFSET_MS: f64 = 60.0 * 6e4;
pub const FLEET_SAIL_MS: f64 = 90.0 * 6e4;
pub const FLEET_MPS: f64 = 5.0;
pub const FLEET_ABYSS_LEAGUES: f64 = 80.0;
pub const FLEET_SALT: i32 = 61934;
pub const FLEET_FLAGSHIP: &str = "merchantCarrack";
pub const FLEET_STATIONS: [[f64; 2]; 4] = [[0.0, 0.0], [-260.0, 180.0], [260.0, 180.0], [0.0, 420.0]];

/// A band's escorts (`FLEET_ESCORTS`).
pub fn fleet_escorts(band: &str) -> &'static [&'static str] {
    if band == "deep" {
        &["pirateBrig", "pirateGalley"]
    } else {
        &["pirateFlagship", "pirateGalley", "pirateBrig"]
    }
}

/// A fleet ship: its seed, class, whether she is the flagship, and her station.
#[derive(Clone, Debug, PartialEq)]
pub struct FleetShip {
    pub seed: u32,
    pub class_id: &'static str,
    pub flag: bool,
    pub station: [f64; 2],
}

/// A sailing of the treasure fleet.
#[derive(Clone, Debug, PartialEq)]
pub struct Fleet {
    pub n: f64,
    pub start: f64,
    pub end: f64,
    pub band: &'static str,
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub name: String,
    pub purse: f64,
    pub ships: Vec<FleetShip>,
}

/// The `n`th sailing (`fleetOf`).
pub fn fleet_of(n: f64) -> Fleet {
    let k = whole(n);
    let ki = to_int32(k);
    let mut r = mulberry32(ether_hash(&[FLEET_SALT, ki]));
    let id = if r() < 0.5 { "deep" } else { "abyss" };
    let (x0, x1) = if id == "deep" {
        columns(band_from("deep"), band_from("abyss"))
    } else {
        columns(band_from("abyss"), band_from("abyss") + FLEET_ABYSS_LEAGUES)
    };
    let spread = haunt_spread("deep");
    let from = (lerp(x0, x1, r()), lerp(VEILHAVEN_PY - spread, VEILHAVEN_PY + spread, r()));
    let a = (r() - 0.5) * 0.6;
    let len = FLEET_MPS * FLEET_SAIL_MS / 1e3 / PX_M;
    let to = (from.0 + jsmath::cos(a) * len, from.1 + jsmath::sin(a) * len);
    let ships: Vec<FleetShip> = std::iter::once(FLEET_FLAGSHIP)
        .chain(fleet_escorts(id).iter().copied())
        .enumerate()
        .map(|(i, class_id)| FleetShip {
            seed: ether_hash(&[FLEET_SALT, ki, i as i32, 24301]),
            class_id,
            flag: i == 0,
            station: FLEET_STATIONS[i],
        })
        .collect();
    let start = k * SEA_FLEET_PERIOD_MS + FLEET_OFFSET_MS;
    let name = ether_ship_names(Some(FLEET_FLAGSHIP), Some("merchant"), f64::from(ships[0].seed), "").0;
    Fleet {
        n: k,
        start,
        end: start + FLEET_SAIL_MS,
        band: id,
        from,
        to,
        name,
        purse: if id == "deep" { 6e3 } else { 12e3 },
        ships,
    }
}

/// src/net/wire.js `seaFleetSailing`: the sailing a moment falls in.
pub fn sea_fleet_sailing(now_ms: f64) -> f64 {
    jsmath::floor(now_ms / SEA_FLEET_PERIOD_MS)
}

/// The fleet under way at a moment (`fleetAt`), if one is.
pub fn fleet_at(now_ms: f64) -> Option<Fleet> {
    if !now_ms.is_finite() {
        return None;
    }
    let f = fleet_of(sea_fleet_sailing(now_ms));
    (now_ms >= f.start && now_ms < f.end).then_some(f)
}

/// The next fleet to weigh anchor (`nextFleet`).
pub fn next_fleet(now_ms: f64) -> Fleet {
    let f = fleet_of(sea_fleet_sailing(now_ms));
    if now_ms < f.start {
        f
    } else {
        fleet_of(f.n + 1.0)
    }
}

/// Where a fleet is at a moment, and its heading (`fleetPlace`): (x, y, yaw).
pub fn fleet_place(f: &Fleet, now_ms: f64) -> (f64, f64, f64) {
    let k = jsmath::max(0.0, jsmath::min(1.0, (now_ms - f.start) / FLEET_SAIL_MS));
    (lerp(f.from.0, f.to.0, k), lerp(f.from.1, f.to.1, k), jsmath::atan2(f.to.0 - f.from.0, -(f.to.1 - f.from.1)))
}

/// The band a fleet sails in at a moment (`fleetBandAt`).
pub fn fleet_band_at(f: &Fleet, now_ms: f64) -> &'static str {
    BANDS[ether_band_index(fleet_place(f, now_ms).0)].0
}
