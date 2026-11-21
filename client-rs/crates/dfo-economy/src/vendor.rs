//! House vendors (hired traders) as the client shows them: the vendor law both ends read (`src/net/vendorLaw.js`),
//! the trader's waypoint (`src/systems/vendorWaypoint.js`), which houses a town map inks as a trader's
//! (`src/systems/vendorHouses.js`, as a state machine without I/O), and the Notice Board's and the Vendor page's words
//! (`src/ui/vendor/vendorTab.js`, `src/ui/vendor/vendorPage.js`).

use std::collections::{BTreeMap, HashSet};

use serde_json::Value;

use crate::js::{ceil, floor, max as js_max, num_text, round, safe_int};
use crate::market::{gold_text, is_js_space};

/// The station a placed piece is made to be a vendor.
pub const VENDOR_STATION: &str = "vendor";
/// A vendor's listing stands this long: thirty days.
pub const VENDOR_LISTING_S: f64 = 30.0 * 86_400.0;
/// The most stock rows a home's answer carries.
pub const VENDOR_STOCK_SHOWN: f64 = 60.0;
/// The pieces an account's traders stand at once.
pub const VENDOR_STOCK_MAX: f64 = VENDOR_STOCK_SHOWN;
/// A region's directory's rows.
pub const VENDOR_BOARD_SHOWN: f64 = 300.0;
/// A search's longest, in UTF-16 units.
pub const VENDOR_QUERY_MAX: usize = 60;
/// What a trader says where it cannot trade.
pub const VENDOR_COLD_LINE: &str = "The trader only deals with travelers online.";

/// A vendor named on the wire: the home's town map id and the decor piece's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorRef {
    pub map: u32,
    pub id: String,
}

/// `src/net/decorLaw.js` DECOR_ID_RE: 1-24 of `[A-Za-z0-9_-]`.
fn decor_id_ok(s: &str) -> bool {
    (1..=24).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `vendorOf`: a vendor named on the wire, or `None`.
pub fn vendor_of(raw: &Value) -> Option<VendorRef> {
    let o = raw.as_object()?;
    let map = o.get("map")?.as_f64().filter(|m| safe_int(*m) && *m > 0.0 && *m <= 4_294_967_295.0)?;
    let id = o.get("id")?.as_str().filter(|id| decor_id_ok(id))?;
    Some(VendorRef { map: map as u32, id: id.to_string() })
}

/// `sameVendor`.
pub fn same_vendor(a: Option<&VendorRef>, b: Option<&VendorRef>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a == b)
}

/// `vendorQuery`: a search folded, lower case, spaces squeezed, trimmed, bounded.
pub fn vendor_query(q: Option<&str>) -> String {
    let Some(q) = q else { return String::new() };
    let mut out = String::new();
    let mut space = false;
    for c in q.to_lowercase().chars() {
        if is_js_space(c) {
            space = true;
        } else {
            if space {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    crate::js::js_slice(crate::market::js_trim(&out), VENDOR_QUERY_MAX)
}

/// `vendorSearch`: the rows whose item's name, owner or town hold every word of `q`. `name_of` names a row's item,
/// `town_of` a town map id; `owner` and `map` are read off the row. An empty search keeps every row.
pub fn vendor_search<'r>(
    rows: &'r [Value],
    q: Option<&str>,
    name_of: &dyn Fn(Option<&Value>) -> String,
    town_of: &dyn Fn(f64) -> String,
) -> Vec<&'r Value> {
    let query = vendor_query(q);
    let words: Vec<&str> = query.split(' ').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return rows.iter().collect();
    }
    rows.iter()
        .filter(|r| {
            let owner = match r.get("owner") {
                None | Some(Value::Null) => String::new(),
                Some(v) => dfo_items::js::template_string(Some(v)),
            };
            let town = r.get("map").and_then(Value::as_f64).filter(|m| safe_int(*m)).map(town_of).unwrap_or_default();
            let hay = format!("{} {} {}", name_of(r.get("item")), owner, town).to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .collect()
}

/// `VENDOR_REFUSAL_WORDS`: the words a refusal of the vendor routes says.
pub fn vendor_refusal_words(word: &str) -> Option<String> {
    Some(match word {
        "vendor-only" => "That item is sold by a trader in a house. Buy it there.".into(),
        "vendor-not-here" => "That item is not this trader's.".into(),
        "vendor-gone" => "That trader is no longer standing.".into(),
        "vendor-not-yours" => "Only the house's owner stocks its trader.".into(),
        "vendor-stocked" => "The trader still has goods for sale. Take them back first.".into(),
        "home-vendor-stocked" => "A trader in this house still has goods for sale. Take them back first.".into(),
        "bad-vendor" => "That is not a trader.".into(),
        "vendor-full" => format!(
            "Your traders already hold {} items. Take one back, or wait for one to sell.",
            num_text(VENDOR_STOCK_MAX)
        ),
        _ => return None,
    })
}

/// The trader's waypoint: its house (town map id and building key), whose it is and the town's name.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    /// As set (a map id past 2^32 is kept whole, and then matches no house).
    pub map: f64,
    pub building_key: f64,
    pub owner: String,
    pub town: String,
}

/// `src/systems/vendorWaypoint.js`'s state: one waypoint at a time, and a version that moves whenever it does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VendorWaypoint {
    pub wp: Option<Waypoint>,
    pub version: u64,
}

impl VendorWaypoint {
    /// `setVendorWaypoint`: false for a row that names no house.
    pub fn set(&mut self, map: f64, building_key: f64, owner: &str, town: &str) -> bool {
        if !safe_int(map) || map <= 0.0 || !safe_int(building_key) || building_key <= 0.0 {
            return false;
        }
        self.wp = Some(Waypoint { map, building_key, owner: owner.into(), town: town.into() });
        self.version += 1;
        true
    }

    /// `clearVendorWaypoint`.
    pub fn clear(&mut self) {
        if self.wp.take().is_some() {
            self.version += 1;
        }
    }

    /// `vendorWaypointKey`: `map:key` of the waypoint's house.
    pub fn key(&self) -> Option<String> {
        self.wp.as_ref().map(|w| format!("{}:{}", num_text(w.map), num_text(w.building_key)))
    }

    /// `isVendorWaypoint`: whether the house is the waypoint's (`map` read as `Number(map) >>> 0`).
    pub fn is_waypoint(&self, map: f64, building_key: f64) -> bool {
        self.wp
            .as_ref()
            .is_some_and(|w| w.map == f64::from(dfo_items::js::to_uint32(map)) && w.building_key == building_key)
    }

    /// `vendorWaypointLabel`: "Trader waypoint - Eve's home".
    pub fn label(&self, owner: &str) -> String {
        let who = if !owner.is_empty() {
            owner
        } else {
            self.wp.as_ref().map(|w| w.owner.as_str()).filter(|o| !o.is_empty()).unwrap_or("a trader")
        };
        format!("Trader waypoint - {who}")
    }
}

/// A region's traders are read again after this long (seconds).
pub const VENDOR_HOUSES_READ_S: f64 = 120.0;
/// A failed read is asked again after this long.
pub const VENDOR_HOUSES_RETRY_S: f64 = 15.0;
/// A read never answered is let go after this long.
pub const VENDOR_HOUSES_HUNG_S: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
struct RegionRead {
    at: f64,
    busy: bool,
    failed: bool,
    keys: HashSet<String>,
    token: u64,
}

/// A read `VendorHouses::ensure` asks the host to send: the region's directory (the Notice Board's vendor read).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HouseAsk {
    pub region: i64,
    token: u64,
}

/// How a read came back.
#[derive(Clone, Debug, PartialEq)]
pub enum HouseReply<'a> {
    /// The reader answered: `{ ok, data: { rows: [{ map, buildingKey }] } }`.
    Answer(&'a Value),
    /// The reader answered none: the market is shut.
    Shut,
    /// The read threw or was refused.
    Failed,
}

/// `src/systems/vendorHouses.js`: which houses in a region hold a player's trader with goods up, as last read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VendorHouses {
    regions: BTreeMap<i64, RegionRead>,
    loads: Option<f64>,
    tokens: u64,
    pub version: u64,
}

fn house_key(map: f64, building_key: f64) -> String {
    format!("{}:{}", dfo_items::js::to_uint32(map), num_text(building_key))
}

impl VendorHouses {
    /// `ensureVendorHouses`: a read of `region` to send, unless one was read lately or is out. `loads` is the save's
    /// load count: a new load forgets every read. `reader` is whether a reader is registered.
    pub fn ensure(&mut self, region: f64, now_s: f64, loads: f64, reader: bool) -> Option<HouseAsk> {
        if self.loads != Some(loads) {
            if self.loads.is_some() && !self.regions.is_empty() {
                self.regions.clear();
                self.version += 1;
            }
            self.loads = Some(loads);
        }
        if !reader || !crate::js::is_int(region) || region < 0.0 {
            return None;
        }
        let region = region as i64;
        if let Some(had) = self.regions.get(&region) {
            let wait = if had.busy {
                VENDOR_HOUSES_HUNG_S
            } else if had.failed {
                VENDOR_HOUSES_RETRY_S
            } else {
                VENDOR_HOUSES_READ_S
            };
            if now_s - had.at < wait {
                return None;
            }
        }
        self.tokens += 1;
        let keys = self.regions.get(&region).map(|r| r.keys.clone()).unwrap_or_default();
        self.regions.insert(region, RegionRead { at: now_s, busy: true, failed: false, keys, token: self.tokens });
        Some(HouseAsk { region, token: self.tokens })
    }

    /// A read's answer. A read a newer one took over changes nothing but its own busy mark.
    pub fn answer(&mut self, ask: HouseAsk, reply: HouseReply<'_>) {
        let Some(entry) = self.regions.get_mut(&ask.region).filter(|e| e.token == ask.token) else { return };
        entry.busy = false;
        match reply {
            HouseReply::Failed => entry.failed = true,
            HouseReply::Shut => {
                entry.failed = true;
                if !entry.keys.is_empty() {
                    entry.keys.clear();
                    self.version += 1;
                }
            }
            HouseReply::Answer(r) if r.get("ok").is_none_or(|ok| !dfo_items::js::truthy(Some(ok))) => {
                entry.failed = true
            }
            HouseReply::Answer(r) => {
                let mut keys = HashSet::new();
                let rows = r.get("data").and_then(|d| d.get("rows")).and_then(Value::as_array);
                for row in rows.into_iter().flatten() {
                    let map = crate::js::number_of(row.get("map"));
                    let key = crate::js::number_of(row.get("buildingKey"));
                    if safe_int(map) && key > 0.0 {
                        keys.insert(house_key(map, key));
                    }
                }
                if keys != entry.keys {
                    self.version += 1;
                }
                entry.keys = keys;
            }
        }
    }

    /// `isVendorHouse`: whether the house holds a trader with goods up, as last read; nothing while the market is shut.
    pub fn is_vendor_house(&self, map: f64, building_key: f64, open: bool) -> bool {
        if !open {
            return false;
        }
        let k = house_key(map, building_key);
        self.regions.values().any(|r| r.keys.contains(&k))
    }
}

/// `src/ui/vendor/vendorTab.js` standsText: "3 days left", "5 hours left".
pub fn stands_text(expires_at: f64, now_s: f64) -> String {
    let left = js_max(0.0, expires_at - now_s);
    let days = floor(left / 86_400.0);
    if days >= 1.0 {
        return format!("{} day{} left", num_text(days), if days == 1.0 { "" } else { "s" });
    }
    let hours = js_max(1.0, ceil(left / 3600.0));
    format!("{} hour{} left", num_text(hours), if hours == 1.0 { "" } else { "s" })
}

/// `src/ui/vendor/vendorPage.js` leftText: "3d left", "5h left".
pub fn page_left_text(expires_at: f64, now_s: f64) -> String {
    let left = js_max(0.0, expires_at - now_s);
    if left >= 86_400.0 {
        format!("{}d left", num_text(floor(left / 86_400.0)))
    } else {
        format!("{}h left", num_text(js_max(1.0, ceil(left / 3600.0))))
    }
}

/// `src/ui/vendor/vendorPage.js` agoText: "5m ago", "3h ago", "2d ago".
pub fn page_ago_text(at: f64, now_s: f64) -> String {
    let s = js_max(0.0, now_s - at);
    if s < 3600.0 {
        format!("{}m ago", num_text(js_max(1.0, round(s / 60.0))))
    } else if s < 86_400.0 {
        format!("{}h ago", num_text(round(s / 3600.0)))
    } else {
        format!("{}d ago", num_text(round(s / 86_400.0)))
    }
}

/// `VENDOR_TEXT`: the words the stall and the board say.
pub fn vendor_text(key: &str) -> Option<String> {
    Some(match key {
        "boardEmpty" => "No trader in this region has anything for sale.".into(),
        "searchEmpty" => "No trader's goods match that search.".into(),
        "stallEmpty" => "The trader has nothing for sale.".into(),
        "ownEmpty" => "Your trader has nothing for sale yet. Put up a piece from your pack below.".into(),
        "reading" => "Reading the traders...".into(),
        "cold" => "The traders did not load.".into(),
        "boardTip" => {
            "Buy at the trader's stall in the owner's house. Pick a row to see its stats and set a waypoint.".into()
        }
        "noGold" => "Only a character whose gold is kept online can trade here.".into(),
        "packEmpty" => "Nothing in your pack can be put up for sale.".into(),
        "stockTip" => format!(
            "Each piece stays up {} days, then comes back to you. Collect your takings on the Vendor page (pause menu, Professions).",
            num_text(round(VENDOR_LISTING_S / 86_400.0))
        ),
        _ => return None,
    })
}

/// `VENDOR_PAGE_TEXT`: the Vendor page's words (`takings` is [`vendor_page_takings`]).
pub fn vendor_page_text(key: &str) -> Option<String> {
    Some(match key {
        "noTraders" => "You have no trader. Place one in a home you own (Decorate, Catalog, Vendors), then make it the \"Hired trader\" station.".into(),
        "noStock" => "Nothing is up for sale. Click your trader in its home to put up a piece from your pack.".into(),
        "noSales" => "Your traders have sold nothing yet.".into(),
        "noneFound" => "No trader in that region has anything for sale.".into(),
        "noMatch" => "No trader's goods match that search.".into(),
        "cold" => "The counting-house is not answering. Your traders can't be checked right now.".into(),
        "reading" => "Asking after your traders...".into(),
        "look" => "Click a piece to see its stats.".into(),
        "stays" => format!(
            "A piece stays with a trader for {} days, then comes back to you.",
            num_text(round(VENDOR_LISTING_S / 86_400.0))
        ),
        _ => return None,
    })
}

/// `VENDOR_PAGE_TEXT.takings`: the gold the traders' sales hold.
pub fn vendor_page_takings(g: f64) -> String {
    if g > 0.0 {
        format!("Takings waiting: {}", gold_text(g))
    } else {
        "No takings waiting.".into()
    }
}
