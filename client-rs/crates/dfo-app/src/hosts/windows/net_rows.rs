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
    // pkg-winrows-realmrows: the realm's boot line and holds (realmHomeHost.js onLine, realmHoldHost.js hooks)
    pub sign_in: Option<i64>,
    pub locked: Option<(Vec<String>, usize)>,
    pub held: Option<String>,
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
            ..Default::default() // pkg-winrows-realmrows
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

impl WindowRows for NetRows {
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

/// `itemLongName(it)` for a locked piece's notice.
// shortcut: the piece's own `name` (dfo-items naming needs the item tables); upgrade when the rows hold the namer
fn piece_name(it: &Value) -> String {
    it.get("name").and_then(Value::as_str).unwrap_or("").to_string()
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
