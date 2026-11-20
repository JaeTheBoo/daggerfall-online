//! The Staff Panel's region map, the game's half (src/net/staffMap.js): one hidden link to a region's channel, and the
//! travellers' marks it keeps, handed to the panel. Hidden or nothing: a token that is not hidden is never sent
//! (the link stays out and the panel is told `hide`). The link itself is the host's; this is its book.

use dfo_assets::maps::REGION_NAMES;
use serde::Serialize;
use serde_json::Value;

use super::places::region_of;

/// `STAFF_MAP_SEND_MS`: the least time between two answers while marks move.
pub const STAFF_MAP_SEND_MS: f64 = 1000.0;
/// src/net/wire.js `TRAV_STALE_MS`: a mark older than this is gone.
pub const TRAV_STALE_MS: f64 = 300_000.0;
/// src/net/wire.js `TRAV_WELCOME_MAX`: the most marks a welcome carries.
pub const TRAV_WELCOME_MAX: usize = 256;
/// src/net/wire.js `TRAV_MODES`: the ways a traveller goes, by the mark's `m`.
pub const TRAV_MODES: [&str; 4] = ["foot", "horse", "cart", "ship"];
/// The keepalive gap: an unchanged map is said again this often.
const RESEND_MS: f64 = 10_000.0;

/// src/net/wire.js `chatRegionRoom(r)`: a region's channel.
pub fn chat_region_room(region: i32) -> String {
    format!("chat:region.{region}")
}

/// One traveller on the panel's map.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapMark {
    pub id: String,
    pub sub: Option<String>,
    /// The relay's name for the traveller, as the mark carries it (absent stays absent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Value>,
    pub px: f64,
    pub py: f64,
    pub way: &'static str,
    pub road: bool,
    pub age_s: f64,
}

/// `{ dfoStaff: 'map', region, name, state, list }`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MapAnswer {
    pub region: Option<i32>,
    pub name: Option<&'static str>,
    pub state: String,
    pub list: Vec<MapMark>,
}

/// What the map asks of its host.
#[derive(Clone, Debug, PartialEq)]
pub enum MapOut {
    /// Leave the region link.
    Close,
    /// Open a hidden link to this room (`chatRegionRoom`), minting hidden tokens only.
    Open(String),
}

/// `createStaffMap`'s book: the region watched and its marks, each with when it was taken.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffMap {
    region: Option<i32>,
    link: bool,
    shown: bool,
    book: Vec<(String, Value, f64)>,
    dirty: bool,
    sent_at: f64,
}

impl Default for StaffMap {
    fn default() -> Self {
        Self { region: None, link: false, shown: false, book: vec![], dirty: false, sent_at: f64::NEG_INFINITY }
    }
}

impl StaffMap {
    fn close(&mut self) -> Vec<MapOut> {
        let out = if self.link { vec![MapOut::Close] } else { vec![] };
        self.link = false;
        self.book.clear();
        self.shown = false;
        self.dirty = true;
        out
    }

    /// `open`: a link only when the game has a relay and a minter (`can_open`).
    fn open(&mut self, region: i32, can_open: bool) -> Vec<MapOut> {
        if !can_open {
            return vec![];
        }
        self.link = true;
        vec![MapOut::Open(chat_region_room(region))]
    }

    /// `pick(r)`: the panel's pick - a region index to watch, or anything else to stop. Another region switches.
    pub fn pick(&mut self, r: &Value, can_open: bool) -> Vec<MapOut> {
        let want = r.as_f64().and_then(region_of);
        if want == self.region && (want.is_none() || self.link) {
            self.dirty = true;
            return vec![];
        }
        let mut out = self.close();
        self.region = want;
        if let Some(w) = want {
            out.extend(self.open(w, can_open));
        }
        out
    }

    /// `relink()`: Hide me or Show myself - the link opened again on a fresh token.
    pub fn relink(&mut self, can_open: bool) -> Vec<MapOut> {
        let r = self.region;
        let mut out = self.close();
        if let Some(r) = r {
            out.extend(self.open(r, can_open));
        }
        out
    }

    /// `hiddenOnly`'s word on each mint: `hidden` true for a hidden token, or for no token at all (a refusal).
    pub fn minted(&mut self, hidden: bool) {
        if self.shown == hidden {
            self.shown = !hidden;
            self.dirty = true;
        }
    }

    fn keep(&mut self, f: &Value, age_s: f64, now: f64) {
        let id = f.get("id");
        if f.get("p").is_some_and(crate::js::truthy) {
            let key = id.map(crate::js::js_string).unwrap_or_else(|| "undefined".into());
            let at = now - age_s * 1000.0;
            match self.book.iter_mut().find(|(k, _, _)| *k == key) {
                Some(row) => (row.1, row.2) = (f.clone(), at),
                None => self.book.push((key, f.clone(), at)),
            }
        } else if let Some(id) = id.filter(|i| crate::js::truthy(i)) {
            let key = crate::js::js_string(id);
            self.book.retain(|(k, _, _)| *k != key);
        }
        self.dirty = true;
    }

    /// `onTravellerRoom(list)`: the room's welcome - every mark, each with its age.
    pub fn welcome(&mut self, list: &[Value], now: f64) {
        self.book.clear();
        for f in list.iter().take(TRAV_WELCOME_MAX) {
            let ag = f
                .get("ag")
                .filter(|a| !a.is_null())
                .map_or(0.0, |a| a.as_f64().unwrap_or_else(|| a.as_str().map_or(f64::NAN, crate::js::number)));
            self.keep(f, ag, now);
        }
        self.dirty = true;
    }

    /// `onTraveller(f)`: one mark, or a traveller with none (gone).
    pub fn traveller(&mut self, f: &Value, now: f64) {
        self.keep(f, 0.0, now);
    }

    /// `onTravellerLeft(id)`.
    pub fn left(&mut self, id: &str) {
        self.book.retain(|(k, _, _)| k != id);
        self.dirty = true;
    }

    /// `answer()`: the panel's map now; marks past `TRAV_STALE_MS` are dropped. `link_status` the link's own word.
    pub fn answer(&mut self, now: f64, link_status: Option<&str>) -> MapAnswer {
        self.book.retain(|(_, _, at)| {
            // NaN ages stay, as in the JS `!(age > stale)`.
            (now - at).partial_cmp(&TRAV_STALE_MS) != Some(std::cmp::Ordering::Greater)
        });
        let list = self
            .book
            .iter()
            .map(|(id, f, at)| {
                let p = f.get("p").unwrap_or(&Value::Null);
                let n = |k: &str| p.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
                let way = p.get("m").and_then(Value::as_f64).filter(|m| crate::js::is_integer(*m) && *m >= 0.0);
                MapMark {
                    id: id.clone(),
                    sub: f.get("sub").and_then(Value::as_str).map(str::to_string),
                    name: f.get("name").cloned(),
                    px: n("px") + n("fx") / 256.0,
                    py: n("py") + n("fy") / 256.0,
                    way: way.and_then(|m| TRAV_MODES.get(m as usize)).copied().unwrap_or("foot"),
                    road: p.get("tv").and_then(Value::as_f64) == Some(1.0),
                    age_s: ((now - at) / 1000.0).floor(),
                }
            })
            .collect();
        let state = match self.region {
            None => "off".to_string(),
            Some(_) if self.shown => "hide".into(),
            Some(_) if self.link => link_status.unwrap_or("off").into(),
            Some(_) => "off".into(),
        };
        MapAnswer {
            region: self.region,
            name: self.region.and_then(|r| REGION_NAMES.get(r as usize).copied()),
            state,
            list,
        }
    }

    /// `tick()`: the panel told at most once a `STAFF_MAP_SEND_MS` what changed, and every ten seconds anyway.
    pub fn tick(&mut self, now: f64, link_status: Option<&str>) -> Option<MapAnswer> {
        if self.region.is_none()
            || (!self.dirty && now - self.sent_at < RESEND_MS)
            || now - self.sent_at < STAFF_MAP_SEND_MS
        {
            return None;
        }
        self.dirty = false;
        self.sent_at = now;
        Some(self.answer(now, link_status))
    }

    /// `regions()`: the region names, in the politic map's order.
    pub fn regions() -> &'static [&'static str] {
        &REGION_NAMES
    }
}
