//! Mournhold's and Solitude's own blocks, made natively (`makers::capital_blocks`), against the JS's bake: each the
//! record `rmb_from_json` reads back. Skips where ARENA2 or the bake is missing.

use dfo_scene::makers::capital_blocks::{capital_block, capital_block_names};
use dfo_scene::own::OwnBake;

const PREFIXES: [&str; 5] = ["TESGM", "TESAM", "TESLS", "TESGS", "TESAS"];

#[test]
fn capital_blocks_match_the_bake() {
    if dfo_assets::arena2_path().is_none() {
        eprintln!("skip: no ARENA2");
        return;
    }
    let Ok(bake) = OwnBake::load_default() else {
        eprintln!("skip: no own bake");
        return;
    };
    let mut want: Vec<&String> = bake.blocks.keys().filter(|n| PREFIXES.iter().any(|p| n.starts_with(p))).collect();
    want.sort();
    assert!(!want.is_empty(), "the bake holds no capital blocks");
    let mut names = capital_block_names();
    names.sort();
    assert_eq!(names.iter().collect::<Vec<_>>(), want, "the names the maker answers");
    let mut bad = Vec::new();
    for name in &want {
        let ours = capital_block(name).expect("a capital block");
        let theirs = &bake.blocks[*name];
        if &ours != theirs {
            let (a, b) = (&ours.fld_header, &theirs.fld_header);
            let auto = a.auto_map_data.iter().zip(&b.auto_map_data).filter(|(x, y)| x != y).count();
            let tiles = (0..16)
                .flat_map(|x| (0..16).map(move |y| (x, y)))
                .filter(|&(x, y)| a.ground_data.ground_tiles[x][y] != b.ground_data.ground_tiles[x][y])
                .count();
            let trees = (0..16)
                .flat_map(|x| (0..16).map(move |y| (x, y)))
                .filter(|&(x, y)| a.ground_data.ground_scenery[x][y] != b.ground_data.ground_scenery[x][y])
                .count();
            let recs = ours.misc3d_object_records == theirs.misc3d_object_records
                && ours.misc_flat_object_records == theirs.misc_flat_object_records;
            bad.push(format!("{name}: automap {auto}, tiles {tiles}, trees {trees}, records same {recs}"));
        }
    }
    eprintln!("{} of {} blocks match", want.len() - bad.len(), want.len());
    assert!(bad.is_empty(), "blocks apart from the bake:\n{}", bad.join("\n"));
}
