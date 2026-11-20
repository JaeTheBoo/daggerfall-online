//! Holds `itemicon.rs` to the JS (conformance/itemart.fixture.mjs): every picture an item template draws in a list,
//! with its dye, as requestIcon's classic arm makes it (size and an FNV-1a hash of the RGBA), its opaque bounds and the
//! fit law's answer for each slot box. Skips without ARENA2 (the fixture is not written then).
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_ui::image::bitmap_rgba;
use dfo_ui::itemicon::{fit_icon, icon_bitmap, opaque_bounds, ICON_CAP};
use dfo_ui::paperdoll::DyeTarget;
use serde_json::Value;

fn fnv(b: &[u8]) -> String {
    let h = b.iter().fold(0x811c9dc5u32, |h, x| (h ^ *x as u32).wrapping_mul(0x01000193));
    format!("{h:08x}")
}

fn read(arena2: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    let hit = std::fs::read_dir(arena2)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

#[test]
fn every_item_picture_draws_and_fits_as_the_js() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets/itemart/pictures.json");
    let (Ok(text), Some(arena2)) = (std::fs::read_to_string(p), dfo_assets::arena2_path()) else { return };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL").unwrap(), "ART_PAL.COL").unwrap();
    let boxes: Vec<f64> = fx["boxes"].as_array().unwrap().iter().map(|b| b.as_f64().unwrap()).collect();
    let rows = fx["rows"].as_array().unwrap();
    assert!(rows.len() > 1000);
    let mut files = std::collections::HashMap::new();
    let mut bad = Vec::new();
    for r in rows {
        let a = r["archive"].as_u64().unwrap();
        let name = format!("TEXTURE.{a:03}");
        let bytes = files.entry(a).or_insert_with(|| read(&arena2, &name));
        let tex = bytes.as_deref().and_then(|b| TextureFile::load(b, &name, Some(pal.clone())).ok());
        let dye = match (r["dye"].as_f64(), r["target"].as_i64()) {
            (Some(d), Some(0)) => Some((d as u8, DyeTarget::Clothing)),
            (Some(d), Some(1)) => Some((d as u8, DyeTarget::WeaponsAndArmor)),
            _ => None,
        };
        let bmp = tex.as_ref().and_then(|t| icon_bitmap(t, r["record"].as_i64().unwrap() as i32, dye));
        let Some(bmp) = bmp else {
            if r["missing"] != true {
                bad.push(format!("{r}: no picture"));
            }
            continue;
        };
        if r["missing"] == true {
            bad.push(format!("{}/{}: drew a picture the JS misses", a, r["record"]));
            continue;
        }
        let img = bitmap_rgba(&bmp, &pal, Some(0));
        let b = opaque_bounds(&img);
        let got = (img.width as u64, img.height as u64, fnv(&img.rgba), b.map(|b| [b.x, b.y, b.w, b.h].map(u64::from)));
        let jb = &r["bounds"];
        let want = (
            r["w"].as_u64().unwrap(),
            r["h"].as_u64().unwrap(),
            r["rgba"].as_str().unwrap().to_string(),
            (!jb.is_null()).then(|| ["x", "y", "w", "h"].map(|k| jb[k].as_u64().unwrap())),
        );
        if got != want {
            bad.push(format!("{a}/{} dye {dye:?}: got {got:?} want {want:?}", r["record"]));
            continue;
        }
        for (bx, f) in boxes.iter().zip(r["fits"].as_array().unwrap()) {
            let [_, _, w, h] = got.3.unwrap();
            let fit = fit_icon(w as f64, h as f64, *bx, 1.0, ICON_CAP, true).unwrap();
            let n = |k: &str| f[k].as_f64().unwrap();
            let want = (n("prescale"), n("outW"), n("outH"), f["smooth"].as_bool().unwrap(), n("cssW"), n("cssH"));
            if (fit.prescale, fit.out_w, fit.out_h, fit.smooth, fit.css_w, fit.css_h) != want {
                bad.push(format!("{a}/{} box {bx}: got {fit:?} want {want:?}", r["record"]));
            }
        }
    }
    assert!(bad.is_empty(), "{} differ, first: {:#?}", bad.len(), &bad[..bad.len().min(8)]);
}
