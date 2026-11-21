//! The seam to the window (`dfo-intent`): [`NetWorld`] takes the window's [`Intent`]s and keeps the [`WorldView`] it
//! draws from, filled from what the sessions heard. Intents are requests only: movement and looking become the
//! motor's input (which the game server replays and corrects), and every act (attack, use, cast, rest...) is queued
//! for the game layer to ask the server about. Nothing here decides an outcome.

use crate::chat_log::{local_line_heard, ChatLog, Said, CHAT_SAY_RANGE};
use crate::gs::MotorReport;
use crate::gs_hosts::vitals::Vitals;
use crate::hud_events::{self, AcquireWatch};
use crate::relay;
use crate::sky::Sky;
use crate::social_book::{relay_supports_party_lead, SocialBook};
use crate::ui::{self, UiBooks, UiRoute};
use dfo_intent::{Event, Intent, Mobile, MoveKeys, Place, Player, UiAsk, WorldSource, WorldView};
use dfo_items::Item;
use dfo_loot::rarity::Ladder;
use dfo_wire::gs::pure::MotorInput;
use serde_json::Value;

/// A world source fed by the sessions.
#[derive(Debug, Default)]
pub struct NetWorld {
    view: WorldView,
    keys: MoveKeys,
    yaw: f64,
    pitch: f64,
    jump: bool,
    crouch: bool,
    acts: Vec<Intent>,
    events: Vec<Event>,
    sky: Sky,
    player: Option<Player>,
    door: Option<String>,
    // pkg-winrows-realmrows: the Roll's lease, standing and memberships are the netrows3 fields below (one set, typed)
    /// The sentence's days a court's answer told, shown at the prison door (courtActs.js `answered`'s `d`).
    pub prison_days: Option<i64>,
    /// The boot's place in the sign-in line (realmHomeHost.js:onLine): `Some(None)` in line with no place told.
    pub sign_in_line: Option<Option<i64>>,
    /// The locked pieces' keys a landed checkpoint named (realmSaves.js:onLockedKeys).
    pub pieces_locked: Option<Vec<String>>,
    /// The trade hold a checkpoint told (realmSaves.js:onTradeHeld), and its `tradeHeldWhy`.
    pub trade_held: Option<String>,
    pub trade_held_why: Option<Value>,
    /// The travel map's circles ([`NetWorld::set_map_marks`]), kept across sheets as the door is.
    marks: Vec<dfo_intent::MapMark>,
    watch: AcquireWatch,
    /// The rows the DFO windows were shown, which a press's route reads.
    pub books: UiBooks,
    /// The post box's last answer (`/v1/post/box`, src/net/serverPost.js look) and how many were heard.
    pub post_box: Option<serde_json::Value>,
    pub post_heard: u64,
    /// The pieces read this sitting (`/v1/post/read` answers' `data.post`), by id.
    pub post_read: Vec<serde_json::Value>,
    /// A claim's answer (`/v1/post/claim`), for the game layer that asked it under the home's lend.
    pub post_claimed: Option<serde_json::Value>,
    /// The season window's boards (src/scenes/seasonBookHost.js): each row's `{ state, data }`, by row id.
    pub season_boards: serde_json::Map<String, serde_json::Value>,
    /// The wall instant the boards were last asked (asked at a window's opening, no oftener than a minute).
    season_asked: Option<f64>,
    /// The trade panels' heard rows (market read, breach word). // pkg-panels-trade
    pub trade: ui::inbound_trade::TradeInbound, // pkg-panels-trade
    /// The chat's book: the chat window's state (`Feed::chat`).
    pub chat: ChatLog,
    /// The hub's social picture: the friends and party panel's and the party HUD's state (`Feed::social`,
    /// `Feed::party`, through [`SocialBook::view`]).
    pub social: SocialBook,
    /// The letterbox (`src/net/mail.js` MailBox): the Letters tab's state (`Feed::mail`, through
    /// [`crate::social_book::mail_view`]). The game layer sends its looks and hands their answers to it.
    pub mail: dfo_economy::mail::MailBox,
    /// The bodies the host can place (`peersNear`: each peer's id and feet in the scene's frame) and the player's
    /// feet (`player.feetAt()`), which the game layer sets each frame: a Local line is kept only within earshot.
    pub near: Vec<(String, [f64; 3])>,
    pub here: Option<[f64; 3]>,
    /// The pickup feed's silver cards (`src/ui/haulCards.js`): their source and balance, which `Event::Pickup` cannot carry.
    hauls: Vec<dfo_ui_social::pickup::PickupEntry>,
    /// The last wall instant the driver gave ([`NetWorld::tick_sky`]), ms.
    wall: f64,
    /// The world frame's relay words: the Starfall's ledgers and holds, the Rocket's stage, the Elite Breach
    /// ([`crate::scene_feed`]).
    pub scene: crate::scene_feed::SceneBook,
    /// The staff message box (`src/net/staffMessages.js`): the world's OK box ([`NetWorld::ask_box`]). Its requests go
    /// out through [`NetWorld::take_account_asks`] and come back through [`NetWorld::heard_account`]; its Staff tab
    /// copies land in [`NetWorld::chat`].
    pub staff: crate::pane_feed::StaffBox,
    /// The peer menu's and the profile card's rows (ui/inbound_open.rs). // pkg-panels-open
    pub open: ui::inbound_open::OpenBook, // pkg-panels-open
    /// A signed-in account session stands (`storedSession`): the staff box asks the service only then.
    pub signed_in: bool,
    /// The foes other clients own, as their frames tell them ([`crate::foe_feed`]).
    pub foes: crate::foe_feed::FoeBook,
    /// The Gate's fight as its words left it ([`crate::gate_feed`]): the floor with the app's marks is
    /// `gate.floor(relay_now, mark_at)`.
    pub gate: crate::gate_feed::GateBook,
    /// The siege's fighters, the Dwarven Dragon's fight and the camps ([`crate::section_feed`]). The game layer sets
    /// `sections.me` (this page's id) and asks `sections.dragon(relay_now, site, far)` with the dragon's site.
    pub sections: crate::section_feed::SectionBook,
    /// A party mate's revealed automap rows for the dungeon the player stands in (`onAmap` through src/systems/automap/automap.js
    /// mergePartyAutomap), for the live dungeon's record.
    amap: std::collections::BTreeSet<String>,
    /// The cell's grave rows heard since the last take (`ow` `gr`, src/scenes/searchPartyHost.js `heard`):
    /// `[px, py, n, minute, acct, name]` each ([`NetWorld::take_graves`]).
    graves: Vec<serde_json::Value>,
    /// The room's Hold'em frames heard (src/scenes/world.js online.onHoldem), for the card table host
    /// ([`NetWorld::take_holdem`]).
    holdem: Vec<serde_json::Value>,
    /// The room this page joined (`online.room`) and the halos' rooms it holds across the seam (`inRoom`)
    /// ([`NetWorld::set_room`]).
    room: Option<String>,
    halos: Vec<String>,
    /// The dungeon the player stands in: its place key, which an act names (src/scenes/dungeonContext.js `_locationKey`), and its
    /// automap record's key (src/systems/automap/automap.js `liveDungeonAutomapKey`) ([`NetWorld::set_dungeon`]).
    dungeon_key: Option<String>,
    automap_key: Option<String>,
    /// The orders a safety answer carried (`data.order`: a mute's, a ban's), for every room to carry.
    orders: Vec<String>,
    /// The account read's data (`readAccount`), as the shop and the Aurum read it.
    account_read: Option<serde_json::Value>,
    /// The game server's events past the room guard since the last frame ([`NetWorld::heard_gs`]).
    gs: Vec<crate::gs::GsEvent>,
    /// The approved POIs (`src/poi/poiFeed.js`): the game layer runs [`crate::poi_feed::pump`] on it once a frame and
    /// the POI host reads its rows (`WorldSource::poi_rows`).
    pub poi: crate::poi_feed::PoiBook,
    /// The profession book's ground the gathering host stands from ([`crate::prof_ground`]): the game layer sets
    /// `prof.character` and `prof.account`, hands it the stood pixels and dungeon, sends `prof.take_asks(now)` and hands
    /// each answer to `prof.heard`.
    pub prof: crate::prof_ground::ProfGround,
    /// pkg-worldhosts: the grants the relay signed for my asks (`onGrant`'s `ok` answers' `gr`, src/net/online.js:4103),
    /// the Colossus proofs heard (`hearMaulProof`, src/net/maulProof.js) and the relay's version word, for the
    /// combat list's social hosts to drain (src/scenes/grantHost.js, src/scenes/seasonHost.js).
    pub grants_signed: Vec<serde_json::Value>,
    pub maul_proofs: Vec<serde_json::Value>,
    pub relay_v: Option<String>,
    // pkg-winrows-netrows
    /// The window hosts' relay words no other book keeps ([`crate::win_feed`]).
    pub win: crate::win_feed::WinFeed,
    /// pkg-worldhosts: the seats' list and my guild (src/scenes/seatHallHost.js deps), read through the account asks.
    pub seats: crate::seat_feed::SeatFeed,
    /// The outdoor scene hosts' relay words since the last frame ([`SCENE3_WORDS`], oldest first): the game layer
    /// takes them with [`NetWorld::take_scene3_words`] and hands each to its host.
    scene3_words: Vec<(&'static str, Vec<serde_json::Value>)>,
    /// pkg-dungeon-arena: the arena words heard in the room I stand in (a floor's), for the bout's mirror.
    arena_words: Vec<Value>,
    // pkg-winrows-netrows2: the window presses waiting on the service, and their answers
    pub answers: crate::win_answers::WinAnswers,
    pub acct: crate::ui::inbound_acct::AcctBook, // pkg-panels-acct
    /// pkg-dungeon-windows: the arena online's client half (scenes/arena/arenaOnline.js).
    pub arena: crate::ui::arena_gate::ArenaBook,
    /// The relay's words the app's scene hosts hear themselves ([`HOST_WORDS`], each with its args), in order, until
    /// the app drains them once a frame.
    pub host_words: Vec<(&'static str, Vec<serde_json::Value>)>,
    /// The service's answers to the scene hosts' asks ([`ui::hosts::HOST_ANSWERS`]): each ask's route, its body and the
    /// answer, in order, until the app drains them ([`NetWorld::take_host_answers`]).
    host_answers: Vec<(&'static str, serde_json::Value, serde_json::Value)>,
    /// pkg-worldhosts-passes: the Marks book's answers (route, request body, answer), until the app drains them.
    pub marks_answers: Vec<(&'static str, serde_json::Value, serde_json::Value)>,
    // pkg-winrows-netrows3: the Roll's tracker (npcRollTracker.js), its lease and its words for the windows
    pub roll: crate::roll_tracker::RollTracker,
    pub roll_lease: Option<String>,
    pub roll_events: Vec<crate::roll_tracker::RollEvent>,
    // pkg-winrows-wsscene: the scene's wire words for the windows (region welcome travellers, foes' trait wires)
    pub scene_words: crate::scene_words::SceneWords,
    /// The twenty-two as the character holds them (`read()`), None before its store stands; the Roll's word lands here.
    pub roll_values: Option<crate::roll_tracker::Reps>,
    pub roll_members: Option<Vec<crate::roll_tracker::Member>>,
    // pkg-winrows-realmrows: what the window rows already told of the realm's holds (realmSaves.js lockedKeys, the
    // hold's last moved state `(reason, until)`), so each is said once as its hook fires
    pub pieces_told: Vec<String>,
    pub trade_told: Option<(Option<String>, Option<i64>)>,
}

/// The relay words the outdoor scene hosts read (src/scenes/world.js `online.onWildRef`, `onWildRoom`, `onSerpent`, `onRaid`).
pub const SCENE3_WORDS: [&str; 4] = ["onWildRef", "onWildRoom", "onSerpent", "onRaid"];

/// How many words are kept for a game layer that has not taken them (a frame never hears this many).
const SCENE3_WORDS_KEPT: usize = 256;

/// The relay's words handed on to the app's scene hosts as heard: the dungeon room's Delve word (`online.onDelve`),
/// the hub's Hollow record (`link.onSd`), the realm's hall, fight and receipt words, and a party mate's pose
/// (`link.onParty`, whose kept kills the quest machine counts).
pub const HOST_WORDS: [&str; 6] = ["onDelve", "onSd", "onSdHall", "onSdFight", "onSdReceipt", "onParty"];
/// The words kept for a driver that never drains them: the oldest go first.
const HOST_WORDS_MAX: usize = 256;

fn axis(plus: bool, minus: bool) -> f64 {
    f64::from(u8::from(plus)) - f64::from(u8::from(minus))
}

impl NetWorld {
    /// Nothing heard yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The motor's input for this tick: the keys as `src/player/moveAxes.js` reads them without acceleration.
    // shortcut: no MovementAcceleration ramp (src/player/moveAxes.js update); port it with the motor when that setting is wired
    pub fn motor_input(&self) -> MotorInput {
        let k = &self.keys;
        let forward = axis(k.forward, k.back);
        MotorInput {
            forward,
            strafe: axis(k.right, k.left),
            run: k.run,
            back: forward < 0.0,
            jump: self.jump,
            up: k.up,
            down: k.down,
            crouch: self.crouch,
            sneak: k.sneak,
            ..MotorInput::default()
        }
    }

    /// Where the player looks: yaw and pitch, radians, for the motor and the game server's frame.
    pub fn look(&self) -> (f64, f64) {
        (self.yaw, self.pitch)
    }

    /// The acts asked since the last call, oldest first: requests for the game layer to put to the server.
    pub fn take_acts(&mut self) -> Vec<Intent> {
        // noticeWindow.js act: the board read afresh after an act that went well // pkg-panels-open
        if std::mem::take(&mut self.open.reread) {
            let read = UiAsk { screen: "notice".into(), verb: "Tab".into(), args: vec!["Notices".into()] };
            self.acts.push(Intent::Ui(read)); // pkg-panels-open
        }
        std::mem::take(&mut self.acts)
    }

    /// The motor stood the body here (the game server's fix included).
    pub fn heard_motor(&mut self, m: &MotorReport) {
        self.view.pose.eye = m.pos.map(|c| c as f32);
    }

    /// The server's vitals.
    pub fn heard_vitals(&mut self, v: &Vitals) {
        // a pool the entity lacks is NaN: the HUD shows it empty
        let n = |x: f64| if x.is_finite() { x as f32 } else { 0.0 };
        let pair = |c: f64, m: f64| (n(c), n(m));
        self.view.hud.health = pair(v.health, v.max_health);
        self.view.hud.fatigue = pair(v.fatigue, v.max_fatigue);
        self.view.hud.magicka = pair(v.magicka, v.max_magicka);
    }

    /// Where the game put the player (from the room it joined).
    pub fn set_place(&mut self, place: Option<Place>) {
        self.view.place = place;
    }

    /// The player is at the place on world pixel `(px, py)` (anywhere in Tamriel, negative west and north of the
    /// Bay): outside it, or inside its dungeon of MAPS type `dungeon`. The pixel is the key; `names` (region,
    /// location) are for display and come from the Bay's own tables where it has them, else they stay empty.
    pub fn set_world_place(&mut self, px: i32, py: i32, dungeon: Option<u8>, names: Option<(String, String)>) {
        let (region, location) = names.unwrap_or_default();
        self.view.place = Some(match dungeon {
            Some(kind) => Place::Dungeon { px, py, kind, region, location },
            None => Place::Exterior { px, py, region, location },
        });
    }

    /// The mobiles the game shows, as the foe stream placed them.
    pub fn set_mobiles(&mut self, mobiles: Vec<Mobile>) {
        self.view.mobiles = mobiles;
    }

    /// The world's clock, minutes into the day.
    pub fn set_minute(&mut self, minute: u16) {
        self.view.minute = minute % 1440;
    }

    /// The MAPS climate (223..232) at the player's pixel, as the client's map reads it (`maps.getClimateIndex`).
    pub fn set_climate(&mut self, climate: Option<u16>) {
        self.view.climate = climate;
    }

    /// The travel map is open (or closed).
    pub fn set_overworld(&mut self, open: bool) {
        self.view.overworld = open;
    }

    /// The lit light in the player's hand by its item template (None: no light): `src/systems/playerTorch.js` torchRange, the
    /// template's capacityOrTarget.
    pub fn set_light(&mut self, book: &dfo_items::TemplateBook, template: Option<f64>) {
        let range = book.of(template).and_then(|t| t.capacity_or_target).unwrap_or(0.0);
        self.view.torch = if range.is_finite() && range > 0.0 { range as f32 } else { 0.0 };
    }

    /// The sky at wall instant `wall_ms` (the driver's `Date.now()`): the hour, the season, the weather and the sky's
    /// pick, off the shared clock through the relay's offset. Call it once a frame.
    pub fn tick_sky(&mut self, wall_ms: f64) {
        // a clock that is not a number would stamp the day as NaN, and no day would roll after it
        if !wall_ms.is_finite() {
            return;
        }
        self.wall = wall_ms;
        self.chat.set_now(wall_ms);
        self.staff.tick(self.signed_in, wall_ms);
        self.staff_copies();
        let now = self.sky.at(wall_ms, self.view.climate);
        self.view.minute = now.minute;
        self.view.season = now.season;
        self.view.winter = Some(now.season == 3);
        self.view.weather = now.weather.to_string();
        self.view.weather_style = Some(now.style);
    }

    /// The sky's clock at the last [`NetWorld::tick_sky`]: the relay's ms (`Date.now() + _sharedOffsetMs`, the gates'
    /// and the shared clock's) and the storms' approach (weatherSim `currentWindApproach`, 0 while the sky runs its
    /// classic lane only).
    /// The wall clock the last tick read, ms. // pkg-dungeon-windows
    pub fn wall_ms(&self) -> f64 {
        self.wall
    }

    pub fn sky_clock(&self) -> (f64, f64) {
        (self.sky.relay_now(self.wall), self.sky.wind_approach())
    }

    /// The sky's classic minutes at the last [`NetWorld::tick_sky`] (world.js skyMinutes).
    pub fn sky_minutes(&self) -> f64 {
        self.sky.minutes_at(self.wall)
    }

    // pkg-winrows-timers
    /// Whether the relay's clock has been heard (world.js `_sharedClockHeard`): before it every relay moment would
    /// count on this machine's clock.
    pub fn clock_heard(&self) -> bool {
        self.sky.clock_heard()
    }

    /// The relay's clock at the local wall instant `wall_ms` (`Date.now() + _sharedOffsetMs`).
    pub fn relay_now(&self, wall_ms: f64) -> f64 {
        self.sky.relay_now(wall_ms)
    }

    /// The sky's clock held `offset_ms` off the wall, as a relay's clock word sets it: a local run's own hour.
    pub fn hold_clock(&mut self, offset_ms: f64) {
        self.sky.heard_clock(offset_ms);
    }

    /// A chat line heard on one of the chat links (the world's, the region's, a channel's) at local clock `now`, ms:
    /// kept on `tab`, and a bubble over somebody else.
    pub fn heard_chat(&mut self, tab: &str, line: &serde_json::Value, now: f64) {
        self.chat.set_now(now);
        self.events.extend(hud_events::said_of(&hud_events::chat_line(line)));
        self.chat.push(tab, &Said::of_relay(line), false);
    }

    /// The player's sheet as the game holds it; the open door and the map's circles stay on it, and each item's
    /// picture is drawn for the player's body ([`crate::item_icons::fill_icons`]).
    /// The transport mode the motor rides in (`WorldView::transport`).
    pub fn set_transport(&mut self, mode: &str) {
        mode.clone_into(&mut self.view.transport);
    }

    pub fn set_player(&mut self, player: Option<Player>) {
        let rows = self.player.as_ref().map(|p| p.door_rows.clone()).unwrap_or_default();
        self.player = player.map(|mut p| {
            // the rows the client read for the open door stay while it stands
            if p.door_rows.is_empty() && self.door.is_some() {
                p.door_rows = rows;
            }
            p.door = self.door.clone();
            p.prison_days = self.prison_days;
            p.map_marks = self.marks.clone();
            crate::item_icons::fill_icons(&mut p);
            p
        });
    }

    /// The player's sheet, for the windows a press opens on the client's side (a room's person's popup, talk and
    /// trade staging); None before a character is entered.
    pub fn player_mut(&mut self) -> Option<&mut Player> {
        self.player.as_mut()
    }

    /// The DFO window the world opened at a door the player used (its `--screen` name), or None when it closed.
    /// A line for the HUD's message stack.
    pub fn notice(&mut self, text: &str) {
        self.events.push(Event::Notice(text.into()));
    }

    pub fn set_door(&mut self, door: Option<String>) {
        if let Some(p) = self.player.as_mut() {
            if door.is_none() {
                p.door_rows.clear();
            }
            p.door = door.clone();
            p.prison_days = self.prison_days;
        }
        self.door = door;
    }

    /// The world's bounty marks and the revenant lairs heard of, as the JS hands the maps them
    /// ([`crate::window_fields::map_marks`]) over the box of the sheet shown (src/ui/heldMap.js _marksBox: the Bay's own
    /// sheet, [`crate::window_fields::BAY_SHEET`], or the continent's frame past the Bay): the travel map's circles.
    pub fn set_map_marks(
        &mut self,
        bounties: &[serde_json::Value],
        revenants: &[serde_json::Value],
        sheet: crate::window_fields::MarksBox,
    ) {
        self.marks = crate::window_fields::map_marks(bounties, revenants, sheet);
        if let Some(p) = self.player.as_mut() {
            p.map_marks = self.marks.clone();
        }
    }

    /// The request a DFO window's press makes (`ui::route`), read against the rows the window was shown. `links`: the
    /// relay rooms this page holds now, whose peers a line menu's TP reads (src/scenes/chatSafetyHost.js `allLinks`).
    pub fn route_ui(&mut self, ask: &UiAsk, links: &[&relay::RelaySession]) -> UiRoute {
        if ask.screen == "chatSafety" {
            let a = ui::args::Args::new(&ask.args);
            return match crate::chat_safety::route(&ask.verb, &a, &self.chat, self.signed_in, links) {
                Ok(r) => r,
                // `sayActive`: the host's own word on the front tab, and nothing leaves
                Err(text) => {
                    let said = Said { text, system: true, ..Said::default() };
                    let front = dfo_ui_social::chat::ChatState::active(&self.chat);
                    self.chat.push(&front, &said, false);
                    UiRoute::Window
                }
            };
        }
        // the staff box's one button is its OK (src/ui/staffMessageBox.js: only that button closes it): the OK-only box says
        // `OK`, an older one `Yes`; a No, or any other word, is another box's
        if ask.screen == "askbox"
            && matches!(ask.verb.as_str(), "OK" | "Yes")
            && self.staff.ok(self.signed_in, self.wall)
        {
            self.staff_copies();
            return UiRoute::Local("staffMessages.js onOk: the OK said through NetWorld::take_account_asks");
        }
        if let Some(r) = self.acct.press(ask) {
            return r; // pkg-panels-acct
        }
        if let Some(r) = self.open.route(ask) {
            return r; // pkg-panels-open
        }
        if ask.screen == "broker" && ask.verb == "Open" {
            self.open.want_door(Some("broker")); // pkg-panels-trade: world.js openBroker
            return UiRoute::Window; // pkg-panels-trade
        }
        if let Some(r) = self.trade.route_spire(ask, self.wall) {
            for l in std::mem::take(&mut self.trade.said) {
                self.events.push(Event::Notice(l)); // pkg-panels-trade
            }
            return r; // pkg-panels-trade
        }
        if let Some(r) = self.trade.route_bounty(ask) {
            return r; // pkg-panels-trade
        }
        if ask.screen == "pause" && ask.verb == "Season" && ask.args.first().map(String::as_str) == Some("Open") {
            self.ask_season_boards();
            return UiRoute::Window;
        }
        if ask.screen == "arena" {
            // pkg-dungeon-windows: arenaOnline.js act, the hall's and a private session's presses
            let hall = matches!(
                ask.verb.as_str(),
                "queue" | "casual" | "unqueue" | "accept" | "decline" | "spectate" | "watch"
            );
            if !hall && !ask.verb.starts_with("priv") {
                return ui::arena_gate::route(&ask.verb);
            }
            let me = links.first();
            let c = ui::arena_gate::Ctx {
                here: me.and_then(|l| l.room.as_deref()),
                open: me.is_some_and(|l| l.status == relay::Status::Open),
                signed_in: self.signed_in,
                guest: false,
                level: self.player.as_ref().map_or(1, |p| i64::from(p.level)),
                now: self.wall,
            };
            return self.arena.press(&ask.verb, &ask.args, &c);
        }
        // pkg-winrows-netrows2: a press sent to the service waits for its answer
        let route = ui::route(ask, &mut self.books);
        if let UiRoute::Account(a) = &route {
            self.answers.sent(&a.path, ask);
        }
        route
    }

    /// The cell's grave rows heard since the last take, oldest first (the search party's `heard`).
    pub fn take_holdem(&mut self) -> Vec<serde_json::Value> {
        std::mem::take(&mut self.holdem)
    }

    pub fn take_graves(&mut self) -> Vec<serde_json::Value> {
        std::mem::take(&mut self.graves)
    }

    /// The account read's data, once answered.
    pub fn account_read(&self) -> Option<&serde_json::Value> {
        self.account_read.as_ref()
    }

    /// A trade panel's press that is a realm act (ui/lend_trade.rs): its account request, `Some(None)` when it cannot be
    /// asked, None for another press. // pkg-panels-trade
    pub fn trade_realm_act(&mut self, ask: &dfo_intent::UiAsk) -> Option<Option<ui::Ask>> {
        ui::lend_trade::realm_act(ask, &mut self.books.social, self.trade.vendors.as_ref())
        // pkg-panels-trade
    }

    /// A line the trade panels' hosts say (bountyHost.js deps.say), as a HUD notice. // pkg-panels-trade
    pub fn trade_said(&mut self, line: String) {
        self.events.push(Event::Notice(line)); // pkg-panels-trade
    }

    /// The account requests the net thread owes the service now, oldest first (the staff box's ask and its OKs, which
    /// src/net/staffMessages.js sends at once, no press needed): send each, and hand its answer to [`NetWorld::heard_account`].
    pub fn take_account_asks(&mut self) -> Vec<ui::Ask> {
        let mut asks = self.staff.take_asks();
        // pkg-worldhosts: the seat hall's reads, once signed in
        if self.signed_in {
            asks.extend(self.seats.take_asks(self.wall, self.prof.character.as_deref()));
        }
        // pkg-panels-trade, then pkg-panels-acct
        asks.extend(self.trade.take_asks());
        asks.append(&mut self.acct.take_asks());
        // pkg-winrows-netrows3: the Roll's poll (npcRollTracker.js tick), at most one out
        let character = self.books.social.character.clone();
        if let Some(a) = self.roll.tick(
            self.wall,
            character.as_deref(),
            self.roll_lease.as_deref(),
            self.roll_values.as_ref(),
            self.roll_members.as_deref(),
        ) {
            asks.push(a);
        }
        asks.extend(self.open.decor_again(&self.acct, self.wall)); // pkg-panels-open
        asks.append(&mut self.arena.take_asks()); // pkg-dungeon-windows
        asks
    }

    /// seasonBookHost.js read({ opening }): the boards asked as the window opens, at most once a minute, and only for
    /// someone signed in; each row reads "asking" until its answer lands.
    fn ask_season_boards(&mut self) {
        const FRESH_MS: f64 = 60_000.0;
        if !self.signed_in || self.season_asked.is_some_and(|t| self.wall - t < FRESH_MS) {
            return;
        }
        self.season_asked = Some(self.wall);
        let ar = crate::account_routes::account_arena_board;
        let asks = [
            ("arena", ar()),
            ("spire", crate::account_routes::account_eg_board()),
            ("iliac", crate::account_routes::account_iliac_board()),
            ("gambit", crate::account_routes::account_gambit_board()),
        ];
        for (row, a) in asks {
            if let Ok(a) = a {
                self.season_boards.insert(row.into(), serde_json::json!({ "state": "asking" }));
                self.trade.asks.push(a);
            }
        }
    }

    /// A season board's answer kept under its row; an `/v1/eg/board` answer is the breach's too, so it is not taken.
    fn heard_season(&mut self, path: &str, answer: &serde_json::Value) -> bool {
        let row = match path {
            "/v1/arena/board" => "arena",
            "/v1/eg/board" => "spire",
            "/v1/iliac/board" => "iliac",
            "/v1/gambit/board" => "gambit",
            _ => return false,
        };
        if !self.season_boards.contains_key(row) {
            return false;
        }
        let ok = answer.get("ok") == Some(&serde_json::Value::Bool(true));
        let state = if ok { "ok" } else { "failed" };
        let data = answer.get("data").cloned().unwrap_or(serde_json::Value::Null);
        self.season_boards.insert(row.into(), serde_json::json!({ "state": state, "data": data }));
        row != "spire"
    }

    /// src/net/serverPost.js: the box's look and a piece's read, kept for the post window; the route's books learn the
    /// heads (a gift still waiting is never thrown) and the pieces read (opened once a sitting).
    fn heard_post(&mut self, path: &str, answer: &serde_json::Value) -> bool {
        let data = answer.get("data").unwrap_or(answer);
        match path {
            "/v1/post/box" => {
                let e = &mut self.books.enh;
                e.post_looking = false;
                let heads = data.get("post").and_then(|p| p.as_array()).map(Vec::as_slice).unwrap_or(&[]);
                e.post = heads
                    .iter()
                    .filter_map(|h| {
                        Some(ui::enh::PostHead {
                            id: h.get("id")?.as_str()?.to_string(),
                            item: h.get("item").is_some_and(|i| !i.is_null()),
                            claimed: h.get("claimed") == Some(&serde_json::Value::Bool(true)),
                        })
                    })
                    .collect();
                self.post_box = Some(answer.clone());
                self.post_heard += 1;
                true
            }
            "/v1/post/claim" => {
                self.post_claimed = Some(answer.clone());
                true
            }
            "/v1/post/read" => {
                if let Some(p) = data.get("post").filter(|p| p.get("id").is_some()) {
                    let id = p.get("id").cloned();
                    self.books.enh.post_opened.extend(id.as_ref().and_then(|i| i.as_str()).map(str::to_string));
                    self.post_read.retain(|q| q.get("id") != id.as_ref());
                    self.post_read.push(p.clone());
                    self.post_heard += 1;
                }
                true
            }
            _ => false,
        }
    }

    /// The service's answer (`call`'s `{ ok, data }`) to one of [`NetWorld::take_account_asks`]' requests: the staff
    /// box reads its messages or takes its OK, and the Staff tab gets its copies. Whether the request was one of those.
    pub fn heard_account(&mut self, ask: &ui::Ask, answer: &serde_json::Value) -> bool {
        // pkg-winrows-netrows3: the Roll's answer adopted, its values written back
        if matches!(ask.route, "rollRead" | "rollClaim") {
            let (w, ev) = self.roll.heard(answer, self.roll_lease.as_deref(), self.roll_values.as_ref(), self.wall);
            if let Some(w) = w {
                self.roll_values.get_or_insert_with(Default::default).extend(w);
            }
            self.roll_events.extend(ev);
            return true;
        }
        // pkg-worldhosts-passes: the Marks book's asks (marksBook.js refresh, sell, settle) answered to the app's book
        if matches!(ask.route, "accountMarks.balance" | "accountMarks.exchange") {
            let body = ask.body.clone().unwrap_or(serde_json::Value::Null);
            self.marks_answers.push((ask.route, body, answer.clone()));
            return true;
        }
        // pkg-worldhosts-passes end
        // pkg-winrows-netrows2: a window's press answered goes back to its window
        let pressed = self.answers.heard(&ask.path, answer);
        if ui::hosts::HOST_ANSWERS.contains(&ask.route) {
            self.books.hosts.heard_realm(answer);
            if self.host_answers.len() >= HOST_WORDS_MAX {
                self.host_answers.remove(0);
            }
            let body = ask.body.clone().unwrap_or(serde_json::Value::Null);
            self.host_answers.push((ask.route, body, answer.clone()));
            return true;
        }
        let ok = answer.get("ok") == Some(&serde_json::Value::Bool(true));
        let data = answer.get("data").unwrap_or(&serde_json::Value::Null);
        // pkg-panels-open
        self.open.heard_account(ask.route, answer);
        if self.heard_post(&ask.path, answer) || self.heard_season(&ask.path, answer) {
            return true;
        }
        // pkg-worldhosts
        if self.seats.heard(ask, answer, self.wall) {
            return true;
        }
        // pkg-worldhosts: vendorPage.js's `mine` (marketBook.myVendors), the page's own traders laid on the player
        if ask.path == crate::acts::MY_VENDORS_PATH {
            let now = self.wall / 1000.0;
            if let Some(p) = self.player_mut() {
                let v = crate::acts::vendor_of_mine(answer, p.vendor.as_ref(), now, &|_| None);
                p.vendor = Some(v);
            }
            return true;
        }
        if self.trade.heard_account(ask, answer) {
            return true; // pkg-panels-trade
        }
        if self.arena.heard_account(ask.route, answer) {
            return true; // pkg-dungeon-windows
        }
        match ask.route {
            _ if self.acct.heard(ask, answer, self.wall) => return true, // pkg-panels-acct
            // src/scenes/chatSafetyHost.js adoptList: the block list as the service holds it now
            "safetyBlock" | "safetyUnblock" | "safetyBlocks" if ok => {
                crate::chat_safety::adopt_blocks(&mut self.chat, data);
                return true;
            }
            // `carry(order)`: a report's automatic mute, a mute's, a ban's, said in every room
            "safetyReport" | "muteAccount" | "modBan" if ok => {
                if let Some(o) = data.get("order").and_then(|o| o.as_str()).filter(|o| !o.is_empty()) {
                    self.orders.push(o.to_string());
                }
                return true;
            }
            // src/ui/accountFlow.js: the account read's cards (`shopCardOf`, `aurumCardOf` read them where shown)
            "readAccount" if ok => {
                self.account_read = Some(data.clone());
                return true;
            }
            // src/net/guild/guildBook.js _refresh: the guild window reads the character's guild (None: in none)
            "accountGuilds.mine" if ok => {
                if let Some(mut p) = self.player.take() {
                    // the shop read is the guild's own: a new read of the guild keeps the last one
                    let shop = p.guild.take().map(|g| (g.shop_error, g.shop_open, g.wares));
                    p.guild = crate::guild_view::guild_of_mine(answer);
                    if let (Some(g), Some((error, open, wares))) = (p.guild.as_mut(), shop) {
                        (g.shop_error, g.shop_open, g.wares) = (error, open, wares);
                    }
                    self.player = Some(p);
                }
            }
            // guildBook.js readShop, buyWare: the Shop page's read, and a buy's answer
            "accountGuilds.shop" | "accountGuilds.shopBuy" => {
                if let Some(g) = self.player.as_mut().and_then(|p| p.guild.as_mut()) {
                    if ask.route == "accountGuilds.shopBuy" && answer["data"].get("shop").is_none() {
                        let why = answer["error"].as_str().unwrap_or("server");
                        let said = crate::account::refusals::REFUSALS.iter().find(|(k, _)| *k == why);
                        g.foot = said.map_or(why, |(_, t)| t).to_string();
                    } else {
                        crate::guild_view::heard_shop(g, answer);
                    }
                }
            }
            _ => {}
        }
        let heard = self.staff.heard_answer(ask, answer, self.signed_in, self.wall);
        self.staff_copies();
        heard || pressed
    }

    /// The scene hosts' answers heard since the last take, oldest first: `(route, the ask's body, the answer)`.
    pub fn take_host_answers(&mut self) -> Vec<(&'static str, serde_json::Value, serde_json::Value)> {
        std::mem::take(&mut self.host_answers)
    }

    /// The realm join's answer's data (`{ id, lease, seq }`): the record's place the scene hosts' acts name.
    pub fn realm_joined(&mut self, data: &serde_json::Value) {
        self.books.hosts.joined(data);
    }

    /// A token's issued identity (src/scenes/world.js `adoptIssued`, `who` as [`crate::identity::issued_identity`] reads it):
    /// the line menus' staff rows follow the glyphs the service issued, every one held (one worn off is paint alone),
    /// and none for an identity that names none.
    pub fn adopt_issued(&mut self, who: &serde_json::Value) {
        let glyphs = who.get("glyphs").and_then(|g| g.as_array());
        self.chat.safety.glyphs = glyphs.into_iter().flatten().filter_map(|g| g.as_str()).map(str::to_string).collect();
    }

    /// src/scenes/chatSafetyHost.js `carry`, for each order the service's answers carried since the last call: sent to every
    /// room this page holds (`links`) as its kind's order (src/net/safety/safetyLaw.js orderKindOf), a staff cut first letting the
    /// minter's held token go (`forget`: [`crate::account_io::Minter::forget`]). How many rooms took each order, in
    /// order (an order of no kind is taken by none).
    pub fn carry_orders(&mut self, links: &mut [&mut relay::RelaySession], forget: &dyn Fn(), now: f64) -> Vec<usize> {
        let mut out = Vec::new();
        for order in std::mem::take(&mut self.orders) {
            let Some(kind) = crate::chat_safety::order_kind_of(&order) else {
                out.push(0);
                continue;
            };
            if kind == "staffcut" {
                forget();
            }
            let t = if kind == "mute" { "mute" } else { "ban" };
            out.push(links.iter_mut().map(|l| l.send_mod_order(t, &order, now)).filter(|sent| *sent).count());
        }
        out
    }

    /// The rows party mates revealed in dungeon `key` (src/systems/automap/automap.js mergePartyAutomap's input): the live dungeon's
    /// record takes those its model holds. None for a dungeon the player does not stand in.
    pub fn party_reveals(&self, key: &str) -> Vec<String> {
        if self.automap_key.as_deref() != Some(key) {
            return Vec::new();
        }
        self.amap.iter().cloned().collect()
    }

    /// The room this page joined (`online.room`, None outside one) and the halos' rooms it holds across the seam.
    /// A room changed, but for a step across a cell's seam, lets the other clients' foes go (src/scenes/world.js: exteriorFoes
    /// clearPuppets on `online.room !== _foesRoom`).
    pub fn set_room(&mut self, room: Option<String>, halos: Vec<String>) {
        if room != self.room {
            let cell = |r: &Option<String>| r.as_deref().is_some_and(crate::rooms::is_cell_room);
            if !(cell(&room) && cell(&self.room)) {
                self.foes.clear();
            }
            // the old room's welcome and frames not yet handed out are an old scene's
            crate::gs_feed::left_room(&mut self.gs);
            self.room = room;
        }
        self.halos = halos;
    }

    /// src/scenes/world.js's pruneOwners: the open world's peers now (`ownerIds`, every client in the cell room) - an owner
    /// gone takes its foes with it.
    pub fn prune_owners(&mut self, alive: &[&str]) {
        self.foes.prune(alive);
    }

    /// The dungeon the player stands in (None outside one): its place key (`_locationKey`, which an act's `k` must
    /// name) and its automap key (`liveDungeonAutomapKey`). Another dungeon lets the party's rows for the last go.
    pub fn set_dungeon(&mut self, place_key: Option<String>, automap_key: Option<String>) {
        if automap_key != self.automap_key {
            self.amap.clear();
        }
        self.dungeon_key = place_key;
        self.automap_key = automap_key;
    }

    /// src/scenes/exteriorFoes.js applyFoes' room test: a frame keyed (`k`) to a room other than mine and the halos' is not the
    /// world.
    fn foes_here(&self, data: &serde_json::Value) -> bool {
        match data.get("k") {
            None | Some(serde_json::Value::Null) => true,
            Some(k) => k.as_str().is_some_and(|k| self.room.as_deref() == Some(k) || self.halos.iter().any(|h| h == k)),
        }
    }

    /// The place words other handlers hear too (src/scenes/world.js online.onFoes, online.onAct): a foes frame's foes and camps
    /// past the room test, and an act's camps when it names the dungeon I stand in (src/scenes/dungeonContext.js applyActions).
    fn heard_place(&mut self, on: &str, args: &[serde_json::Value]) {
        let data = args.get(1).unwrap_or(&serde_json::Value::Null);
        let relay = self.sky.relay_now(self.wall);
        // pkg-worldhosts: src/scenes/grantHost.js's session answers and src/net/maulProof.js's proofs
        match on {
            "onGrant" => {
                let g = args.first().unwrap_or(&serde_json::Value::Null);
                if let Some(gr) =
                    g.get("gr").filter(|gr| gr.is_object() && g.get("k").and_then(|k| k.as_str()) == Some("ok"))
                {
                    self.grants_signed.push(gr.clone());
                }
            }
            "hearMaulProof" => self.maul_proofs.extend(args.first().cloned()),
            _ => {}
        }
        match on {
            "onFoes" if self.foes_here(data) => {
                self.foes.heard(on, args, self.wall / 1000.0);
                self.sections.heard(on, args, relay);
            }
            "onOwnFoes" => {
                self.foes.heard(on, args, self.wall / 1000.0);
            }
            "onAct"
                if self.dungeon_key.is_some()
                    && data.get("k").and_then(|k| k.as_str()) == self.dungeon_key.as_deref() =>
            {
                self.sections.heard(on, args, relay);
            }
            _ => {}
        }
    }

    /// The world frame's relay rows now (`now_ms` the wall clock): the scene's words, and the foes' tells on the
    /// puppets' clock (the wall's seconds), numbered for the open world while the player stands outside.
    pub fn scene_rows_at(&mut self, now_ms: f64) -> crate::scene_feed::SceneRows {
        let in_cell = matches!(self.view.place, Some(Place::Exterior { .. }));
        let relay = self.sky.relay_now(now_ms);
        crate::scene_feed::SceneRows {
            scene: self.scene.clone(),
            // shortcut: no reduced-motion setting reaches the net side; the glint is drawn at full
            foes: self.foes.tells(now_ms / 1000.0, in_cell, false),
            // each marked fighter where its word laid it; the app's own sight of them is `gate.floor`'s `mark_at`
            gate: self.gate.floor(relay, &|_| None),
            siege: self.sections.siege().to_vec(),
            // worldMinutes online: the shared clock through the relay's offset
            camps: self.sections.camps(dfo_travel::clock::shared_classic_minutes(relay)),
        }
    }

    /// What the game server session said (`GsSession::take_events`, its room `gs.room()`): a welcome or a frame of a
    /// session in another room than the page's is an old scene's and is dropped (gsShadowHost.js: `ws !== sock`).
    pub fn heard_gs(&mut self, session_room: Option<&str>, ev: crate::gs::GsEvent) {
        if crate::gs_feed::of_room(&ev, session_room, self.room.as_deref()) {
            self.gs.push(ev);
        }
    }

    /// The game server's word since the last call, drained once.
    pub fn gs_rows_now(&mut self) -> crate::gs_feed::GsRows {
        crate::gs_feed::GsRows { events: std::mem::take(&mut self.gs) }
    }

    /// The staff messages' copies on the Staff tab (`log.push(STAFF_TAB, ...)`), and the tab kept on the bar once one
    /// landed (`staffCopyShown`).
    fn staff_copies(&mut self) {
        let copies = self.staff.take_copies();
        if !copies.is_empty() {
            // src/net/staffChat.js STAFF_TAB_ROW, which the staff chat adds to the log
            self.chat.add_tab("staff", "Staff", "Only you and the game staff", true, true);
        }
        for line in copies {
            let said = Said {
                text: line.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string(),
                at: line.get("at").and_then(|a| a.as_f64()),
                system: true,
                ..Said::default()
            };
            if self.chat.push("staff", &said, false).is_some() {
                self.chat.set_shown("staff", true);
            }
        }
    }

    /// The guild window's Ranks page off the guild's view `v` (`busy`: the guild book has an act out): its rows, and
    /// the view kept for the page's saves, which read its rank count, its powers and the reader's rank.
    pub fn guild_ranks(&mut self, v: &serde_json::Value, busy: bool) -> dfo_ui_panes::cards::guild_ranks::RanksView {
        self.books.panes.guild = Some(v.clone());
        self.books.panes.guild_busy = busy;
        crate::pane_feed::ranks_view(v, busy)
    }

    /// A house's own door off the town's homes answer `home` for (`map_id`, `building`): its row, and the record kept
    /// for the door's answers, which send its ids as it holds them.
    pub fn home_door(&mut self, map_id: i64, building: i64, home: &serde_json::Value) -> crate::pane_feed::HomeDoorRow {
        self.books.panes.home = Some((map_id, building, home.clone()));
        crate::pane_feed::home_door(map_id, building, home)
    }

    /// The world's box up now (the staff message box): the drawing track's `Feed.ask_box`.
    pub fn ask_box(&self) -> Option<crate::pane_feed::AskBox> {
        self.staff.ask_box()
    }

    /// What one take moved into the pack (`quickLootTake`'s `took`): the pickup band's cards.
    pub fn heard_take(&mut self, ladder: &Ladder, moved: &[(Item, f64)]) {
        let cards = hud_events::take_pickups(ladder, moved);
        if !cards.is_empty() {
            self.events.push(Event::Pickup(cards));
        }
    }

    /// A counted claim's answer (`data`): its silver as pickup cards and, for a claim that grants honours, the new
    /// ones' popups (`keys` the claim's title and aura keys).
    pub fn heard_claim(&mut self, data: &serde_json::Value, keys: Option<(&str, &str)>) {
        let cards = hud_events::claim_pickups(data);
        if !cards.is_empty() {
            self.events.push(Event::Pickup(cards));
        }
        if let Some(keys) = keys {
            self.events.extend(hud_events::claim_honours(data, keys));
        }
    }

    /// A strike's answer as the pickup feed's silver cards: a counted claim of `kind` (`raid`, `serpent` ...) with
    /// its deed and contracts (`claimHauls`), or a find of `kind` (`corpse`, `search`, `gather` ...) (`findHaul`).
    pub fn heard_haul(&mut self, data: &serde_json::Value, kind: &str, find: bool) {
        if find {
            self.hauls.extend(crate::haul_cards::find_haul(data, kind));
        } else {
            self.hauls.extend(crate::haul_cards::claim_hauls(data, kind));
        }
    }

    /// The silver cards heard since the last take.
    pub fn take_hauls(&mut self) -> Vec<dfo_ui_social::pickup::PickupEntry> {
        std::mem::take(&mut self.hauls)
    }

    /// An honour the service granted (a questline's title, the lamp's): its popup.
    pub fn heard_honour(&mut self, aura: bool, key: &str) {
        self.events.push(Event::Honour { aura, key: key.to_string() });
    }

    /// Once a frame, the player's lists (pack, wagon, bag): a piece new in Rare or better is a loot banner.
    pub fn watch_pack(&mut self, ladder: &Ladder, lists: &mut [&mut Vec<Item>], new_pack: bool, done: bool) {
        if let Some(e) = self.watch.observe(ladder, lists, new_pack, done) {
            self.events.push(e);
        }
    }

    /// pkg-dungeon-arena: the room's arena words since the last take.
    pub fn take_arena_words(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.arena_words)
    }

    /// The outdoor scene hosts' relay words heard since the last call, oldest first: each its `on` and its args.
    pub fn take_scene3_words(&mut self) -> Vec<(&'static str, Vec<serde_json::Value>)> {
        std::mem::take(&mut self.scene3_words)
    }

    /// What the relay said: a chat line becomes a notice for the HUD and, said by somebody else, a bubble over them;
    /// its clock sets the sky's.
    pub fn heard_relay(&mut self, ev: &relay::Event) {
        self.open.heard(ev); // pkg-panels-open
                             // pkg-dungeon-windows: a word in the room I stand in (a session's state, a bout's end)
        if let relay::Event::Feature { on: "onArena", args } = ev {
            if let Some(w) = args.first() {
                let room = self.room.clone();
                self.arena.heard_room(w, room.as_deref());
                if self.arena_words.len() >= SCENE3_WORDS_KEPT {
                    self.arena_words.remove(0);
                }
                self.arena_words.push(w.clone());
            }
        }
        if let relay::Event::Feature { on, args } = ev {
            self.heard_place(on, args);
            // pkg-winrows-netrows
            self.win.heard(on, args);
            if SCENE3_WORDS.contains(on) {
                if self.scene3_words.len() >= SCENE3_WORDS_KEPT {
                    self.scene3_words.remove(0);
                }
                self.scene3_words.push((*on, args.clone()));
            }
            if HOST_WORDS.contains(on) {
                if self.host_words.len() >= HOST_WORDS_MAX {
                    self.host_words.remove(0);
                }
                self.host_words.push((*on, args.clone()));
            }
            // pkg-winrows-wsscene
            self.scene_words.foes(on, args);
        }
        // pkg-winrows-wsscene: a region room's welcome reads its travellers whole (src/net/online.js welcome `tr`)
        if let relay::Event::Welcomed { room, frame } = ev {
            self.scene_words.welcomed(room, frame, "");
        }
        match ev {
            relay::Event::Chat(line) => {
                let name = line.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if let Some(text) = line.get("text").and_then(|v| v.as_str()) {
                    let said = if name.is_empty() { text.to_string() } else { format!("{name}: {text}") };
                    self.events.push(Event::Notice(said));
                }
                self.events.extend(hud_events::said_of(&hud_events::chat_line(line)));
                // the presence room's lines are the Local tab's, those said within earshot; a party's and a guild's come
                // down the social link (`heard_chat`)
                if local_line_heard(line, &self.near, self.here, CHAT_SAY_RANGE) {
                    self.chat.push("local", &Said::of_relay(line), false);
                }
            }
            // a roll at the table is heard as a line is (src/scenes/world.js online.onRoll)
            relay::Event::Feature { on: "onRoll", args } => {
                if let Some(line) = args.first().filter(|l| local_line_heard(l, &self.near, self.here, CHAT_SAY_RANGE))
                {
                    self.chat.push("local", &Said::of_relay(line), false);
                }
            }
            relay::Event::Feature { on: "onHoldem", args } => self.holdem.extend(args.first().cloned()),
            relay::Event::Feature { on: "onStaffMessage", args } => {
                self.staff.heard(args.first().unwrap_or(&serde_json::Value::Null), self.signed_in, self.wall);
                self.staff_copies();
            }
            relay::Event::Feature { on, args } if self.scene.heard(on, args, self.wall) => {}
            // src/scenes/world.js: the court room's word (online.onGate) and the hub's (the SOCIAL_ROOM link's), no other room's
            relay::Event::Feature { on: "onGate", args } => {
                let room = args.get(1).and_then(|r| r.as_str());
                if room.is_some_and(|r| r == dfo_wire::relay::limits::SOCIAL_ROOM || self.room.as_deref() == Some(r)) {
                    self.gate.heard("onGate", args, self.sky.relay_now(self.wall));
                }
            }
            relay::Event::Feature { on: on @ ("onDragon" | "onSiege"), args } => {
                self.sections.heard(on, args, self.sky.relay_now(self.wall));
            }
            // src/scenes/world.js online.onOverworld: a cell's graves searched go to the search party (its `heard`)
            relay::Event::Feature { on: "onOverworld", args } => {
                let msg = args.first();
                if msg.and_then(|m| m.get("k")).and_then(|k| k.as_str()) == Some("gr") {
                    let rows = msg.and_then(|m| m.get("rows")).and_then(|r| r.as_array());
                    self.graves.extend(rows.into_iter().flatten().cloned());
                }
            }
            // src/scenes/world.js link.onAmap: a party mate's rows, merged only into the dungeon I stand in (mergePartyAutomap)
            relay::Event::Feature { on: on @ "onEg", args } => {
                self.trade.heard_relay(on, args, self.sky.relay_now(self.wall));
                // pkg-panels-trade
            }
            relay::Event::Feature { on: "onAmap", args } => {
                let acct = args.first().and_then(|a| a.as_str()).unwrap_or("");
                let key = args.get(2).and_then(|k| k.as_str());
                if let (true, true, Some(rows)) = (
                    self.social.picture.in_my_party(acct),
                    key.is_some() && key == self.automap_key.as_deref(),
                    args.get(3).and_then(|r| r.as_array()),
                ) {
                    self.amap.extend(rows.iter().filter_map(|r| r.as_str()).map(str::to_string));
                }
            }
            relay::Event::Feature { on, args } => {
                if self.social.heard(on, args, self.wall) {
                    // the hub's notes and refusals are system lines on the social room's tab, a party's on its own
                    for (tab, text) in self.social.take_lines("world") {
                        let said = Said { text, system: true, ..Said::default() };
                        self.chat.push(&tab, &said, false);
                    }
                    self.chat.set_shown("party", self.social.picture.party.is_some());
                }
            }
            relay::Event::Relay(v) => {
                self.social.lead_ok = relay_supports_party_lead(v);
                // pkg-worldhosts
                self.relay_v = Some(v.clone());
            }
            relay::Event::World(shared) => self.sections.room_memory(shared),
            relay::Event::Clock(offset) => {
                self.sky.heard_clock(*offset);
                self.social.picture.set_clock_offset(*offset);
            }
            _ => {}
        }
    }
}

impl WorldSource for NetWorld {
    fn tick(&mut self, _dt: f64, intents: &[Intent]) {
        // a jump or a crouch is one tick's press; the keys and the look hold until changed
        self.jump = false;
        self.crouch = false;
        for i in intents {
            match i {
                &Intent::Move(k) => self.keys = k,
                &Intent::Look { yaw, pitch } if yaw.is_finite() && pitch.is_finite() => {
                    self.yaw = f64::from(yaw);
                    self.pitch = f64::from(pitch);
                    self.view.pose.yaw = yaw;
                    self.view.pose.pitch = pitch;
                }
                Intent::Look { .. } => {}
                Intent::Jump => self.jump = true,
                Intent::Crouch => self.crouch = true,
                act => {
                    if let Intent::UseItem { item } = act {
                        self.trade.used.push(*item); // pkg-panels-trade
                    }
                    // mountRig.js onMode: the mode is set on this client; the saddle panel reads it off the view
                    if let Intent::Ui(a) = act {
                        if (a.screen.as_str(), a.verb.as_str()) == ("transport", "Mode") {
                            self.view.transport = a.args.first().cloned().unwrap_or_default();
                        }
                    }
                    self.acts.push(act.clone())
                }
            }
        }
    }

    fn view(&self) -> &WorldView {
        &self.view
    }

    fn player(&self) -> Option<&Player> {
        self.player.as_ref()
    }

    fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn scene_rows(&mut self, now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(self.scene_rows_at(now_ms)))
    }

    fn gs_rows(&mut self) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(self.gs_rows_now()))
    }

    fn poi_rows(&self) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(self.poi.rows()))
    }

    fn gather_ground(&mut self, now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(self.prof.ground(now_ms)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_grant_and_a_maul_proof_are_kept_for_the_social_hosts() {
        let mut w = NetWorld::new();
        let ok = serde_json::json!({ "k": "ok", "id": "a1", "gr": { "g": "g1", "q": "c1", "x": 5 } });
        w.heard_relay(&relay::Event::Feature { on: "onGrant", args: vec![ok] });
        w.heard_relay(&relay::Event::Feature { on: "onGrant", args: vec![serde_json::json!({ "k": "no" })] });
        w.heard_relay(&relay::Event::Feature { on: "hearMaulProof", args: vec![serde_json::json!({ "p": 1 })] });
        w.heard_relay(&relay::Event::Relay("world300".into()));
        assert_eq!(w.grants_signed.len(), 1);
        assert_eq!(w.grants_signed[0]["g"], "g1");
        assert_eq!(w.maul_proofs.len(), 1);
        assert_eq!(w.relay_v.as_deref(), Some("world300"));
    }
    use serde_json::json;

    #[test]
    fn the_scene_hosts_words_wait_for_the_app_and_others_do_not() {
        let mut w = NetWorld::new();
        w.heard_relay(&relay::Event::Feature { on: "onDelve", args: vec![json!({ "k": "st" }), json!("dg:1")] });
        w.heard_relay(&relay::Event::Feature { on: "onRoll", args: vec![json!({})] });
        assert_eq!(w.host_words, vec![("onDelve", vec![json!({ "k": "st" }), json!("dg:1")])]);
        for _ in 0..HOST_WORDS_MAX + 5 {
            w.heard_relay(&relay::Event::Feature { on: "onSd", args: vec![json!({ "s": 1 })] });
        }
        assert_eq!(w.host_words.len(), HOST_WORDS_MAX, "a driver that never drains keeps the newest");
        assert_eq!(w.host_words[0].0, "onSd");
    }

    #[test]
    fn keys_and_look_become_the_motors_input_and_acts_wait_for_the_game() {
        let mut w = NetWorld::new();
        let keys = MoveKeys { back: true, left: true, run: true, ..MoveKeys::default() };
        w.tick(
            1.0 / 60.0,
            &[
                Intent::Move(keys),
                Intent::Look { yaw: 0.5, pitch: -0.25 },
                Intent::Jump,
                Intent::Attack,
                Intent::Hotbar(3),
            ],
        );
        let m = w.motor_input();
        assert_eq!((m.forward, m.strafe, m.back, m.run, m.jump), (-1.0, -1.0, true, true, true));
        assert_eq!(w.look(), (0.5, -0.25));
        assert_eq!(w.take_acts(), vec![Intent::Attack, Intent::Hotbar(3)]);
        assert!(w.take_acts().is_empty());
        w.tick(1.0 / 60.0, &[Intent::Look { yaw: f32::NAN, pitch: 0.0 }]);
        let m = w.motor_input();
        assert_eq!((m.forward, m.jump), (-1.0, false), "keys hold, a jump is one tick");
        assert_eq!(w.view().pose.yaw, 0.5, "a look that is not a number is no look");
    }

    #[test]
    fn the_transport_windows_mode_stands_in_the_view() {
        let mut w = NetWorld::new();
        assert_eq!(w.view().transport, "", "on foot");
        let mode =
            |m: &str| Intent::Ui(UiAsk { screen: "transport".into(), verb: "Mode".into(), args: vec![m.into()] });
        w.tick(1.0 / 60.0, &[mode("Cart")]);
        assert_eq!(w.view().transport, "Cart");
        assert_eq!(w.take_acts(), vec![mode("Cart")], "the ask still goes its way");
        let other = Intent::Ui(UiAsk { screen: "bank".into(), verb: "Mode".into(), args: vec!["Horse".into()] });
        w.tick(1.0 / 60.0, &[other]);
        assert_eq!(w.view().transport, "Cart", "another window's Mode is not the transport's");
    }

    #[test]
    fn the_sky_clock_is_the_relays() {
        let mut w = NetWorld::new();
        let wall = 1.9e12;
        w.tick_sky(wall);
        assert_eq!(w.sky_clock(), (wall, 0.0), "no offset heard; the classic lane has no storms drawing near");
    }

    #[test]
    fn the_view_is_what_the_sessions_heard() {
        let mut w = NetWorld::new();
        w.heard_motor(&MotorReport {
            pos: [1.0, 2.0, 3.0],
            jumped: false,
            acc: 0.0,
            water: None,
            unmodelled: false,
            world: None,
        });
        w.heard_vitals(&Vitals {
            health: 5.0,
            max_health: 10.0,
            magicka: 1.0,
            max_magicka: 2.0,
            fatigue: 3.0,
            max_fatigue: 4.0,
        });
        w.heard_relay(&relay::Event::Chat(json!({"name": "Ada", "text": "hail"})));
        assert_eq!(w.view().pose.eye, [1.0, 2.0, 3.0]);
        assert_eq!(w.view().hud.health, (5.0, 10.0));
        assert_eq!(w.view().hud.magicka, (1.0, 2.0));
        assert_eq!(w.drain_events(), vec![Event::Notice("Ada: hail".into())]);
        // past the Bay: the pixel alone keys the place, no names needed
        w.set_world_place(-40, 1200, Some(3), None);
        assert_eq!(
            w.view().place,
            Some(Place::Dungeon { px: -40, py: 1200, kind: 3, region: String::new(), location: String::new() })
        );
        w.set_world_place(213, 340, None, Some(("Daggerfall".into(), "Daggerfall".into())));
        assert_eq!(w.view().place.as_ref().and_then(Place::pixel), Some((213, 340)));
    }

    fn press(screen: &str, verb: &str) -> UiAsk {
        UiAsk { screen: screen.into(), verb: verb.into(), args: vec![] }
    }

    #[test]
    fn a_staff_message_is_asked_at_once_shown_and_cleared_by_its_own_ok() {
        let mut w = NetWorld::new();
        w.signed_in = true;
        w.tick_sky(10_000.0);
        w.heard_relay(&relay::Event::Feature { on: "onStaffMessage", args: vec![json!("m1")] });
        // the seat hall's list is asked once signed in too; only the staff box's asks are this test's
        let asks: Vec<_> = w.take_account_asks().into_iter().filter(|a| a.path.starts_with("/v1/safety/")).collect();
        assert!(matches!(asks.as_slice(), [a] if a.path == "/v1/safety/staff-messages"), "asked with no press");
        let answer = json!({"ok": true, "data": {"messages": [{"id": "m1", "from": "Asynian", "text": "Hi"}]}});
        assert!(w.heard_account(&asks[0], &answer));
        assert!(w.ask_box().is_some(), "the box is up");
        assert_eq!(w.chat.kept("staff").len(), 1, "the Staff tab's copy");
        // another box's No, or a word no box has, leaves it up and says nothing
        assert_ne!(
            w.route_ui(&press("askbox", "No"), &[]),
            UiRoute::Local("staffMessages.js onOk: the OK said through NetWorld::take_account_asks")
        );
        w.route_ui(&press("askbox", "Close"), &[]);
        assert!(w.ask_box().is_some());
        assert!(w.take_account_asks().is_empty());
        // its own OK clears it and says so
        assert!(matches!(w.route_ui(&press("askbox", "OK"), &[]), UiRoute::Local(_)));
        assert!(w.ask_box().is_none());
        assert!(matches!(w.take_account_asks().as_slice(), [a] if a.path == "/v1/safety/staff-message-ok"));
    }

    #[test]
    fn the_scene_hosts_words_are_kept_until_taken() {
        let mut w = NetWorld::new();
        w.heard_relay(&relay::Event::Feature { on: "onWildRef", args: vec![json!({"k": "rc"})] });
        w.heard_relay(&relay::Event::Feature { on: "onWildRoom", args: vec![json!({"k": "cr"}), json!("r1")] });
        w.heard_relay(&relay::Event::Feature { on: "onArena", args: vec![json!({})] });
        let words = w.take_scene3_words();
        assert_eq!(words.iter().map(|(on, _)| *on).collect::<Vec<_>>(), ["onWildRef", "onWildRoom"]);
        assert_eq!(words[1].1[1], json!("r1"));
        assert!(w.take_scene3_words().is_empty(), "taken once");
    }

    #[test]
    fn the_panes_saves_read_the_views_the_world_built() {
        let mut w = NetWorld::new();
        w.books.social.character = Some("c1".into());
        let v = json!({"rank": 0, "ranks": ["A", "B", "C", "D", "E", "F"]});
        assert_eq!(w.guild_ranks(&v, false).names.len(), 6);
        let ask = UiAsk { screen: "guild".into(), verb: "setPowers".into(), args: vec!["withdraw=1,5".into()] };
        let UiRoute::Account(a) = w.route_ui(&ask, &[]) else { panic!("a save") };
        assert_eq!(a.body.unwrap()["powers"]["withdraw"], json!([1, 5]), "six ranks");
        w.home_door(7, 3, &json!({"giving": 9}));
        let ask = UiAsk {
            screen: "homeTransfer".into(),
            verb: "cancel".into(),
            args: vec!["7".into(), "3".into(), "9".into()],
        };
        let UiRoute::Account(a) = w.route_ui(&ask, &[]) else { panic!("a withdraw") };
        assert_eq!(a.body.unwrap()["id"], json!(9));
    }

    #[test]
    fn the_scene_hosts_asks_carry_the_records_place_and_their_answers_wait_for_the_app() {
        let mut w = NetWorld::new();
        let reclaim = UiAsk { screen: "wild".into(), verb: "reclaim".into(), args: vec!["e1".into()] };
        assert_eq!(w.route_ui(&reclaim, &[]), UiRoute::Window, "no realm session yet");
        w.realm_joined(&json!({"id": "char-14", "lease": "l-1", "seq": 3}));
        let UiRoute::Account(a) = w.route_ui(&reclaim, &[]) else { panic!("an act on the record") };
        assert_eq!(a.body.as_ref().unwrap()["realm"], json!({"id": "char-14", "lease": "l-1", "seq": 3}));
        let answer = json!({"ok": true, "data": {"item": null, "realm": {"seq": 4}}});
        assert!(w.heard_account(&a, &answer));
        assert_eq!(
            w.take_host_answers(),
            vec![(
                "accountWild.reclaim",
                json!({"r": "e1", "realm": {"id": "char-14", "lease": "l-1", "seq": 3}}),
                answer
            )]
        );
        assert!(w.take_host_answers().is_empty());
        let UiRoute::Account(a) = w.route_ui(&reclaim, &[]) else { panic!("asked again") };
        assert_eq!(a.body.unwrap()["realm"]["seq"], 4, "the record moved with the answer");
    }
}
