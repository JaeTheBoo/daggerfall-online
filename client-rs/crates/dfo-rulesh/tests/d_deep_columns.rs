//! deepWatersHost.js's water-column queries against the JS (conformance/dfo-rulesh/d_deep_columns.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesh::deep_columns::{
    raw_water_column, swimmable_seafloor_y, water_column, ColumnPixel, ColumnTile, FloorHeights, MapData, WaterColumn,
};
use serde_json::{json, Value};

/// The fixture's made-up tile, the same whole arithmetic as the JS's.
struct Tile(f64);

impl ColumnTile for Tile {
    fn is_ocean_connected(&self) -> bool {
        self.0 != 1.0
    }
    fn has_distance_field(&self) -> bool {
        self.0 != 2.0
    }
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool {
        ((lx / 7.0).floor() + (lz / 5.0).floor()) % 4.0 != 0.0
    }
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64) {
        (lx * 1.5 + self.0 * 819.2, lz * 1.25 - self.0 * 409.6)
    }
    fn blended_climate_base_depth(&self, lx: f64, lz: f64) -> f64 {
        40.0 + lx * 0.01 - lz * 0.002
    }
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64 {
        lz * 0.3 + lx * 0.05
    }
}

fn col(c: Option<WaterColumn>, raw: bool) -> Value {
    match c {
        None => Value::Null,
        Some(c) if raw => json!({ "oceanY": num(c.ocean_y), "seafloorY": num(c.seafloor_y),
            "renderedSeafloorY": num(c.rendered_seafloor_y), "depth": num(c.depth) }),
        Some(c) => json!({ "oceanY": num(c.ocean_y), "seafloorY": num(c.seafloor_y), "depth": num(c.depth) }),
    }
}

#[test]
fn deep_columns() {
    let samples: Vec<f32> = (0..129 * 129)
        .map(|i| (((i * 37) % 101) as f64 / 101.0 * 0.02 + (i / 129) as f64 / 129.0 * 0.01) as f32)
        .collect();
    let tilemap: Vec<u8> =
        (0..128 * 128).map(|i| if (i * 7) % 11 < 6 { 0 } else { ((i * 3) % 64) as u8 }).collect();
    let floor = FloorHeights {
        vertex_local_y: (0..65 * 65).map(|i| (-10.0 - ((i * 13) % 29) as f64 * 1.5) as f32).collect(),
        floor_quad_water: (0..64 * 64).map(|i| u8::from(i % 7 != 0)).collect(),
    };
    check("d_deep_columns.json", 600, |_, a| {
        let tile = Tile(f(&a[0]));
        let pixel = a[1].as_str().unwrap();
        let p = ColumnPixel {
            has_state: pixel != "none",
            tile: a[2].as_bool().unwrap().then_some(&tile),
            map: MapData {
                samples: (pixel != "none").then_some(&samples[..]),
                tilemap: (pixel == "tilemap").then_some(&tilemap[..]),
            },
            floor: (pixel == "floor").then_some(&floor),
        };
        let (wd, lx, lz, by) = (f(&a[3]), f(&a[4]), f(&a[5]), f(&a[6]));
        json!({
            "swim": swimmable_seafloor_y(&p, lx, lz, by, wd).map_or(Value::Null, num),
            "water": col(water_column(&p, lx, lz, by, wd), false),
            "raw": col(raw_water_column(&p, lx, lz, by, wd), true),
        })
    });
}
