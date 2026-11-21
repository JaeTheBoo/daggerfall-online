//! The decorator's catalogue (src/systems/decor/decorCatalogue.js): every piece Daggerfall furnishes, read out of
//! BLOCKS.BSA (`collect`, collectDecor and addDecorNature) and filed, named and ordered (`entries`, decorCatalogue).
//! Entries keep the JS's shape as JSON so dfo-tail's decorRoomEntries and filterDecor read them as they are.

pub mod collect;
pub mod entries;

use std::sync::{Arc, OnceLock};

pub use collect::{add_decor_nature, collect_decor, Collected};
pub use entries::decor_catalogue;

/// decorScan.js decorScanDeps modelRadius: each model piece's ARCH3D header radius in metres (GLOBAL_SCALE), kept on
/// the entry as `radius` (decorScan.js radiusOf).
// shortcut: a flat's radius (half its billboard's diagonal, flatRadius) is not measured, so flats stay unpriced; upgrade
// with the texture archives' billboard sizes.
pub fn measure_models(cat: &mut [serde_json::Value], arch: &[u8]) {
    const GLOBAL_SCALE: f64 = 0.025;
    let Ok(mut file) = dfo_assets::arch3d::Arch3dFile::new(arch) else { return };
    for e in cat.iter_mut() {
        let Some(id) = e.get("model").and_then(serde_json::Value::as_u64) else { continue };
        let Some(rec) = file.record_index(id as u32) else { continue };
        let r = file.mesh(rec).map_or(0.0, |m| f64::from(m.radius));
        if r > 0.0 {
            e["radius"] = (r * GLOBAL_SCALE).into();
        }
    }
}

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
            let mut cat = decor_catalogue(&c);
            if let Ok(arch) = dfo_scene::build::read_arena2(&a, "ARCH3D.BSA") {
                measure_models(&mut cat, &arch);
            }
            _ = CAT.set(Arc::new(cat));
        });
    });
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_piece_is_measured_and_a_flat_is_not() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let arch = dfo_scene::build::read_arena2(&a, "ARCH3D.BSA").expect("ARCH3D.BSA");
        let file = dfo_assets::arch3d::Arch3dFile::new(&arch).expect("read");
        let id = file.record_id(0);
        let mut cat = vec![serde_json::json!({ "model": id }), serde_json::json!({ "flat": [210, 1] })];
        measure_models(&mut cat, &arch);
        let r = cat[0]["radius"].as_f64().expect("measured");
        assert!(r > 0.0 && dfo_tail::decor::law::decor_price(r, 1.0) > 0.0, "a price for its size");
        assert!(cat[1].get("radius").is_none());
    }
}
