//! The approved POIs on the wire: `src/poi/poiFeed.js` createPoiFeed's I/O around its law (`dfo_actors::poi::feed`).
//! The account service's open feed (`GET /v1/poi/live`, server-account/src/poi.js poiLiveFeed) is asked at start and
//! every `POI_FEED_POLL_MS` after with the tag held (If-None-Match: a 304 reads nothing); a failure backs off. The last
//! feed read is kept in the page's store and read back at the next start, so a game without the network stands the
//! POIs it last saw. An asset (`GET /v1/poi/asset/<sha>`) is taken only when its bytes hash to the name that asked it.
//!
//! The world's POI host (src/scenes/poiHost.js) reads the rows: [`PoiRows`], through `WorldSource::poi_rows`.

use dfo_actors::poi::feed::{AssetMemory, FeedAsk, FeedResponse, PoiFeed};
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub use dfo_actors::poi::feed::{FeedEntry, POI_FEED_CACHE_KEY, POI_FEED_POLL_MS, POI_FEED_RETRY_MS};

/// The standing set as the POI host reads it (`feed.atPixel`, `feed.all`, `feed.generation`): a snapshot of the
/// feed, made again only when the set moves, so a host compares `generation()` to know whether anything is new.
pub type PoiRows = Arc<PoiFeed>;

/// The feed, its schedule and the assets held.
#[derive(Debug)]
pub struct PoiBook {
    feed: PoiFeed,
    started: bool,
    rows: PoiRows,
    assets: AssetMemory,
}

impl Default for PoiBook {
    fn default() -> Self {
        let feed = PoiFeed::new();
        PoiBook { rows: Arc::new(feed.clone()), feed, started: false, assets: AssetMemory::default() }
    }
}

impl PoiBook {
    /// `start`: the kept copy first (when it is `base`'s), then the service at the next ask.
    pub fn start(&mut self, kept: Option<&str>, base: Option<&str>) {
        if let Some(k) = kept {
            self.feed.read_kept(base, k.as_bytes());
        }
        self.feed.start();
        self.started = true;
        self.snap();
    }

    /// Whether `start` has run.
    pub fn started(&self) -> bool {
        self.started
    }

    /// `tick`, once a frame at `now` (ms): the ask to send when its time has come, never two at once.
    pub fn ask(&mut self, now: f64, base: Option<&str>) -> Option<FeedAsk> {
        self.feed.tick(now, base)
    }

    /// The service's answer to the last ask (`Err`: the network failed), at `now`. Answers the copy to keep (the
    /// feed's `{ base, etag, body }`) when a feed was taken.
    pub fn heard(&mut self, now: f64, res: Result<FeedResponse, String>) -> Option<String> {
        let _ = self.feed.answered(now, res);
        self.snap();
        self.feed.to_keep.take()
    }

    /// The rows now.
    pub fn rows(&self) -> PoiRows {
        self.rows.clone()
    }

    fn snap(&mut self) {
        if self.rows.generation() != self.feed.generation() {
            self.rows = Arc::new(self.feed.clone());
        }
    }

    /// `asset`: an asset's bytes by its sha256, from memory, else the service; refused unless they hash to `sha`.
    // shortcut: no kept copy of an asset (the page's store holds text); the network is asked after a restart. Upgrade
    // when the app gives a byte store.
    pub async fn asset(&mut self, client: &reqwest::Client, base: Option<&str>, sha: &str) -> Result<Vec<u8>, String> {
        if let Some(b) = self.assets.get(sha) {
            return Ok(b.to_vec());
        }
        let b = base.filter(|b| !b.is_empty()).ok_or("poi asset: no service")?;
        let url = dfo_actors::poi::feed::poi_asset_url(b, sha).ok_or("poi asset: not a sha256")?;
        let short = &sha[..12];
        let res = client.get(url).send().await.map_err(|e| format!("poi asset {short}: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("poi asset {short}: {}", res.status().as_u16()));
        }
        let bytes = res.bytes().await.map_err(|e| format!("poi asset {short}: {e}"))?.to_vec();
        let hex: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        if hex != sha {
            return Err(format!("poi asset {short}: the bytes are not the ones it names"));
        }
        self.assets.remember(sha, bytes.clone());
        Ok(bytes)
    }
}

/// Send one ask: `GET` with `If-None-Match` when a tag is held; the status, the body's text and the etag back.
pub async fn fetch(client: &reqwest::Client, ask: &FeedAsk) -> Result<FeedResponse, String> {
    let mut b = client.get(&ask.url);
    if let Some(tag) = &ask.if_none_match {
        b = b.header("if-none-match", tag);
    }
    let res = b.send().await.map_err(|e| e.to_string())?;
    let status = res.status().as_u16();
    let etag = res.headers().get("etag").and_then(|v| v.to_str().ok()).map(str::to_string);
    let text = res.text().await.map_err(|e| e.to_string())?;
    Ok(FeedResponse { status, text, etag })
}

/// Once a frame: the first call starts the feed over the copy `store` kept; then an ask whose time has come is sent
/// and its answer taken (at `now()` after it lands), the new feed kept in `store`. `base` the account service's
/// address (`account::service_base`).
pub async fn pump(
    book: &mut PoiBook,
    client: &reqwest::Client,
    base: Option<&str>,
    store: &dyn crate::identity::Storage,
    now: &dyn Fn() -> f64,
) {
    if !book.started {
        book.start(store.get(POI_FEED_CACHE_KEY).as_deref(), base);
    }
    let Some(ask) = book.ask(now(), base) else { return };
    let res = fetch(client, &ask).await;
    if let Some(keep) = book.heard(now(), res) {
        // a copy that will not keep is fetched again next start
        store.set(POI_FEED_CACHE_KEY, &keep);
    }
}
