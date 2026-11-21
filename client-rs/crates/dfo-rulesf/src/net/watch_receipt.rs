//! The Watch's tick on the page (`src/net/watchReceipt.js`): `WATCH_RECEIPT_V`, `WATCH_TICK_MS`, `WATCH_MOVED_MS` and
//! `watchDue`, which the seat books read to ask for a receipt. `WATCH_VEIL_BOX` and `watchPixelOk` are dfo-netrest
//! `laws::motherlode`.
//!
//! Left out: the receipt's mint and its signature check (`mintWatchReceipt`, `verifyWatchReceipt`,
//! `watchReceiptValid`, `readWatchReceipt`) are the relay's and the account service's. The page only carries the
//! receipt it is handed.

/// `WATCH_RECEIPT_V`: the receipt's version tag.
pub const WATCH_RECEIPT_V: &str = "k1";
/// `WATCH_TICK_MS`: one receipt each two minutes at most.
pub const WATCH_TICK_MS: f64 = 120_000.0;
/// `WATCH_MOVED_MS`: a watcher who has not moved for five minutes earns none.
pub const WATCH_MOVED_MS: f64 = 300_000.0;

/// `watchDue(w, now)`: moved within `WATCH_MOVED_MS` and the last tick at least `WATCH_TICK_MS` ago.
pub fn watch_due(moved: f64, at: f64, now: f64) -> bool {
    now - moved <= WATCH_MOVED_MS && now - at >= WATCH_TICK_MS
}
