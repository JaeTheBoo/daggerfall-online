//! The port's own Morrowind files (src/systems/ownMwAssets.js): the tree under `src/assets/mw/` is a Data Files tree
//! (`meshes/`, `textures/`), so a file's canonical path is everything after it, lower case. The JS takes the `.nif`
//! and `.dds` files through Vite's glob and fetches each the first time a rig asks; here they are read from disk.
//! The archive ranks after the player's own loose files and before every .bsa (src/systems/urlArchive.js makeVendoredArchive).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The tree, from the repository root.
pub const OWN_MW_DIR: &str = "src/assets/mw";

/// `ownMwDataPath`: `../assets/mw/meshes/thunderlock.nif` -> `meshes/thunderlock.nif`; a path outside the tree keeps
/// its base name.
pub fn own_mw_data_path(file: &str) -> String {
    let p = file.replace('\\', "/").to_lowercase();
    match p.find("assets/mw/") {
        Some(at) => p[at + "assets/mw/".len()..].to_string(),
        None => p[p.rfind('/').map_or(0, |i| i + 1)..].to_string(),
    }
}

/// `OWN_MW_URLS`: every `.nif` and `.dds` under `root` (the repository's `src/assets/mw`) by its canonical path.
pub fn own_mw_files(root: &Path) -> BTreeMap<String, PathBuf> {
    fn walk(dir: &Path, out: &mut BTreeMap<String, PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "nif" || x == "dds") {
                out.insert(own_mw_data_path(&p.to_string_lossy()), p);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_is_a_data_files_tree() {
        assert_eq!(own_mw_data_path("../assets/mw/meshes/Thunderlock.NIF"), "meshes/thunderlock.nif");
        assert_eq!(own_mw_data_path("..\\assets\\mw\\textures\\a.dds"), "textures/a.dds");
        assert_eq!(own_mw_data_path("/elsewhere/b.nif"), "b.nif");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/assets/mw");
        let files = own_mw_files(&root);
        assert!(files.contains_key("meshes/thunderlock.nif"), "{:?}", files.keys().take(5).collect::<Vec<_>>());
        assert!(files.keys().all(|k| !k.starts_with('/') && (k.ends_with(".nif") || k.ends_with(".dds"))));
    }
}
