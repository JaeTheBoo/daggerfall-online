//! The world's ports past the Bay (`// src/world/worldWide/worldPorts.js`): the harbours the world's registry lists
//! as ports, of a port town's kind, that the open sea bears on; a port's one id wherever it stands; the nearest port,
//! named with its compass way; and the waters' area at a pixel.
//!
//! The capitals' harbours (world/tamrielCapitals.js capitalOnPixel) come in as `capital_at`; the province under a
//! pixel (worldGrid.js theatreAt) as `theatre_at`.

use serde::Serialize;

use dfo_motor::jsmath::{atan2, hypot2, max};
use dfo_rulesc::systems::travel::ports::mask_map_id;
use dfo_seats::fort::sea_bears;
use dfo_sysb::nr::port_places::is_port_town_type;
use dfo_travel::world::{area_at, in_bay, WORLD_PIXEL_SPAN};

/// How far (map pixels) a harbour up a canal runs its packets.
pub const CANAL_PORT_REACH_PX: f64 = 1200.0;
/// How many of its nearest ports a harbour up a canal asks a lane of.
pub const CANAL_PORT_NEIGHBOURS: f64 = 4.0;
/// The compass's eight ways, east first, turning north (map y runs south).
pub const COMPASS_WAYS: [&str; 8] =
    ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];
/// Where the port ids past the Bay begin: past every masked map id (20 bits).
pub const PORT_ID_WORLD: f64 = (1u32 << 20) as f64;

/// A port's one number (`portIdOf`): the Bay's masked map id on the Bay, PORT_ID_WORLD and the world's key past it.
pub fn port_id_of(map_id: f64, px: f64, py: f64) -> f64 {
    if in_bay(px, py) {
        f64::from(mask_map_id(map_id))
    } else {
        // worldPixelKey on the f64 itself, as the JS reckons it: a fractional or NaN pixel keys as it does there
        let (span, side) = (WORLD_PIXEL_SPAN as f64, 2.0 * WORLD_PIXEL_SPAN as f64);
        PORT_ID_WORLD + ((py + span) * side + (px + span))
    }
}

/// A DF location's port id (`portIdOfLocation`) from its map table's map id (None reads 0), longitude and latitude.
pub fn port_id_of_location(map_id: Option<f64>, longitude: f64, latitude: f64) -> f64 {
    let (px, py) = crate::bay_places::longitude_latitude_to_map_pixel(longitude, latitude);
    port_id_of(map_id.unwrap_or(0.0), px, py)
}

/// A place of the world's registry, the fields the ports read.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldPlace {
    pub map_id: f64,
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub kind: Option<f64>,
    pub region: f64,
    pub area: f64,
    pub theatre: f64,
    pub port: bool,
}

/// The registry as the ports ask it (worldPlaces.js): every listed place, the place on a pixel, its generation.
pub trait Places {
    fn all(&self) -> Vec<WorldPlace>;
    fn at(&self, px: f64, py: f64) -> Option<WorldPlace>;
    fn generation(&self) -> f64;
}

/// A port past the Bay, in the shape the host's port lists hand the sea.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldPort {
    pub id: f64,
    pub map_id: f64,
    pub key: String,
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub region: f64,
    pub area: f64,
    pub theatre: f64,
    pub crown: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighbours: Option<f64>,
}

/// The ports past the Bay (`beyondPorts`), in the registry's order. `open_sea` the host's open-sea law; `capital_at`
/// the capital on a pixel (its name, whether it has a harbour up a canal); `crown_at` the nearest Bay crown.
pub fn beyond_ports(
    places: &[WorldPlace],
    open_sea: &dyn Fn(f64, f64) -> bool,
    capital_at: &dyn Fn(f64, f64) -> Option<(String, bool)>,
    crown_at: &dyn Fn(f64, f64) -> Option<String>,
) -> Vec<WorldPort> {
    let mut out = Vec::new();
    for p in places {
        if !p.port
            || in_bay(p.px, p.py)
            || p.name.is_empty()
            || !is_port_town_type(p.kind)
            || !sea_bears(p.px, p.py, open_sea)
        {
            continue;
        }
        let cap = capital_at(p.px, p.py);
        let harbour = cap.as_ref().is_some_and(|c| c.1);
        out.push(WorldPort {
            id: port_id_of(p.map_id, p.px, p.py),
            map_id: p.map_id,
            key: format!("{},{}", dfo_js::num_str(p.px), dfo_js::num_str(p.py)),
            name: cap.map_or_else(|| p.name.clone(), |c| c.0),
            px: p.px,
            py: p.py,
            region: p.region,
            area: p.area,
            theatre: p.theatre,
            crown: crown_at(p.px, p.py),
            reach: harbour.then_some(CANAL_PORT_REACH_PX),
            neighbours: harbour.then_some(CANAL_PORT_NEIGHBOURS),
        });
    }
    out
}

/// A Bay port as `nearestNamed` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedPort {
    pub name: Option<String>,
    pub px: f64,
    pub py: f64,
}

/// The world's ports past the Bay (`createWorldPorts`), kept by the registry's generation and the land's version.
pub struct WorldPorts<'a, P: Places> {
    pub places: &'a P,
    pub open_sea: &'a dyn Fn(f64, f64) -> bool,
    /// A version that moves when the open sea's ground does.
    pub land: &'a dyn Fn() -> f64,
    /// The Bay's region under a pixel.
    pub region_at: &'a dyn Fn(i64, i64) -> i64,
    /// The province (theatre) under a pixel past the Bay.
    pub theatre_at: &'a dyn Fn(i64, i64) -> i64,
    pub capital_at: &'a dyn Fn(f64, f64) -> Option<(String, bool)>,
    pub crown_at: &'a dyn Fn(f64, f64) -> Option<String>,
    gen: f64,
    ver: f64,
    list: Vec<WorldPort>,
}

impl<'a, P: Places> WorldPorts<'a, P> {
    /// A fresh keeper; the list is read at the first ask.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        places: &'a P,
        open_sea: &'a dyn Fn(f64, f64) -> bool,
        land: &'a dyn Fn() -> f64,
        region_at: &'a dyn Fn(i64, i64) -> i64,
        theatre_at: &'a dyn Fn(i64, i64) -> i64,
        capital_at: &'a dyn Fn(f64, f64) -> Option<(String, bool)>,
        crown_at: &'a dyn Fn(f64, f64) -> Option<String>,
    ) -> Self {
        Self {
            places,
            open_sea,
            land,
            region_at,
            theatre_at,
            capital_at,
            crown_at,
            gen: -1.0,
            ver: -1.0,
            list: Vec::new(),
        }
    }

    fn fresh(&mut self) {
        let (g, v) = (self.places.generation(), (self.land)());
        if g == self.gen && v == self.ver {
            return;
        }
        self.gen = g;
        self.ver = v;
        self.list = beyond_ports(&self.places.all(), self.open_sea, self.capital_at, self.crown_at);
    }

    fn nearest(&self, px: f64, py: f64) -> Option<&WorldPort> {
        let mut best = None;
        let mut d = f64::INFINITY;
        for q in &self.list {
            let e = max((q.px - px).abs(), (q.py - py).abs());
            if e < d {
                d = e;
                best = Some(q);
            }
        }
        best
    }

    /// The ports of the sea past the Bay.
    pub fn list(&mut self) -> &[WorldPort] {
        self.fresh();
        &self.list
    }

    /// Moves whenever the list may have: `gen.ver`.
    pub fn version(&mut self) -> String {
        self.fresh();
        format!("{}.{}", dfo_js::num_str(self.gen), dfo_js::num_str(self.ver))
    }

    /// The nearest of `bay_ports` and the ports past the Bay to a pixel by the crow's flight, with the way to it as a
    /// compass reads it; None where the nearest is unnamed.
    pub fn nearest_named(&mut self, x: f64, y: f64, bay_ports: &[NamedPort]) -> Option<(String, &'static str)> {
        self.fresh();
        let mut best: Option<(Option<&str>, f64, f64)> = None;
        let mut best_d = f64::INFINITY;
        let ours = self.list.iter().map(|q| (Some(q.name.as_str()), q.px, q.py));
        for q in bay_ports.iter().map(|q| (q.name.as_deref(), q.px, q.py)).chain(ours) {
            let d = hypot2(q.1 - x, q.2 - y);
            if d < best_d {
                best_d = d;
                best = Some(q);
            }
        }
        let (name, bx, by) = best?;
        let name = name.filter(|n| !n.is_empty())?;
        let turn = atan2(y - by, bx - x) / (std::f64::consts::PI / 4.0);
        let k = ((dfo_js::round(turn) % 8.0) + 8.0) % 8.0;
        Some((name.to_string(), COMPASS_WAYS[k as usize]))
    }

    /// Whether the place on a pixel past the Bay is a port town by its provider's word.
    pub fn at(&self, px: f64, py: f64) -> bool {
        !in_bay(px, py) && self.places.at(px, py).is_some_and(|p| p.port)
    }

    /// The Chebyshev distance (map pixels) to the nearest port of the sea past the Bay, or None.
    pub fn nearest_px(&mut self, px: f64, py: f64) -> Option<f64> {
        self.fresh();
        self.nearest(px, py).map(|q| max((q.px - px).abs(), (q.py - py).abs()))
    }

    /// The waters' area (`seaAreaAt`): on the Bay its region; past it the province's district under the pixel, and
    /// at sea the nearest port's; -1 for none.
    ///
    /// The region and theatre lookups take whole pixels, so a fractional pixel reads them at its floor's pixel (never
    /// cut toward 0, which would put -0.5 on the Bay): the same district, and the same province except on a province's
    /// very edge (the JS samples its picture at the fraction). The game's callers pass whole, finite pixels.
    pub fn sea_area_at(&mut self, px: f64, py: f64) -> f64 {
        let a = area_at(px.floor() as i64, py.floor() as i64, self.region_at, self.theatre_at) as f64;
        if a >= 0.0 || in_bay(px, py) {
            return a;
        }
        self.fresh();
        self.nearest(px, py).map_or(-1.0, |q| q.area)
    }
}
