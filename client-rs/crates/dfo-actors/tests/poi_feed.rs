//! Holds `dfo_actors::poi::feed` to the JS POI feed: replays the steps `conformance/actors/poi_feed.mjs` drove the
//! real `createPoiFeed` through (a fake service, kept copy and clock) and compares what the feed shows after each.

mod common;

use common::{load, Value};
use dfo_actors::poi::feed::{AssetMemory, Draft, FeedResponse, PoiFeed, POI_ASSET_MEMORY_BYTES};
use serde_json::json;

const PIXELS: [(f64, f64); 5] = [(120.0, 340.0), (-3000.0, 4000.0), (999.0, 499.0), (5000.0, -7000.0), (1.0, 1.0)];

fn snap(f: &PoiFeed) -> Value {
    json!({
        "version": f.version(),
        "gen": f.generation(),
        "all": f.all().iter().map(|e| json!([e.id, e.rev, e.draft, e.doc["name"]])).collect::<Vec<_>>(),
        "at": PIXELS.iter().map(|&(x, y)| f.at_pixel(x, y).iter().map(|e| e.id.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "live": f.live_of("poi-000000000001").map(|e| e.rev),
    })
}

fn deep(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| deep(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, p)| y.get(k).is_some_and(|q| deep(p, q)))
        }
        _ => a == b,
    }
}

fn response(r: &Value) -> Result<FeedResponse, String> {
    if r["net"] == true {
        return Err("net".into());
    }
    Ok(FeedResponse {
        status: r["status"].as_u64().unwrap() as u16,
        text: r["text"].as_str().unwrap().to_string(),
        etag: r["etag"].as_str().map(str::to_string),
    })
}

#[test]
fn feed_matches_js() {
    let cases = load("poi_feed");
    let mut feed = PoiFeed::new();
    let steps = cases[0]["r"].as_array().unwrap();
    assert!(steps.len() >= 18);
    for (i, s) in steps.iter().enumerate() {
        let (t, base) = (s["t"].as_f64().unwrap(), s["base"].as_str());
        let ask = match s["act"].as_str().unwrap() {
            "start" => {
                feed.read_kept(base, s["kept"].as_str().unwrap().as_bytes());
                feed.start();
                None
            }
            "tick" => feed.tick(t, base),
            "refresh" => feed.refresh(t, base),
            "overlay" => {
                let drafts = s["drafts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| {
                        let e =
                            (!d[1].is_null()).then(|| Draft { rev: d[1]["rev"].as_f64(), doc: d[1]["doc"].clone() });
                        (d[0].as_str().unwrap().to_string(), e)
                    })
                    .collect();
                feed.set_overlay(drafts);
                None
            }
            a => panic!("unknown act {a}"),
        };
        let got_ask = ask.as_ref().map_or(Value::Null, |a| json!({ "url": a.url, "inm": a.if_none_match }));
        assert_eq!(got_ask, s["ask"], "step {i} ask");
        if ask.is_some() {
            let _ = feed.answered(t, response(&s["res"]));
        }
        let got = snap(&feed);
        assert!(deep(&got, &s["after"]), "step {i} {}\n got  {got}\n want {}", s["act"], s["after"]);
    }
    for c in &cases[1..] {
        let mut f = PoiFeed::new();
        f.read_kept(Some("https://a.example"), c["a"]["kept"].as_str().unwrap().as_bytes());
        let ids: Vec<String> = f.all().iter().map(|e| e.id.clone()).collect();
        let got = json!({ "version": f.version(), "all": ids, "etagFree": true });
        assert!(deep(&got, &c["r"]), "kept {}: got {got}", c["a"]["kept"]);
    }
}

#[test]
fn asset_memory_lets_the_oldest_go() {
    let mut m = AssetMemory::default();
    m.remember("a", vec![0; POI_ASSET_MEMORY_BYTES - 10]);
    m.remember("b", vec![0; 5]);
    assert_eq!(m.bytes(), POI_ASSET_MEMORY_BYTES - 5);
    m.remember("c", vec![0; 6]);
    assert!(m.get("a").is_none() && m.get("b").is_some() && m.get("c").is_some());
}
