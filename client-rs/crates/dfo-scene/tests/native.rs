//! Every own place laid with no bake at all: the scene the native makers stand is the one the JS's bake stands, mesh
//! for mesh and texture for texture. One test in its own binary, since it sets $DFO_OWN. Skips without ARENA2 or the
//! bakes, as tests/makers.rs does.

use dfo_scene::build::load_place;
use dfo_scene::own::OwnBake;
use dfo_scene::places::PlacesBake;

#[test]
fn own_places_lay_the_same_without_the_bake() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("native: no ARENA2, skipped");
        return;
    };
    let (Ok(places), Ok(_)) = (PlacesBake::load_default(), OwnBake::load_default()) else {
        eprintln!("native: no bake, skipped");
        return;
    };
    // Mournhold, Solitude, the walled city-state and two of the Imperial City's pixels
    let pixels = [(3293, 550), (1569, -430), (407, -259), (2069, 658), (2066, 660)];
    let baked: Vec<_> = pixels.iter().map(|&(x, y)| load_place(&arena2, &places, x, y).unwrap().unwrap()).collect();
    std::env::set_var("DFO_OWN", "/nonexistent/own.json");
    for (&(x, y), want) in pixels.iter().zip(&baked) {
        let got = load_place(&arena2, &places, x, y).unwrap().unwrap();
        assert_eq!(got.scene.meshes.len(), want.scene.meshes.len(), "({x}, {y}): meshes");
        assert!(got.scene == want.scene, "({x}, {y}): the scene");
        assert!(got.textures == want.textures, "({x}, {y}): the textures");
    }
}
