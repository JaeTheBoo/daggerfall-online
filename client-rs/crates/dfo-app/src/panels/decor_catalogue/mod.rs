//! The decorator's catalogue (src/systems/decor/decorCatalogue.js): every piece Daggerfall furnishes, read out of
//! BLOCKS.BSA (`collect`, collectDecor and addDecorNature) and filed, named and ordered (`entries`, decorCatalogue).
//! Entries keep the JS's shape as JSON so dfo-tail's decorRoomEntries and filterDecor read them as they are.

pub mod collect;
pub mod entries;

use std::sync::{Arc, OnceLock};

pub use collect::{add_decor_nature, collect_decor, Collected};
pub use entries::decor_catalogue;

/// decorScan.js's read of every block into one catalogue, once a session.
// CLIENT-DECIDES: the whole of BLOCKS.BSA is read on a thread at the first ask (the JS reads a few blocks a frame);
// None until it is done or when ARENA2 is not there.
pub fn catalogue() -> Option<Arc<Vec<serde_json::Value>>> {
    static CAT: OnceLock<Arc<Vec<serde_json::Value>>> = OnceLock::new();
    static STARTED: std::sync::Once = std::sync::Once::new();
    if let Some(c) = CAT.get() {
        return Some(c.clone());
    }
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            let Some(a) = dfo_assets::arena2_path() else { return };
            let Ok(bytes) = dfo_scene::build::read_arena2(&a, "BLOCKS.BSA") else { return };
            let Ok(file) = dfo_assets::blocks::BlocksFile::new(&bytes) else { return };
            let blocks = (0..file.count()).filter_map(|i| file.block(i).ok());
            let mut c = collect_decor(blocks, Collected::new());
            add_decor_nature(&mut c);
            _ = CAT.set(Arc::new(decor_catalogue(&c)));
        });
    });
    None
}
