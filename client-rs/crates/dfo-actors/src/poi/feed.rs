//! `src/poi/poiFeed.js` without its I/O: the approved POIs as the game knows them. The feed's body is held to the
//! law again (a document the law refuses is not stood), indexed by map pixel, overlaid with a builder's drafts,
//! asked on a schedule that backs off on failure, and never taken backwards from a newer answer. The caller does the
//! fetching, the keeping and the asset hashing; every call takes the time.

use super::js::{self, num_str};
use super::law::{poi_doc_problems, poi_pixel_id, poi_pixel_key, sha_ok};
use serde_json::{json, Value};
use std::collections::HashMap;

/// How often a playing game asks whether the approved set moved, in ms.
pub const POI_FEED_POLL_MS: f64 = 60_000.0;
/// After a failed ask, the wait before the next, doubled each time up to `POI_FEED_POLL_MS`.
pub const POI_FEED_RETRY_MS: f64 = 5_000.0;
/// The kept copy's key.
pub const POI_FEED_CACHE_KEY: &str = "poi:feed";
/// Asset bytes held in memory before the oldest asked is let go.
pub const POI_ASSET_MEMORY_BYTES: usize = 64 * 1024 * 1024;

/// An asset's kept copy's key.
pub fn poi_asset_cache_key(sha: &str) -> String {
    format!("poi:a:{sha}")
}

/// The asset's address, or `None` for a name that is not a sha256.
pub fn poi_asset_url(base: &str, sha: &str) -> Option<String> {
    sha_ok(sha).then(|| format!("{base}/v1/poi/asset/{sha}"))
}

/// One standing POI.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedEntry {
    pub id: String,
    pub rev: f64,
    pub doc: Value,
    /// A builder's draft, on that builder's screen alone.
    pub draft: bool,
}

/// A builder's open draft: its revision (absent: 0) and document.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub rev: Option<f64>,
    pub doc: Value,
}

/// What `tick` asks the caller to fetch: `GET <url>` with `If-None-Match` when a tag is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedAsk {
    pub url: String,
    pub if_none_match: Option<String>,
}

/// The service's answer to a `FeedAsk`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedResponse {
    pub status: u16,
    pub text: String,
    pub etag: Option<String>,
}

/// The feed's state.
#[derive(Clone, Debug, Default)]
pub struct PoiFeed {
    live: Vec<FeedEntry>,
    /// By POI id: a draft, or `None` for a draft retirement.
    overlay: Vec<(String, Option<FeedEntry>)>,
    version: f64,
    etag: Option<String>,
    held_base: Option<String>,
    floor: f64,
    next_ask: f64,
    wait: f64,
    asking: bool,
    again: bool,
    generation: u64,
    by_pixel: Vec<(f64, Vec<FeedEntry>)>,
    index: HashMap<u64, usize>,
    /// What the last successful ask asks to keep: `{ base, etag, body }` as JSON text.
    pub to_keep: Option<String>,
}

fn is_int(v: Option<&Value>) -> Option<f64> {
    js::number(v).filter(|x| x.fract() == 0.0)
}

impl PoiFeed {
    pub fn new() -> PoiFeed {
        PoiFeed { version: -1.0, floor: -1.0, wait: POI_FEED_RETRY_MS, ..PoiFeed::default() }
    }

    /// The feed's version (-1 before one is taken).
    pub fn version(&self) -> f64 {
        self.version
    }

    /// A counter that moves whenever the standing set does.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The live set alone, by id.
    pub fn live_of(&self, id: &str) -> Option<&FeedEntry> {
        self.live.iter().find(|e| e.id == id)
    }

    /// The POIs standing on a map pixel (any pixel of the world), live with the drafts over them.
    pub fn at_pixel(&self, px: f64, py: f64) -> &[FeedEntry] {
        self.index.get(&map_key(poi_pixel_key(px, py))).map_or(&[], |&i| &self.by_pixel[i].1)
    }

    /// Every standing POI, pixel by pixel.
    pub fn all(&self) -> Vec<&FeedEntry> {
        self.by_pixel.iter().flat_map(|(_, es)| es).collect()
    }

    fn reindex(&mut self) {
        let mut all: Vec<FeedEntry> = self.live.clone();
        for (id, e) in &self.overlay {
            let at = all.iter().position(|x| &x.id == id);
            match (e, at) {
                (None, Some(i)) => {
                    all.remove(i);
                }
                (None, None) => {}
                (Some(e), Some(i)) => all[i] = e.clone(),
                (Some(e), None) => all.push(e.clone()),
            }
        }
        self.by_pixel.clear();
        self.index.clear();
        for e in all {
            let k = poi_pixel_id(&e.doc);
            let i = *self.index.entry(map_key(k)).or_insert_with(|| {
                self.by_pixel.push((k, Vec::new()));
                self.by_pixel.len() - 1
            });
            self.by_pixel[i].1.push(e);
        }
        self.generation += 1;
    }

    /// `take`: every document of a feed's body the law takes, by id. Whether the body was a feed.
    pub fn take(&mut self, body: &Value, tag: Option<&str>) -> bool {
        let b = Some(body);
        let (Some(v), Some(Value::Array(pois))) = (is_int(js::get(b, "v")), js::get(b, "pois")) else {
            return false;
        };
        let mut next: Vec<FeedEntry> = Vec::new();
        for p in pois {
            let p = Some(p);
            let (Some(id), Some(rev)) = (js::string(js::get(p, "id")), is_int(js::get(p, "rev"))) else { continue };
            let doc = js::get(p, "doc").cloned().unwrap_or(Value::Null);
            if !poi_doc_problems(&doc, false).is_empty() || js::string(doc.get("id")) != Some(id) {
                continue;
            }
            let e = FeedEntry { id: id.to_string(), rev, doc, draft: false };
            match next.iter_mut().find(|x| x.id == id) {
                Some(slot) => *slot = e,
                None => next.push(e),
            }
        }
        self.live = next;
        self.version = v;
        self.etag = Some(tag.map_or_else(|| format!("\"poi-{}\"", num_str(v)), str::to_string));
        self.reindex();
        true
    }

    /// `readKept`: the kept copy read back at a start, when it is this service's and nothing newer is held.
    pub fn read_kept(&mut self, base: Option<&str>, kept: &[u8]) -> bool {
        if self.version >= 0.0 {
            return false;
        }
        let Ok(k) = serde_json::from_slice::<Value>(kept) else { return false };
        let Some(b) = base.filter(|b| !b.is_empty()) else { return false };
        if js::string(k.get("base")) != Some(b) {
            return false;
        }
        self.held_base = Some(b.to_string());
        let tag = js::string(k.get("etag")).map(str::to_string);
        self.take(k.get("body").unwrap_or(&Value::Null), tag.as_deref())
    }

    /// `start`: asks at the next tick.
    pub fn start(&mut self) {
        self.next_ask = 0.0;
    }

    /// `tick`, once a frame: the ask to make when its time has come, never two at once. With no service, the ask
    /// is answered at once as nothing new.
    pub fn tick(&mut self, t: f64, base: Option<&str>) -> Option<FeedAsk> {
        if self.asking || t < self.next_ask {
            return None;
        }
        self.again = false;
        let Some(b) = base.filter(|b| !b.is_empty()) else {
            self.settle(t, true);
            return None;
        };
        if self.held_base.as_deref() != Some(b) {
            self.held_base = Some(b.to_string());
            self.etag = None;
            self.version = -1.0;
            self.floor = -1.0;
        }
        self.asking = true;
        Some(FeedAsk { url: format!("{b}/v1/poi/live"), if_none_match: self.etag.clone() })
    }

    /// `refresh`: ask now; with an ask out, ask again the moment it answers.
    pub fn refresh(&mut self, t: f64, base: Option<&str>) -> Option<FeedAsk> {
        if !self.asking {
            self.next_ask = 0.0;
            return self.tick(t, base);
        }
        self.again = true;
        None
    }

    fn settle(&mut self, now: f64, ok: bool) {
        if ok {
            self.wait = POI_FEED_RETRY_MS;
            self.next_ask = if self.again { 0.0 } else { now + POI_FEED_POLL_MS };
        } else {
            self.next_ask = if self.again { 0.0 } else { now + self.wait };
            self.wait = (self.wait * 2.0).min(POI_FEED_POLL_MS);
        }
        self.asking = false;
    }

    /// The service's answer to the ask `tick` made (`Err`: the network failed), at `now`. Whether the set moved;
    /// a refused answer backs the schedule off.
    pub fn answered(&mut self, now: f64, res: Result<FeedResponse, String>) -> Result<bool, String> {
        let r = self.take_answer(res);
        self.settle(now, r.is_ok());
        r
    }

    fn take_answer(&mut self, res: Result<FeedResponse, String>) -> Result<bool, String> {
        let res = res?;
        if res.status == 304 {
            return Ok(false);
        }
        if !(200..300).contains(&res.status) {
            return Err(format!("poi feed {}", res.status));
        }
        let body: Value = serde_json::from_str(&res.text).map_err(|e| e.to_string())?;
        // older than an answer already taken: a stale isolate's, and what is held stands
        if let Some(v) = is_int(body.get("v")) {
            if v < self.floor {
                return Ok(false);
            }
        }
        let changed = !js::strict_eq(body.get("v"), Some(&js::num(self.version)));
        if !self.take(&body, res.etag.as_deref()) {
            return Err("poi feed: not a feed".into());
        }
        self.floor = self.version;
        let base = self.held_base.clone().unwrap_or_default();
        self.to_keep = Some(json!({ "base": base, "etag": res.etag, "body": body }).to_string());
        Ok(changed)
    }

    /// `setOverlay`: a builder's drafts over the live set, by id (`None`: hidden).
    pub fn set_overlay(&mut self, drafts: Vec<(String, Option<Draft>)>) {
        self.overlay = Vec::new();
        for (id, d) in drafts {
            let e = d.map(|d| FeedEntry { id: id.clone(), rev: d.rev.unwrap_or(0.0), doc: d.doc, draft: true });
            match self.overlay.iter_mut().find(|(x, _)| *x == id) {
                Some(slot) => slot.1 = e,
                None => self.overlay.push((id, e)),
            }
        }
        self.reindex();
    }
}

/// The assets held in memory: the oldest asked let go past `POI_ASSET_MEMORY_BYTES` (an asset over the budget lets
/// itself go too, as the JS's does).
#[derive(Clone, Debug, Default)]
pub struct AssetMemory {
    held: Vec<(String, Vec<u8>)>,
    bytes: usize,
}

impl AssetMemory {
    pub fn get(&self, sha: &str) -> Option<&[u8]> {
        self.held.iter().find(|(s, _)| s == sha).map(|(_, b)| b.as_slice())
    }

    /// Bytes held now.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// `remember`: keep checked bytes under their sha256.
    pub fn remember(&mut self, sha: &str, bytes: Vec<u8>) {
        if self.get(sha).is_some() {
            return;
        }
        self.bytes += bytes.len();
        self.held.push((sha.to_string(), bytes));
        while self.bytes > POI_ASSET_MEMORY_BYTES && !self.held.is_empty() {
            let (_, b) = self.held.remove(0);
            self.bytes -= b.len();
        }
    }
}

/// A JS `Map` key for a number: -0 and 0 are one key (SameValueZero).
fn map_key(k: f64) -> u64 {
    (k + 0.0).to_bits()
}
