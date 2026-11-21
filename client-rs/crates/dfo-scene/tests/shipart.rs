//! The ships' painted pictures (`dfo_scene::ships::{galleon_art, large_boat_art}`) against
//! conformance/assets/shipart.mjs: every picture by record, the stern gallery's glow and each ship's stand-ins, bare and
//! in Daggerfall's colours over a made palette.

mod sdcommon;

use dfo_scene::df_look::DfLook;
use dfo_scene::sd::pixel_kit::Img;
use dfo_scene::ships::galleon_art::{galleon_art, galleon_glow, galleon_stand_ins};
use dfo_scene::ships::large_boat_art::{large_boat_art, large_boat_stand_ins};
use sdcommon::{fixture, fnv, same};
use serde_json::{json, Value};

fn made_palette() -> [u8; 768] {
    std::array::from_fn(|j| (((j / 3) * [7, 13, 29][j % 3]) % 256) as u8)
}

fn pic(p: &Img) -> [Value; 3] {
    [json!(p.width), json!(p.height), json!(fnv(&p.colors))]
}

fn art(list: &[(u32, Img)]) -> Value {
    json!(list
        .iter()
        .map(|(r, p)| {
            let [w, h, c] = pic(p);
            json!([r, w, h, c])
        })
        .collect::<Vec<_>>())
}

#[test]
fn ship_art_matches_js() {
    let Some(want) = fixture("shipart") else { return };
    same("galleon", &art(&galleon_art()), &want["galleon"]);
    let glow: Vec<Value> =
        [0, 6, 21, 106, 121].iter().map(|&r| json!([r, galleon_glow(r).map(|g| json!(pic(&g)))])).collect();
    same("glow", &json!(glow), &want["glow"]);
    same("largeBoat", &art(&large_boat_art()), &want["largeBoat"]);
    same("galleonBare", &art(&galleon_stand_ins(None)), &want["galleonBare"]);
    same("largeBoatBare", &art(&large_boat_stand_ins(None)), &want["largeBoatBare"]);
    let mut look = DfLook::new(made_palette());
    same("galleonLook", &art(&galleon_stand_ins(Some(&mut look))), &want["galleonLook"]);
    same("largeBoatLook", &art(&large_boat_stand_ins(Some(&mut look))), &want["largeBoatLook"]);
}

#[test]
fn day_windows_are_holes_and_night_twins_whole() {
    let ins = galleon_stand_ins(None);
    let day = &ins.iter().find(|p| p.0 == 6).unwrap().1;
    let night = &ins.iter().find(|p| p.0 == 106).unwrap().1;
    assert!(day.colors.chunks_exact(4).any(|t| t[3] == 0));
    assert!(night.colors.chunks_exact(4).all(|t| t[3] == 255));
}
