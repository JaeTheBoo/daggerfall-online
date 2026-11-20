//! The native makers (`dfo_scene::makers`) against the JS's bake (conformance/assets/placesown.mjs: own.json +
//! own.bin), which stays the conformance reference: every baked picture texel for texel, every baked model vertex for
//! vertex. Without the bake the tests skip, as every ARENA2 test here does.

use dfo_scene::makers::paint::{capital_art, urban_pictures, CAPITAL_ARCHIVE, URBAN_ARCHIVE};
use dfo_scene::own::OwnBake;

fn bake() -> Option<OwnBake> {
    dfo_assets::arena2_path()?;
    OwnBake::load_default().ok()
}

#[test]
fn painted_pictures_match_the_bake() {
    let Some(bake) = bake() else {
        eprintln!("makers: no bake, skipped");
        return;
    };
    let (cap, urban) = (capital_art(), urban_pictures());
    let mut bad = Vec::new();
    for (key, want) in &bake.textures {
        let pic = match key.archive as u32 {
            CAPITAL_ARCHIVE => cap.get(&(key.record as u32)),
            URBAN_ARCHIVE => urban.get(&(key.record as u32)),
            _ => None,
        };
        let Some(pic) = pic else {
            bad.push(format!("{}_{}: not painted", key.archive, key.record));
            continue;
        };
        if (pic.width, pic.height) != (want.width, want.height) || pic.bottom_up() != want.rgba {
            let got = pic.bottom_up();
            let first = got.iter().zip(&want.rgba).position(|(a, b)| a != b);
            bad.push(format!("{}_{}: differs at byte {first:?}", key.archive, key.record));
        }
    }
    assert!(bake.textures.len() >= 25, "the bake holds {} pictures", bake.textures.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

fn f32_diff(a: &[f32], b: &[f32]) -> Option<(usize, f32, f32)> {
    if a.len() != b.len() {
        return Some((usize::MAX, a.len() as f32, b.len() as f32));
    }
    a.iter().zip(b).position(|(x, y)| x.to_bits() != y.to_bits()).map(|i| (i, a[i], b[i]))
}

#[test]
fn capital_models_match_the_bake() {
    let Some(bake) = bake() else {
        eprintln!("makers: no bake, skipped");
        return;
    };
    let (mut done, mut bad) = (0, Vec::new());
    let mut ids: Vec<_> = bake.models.keys().copied().collect();
    ids.sort();
    for id in ids {
        let Some(m) = dfo_scene::makers::own_model(id) else { continue };
        let (got, want) = (m.into_mesh(), &bake.models[&id]);
        done += 1;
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
            bad.push(format!("{id} indices differ ({} vs {})", got.indices.len(), want.indices.len()));
        }
        if got.draws != want.draws {
            bad.push(format!("{id} draws: {:?} vs {:?}", got.draws, want.draws));
        }
    }
    eprintln!("makers: {done} native models checked");
    assert!(done >= 10, "only {done} models are native");
    assert!(bad.is_empty(), "{bad:#?}");
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// Every picture the JS paints (placesown.mjs `painted`: capitalArt and urbanPictures whole, baked or not).
#[test]
fn every_painted_picture_matches_the_js() {
    let p =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/placesown.json");
    let Some(fx) = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    else {
        eprintln!("makers: no fixture, skipped");
        return;
    };
    let Some(want) = fx["painted"].as_object() else {
        eprintln!("makers: fixture without painted pictures, skipped");
        return;
    };
    let (cap, urban) = (capital_art(), urban_pictures());
    let mut got = std::collections::BTreeMap::new();
    for (archive, set) in [(CAPITAL_ARCHIVE, &cap), (URBAN_ARCHIVE, &urban)] {
        for (record, pic) in set {
            got.insert(format!("{archive}_{record}"), (pic.width, pic.height, fnv(&pic.bottom_up())));
        }
    }
    let mut bad = Vec::new();
    for (key, w) in want {
        let w = (w[0].as_u64().unwrap() as u32, w[1].as_u64().unwrap() as u32, w[2].as_str().unwrap().to_string());
        if got.get(key) != Some(&w) {
            bad.push(format!("{key}: {:?} vs {w:?}", got.get(key)));
        }
    }
    assert_eq!(got.len(), want.len(), "the painters paint {} pictures, the JS {}", got.len(), want.len());
    assert!(bad.is_empty(), "{bad:#?}");
}
