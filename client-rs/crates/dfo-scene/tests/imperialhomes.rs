//! The Imperial City's fabric homes (`dfo_scene::makers::imperial_homes`) against conformance/assets/imperialhomes.mjs:
//! each slice's candidates, buildings and doors.

mod sdcommon;

use dfo_scene::makers::imperial_homes::{fabric_homes_in, home_candidates};
use sdcommon::{f64s, fixture, same};
use serde_json::json;

const SLICES: [i32; 7] = [312, 287, 337, 211, 413, 160, 0];

#[test]
fn imperial_homes_match_the_js() {
    let Some(want) = fixture("imperialhomes") else { return };
    let got: Vec<_> = SLICES
        .iter()
        .map(|&s| {
            let h = fabric_homes_in(s);
            let doors: Vec<f64> = h.doors.iter().flat_map(|d| [f64::from(d.key), d.x, d.z, d.nx, d.nz]).collect();
            json!({
                "candidates": home_candidates(s).iter().map(|p| p.key).collect::<Vec<_>>(),
                "buildings": h.buildings.iter().map(|b| json!([b.key, b.kind, b.quality, b.faction_id])).collect::<Vec<_>>(),
                "doors": f64s(&doors),
            })
        })
        .collect();
    same("imperial homes", &json!(got), &want);
}
