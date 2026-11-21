//! `src/net/updateNotice.js`: when the page says the relay restarted or a new build is out. The page's two remembered sets
//! and the restart clock are one `UpdateNotice`; the fetch of the live page is the host's.
//!
//! Full paths of the JS this module ports (in part): `src/net/updateNotice.js`.

/// `src/net/updateNotice.js` RELAY_RESTART_TEXT.
pub const RELAY_RESTART_TEXT: &str =
    "The server was updated and restarted. Players nearby and chat will come back on their own in a moment.";
/// `src/net/updateNotice.js` BUILD_UPDATE_TEXT.
pub const BUILD_UPDATE_TEXT: &str =
    "A new version of the game is out. Your character will be saved and the game reloaded in one minute.";
/// `src/net/updateNotice.js` RELAY_SEEN_MAX.
pub const RELAY_SEEN_MAX: usize = 32;
/// `src/net/updateNotice.js` RELAY_NOTICE_MIN_MS.
pub const RELAY_NOTICE_MIN_MS: f64 = 30_000.0;
/// `src/net/updateNotice.js` BUILD_POLL_MS.
pub const BUILD_POLL_MS: f64 = 120_000.0;
/// `src/net/updateNotice.js` BUILD_FETCH_TIMEOUT_MS.
pub const BUILD_FETCH_TIMEOUT_MS: f64 = 15_000.0;
/// `src/net/wire.js` RELAY_VERSION_MAX: the longest relay version a welcome may name.
pub const RELAY_VERSION_MAX: usize = 32;

/// The page's memory of what it was told: `src/net/updateNotice.js`'s module state.
#[derive(Clone, Debug)]
pub struct UpdateNotice {
    relay_seen: Vec<String>,
    relay_told_at: f64,
    build_told: Vec<String>,
}

impl Default for UpdateNotice {
    fn default() -> Self {
        Self { relay_seen: Vec::new(), relay_told_at: f64::NEG_INFINITY, build_told: Vec::new() }
    }
}

impl UpdateNotice {
    /// `src/net/updateNotice.js` `relayVersionSeen(v, now)`: 'unknown', 'first', 'same', 'flood' or 'changed' (`v` the welcome's
    /// version where it is a string).
    pub fn relay_version_seen(&mut self, v: Option<&str>, now: f64) -> &'static str {
        let Some(s) = v.map(js_trim).filter(|s| !s.is_empty() && super::util::js_len(s) <= RELAY_VERSION_MAX) else {
            return "unknown";
        };
        if self.relay_seen.iter().any(|x| x == s) {
            return "same";
        }
        if self.relay_seen.is_empty() {
            self.relay_seen.push(s.into());
            return "first";
        }
        if self.relay_seen.len() >= RELAY_SEEN_MAX {
            self.relay_seen.clear();
        }
        self.relay_seen.push(s.into());
        if now - self.relay_told_at < RELAY_NOTICE_MIN_MS {
            return "flood";
        }
        self.relay_told_at = now;
        "changed"
    }

    /// `src/net/updateNotice.js` `buildUpdateSeen(liveTag, mine)`: 'unknown', 'current', 'told' or 'changed'.
    pub fn build_update_seen(&mut self, live_tag: &str, mine: &str) -> &'static str {
        let (live, own) = (js_trim(live_tag), js_trim(mine));
        if live.is_empty() || own.is_empty() {
            return "unknown";
        }
        if live == own {
            return "current";
        }
        if self.build_told.iter().any(|x| x == live) {
            return "told";
        }
        self.build_told.push(live.into());
        "changed"
    }
}

use dfo_js::trim as js_trim;

/// `src/net/updateNotice.js` `buildTagOf(html)`: the commit a built page was stamped with (`<meta name="build-tag">`), or None.
pub fn build_tag_of(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<meta") {
        let start = from + i;
        let end = lower[start..].find('>').map(|e| start + e)?;
        let tag = &html[start..=end];
        let tl = &lower[start..=end];
        if has_attr(tl, "name=\"build-tag\"") {
            // the first meta whose name is the build tag: its content, or None for an empty one
            return content_of(tag, tl).filter(|c| !c.is_empty());
        }
        from = start + 5;
    }
    None
}

/// A `\s` before `needle` inside the tag.
fn has_attr(tl: &str, needle: &str) -> bool {
    tl.match_indices(needle).any(|(i, _)| tl[..i].chars().last().is_some_and(is_js_space))
}

fn content_of(tag: &str, tl: &str) -> Option<String> {
    for (i, _) in tl.match_indices("content=\"") {
        if tl[..i].chars().last().is_some_and(is_js_space) {
            let rest = &tag[i + 9..];
            let close = rest.find('"')?;
            return Some(rest[..close].to_string());
        }
    }
    None
}

use dfo_js::is_space as is_js_space;
