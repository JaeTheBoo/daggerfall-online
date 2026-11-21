//! The town look (`dfo_scene::climate` town_look_base, with_town_look) against conformance/assets/townlook.mjs: every
//! province and zone pair and the swap on each climate base.

mod sdcommon;

use dfo_scene::climate::{town_look_base, with_town_look};
use sdcommon::{fixture, same};
use serde_json::json;

const PROVINCES: [Option<&str>; 12] = [
    None,
    Some("Skyrim"),
    Some("HighRock"),
    Some("Hammerfell"),
    Some("Sumurset"),
    Some("Valenwood"),
    Some("Elsweyr"),
    Some("BlackMarsh"),
    Some("Morrowind"),
    Some("Imperial"),
    Some("Orsinium"),
    Some("constructor"),
];
const ZONES: [Option<&str>; 8] = [
    None,
    Some("highRockWrothgar"),
    Some("morrowindAshlands"),
    Some("morrowindRedMountain"),
    Some("morrowindVelothi"),
    Some("cyrodiilJerall"),
    Some("cyrodiilBlackwood"),
    Some("skyrimTundra"),
];

#[test]
fn town_look_matches_js() {
    let Some(want) = fixture("townlook") else { return };
    let bases: Vec<Vec<Option<i32>>> =
        PROVINCES.iter().map(|&p| ZONES.iter().map(|&z| town_look_base(p, z)).collect()).collect();
    let swaps: Vec<Vec<(i32, Option<i32>)>> = [0, 100, 300, 400]
        .iter()
        .map(|&c| [None, Some(0), Some(100), Some(300), Some(400)].iter().map(|&b| with_town_look(c, b)).collect())
        .collect();
    same("townlook", &json!({ "bases": bases, "swaps": swaps }), &want);
}
