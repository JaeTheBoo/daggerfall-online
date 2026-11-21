//! The online client's town book (pkg-winrows-wsbook2): the Bay's places registry read off MAPS.BSA (the offline
//! client's own place table, src/systems/map/mapDirectory.js buildMapDict / locationSummaryAt), the town economy's
//! reading over it (dfo_rulesm::town_econ through [`TownEconHost`]), and the rows the window hosts read off the save
//! and the account's answers. Nothing here decides an outcome: every row only opens what the server answers.

use crate::hosts::windows::feed::{Answer, DriveWord};
use crate::hosts::windows::town_econ::TownEconHost;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_rulesm::town_econ::TownRow;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One of the Bay's towns (location types 0..=7) as MAPS lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Town {
    /// mapDirectory.js `id`: the map table's id under 0x000fffff.
    pub map_id: u32,
    pub name: String,
    pub px: i32,
    pub py: i32,
    pub region: usize,
    pub location: usize,
    pub kind: u32,
}

/// The registry: the Bay's towns by map id and by pixel, and the MAPS bytes a location is read again from.
#[derive(Default)]
pub struct Registry {
    pub towns: Vec<Town>,
    by_id: HashMap<u32, usize>,
    by_px: HashMap<(i32, i32), usize>,
    maps: Option<[Vec<u8>; 3]>,
    ports: Mutex<HashMap<u32, bool>>,
}

impl Registry {
    /// The registry off MAPS.BSA, read once a data folder.
    pub fn read(arena2: &Path) -> Option<Arc<Registry>> {
        static ONE: Mutex<Option<(PathBuf, Option<Arc<Registry>>)>> = Mutex::new(None);
        let mut one = ONE.lock().ok()?;
        if let Some((p, r)) = one.as_ref() {
            if p == arena2 {
                return r.clone();
            }
        }
        let r = Self::build(arena2).map(Arc::new);
        *one = Some((arena2.to_path_buf(), r.clone()));
        r
    }

    fn build(arena2: &Path) -> Option<Registry> {
        let bytes = crate::places::maps_bytes(arena2).ok()?;
        let mut towns = Vec::new();
        {
            let maps = MapsFile::new(&bytes[0], &bytes[1], &bytes[2]).ok()?;
            for r in 0..maps.region_count() {
                let Ok(reg) = maps.region(r) else { continue };
                for (l, e) in reg.map_table.iter().enumerate() {
                    if e.location_type > 7 {
                        continue;
                    }
                    let (px, py) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                    if !dfo_terrain::in_bay(px, py) {
                        continue;
                    }
                    towns.push(Town {
                        map_id: (e.map_id as u32) & 0x000f_ffff,
                        name: reg.map_names.get(l).cloned().unwrap_or_default(),
                        px,
                        py,
                        region: r,
                        location: l,
                        kind: e.location_type,
                    });
                }
            }
        }
        let mut reg = Self::of(towns);
        reg.maps = Some(bytes);
        Some(reg)
    }

    /// A registry over these towns (no MAPS behind it: no port is known).
    pub fn of(towns: Vec<Town>) -> Registry {
        let mut by_id = HashMap::new();
        let mut by_px = HashMap::new();
        for (i, t) in towns.iter().enumerate() {
            by_id.entry(t.map_id).or_insert(i);
            by_px.insert((t.px, t.py), i);
        }
        Registry { towns, by_id, by_px, maps: None, ports: Mutex::new(HashMap::new()) }
    }

    pub fn town(&self, map_id: u32) -> Option<&Town> {
        self.by_id.get(&(map_id & 0x000f_ffff)).map(|&i| &self.towns[i])
    }

    pub fn at(&self, px: i32, py: i32) -> Option<&Town> {
        self.by_px.get(&(px, py)).map(|&i| &self.towns[i])
    }

    /// The location itself, read again off MAPS.
    pub fn location(&self, t: &Town) -> Option<dfo_assets::maps::Location> {
        let b = self.maps.as_ref()?;
        let maps = MapsFile::new(&b[0], &b[1], &b[2]).ok()?;
        maps.location(t.region, t.location).ok()
    }

    /// src/scenes/world.js `csaIsPortTown` on the Bay: the town's PortTownAndUnknown byte not 0.
    // shortcut: a members' Harbour at a seat (hasPortFor) is not read; add it when the seat book is kept here.
    pub fn is_port(&self, t: &Town) -> bool {
        if let Some(p) = self.ports.lock().ok().and_then(|m| m.get(&t.map_id).copied()) {
            return p;
        }
        let p = self.location(t).is_some_and(|l| l.exterior.exterior_data.port_town_and_unknown != 0);
        if let Ok(mut m) = self.ports.lock() {
            m.insert(t.map_id, p);
        }
        p
    }

    /// townOf(mapId) as the town economy reads it.
    pub fn row(&self, map_id: u32) -> Option<TownRow> {
        self.town(map_id).map(|t| TownRow {
            name: t.name.clone(),
            px: f64::from(t.px),
            py: f64::from(t.py),
            region: t.region as f64,
            kind: f64::from(t.kind),
        })
    }

    /// The registry's places as worldPlaces lists them (`{ mapId, name, region, px, py, kind }`).
    pub fn places(&self) -> Vec<Value> {
        self.towns
            .iter()
            .map(|t| json!({ "mapId": t.map_id, "name": t.name, "region": t.region, "px": t.px, "py": t.py, "kind": t.kind }))
            .collect()
    }
}

/// What the town book keeps between frames.
#[derive(Default)]
pub struct TownBook {
    pub reg: Option<Arc<Registry>>,
    pub econ: TownEconHost,
    /// src/net/noticeBook.js `cached(map)`: each town's board as the account last answered it.
    boards: HashMap<u32, Value>,
    /// profBook.js `state.open` and the marks book's, as their answers said them.
    prof_open: Option<bool>,
    marks_open: Option<bool>,
    /// The seats and the chapters' patrons as the account last answered them.
    pub seats: Option<Vec<Value>>,
    pub patrons: HashMap<i64, Vec<Value>>,
    atlas_done: bool,
    /// The atlas check's word, made on its own thread (atlasHost.js checks at idle, never on a frame).
    atlas_rx: Option<std::sync::mpsc::Receiver<DriveWord>>,
    far_done: bool,
    deeds_for: Option<String>,
    quests_at: Option<u32>,
    // pkg-winrows-leftovers: src/net/chapterSheet.js's sheet and src/net/townSeatBook.js's list beat
    pub sheet: dfo_netrest::side::chapter_sheet::ChapterSheet,
    seats_at: Option<f64>,
    sheet_sent: f64,
    /// startsHost.js `begun`: the character whose story was begun.
    pub begun_for: Option<String>,
}

fn data(a: &Answer) -> &Value {
    a.reply.get("data").unwrap_or(&a.reply)
}

impl TownBook {
    /// The answers heard this frame, kept where a row reads them.
    pub fn hear(&mut self, answers: &[Answer]) {
        for a in answers {
            let d = data(a);
            match a.screen.as_str() {
                // shortcut: the board read as the answer's `board` (else its data); the device's seen marks are not
                // kept, so every notice counts unseen until the board is read again.
                "notice" => {
                    if let Some(m) = a.args.first().and_then(|s| s.parse::<u32>().ok()) {
                        self.boards.insert(m, d.get("board").cloned().unwrap_or_else(|| d.clone()));
                    }
                }
                "professions" => {
                    if let Some(o) = d.get("open").and_then(Value::as_bool) {
                        self.prof_open = Some(o);
                    }
                }
                "marks" => {
                    if let Some(o) = d.get("open").and_then(Value::as_bool) {
                        self.marks_open = Some(o);
                    }
                }
                // pkg-winrows-leftovers: chapterSheet.js refresh's answer, each region's patrons made again off it
                "townEcon" if a.verb == ECON_CHAPTERS => {
                    self.sheet.answer(Some(&a.reply));
                    self.patrons.clear();
                    for r in 0..=70i64 {
                        // CLIENT-DECIDES: only the card's patrons line; the sheet is the account's.
                        let (p, _) = self.sheet.patrons_in(r as f64, f64::NEG_INFINITY);
                        if !p.is_empty() {
                            self.patrons.insert(r, p);
                        }
                    }
                }
                _ => {}
            }
            if let Some(s) = d.get("seats").and_then(Value::as_array) {
                self.seats = Some(s.clone());
            }
            if let (Some(r), Some(p)) =
                (d.get("region").and_then(Value::as_i64), d.get("patrons").and_then(Value::as_array))
            {
                self.patrons.insert(r, p.clone());
            }
        }
    }

    /// src/scenes/world.js `unseen(mapId)`: noticeBook.js `unseen` (board_law unseenCount) over the board kept.
    pub fn unseen(&self, map_id: u32) -> u32 {
        let b = self.boards.get(&map_id);
        dfo_rulesc::net::board_law::unseen_count(b, None) as u32
    }

    /// src/scenes/vendorHost.js `vendorMarketOpen`: the professions book open and the marks book not shut.
    // shortcut: the professions book is taken as open until an answer says otherwise (the client fetches no
    // /v1/prof read of its own); the server refuses a market press when it is shut.
    // CLIENT-DECIDES: only whether the vendor windows open.
    pub fn market_open(&self, online: bool) -> bool {
        online && self.prof_open != Some(false) && self.marks_open != Some(false)
    }

    /// The drive words due at the town book's moments: atlasHost.js `check` and bootStartHost.js `farPixelOf` once
    /// the registry is read, homesBootHost.js `holdRealmDeeds` once a character stands, startsHost.js `writ` and
    /// its fellows at each town walked into.
    pub fn drive(
        &mut self,
        arena2: Option<&Path>,
        entity: Option<&Value>,
        stands: bool,
        town: Option<(u32, &str, &str, f64, f64)>,
    ) -> Vec<DriveWord> {
        let mut out = Vec::new();
        if let (Some(reg), Some(a2)) = (self.reg.clone(), arena2) {
            if let Some(w) = self.atlas_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
                self.atlas_rx = None;
                out.push(w);
            }
            if !self.atlas_done {
                self.atlas_done = true;
                // every town's location read off MAPS takes seconds: the frames go on while it is made
                let (tx, rx) = std::sync::mpsc::channel();
                let (reg, a2) = (Arc::clone(&reg), a2.to_path_buf());
                std::thread::spawn(move || {
                    let _ = tx.send(atlas_check(&reg, &a2));
                });
                self.atlas_rx = Some(rx);
            }
            if !self.far_done {
                self.far_done = true;
                // shortcut: the registry is the Bay's alone online (no worldPlaces past it), and the countries and
                // isles are not read; a far start finds no pixel until they are.
                let places = reg
                    .towns
                    .iter()
                    .map(|t| dfo_rulesj::boot_start::FarPlace {
                        map_id: i64::from(t.map_id),
                        px: i64::from(t.px),
                        py: i64::from(t.py),
                        name: t.name.clone(),
                        region: t.region,
                    })
                    .collect();
                out.push(DriveWord::FarPixel { places: Some(places), countries: Vec::new(), isles: Vec::new() });
            }
        }
        if let Some(e) = entity {
            let id = e.get("characterId").map(|v| v.to_string()).unwrap_or_default();
            if stands && self.deeds_for.as_deref() != Some(id.as_str()) {
                if let Some(h) = e.get("houses").filter(|h| !h.is_null()) {
                    // shortcut: no building is known standing and no layout key is read (the room's layouts are
                    // not heard online); the deeds are asked as the save holds them and the service answers each.
                    out.push(DriveWord::HoldDeeds { houses: h.clone(), stood: Vec::new(), layouts: Vec::new() });
                }
                self.deeds_for = Some(id);
            }
            if let Some((map_id, name, region, px, py)) = town {
                if self.quests_at != Some(map_id) {
                    self.quests_at = Some(map_id);
                    out.push(DriveWord::StartQuests {
                        town: (name.to_string(), region.to_string()),
                        px: (px, py),
                        map_id,
                        quests: quests_of(e),
                        // shortcut: the story's and questBridge.js gameStartQuests' reads are not kept online
                        story: (false, 0),
                        game_start: Vec::new(),
                    });
                }
            }
        } else {
            self.quests_at = None;
        }
        out
    }
}

/// The save's quest machine (`quest.machine.quests`) as the starts host reads its quests.
// shortcut: `_opened_`, `_found_` and the lair's site are not read off the machine's records; read them when the
// quest machine's save shape is ported.
pub fn quests_of(e: &Value) -> Vec<crate::hosts::windows::starts::QuestView> {
    let qs = e.pointer("/quest/machine/quests");
    let list: Vec<&Value> = match qs {
        Some(Value::Object(m)) => m.values().collect(),
        Some(Value::Array(a)) => a.iter().map(|v| v.get(1).filter(|_| v.is_array()).unwrap_or(v)).collect(),
        _ => Vec::new(),
    };
    let t = |q: &Value, k: &str| q.get(k).and_then(Value::as_bool) == Some(true);
    list.into_iter()
        .filter_map(|q| {
            Some(crate::hosts::windows::starts::QuestView {
                name: q.get("questName")?.as_str()?.to_string(),
                done: t(q, "questComplete") || t(q, "questTombstoned"),
                opened: false,
                found: false,
                lair: None,
            })
        })
        .collect()
}

/// src/scenes/atlasHost.js `check`: the registry's places, BLOCKS.BSA's names, each place's location.
fn atlas_check(reg: &Registry, arena2: &Path) -> DriveWord {
    let served = dfo_scene::build::read_arena2(arena2, "BLOCKS.BSA")
        .ok()
        .and_then(|b| {
            let f = dfo_assets::blocks::BlocksFile::new(&b).ok()?;
            Some((0..f.count()).filter_map(|i| f.block_name(i).map(str::to_string)).collect::<Vec<_>>())
        })
        .unwrap_or_default();
    // MAPS parsed once for every town: a parse per town held the first frame past half a minute
    let maps = reg.maps.as_ref().and_then(|b| MapsFile::new(&b[0], &b[1], &b[2]).ok());
    let locations = reg
        .towns
        .iter()
        .filter_map(|t| {
            let l = maps.as_ref()?.location(t.region, t.location).ok()?;
            Some((f64::from(t.map_id), serde_json::to_value(l).ok()?))
        })
        .collect();
    DriveWord::AtlasCheck { places: reg.places(), served, locations }
}

/// The save's membership owed the order's house (knightlyGifts.js `claimHouse`'s caller, worldModes.js
/// receiveHouseDecision's `kept`): the active book's first membership at RECEIVE_HOUSE_RANK without the house flag.
// shortcut: the guild is not known from the hold's answer; the first owed membership is the one claimed.
pub fn owed_house(e: &Value) -> Option<dfo_sysa::knightly_gifts::Membership> {
    use dfo_sysa::knightly_gifts::{Membership, HOUSE_FLAG_MASK, RECEIVE_HOUSE_RANK};
    let gm = e.get("guildMemberships")?;
    let book = gm.get("mortal").unwrap_or(gm);
    book.as_object()?.values().find_map(|m| {
        let rank = m.get("rank").and_then(Value::as_f64)?;
        let flags = m.get("flags").and_then(Value::as_f64).unwrap_or(0.0);
        (rank >= RECEIVE_HOUSE_RANK && (flags as i64 as i32) & HOUSE_FLAG_MASK == 0)
            .then_some(Membership { rank: Some(rank), flags: Some(flags) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Registry {
        Registry::of(vec![
            Town { map_id: 7, name: "A".into(), px: 10, py: 10, region: 1, location: 0, kind: 0 },
            Town { map_id: 8, name: "B".into(), px: 11, py: 10, region: 1, location: 1, kind: 2 },
        ])
    }

    #[test]
    fn the_registry_names_towns_by_id_and_pixel() {
        let r = reg();
        assert_eq!(r.row(7).unwrap().name, "A");
        assert_eq!(r.at(11, 10).unwrap().map_id, 8);
        assert!(r.town(9).is_none());
        // no MAPS behind it: no port
        assert_eq!(r.places().len(), 2);
    }

    #[test]
    fn answers_feed_boards_and_market() {
        let mut b = TownBook::default();
        assert!(b.market_open(true) && !b.market_open(false));
        let a = |screen: &str, args: &[&str], reply: Value| Answer {
            screen: screen.into(),
            verb: "x".into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            reply,
        };
        b.hear(&[
            a("marks", &[], json!({ "ok": true, "data": { "open": false } })),
            a("professions", &[], json!({ "ok": true, "data": { "writs": [{ "id": "w1", "kind": "potion", "product": "p", "qty": 2 }] } })),
        ]);
        assert!(!b.market_open(true));
        assert_eq!(b.unseen(3), 0);
    }

    #[test]
    fn save_rows_drive_quests_deeds_and_the_house() {
        let e = json!({
            "characterId": "c", "houses": { "1": [] },
            "quest": { "machine": { "quests": { "q": { "questName": "S0000999", "questComplete": true } } } },
            "guildMemberships": { "mortal": { "40": { "rank": 9, "flags": 0 }, "41": { "rank": 3 } } },
        });
        let mut b = TownBook::default();
        let w = b.drive(None, Some(&e), true, Some((5, "T", "R", 1.0, 2.0)));
        assert!(matches!(&w[0], DriveWord::HoldDeeds { .. }));
        assert!(matches!(&w[1], DriveWord::StartQuests { quests, .. } if quests.len() == 1 && quests[0].done));
        assert!(b.drive(None, Some(&e), true, Some((5, "T", "R", 1.0, 2.0))).is_empty());
        assert_eq!(owed_house(&e).unwrap().rank, Some(9.0));
        assert!(owed_house(&json!({ "guildMemberships": { "mortal": { "40": { "rank": 9, "flags": 2 } } } })).is_none());
    }

    #[test]
    fn the_atlas_check_runs_off_the_frame_and_lands_once() {
        let mut b = TownBook { reg: Some(Arc::new(reg())), ..Default::default() };
        let a2 = Path::new("/no/arena2/here");
        let first = b.drive(Some(a2), None, false, None);
        assert!(!first.iter().any(|w| matches!(w, DriveWord::AtlasCheck { .. })), "never on the frame that asks");
        let t = std::time::Instant::now();
        let landed = loop {
            let w = b.drive(Some(a2), None, false, None);
            if let Some(DriveWord::AtlasCheck { places, .. }) =
                w.into_iter().find(|w| matches!(w, DriveWord::AtlasCheck { .. }))
            {
                break places;
            }
            assert!(t.elapsed().as_secs() < 10, "the check never landed");
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(landed.len(), 2);
        assert!(b.drive(Some(a2), None, false, None).is_empty(), "once");
    }
}

// pkg-winrows-leftovers
/// The town economy's asks (src/scenes/townEconHost.js `seats`, `patronsIn`): the seats' list and the Chapters sheet.
pub const ECON_SCREEN: &str = "townEcon";
pub const ECON_SEATS: &str = "seats";
pub const ECON_CHAPTERS: &str = "chapters";
/// How long an ask with no answer stands before it is asked again, ms.
const ECON_LOST_MS: f64 = 60_000.0;

impl TownBook {
    /// src/net/chapterSheet.js `refresh` and src/net/townSeatBook.js's list read: each asked once a beat
    /// (`SHEET_KEPT_MS`), the sheet asked again when an ask is lost.
    // shortcut: the seats' list is read on the sheet's beat, not townSeatBook.js's spread turning read; upgrade when
    // the seat book is ported whole.
    pub fn econ_asks(&mut self, now_ms: f64) -> Vec<dfo_intent::Intent> {
        use dfo_intent::{Intent, UiAsk};
        use dfo_netrest::side::chapter_sheet::SHEET_KEPT_MS;
        let ask = |verb: &str| Intent::Ui(UiAsk { screen: ECON_SCREEN.into(), verb: verb.into(), args: Vec::new() });
        let mut out = Vec::new();
        if self.sheet_sent > 0.0 && now_ms - self.sheet_sent > ECON_LOST_MS {
            self.sheet.failed();
            self.sheet_sent = 0.0;
        }
        if self.sheet.refresh(now_ms) {
            self.sheet_sent = now_ms;
            out.push(ask(ECON_CHAPTERS));
        }
        if self.seats_at.is_none_or(|t| now_ms - t >= SHEET_KEPT_MS) {
            self.seats_at = Some(now_ms);
            out.push(ask(ECON_SEATS));
        }
        out
    }
}

#[cfg(test)]
mod leftovers_tests {
    use super::*;

    #[test]
    fn the_econ_asks_go_once_a_beat_and_the_sheet_feeds_the_patrons() {
        let mut b = TownBook::default();
        assert_eq!(b.econ_asks(1000.0).len(), 2);
        assert!(b.econ_asks(2000.0).is_empty());
        let reply = json!({ "ok": true, "data": { "chapters": [
            { "f": 41, "region": 17, "strength": 3, "patron": { "id": "g0000000001", "name": "Oak", "tag": "OAK" } },
            { "f": 42, "region": 17, "strength": 3, "patron": { "id": "g0000000002", "name": "Hid", "tag": "HID" } },
            { "f": 41, "region": 61, "strength": 2, "patron": { "id": "g0000000003", "name": "Far", "tag": "FAR" } }
        ] } });
        let a = Answer { screen: ECON_SCREEN.into(), verb: ECON_CHAPTERS.into(), args: vec![], reply };
        b.hear(&[a]);
        assert_eq!(b.patrons[&17].len(), 1, "the hidden guild's chapter is not said");
        assert_eq!(b.patrons[&61][0]["name"], "Far", "a region past the Bay is kept");
        let seats = Answer {
            screen: ECON_SCREEN.into(),
            verb: ECON_SEATS.into(),
            args: vec![],
            reply: json!({ "ok": true, "data": { "seats": [{ "key": "s1" }] } }),
        };
        b.hear(&[seats]);
        assert_eq!(b.seats.as_ref().map(Vec::len), Some(1));
    }
}
