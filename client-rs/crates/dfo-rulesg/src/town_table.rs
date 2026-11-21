//! The towns by map id (`// src/world/worldWide/townTable.js`): the host's own rows (the Bay's MAPS.BSA towns), and
//! past them the world's registry, asked at each read, in the table's own shape.

use std::collections::HashMap;

use serde::Serialize;

/// A town's row: its name, pixel, region, type and (where it has one) its location's index.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TownRow {
    pub name: String,
    pub px: f64,
    pub py: f64,
    pub region: f64,
    #[serde(rename = "type")]
    pub kind: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<f64>,
}

/// The table (`createTownTable`). `places` answers a map id from the world's registry (None: no such place, or no
/// registry yet); it is asked only for a map id the table does not hold.
pub struct TownTable<F: Fn(u32) -> Option<TownRow>> {
    own: HashMap<u32, TownRow>,
    places: F,
}

/// `mapId >>> 0`: ToUint32 of a number.
pub fn map_id_u32(map_id: f64) -> u32 {
    dfo_js::to_uint32(map_id)
}

impl<F: Fn(u32) -> Option<TownRow>> TownTable<F> {
    pub fn new(places: F) -> Self {
        Self { own: HashMap::new(), places }
    }
    /// Holds `row` under `map_id`.
    pub fn set(&mut self, map_id: f64, row: TownRow) -> &mut Self {
        self.own.insert(map_id_u32(map_id), row);
        self
    }
    /// The town of a map id: the table's own row, else the registry's place.
    pub fn get(&self, map_id: f64) -> Option<TownRow> {
        let id = map_id_u32(map_id);
        self.own.get(&id).cloned().or_else(|| (self.places)(id))
    }
    pub fn has(&self, map_id: f64) -> bool {
        self.get(map_id).is_some()
    }
    /// How many rows the table itself holds.
    pub fn size(&self) -> usize {
        self.own.len()
    }
}
