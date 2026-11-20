//! Every own place laid natively stands the scene the JS's bake stands, mesh for mesh and texture for texture: the
//! place as `load_place` lays it (the makers alone) against its grid laid with the bake's blocks, models and
//! pictures. Skips without ARENA2 or the bakes, as tests/makers.rs does.

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::MapsFile;
use dfo_scene::build::{all_locations, lay_grid, lay_grid_with, load_place, read_arena2};
use dfo_scene::own::OwnBake;
use dfo_scene::places::{place_at, PlacesBake, Templates};

#[test]
fn own_places_lay_as_the_bake_lays_them() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("native: no ARENA2, skipped");
        return;
    };
    let (Ok(places), Ok(own)) = (PlacesBake::load_default(), OwnBake::load_default()) else {
        eprintln!("native: no bake, skipped");
        return;
    };
    let (m, c, p) = (
        read_arena2(&arena2, "MAPS.BSA").unwrap(),
        read_arena2(&arena2, "CLIMATE.PAK").unwrap(),
        read_arena2(&arena2, "POLITIC.PAK").unwrap(),
    );
    let maps = MapsFile::new(&m, &c, &p).unwrap();
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let templates = Templates::new(&all_locations(&maps));
    // Mournhold, Solitude, the walled city-state, two of the Imperial City's pixels and a countryside town
    for (x, y) in [(3293, 550), (1569, -430), (407, -259), (2069, 658), (2066, 660), (1592, -424)] {
        let (_, grid) = place_at(&places, &templates, &blocks, x, y).unwrap();
        let want = lay_grid_with(&arena2, &blocks, &grid, Some(&own)).unwrap();
        let got = load_place(&arena2, &places, x, y).unwrap().unwrap();
        assert_eq!(got.scene.meshes.len(), want.scene.meshes.len(), "({x}, {y}): meshes");
        assert!(got.scene == want.scene, "({x}, {y}): the scene");
        assert!(got.textures == want.textures, "({x}, {y}): the textures");
        // the app's own path (no place, so no wall): a capital's slice the same
        if (x, y) != (407, -259) {
            assert!(lay_grid(&arena2, &grid).unwrap().scene == want.scene, "({x}, {y}): lay_grid");
        }
    }
}
