//! The approved POI feed held to the JS: `conformance/net10poi.fixture.mjs` ticked the real `createPoiFeed`
//! (src/poi/poiFeed.js) over a fake service and a hand clock (fixtures/net10poi/feed.json). Here a local HTTP server
//! gives the same answers to the net world's pump, frame by frame at the same times: each frame sends the same ask
//! (or none) and leaves the same rows for the POI host, and a second start over the kept copy stands the same POIs
//! before the service answers. An asset's bytes are checked against the sha256 that names them.

use dfo_intent::WorldSource;
use dfo_net::identity::{MemStorage, Storage};
use dfo_net::intent::NetWorld;
use dfo_net::poi_feed::{self, PoiBook, PoiRows};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net10poi/feed.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net10poi")).unwrap()
}

/// One answer the server gives: status, etag, body bytes.
type Reply = (u16, Option<String>, Vec<u8>);
/// What the server was asked: the path and the If-None-Match.
type Asked = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// A local service: answers each request with the next queued reply and keeps what was asked (path, If-None-Match).
async fn serve(queue: Arc<Mutex<Vec<Reply>>>, asked: Asked) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else { return };
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = s.read(&mut chunk).await.unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            let head = String::from_utf8_lossy(&buf).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
            let inm = head
                .lines()
                .find_map(|l| l.strip_prefix("if-none-match: ").or_else(|| l.strip_prefix("If-None-Match: ")))
                .map(|v| v.trim().to_string());
            asked.lock().unwrap().push((path, inm));
            let next = { queue.lock().unwrap().pop() };
            let (status, etag, text) = next.unwrap_or((599, None, b"no answer queued".to_vec()));
            let etag = etag.map_or(String::new(), |e| format!("etag: {e}\r\n"));
            let res =
                format!("HTTP/1.1 {status} X\r\n{etag}content-length: {}\r\nconnection: close\r\n\r\n", text.len());
            let _ = s.write_all(res.as_bytes()).await;
            let _ = s.write_all(&text).await;
            let _ = s.shutdown().await;
        }
    });
    base
}

fn rows_json(r: &PoiRows, pixels: &Value) -> Value {
    json!({
        "version": r.version(),
        "gen": r.generation(),
        "all": r.all().iter().map(|e| json!([e.id, e.rev, e.doc["name"]])).collect::<Vec<_>>(),
        "at": pixels.as_array().unwrap().iter().map(|p| {
            r.at_pixel(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()).iter().map(|e| e.id.clone()).collect::<Vec<_>>()
        }).collect::<Vec<_>>(),
    })
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, p)| y.get(k).is_some_and(|q| same(p, q)))
        }
        _ => a == b,
    }
}

/// The rows the world hands the POI host, through the trait as the app reads them.
fn world_rows(w: &NetWorld) -> PoiRows {
    let any = w.poi_rows().expect("the net world hears the POI feed");
    any.downcast_ref::<PoiRows>().expect("dfo-net's PoiRows").clone()
}

#[tokio::test]
async fn the_feed_asks_and_stands_what_the_js_does_frame_by_frame() {
    let fx = fixture();
    let queue = Arc::new(Mutex::new(Vec::new()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let base = serve(queue.clone(), asked.clone()).await;
    let client = reqwest::Client::new();
    let store = MemStorage::default();
    let mut w = NetWorld::default();
    for (i, s) in fx["steps"].as_array().unwrap().iter().enumerate() {
        let t = s["t"].as_f64().unwrap();
        let before = asked.lock().unwrap().len();
        if let Some(r) = s["res"].as_object() {
            let etag = r.get("etag").and_then(Value::as_str).map(str::to_string);
            let text = r["text"].as_str().unwrap().as_bytes().to_vec();
            queue.lock().unwrap().push((r["status"].as_u64().unwrap() as u16, etag, text));
        }
        poi_feed::pump(&mut w.poi, &client, Some(&base), &store, &|| t).await;
        let got = asked.lock().unwrap()[before..].to_vec();
        let want: Vec<(String, Option<String>)> = match s["ask"].as_object() {
            Some(a) => vec![(
                a["url"].as_str().unwrap().strip_prefix("BASE").unwrap().to_string(),
                a["inm"].as_str().map(str::to_string),
            )],
            None => Vec::new(),
        };
        assert_eq!(got, want, "step {i}: the ask");
        let rows = rows_json(&world_rows(&w), &fx["pixels"]);
        assert!(same(&rows, &s["after"]), "step {i}: {rows} vs {}", s["after"]);
    }

    // a second start over the kept copy (this service's): the POIs stand while the service is out of reach
    let kept = store.get(poi_feed::POI_FEED_CACHE_KEY).expect("the feed was kept");
    assert_eq!(serde_json::from_str::<Value>(&kept).unwrap()["etag"], fx["kept"]["etag"]);
    let mut again = PoiBook::default();
    let t = fx["steps"].as_array().unwrap().last().unwrap()["t"].as_f64().unwrap();
    again.start(Some(&kept), Some(&base));
    assert!(same(&rows_json(&again.rows(), &fx["pixels"]), &fx["kept"]["before"]));
    poi_feed::pump(&mut again, &client, Some("http://127.0.0.1:9"), &store, &|| t).await;
    assert!(same(&rows_json(&again.rows(), &fx["pixels"]), &fx["kept"]["after"]));
    // another service's kept copy is not this one's set
    let mut other = PoiBook::default();
    other.start(Some(&kept), Some("https://other.example"));
    assert_eq!(other.rows().version(), -1.0);
}

#[tokio::test]
async fn an_asset_is_the_bytes_its_name_says_or_nothing() {
    let queue = Arc::new(Mutex::new(Vec::new()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let base = serve(queue.clone(), asked.clone()).await;
    let client = reqwest::Client::new();
    let mut book = PoiBook::default();
    // sha256("abc")
    let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    queue.lock().unwrap().push((200, None, b"abc".to_vec()));
    assert_eq!(book.asset(&client, Some(&base), sha).await.unwrap(), b"abc");
    // held in memory: not asked again
    assert_eq!(book.asset(&client, Some(&base), sha).await.unwrap(), b"abc");
    assert_eq!(asked.lock().unwrap().as_slice(), [(format!("/v1/poi/asset/{sha}"), None)]);
    let other = "a".repeat(64);
    queue.lock().unwrap().push((200, None, b"not these".to_vec()));
    assert!(book.asset(&client, Some(&base), &other).await.is_err());
    queue.lock().unwrap().push((404, None, Vec::new()));
    assert!(book.asset(&client, Some(&base), &other).await.is_err());
    assert!(book.asset(&client, Some(&base), "../etc").await.is_err());
    assert!(book.asset(&client, None, &other).await.is_err());
    assert_eq!(asked.lock().unwrap().len(), 3);
}
