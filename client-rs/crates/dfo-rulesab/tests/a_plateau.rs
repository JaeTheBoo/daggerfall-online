//! spawnPlateauFloor and plateauDry against the JS (conformance/dfo-rulesab/a_plateau.mjs), on the Bay and past it.
mod common;

use common::{check, i, Windows};
use dfo_rulesab::spawn_ground::*;
use serde_json::json;

#[test]
fn plateau_matches_js() {
    check("a_plateau.json", 161, |name, a| match name {
        "consts" => json!({ "dry": SPAWN_DRY_ELEVATION, "stride": DRY_COLUMN_STRIDE, "margin": DRY_MARGIN }),
        "plateau" => {
            let (w, px, py) = (Windows::new(&a[2]), i(&a[0]), i(&a[1]));
            let floor = spawn_plateau_floor(&w, px, py);
            json!({ "floor": floor, "dry": plateau_dry(&w, px, py), "over": floor > SPAWN_DRY_ELEVATION })
        }
        _ => panic!("unknown case {name}"),
    });
}

/// The country seam reads each pixel once a version and afresh when the version moves.
#[test]
fn country_ground_keeps_per_version() {
    use std::cell::Cell;
    let cases = common::cases("a_plateau.json");
    let c = cases.iter().find(|c| c[0] == "plateau").unwrap();
    let a = c[1].as_array().unwrap();
    let w = Windows::new(&a[2]);
    let (px, py) = (i(&a[0]), i(&a[1]));
    let ver = Cell::new(0u32);
    let g = CountryGround::new(&w, || ver.get());
    let want = plateau_dry(&w, px, py);
    assert_eq!(g.dry(px, py), want);
    assert_eq!(g.dry(px, py), want);
    ver.set(1);
    assert_eq!(g.dry(px, py), want);
    let seam: &dyn Fn(i64, i64) -> bool = &|x, y| g.dry(x, y);
    assert_eq!(seam(px, py), want);
}
