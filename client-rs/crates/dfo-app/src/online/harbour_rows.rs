//! The port towns near the player online (src/scenes/harbourHost.js navalHarbourNear, its law dfo-rulesx
//! `harbour_near::harbour_towns`): the Bay's towns off the town book's registry, Arena's ports past the Bay off the
//! places bake (hosts/scenes3/ports.rs), and the ether isles' port towns when the Eltheric Ocean stands.

use std::sync::Arc;

use dfo_rulesx::harbour_near::{harbour_towns, ArenaPort, BaySummary, HarbourLookups, IslePort, TownId, WorldPlace};
use dfo_scene::places::PlacesBake;

use crate::hosts::windows::harbour::PortTown;
use crate::online::town_book::Registry;

/// A location as the towns' law reads it: its pixel and its map id (None where the place has no table row).
#[derive(Clone, Debug, PartialEq)]
pub struct HarbourLoc {
    pub px: i64,
    pub py: i64,
    pub map_id: Option<f64>,
}

/// shared.js `etherSeaOn`: the Eltheric Ocean stands unless the page's `ether` word is `off` (`DFO_ETHER=off`).
pub fn ether_sea_on() -> bool {
    std::env::var("DFO_ETHER").map_or(true, |v| v != "off")
}

/// What the client stands for the towns.
#[derive(Clone)]
pub struct Harbour {
    pub reg: Option<Arc<Registry>>,
    pub bake: Option<&'static PlacesBake>,
    /// `etherSea` (src/world/ethericSea.js etherSeaOn).
    // shortcut: the client lays no Eltheric Ocean, so the client passes false; pass the sea's switch when it stands.
    pub ether: bool,
    // pkg-winrows-timers
    /// The map ids where a Harbour stands at a seat my guild holds (world.js setSeatHarbours over fortLaw.js
    /// `harbourPortFor`): travelPorts.js `hasPortFor`'s members' ports.
    pub seat_ports: Arc<Vec<f64>>,
}

impl Default for Harbour {
    fn default() -> Self {
        Harbour { reg: None, bake: None, ether: ether_sea_on(), seat_ports: Arc::default() }
    }
}

impl std::fmt::Debug for Harbour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Harbour").field("bake", &self.bake.is_some()).field("ether", &self.ether).finish()
    }
}

fn i32_of(v: i64) -> Option<i32> {
    i32::try_from(v).ok()
}

impl Harbour {
    /// world.js etherPortAt: an isle of the port kind whose own pixel this is.
    fn ether_port_at(&self, x: i64, y: i64) -> Option<IslePort> {
        let (x, y) = (i32_of(x)?, i32_of(y)?);
        if !self.ether || !dfo_terrain::ether::in_ether(x, y) {
            return None;
        }
        let i = dfo_terrain::ether::isle_at(x, y)?;
        use dfo_terrain::ether::{CELL_PX, X0, Y0};
        // etherPlaces.js: the isle's own name, off its cell's key (ethericSea.js isleByKey)
        let cell = format!("{},{}", (x - X0).div_euclid(CELL_PX), (y - Y0).div_euclid(CELL_PX));
        (i.kind == dfo_terrain::ether::Kind::Port && i.px == x && i.py == y).then(|| IslePort {
            px: i64::from(i.px),
            py: i64::from(i.py),
            key: format!("{},{}", i.px, i.py),
            name: super::ether::isle_by_key(&cell).map(|i| i.name),
        })
    }

    /// tamrielPortsHost.js arenaPortAt: the Arena port on a pixel past the Bay (BAY-OWN: none on the Bay's own).
    fn arena_port_at(&self, x: i64, y: i64) -> Option<&dfo_scene::places::ArenaPlace> {
        let (x, y) = (i32_of(x)?, i32_of(y)?);
        if dfo_terrain::in_bay(x, y) {
            return None;
        }
        self.bake?.arena_on(x, y).filter(|p| p.port)
    }

    fn bay_town(&self, x: i64, y: i64) -> Option<&crate::online::town_book::Town> {
        self.reg.as_deref()?.at(i32_of(x)?, i32_of(y)?)
    }

    /// The port towns near pixel (x, y), as the harbour window lists them.
    pub fn port_towns(&self, x: i32, y: i32) -> Vec<PortTown> {
        harbour_towns(i64::from(x), i64::from(y), self)
            .into_iter()
            .filter_map(|t| {
                let id = match t.id {
                    TownId::Num(n) => n.to_string(),
                    TownId::Text(s) => s,
                };
                Some(PortTown { id, x: i32_of(t.x)?, y: i32_of(t.y)?, name: t.name })
            })
            .collect()
    }
}

fn loc(px: i64, py: i64) -> HarbourLoc {
    HarbourLoc { px, py, map_id: None }
}

impl HarbourLookups<HarbourLoc> for Harbour {
    fn ether_sea(&self) -> bool {
        self.ether
    }
    // world.js etherPortNear: the nearest within a pixel, the first found on a tie
    fn ether_port_near(&self, x: i64, y: i64) -> Option<IslePort> {
        let mut best = None;
        let mut bd = i64::MAX;
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let d = dx.abs() + dy.abs();
                if d < bd {
                    if let Some(i) = self.ether_port_at(x + dx, y + dy) {
                        bd = d;
                        best = Some(i);
                    }
                }
            }
        }
        best
    }
    // shortcut: an isle's town is taken as standing with an exterior (etherPlaceAt's made place is not built online).
    fn ether_place_at(&self, px: i64, py: i64) -> Option<HarbourLoc> {
        Some(loc(px, py))
    }
    fn arena_port_near(&self, x: i64, y: i64) -> Option<ArenaPort> {
        let (x, y) = (i32_of(x)?, i32_of(y)?);
        dfo_hosts::sea::ports::arena_port_near(x, y, |x, y| self.arena_port_at(i64::from(x), i64::from(y)))
            .map(|p| ArenaPort { bx: i64::from(p.bx), by: i64::from(p.by), name: Some(p.name.clone()) })
    }
    // A port past the Bay is keyed by its pixel (worldPorts.js portIdOf), so the place stands for its location.
    fn capital_location_at(&self, bx: i64, by: i64) -> Option<HarbourLoc> {
        Some(loc(bx, by))
    }
    fn arena_location_at(&self, bx: i64, by: i64) -> Option<HarbourLoc> {
        Some(loc(bx, by))
    }
    // The Bay's town rows (types 0..=7) and the places past it all stand an exterior.
    fn has_exterior(&self, _: &HarbourLoc) -> bool {
        true
    }
    fn map_table(&self, l: &HarbourLoc) -> (Option<f64>, f64, f64) {
        // longitudeLatitudeToMapPixel's inverse on a pixel's corner (exact multiples of 128 either side of 0)
        (l.map_id, l.px as f64 * 128.0, (499 - l.py) as f64 * 128.0)
    }
    // world.js csaIsPortTown; in the Bay travelPorts.js `hasPortFor`: the town's port, or a members' Harbour at its seat
    // shortcut: past the Bay the registry's ports are Arena's alone (worldPorts.at over TESA's rows waits on the
    // past-Bay registry online).
    fn is_port_town(&self, x: i64, y: i64) -> bool {
        if self.ether && i32_of(x).zip(i32_of(y)).is_some_and(|(a, b)| dfo_terrain::ether::in_ether(a, b)) {
            return self.ether_port_at(x, y).is_some();
        }
        if !dfo_travel::world::in_bay(x as f64, y as f64) {
            return self.arena_port_at(x, y).is_some();
        }
        match (self.reg.as_deref(), self.bay_town(x, y)) {
            (Some(r), Some(t)) => r.is_port(t) || self.seat_ports.contains(&f64::from(t.map_id)),
            _ => false,
        }
    }
    fn summary_at(&self, x: i64, y: i64) -> Option<BaySummary> {
        let t = self.bay_town(x, y)?;
        let l = t.location as f64;
        Some(BaySummary {
            id: f64::from(t.map_id),
            region_index: t.region as f64,
            location_index: Some(l),
            map_index: l,
        })
    }
    fn location(&self, region: f64, index: f64) -> Option<HarbourLoc> {
        let t = self.reg.as_deref()?.towns.iter().find(|t| t.region as f64 == region && t.location as f64 == index)?;
        Some(HarbourLoc { px: i64::from(t.px), py: i64::from(t.py), map_id: Some(f64::from(t.map_id)) })
    }
    fn map_name(&self, region: f64, map_index: f64) -> Option<String> {
        let t =
            self.reg.as_deref()?.towns.iter().find(|t| t.region as f64 == region && t.location as f64 == map_index)?;
        Some(t.name.clone())
    }
    fn world_place_at(&self, x: i64, y: i64) -> Option<WorldPlace> {
        let p = self.arena_port_at(x, y)?;
        Some(WorldPlace { map_id: 0.0, px: x as f64, py: y as f64, name: Some(p.name.clone()) })
    }
    fn location_at(&self, x: i64, y: i64) -> Option<HarbourLoc> {
        self.arena_port_at(x, y).map(|_| loc(x, y))
    }
}

// pkg-winrows-timers
/// world.js setSeatHarbours: each listed seat (`seats`, the seats' list while open to me) where a Harbour stands and
/// my guild (`guild`, its id) holds it (fortLaw.js `harbourPortFor`), by its map id.
// shortcut: a seat's key read as the map id it stands on (seatAtMapId's town-to-seat book is not kept online).
pub fn seat_ports(seats: Option<&serde_json::Value>, guild: Option<&str>) -> Vec<f64> {
    let rows = seats.and_then(serde_json::Value::as_array).map_or(&[][..], Vec::as_slice);
    rows.iter()
        .filter(|s| {
            let holder = s.pointer("/holder/guild/id").and_then(serde_json::Value::as_str);
            let harbour = s.pointer("/forts/harbour").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
            dfo_seats::fort::harbour_port_for(holder, harbour, guild)
        })
        .filter_map(|s| s.get("key").and_then(serde_json::Value::as_f64))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::town_book::Town;

    #[test]
    fn no_registry_no_bake_no_towns_and_an_empty_harbour_reads_nothing() {
        let h = Harbour::default();
        assert!(h.port_towns(200, 150).is_empty());
        assert!(h.port_towns(-40, 300).is_empty(), "past the Bay too");
    }

    #[test]
    fn a_bay_town_is_keyed_by_its_map_id_and_past_the_bay_none_is_read_off_the_bay_registry() {
        let t = Town { map_id: 42, name: "Port".into(), px: 200, py: 150, region: 1, location: 3, kind: 0 };
        let h = Harbour { reg: Some(Arc::new(Registry::of(vec![t]))), ..Harbour::default() };
        // the registry has no MAPS behind it: no port known, so nothing is near
        assert!(h.port_towns(200, 150).is_empty());
        let s = h.summary_at(200, 150).expect("the Bay's summary");
        assert_eq!((s.id, s.region_index, s.location_index), (42.0, 1.0, Some(3.0)));
        assert_eq!(h.location(1.0, 3.0).map(|l| (l.px, l.py)), Some((200, 150)));
        assert!(h.summary_at(-40, 300).is_none(), "past the Bay no Bay summary");
        assert!(!h.is_port_town(-40, 300), "past the Bay without the bake: no port");
    }

    #[test]
    fn a_pixels_table_row_keys_back_to_its_pixel_past_the_bay() {
        let h = Harbour::default();
        for (px, py) in [(-40i64, 300i64), (1200, -20), (200, 150)] {
            let (m, lon, lat) = h.map_table(&loc(px, py));
            let (x, y) = dfo_rulesg::bay_places::longitude_latitude_to_map_pixel(lon, lat);
            assert_eq!((m, x, y), (None, px as f64, py as f64));
        }
    }

    #[test]
    fn veilhaven_is_a_named_port_while_the_sea_stands() {
        let h = Harbour { ether: true, ..Harbour::default() };
        let p = h.ether_port_near(8068, -5185).expect("Veilhaven's port");
        assert_eq!((p.px, p.py, p.name.as_deref()), (8068, -5185, Some("Veilhaven")));
        assert!(Harbour { ether: false, ..Harbour::default() }.ether_port_near(8068, -5185).is_none());
    }

    // pkg-winrows-timers
    #[test]
    fn a_members_harbour_at_my_guild_s_seat_is_a_port() {
        let seats = serde_json::json!([
            { "key": 42, "holder": { "guild": { "id": "g1" } }, "forts": { "harbour": 3 } },
            { "key": 43, "holder": { "guild": { "id": "g2" } }, "forts": { "harbour": 3 } },
            { "key": 44, "holder": { "guild": { "id": "g1" } }, "forts": { "harbour": 0 } },
        ]);
        let ports = seat_ports(Some(&seats), Some("g1"));
        assert_eq!(ports, vec![42.0]);
        assert!(seat_ports(Some(&seats), None).is_empty(), "no guild, no members' port");
        let t = Town { map_id: 42, name: "Port".into(), px: 200, py: 150, region: 1, location: 3, kind: 0 };
        let mut h = Harbour { reg: Some(Arc::new(Registry::of(vec![t]))), ..Harbour::default() };
        assert!(!h.is_port_town(200, 150));
        h.seat_ports = Arc::new(ports);
        assert!(h.is_port_town(200, 150));
        // TAMRIEL-WIDE: past the Bay a seat's port is not read off the Bay's towns
        assert!(!h.is_port_town(-40, 300));
    }
}
