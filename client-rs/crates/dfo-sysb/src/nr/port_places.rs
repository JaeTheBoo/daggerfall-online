//! A port town's places (src/systems/portPlaces.js): the shipyard, its crew hall, the lighthouse and the docks; which
//! towns stand them, their names, keys in the town's directory and the directory's rows. The keeper's name is drawn
//! off the region's name bank (`portKeeper`), which is not ported; [`port_keeper_seed`] is its seed.

use dfo_tail::yards::merchant::{
    named_after, town_seed, yard_talk_group, CRAFT_YARD_ORDER, YARD_KEY_BASE, YARD_KIND_ORDER, YARD_QUALITY,
};
use serde_json::{json, Value};

/// The two places a port town's layout stands, in the order they are placed.
pub const PORT_SITE_ORDER: [&str; 2] = ["shipyard", "lighthouse"];
/// Every place of a port, in the Where-is page's order.
pub const PORT_PLACE_ORDER: [&str; 4] = ["shipyard", "crewhall", "lighthouse", "docks"];

/// One place's words and salt (`PORT_PLACES[k]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortPlace {
    pub key: &'static str,
    pub title: &'static str,
    pub keeper: &'static str,
    pub trade: &'static str,
    pub sign: &'static str,
    pub seed: u32,
    pub group: &'static str,
}

/// `PORT_PLACES`.
pub const PORT_PLACES: [PortPlace; 4] = [
    PortPlace {
        key: "shipyard",
        title: "Shipyard",
        keeper: "Shipmaster",
        trade: "Ships sold, bought back, mended and refitted",
        sign: "SHIPS",
        seed: 0x5419a7,
        group: "Shipyards",
    },
    PortPlace {
        key: "crewhall",
        title: "Crew Hall",
        keeper: "Crewmaster",
        trade: "Hands signed on for any ship",
        sign: "CREW",
        seed: 0x0c4e11,
        group: "Crew halls",
    },
    PortPlace {
        key: "lighthouse",
        title: "Lighthouse",
        keeper: "Lightkeeper",
        trade: "The harbor's light",
        sign: "",
        seed: 0x011947,
        group: "Lighthouses",
    },
    PortPlace {
        key: "docks",
        title: "Docks",
        keeper: "",
        trade: "Ships made fast and cargo landed",
        sign: "",
        seed: 0x00d0c5,
        group: "Docks",
    },
];

/// `validPortPlace(k)`: a place the law knows.
pub fn valid_port_place(k: Option<&str>) -> Option<&'static PortPlace> {
    PORT_PLACES.iter().find(|p| Some(p.key) == k)
}

/// `validPortSite(k)`.
pub fn valid_port_site(k: Option<&str>) -> Option<&'static str> {
    PORT_SITE_ORDER.iter().copied().find(|s| Some(*s) == k)
}

/// `PORT_TOWN_TYPES`: TownCity, TownHamlet, TownVillage.
pub const PORT_TOWN_TYPES: [f64; 3] = [0.0, 1.0, 2.0];

/// `isPortTownType(type)`.
pub fn is_port_town_type(t: Option<f64>) -> bool {
    t.is_some_and(|t| PORT_TOWN_TYPES.contains(&t))
}

/// `isPortTown(loc, isPort)`: a town of those types the host's harbour law calls a port.
pub fn is_port_town(location_type: Option<f64>, is_port: bool) -> bool {
    is_port_town_type(location_type) && is_port
}

/// `portTownByData(loc, hasPort)`: a hand-written harbour, or Daggerfall's PortTownAndUnknown byte not 0.
pub fn port_town_by_data(has_port: bool, port_town_and_unknown: Option<f64>) -> bool {
    has_port || port_town_and_unknown.unwrap_or(0.0) != 0.0
}

/// `FOUND_KIND_ORDER`: the town's yards, then the port's places, then the professions' yards.
pub fn found_kind_order() -> Vec<&'static str> {
    YARD_KIND_ORDER.iter().chain(PORT_PLACE_ORDER.iter()).chain(CRAFT_YARD_ORDER.iter()).copied().collect()
}

/// `FOUND_TALK_GROUPS[kind]`.
pub fn found_talk_group(kind: &str) -> Option<&'static str> {
    yard_talk_group(kind).or_else(|| valid_port_place(Some(kind)).map(|p| p.group))
}

/// `foundBuildingKey(kind)`: `YARD_KEY_BASE` and its place, or -1.
pub fn found_building_key(kind: &str) -> f64 {
    found_kind_order().iter().position(|k| *k == kind).map_or(-1.0, |i| YARD_KEY_BASE + i as f64)
}

/// `lettersOnMap(buildingKey)`: every building but the crew hall and the docks.
pub fn letters_on_map(building_key: f64) -> bool {
    building_key != found_building_key("crewhall") && building_key != found_building_key("docks")
}

/// The seed `portKeeper` draws its keeper on: `townSeed(mapId, place.seed)`, the shipyard's for an unknown place.
pub fn port_keeper_seed(map_id: f64, place: Option<&str>) -> u32 {
    let p = valid_port_place(place).unwrap_or(&PORT_PLACES[0]);
    town_seed(map_id, f64::from(p.seed))
}

/// `portPlaceName(place, { keeperName, townName })`.
pub fn port_place_name(place: Option<&str>, keeper_name: Option<&Value>, town_name: Option<&Value>) -> String {
    let p = valid_port_place(place).unwrap_or(&PORT_PLACES[0]);
    let town = match town_name {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::trim(&crate::js::value_to_string(v)).to_string(),
    };
    match p.key {
        "lighthouse" if !town.is_empty() => format!("The {town} Light"),
        "lighthouse" => "The Lighthouse".into(),
        "docks" if !town.is_empty() => format!("{town} Docks"),
        "docks" => "The Docks".into(),
        _ => named_after(keeper_name, p.title),
    }
}

/// `portDirectoryRows(places)`: the host's `{ kind, x, z, name }` as rows of the town's talk directory.
pub fn port_directory_rows(places: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for s in places {
        let Some(p) = valid_port_place(s.get("kind").and_then(Value::as_str)) else { continue };
        let (Some(x), Some(z)) = (
            s.get("x").and_then(Value::as_f64).filter(|v| v.is_finite()),
            s.get("z").and_then(Value::as_f64).filter(|v| v.is_finite()),
        ) else {
            continue;
        };
        let name = match s.get("name").and_then(Value::as_str) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => port_place_name(Some(p.key), None, None),
        };
        out.push(json!({
            "name": name,
            "buildingType": format!("port:{}", p.key),
            "factionId": 0,
            "quality": YARD_QUALITY,
            "position": [x, 0, z],
            "buildingKey": found_building_key(p.key),
            "yard": p.key,
        }));
    }
    out
}
