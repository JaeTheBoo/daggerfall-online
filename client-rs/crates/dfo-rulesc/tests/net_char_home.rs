//! A character's home, the page's half, against the JS: conformance/fixtures/rulesc/net_char_home.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::char_home::{self as ch, PartsReader, PartsWhy};
use serde_json::{json, Value};

/// A frame said by its part's length and ends, as the fixture writes it.
fn said(frames: Vec<Value>) -> Value {
    let out = frames.into_iter().map(|mut f| {
        let d: Vec<u16> = f["d"].as_str().unwrap_or("").encode_utf16().collect();
        let end = |a: usize, b: usize| String::from_utf16_lossy(&d[a.min(d.len())..b.min(d.len())]);
        let o = f.as_object_mut().expect("a frame is an object");
        o.shift_remove("d");
        o.insert("n".into(), json!(d.len()));
        o.insert("a".into(), json!(end(0, 8)));
        o.insert("z".into(), json!(end(d.len().saturating_sub(8), d.len())));
        f
    });
    Value::Array(out.collect())
}

#[test]
fn char_home() {
    common::check("net_char_home.json", 60, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!([ch::CHAR_HOME_PREFIX, ch::HOME_LEND_MS, ch::HOME_STAMP_FIELD, ch::HOME_LAW_V,
                { "refused": ch::HOME_CLOSE_REFUSED, "replaced": ch::HOME_CLOSE_REPLACED, "lost": ch::HOME_CLOSE_LOST },
                ch::HOME_PART_CHARS]),
            "framesOf" => {
                let len = common::f(&args[1]) as usize;
                let c = args[2].as_str().unwrap_or("a");
                let text = c.repeat(len - len.min(3)) + &"end"[..len.min(3)];
                said(ch::frames_of(args[0].as_object().unwrap_or(&Default::default()), &text))
            }
            "partsReader" => {
                let mut r = PartsReader::new(common::f(&args[0]) as usize);
                let outs: Vec<Value> = args[1]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|f| {
                        let t = r.take(f);
                        let why = match r.why {
                            None => Value::Null,
                            Some(PartsWhy::Parts) => json!("parts"),
                            Some(PartsWhy::TooLarge) => json!("too-large"),
                        };
                        json!([t, why])
                    })
                    .collect();
                json!(outs)
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
