//! The port towns near the player (`src/scenes/harbourHost.js` navalHarbourNear): every port town whose harbour the
//! naval host and the quays sound, asked once a pixel.
//!
//! - In the Eltheric Ocean (the ether sea on, the player's pixel in its box): the isle's port town near, keyed
//!   `ether:<key>`, its harbour sounded ETHER_HARBOUR_REACH about the town. Nothing else is asked there.
//! - Past the Bay and off the isles: Arena's port near (a capital's own location first), keyed by its location's port
//!   id (dfo-rulesg `world_ports::port_id_of_location`).
//! - Off the isles: each port town out to the sea ring, in HARBOUR_TOWN_ORDER (dfo-rulesd): the Bay's by its map
//!   directory summary, past the Bay by the world registry's port (dfo-rulesg `world_ports::port_id_of`).
//!
//! A town is kept once, whichever way it was met, and only where its location has an exterior. Each town's footprint
//! in the scene now (`harbourOf`, dfo-rulesd `systems::naval::harbour_book` and dfo-rulesh `harbour_book`) and its
//! keep (`harbourKeep`, dfo-sysb `naval::harbour_keep`) are mapped over the list by the host: WIRING.

/// ETHER_HARBOUR_REACH (src/world/ethericSea.js): an isle's harbour is sounded this far about its town.
pub const ETHER_HARBOUR_REACH: f64 = 900.0;

/// A town's key: a number (a port id or a Bay summary's id) or `ether:<key>`. Two keys are the same as `===` says
/// (a NaN number is never the same).
#[derive(Debug, Clone, PartialEq)]
pub enum TownId {
    Num(f64),
    Text(String),
}

/// One port town near the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Town<L> {
    pub id: TownId,
    pub loc: L,
    pub x: i64,
    pub y: i64,
    pub name: Option<String>,
    /// Its harbour's reach, where it is not the port law's own (an isle's).
    pub reach: Option<f64>,
}

/// `etherPortNear(x, y)`: an isle's port town near the pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct IslePort {
    pub px: i64,
    pub py: i64,
    pub key: String,
    pub name: Option<String>,
}

/// `arenaPortNear(x, y)`: Arena's port near the pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaPort {
    pub bx: i64,
    pub by: i64,
    pub name: Option<String>,
}

/// A Bay map directory summary (`locationSummaryAt`, dfo-rulesf `systems::map::map_directory`).
#[derive(Debug, Clone, PartialEq)]
pub struct BaySummary {
    pub id: f64,
    pub region_index: f64,
    pub location_index: Option<f64>,
    pub map_index: f64,
}

/// A world registry place past the Bay (`worldPlaces.at`).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldPlace {
    pub map_id: f64,
    pub px: f64,
    pub py: f64,
    pub name: Option<String>,
}

/// What the host reads for the towns. `L` is the host's location record.
pub trait HarbourLookups<L> {
    /// `etherSea`: the Eltheric Ocean stands.
    fn ether_sea(&self) -> bool;
    fn ether_port_near(&self, x: i64, y: i64) -> Option<IslePort>;
    fn ether_place_at(&self, px: i64, py: i64) -> Option<L>;
    fn arena_port_near(&self, x: i64, y: i64) -> Option<ArenaPort>;
    fn capital_location_at(&self, bx: i64, by: i64) -> Option<L>;
    fn arena_location_at(&self, bx: i64, by: i64) -> Option<L>;
    /// `loc?.exterior?.exteriorData` is there.
    fn has_exterior(&self, loc: &L) -> bool;
    /// The location's map table: its map id (None where missing), longitude and latitude.
    fn map_table(&self, loc: &L) -> (Option<f64>, f64, f64);
    /// `csaIsPortTown(x, y)`.
    fn is_port_town(&self, x: i64, y: i64) -> bool;
    /// `locationSummaryAt(mapDict, x, y)`.
    fn summary_at(&self, x: i64, y: i64) -> Option<BaySummary>;
    /// `maps.getLocation(region, index)`.
    fn location(&self, region: f64, index: f64) -> Option<L>;
    /// `maps.getRegion(region)?.mapNames?.[mapIndex]`.
    fn map_name(&self, region: f64, map_index: f64) -> Option<String>;
    /// `worldPlaces.at(x, y)`.
    fn world_place_at(&self, x: i64, y: i64) -> Option<WorldPlace>;
    /// `locationIndex.get("x,y")`.
    fn location_at(&self, x: i64, y: i64) -> Option<L>;
}

/// The port towns near pixel (x, y), in the order they were met.
pub fn harbour_towns<L>(x: i64, y: i64, h: &impl HarbourLookups<L>) -> Vec<Town<L>> {
    let mut towns: Vec<Town<L>> = Vec::new();
    let mut add = |t: Town<L>| {
        if !towns.iter().any(|o| o.id == t.id) {
            towns.push(t);
        }
    };
    let in_ether =
        i32::try_from(x).ok().zip(i32::try_from(y).ok()).is_some_and(|(a, b)| dfo_terrain::ether::in_ether(a, b));
    let isle = if h.ether_sea() && in_ether { h.ether_port_near(x, y) } else { None };
    if let Some(i) = &isle {
        if let Some(loc) = h.ether_place_at(i.px, i.py).filter(|l| h.has_exterior(l)) {
            add(Town {
                id: TownId::Text(format!("ether:{}", i.key)),
                loc,
                x: i.px,
                y: i.py,
                name: i.name.clone(),
                reach: Some(ETHER_HARBOUR_REACH),
            });
        }
        return towns;
    }
    if !dfo_travel::world::in_bay(x as f64, y as f64) {
        if let Some(aq) = h.arena_port_near(x, y) {
            let aloc = h.capital_location_at(aq.bx, aq.by).or_else(|| h.arena_location_at(aq.bx, aq.by));
            if let Some(loc) = aloc.filter(|l| h.has_exterior(l)) {
                let (map_id, lon, lat) = h.map_table(&loc);
                let id = dfo_rulesg::world_ports::port_id_of_location(map_id, lon, lat);
                add(Town { id: TownId::Num(id), loc, x: aq.bx, y: aq.by, name: aq.name, reach: None });
            }
        }
    }
    for [dx, dy] in dfo_rulesd::systems::naval::harbour_book::harbour_town_order() {
        let (tx, ty) = (x + dx, y + dy);
        if !h.is_port_town(tx, ty) {
            continue;
        }
        let summary = h.summary_at(tx, ty);
        let beyond = if summary.is_some() { None } else { h.world_place_at(tx, ty) };
        let loc = match (&summary, &beyond) {
            (Some(s), _) => h.location(s.region_index, s.location_index.unwrap_or(s.map_index)),
            (None, Some(_)) => h.location_at(tx, ty),
            (None, None) => None,
        };
        let Some(loc) = loc.filter(|l| h.has_exterior(l)) else { continue };
        let (id, name) = match (summary, beyond) {
            (Some(s), _) => (s.id, h.map_name(s.region_index, s.map_index)),
            (None, Some(b)) => (dfo_rulesg::world_ports::port_id_of(b.map_id, b.px, b.py), b.name),
            (None, None) => unreachable!("a location stands only off a summary or a registry place"),
        };
        add(Town { id: TownId::Num(id), loc, x: tx, y: ty, name, reach: None });
    }
    towns
}

/// The towns, asked again only when the player's pixel changes (`_navalHarbourAt`).
#[derive(Debug, Clone)]
pub struct HarbourNear<L> {
    key: Option<(i64, i64)>,
    towns: Vec<Town<L>>,
}

impl<L> Default for HarbourNear<L> {
    fn default() -> Self {
        Self { key: None, towns: Vec::new() }
    }
}

impl<L> HarbourNear<L> {
    /// The towns near pixel (x, y): the held list while the pixel is the one last asked.
    pub fn towns(&mut self, x: i64, y: i64, h: &impl HarbourLookups<L>) -> &[Town<L>] {
        if self.key != Some((x, y)) {
            self.towns = harbour_towns(x, y, h);
            self.key = Some((x, y));
        }
        &self.towns
    }
}
