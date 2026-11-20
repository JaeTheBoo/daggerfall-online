//! The ship's name plaque (dfo_scene::sail_away::plaque) against src/scenes/comeSailAway/shipPlaque.js (conformance/assets/scb_sea.mjs): the
//! block lettering's picture byte for byte, and the board's fit on a hull made in code. Skips when the fixture is
//! missing.

use dfo_scene::sail_away::plaque::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_sea.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_sea)");
            None
        }
    }
}
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-9 * (1.0 + b.abs()), "{what}: {a} vs {b}");
}

#[test]
fn plaque_pictures_match_js() {
    let Some(fx) = fixture() else { return };
    for p in fx["plaque"]["pics"].as_array().unwrap() {
        let name = p["name"].as_str().unwrap();
        assert_eq!(name_width(name.trim(), &BlockLetters) as u64, p["width"].as_u64().unwrap(), "{name}");
        let pic = paint_plaque(name, &BlockLetters);
        match &p["pic"] {
            Value::Null => assert!(pic.is_none(), "{name}"),
            v => {
                let pic = pic.unwrap();
                assert_eq!((pic.width as u64, pic.height as u64), (v["w"].as_u64().unwrap(), v["h"].as_u64().unwrap()));
                assert_eq!(fnv(&pic.data), v["hash"].as_str().unwrap(), "{name}");
            }
        }
    }
}

#[test]
fn plaque_fits_hull_as_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["plaque"];
    let h = &p["hull"];
    let mesh = HullMesh {
        positions: h["positions"].as_array().unwrap().iter().map(f).collect(),
        indices: h["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
    };
    let b = &p["build"];
    let build =
        HullBuild { deck: f(&b["deck"]), bow_z: f(&b["bowZ"]), aft_z: f(&b["aftZ"]), half_width: f(&b["halfWidth"]) };
    let g = GriddedMesh::new(&mesh);
    assert_eq!(planking_of(std::slice::from_ref(&g), &build, 1.0), p["planking"].as_i64().map(|i| i as usize));
    close(letter_of(&build), f(&p["letter"]), "letter");
    for (k, (side, want)) in [1.0, -1.0].iter().zip(p["stations"].as_array().unwrap()).enumerate() {
        let st = bow_station(&g, &build, *side).unwrap();
        close(st.z_fore, f(&want["zFore"]), &format!("station {k}"));
        close(st.letter, f(&want["letter"]), "station letter");
        close(st.dy, f(&want["dy"]), "station dy");
    }
    for (z, want) in [-2.0, 0.0, 5.0, 8.0, 9.5].iter().zip(p["rails"].as_array().unwrap()) {
        close(rail_of(&g, &build, 1.0, *z, 0.1), f(want), "rail");
    }
    for want in p["boards"].as_array().unwrap() {
        let side = f(&want["side"]);
        let st = bow_station(&g, &build, side);
        let got = plaque_on_bow(&g, &build, side, f(&want["aspect"]), f(&want["share"]), st);
        if want.get("none").is_some() {
            assert!(got.is_none());
            continue;
        }
        let got = got.unwrap();
        close(got.length, f(&want["length"]), "length");
        close(got.height, f(&want["height"]), "height");
        let pos: Vec<f32> = want["pos"].as_array().unwrap().iter().map(|v| f(v) as f32).collect();
        assert_eq!(got.positions, pos, "positions");
        let nrm: Vec<u8> = got.normals.iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(fnv(&nrm), want["nrm"].as_str().unwrap(), "normals");
        let uvs: Vec<f32> = want["uvs"].as_array().unwrap().iter().map(|v| f(v) as f32).collect();
        assert_eq!(got.uvs, uvs, "uvs");
        let idx: Vec<u32> = want["idx"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!(got.indices, idx, "indices");
    }
}

#[test]
fn plaque_pool_paints_once_and_sweeps() {
    let mut pool = ShipPlaques::default();
    let (r, pic) = pool.picture_of("Gull", &BlockLetters);
    assert!(r.is_some() && pic.is_some());
    let (r2, pic2) = pool.picture_of("Gull", &BlockLetters);
    assert_eq!(r, r2);
    assert!(pic2.is_none(), "painted once");
    assert_eq!(pool.picture_of("   ", &BlockLetters), (None, None));
    pool.drawn(2, "Gull");
    let mut freed = Vec::new();
    for _ in 0..=PLAQUE_IDLE_DRAWS + 120 {
        let (gone, f) = pool.sweep();
        freed.extend(f);
        if !gone.is_empty() {
            assert_eq!(gone, vec!["2|Gull".to_string()]);
        }
    }
    assert_eq!(freed, vec![0], "the unseen name's picture let go");
}
