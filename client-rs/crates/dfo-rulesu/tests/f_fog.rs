//! The deep's fog column against the JS (conformance/dfo-rulesu/f_fog.mjs).
mod common;

use std::cell::RefCell;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_hosts::sea::deep::fog_presentation;
use dfo_rulesh::deep_columns::WaterColumn;
use dfo_rulesu::fog_column::{dw_locate, fog_column_at, Located};
use dfo_terrain::deep::SwimState;
use dfo_terrain::sampler::TERRAIN_SIZE;

const COMP: [f64; 3] = [1234.5, -3.25, -987.125];
const ORIGIN: [i32; 2] = [140, 220];

fn built(px: i32, py: i32) -> bool {
    (218..=222).contains(&py) && (138..=142).contains(&px) && (px + py) % 4 != 0
}

/// The fixture's pixelTranslation (JS `%` is Rust's on integers here: both signs positive).
fn translation(px: i32, py: i32) -> [f64; 3] {
    [
        f64::from(px - 140) * TERRAIN_SIZE + 1234.5,
        f64::from((px * 7 + py * 3) % 11) * 1.5 - 3.25,
        -f64::from(py - 220) * TERRAIN_SIZE - 987.125 + if py % 2 != 0 { 0.0625 } else { 0.0 },
    ]
}

fn locate(x: f64, z: f64) -> Option<Located> {
    dw_locate(x, z, COMP, ORIGIN, built, translation)
}

/// The fixture's stood-in rawWaterColumn.
fn raw(at: &Located) -> Option<WaterColumn> {
    if (at.px + at.py) % 3 == 0 {
        return None;
    }
    let depth = ((at.lx * 0.01 + at.lz * 0.003 + f64::from(at.px)) % 20.0) - 2.0;
    let ocean_y = at.base_y + 5.0;
    Some(WaterColumn { ocean_y, seafloor_y: ocean_y - depth, rendered_seafloor_y: ocean_y - depth - 1.0, depth })
}

fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn the_fog_column_matches_the_js() {
    let swim = RefCell::new(SwimState::default());
    check("f_fog.json", 3, |name, a| match name {
        "consts" => {
            let mut keys = Vec::new();
            for py in 218..=222 {
                for px in 138..=142 {
                    if built(px, py) {
                        keys.push(format!("{px},{py}"));
                    }
                }
            }
            json!([TERRAIN_SIZE, COMP, ORIGIN, keys])
        }
        "dwLocate" => json!(a[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| locate(f(&p[0]), f(&p[1])).map(|l| json!([l.px, l.py, num(l.lx), num(l.lz), num(l.base_y)])))
            .collect::<Vec<_>>()),
        "fogPresentation" => json!(a[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|fr| {
                let (camera, centre) = (p3(&fr["camera"]), p3(&fr["centre"]));
                let playing = fr.get("playing").is_none_or(|p| p != false);
                let col = |x: f64, z: f64| fog_column_at(x, z, locate, raw);
                let (under, ocean_y) = fog_presentation(
                    camera,
                    centre,
                    fr["swimming"].as_bool().unwrap(),
                    playing,
                    2.0,
                    |oy| swim.borrow_mut().presentation_underwater(oy, camera[1], centre[1]),
                    &col,
                );
                json!({ "under": under, "oceanY": num(ocean_y) })
            })
            .collect::<Vec<_>>()),
        _ => panic!("unknown case {name}"),
    });
}
