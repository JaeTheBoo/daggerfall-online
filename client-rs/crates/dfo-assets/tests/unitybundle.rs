//! Matches conformance/assets/unitybundle.mjs: made UnityFS bundles read by src/formats/unity/unityBundle.js and by
//! dfo_assets::unity_bundle: the container, the serialized files, every texture decoded (whole and capped), the text
//! assets, the mip rule and the errors. Skips without the fixture (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_assets::lz4::lz4_block_decompress;
use dfo_assets::unity_bundle::{mip_level_for, mip_span, UnityBundle, Value};
use serde_json::{json, Value as J};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn base64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let s: Vec<u8> = s.bytes().filter(|&c| c != b'=').collect();
    let mut out = Vec::new();
    for ch in s.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in ch.iter().enumerate() {
            n |= (val(c) as u32) << (18 - 6 * i);
        }
        for i in 0..ch.len() - 1 {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    out
}

fn summary(bytes: &Vec<u8>, max: f64) -> J {
    let b = match UnityBundle::open(bytes, max, None) {
        Ok(b) => b,
        Err(e) => return json!({ "error": e }),
    };
    let textures: Vec<J> = b
        .textures
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (img, error) = match b.texture_rgba(bytes, i, None) {
                Ok(img) => (json!({ "width": img.width, "height": img.height, "data": fnv(&img.data) }), J::Null),
                Err(e) => (J::Null, json!(e)),
            };
            json!({ "name": t.name, "width": t.width, "height": t.height, "format": t.format, "mipCount": t.mip_count,
                "filterMode": t.filter_mode, "wrapU": t.wrap_u, "img": img, "error": error })
        })
        .collect();
    let assets: Vec<J> = b
        .assets
        .iter()
        .map(|(_, a)| {
            json!({ "name": a.name, "version": a.version, "unityVersion": a.unity_version, "targetPlatform": a.target_platform,
                "littleEndian": a.little_endian, "dataOffset": a.data_offset,
                "types": a.types.iter().map(|t| t.class_id).collect::<Vec<_>>(),
                "objects": a.objects.iter().map(|o| json!([o.path_id.to_string(), o.class_id, o.byte_start, o.byte_size])).collect::<Vec<_>>(),
                "externals": a.externals.iter().map(|e| json!({ "path": e.path, "type": e.ty, "guid": e.guid })).collect::<Vec<_>>() })
        })
        .collect();
    json!({
        "version": b.fs.version, "unityVersion": b.fs.unity_version, "unityRevision": b.fs.unity_revision, "flags": b.fs.flags,
        "files": b.fs.files.iter().map(|f| json!([f.path, f.flags, f.size])).collect::<Vec<_>>(),
        "assets": assets,
        "textures": textures,
        "textAssets": b.text_assets.iter().map(|t| json!([t.name, fnv(&t.bytes), t.text()])).collect::<Vec<_>>(),
    })
}

#[test]
fn bundles_match_the_js() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/unitybundle.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("no fixture {}, skipped", path.display());
        return;
    };
    let want: J = serde_json::from_str(&text).unwrap();
    for k in ["stored", "lz4", "blocks", "ress", "cut", "notunity"] {
        let bytes = base64(want[k]["bytes"].as_str().unwrap());
        assert_eq!(want[k]["full"], summary(&bytes, f64::INFINITY), "{k} whole");
        assert_eq!(want[k]["capped"], summary(&bytes, 3.0), "{k} capped");
    }
    for m in want["mips"].as_array().unwrap() {
        let max = m[4].as_f64().unwrap_or(f64::INFINITY);
        let tex = Value::Object(vec![
            ("m_Width".into(), Value::Int(m[0].as_i64().unwrap())),
            ("m_Height".into(), Value::Int(m[1].as_i64().unwrap())),
            ("m_TextureFormat".into(), Value::Int(m[2].as_i64().unwrap())),
            ("m_MipCount".into(), Value::Int(m[3].as_i64().unwrap())),
        ]);
        let level = mip_level_for(&tex, max);
        assert_eq!(m[5], level, "{m}");
        let (offset, size) = mip_span(&tex, level);
        assert_eq!(m[6], json!({ "offset": offset, "size": size }), "{m}");
    }
    let lit = base64(want["lz4lit"].as_str().unwrap());
    let raw: Vec<u8> = (0..300).map(|i: u32| ((i * 7 + 3) & 255) as u8).collect();
    assert_eq!(lz4_block_decompress(&lit, 300).unwrap(), raw);
}
