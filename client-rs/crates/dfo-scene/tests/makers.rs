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
        let Some(m) = dfo_scene::makers::capital_model(id) else { continue };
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
    assert!(done >= 6, "only {done} models are native");
    assert!(bad.is_empty(), "{bad:#?}");
}
