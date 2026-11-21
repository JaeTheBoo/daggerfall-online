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
        }
    }
}

/// The town at the player's place: MAPS.BSA's row on its pixel ([`crate::places::bay_row`], the offline client's own
/// place lookup), read once per pixel. Only towns (location types 0..=7, src/scenes/townPanelHost.js
/// PANEL_TOWN_TYPES' range) are towns here.
// shortcut: capital left None (capitalCentrePixel not ported); fill it when the capitals' book is read in Rust.
pub fn town_at(arena2: Option<&std::path::Path>, place: Option<&dfo_intent::Place>) -> Option<TownHere> {
    use std::sync::Mutex;
    type Seen = Option<((i32, i32), Option<TownHere>)>;
    static LAST: Mutex<Seen> = Mutex::new(None);
    let (arena2, place) = (arena2?, place?);
    if !matches!(place, dfo_intent::Place::Exterior { .. }) {
        return None;
    }
    let px = place.pixel()?;
    let mut last = LAST.lock().ok()?;
    if let Some((at, t)) = last.as_ref() {
        if *at == px {
            return t.clone();
        }
    }
    let t = crate::places::bay_row(arena2, place).ok().flatten().and_then(|loc| {
        let e = &loc.map_table_data;
        (e.location_type <= 7).then(|| TownHere {
            map_id: f64::from(e.map_id),
            location_type: i64::from(e.location_type),
            name: loc.name.clone(),
            px: px.0,
            py: px.1,
            capital: None,
        })
    });
    *last = Some((px, t.clone()));
    t
}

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
    /// The frame's rows with the legacy host's reads.
    pub fn with_legacy(mut self, legacy: crate::online::world_book::LegacyRows) -> Self {
        self.legacy = legacy;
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
    // shortcut: only the town stood in is named (MAPS's name, no town-book renames); read every MAPS row when a
    // host asks names of towns away.
    fn town_name(&self, map_id: f64) -> Option<String> {
        self.town.as_ref().filter(|t| t.map_id == map_id).map(|t| t.name.clone())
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
        assert!(town_at(None, None).is_none());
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
}
