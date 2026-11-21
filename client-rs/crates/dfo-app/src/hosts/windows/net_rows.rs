//! The window hosts' rows online (pkg-winrows-netrows): a frame's snapshot of what the sessions heard ([`NetWorld`]
//! and the online driver's relay session), read through [`WindowRows`]. Offline the client keeps [`super::feed::NoRows`].
//!
//! Filled: `online`, `session`, `party`, `near`, `character_stands`, `park_yeets`, `host_words` (ChaseFrame), `answers`,
//! `town_here`, `town_name` (the town stood in), `econ_town` (the trait's, off `town_here`). Every other method stays the
//! trait's default: dfo-net hears no wire word for it yet (see the package report's gaps).

use super::feed::{Answer, HostWord, Mate, Near, RollWord, RoomSession, TownHere, WindowRows};
use dfo_net::intent::NetWorld;
use serde_json::Value;

/// What the window hosts read online this frame.
#[derive(Clone, Debug, Default)]
pub struct NetRows {
    pub session: Option<RoomSession>,
    pub party: Option<Vec<Mate>>,
    pub near: Vec<Near>,
    pub stands: bool,
    pub yeets: Vec<Value>,
    pub words: Vec<HostWord>,
    pub town: Option<TownHere>,
    pub answers: Vec<Answer>,
    // pkg-winrows-netrows3: the Roll's words (npcRollTracker.js) and the active book's memberships
    pub roll: Vec<RollWord>,
    pub memberships: Vec<i64>,
    // pkg-winrows-plumb: the picked character's save entity (the online driver's `entity`), None before a pick
    pub entity: Option<Value>,
    // pkg-winrows-wsbook: online/world_book.rs's rows
    pub challenge: Option<super::standing::Challenge>,
    pub wagon: Option<[f64; 2]>,
    pub drive: Vec<super::feed::DriveWord>,
    // pkg-winrows-wsscene: the scene stood in (online/world_state.rs)
    pub exit: Option<f64>,
    pub fighting: bool,
    // pkg-winrows-profwords: the professions book's rows (online/prof_rows.rs)
    pub prof: Option<crate::online::prof_rows::ProfFrame>,
    // pkg-winrows-legrows: the legacy host's rows (online/world_book.rs legacy_rows)
    pub legacy: crate::online::world_book::LegacyRows,
    // pkg-winrows-wsbook2
    pub book2: Book2Rows,
    // pkg-winrows-realmrows: the realm's boot line and holds (realmHomeHost.js onLine, realmHoldHost.js hooks)
    pub sign_in: Option<i64>,
    pub locked: Option<(Vec<String>, usize)>,
    pub held: Option<String>,
    // pkg-winrows-econroute: the town book's account and relay clock (townEconHost.js `towns.me`, `relayNowS`)
    pub econ_me: Option<String>,
    pub econ_relay_s: Option<f64>,
    // pkg-winrows-lastrows: the remains' feet this frame (online/legacy_feet.rs) and the towns standing (the census)
    pub feet: Vec<(Value, [f64; 3])>,
    pub census: Vec<dfo_society::lw_census::LwTown>,
    // pkg-winrows-rulesx: what the port towns are read over (online/harbour_rows.rs)
    pub harbour: crate::online::harbour_rows::Harbour,
    // pkg-winrows-rulesx: the realm's locked ledger keys (session.onPiecesLocked, all of them, not just the fresh)
    pub locked_keys: Vec<String>,
    // pkg-winrows-timers: the events' lines for the board this frame (eventNotices.js takeEventNotices)
    pub event_lines: Vec<dfo_events::board::notices::Notice>,
}

// pkg-winrows-timers
/// What the client holds for the event board's source beyond the NetWorld: the Bay's star nights and gate scan, the
/// region stood in (0..70, None at sea), whether the Timers window reads (`ask`) and the seat ask's last moment.
pub struct TimersHeld<'a> {
    pub stars: Option<&'a mut crate::hosts::scenes3::online_feed::StarNights>,
    pub region: Option<f64>,
    pub ask: bool,
    pub seat_ask: &'a mut dfo_rulesx::timers_source::SeatAsk,
}

/// The relay session's state as the door token watches it (src/scenes/doorTokenHost.js `session()`).
pub struct SessionOf<'a> {
    pub url: &'a str,
    pub room: Option<&'a str>,
    pub terminal: bool,
    pub superseded: bool,
}

impl NetRows {
    /// The frame's rows: the world's books (the park yeets taken), the relay session, and whether the picked
    /// character stands in a joined room (src/scenes/homesBootHost.js `loaded() && stands()`).
    /// `me` is the player's map pixel, which the region chase reads its travellers against.
    pub fn of(world: &mut NetWorld, session: Option<SessionOf<'_>>, stands: bool, me: Option<(f64, f64)>) -> Self {
        // src/scenes/regionChaseHost.js hear: each traveller's frame by its sender
        let words = world
            .win
            .take_travellers()
            .into_iter()
            .map(|frame| HostWord::ChaseFrame {
                from: frame.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
                frame,
                me,
                hidden: false,
            })
            .collect();
        // the service's answers to the windows' presses (dfo-net win_answers), taken
        let answers = world
            .answers
            .take()
            .into_iter()
            .map(|a| Answer { screen: a.screen, verb: a.verb, args: a.args, reply: a.reply })
            .collect();
        let p = &world.social.picture;
        // src/scenes/mentorHost.js social.others(): the party's members but me, each level off its pose's `cl`
        let party = p.party.as_ref().map(|_| {
            p.others()
                .into_iter()
                .map(|m| Mate {
                    acct: m.row.acct.clone(),
                    online: m.row.online,
                    level: m.p.as_ref().and_then(|v| v.get("cl")).and_then(Value::as_i64),
                })
                .collect()
        });
        let near = world.near.iter().map(|(acct, feet)| Near { acct: acct.clone(), feet: Some(*feet) }).collect();
        let session = session.map(|s| RoomSession {
            url: s.url.to_string(),
            room: s.room.unwrap_or("").to_string(),
            terminal: s.terminal,
            superseded: s.superseded,
        });
        // src/scenes/rollNoticeHost.js: the tracker's words, taken (a stop is said by the console alone here)
        use dfo_net::roll_tracker::RollEvent;
        let roll = std::mem::take(&mut world.roll_events)
            .into_iter()
            .filter_map(|e| match e {
                RollEvent::Standing { changes, first } => Some(RollWord::Standing { changes, first }),
                RollEvent::Ceiling(l) => Some(RollWord::Ceiling(l)),
                RollEvent::Full(l) => Some(RollWord::Full(l)),
                RollEvent::Capped(l) => Some(RollWord::Capped(l)),
                RollEvent::Stopped(_) => None,
            })
            .collect();
        let memberships = world.roll.memberships.clone();
        Self {
            session,
            party,
            near,
            stands,
            yeets: world.win.take_park_yeets(),
            words,
            town: None,
            answers,
            roll,
            memberships,
            entity: None,
            challenge: None,
            wagon: None,
            drive: Vec::new(),
            exit: None,
            fighting: false,
            prof: None,
            legacy: Default::default(),
            book2: Book2Rows::default(),
            ..Default::default() // pkg-winrows-realmrows
        }
    }
}

// pkg-worldhosts-passes
/// The town at the player's place (townPanelHost.js `panelTownOf`'s `loc`), read once per pixel: a capital's slice
/// stands as its capital (its centre pixel and name off the places bake; the slice's own map id and name, which the
/// panel shows as the district line), a place past the Bay as the
/// bake's Arena place (`arenaPlaceId`, its kind's location type), else MAPS.BSA's row on the pixel
/// ([`crate::places::bay_row`]). Only towns (location types 0..=7) are towns here. Until the bake lands the Bay's rows
/// answer alone.
pub fn town_at(
    arena2: Option<&std::path::Path>,
    place: Option<&dfo_intent::Place>,
    bake: Option<&dfo_scene::places::PlacesBake>,
) -> Option<TownHere> {
    use std::sync::Mutex;
    type Seen = Option<((i32, i32), bool, Option<TownHere>)>;
    static LAST: Mutex<Seen> = Mutex::new(None);
    let place = place?;
    if !matches!(place, dfo_intent::Place::Exterior { .. }) {
        return None;
    }
    let px = place.pixel()?;
    let mut last = LAST.lock().ok()?;
    if let Some((at, baked, t)) = last.as_ref() {
        if *at == px && *baked == bake.is_some() {
            return t.clone();
        }
    }
    let t = town_of(arena2, place, px, bake);
    *last = Some((px, bake.is_some(), t.clone()));
    t
}

fn town_of(
    arena2: Option<&std::path::Path>,
    place: &dfo_intent::Place,
    (x, y): (i32, i32),
    bake: Option<&dfo_scene::places::PlacesBake>,
) -> Option<TownHere> {
    use dfo_rulesg::past_bay_rows::{arena_kind_type, arena_place_id, capital_place_id, StoodPlace};
    if let Some(b) = bake {
        if let Some((k, s, _, _)) = b.capital_on(x, y) {
            let pin = b.capitals.get(k)?.as_ref()?;
            let cap = dfo_rulesy::capital_pixels::CAPITALS.get(k)?.name.to_string();
            let d = &dfo_scene::places::CAPITALS.get(k)?.dims;
            // capitalSliceOrdinal: the centre slice 0, the rest 1 on
            let centre = (d.my * d.w + d.mx) as usize;
            let so = match s.cmp(&centre) {
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Less => s + 1,
                std::cmp::Ordering::Greater => s,
            };
            // capitalSliceName: the Imperial City's slices by their districts, another capital's one slice its own name
            let name = if k == 0 { imperial_slice_name(s) } else { cap.clone() };
            return Some(TownHere {
                map_id: f64::from(capital_place_id(k as f64, so as f64)),
                location_type: 0,
                name,
                px: x,
                py: y,
                capital: Some((k, cap, pin.px, pin.py)),
            });
        }
        if let Some(a) = b.arena_on(x, y) {
            let ty = arena_kind_type(&a.kind)?;
            let stood = StoodPlace {
                name: a.name.clone(),
                bx: f64::from(a.bx),
                by: f64::from(a.by),
                kind: a.kind.clone(),
                port: a.port,
                pinned: false,
                province_index: f64::from(a.province_index),
                id: f64::from(a.id),
            };
            return Some(TownHere {
                map_id: f64::from(arena_place_id(&stood)),
                location_type: ty as i64,
                name: a.name.clone(),
                px: x,
                py: y,
                capital: None,
            });
        }
    }
    let loc = crate::places::bay_row(arena2?, place).ok().flatten()?;
    let e = &loc.map_table_data;
    (e.location_type <= 7).then(|| TownHere {
        map_id: f64::from(e.map_id),
        location_type: i64::from(e.location_type),
        name: loc.name.clone(),
        px: x,
        py: y,
        capital: None,
    })
}
/// imperialCity.js `imperialSliceName(s)`: the centre slice the city's own name; else the named district holding the
/// most of the slice's 8 x 8 cells (8 at the least), else City Isle, Lake Rumare or Rumare Shore, whichever holds most.
pub fn imperial_slice_name(s: usize) -> String {
    use dfo_scene::makers::imperial_city::{imperial_district_at, District, HALF};
    const SPAN: usize = 25;
    const B: f64 = dfo_terrain::sampler::TERRAIN_SIZE / 8.0;
    if s == (SPAN * SPAN - 1) / 2 {
        return "Imperial City".into();
    }
    let word = |d: Option<District>| match d {
        Some(District::Market) => "Market District",
        Some(District::Arena) => "Arena District",
        Some(District::Arboretum) => "Arboretum",
        Some(District::Temple) => "Temple District",
        Some(District::Talos) => "Talos Plaza District",
        Some(District::Elven) => "Elven Gardens District",
        Some(District::Palace) => "Palace District",
        Some(District::Prison) => "Prison District",
        Some(District::University) => "Arcane University",
        Some(District::Waterfront) => "Waterfront District",
        Some(District::CityIsle) => "City Isle",
        Some(District::Shore) => "Rumare Shore",
        None => "Lake Rumare",
    };
    let (sx, sy) = (s % SPAN, s / SPAN);
    let mut count: Vec<(&str, usize)> = Vec::new();
    for r in sy * 8..sy * 8 + 8 {
        for c in sx * 8..sx * 8 + 8 {
            let d = word(imperial_district_at((c as f64 - HALF + 0.5) * B, (r as f64 - HALF + 0.5) * B));
            match count.iter_mut().find(|(k, _)| *k == d) {
                Some(e) => e.1 += 1,
                None => count.push((d, 1)),
            }
        }
    }
    let n = |d: &str| count.iter().find(|(k, _)| *k == d).map_or(0, |e| e.1);
    let named = [
        "Market District",
        "Arena District",
        "Arboretum",
        "Temple District",
        "Talos Plaza District",
        "Elven Gardens District",
        "Prison District",
        "Arcane University",
        "Waterfront District",
        "Palace District",
    ];
    let mut best: Option<&str> = None;
    for d in named {
        if n(d) >= 8 && n(d) > best.map_or(0, n) {
            best = Some(d);
        }
    }
    if best.is_none() {
        for d in ["City Isle", "Lake Rumare", "Rumare Shore"] {
            if n(d) > best.map_or(0, n) {
                best = Some(d);
            }
        }
    }
    best.unwrap_or("Lake Rumare").to_string()
}
// pkg-worldhosts-passes end

impl NetRows {
    /// The frame's rows with the town the player stands in.
    pub fn with_town(mut self, town: Option<TownHere>) -> Self {
        self.town = town;
        self
    }
}

// pkg-winrows-plumb
impl NetRows {
    /// The frame's rows with the picked character's save entity (src/scenes/world.js `playerEntity`).
    pub fn with_entity(mut self, entity: Option<Value>) -> Self {
        self.entity = entity;
        self
    }
}

// pkg-winrows-wsbook
impl NetRows {
    /// The frame's rows the online world book keeps (crate::online::world_book).
    pub fn with_book(mut self, book: &mut crate::online::world_book::WorldBook, region: i64) -> Self {
        use crate::online::world_book::WorldBook;
        let e = self.entity.as_ref();
        let name =
            usize::try_from(region).ok().and_then(|i| dfo_assets::maps::REGION_NAMES.get(i)).copied().unwrap_or("");
        self.challenge = book.challenge(e, region, name);
        self.wagon = WorldBook::wagon_anchor(e);
        if let Some(race) = book.start_ask(e) {
            self.drive.push(super::feed::DriveWord::StartAsk { race });
        }
        self
    }
}

// pkg-winrows-wsscene
impl NetRows {
    /// The frame's rows with the scene stood in: its exits and fight (online/world_state.rs), the region welcome's
    /// travellers (regionChaseHost.js `room`, mine left out) and, in a dungeon, the foes' trait wires
    /// (dungeonContext.js applyFoeRecord -> foeTraitsHost.js readTraitWire, keyed `owner:record`).
    pub fn with_scene(
        mut self,
        scene: &crate::online::world_state::SceneState,
        world: &mut NetWorld,
        me_id: &str,
        dungeon: bool,
    ) -> Self {
        self.exit = scene.exit_distance();
        self.fighting = scene.fighting();
        let me = self.words.iter().find_map(|w| match w {
            HostWord::ChaseFrame { me, .. } => *me,
            _ => None,
        });
        if let Some(list) = world.scene_words.take_room() {
            let list = list.into_iter().filter(|(id, ..)| id != me_id).collect();
            self.words.push(HostWord::ChaseRoom { list, me });
        }
        let wires = world.scene_words.take_wires();
        if dungeon {
            for w in wires {
                // foeTitle(entity, enemyDisplayName(mobileType)): the species' name.
                // shortcut: no elite/boss title (foeTitle) online; add it when the foe entity is kept.
                let name = w.kind.and_then(dfo_tail::revenant::kinds::enemy_display_name).unwrap_or("").to_string();
                self.words.push(HostWord::FoeWire { key: format!("{}:{}", w.owner, w.id), name, wire: w.wire });
            }
        }
        self
    }
}

// pkg-winrows-profwords
impl NetRows {
    /// The frame's rows the professions book gives (world.prof.book, online/prof.rs) and the maker's cauldron, with the
    /// Work tab's writ reads heard among this frame's answers.
    pub fn with_prof(
        mut self,
        rows: &mut crate::online::prof_rows::ProfRows,
        book: &dfo_trades::professions::book::ProfBook,
        shop: Option<&dfo_intent::Shop>,
        intents: &[dfo_intent::Intent],
        gold: u64,
    ) -> Self {
        for a in &self.answers {
            rows.heard(&a.reply);
        }
        let f = rows.frame(book, self.entity.as_ref(), shop, intents, gold);
        self.words.extend(f.words.iter().cloned());
        self.prof = Some(f);
        self
    }
}

// pkg-winrows-legrows
impl NetRows {
    // pkg-winrows-econroute
    /// The frame's rows with the town book's account (the signed-in `acct`) and the relay's clock (the sky's).
    // shortcut: the relay clock reads the sky's offset whether or not one was heard (no clockHeard flag); upgrade
    // when NetWorld keeps it.
    pub fn with_econ(mut self, world: &NetWorld) -> Self {
        self.econ_me = world.social.picture.acct.clone().filter(|a| !a.is_empty());
        self.econ_relay_s = Some((world.sky_clock().0 / 1000.0).floor()).filter(|s| s.is_finite());
        self
    }
    /// The frame's rows with the legacy host's reads.
    pub fn with_legacy(mut self, legacy: crate::online::world_book::LegacyRows) -> Self {
        self.legacy = legacy;
        self
    }
}

// pkg-winrows-locksig
impl NetRows {
    /// The frame's rows with the words the client made itself (a locked door met: lock_meet.rs).
    pub fn with_words(mut self, mut words: Vec<HostWord>) -> Self {
        self.words.append(&mut words);
        self
    }
}

impl WindowRows for NetRows {
    // pkg-winrows-profwords
    fn potion_door(&self) -> Option<super::potion::Door> {
        self.prof.as_ref().and_then(|p| p.door.clone())
    }
    fn potion_mix(&self) -> Option<String> {
        self.prof.as_ref().and_then(|p| p.mix.clone())
    }
    fn cauldron(&self) -> Vec<super::potion::Unit> {
        self.prof.as_ref().map(|p| p.cauldron.clone()).unwrap_or_default()
    }
    /// craftWritHost.js: the writ by id among the Work tab's crafts, its craft book, and the pack.
    fn writ(&self, id: &str) -> Option<(dfo_economy::craft_writ::CraftBook, Vec<Value>, super::craft_writ::Writ)> {
        use crate::online::prof_rows::{craft_book, writ_of};
        let p = self.prof.as_ref()?;
        let w = p.writs.iter().find(|w| w.get("id").and_then(Value::as_str) == Some(id))?;
        Some((craft_book(&p.writs), p.items.clone(), writ_of(w)))
    }
    // pkg-winrows-legrows
    fn legacy_on(&self) -> bool {
        self.legacy.on
    }
    fn legacy_line(&self) -> Option<super::feed::LegacyLine> {
        self.legacy.line.clone()
    }
    fn legacy_settings(&self) -> Option<Value> {
        self.legacy.settings.clone()
    }
    fn legacy_town(&self) -> Option<Value> {
        self.legacy.town.clone()
    }
    fn legacy_clock(&self) -> Option<super::feed::LegacyClock> {
        self.legacy.clock
    }
    fn legacy_at_place(&self, place: &Value) -> bool {
        crate::online::world_book::legacy_at_place(self.legacy.pixel, place)
    }
    fn legacy_at_rest(&self) -> bool {
        self.legacy.at_rest
    }
    fn legacy_temple(&self) -> Option<f64> {
        self.legacy.temple
    }
    // pkg-winrows-wsbook2
    fn panel_lines(&self, map_id: f64) -> Vec<String> {
        self.book2.panel.iter().find(|(m, _)| *m == map_id).map(|(_, l)| l.clone()).unwrap_or_default()
    }
    fn unseen(&self, map_id: f64) -> u32 {
        self.book2.unseen.iter().find(|(m, _)| f64::from(*m) == map_id).map_or(0, |(_, n)| *n)
    }
    fn market_open(&self) -> bool {
        self.book2.market
    }
    /// tradePack.js createMarketGoods `goodName`: vendor.rs good_name over the item's own name.
    fn good_name(&self, item: &Value) -> Option<String> {
        // shortcut: the item's own `name` (else vendor.rs good_name's "a piece"); the localized namer is not read.
        Some(
            item.get("name")
                .and_then(Value::as_str)
                .map_or_else(|| super::vendor::good_name(None, &|_| String::new()), str::to_string),
        )
    }
    fn save(&self) -> Option<&Value> {
        self.entity.as_ref()
    }
    fn port_towns(&self, x: i32, y: i32) -> Vec<super::harbour::PortTown> {
        // pkg-winrows-rulesx: the ether's, Arena's and the Bay's towns (harbourHost.js navalHarbourNear)
        let h = crate::online::harbour_rows::Harbour { reg: self.book2.reg.clone(), ..self.harbour.clone() };
        h.port_towns(x, y)
    }
    fn event_source(&self) -> Option<Value> {
        self.book2.event.clone()
    }
    // pkg-winrows-timers
    fn event_lines(&self) -> Vec<dfo_events::board::notices::Notice> {
        self.event_lines.clone()
    }
    fn town_name(&self, map_id: f64) -> Option<String> {
        if let Some(t) = self.town.as_ref().filter(|t| t.map_id == map_id) {
            return Some(t.name.clone());
        }
        self.book2.reg.as_ref()?.town(map_id as u32).map(|t| t.name.clone())
    }
    // pkg-winrows-wsbook
    fn challenge(&self) -> Option<super::standing::Challenge> {
        self.challenge.clone()
    }
    fn wagon_anchor(&self) -> Option<[f64; 2]> {
        self.wagon
    }
    fn drive_words(&self) -> Vec<super::feed::DriveWord> {
        self.drive.clone()
    }
    // pkg-winrows-wsscene
    fn exit_distance(&self) -> Option<f64> {
        self.exit
    }
    fn fighting(&self) -> bool {
        self.fighting
    }
    // pkg-winrows-plumb
    /// src/scenes/legacyHost.js `deps.entity`: the save entity's fields the host reads.
    fn legacy_entity(&self) -> Option<Value> {
        let e = self.entity.as_ref()?;
        let mut o = serde_json::Map::new();
        for k in ["chargenDone", "characterId", "items", "legacyChoice", "legacyBlessings"] {
            if let Some(v) = e.get(k) {
                o.insert(k.into(), v.clone());
            }
        }
        Some(Value::Object(o))
    }
    /// src/scenes/world.js `legacyCarried`: the pack's, the wagon's and the bag's items.
    // shortcut: the save as it was entered (driver.entity); carry the server's later item changes when the entity follows them.
    fn legacy_carried(&self) -> Vec<Value> {
        let Some(e) = self.entity.as_ref() else { return Vec::new() };
        ["items", "wagonItems", "bagItems"]
            .iter()
            .filter_map(|k| e.get(*k).and_then(Value::as_array))
            .flatten()
            .cloned()
            .collect()
    }
    fn roll_words(&self) -> Vec<RollWord> {
        self.roll.clone()
    }
    fn roll_memberships(&self) -> Vec<i64> {
        self.memberships.clone()
    }
    fn answers(&self) -> Vec<Answer> {
        self.answers.clone()
    }
    fn town_here(&self) -> Option<TownHere> {
        self.town.clone()
    }
    // pkg-winrows-econroute
    fn econ_place(&self, map_id: f64) -> Option<(f64, f64)> {
        let t = self.book2.reg.as_ref()?.town(map_id as u32)?;
        Some((t.region as f64, t.location as f64))
    }
    fn econ_me(&self) -> Option<String> {
        self.econ_me.clone()
    }
    fn econ_relay_now_s(&self) -> Option<f64> {
        self.econ_relay_s
    }
    fn legacy_here(&self) -> Option<Value> {
        let (x, y) = self.legacy.pixel?;
        let t = self.legacy.town.as_ref();
        let g = |k: &str| t.and_then(|t| t.get(k)).cloned().unwrap_or(Value::Null);
        // shortcut: read as outdoors (the scene's mode is not in the rows); upgrade when world_state gives it.
        let mode = "exterior";
        Some(serde_json::json!({
            "pixel": { "x": x, "y": y }, "region": g("region"), "mode": mode, "loc": g("loc"), "mapId": g("mapId"),
        }))
    }
    fn legacy_gold(&self) -> Option<f64> {
        self.entity.as_ref()?.get("gold").and_then(Value::as_f64)
    }
    // shortcut: online no harm mark is heard (playerHarmMark), so the killer is none; upgrade when the foe feed keeps it.
    fn legacy_killer(&self) -> Option<String> {
        None
    }
    // pkg-winrows-lastrows
    fn legacy_feet(&self, place: &Value) -> Option<[f64; 3]> {
        self.feet.iter().find(|(p, _)| p == place).map(|(_, f)| *f)
    }
    /// world.js `residentNow: (id) => residentOfId(id, livingTownOfId)`: the census's resident as minted now.
    // shortcut: livingTownOfId reads the towns standing (built about the player), not the whole index; the wedding
    // is asked at the betrothed's own temple, whose town stands. Read the index when the client keeps it online.
    fn legacy_resident_now(&self, rid: &str) -> Option<Value> {
        let town_of = |id: f64| self.census.iter().find(|t| t.map_id == id).cloned();
        let r = dfo_society::lw_people::resident_of_id(&crate::hosts::living::AppCensus, rid, &town_of)?;
        Some(serde_json::json!({ "race": r.race, "face": r.face }))
    }
    fn online(&self) -> bool {
        true
    }
    fn session(&self) -> Option<RoomSession> {
        self.session.clone()
    }
    fn party(&self) -> Option<Vec<Mate>> {
        self.party.clone()
    }
    fn near(&self) -> Vec<Near> {
        self.near.clone()
    }
    fn character_stands(&self) -> bool {
        self.stands
    }
    fn park_yeets(&self) -> Vec<Value> {
        self.yeets.clone()
    }
    fn host_words(&self) -> Vec<HostWord> {
        self.words.clone()
    }
    // pkg-winrows-realmrows
    fn sign_in_line(&self) -> Option<i64> {
        self.sign_in
    }
    fn pieces_locked(&self) -> Option<(Vec<String>, usize)> {
        self.locked.clone()
    }
    fn trade_held(&self) -> Option<String> {
        self.held.clone()
    }
}

// pkg-winrows-realmrows
impl NetRows {
    /// The realm's boot line and holds this frame, read off the world: the sign-in line as it stands
    /// (src/scenes/realmHomeHost.js onLine: in line with no place told reads 0), the locked pieces never told before
    /// (src/systems/realmSaves.js heardLocked's `fresh`, named off `entity`'s own lists as src/scenes/realmHoldHost.js
    /// onPiecesLocked does), and the trade hold's notice when it moved (realmSaves.js heardHeld, realmHoldHost.js
    /// onTradeHeld). Each hook's word is taken once. Call after [`NetRows::with_entity`].
    pub fn with_realm(mut self, world: &mut NetWorld) -> Self {
        self.sign_in = world.sign_in_line.map(|p| p.unwrap_or(0));
        // shortcut: the told keys live per session (not realmSaves.js lockedTold's device storage); upgrade with the
        // home session's storage
        if let Some(keys) = world.pieces_locked.take() {
            let fresh: Vec<String> = keys.iter().filter(|k| !world.pieces_told.contains(k)).cloned().collect();
            world.pieces_told = keys;
            if !fresh.is_empty() {
                let entity = self.entity.clone().unwrap_or(Value::Null);
                let (pieces, unfound) = dfo_rulesc::systems::item::item_ids::locked_pieces_of(&entity, &fresh);
                self.locked = Some((pieces.into_iter().map(piece_name).collect(), unfound));
            }
        }
        // pkg-winrows-rulesx: every key the realm has locked, for the trade refusal's ledger (itemBound.js setRealmLocked)
        self.locked_keys.clone_from(&world.pieces_told);
        let until = world.trade_held_why.as_ref().and_then(|w| w.get("until")).and_then(Value::as_i64);
        let now = (world.trade_held.clone(), until);
        let prev = world.trade_told.replace(now.clone());
        if prev.as_ref() != Some(&now) && (prev.is_some() || now.0.is_some()) {
            let was = prev.and_then(|p| p.0);
            self.held = trade_held_notice(was.as_deref(), now.0.as_deref(), world.trade_held_why.as_ref());
        }
        self
    }
}

/// `itemLongName(it)` for a locked piece's notice (pkg-winrows-rulesx: dfo-items naming over the client's rules),
/// the piece's own `name` where the record is no item.
fn piece_name(it: &Value) -> String {
    match dfo_items::Item::from_value(it) {
        Some(item) => crate::itemart::rules().item_long_name(&item, dfo_items::naming::NameOpts::default()),
        None => it.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
    }
}

/// pkg-winrows-rulesx: itemLaw.js lawTemplate(t)'s name, the piece a law hold is over (dfo-items TemplateBook::law).
fn law_piece_name(why: Option<&Value>) -> Option<String> {
    let t = why?.get("t").and_then(Value::as_f64);
    crate::itemart::rules().book.law(t)?.name.clone().filter(|n| !n.is_empty())
}

const TRADE_HELD_STRIKES: &str =
    " Holds add up: from the third, the freeze stays for a week even after it is gone, and \
     for a month each time after that.";
const TRADE_OPEN_NOTICE: &str = "This character's trading, gathering and crafting are open again.";

/// src/systems/item/itemIds.js tradeHeldNotice (with src/net/realm/realmTradeLaw.js TRADE_HELD_NOTICES,
/// tradeHeldUntilNotice): what to say when the hold moves from `prev` to `now`.
// shortcut: the law's piece is never named (itemLaw.js lawTemplate's table is not in the rows) and the timed hold's end
// is written in UTC, English (realmTradeLaw.js heldUntilText uses the player's locale); upgrade with the item tables
pub fn trade_held_notice(prev: Option<&str>, now: Option<&str>, why: Option<&Value>) -> Option<String> {
    let Some(now) = now else { return prev.map(|_| TRADE_OPEN_NOTICE.to_string()) };
    let until = why.filter(|w| w["code"] == "until").and_then(|w| w["until"].as_i64());
    // pkg-winrows-rulesx: the law's piece named (lawTemplate(why.t).name)
    let name = if now == "law" { law_piece_name(why) } else { None };
    if let (Some(until), "law", Some(name)) = (until, now, name.as_deref()) {
        return Some(format!(
            "This character has been held 3 times, the last over a {name} it carries. Its trading, gathering and \
             crafting are frozen until {}, and after that until the {name} is gone.",
            held_until_text(until)
        ));
    }
    if let (None, Some(name)) = (until, name.as_deref()) {
        return Some(format!(
            "The realm is reviewing this character: it carries a {name} the game could not have made. Its trading, \
             gathering and crafting are frozen until it is gone.{TRADE_HELD_STRIKES}"
        ));
    }
    if let (Some(until), "law") = (until, now) {
        return Some(format!(
            "This character has been held 3 times. Its trading, gathering and crafting are frozen until {}, then \
             reopen on their own.",
            held_until_text(until)
        ));
    }
    Some(match now {
        "budget" => "The realm is reviewing this character: its wealth grew faster than play could earn it. Its \
                     trading, gathering and crafting are frozen until play catches up."
            .to_string(),
        "staff" => "The realm's staff have frozen this character's trading, gathering and crafting. To ask why, send \
                    them a private report with /bug, or ask on the game's Discord."
            .to_string(),
        _ => format!(
            "The realm is reviewing this character: it carries an item the game could not have made. Its trading, \
             gathering and crafting are frozen until it is gone.{TRADE_HELD_STRIKES}"
        ),
    })
}

/// realmTradeLaw.js heldUntilText, in UTC: "March 5, 3:07 PM".
fn held_until_text(secs: i64) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let (h, min) = (rem / 3600, rem % 3600 / 60);
    let (h12, ap) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    format!("{} {d}, {h12}:{min:02} {ap}", MONTHS[(m - 1) as usize])
}

#[cfg(test)]
mod realmrows_tests {
    use super::*;
    use serde_json::json;

    // pkg-winrows-rulesx
    // pkg-winrows-rulesx
    #[test]
    fn a_law_hold_names_its_piece_and_a_locked_piece_its_long_name() {
        let t =
            (0..400).find(|&i| crate::itemart::rules().book.law(Some(f64::from(i))).is_some_and(|t| t.name.is_some()));
        let t = t.expect("a template with a name");
        let name = crate::itemart::rules().book.law(Some(f64::from(t))).unwrap().name.clone().unwrap();
        let why = serde_json::json!({ "code": "law", "t": t });
        let s = trade_held_notice(None, Some("law"), Some(&why)).unwrap();
        assert!(s.contains(&format!("carries a {name} ")), "{s}");
        let why = serde_json::json!({ "code": "until", "t": t, "until": 0 });
        let s = trade_held_notice(None, Some("law"), Some(&why)).unwrap();
        assert!(s.contains(&format!("until the {name} is gone")), "{s}");
        assert_eq!(piece_name(&serde_json::json!("x")), "");
    }

    #[test]
    fn the_timers_source_reads_the_relays_clock_and_the_pixel_past_the_bay_too() {
        let mut w = NetWorld::default();
        let mut ask = dfo_rulesx::timers_source::SeatAsk::default();
        // pkg-winrows-timers: no source before the relay's clock is heard
        assert!(NetRows::default()
            .with_timers(&mut w, 1000.0, None, TimersHeld { stars: None, region: None, ask: false, seat_ask: &mut ask })
            .book2
            .event
            .is_none());
        w.heard_relay(&dfo_net::relay::Event::Clock(5.0));
        for me in [(200.0, 150.0), (-40.0, 300.0)] {
            let r = NetRows::default().with_timers(
                &mut w,
                1000.0,
                Some(me),
                TimersHeld { stars: None, region: None, ask: false, seat_ask: &mut ask },
            );
            let e = r.book2.event.expect("a source online");
            assert_eq!(e["now"], serde_json::json!(1005.0));
            assert_eq!(e["pixel"], serde_json::json!({ "x": me.0, "y": me.1 }));
            assert_eq!(e["seatsOpen"], Value::Bool(false));
            assert!(e["raids"].is_null() && e["sd"].is_null());
        }
    }

    // pkg-winrows-timers
    #[test]
    fn the_seats_week_and_a_gate_s_fall_reach_the_board() {
        let mut w = NetWorld::default();
        w.heard_relay(&dfo_net::relay::Event::Clock(0.0));
        let list = dfo_net::account_routes::account_seats_list().unwrap();
        let ans = serde_json::json!({ "ok": true, "data": { "seats": [{ "key": 7, "battle": null }], "zero": 2900 } });
        assert!(w.seats.heard(&list, &ans, 0.0));
        w.social.picture.acct = Some("me".into());
        let day = dfo_events::gate::law::gate_at(1.0e6, 0.0).day;
        let fell = serde_json::json!({ "k": "fell", "d": day, "at": 9.0e5, "top": ["Hero"], "n": 1 });
        assert!(w.gate.heard("onGate", &[fell], 0.0));
        let mut ask = dfo_rulesx::timers_source::SeatAsk::default();
        // the Timers window's read asks the list; the board's does not
        let t = TimersHeld { stars: None, region: Some(17.0), ask: true, seat_ask: &mut ask };
        let r = NetRows::default().with_timers(&mut w, 1.0e6, Some((1210.0, -40.0)), t);
        assert_eq!(ask.last, 1.0e6, "the seat list is asked");
        let e = r.book2.event.clone().expect("a source");
        assert_eq!(e["seatsOpen"], Value::Bool(true));
        assert_eq!(e["zero"], serde_json::json!(2900));
        assert_eq!(e["seats"][0]["key"], serde_json::json!(7));
        assert!(e["elite"].is_null(), "no call held");
        assert_eq!(e["gate"]["fellAt"]["at"], serde_json::json!(9.0e5));
        assert_eq!(e["region"], serde_json::json!("Daggerfall"));
        let lines = r.event_lines();
        assert_eq!(lines.len(), 1, "the fall said once");
        assert!(lines[0].text.contains("in the wilds"));
        let t = TimersHeld { stars: None, region: None, ask: false, seat_ask: &mut ask };
        assert!(NetRows::default().with_timers(&mut w, 1.0e6, None, t).event_lines.is_empty());
    }

    #[test]
    fn sign_in_line_reads_as_it_stands() {
        let mut w = NetWorld::new();
        assert_eq!(NetRows::of(&mut w, None, false, None).with_realm(&mut w).sign_in_line(), None);
        w.sign_in_line = Some(None);
        assert_eq!(NetRows::of(&mut w, None, false, None).with_realm(&mut w).sign_in_line(), Some(0));
        w.sign_in_line = Some(Some(7));
        assert_eq!(NetRows::of(&mut w, None, false, None).with_realm(&mut w).sign_in_line(), Some(7));
    }

    #[test]
    fn locked_pieces_are_told_once_and_named_off_the_pack() {
        let mut w = NetWorld::new();
        let uid = "0123456789abcdef";
        let entity = json!({"items": [{"name": "Silver Ring", "uid": uid, "rarityTier": "rare", "tier": "rare"}]});
        w.pieces_locked = Some(vec![uid.into(), "fedcba9876543210".into()]);
        let r = NetRows::of(&mut w, None, false, None).with_entity(Some(entity.clone())).with_realm(&mut w);
        let (names, unfound) = r.pieces_locked().unwrap();
        assert_eq!(names.len() + unfound, 2);
        // the same set again: nothing fresh
        w.pieces_locked = Some(vec![uid.into(), "fedcba9876543210".into()]);
        let r = NetRows::of(&mut w, None, false, None).with_entity(Some(entity)).with_realm(&mut w);
        assert_eq!(r.pieces_locked(), None);
    }

    #[test]
    fn trade_hold_is_said_when_it_moves() {
        let mut w = NetWorld::new();
        assert_eq!(NetRows::of(&mut w, None, false, None).with_realm(&mut w).trade_held(), None);
        w.trade_held = Some("staff".into());
        let said = NetRows::of(&mut w, None, false, None).with_realm(&mut w).trade_held().unwrap();
        assert!(said.starts_with("The realm's staff"));
        assert_eq!(NetRows::of(&mut w, None, false, None).with_realm(&mut w).trade_held(), None);
        w.trade_held = Some("law".into());
        w.trade_held_why = Some(json!({"code": "until", "until": 0}));
        let said = NetRows::of(&mut w, None, false, None).with_realm(&mut w).trade_held().unwrap();
        assert!(said.contains("until January 1, 12:00 AM"), "{said}");
        w.trade_held = None;
        w.trade_held_why = None;
        let said = NetRows::of(&mut w, None, false, None).with_realm(&mut w).trade_held().unwrap();
        assert_eq!(said, TRADE_OPEN_NOTICE);
    }
}

// pkg-winrows-wsbook2
/// The town book's rows this frame (crate::online::town_book).
#[derive(Clone, Default)]
pub struct Book2Rows {
    pub reg: Option<std::sync::Arc<crate::online::town_book::Registry>>,
    pub panel: Vec<(f64, Vec<String>)>,
    pub unseen: Vec<(u32, u32)>,
    pub market: bool,
    pub seats: Option<Vec<Value>>,
    pub patrons: Vec<(i64, Vec<Value>)>,
    pub now_ms: f64,
    pub event: Option<Value>,
}

impl std::fmt::Debug for Book2Rows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Book2Rows").field("panel", &self.panel).field("market", &self.market).finish()
    }
}

/// townEconHost.js's host over the registry and the account's answers.
impl super::town_econ::EconRows for NetRows {
    fn online(&self) -> bool {
        true
    }
    fn town_of(&self, id: u32) -> Option<dfo_rulesm::town_econ::TownRow> {
        self.book2.reg.as_ref()?.row(id)
    }
    fn now_ms(&self) -> f64 {
        self.book2.now_ms
    }
    fn seats(&self) -> Option<Vec<Value>> {
        self.book2.seats.clone()
    }
    fn patrons_in(&self, region: f64) -> Vec<Value> {
        self.book2.patrons.iter().find(|(r, _)| *r as f64 == region).map(|(_, p)| p.clone()).unwrap_or_default()
    }
    fn map_at(&self, px: i32, py: i32) -> Option<f64> {
        self.book2.reg.as_ref()?.at(px, py).map(|t| f64::from(t.map_id))
    }
}

impl NetRows {
    /// The town book's rows: the registry, the town panel's lines (townEcon.js panelLinesAt) and board count for
    /// the town stood in, the market's switch, the event board's source and the drive words due.
    pub fn with_towns(
        mut self,
        book: &mut crate::online::world_book::WorldBook,
        arena2: Option<&std::path::Path>,
        wall_ms: f64,
    ) -> Self {
        let tb = &mut book.towns;
        if tb.reg.is_none() {
            tb.reg = arena2.and_then(crate::online::town_book::Registry::read);
        }
        tb.hear(&self.answers);
        self.book2.reg = tb.reg.clone();
        self.book2.now_ms = wall_ms;
        self.book2.market = tb.market_open(true);
        self.book2.seats = tb.seats.clone();
        self.book2.patrons = tb.patrons.iter().map(|(k, v)| (*k, v.clone())).collect();
        // the event board's source is with_timers' (pkg-winrows-rulesx)
        if let Some(t) = self.town.clone() {
            let lines = tb.econ.panel_lines_at(&self, t.map_id);
            self.book2.panel = vec![(t.map_id, lines)];
            self.book2.unseen = vec![(t.map_id as u32, tb.unseen(t.map_id as u32))];
        }
        let town = self.town.as_ref().map(|t| {
            let region = book_region(t, tb.reg.as_deref());
            (t.map_id as u32, t.name.clone(), region, f64::from(t.px), f64::from(t.py))
        });
        let words = tb.drive(
            arena2,
            self.entity.as_ref(),
            self.stands,
            town.as_ref().map(|(m, n, r, x, y)| (*m, n.as_str(), r.as_str(), *x, *y)),
        );
        self.drive.extend(words);
        // knightlyGifts.js claimHouse, once the order's hold is answered ok (orderHouseHost.js holdGrantedHouse)
        let held = self
            .answers
            .iter()
            .any(|a| a.screen == "orderHouse" && a.verb == "hold" && a.reply.get("ok") == Some(&Value::Bool(true)));
        if held {
            if let Some(m) = self.entity.as_ref().and_then(crate::online::town_book::owed_house) {
                self.drive.push(super::feed::DriveWord::ClaimHouse(m));
            }
        }
        self
    }
}

fn book_region(t: &TownHere, reg: Option<&crate::online::town_book::Registry>) -> String {
    reg.and_then(|r| r.town(t.map_id as u32))
        .and_then(|x| dfo_assets::maps::REGION_NAMES.get(x.region).copied())
        .unwrap_or("")
        .to_string()
}

// pkg-winrows-spawnsrc
impl NetRows {
    /// The open zone's drive words (online/wild_book.rs): the halls' day, a hall entered, a spawn's pixel built.
    pub fn with_wild(
        mut self,
        book: &mut crate::online::wild_book::WildBook,
        arena2: Option<&std::path::Path>,
        me: Option<(f64, f64)>,
        wall_ms: f64,
    ) -> Self {
        self.drive.extend(book.drive(arena2, me, wall_ms));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_world_is_online_with_nothing_heard() {
        let mut w = NetWorld::new();
        let r = NetRows::of(&mut w, None, false, None);
        assert!(r.online());
        assert_eq!(r.party(), None);
        assert!(r.near().is_empty() && r.park_yeets().is_empty() && !r.character_stands());
        assert_eq!(r.session(), None);
        assert_eq!(r.town_here(), None);
    }

    #[test]
    fn near_session_and_yeets_are_read() {
        let mut w = NetWorld::new();
        w.near = vec![("p1".into(), [1.0, 2.0, 3.0])];
        w.heard_relay(&dfo_net::relay::Event::Feature {
            on: "onParkYeet",
            args: vec![json!("cell:0:0"), json!({ "k": "w", "at": 5 })],
        });
        let s = SessionOf { url: "ws://127.0.0.1:1", room: Some("cell:0:0"), terminal: false, superseded: true };
        let r = NetRows::of(&mut w, Some(s), true, Some((1.0, 2.0)));
        assert_eq!(r.near(), vec![Near { acct: "p1".into(), feet: Some([1.0, 2.0, 3.0]) }]);
        assert_eq!(r.park_yeets(), vec![json!({ "k": "w", "at": 5 })]);
        let sess = r.session().unwrap();
        assert!(sess.superseded && sess.room == "cell:0:0");
        assert!(r.character_stands());
        assert!(r.host_words().is_empty());
        w.heard_relay(&dfo_net::relay::Event::Feature { on: "onTraveller", args: vec![json!({ "id": "p2" })] });
        let words = NetRows::of(&mut w, None, false, None).host_words();
        assert!(matches!(&words[..], [HostWord::ChaseFrame { from, .. }] if from == "p2"));
        // taken: the next frame hears none
        assert!(NetRows::of(&mut w, None, false, None).park_yeets().is_empty());
    }

    #[test]
    fn town_rows_and_answers_are_read() {
        let mut w = NetWorld::new();
        let ask = dfo_intent::UiAsk { screen: "mentor".into(), verb: "word".into(), args: vec![] };
        w.answers.sent("/v1/x", &ask);
        w.answers.heard("/v1/x", &json!({ "ok": true }));
        let t = TownHere { map_id: 9.0, location_type: 0, name: "T".into(), px: 3, py: 4, capital: None };
        let r = NetRows::of(&mut w, None, false, Some((3.0, 4.0))).with_town(Some(t));
        assert_eq!(r.answers().len(), 1);
        assert_eq!(r.answers()[0].reply, json!({ "ok": true }));
        assert_eq!(r.town_name(9.0).as_deref(), Some("T"));
        assert_eq!(r.town_name(8.0), None);
        assert_eq!(r.econ_town(), Some((9.0, 0.0, 3, 4)));
        assert!(town_at(None, None, None).is_none());
    }

    #[test]
    fn entity_rows_are_read() {
        let mut w = NetWorld::new();
        let e = json!({ "chargenDone": true, "items": [{ "a": 1 }], "bagItems": [{ "b": 2 }], "gold": 5 });
        let r = NetRows::of(&mut w, None, false, None).with_entity(Some(e));
        assert_eq!(r.legacy_carried().len(), 2);
        let le = r.legacy_entity().unwrap();
        assert_eq!(le["chargenDone"], json!(true));
        assert!(le.get("gold").is_none());
        assert!(NetRows::of(&mut w, None, false, None).legacy_carried().is_empty());
    }

    // pkg-winrows-econroute
    #[test]
    fn the_legacy_and_econ_rows_read_the_frame() {
        let mut r = NetRows::default();
        assert_eq!(r.legacy_here(), None);
        r.legacy.pixel = Some((3, 4));
        r.legacy.town = Some(json!({ "region": "R", "loc": "T", "mapId": 9 }));
        r.entity = Some(json!({ "gold": 120 }));
        let h = r.legacy_here().unwrap();
        assert_eq!((h["pixel"]["x"].clone(), h["loc"].clone(), h["mapId"].clone()), (json!(3), json!("T"), json!(9)));
        assert_eq!(r.legacy_gold(), Some(120.0));
        assert_eq!(r.econ_place(9.0), None, "no registry read");
        r.econ_me = Some("a1".into());
        assert_eq!(r.econ_me().as_deref(), Some("a1"));
    }
}

// pkg-winrows-leftovers
impl NetRows {
    /// The host words the account's answers say: vendorHost.js openHomeVendorWindow `read`'s answer (the stall's
    /// stock read).
    pub fn with_leftovers(mut self) -> Self {
        let stocked: Vec<HostWord> = self
            .answers
            .iter()
            .filter(|a| a.screen == super::vendor::SCREEN && a.verb == "stock")
            .map(|a| HostWord::VendorStocked(a.reply.clone()))
            .collect();
        self.words.extend(stocked);
        self
    }
}

// pkg-winrows-leftovers
impl NetRows {
    /// src/ui/startChoice.js `_onAnswer` -> startsHost.js `choose` then `begin(then, key)`: the page's answer begins
    /// the story, once a character, with the world's report.
    // shortcut: the world's report online is the boot's (no landing heard: `site_found`, `moved` false), so a province
    // start falls back to the Bay's as the JS does when no site is found; upgrade when the server reports the move.
    pub fn with_start_begin(mut self, begun_for: &mut Option<String>, intents: &[dfo_intent::Intent]) -> Self {
        use super::starts;
        let Some(cid) = self.entity.as_ref().and_then(|e| e.get("characterId")).map(Value::to_string) else {
            return self;
        };
        for i in intents {
            let dfo_intent::Intent::Ui(a) = i else { continue };
            let ok = matches!(a.screen.as_str(), starts::SCREEN | "startChoice")
                && matches!(a.verb.as_str(), "Press" | "Pick" | "choose" | "Answer");
            if !ok || begun_for.as_deref() == Some(cid.as_str()) {
                continue;
            }
            let arg = a.args.first().map_or("", String::as_str);
            let key = match arg.parse::<usize>() {
                Ok(n) => starts::StartsHost::default().options("").get(n).map(|o| o.key.clone()),
                Err(_) => Some(arg.to_string()),
            };
            *begun_for = Some(cid.clone());
            let world = dfo_rulesk::starts_begin::BeginWorld {
                online: true,
                classic: false,
                past_bay: false,
                site_found: false,
                moved: false,
            };
            self.drive.push(super::feed::DriveWord::StartBegin { chosen: key, param: None, world });
        }
        self
    }
}

#[cfg(test)]
mod leftovers_tests {
    use super::*;

    #[test]
    fn a_stock_answer_is_the_vendor_host_s_word() {
        let mut r = NetRows::default();
        r.answers.push(Answer {
            screen: "vendor".into(),
            verb: "stock".into(),
            args: vec![],
            reply: serde_json::json!({ "ok": true }),
        });
        let r = r.with_leftovers();
        assert!(matches!(r.words.last(), Some(HostWord::VendorStocked(_))));
    }

    #[test]
    fn the_start_s_answer_begins_the_story_once() {
        use dfo_intent::{Intent, UiAsk};
        let pick = Intent::Ui(UiAsk { screen: "startChoice".into(), verb: "Pick".into(), args: vec!["0".into()] });
        let mut begun = None;
        let r = NetRows { entity: Some(serde_json::json!({ "characterId": "c1" })), ..Default::default() };
        let r = r.with_start_begin(&mut begun, std::slice::from_ref(&pick));
        assert!(matches!(r.drive.last(), Some(super::super::feed::DriveWord::StartBegin { chosen: Some(_), .. })));
        let r = r.with_start_begin(&mut begun, &[pick]);
        assert_eq!(r.drive.len(), 1, "begun once a character");
    }
}

// pkg-winrows-lastrows
impl NetRows {
    /// pkg-winrows-rulesx, pkg-winrows-timers: the event board's source (world.js timersSource, its law dfo-rulesx
    /// `timers_source`) on the relay's clock once it is heard, the player's pixel `me` its pixel: the Bay gate's site
    /// and its kills, the stars of the theatre stood in, my company's Elite call and the seats' week. `t.ask` is the
    /// Timers window's own read, which asks the seat list (an intent: the service answers).
    // shortcut: the serpent's site and kill, the Super dungeon, the province gates' lanes, the Elite boards' door and
    // the raids answer none (no serpent omen, sdHost or raidingParties runs online); upgrade as each is kept here.
    pub fn with_timers(mut self, world: &mut NetWorld, wall_ms: f64, me: Option<(f64, f64)>, t: TimersHeld) -> Self {
        use crate::online::timers_rows::{elite_timers, gate_fell_notice, star_lane};
        let now = world.relay_now(wall_ms);
        let pixel = me.map_or(Value::Null, |(x, y)| serde_json::json!({ "x": x, "y": y }));
        let day = dfo_events::gate::law::gate_at(now, 0.0).day;
        let gate_site = t.stars.as_deref().and_then(|s| s.gate_site(now, world.gate.fell_at(day)));
        let stars = t.stars.map(|s| {
            let book = &world.scene;
            Value::Array(s.timer_rows(now, star_lane(t.region), &|k| book.star_decided(k)))
        });
        let acct = world.social.picture.acct.clone().filter(|a| !a.is_empty());
        let open = world.seats.open.map(Value::Bool);
        let input = dfo_rulesx::timers_source::TimersIn {
            online: true,
            clock_heard: world.clock_heard(),
            now,
            pixel,
            gate_site: gate_site.clone(),
            stars,
            elite: elite_timers(world.scene.eg_state(), acct.as_deref(), now),
            seat_open: open,
            seats: world.seats.list.clone(),
            zero: world.seats.zero.map(Value::from),
            region: t.region.and_then(|r| dfo_assets::maps::REGION_NAMES.get(r as usize)).map(|n| n.to_string()),
            ..Default::default()
        };
        // travelPorts.js hasPortFor's members' Harbours, off the same seats' list
        let guild = world.seats.guild.as_ref().and_then(|g| g.get("id")).and_then(Value::as_str);
        let open_list = (world.seats.open == Some(true)).then_some(world.seats.list.as_ref()).flatten();
        self.harbour.seat_ports = std::sync::Arc::new(crate::online::harbour_rows::seat_ports(open_list, guild));
        let mut asked = false;
        let src = dfo_rulesx::timers_source::timers_source(
            &input,
            t.ask,
            t.seat_ask,
            || asked = true,
            |_| Value::Null,
            now - wall_ms,
        );
        if asked {
            world.seats.ask_list(wall_ms);
        }
        // the kills' days the board's TimerHost reads (gateLink.js fellAt), carried in the source
        self.book2.event = src.map(|mut v| {
            if let Some(f) = world.gate.fell_at(day) {
                v["gate"]["fellAt"] = serde_json::json!({ "day": day, "at": f });
            }
            v
        });
        // shortcut: a fall is said near the day's current site alone (gateOmen.siteOf of an older day is not kept).
        for (d, f) in world.gate.take_falls() {
            self.event_lines.push(gate_fell_notice(d, &f, gate_site.as_ref(), wall_ms));
        }
        self
    }

    /// pkg-winrows-rulesx: the frame's rows with Arena's places bake for the port towns past the Bay.
    pub fn with_harbour(mut self, bake: Option<&'static dfo_scene::places::PlacesBake>) -> Self {
        self.harbour.bake = bake;
        self
    }

    /// The frame's rows with the remains' feet and the census's towns.
    pub fn with_remains(mut self, feet: Vec<(Value, [f64; 3])>, census: Vec<dfo_society::lw_census::LwTown>) -> Self {
        self.feet = feet;
        self.census = census;
        self
    }
}

// pkg-worldhosts-passes
#[cfg(test)]
mod slice_tests {
    use super::*;

    #[test]
    fn a_town_past_the_bay_and_a_capitals_slice_read_off_the_places_bake() {
        // TAMRIEL-WIDE: Skyrim's Dawnstar and Solitude, past the Bay's edge
        let text = r#"{ "version": 1,
            "capitals": [ null, { "key": "solitude", "px": 1900, "py": 250, "slices": [[1900, 250, 230, 0]] } ],
            "arena": [ { "bx": 2000, "by": 300, "province": "Skyrim", "provinceIndex": 1, "id": 4, "kind": "town",
                "name": "Dawnstar", "port": true, "climate": 230, "look": 0 } ],
            "country": [] }"#;
        let bake = dfo_scene::places::PlacesBake::from_json(text).expect("a bake");
        let at = |px, py| dfo_intent::Place::Exterior { px, py, region: String::new(), location: String::new() };
        let t = town_of(None, &at(2000, 300), (2000, 300), Some(&bake)).expect("Dawnstar stands");
        assert_eq!((t.name.as_str(), t.location_type, t.capital.is_none()), ("Dawnstar", 1, true));
        let stood = dfo_rulesg::past_bay_rows::StoodPlace {
            name: "Dawnstar".into(),
            bx: 2000.0,
            by: 300.0,
            kind: "town".into(),
            port: true,
            pinned: false,
            province_index: 1.0,
            id: 4.0,
        };
        assert_eq!(t.map_id, f64::from(dfo_rulesg::past_bay_rows::arena_place_id(&stood)));
        let c = town_of(None, &at(1900, 250), (1900, 250), Some(&bake)).expect("Solitude stands");
        assert_eq!(c.capital, Some((1, "Solitude".to_string(), 1900, 250)));
        assert_eq!(c.map_id, f64::from(dfo_rulesg::past_bay_rows::capital_place_id(1.0, 0.0)), "its centre slice");
        assert!(town_of(None, &at(1950, 280), (1950, 280), Some(&bake)).is_none(), "the wilds between");
    }

    #[test]
    fn the_imperial_slices_are_named_as_the_js_names_them() {
        let got: Vec<String> =
            [0, 100, 250, 300, 311, 312, 330, 400, 624].into_iter().map(imperial_slice_name).collect();
        let want = [
            "Rumare Shore",
            "Rumare Shore",
            "Lake Rumare",
            "Lake Rumare",
            "Palace District",
            "Imperial City",
            "Talos Plaza District",
            "Rumare Shore",
            "Rumare Shore",
        ];
        assert_eq!(got, want, "imperialCity.js imperialSliceName");
    }
}
// pkg-worldhosts-passes end

// pkg-winrows-pastbay
#[cfg(test)]
mod pastbay_tests {
    use super::*;

    #[test]
    fn a_town_past_the_bay_is_a_town_here() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Ok(bake) = dfo_scene::places::PlacesBake::load_default() else { return };
        let p = bake.arena.iter().find(|p| p.kind == "town" && !dfo_terrain::in_bay(p.bx, p.by)).unwrap();
        let place = dfo_intent::Place::Exterior { px: p.bx, py: p.by, region: String::new(), location: String::new() };
        let t = town_at(Some(&a), Some(&place), crate::places::places_bake()).expect("a town past the Bay");
        assert_eq!((t.name.as_str(), t.map_id), (p.name.as_str(), f64::from(dfo_scene::places::arena_place_id(p))));
        assert!(t.capital.is_none());
        // a capital's slice names its capital and centre
        if let Some(pin) = bake.capitals.iter().flatten().next() {
            let place =
                dfo_intent::Place::Exterior { px: pin.px, py: pin.py, region: String::new(), location: String::new() };
            let t = town_at(Some(&a), Some(&place), crate::places::places_bake()).expect("a capital");
            assert_eq!(t.capital.map(|c| (c.2, c.3)), Some((pin.px, pin.py)));
        }
    }
}
