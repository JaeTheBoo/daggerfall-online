//! The jungle's trees in the game (src/systems/jungleTreesAssets.js): the owner's files under
//! `src/assets/jungle/source/`, the largest a tree is drawn, where it reads its sun, the far pictures' alpha cut, and
//! the five species read and packed for the tree door. No ARENA2 is read.
//!
//! shortcut: the roadside pairs (src/world/jungle/jungleRoadside.js readPair) are not ported; the pack stands the species alone, as the
//! JS does when a pair will not read. Low Poly Trees' door's own rules are [`super::lpt_door`].

use super::models::{jungle_files, pack_jungle_trees, read_jungle_species, Packed, JUNGLE_SPECIES};

/// The largest a jungle tree is drawn, a share of the owner's (src/world/terrain/jungleNature.js JUNGLE.emergentScale's top).
pub const JUNGLE_SCALE_MAX: f64 = 1.55;
/// A jungle tree reads its sun this far up its own height (its crown), never at its root under the canopy.
pub const JUNGLE_SUN_LIFT: f64 = 0.6;
/// The renderer's tree slot (Low Poly Trees' is 0).
pub const JUNGLE_TREE_SLOT: u32 = 1;
/// Where the owner's files stand, from the repository root.
pub const JUNGLE_SOURCE_DIR: &str = "src/assets/jungle/source";

/// src/systems/jungleTreesAssets.js JUNGLE_URLS: the owner's files by name, the five species' OBJ, MTL and picture and the
/// three roadside pairs' OBJ and MTL.
pub const JUNGLE_FILES: [&str; 21] = [
    "jungle_tree.obj",
    "jungle_tree.mtl",
    "jungle_tree_252w.png",
    "jungle_tree2.obj",
    "jungle_tree2.mtl",
    "jungle_tree2_252w.png",
    "jungle_tree3.obj",
    "jungle_tree3.mtl",
    "jungle_tree3_252w.png",
    "jungle_tree4.obj",
    "jungle_tree4.mtl",
    "jungle_tree4_252w.png",
    "jungle_tree5.obj",
    "jungle_tree5.mtl",
    "jungle_tree5_252w.png",
    "pine.obj",
    "pine.mtl",
    "pine-1.obj",
    "pine-1.mtl",
    "pine2.obj",
    "pine2.mtl",
];

/// src/systems/jungleTreesAssets.js cutPicture: a decoded RGBA picture's alpha cut to 0 or 255, as a flat's.
pub fn cut_picture(rgba: &mut [u8]) {
    for a in rgba.iter_mut().skip(3).step_by(4) {
        *a = if *a >= 128 { 255 } else { 0 };
    }
}

/// The tree set's `load`: the five species read from `read` (a file name to its bytes) and packed.
pub fn load_jungle_trees(read: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>) -> Result<Packed, String> {
    let mut texts = Vec::new();
    for s in JUNGLE_SPECIES.iter() {
        let (obj, mtl) = jungle_files(s);
        if !JUNGLE_FILES.contains(&obj.as_str()) || !JUNGLE_FILES.contains(&mtl.as_str()) {
            return Err(format!("the jungle names a file it does not carry: {obj}"));
        }
        let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
        texts.push((text(read(&obj)?), text(read(&mtl)?)));
    }
    let sources: Vec<(&str, &str)> = texts.iter().map(|(o, m)| (o.as_str(), m.as_str())).collect();
    pack_jungle_trees(&read_jungle_species(&sources)?, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owner_s_trees_load_and_every_file_is_carried() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(JUNGLE_SOURCE_DIR);
        for f in JUNGLE_FILES {
            assert!(root.join(f).is_file(), "{f}");
        }
        let packed = load_jungle_trees(&mut |n| std::fs::read(root.join(n)).map_err(|e| e.to_string())).unwrap();
        assert_eq!(packed.protos.len(), JUNGLE_SPECIES.len());
        let mut px = [9, 9, 9, 1, 9, 9, 9, 127, 9, 9, 9, 128, 9, 9, 9, 254];
        cut_picture(&mut px);
        assert_eq!([px[3], px[7], px[11], px[15]], [0, 0, 255, 255]);
    }
}
