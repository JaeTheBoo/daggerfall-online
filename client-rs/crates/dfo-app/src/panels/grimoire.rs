//! The DFO Grimoire dress over Enhanced Plus (src/ui/grimoireDress.js, worn when `plusDress` is `grimoire`, the command
//! line's `--dress` over the stored pref): its pieces are cut from the GrimoireUI pack's pictures
//! (public/art/grimoire-ui/Img) and the two served JPEGs (grimoire-wood.jpg, grimoire-dial-chest.png) by
//! dfo-ui-systems' `build_grimoire_art`. While it is worn, the painted desk stands behind every Enhanced window.
//!
//! Departure: the dress's ink, plates, vials and paper over each window are the JS's CSS rewrites of the DOM windows;
//! dfo-ui-enhanced's kit has no dress seam, so only the desk is drawn.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use dfo_ui::image::UiImage;
use dfo_ui_systems::grimoire::art::build_grimoire_art;
use dfo_ui_systems::grimoire::dress::{plus_dress, GRIMOIRE_DRESS};

use crate::store::Store;

/// The dress is worn: Enhanced Plus, and `--dress` (else the stored `plusDress`) says grimoire.
pub fn worn(skin: super::Skin, cli: Option<&str>, store: &Store) -> bool {
    skin.is_plus() && plus_dress(cli, Some(store.get("pref:plusDress", "none"))) == GRIMOIRE_DRESS
}

/// The JS's art folder, beside client-rs.
// shortcut: read from the source tree at run time; a packaged client ships the pictures beside the binary.
fn art_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art")
}

/// A served picture by its name: a PNG, or a JPEG by its extension.
fn served(path: &Path) -> Option<UiImage> {
    let decoded = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg")) {
        std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| super::decode_jpeg_bytes(&b))
    } else {
        super::decode_png(path)
    };
    decoded.map_err(|e| eprintln!("dfo-app: grimoire art {} ({e})", path.display())).ok()
}

/// Every piece by its `--grim-*` name.
pub fn pieces() -> Result<BTreeMap<String, UiImage>, String> {
    let dir = art_dir();
    let pack = |name: &str| served(&dir.join(format!("grimoire-ui/Img/{name}.IMG.png")));
    let file = |name: &str| served(&dir.join(name));
    build_grimoire_art(&pack, &file, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_are_cut_from_the_pack_and_the_wood() {
        let p = pieces().expect("public/art holds the pack");
        // The frame's board is grimoire-wood.jpg's: the JPEG decodes.
        let wood = served(&art_dir().join("grimoire-wood.jpg")).expect("the wood decodes");
        assert_eq!((wood.width, wood.height), (301, 567));
        assert!(p.contains_key("desk") && p.contains_key("frame"));
    }

    #[test]
    fn the_dress_is_worn_over_plus_alone() {
        let mut s = Store::default();
        assert!(!worn(super::super::Skin::EnhancedPlus, None, &s));
        assert!(worn(super::super::Skin::EnhancedPlus, Some("grimoire"), &s));
        s.set("pref:plusDress", "grimoire".into());
        assert!(worn(super::super::Skin::EnhancedPlus, None, &s));
        assert!(!worn(super::super::Skin::Classic, None, &s));
        assert!(!worn(super::super::Skin::EnhancedPlus, Some("none"), &s));
    }
}
