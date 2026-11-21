//! `src/scenes/mapPlacesHost.js` `tvPlaceSummary` and `carriageTown` (with `townOfKey`): the place on a pixel the
//! Overworld, the passages and the junction map may journey to - known as DFU knows a place, found, or past the Bay by
//! its kind (`BAKED_KNOWN_TYPES`, a capital by its centre alone) or named by a quest - and whether a town stands a
//! carriage at its gate ([`crate::capital_carriages`]), kept per place's own key until the location index moves.
//!
//! The host's stores are a [`MapPlacesHost`]: its location index, the Bay's map dictionary, the province rows the build
//! stands, the zone halls of the day, the registry's pixel of a whole id and the discovered set. Past the Veil the isle's
//! own place and the captain's charts (`tvEtherPlace`, `tvEtherKnown`) are the ether host's: it answers [`ether`]
//! whole. A pending place's location (`loc`, stood the first time a journey reads it) and its light rect are the
//! host's too.
//!
//! [`ether`]: MapPlacesHost::ether

use dfo_rulesc::systems::discovery::{discovery_key_of, is_hall_map_id, BAKED_KNOWN_TYPES};

use crate::capital_carriages::{is_carriage_town, CapitalGates, CarriageTown};

/// `MAX_MAP_PIXEL_X` and `MAX_MAP_PIXEL_Y`: the Bay's map (BAY-OWN).
const MAX_MAP_PIXEL_X: f64 = 1000.0;
const MAX_MAP_PIXEL_Y: f64 = 500.0;
/// `BAY_PIXEL_IDS`: a map id whose low 20 bits are under this names a Bay pixel (DFU's MapId).
pub const BAY_PIXEL_IDS: f64 = MAX_MAP_PIXEL_X * MAX_MAP_PIXEL_Y;
/// src/net/wire.js WORLD_PIXEL_BOUND and WDUN_WORLD_LANE: a zone hall's map id is its world pixel under the halls' lane.
const WORLD_PIXEL_BOUND: f64 = 8192.0;
const WDUN_WORLD_LANE: u32 = 0xf;

/// `spawnedHallMapId(x, y)`: a zone hall's map id.
pub fn spawned_hall_map_id(x: f64, y: f64) -> f64 {
    let key = (y + WORLD_PIXEL_BOUND) * (2.0 * WORLD_PIXEL_BOUND) + (x + WORLD_PIXEL_BOUND);
    f64::from((WDUN_WORLD_LANE << 28) | dfo_js::to_uint32(key))
}

/// src/world/tamriel/tamrielFrame.js `inBay` (BAY-OWN: the Bay's own rectangle).
fn on_the_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < MAX_MAP_PIXEL_X && y < MAX_MAP_PIXEL_Y
}

/// src/scenes/livingWorld/livingIndex.js `capitalStreet`: a capital's slice but its centre (src/world/capitalLane.js
/// isCapitalPlaceId is dfo-society's).
fn capital_street(map_id: f64) -> bool {
    dfo_society::lw_living_town::is_capital_place_id(map_id) && dfo_js::to_uint32(map_id) & 0x7fff0 != 0
}

/// `knownByKind`: past the Bay a place known by its kind, as MAPS.BSA bakes the Bay's; a capital by its centre alone.
fn known_by_kind(map_id: f64, kind: Option<f64>) -> bool {
    kind.is_some_and(|t| BAKED_KNOWN_TYPES.contains(&t)) && !capital_street(map_id)
}

/// A place in the location index, as the summaries read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loc {
    pub name: String,
    /// `mapTableData.mapId`, None where it has none.
    pub map_id: Option<f64>,
    pub region_index: f64,
    pub location_index: f64,
    /// `mapTableData.locationType`.
    pub location_type: Option<f64>,
    /// A capital's slice (`capital: { k, s }`): its capital and its slice, None for its own.
    pub capital: Option<(usize, Option<f64>)>,
    /// `exterior.exteriorData.blockNames`.
    pub block_names: Vec<Option<String>>,
}

/// A row the build stands past the Bay (scenes/tamrielPlacesHost.js rowAt).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProvinceRow {
    pub name: String,
    pub map_id: f64,
    pub region: f64,
    pub location: f64,
    pub kind: Option<f64>,
}

/// A Bay pixel's MAPS.BSA summary (systems/map/mapDirectory.js locationSummaryAt).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BayRow {
    pub id: f64,
    pub map_id: f64,
    pub region_index: f64,
    pub map_index: f64,
    pub discovered: bool,
}

/// What a summary is of: the index's place, a hall, an isle's, or a row not standing yet (`pendingSummary`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SummaryOf {
    Index,
    Hall,
    Ether,
    Pending,
}

/// `tvPlaceSummary`'s answer (its `loc` the host's).
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceSummary {
    pub px: f64,
    pub py: f64,
    pub name: String,
    pub map_id: f64,
    pub region_index: f64,
    pub location_index: f64,
    /// Past the Bay only.
    pub location_type: Option<f64>,
    pub of: SummaryOf,
}

/// The host's stores.
pub trait MapPlacesHost {
    /// Past the Veil (an ether sea and its pixel in it): the isle's known place's summary, or None for one not known.
    /// None where the pixel is not past the Veil.
    fn ether(&self, px: f64, py: f64) -> Option<Option<PlaceSummary>>;
    /// The day's zone hall on a pixel: its name and region.
    fn hall(&self, px: f64, py: f64) -> Option<(String, f64)>;
    /// The location index's place on a pixel.
    fn location_at(&self, px: f64, py: f64) -> Option<Loc>;
    /// The build's row on a pixel past the Bay.
    fn province_row(&self, px: f64, py: f64) -> Option<ProvinceRow>;
    /// The Bay's map row on a pixel.
    fn bay_row(&self, px: f64, py: f64) -> Option<BayRow>;
    /// The registry's pixel of a whole map id (worldPlaces.byMapId).
    fn place_pixel(&self, map_id: f64) -> Option<(f64, f64)>;
    /// Is a discovery key (systems/discovery.js discoveryKeyOf) in the discovered set.
    fn discovered_key(&self, key: f64) -> bool;
    /// `_revealUndiscoveredLocations` (a debug switch).
    fn reveal_all(&self) -> bool {
        false
    }
}

/// `hasDiscoveredLocationId`.
pub fn has_discovered(h: &dyn MapPlacesHost, map_id: f64) -> bool {
    !is_hall_map_id(map_id) && h.discovered_key(discovery_key_of(map_id))
}

/// `tvPlaceSummary(px, py, named)`.
pub fn tv_place_summary(h: &dyn MapPlacesHost, px: f64, py: f64, named: bool) -> Option<PlaceSummary> {
    if let Some(isle) = h.ether(px, py) {
        return isle;
    }
    if let Some((name, region_index)) = h.hall(px, py) {
        return Some(PlaceSummary {
            px,
            py,
            name,
            map_id: spawned_hall_map_id(px, py),
            region_index,
            location_index: -1.0,
            location_type: None,
            of: SummaryOf::Hall,
        });
    }
    let loc = h.location_at(px, py);
    if !on_the_bay(px, py) {
        if let Some(loc) = loc {
            let id = f64::from(dfo_js::to_uint32(loc.map_id.unwrap_or(0.0)));
            let known = named || known_by_kind(id, loc.location_type) || has_discovered(h, id);
            return (!loc.name.is_empty() && id != 0.0 && known).then_some(PlaceSummary {
                px,
                py,
                name: loc.name,
                map_id: id,
                region_index: loc.region_index,
                location_index: loc.location_index,
                location_type: loc.location_type,
                of: SummaryOf::Index,
            });
        }
        let row = h.province_row(px, py)?;
        let id = f64::from(dfo_js::to_uint32(row.map_id));
        let known = named || known_by_kind(id, row.kind) || has_discovered(h, row.map_id);
        let whole = row.location.fract() == 0.0 && row.location.is_finite();
        return (!row.name.is_empty() && known).then_some(PlaceSummary {
            px,
            py,
            name: row.name,
            map_id: id,
            region_index: row.region,
            location_index: if whole && row.location < 0.0 { row.location } else { -1.0 },
            location_type: row.kind,
            of: SummaryOf::Pending,
        });
    }
    let loc = loc.filter(|l| !l.name.is_empty())?;
    let row = h.bay_row(px, py)?;
    // DFU's own law: an undiscovered place has no name to go to
    if !(has_discovered(h, row.id) || row.discovered || h.reveal_all()) {
        return None;
    }
    Some(PlaceSummary {
        px,
        py,
        name: loc.name,
        map_id: row.map_id,
        region_index: row.region_index,
        location_index: row.map_index,
        location_type: None,
        of: SummaryOf::Index,
    })
}

/// `townOfKey`: the place a key names where it stands - a Bay pixel id's place on that pixel; a whole id's on the
/// registry's pixel for it, if the place there carries that id.
pub fn town_of_key(h: &dyn MapPlacesHost, key: f64) -> Option<Loc> {
    if key < BAY_PIXEL_IDS {
        return h.location_at(key % MAX_MAP_PIXEL_X, (key / MAX_MAP_PIXEL_X).floor());
    }
    let (px, py) = h.place_pixel(key)?;
    h.location_at(px, py).filter(|l| f64::from(dfo_js::to_uint32(l.map_id.unwrap_or(-1.0))) == key)
}

/// `carriageTown`'s answers, kept per place's key until the location index's generation moves.
#[derive(Clone, Debug, Default)]
pub struct CarriageTowns {
    gen: Option<f64>,
    of: Vec<(f64, bool)>,
}

impl CarriageTowns {
    /// `carriageTown(mapId)`: whether the town a map id names stands a carriage at its gate, while Immersive Travel
    /// is `loaded`; `index_gen` the location index's generation, `capitals` the plans by `k`.
    pub fn carriage_town(
        &mut self,
        h: &dyn MapPlacesHost,
        capitals: &[CapitalGates],
        loaded: bool,
        index_gen: f64,
        map_id: f64,
    ) -> bool {
        if !loaded || !map_id.is_finite() || is_hall_map_id(map_id) {
            return false;
        }
        if self.gen != Some(index_gen) {
            self.of.clear();
            self.gen = Some(index_gen);
        }
        let id = discovery_key_of(map_id);
        if let Some((_, on)) = self.of.iter().find(|(k, _)| *k == id) {
            return *on;
        }
        let on = town_of_key(h, id).is_some_and(|loc| match loc.capital {
            Some((k, s)) => match capitals.get(k) {
                Some(cap) => is_carriage_town(CarriageTown::Capital(cap, s)),
                None => is_carriage_town(CarriageTown::Blocks(&loc.block_names)),
            },
            None => is_carriage_town(CarriageTown::Blocks(&loc.block_names)),
        });
        self.of.push((id, on));
        on
    }
}
