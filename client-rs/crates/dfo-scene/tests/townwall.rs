//! The walled city-state at (407, -259) built natively (`dfo_scene::makers::townwall`) against the JS's bake
//! (conformance/assets/placesown.mjs): the wall's model bit for bit, its carrier block and the open cell record for
//! record. Without ARENA2 or the bake the test skips, as tests/makers.rs does.

use std::collections::HashMap;

use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::blocks::{BlocksFile, RmbBlock};
use dfo_assets::maps::MapsFile;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_scene::build::{all_locations, read_arena2};
use dfo_scene::makers::townwall::{model_of, open_block, town_wall_carrier, town_wall_model, town_wall_model_id};
use dfo_scene::mesh::model_mesh;
use dfo_scene::outline::TOWN_OUTLINE_BLOCK;
use dfo_scene::own::OwnBake;
use dfo_scene::places::{arena_place_id, place_at, PlacesBake, Templates};

fn f32_diff(a: &[f32], b: &[f32]) -> Option<(usize, f32, f32)> {
    if a.len() != b.len() {
        return Some((usize::MAX, a.len() as f32, b.len() as f32));
    }
    a.iter().zip(b).position(|(x, y)| x.to_bits() != y.to_bits()).map(|i| (i, a[i], b[i]))
}

#[test]
fn the_walled_city_matches_the_bake() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("townwall: no ARENA2, skipped");
        return;
    };
    let (Ok(bake), Ok(places)) = (OwnBake::load_default(), PlacesBake::load_default()) else {
        eprintln!("townwall: no bake, skipped");
        return;
    };
    let (px, py) = (407, -259);
    let (maps_b, climate_b, politic_b) = (
        read_arena2(&arena2, "MAPS.BSA").unwrap(),
        read_arena2(&arena2, "CLIMATE.PAK").unwrap(),
        read_arena2(&arena2, "POLITIC.PAK").unwrap(),
    );
    let maps = MapsFile::new(&maps_b, &climate_b, &politic_b).unwrap();
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let templates = Templates::new(&all_locations(&maps));
    let (_, grid) = place_at(&places, &templates, &blocks, px, py).expect("a place stands there");
    let p = places.arena_on(px, py).expect("an Arena place");
    let template = templates.arena_template(p).expect("its template");
    let template_names = &template.exterior.exterior_data.block_names;
    let map_id = arena_place_id(p);
    let (w, h) = (grid.width, grid.height);

    // the blocks as the client serves them (the port's own, else the game's) and the game's own
    let mut classic: HashMap<String, RmbBlock> = HashMap::new();
    for n in grid.block_names.iter().chain(template_names) {
        if let Some(b) = blocks.block_by_name(n).ok().and_then(|b| b.rmb_block) {
            classic.insert(n.clone(), b);
        }
    }
    let served = |n: &str| bake.blocks.get(n).or_else(|| classic.get(n));
    let game = |n: &str| classic.get(n);
    let (wall, carrier) =
        town_wall_carrier(&grid.block_names, w, h, template_names, map_id, &served, &game).expect("a wall");
    eprintln!("townwall: {} pieces, {} gates, {} markers", wall.pieces.len(), wall.gates.len(), wall.markers.len());

    // the carrier and the open cell, record for record
    let name = &grid.block_names[0];
    assert_eq!(&carrier.fld_header.name, name);
    assert_eq!(Some(&carrier), bake.blocks.get(name), "{name}: the carrier");
    assert_eq!(Some(&open_block(TOWN_OUTLINE_BLOCK)), bake.blocks.get(TOWN_OUTLINE_BLOCK), "the open cell");

    // the wall's model, bit for bit
    let arch_b = read_arena2(&arena2, "ARCH3D.BSA").unwrap();
    let mut arch = Arch3dFile::new(&arch_b).unwrap();
    let mut tex: HashMap<u32, Option<Vec<u8>>> = HashMap::new();
    let mut size = |a: u32, r: u32| {
        let bytes = tex.entry(a).or_insert_with(|| read_arena2(&arena2, &tex_name(a)).ok());
        let file = bytes.as_ref().and_then(|b| TextureFile::load(b, &tex_name(a), None).ok());
        file.and_then(|t| ((r as i32) < t.record_count()).then(|| t.size(r as i32)))
            .map_or((1.0, 1.0), |(w, h)| (w as f64, h as f64))
    };
    let id = town_wall_model_id(map_id);
    let got = town_wall_model(&wall.pieces, |m| {
        let i = arch.record_index(m)?;
        Some(model_of(&model_mesh(&arch.mesh(i).ok()?, &mut size)))
    })
    .into_mesh();
    let want = bake.models.get(&id).expect("the bake's wall model");
    let mut bad = Vec::new();
    for (what, d) in [
        ("positions", f32_diff(&got.positions, &want.positions)),
        ("normals", f32_diff(&got.normals, &want.normals)),
        ("uvs", f32_diff(&got.uvs, &want.uvs)),
    ] {
        if let Some(d) = d {
            bad.push(format!("{id} {what}: {d:?}"));
        }
    }
    if got.indices != want.indices {
        let at = got.indices.iter().zip(&want.indices).position(|(a, b)| a != b);
        bad.push(format!("{id} indices differ ({} vs {}, first at {at:?})", got.indices.len(), want.indices.len()));
    }
    if got.draws != want.draws {
        bad.push(format!("{id} draws: {:?} vs {:?}", got.draws, want.draws));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
