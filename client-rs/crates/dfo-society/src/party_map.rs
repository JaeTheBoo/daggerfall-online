//! Shared Cartography's sender (`src/systems/party/partyMap.js`): the automap rows the player revealed in a dungeon,
//! batched into `{t:'amap', k, r}` frames for the hub to fan to the party. The receiver's merge is a set, so a row
//! sent twice costs bytes and nothing else.

use std::collections::HashSet;

/// The spell effect's type and subtype, and its key.
pub const SHARED_CARTOGRAPHY_TYPE: i64 = 46;
pub const SHARED_CARTOGRAPHY_SUBTYPE: i64 = 255;
pub const SHARED_CARTOGRAPHY_KEY: &str = "46,255";
/// The buff's kind name, and the ready-made spell's fixed index.
pub const SHARED_CARTOGRAPHY_KIND: &str = "sharedCartography";
pub const SHARED_CARTOGRAPHY_SPELL_INDEX: i64 = -46001;
/// The most rows a frame carries, and the client's floor between two sends, ms (src/net/wire.js).
pub const AMAP_KEYS_MAX: usize = 128;
pub const AMAP_SEND_MS: f64 = 6000.0;
/// How often the sender forgets what it sent and walks its map again, ms.
pub const AMAP_RESYNC_MS: f64 = 60_000.0;

/// `validAmapRow(v)`: a row key, `[act:]<digits 1-5>:<digits 1-10>`, at most 24 long.
pub fn valid_amap_row(v: &str) -> bool {
    let body = v.strip_prefix("act:").unwrap_or(v);
    let digits = |s: &str, max: usize| (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    v.len() <= 24 && body.split_once(':').is_some_and(|(a, b)| digits(a, 5) && digits(b, 10))
}

/// What the sender reads each frame.
pub struct SendInput<'a> {
    /// The buff is live on the player.
    pub active: bool,
    pub in_dungeon: bool,
    /// The player is in a party.
    pub partied: bool,
    /// The dungeon's automap key, and the rows visited this run (the record's set, in its order: no repeats).
    pub key: Option<&'a str>,
    pub visited: Option<&'a [String]>,
    pub now_ms: f64,
}

/// A frame's body to send: the dungeon's key and the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmapFrame {
    pub k: String,
    pub r: Vec<String>,
}

/// `createPartyMapSender`: `next` answers the frame to send now or `None`; `commit` is called only once the link sent
/// it, so a refused send loses nothing.
#[derive(Clone, Debug)]
pub struct PartyMapSender {
    send_ms: f64,
    max: usize,
    resync_ms: f64,
    key: Option<String>,
    sent: HashSet<String>,
    last_at: f64,
    sync_at: f64,
}

impl Default for PartyMapSender {
    fn default() -> Self {
        Self::new(AMAP_SEND_MS, AMAP_KEYS_MAX, AMAP_RESYNC_MS)
    }
}

impl PartyMapSender {
    pub fn new(send_ms: f64, max: usize, resync_ms: f64) -> Self {
        PartyMapSender {
            send_ms,
            max,
            resync_ms,
            key: None,
            sent: HashSet::new(),
            last_at: f64::NEG_INFINITY,
            sync_at: f64::NEG_INFINITY,
        }
    }

    /// The frame to send now, if any.
    pub fn next(&mut self, i: &SendInput) -> Option<AmapFrame> {
        let (Some(k), Some(rows), true) = (i.key.filter(|k| !k.is_empty()), i.visited, i.in_dungeon) else {
            // Left: the next dungeon starts whole.
            self.key = None;
            self.sent.clear();
            return None;
        };
        if self.key.as_deref() != Some(k) {
            self.key = Some(k.to_string());
            self.sent.clear();
            self.sync_at = i.now_ms;
        }
        if !i.active || !i.partied {
            return None;
        }
        if i.now_ms - self.sync_at >= self.resync_ms {
            self.sent.clear();
            self.sync_at = i.now_ms;
        }
        if i.now_ms - self.last_at < self.send_ms {
            return None;
        }
        let mut r = Vec::new();
        for row in rows {
            if self.sent.contains(row) || !valid_amap_row(row) {
                continue;
            }
            r.push(row.clone());
            if r.len() >= self.max {
                break;
            }
        }
        (!r.is_empty()).then(|| AmapFrame { k: k.to_string(), r })
    }

    /// The link really sent `frame` at `now_ms`.
    pub fn commit(&mut self, frame: &AmapFrame, now_ms: f64) {
        if self.key.as_deref() != Some(frame.k.as_str()) {
            return;
        }
        self.last_at = now_ms;
        self.sent.extend(frame.r.iter().cloned());
    }

    /// How many rows have gone for the dungeon now held.
    pub fn sent_count(&self) -> usize {
        self.sent.len()
    }
}
