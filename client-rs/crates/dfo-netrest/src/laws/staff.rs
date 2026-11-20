//! The staff's panel words the page reads: `src/net/staffHook.js` `validTags` (the flags a staff panel shows over players),
//! `src/net/staffMap.js` `regionOf`, and `src/net/staffChat.js`'s invite and fixed lines. Their sessions, windows and minters are the
//! host's glue.

use serde_json::Value;

use super::post::id_shape;

/// `src/net/staffHook.js` TAGS_MAX.
pub const TAGS_MAX: usize = 200;
/// `src/net/staffHook.js` TAG_WHY_MAX.
pub const TAG_WHY_MAX: usize = 80;
/// `src/net/staffHook.js` TAG_LEVELS, most first.
pub const TAG_LEVELS: [&str; 3] = ["high", "medium", "low"];
/// `src/net/staffHook.js` NAMEPLATE_DISTS.
pub const NAMEPLATE_DISTS: [f64; 4] = [50.0, 100.0, 200.0, 350.0];
/// `src/net/staffHook.js` NAMEPLATE_DIST.
pub const NAMEPLATE_DIST: f64 = 100.0;
/// `src/net/staffMap.js` STAFF_MAP_SEND_MS.
pub const STAFF_MAP_SEND_MS: f64 = 1000.0;
/// `src/net/staffChat.js` STAFF_POLL_MS.
pub const STAFF_POLL_MS: f64 = 30_000.0;
/// `src/net/staffChat.js` STAFF_TAB.
pub const STAFF_TAB: &str = "staff";
/// `src/net/wire.js` CHAT_REGION_COUNT.
pub const CHAT_REGION_COUNT: f64 = 71.0;

/// A player's flag: `validTags`' rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    /// The highest level, or None.
    pub level: Option<&'static str>,
    /// Its words.
    pub why: String,
    /// On the watch list.
    pub watch: bool,
}

/// The panel's tags: `validTags`' answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Tags {
    /// The nameplates' reach.
    pub dist: f64,
    /// The tags and flag lines on.
    pub esp: bool,
    /// An Admin's monster lines on.
    pub lines: bool,
    /// Each account's flag, in the order first seen.
    pub flags: Vec<(String, Tag)>,
}

fn rank(l: Option<&str>) -> usize {
    l.and_then(|l| TAG_LEVELS.iter().position(|x| *x == l)).unwrap_or(TAG_LEVELS.len())
}

/// `src/net/staffHook.js` `validTags(m)`: the panel's flags read, or None for an answer with no list.
pub fn valid_tags(m: &Value) -> Option<Tags> {
    let list = m["list"].as_array()?;
    let mut flags: Vec<(String, Tag)> = Vec::new();
    for r in list.iter().take(TAGS_MAX) {
        let Some(sub) = r["sub"].as_str().filter(|s| id_shape(s, 4, 40)) else { continue };
        let level = r["level"].as_str().and_then(|l| TAG_LEVELS.iter().find(|x| **x == l).copied());
        let watch = r["watch"] == true;
        if level.is_none() && !watch {
            continue;
        }
        let why = match (level, r["why"].as_str()) {
            (Some(_), Some(w)) if super::util::js_len(w) <= TAG_WHY_MAX => w.to_string(),
            _ => String::new(),
        };
        match flags.iter_mut().find(|(k, _)| k == sub) {
            None => flags.push((sub.into(), Tag { level, why, watch })),
            Some((_, had)) => {
                if rank(level) < rank(had.level) {
                    had.level = level;
                    had.why = why;
                }
                had.watch = had.watch || watch;
            }
        }
    }
    let dist = m["dist"].as_f64().filter(|d| NAMEPLATE_DISTS.contains(d)).unwrap_or(NAMEPLATE_DIST);
    Some(Tags { dist, esp: m["esp"] != false, lines: m["lines"] != false, flags })
}

/// `src/net/staffMap.js` `regionOf(r)`: a region index the politic map has (0..70), or None.
pub fn region_of(r: &Value) -> Option<f64> {
    r.as_f64().filter(|x| crate::js::is_integer(*x) && *x >= 0.0 && *x < CHAT_REGION_COUNT)
}

/// `src/net/staffChat.js` `inviteOf(v)`: the service's invite where it is an https link on one line, at most 200 UTF-16 units.
pub fn invite_of(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| {
        super::util::js_len(s) <= 200
            && s.strip_prefix("https://").is_some_and(|r| !r.is_empty() && !r.chars().any(crate::js::js_space))
    })
}

/// `src/net/staffChat.js` frozenTitleText.
pub const FROZEN_TITLE: &str = "Frozen by staff";
/// `src/net/staffChat.js` frozenBodyText.
pub const FROZEN_BODY: &str = "You can only look around. Talk to staff in the Staff tab of the chat.";
/// `src/net/staffChat.js` frozenLiftedText.
pub const FROZEN_LIFTED: &str = "Staff lifted your freeze. You can move again.";
/// `src/net/staffChat.js` frozenChatText.
pub const FROZEN_CHAT: &str = "While you are frozen you can only talk to staff, in the Staff tab.";
/// `src/net/staffChat.js` staffNameText.
pub const STAFF_NAME: &str = "Staff";

/// `src/net/staffChat.js` `frozenReasonText(reason)`.
pub fn frozen_reason_text(reason: Option<&str>) -> String {
    format!("Reason: {}", reason.unwrap_or(""))
}

/// `src/net/staffChat.js` `staffInviteText(url)`.
pub fn staff_invite_text(url: &str) -> String {
    format!("Our Discord: {url}")
}
