//! The Tamriel trace over the player's ARENA2 against the JS (`conformance/intro.fixture.mjs`, the git-ignored
//! fixtures/assets/intro-trace.json). Skips without ARENA2 or the fixture.
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_ui_intro::tamriel_trace::*;
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:x}")
}

fn read(name: &str) -> Option<Vec<u8>> {
    let dir = dfo_assets::arena2_path()?;
    let hit =
        std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

#[test]
fn trace_matches_the_js() {
    let p = format!("{}/../../conformance/fixtures/assets/intro-trace.json", env!("CARGO_MANIFEST_DIR"));
    let (Ok(text), Some(art)) = (std::fs::read_to_string(&p), read("ART_PAL.COL")) else {
        eprintln!("skipped: no ARENA2 or no {p}");
        return;
    };
    let art = DfPalette::from_file(&art, "ART_PAL.COL").unwrap();
    let picture = ImgFile::load(&read("TMAP00I0.IMG").unwrap(), "TMAP00I0.IMG", Some(art.clone())).unwrap();
    let picker = ImgFile::load(&read("TAMRIEL2.IMG").unwrap(), "TAMRIEL2.IMG", Some(art)).unwrap();
    let own_name = picture.palette_name();
    let own = DfPalette::from_file(&read(own_name).unwrap(), own_name).unwrap();
    let blue = sea_indices(&|i| [own.red(i), own.green(i), own.blue(i)]);
    let (pk, pc) = (picker.bitmap(0, 0).unwrap(), picture.bitmap(0, 0).unwrap());
    for j in serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap() {
        let niben = j["niben"].as_bool().unwrap();
        let t = trace_tamriel_picture(&pk.data, &pc.data, pk.width as usize, pk.height as usize, &blue, niben).unwrap();
        assert_eq!(t.w as u64, j["w"].as_u64().unwrap());
        let mut counts = std::collections::BTreeMap::new();
        for &p in &t.province {
            *counts.entry(p.to_string()).or_insert(0u64) += 1;
        }
        let js: std::collections::BTreeMap<String, u64> =
            j["counts"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap())).collect();
        assert_eq!(counts, js, "niben {niben}");
        assert_eq!(fnv(&t.land), j["land"].as_str().unwrap(), "niben {niben}");
        assert_eq!(fnv(&t.province), j["province"].as_str().unwrap(), "niben {niben}");
    }
}
