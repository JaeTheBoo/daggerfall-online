//! The guns' flash matches the JS (conformance/assets/gunflash.mjs): seeded frames' core, centre and flame mask,
//! bit for bit. Without the fixture the test passes empty.
use dfo_fpview::gun_flash::{flash_body, flash_body_point, flash_mask};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/gunflash.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn bits(m: &[u8]) -> String {
    m.iter().map(|&b| char::from(b'0' + b)).collect()
}

#[test]
fn flashes_match() {
    let Some(fx) = fixture() else { return };
    let mut hits = 0;
    for (f, fr) in fx["frames"].as_array().unwrap().iter().enumerate() {
        let (w, h) = (fr["width"].as_u64().unwrap() as usize, fr["height"].as_u64().unwrap() as usize);
        let data: Vec<u8> = fr["data"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
        let body = flash_body(w, h, &data).map(|b| bits(&b));
        assert_eq!(body.as_deref(), fr["body"].as_str(), "frame {f} body");
        let point = flash_body_point(w, h, &data);
        match point {
            None => assert!(fr["point"].is_null(), "frame {f} point"),
            Some([x, y]) => {
                assert_eq!(x.to_bits(), fr["point"]["x"].as_f64().unwrap().to_bits(), "frame {f} x");
                assert_eq!(y.to_bits(), fr["point"]["y"].as_f64().unwrap().to_bits(), "frame {f} y");
                hits += 1;
            }
        }
        assert_eq!(bits(&flash_mask(w, h, &data)), fr["mask"].as_str().unwrap(), "frame {f} mask");
    }
    assert!(hits > 10, "enough frames carry a flash");
}
