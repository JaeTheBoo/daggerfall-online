//! Port of src/world/merchantYards/merchantYardMap.js: a town's yards on its town map. Every cell of a yard's ground is
//! drawn in the General Store's byte in the block row that holds it (a port's shipyard a shop's, its lighthouse a
//! house's), and its name goes in the places of the block its middle stands in. Where a yard stands is the site law's.

use dfo_scene::makers::town_fabric::NAV_CELL;
use dfo_sysb::nr::port_places::{port_place_name, valid_port_site};
use dfo_tail::yards::merchant::{valid_yard_kind, yard_name};
use serde_json::Value;

/// BUILDING_TYPES.GeneralStore: the type a yard is drawn and lettered as.
pub const YARD_MAP_TYPE: u8 = 9;
/// The byte a yard's ground is drawn in (an automap byte is its building type + 1).
pub const YARD_MAP_BYTE: u8 = YARD_MAP_TYPE + 1;
/// BUILDING_TYPES.House2: a lighthouse is lettered as a keeper's home.
pub const LIGHTHOUSE_MAP_TYPE: u8 = 18;
/// A block's cells a side (NAV_CELLS_PER_BLOCK) and its side in metres.
pub const YARD_MAP_CELLS: i64 = 64;
pub const YARD_MAP_BLOCK_M: f64 = YARD_MAP_CELLS as f64 * NAV_CELL;

/// A name on the town map: its words, its place in its block (m), its building type and the yard kind it names.
#[derive(Clone, Debug, PartialEq)]
pub struct MapPlace {
    pub name: String,
    pub position: [f64; 3],
    pub building_type: u8,
    pub yard: Option<String>,
}

/// A block row of the town map (the hosts' toggleExteriorAutomap rows).
#[derive(Clone, Debug, PartialEq)]
pub struct MapRow {
    pub x: i64,
    pub y: i64,
    pub auto_map: Vec<u8>,
    pub places: Vec<MapPlace>,
}

/// A yard's site as the map reads it: its kind, its south-west cell and its cells, its middle (the location's
/// metres), its keeper's name and its own name.
#[derive(Clone, Debug, PartialEq)]
pub struct YardSite {
    pub kind: Option<String>,
    pub gx: i64,
    pub gy: i64,
    pub nx: i64,
    pub nz: i64,
    pub x: f64,
    pub z: f64,
    pub keeper_name: Option<String>,
    pub name: Option<String>,
}

/// `yardTownBlocks(rows, sites)`: the rows with the town's yards drawn on them and named.
pub fn yard_town_blocks(rows: &mut [MapRow], sites: &[YardSite]) {
    let n = YARD_MAP_CELLS;
    for s in sites {
        let kv = s.kind.as_deref().map(|k| Value::String(k.into()));
        let yard = valid_yard_kind(kv.as_ref()).map(|y| y.key);
        let Some(kind) = yard.or_else(|| valid_port_site(s.kind.as_deref())) else { continue };
        let ty = match kind {
            "lighthouse" => LIGHTHOUSE_MAP_TYPE,
            _ => YARD_MAP_TYPE,
        };
        for cy in s.gy..s.gy + s.nz {
            for cx in s.gx..s.gx + s.nx {
                let (bx, by) = (cx.div_euclid(n), cy.div_euclid(n));
                let Some(r) = rows.iter_mut().find(|r| r.x == bx && r.y == by) else { continue };
                if r.auto_map.is_empty() {
                    continue;
                }
                let i = (n - 1 - (cy - by * n)) * n + (cx - bx * n);
                if let Some(b) = r.auto_map.get_mut(i as usize) {
                    *b = ty + 1;
                }
            }
        }
        let bx = (s.x / YARD_MAP_BLOCK_M).floor() as i64;
        let by = (s.z / YARD_MAP_BLOCK_M).floor() as i64;
        let Some(r) = rows.iter_mut().find(|r| r.x == bx && r.y == by) else { continue };
        let name = if yard.is_some() {
            let keeper = s.keeper_name.as_deref().map(|k| Value::String(k.into()));
            yard_name(Some(&Value::String(kind.into())), keeper.as_ref())
        } else {
            s.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| port_place_name(Some(kind), None, None))
        };
        r.places.push(MapPlace {
            name,
            position: [s.x - bx as f64 * YARD_MAP_BLOCK_M, 0.0, s.z - by as f64 * YARD_MAP_BLOCK_M],
            building_type: ty,
            yard: Some(kind.into()),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yard_is_drawn_and_named_in_its_block() {
        let mut rows = vec![MapRow { x: 0, y: 0, auto_map: vec![0; 64 * 64], places: vec![] }];
        let site = YardSite {
            kind: Some("stable".into()),
            gx: 0,
            gy: 0,
            nx: 2,
            nz: 1,
            x: 3.0,
            z: 4.0,
            keeper_name: None,
            name: None,
        };
        let junk = YardSite { kind: Some("moat".into()), ..site.clone() };
        yard_town_blocks(&mut rows, &[site, junk]);
        assert_eq!(rows[0].auto_map[63 * 64], YARD_MAP_BYTE);
        assert_eq!(rows[0].auto_map[63 * 64 + 1], YARD_MAP_BYTE);
        assert_eq!(rows[0].auto_map[62 * 64], 0);
        assert_eq!(rows[0].places.len(), 1);
        assert_eq!(rows[0].places[0].position, [3.0, 0.0, 4.0]);
    }
}
