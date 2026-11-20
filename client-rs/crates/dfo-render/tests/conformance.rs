//! The passes' data against the JS (conformance/assets/passes.mjs): the spectral flats' maps, IsEmissive, the classic
//! sky's day and night panoramas, the frame for a minute of the day and .NET's Random. Skips without ARENA2 or the
//! fixture (`node conformance/run-all.mjs`).

use dfo_assets::baseimage::{self, SPECTRAL_ALPHA, SPECTRAL_EYES_PATCHED};
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::sky::SkyFile;
use dfo_assets::texture::{is_emissive, TextureFile};
use dfo_render::sky::{apply_night_stars, night_sky_image_name, sky_frame_for_time};
use dfo_render::{NetRandom, SkyPanorama};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fixture() -> Option<(PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/passes.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

fn read(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn rgb(v: &Value) -> [f32; 3] {
    let a = v.as_array().unwrap();
    std::array::from_fn(|i| a[i].as_f64().unwrap() as f32)
}

#[test]
fn the_passes_data_matches_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL"), "ART_PAL.COL").unwrap();
    for (key, want) in fx["spectral"].as_object().unwrap() {
        let (archive, record) = key.split_once('/').unwrap();
        let name = format!("TEXTURE.{archive}");
        let bytes = read(&arena2, &name);
        let t = TextureFile::load(&bytes, &name, Some(pal.clone())).unwrap();
        let mut spec = t.bitmap(record.parse().unwrap(), 0).unwrap().unwrap();
        baseimage::set_spectral(&mut spec);
        let albedo =
            baseimage::get_color32(&spec, &t.palette, Some(0), 0, Some(SPECTRAL_EYES_PATCHED), SPECTRAL_ALPHA).unwrap();
        let em = baseimage::get_spectral_emission_colors32(
            &spec,
            &albedo,
            0,
            SPECTRAL_EYES_PATCHED,
            [255, 0, 0],
            [0, 0, 0, 255],
        )
        .unwrap();
        assert_eq!(fnv(&albedo.colors), want["albedo"], "{key} albedo");
        assert_eq!(fnv(&em.colors), want["emission"], "{key} emission");
        assert_eq!(em.width as i64, want["width"].as_i64().unwrap(), "{key}");
    }
    let mut emissive = Vec::new();
    for a in 0..512 {
        for r in 0..64 {
            if is_emissive(a, r) {
                emissive.push(serde_json::json!([a, r]));
            }
        }
    }
    assert_eq!(Value::Array(emissive), fx["emissive"]);
    for (name, frames) in fx["day"].as_object().unwrap() {
        let bytes = read(&arena2, name);
        let f = SkyFile::load(&bytes, name).unwrap();
        for (want, frame) in frames.as_array().unwrap().iter().zip([0, 17, 31, 32, 45, 63]) {
            let p = SkyPanorama::day(&f, frame).unwrap();
            assert_eq!(fnv(&p.rgba), want["colors"], "{name} frame {frame}");
            assert_eq!(p.width as i64, want["width"].as_i64().unwrap());
            assert_eq!(p.clear_color, rgb(&want["clear"]), "{name} frame {frame} clear");
            assert_eq!(p.fill_color, rgb(&want["fill"]), "{name} frame {frame} fill");
        }
    }
    let mut random = NetRandom::new(0);
    for index in [3, 9, 17, 27] {
        let want = &fx["night"][index.to_string()];
        let name = night_sky_image_name(index);
        assert_eq!(name, want["name"].as_str().unwrap());
        let probe = ImgFile::load(&read(&arena2, &name), &name, None).unwrap();
        let pal_name = probe.palette_name();
        let img_pal = DfPalette::from_file(&read(&arena2, pal_name), pal_name).unwrap();
        let mut bmp = probe.bitmap(0, 0).unwrap().clone();
        apply_night_stars(&mut bmp.data, &mut random);
        let c = baseimage::get_color32(&bmp, &img_pal, None, 0, None, 255).unwrap();
        let p = SkyPanorama::night(c.width as u32, c.height as u32, &c.colors);
        assert_eq!(fnv(&p.rgba), want["colors"], "{name}");
        assert_eq!(
            (p.width as i64, p.height as i64),
            (want["width"].as_i64().unwrap(), want["height"].as_i64().unwrap())
        );
        assert_eq!(p.clear_color, rgb(&want["clear"]), "{name} clear");
        assert_eq!(p.fill_color, rgb(&want["fill"]), "{name} fill");
    }
    for (i, want) in fx["frames"].as_array().unwrap().iter().enumerate() {
        let got = sky_frame_for_time(i as i32 * 7, 0);
        assert_eq!(got.map(|f| f as i64), want.as_i64(), "minute {}", i * 7);
    }
    let mut r = NetRandom::new(0);
    for want in fx["doubles"].as_array().unwrap() {
        // serde_json's default float parse can land one ulp off the JS's shortest form.
        let (got, want) = (r.next_double(), want.as_f64().unwrap());
        assert!((got - want).abs() <= f64::EPSILON, "{got} {want}");
    }
    let mut r7 = NetRandom::new(7);
    for want in fx["nexts"].as_array().unwrap() {
        assert_eq!(r7.next(0, 6) as i64, want.as_i64().unwrap());
    }
}
