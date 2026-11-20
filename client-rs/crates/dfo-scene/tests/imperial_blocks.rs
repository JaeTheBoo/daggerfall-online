//! The Imperial City's own blocks (`TESAI`), made natively (`makers::imperial_blocks`), against the JS's bake: each
//! the record `rmb_from_json` reads back. Skips where ARENA2 or the bake is missing.

use dfo_scene::makers::imperial_blocks::imperial_block;
use dfo_scene::own::OwnBake;

#[test]
fn imperial_blocks_match_the_bake() {
    if dfo_assets::arena2_path().is_none() {
        eprintln!("skip: no ARENA2");
        return;
    }
    let Ok(bake) = OwnBake::load_default() else {
        eprintln!("skip: no own bake");
        return;
    };
    let mut want: Vec<&String> = bake.blocks.keys().filter(|n| n.starts_with("TESAI")).collect();
    want.sort();
    assert!(!want.is_empty(), "the bake holds no Imperial City blocks");
    let mut bad = Vec::new();
    for name in &want {
        let ours = imperial_block(name).expect("an Imperial City block");
        let theirs = &bake.blocks[*name];
        if &ours != theirs {
            let (a, b) = (&ours.fld_header, &theirs.fld_header);
            let auto = a.auto_map_data.iter().zip(&b.auto_map_data).filter(|(x, y)| x != y).count();
            let cells = |f: &dyn Fn(usize, usize) -> bool| {
                (0..16).flat_map(|x| (0..16).map(move |y| (x, y))).filter(|&(x, y)| f(x, y)).count()
            };
            let tiles = cells(&|x, y| a.ground_data.ground_tiles[x][y] != b.ground_data.ground_tiles[x][y]);
            let trees = cells(&|x, y| a.ground_data.ground_scenery[x][y] != b.ground_data.ground_scenery[x][y]);
            let models = ours.misc3d_object_records == theirs.misc3d_object_records;
            let flats = ours.misc_flat_object_records == theirs.misc_flat_object_records;
            let rest = a.num_misc3d_object_records == b.num_misc3d_object_records
                && a.num_misc_flat_object_records == b.num_misc_flat_object_records
                && a.name == b.name
                && ours.sub_records == theirs.sub_records;
            bad.push(format!(
                "{name}: automap {auto}, tiles {tiles}, trees {trees}, models same {models}, flats same {flats}, rest {rest}"
            ));
        }
    }
    eprintln!("{} of {} blocks match", want.len() - bad.len(), want.len());
    assert!(bad.is_empty(), "blocks apart from the bake:\n{}", bad.join("\n"));
}
