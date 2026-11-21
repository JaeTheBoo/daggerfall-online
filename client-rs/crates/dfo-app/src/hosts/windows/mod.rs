//! The window and town hosts (src/scenes/*Host.js that back a window or a town act), stood in the client. Each keeps
//! the JS host's state and its doors: a window's press becomes an intent ([`ask`]), the world's answer becomes the
//! line the JS said, and a window the host opens is named in [`WinOut::opens`]. The windows' drawing is the dfo-ui-*
//! crates', their rules the rules crates'. A rule nobody has ported is named in the host's [`UNPORTED`] row as the
//! JS `file:function` it lives in, and never decided here: the server decides, the client shows.
//!
//! The rows a host reads beyond the [`dfo_intent::WorldSource`] come through [`feed::WindowRows`], a reader whose
//! every method answers None (or nothing) until a source fills it.

// shortcut: the hosts marked allow(dead_code) here (and their fields below) are other items' rows and presses (the
// town, the sea, the vendor, the ether, the starts); each keeps its allow until a source feeds it and a window presses
// it.
pub mod atlas;
pub mod boot_start;
pub mod captain;
pub mod corpse;
pub mod craft_writ;
#[allow(dead_code)]
pub mod csa_map;
// pkg-winrows-reach2: door_token reached from client.rs arrive
pub mod door_token;
#[allow(dead_code)]
pub mod enchant;
#[allow(dead_code)]
pub mod ether;
pub mod event_board;
pub mod feed;
pub mod fleet;
pub mod foe_traits;
pub mod harbour;
pub mod homes_boot;
pub mod lockpick;
// pkg-winrows-locksig
pub mod lock_meet;
// pkg-winrows-decor
pub mod aim;
pub mod home_decor; // pkg-winrows-streetpress
                    // pkg-winrows-legacy
pub mod legacy;
// pkg-winrows-talk: the online talk's legacy topic rows, reached through client.rs's tick (lay, route)
pub mod market_pieces;
pub mod mentor;
pub mod talk_topics;
// pkg-winrows-towntalk2
pub mod town_talk;
// pkg-winrows-netrows
pub mod net_rows;
pub mod order_house;
pub mod portal_book;
// pkg-winrows-reach2: portal_stone reached through client.rs's tick (route) and the presses below
pub mod portal_stone;
pub mod potion;
pub mod realm_hold;
pub mod realm_home;
pub mod region_chase;
#[allow(dead_code)]
pub mod roll_notice;
#[allow(dead_code)]
pub mod spawn;
pub mod standing;
pub mod starts;
pub mod station_fee;
pub mod town_econ;
pub mod town_panel;
#[allow(dead_code)]
pub mod town_walk;
pub mod travel_fare;
// pkg-winrows-popup
pub mod trip_popup;
pub mod vendor;
#[allow(dead_code)]
pub mod warden;
pub mod zone_halls;
// pkg-winrows-chase2
pub mod timer_doors;
// pkg-winrows-chase2 end

use dfo_intent::{Intent, Player, UiAsk, WorldView};

use crate::panels::PanelId;
use feed::WindowRows;

/// A host's press on the wire: the window (`screen`), the verb and the press's own arguments, never a price or an
/// outcome (the server looks those up).
pub fn ask(screen: &str, verb: &str, args: &[&str]) -> Intent {
    Intent::Ui(UiAsk {
        screen: screen.into(),
        verb: verb.into(),
        args: args.iter().map(|a| (*a).to_string()).collect(),
    })
}

/// A keyed box a host stands over the world (the JS's `townTalk.showOverlay(new ChoiceWindow(...))`): its lines, its
/// options as (key code, label), and the host that answers a pick (`screen`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostBox {
    pub screen: &'static str,
    pub lines: Vec<String>,
    pub options: Vec<(String, String)>,
}

/// What the window hosts hand the client this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WinOut {
    /// Lines for the HUD's text (the JS's `townTalk.say`, `say`, the chat's system notice).
    pub says: Vec<String>,
    /// Requests for the world.
    pub intents: Vec<Intent>,
    /// The ported windows to open.
    pub opens: Vec<PanelId>,
    /// Keyed boxes to stand (the town's talk overlay).
    pub boxes: Vec<HostBox>,
    /// The lockpick window's door, fed before [`PanelId::Lockpick`] opens.
    pub lock: Option<Box<crate::panels::desk::LockDoor>>,
    // pkg-winrows-locksig: sounds to play (the lock's ear, src/systems/lockpick/lockpickSounds.js)
    pub cues: Vec<dfo_audio::cues::Cue>,
}

impl WinOut {
    fn take(&mut self, mut o: WinOut) {
        self.says.append(&mut o.says);
        self.intents.append(&mut o.intents);
        self.opens.append(&mut o.opens);
        self.boxes.append(&mut o.boxes);
        self.lock = o.lock.or(self.lock.take());
        // pkg-winrows-locksig
        self.cues.append(&mut o.cues);
    }
}

/// One frame as the window hosts read it.
pub struct WinFrame<'a> {
    /// The page clock, ms (the JS's `performance.now()`).
    pub now_ms: f64,
    /// The wall clock, ms (the JS's `Date.now()`).
    pub wall_ms: f64,
    pub view: &'a WorldView,
    pub player: Option<&'a Player>,
    /// A window or a screen is up (the JS's `covered()` / `blocked()`).
    pub covered: bool,
}

/// The window and town hosts of one page, made once.
#[derive(Default)]
pub struct WindowHosts {
    #[allow(dead_code)]
    pub vendor: vendor::VendorHost,
    #[allow(dead_code)]
    pub enchant: enchant::EnchantCtx,
    #[allow(dead_code)]
    pub town_econ: town_econ::TownEconHost,
    pub potion: potion::PotionDoor,
    #[allow(dead_code)]
    pub ether: ether::EtherHost,
    pub roll: roll_notice::RollNotices,
    pub standing: standing::StandingWatch,
    pub door_token: door_token::DoorToken,
    pub town_panel: town_panel::TownPanelHost,
    pub event_board: event_board::EventBoardHost,
    pub fleet: fleet::FleetHost,
    pub craft_writ: craft_writ::CraftWritHost,
    pub portal_book: portal_book::PortalBookHost,
    pub captain: captain::CaptainPage,
    pub travel_fare: travel_fare::TravelFare,
    #[allow(dead_code)]
    pub station_fee: station_fee::StationFees,
    pub mentor: mentor::MentorHost,
    pub order_house: order_house::OrderHouseHold,
    /// A unit host: its doors are its type's functions.
    #[allow(dead_code)]
    pub market_pieces: market_pieces::MarketPieces,
    pub atlas: atlas::AtlasHost,
    pub realm_hold: realm_hold::RealmHolds,
    pub realm_home: realm_home::RealmHome,
    pub homes_boot: homes_boot::HomesBoot,
    #[allow(dead_code)]
    pub town_walk: town_walk::TownWalk,
    pub portal_stone: portal_stone::PortalStoneHost,
    pub lockpick: lockpick::LockpickDoor,
    // pkg-winrows-locksig: the locked doors met and the lock's ear; `lock_plus` is the Plus skin's clips
    pub lock_meet: lock_meet::LockMeet,
    pub lock_plus: bool,
    // pkg-winrows-decor: an online home's placed pieces, for its trader
    pub home_decor: home_decor::HomeDecor,
    pub warden: warden::WagonWarden,
    // pkg-winrows-reach2: read by the start's question (StartAsk)
    pub starts: starts::StartsHost,
    #[allow(dead_code)]
    pub boot_start: boot_start::BootStart,
    #[allow(dead_code)]
    pub spawn: spawn::SpawnHosts,
    // pkg-winrows-callers
    /// The travel map's fare reads (src/scenes/travelFareHost.js `travelFareDeps`), gathered as the map opens and
    /// let go as it shuts.
    pub fare: Option<travel_fare::FareDeps>,
    /// A unit host: its doors are its type's functions.
    #[allow(dead_code)]
    pub corpse: corpse::CorpsePrefabs,
    #[allow(dead_code)]
    pub region_chase: region_chase::RegionChase,
    #[allow(dead_code)]
    pub foe_traits: foe_traits::FoeTraits,
    #[allow(dead_code)]
    pub zone_halls: zone_halls::ZoneHalls,
    pub harbour: harbour::HarbourHost,
    #[allow(dead_code)]
    pub csa_map: csa_map::CsaMap,
    /// The last frame's rows, for the draw and the tests.
    pub last: WinOut,
    // pkg-winrows-step
    /// The town the economy last witnessed (its map id), so a town walked into is witnessed once per entry.
    pub econ_witnessed: Option<f64>,
    // pkg-winrows-legacy
    pub legacy: legacy::LegacyHost,
    // pkg-winrows-towntalk
    /// The town talk's tone and gate (townTalk.js createTownTalk).
    pub town_talk: dfo_rulestalk::TownTalk,
    // pkg-winrows-towntalk2: the talk's own rows (Where is, the tone) and the town's directory they read
    pub town_talk_host: town_talk::TownTalkHost,
    pub town_talk_dir: crate::online::talk_feed::TalkDirectory,
    // pkg-winrows-reach2
    /// The start's question's rows, for the panels' feed (`feed.start_choice`) as [`crate::panels::PanelId::StartChoice`]
    /// opens.
    pub start_options: Option<Vec<dfo_ui_frame::start_choice::StartOption>>,
    /// A host asked the travel map up this frame (a Portal Stone's teleport mode); the client opens it.
    pub open_map: bool,
    // pkg-winrows-drive
    /// What the drive words stood, for the world to take: a hall's or a spawn's location, the starts' quest reads,
    /// the far start's pixel, the warden's town, the mentor and pupil as they stand.
    pub drive: Driven,
    // pkg-winrows-popup
    /// A map pick held for the travel popup (travelPopUp.js).
    pub trip: Option<trip_popup::Trip>,
    /// The shipmaster's counter where the player stands in a port town online (shipyardHost.js), for the
    /// Shipyard window's feed and its presses.
    pub yard: Option<crate::hosts::combat::sea::YardHere>,
}

// pkg-winrows-drive
/// What the driven rules answered, kept for the world to read.
#[derive(Clone, Debug, Default)]
pub struct Driven {
    pub stood: Option<serde_json::Value>,
    pub house_flags: Option<f64>,
    /// starts.rs writ, resumes_at, lair_open, restored.
    pub writ: bool,
    pub resumes: bool,
    pub lair: bool,
    pub restored: Vec<String>,
    pub begun: Option<dfo_rulesk::starts_begin::Begun>,
    pub far_px: Option<(i64, i64)>,
    pub warden_town: Option<dfo_rulesj::warden_town::WardenTown>,
    pub mentor: Option<serde_json::Value>,
    pub pupil: Option<f64>,
    /// This frame's wall clock, for the town economy's day.
    pub wall_ms: f64,
    pub arrivals_started: bool,
}

impl WindowHosts {
    pub fn new() -> WindowHosts {
        // pkg-winrows-ether: bootStartHost.js `far`: the boot's start past the Bay, from the page's words
        let mut h = WindowHosts::default();
        h.boot_start.far = boot_start::far_start_from_env();
        h
    }

    /// One frame: the hosts that watch every frame (the standing's look, the door token, the town panel, the mentor,
    /// the warden, the homes' boot, the realm's holds and home line, the portal stone's answers), then the windows'
    /// presses of this frame routed to the host that answers them.
    pub fn step(&mut self, f: &WinFrame, rows: &dyn WindowRows, intents: &[Intent]) -> &WinOut {
        let mut out = WinOut::default();
        out.take(self.standing.frame(f, rows));
        out.take(self.door_token.frame(f, rows));
        out.take(self.town_panel.frame(f, rows));
        out.take(self.mentor.frame(f, rows));
        out.take(self.warden.tick(f, rows));
        out.take(self.homes_boot.frame(rows));
        out.take(self.realm_hold.frame(rows));
        out.take(self.roll.frame(rows));
        out.take(self.realm_home.line(rows.sign_in_line()));
        out.take(self.portal_stone.frame(rows));
        self.yard = Self::yard_here(f, rows);
        for a in rows.answers() {
            out.take(self.answer(&a));
        }
        // pkg-winrows-step
        // pkg-winrows-drive
        self.drive.wall_ms = f.wall_ms;
        out.take(self.step_events(rows));
        // pkg-winrows-drive
        out.take(self.step_drive(f, rows));
        // pkg-winrows-rulesp
        for w in self.mentor.take_words() {
            if let feed::DriveWord::MentorProfile(next) = w {
                out.says.extend(mentor::apply_profile(&mut self.drive.mentor, next));
            }
        }
        // pkg-winrows-rulesp
        // pkg-winrows-callers
        out.take(self.lockpick.frame(f.now_ms));
        // pkg-winrows-legacy
        out.take(self.legacy.frame(rows));
        // pkg-winrows-rulesp: the death's moment, then the law's birth and slow tick
        out.take(self.legacy.health(f.view.hud.health.0));
        if rows.legacy_on() {
            let said = out.says.clone();
            out.take(self.legacy.law_tick(&said));
        }
        // pkg-winrows-rulesp
        for i in intents {
            if let Intent::Ui(a) = i {
                out.take(self.press(a, f, rows));
            }
        }
        // pkg-winrows-locksig: each machine answer's sound (lockpickSounds.js createLockEar cue)
        for a in std::mem::take(&mut self.lockpick.heard) {
            out.cues.extend(self.lock_meet.cue(&a, self.lock_plus));
        }
        // pkg-winrows-lockmode: a locked door's lookAtLockText outside Steal mode
        out.says.extend(std::mem::take(&mut self.lock_meet.said));
        self.last = out;
        &self.last
    }

    /// The port town on the player's pixel online, as the shipmaster's counter there (None indoors or off a port).
    fn yard_here(f: &WinFrame, rows: &dyn WindowRows) -> Option<crate::hosts::combat::sea::YardHere> {
        let save = rows.save()?;
        let (x, y) = f.view.place.as_ref().and_then(dfo_intent::Place::pixel)?;
        let town = rows.port_towns(x, y).into_iter().find(|t| (t.x, t.y) == (x, y))?;
        Some(crate::hosts::combat::sea::YardHere::online(&town.name.unwrap_or_default(), f.player, save))
    }

    /// A box's or a window's press, by its screen and verb (a window's press is its request's name, panels::req;
    /// a host's own request to the world never matches one, so none is pressed twice).
    fn press(&mut self, a: &UiAsk, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        let arg = |i: usize| a.args.get(i).map_or("", String::as_str);
        let num = |i: usize| arg(i).parse::<f64>().unwrap_or(0.0);
        let said = |s: String| WinOut { says: vec![s], ..Default::default() };
        match (a.screen.as_str(), a.verb.as_str()) {
            (portal_book::SCREEN, v) => self.portal_book.pick(v, f, rows),
            (standing::SCREEN, v) => self.standing.pick(v),
            // pkg-winrows-econroute: mentorHost.js frame's word, said on this client (the JS sends nothing; dfo-net
            // routes it Local). args: `on` / `off` / `` for the mentor's turn, then `pupil` when the pupil's turned on.
            (mentor::SCREEN, "word") => {
                let entity =
                    serde_json::json!({ "_mentor": self.drive.mentor, "_pupil": { "mentor": self.drive.pupil } });
                let w = mentor::MentorWord {
                    mentor: match arg(0) {
                        "on" => Some(true),
                        "off" => Some(false),
                        _ => None,
                    },
                    pupil: arg(1) == "pupil",
                    entity,
                };
                WinOut { says: mentor::MentorHost::said(&w), ..Default::default() }
            }
            (captain::SCREEN, "openStars") => self.captain.open_stars(),
            (fleet::SCREEN, "open") => self.fleet.open(),
            // shipyardHost.js: the shipmaster's window where a port's yard stands, and its presses
            ("shipyard", "open") if self.yard.is_some() => {
                WinOut { opens: vec![PanelId::Shipyard], ..Default::default() }
            }
            ("shipyard", "open") => said(dfo_tail::yards::shipyard::SHIPYARD_NOT_PORT.into()),
            ("shipyard", v) => match &self.yard {
                Some(y) => {
                    let (says, intents) = y.press(v, &a.args);
                    WinOut { says, intents, ..Default::default() }
                }
                None => said(dfo_tail::yards::shipyard::SHIPYARD_NOT_PORT.into()),
            },
            // fleetPage.js's presses through fleetHost.js `act`: her refusal said, else the act asked of the world
            (fleet::SCREEN, v) => match fleet::verb_of(v, &a.args) {
                Some((uid, verb, arg)) => match rows.save().and_then(|e| fleet::Ctx::of_save(e, &uid)) {
                    Some(mut c) => {
                        c.inside = matches!(f.view.place, Some(dfo_intent::Place::Interior { .. }));
                        c.at_port = f
                            .view
                            .place
                            .as_ref()
                            .and_then(dfo_intent::Place::pixel)
                            .is_some_and(|(x, y)| rows.port_towns(x, y).iter().any(|t| (t.x, t.y) == (x, y)));
                        self.fleet.act(&uid, verb, &arg, &c)
                    }
                    None => said("No such ship of yours.".into()),
                },
                None => WinOut::default(),
            },
            (potion::SCREEN, "Mix") => {
                let gold = f.player.map_or(0.0, |p| p.gold as f64);
                // pkg-winrows-drive: potions.js mixCauldron through potion::mixed_of when the window handed none
                let mixed = rows
                    .potion_mix()
                    .or_else(|| potion::mixed_of(&rows.cauldron().iter().map(|u| u.template).collect::<Vec<_>>()));
                match self.potion.brew(rows.potion_door().as_ref(), mixed.as_deref(), &rows.cauldron(), gold) {
                    potion::Brew::Classic | potion::Brew::Refused(None) => WinOut::default(),
                    potion::Brew::Said(s) | potion::Brew::Refused(Some(s)) => said(s),
                    potion::Brew::Asked(s, mut out) => {
                        out.says.insert(0, s);
                        out
                    }
                }
            }
            (lockpick::SCREEN, "Leave") => self.lockpick.close(true, true),
            // pkg-winrows-callers
            (lockpick::SCREEN, v @ ("Move" | "Aim" | "Press" | "Auto")) => self.lockpick.act(v, num(0)),
            (craft_writ::SCREEN, "Deliver") => match rows.writ(arg(0)) {
                Some((book, items, w)) => self
                    .craft_writ
                    .deliver(&book, &items, &w)
                    .unwrap_or_else(|e| said(dfo_net::account::account_refusal_text(e).into())),
                None => WinOut::default(),
            },
            (market_pieces::SCREEN, v @ ("Take" | "PutBack")) => {
                let at = if arg(1) == "home" { market_pieces::Where::Home } else { market_pieces::Where::Pack };
                match v {
                    "Take" => market_pieces::MarketPieces::take(&market_pieces::Piece {
                        index: 0,
                        at,
                        provenance: arg(0).into(),
                        name: String::new(),
                    }),
                    _ => market_pieces::MarketPieces::put_back(arg(0), at),
                }
            }
            (order_house::SCREEN, "Hold") => self.order_house.hold(num(0) as i64, num(1), num(2), arg(3)),
            (corpse::SCREEN, "Spell") => {
                let index = arg(1).parse().ok();
                let spell = serde_json::from_str(arg(3)).unwrap_or_default();
                let Some(key) = corpse::CorpsePrefabs::dungeon_key(arg(0), index, num(2) as usize) else {
                    return WinOut::default();
                };
                let hit = corpse::CorpsePrefabs::spell_hit(&spell).to_string();
                WinOut { intents: vec![ask(corpse::SCREEN, "hit", &[&key, &hit])], ..Default::default() }
            }
            // pkg-winrows-step: src/ui/startChoice.js `_onAnswer(id)` -> src/scenes/startsHost.js `choose`; the Plus
            // page's Press/Pick carry the option's index, the classic page's answer its key.
            (starts::SCREEN | "startChoice", "Press" | "Pick" | "choose" | "Answer") => {
                let key = match arg(0).parse::<usize>() {
                    Ok(i) => self.starts.options("").get(i).map(|o| o.key.clone()).unwrap_or_default(),
                    Err(_) => arg(0).to_string(),
                };
                self.starts.choose(&key)
            }
            // pkg-winrows-reach2: the window's `deps.onAnswer` (src/scenes/lockpickHost.js `answer`); the world spends
            // the pick and keeps the pack, so no local list is spent here
            (lockpick::SCREEN, v @ ("Break" | "Open")) => {
                // pkg-winrows-locksig: src/world/actionSystem.js lockpicked, the opened door's lock zeroed here
                if v == "Open" {
                    self.lock_meet.lockpicked(&self.lockpick.key());
                }
                self.lockpick.answer(&mut Vec::new(), &v.to_ascii_lowercase())
            }
            // pkg-winrows-reach2: src/scenes/portalStoneHost.js openPortalStone / standPortal
            (portal_stone::SCREEN, "Use") => {
                let (ok, out) = self.portal_stone.used(&portal_stone::here_of(f.view.place.as_ref()));
                self.open_map |= ok;
                out
            }
            (portal_stone::SCREEN, "Pick") => {
                self.portal_stone.picked(&portal_stone::here_of(f.view.place.as_ref()), num(0) as i32, num(1) as i32)
            }
            // pkg-winrows-legacy
            (legacy::SUCCESSION, v @ ("Choose" | "End")) => self.legacy.press(v, arg(0)),
            // pkg-winrows-legacy2
            (legacy::SCREEN, v @ ("Rest" | "Wed" | "WedName" | "Mantle")) => self.legacy.press(v, arg(0)),
            // pkg-winrows-econroute: legacyHost.js topicRows' row pressed in the talk (answerTopic / answerDeed for a
            // `deed:` topic). args: topic, the resident's `res` JSON, the tone's taste, the talk's ctx JSON.
            (legacy::SCREEN, "Topic") => {
                let js = |i: usize| serde_json::from_str(arg(i)).unwrap_or(serde_json::Value::Null);
                let (line, mut out) = self.legacy.answer(arg(0), &js(1), num(2), &js(3));
                if !line.is_empty() {
                    out.says.insert(0, line);
                }
                out
            }
            _ => WinOut::default(),
        }
    }

    // pkg-winrows-step
    /// The event-wired hosts (src/scenes/*Host.js hooks, one per [`feed::HostWord`]) and the town economy's witness
    /// (src/scenes/townEconHost.js `witness`, called by the world as a town is walked into).
    fn step_events(&mut self, rows: &dyn WindowRows) -> WinOut {
        use feed::HostWord as W;
        let said = |s: String| WinOut { says: vec![s], ..Default::default() };
        let mut out = WinOut::default();
        let here = rows.econ_town();
        if here.map(|t| t.0) != self.econ_witnessed {
            self.econ_witnessed = here.map(|t| t.0);
            if let Some((map, ty, px, py)) = here {
                // pkg-winrows-econroute: the town's region and location for the book's report
                self.town_econ.place = rows.econ_place(map);
                // pkg-winrows-drive: once a town day (townEconBook.js table)
                out.take(
                    self.town_econ.witness_day(rows.online(), map, ty, px, py, self.drive.wall_ms).unwrap_or_default(),
                );
            }
        }
        for w in rows.host_words() {
            out.take(match w {
                W::BootUnreached => self.boot_start.unreached(),
                W::LockMet { mut items, level, skill, agility, ask, gentle } => {
                    let p = dfo_trades::lockpick::host::Picker { items: &mut items, level, skill, agility };
                    self.lockpick.begin(&p, ask, gentle)
                }
                W::LockAnswer { mut items, answer } => self.lockpick.answer(&mut items, &answer),
                W::PieceArrived { name, home } => said(market_pieces::MarketPieces::arrived_line(&name, home)),
                W::OrderHeld { reply, lent } => WinOut {
                    says: order_house::OrderHouseHold::held(&reply, lent).into_iter().collect(),
                    ..Default::default()
                },
                W::VendorHome { vendor, own, owner } => {
                    self.vendor.open_home_vendor(rows.market_open(), &vendor, own, &owner)
                }
                W::VendorStocked(r) => {
                    self.vendor.stocked(&r);
                    WinOut::default()
                }
                W::PotionOpen => self.potion.open(),
                W::StationWork { through_home, station, fee, free_room } => {
                    self.station_fee.press(through_home, &station, fee, free_room)
                }
                W::FoeWire { key, name, wire } => self.foe_traits.read(&key, &name, &wire),
                W::LordMet { name, words } => foe_traits::FoeTraits::lord_met(&name, &words),
                W::FoeGone(key) => {
                    self.foe_traits.forget(&key);
                    WinOut::default()
                }
                W::HallsHeard { day, halls } => {
                    self.zone_halls.heard(day, halls);
                    WinOut::default()
                }
                W::ChaseFrame { from, frame, me, hidden } => {
                    self.region_chase.hear(&from, &frame, me, hidden);
                    WinOut::default()
                }
                W::ChaseRoom { list, me } => {
                    self.region_chase.room(&list, me);
                    WinOut::default()
                }
                W::TownCommand { text, region } => {
                    self.town_econ.command(&text, rows.online(), region).unwrap_or_default()
                }
            });
        }
        out
    }

    // pkg-winrows-drive
    /// The rules the JS hosts call at a moment of their own, driven by the world's [`feed::DriveWord`]s, and the
    /// mentor's and pupil's turns each frame (src/scenes/mentorHost.js `frame`).
    fn step_drive(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        use feed::DriveWord as D;
        let mut out = WinOut::default();
        for w in rows.drive_words() {
            match w {
                D::AtlasCheck { places, served, locations } => {
                    let resolve = |n: &str| served.iter().find(|s| s.eq_ignore_ascii_case(n)).cloned();
                    let peek = |p: &serde_json::Value| {
                        let id = p.get("mapId").and_then(serde_json::Value::as_f64);
                        locations
                            .iter()
                            .find(|(m, _)| Some(*m) == id)
                            .map_or(serde_json::Value::Null, |(_, l)| l.clone())
                    };
                    out.says.extend(self.atlas.check(&places, resolve, peek));
                }
                D::ClaimHouse(m) => {
                    let (flags, o) = self.order_house.claim(&m);
                    self.drive.house_flags = Some(flags);
                    out.take(o);
                }
                D::HallsPick { mask, taken, day, pool_max } => {
                    self.zone_halls.pick(&mask, &|x, y| !taken.contains(&(x, y)), day, pool_max)
                }
                D::HallStand { template, salt, px, py, place, map_id } => {
                    self.drive.stood = zone_halls::ZoneHalls::stand(&template, salt, px, py, &place, map_id)
                }
                D::SpawnAt { locations, main, salt, px, py, place } => {
                    let is_main = |l: &serde_json::Value| {
                        // spawn_templates hands the bare map id; a location row carries it under `mapId`.
                        l.as_f64()
                            .or_else(|| l.get("mapId").and_then(serde_json::Value::as_f64))
                            .is_some_and(|id| main.contains(&id))
                    };
                    self.drive.stood = spawn::SpawnHosts::clone_at(&locations, &is_main, salt, px, py, &place);
                }
                D::StartBegin { chosen, param, world } => {
                    let b = starts::begin(chosen.as_deref(), param.as_deref(), world);
                    if b.no_site_said {
                        out.says.push(starts::NO_SITE_TEXT.into());
                    }
                    out.intents.push(ask(starts::SCREEN, "begin", &[b.quest, &b.moved_into.to_string()]));
                    self.drive.begun = Some(b);
                }
                // pkg-winrows-reach2
                D::StartAsk { race } => {
                    self.start_options = Some(self.starts.options(&race));
                    out.opens.push(crate::panels::PanelId::StartChoice);
                }
                D::StartQuests { town, px, map_id, quests, story, game_start } => {
                    self.drive.writ = starts::writ(&town.0, &town.1, &quests);
                    self.drive.resumes = starts::resumes_at(px, &quests);
                    self.drive.lair = starts::lair_open(map_id, &quests);
                    let gs: Vec<&str> = game_start.iter().map(String::as_str).collect();
                    self.drive.restored = starts::restored(story.0, story.1, &quests, &gs);
                }
                D::HoldDeeds { houses, stood, layouts } => {
                    let layout_of = |m: f64| layouts.iter().find(|(k, _)| *k == m).map(|(_, l)| l.clone());
                    out.take(homes_boot::hold_deeds(&houses, &|d| stood.contains(d), &layout_of));
                }
                D::FoeMask { name, mask, leader, colossus } => {
                    out.take(foe_traits::FoeTraits::met_mask(&name, mask, leader, colossus))
                }
                D::FarPixel { places, countries, isles } => {
                    let find = |l: &[(i64, (i64, i64))], i| l.iter().find(|(k, _)| *k == i).map(|(_, p)| *p);
                    self.drive.far_px = self.boot_start.far.as_ref().and_then(|far| {
                        boot_start::far_pixel(far, places.as_deref(), |i| find(&countries, i), |i| find(&isles, i))
                    });
                    // pkg-winrows-leftovers: bootStartHost.js `reach`: no pixel past the Bay, the boot's place stands
                    if self.boot_start.far.is_some() && self.drive.far_px.is_none() {
                        out.take(self.boot_start.unreached());
                    }
                }
                D::WardenAt { built, origins, size, x, z } => {
                    let at = |px, py| origins.iter().find(|(k, _)| *k == (px, py)).map_or([0.0; 3], |(_, o)| *o);
                    self.drive.warden_town = Some(warden::warden_town_in(&built, at, size, x, z));
                }
                D::MentorProfile(next) => {
                    let lv = |v: &Option<serde_json::Value>| {
                        v.as_ref().map(|m| {
                            let n = |k| m.get(k).and_then(serde_json::Value::as_f64).unwrap_or(f64::NAN);
                            (n("level"), n("worldLevel"))
                        })
                    };
                    let turn = mentor::refresh_mentor(lv(&self.drive.mentor), lv(&next));
                    self.drive.mentor = next;
                    let me = serde_json::json!({ "_mentor": self.drive.mentor });
                    match turn {
                        Some(mentor::Turn::On) => out.says.push(dfo_sysa::mentor_text::mentor_status_text(Some(&me))),
                        Some(mentor::Turn::Off) => out.says.push(dfo_sysa::mentor_text::mentor_ended_text()),
                        _ => {}
                    }
                }
            }
        }
        // pkg-winrows-chase2: zoneHallsHost.js standOf: a hall stood today kept in the halls' index
        self.zone_halls.keep(self.drive.stood.as_ref());
        // pkg-winrows-chase2 end
        // vendorHost.js: the arrivals started once online, their timer run; townEconBook.js: the Watch's claim.
        if rows.online() && !self.drive.arrivals_started {
            self.drive.arrivals_started = true;
            self.vendor.arrivals.start();
        }
        out.take(self.vendor.arrivals_frame(f.now_ms, rows.online() && rows.market_open()));
        // pkg-winrows-econroute: the book's account and relay clock
        self.town_econ.page().me = rows.econ_me();
        self.town_econ.page().relay_now_s = rows.econ_relay_now_s();
        // pkg-winrows-econday: the book's clock is the wall's (townEconBook.js nowMs)
        self.town_econ.page().wall_ms = f.wall_ms;
        out.take(self.town_econ.claim_frame(rows.online(), f.now_ms));
        // mentorHost.js frame: refreshPupil over the near partners' levels, at my level.
        if let Some(p) = f.player {
            let levels: Vec<f64> = self.mentor.partners.iter().map(|(_, l)| *l as f64).collect();
            let (lv, turn) = mentor::refresh_pupil(self.drive.pupil, f64::from(p.level), &levels);
            self.drive.pupil = lv;
            if turn == Some(mentor::Turn::On) {
                let me = serde_json::json!({ "_pupil": { "mentor": lv } });
                out.says.extend(dfo_sysa::mentor_text::pupil_status_text(Some(&me)));
            }
        }
        out
    }

    /// The world's answer to a host's request, by its screen: the atlas's check, the mentor's word, the order
    /// house's hold.
    fn answer(&mut self, a: &feed::Answer) -> WinOut {
        let data = a.reply.get("data").cloned().unwrap_or_default();
        let says = match (a.screen.as_str(), a.verb.as_str()) {
            (atlas::SCREEN, "check") => {
                self.atlas.report = Some(data);
                self.atlas.report.as_ref().map(atlas::AtlasHost::warnings).unwrap_or_default()
            }
            (mentor::SCREEN, "word") => mentor::MentorHost::said(&mentor::MentorWord {
                mentor: data.get("mentor").and_then(serde_json::Value::as_bool),
                pupil: data.get("pupil").and_then(serde_json::Value::as_bool) == Some(true),
                entity: data.get("entity").cloned().unwrap_or_default(),
            }),
            // shortcut: whether the deed is the record's (`lent`) is the hold's caller's; the answer is read as a
            // plain hold until the realm's rows say so.
            (order_house::SCREEN, "hold") => order_house::OrderHouseHold::held(&a.reply, false).into_iter().collect(),
            // pkg-winrows-rulesp
            (town_econ::SCREEN, v @ ("econ" | "witness" | "watch")) => {
                let r = (!a.reply.is_null()).then_some(&a.reply);
                self.town_econ.book_answered(v, r);
                Vec::new()
            }
            // shortcut: the sweep's clock reads the last frame's wall time; upgrade when answers carry their frame.
            (vendor::SCREEN, "sweep") => {
                self.vendor.sweep_answered(&data, self.drive.wall_ms);
                Vec::new()
            }
            // pkg-winrows-rulesp
            _ => Vec::new(),
        };
        WinOut { says, ..Default::default() }
    }

    /// Every host's rule that waits on a port, as (host, JS `file:function`): the audit's registry, read by the tests.
    #[allow(dead_code)]
    pub fn unported() -> Vec<(&'static str, &'static str)> {
        [
            vendor::UNPORTED,
            enchant::UNPORTED,
            town_econ::UNPORTED,
            potion::UNPORTED,
            ether::UNPORTED,
            roll_notice::UNPORTED,
            standing::UNPORTED,
            door_token::UNPORTED,
            town_panel::UNPORTED,
            event_board::UNPORTED,
            fleet::UNPORTED,
            craft_writ::UNPORTED,
            portal_book::UNPORTED,
            captain::UNPORTED,
            travel_fare::UNPORTED,
            station_fee::UNPORTED,
            mentor::UNPORTED,
            order_house::UNPORTED,
            market_pieces::UNPORTED,
            atlas::UNPORTED,
            realm_hold::UNPORTED,
            realm_home::UNPORTED,
            homes_boot::UNPORTED,
            town_walk::UNPORTED,
            portal_stone::UNPORTED,
            lockpick::UNPORTED,
            warden::UNPORTED,
            starts::UNPORTED,
            boot_start::UNPORTED,
            spawn::UNPORTED,
            corpse::UNPORTED,
            region_chase::UNPORTED,
            foe_traits::UNPORTED,
            zone_halls::UNPORTED,
            harbour::UNPORTED,
            csa_map::UNPORTED,
            // pkg-winrows-legacy
            legacy::UNPORTED,
        ]
        .into_iter()
        .flatten()
        .copied()
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::feed::{Answer, NoRows};
    use super::*;
    use serde_json::json;

    fn press(h: &mut WindowHosts, rows: &dyn WindowRows, screen: &str, verb: &str, args: &[&str]) -> WinOut {
        let view = WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        h.step(&f, rows, &[ask(screen, verb, args)]).clone()
    }

    struct Rows(Vec<Answer>);
    impl WindowRows for Rows {
        fn answers(&self) -> Vec<Answer> {
            self.0.clone()
        }
        fn potion_door(&self) -> Option<potion::Door> {
            Some(potion::Door { station: false, ..Default::default() })
        }
        fn port_towns(&self, x: i32, y: i32) -> Vec<harbour::PortTown> {
            vec![harbour::PortTown { id: format!("{x}:{y}"), x, y, name: None }]
        }
    }

    #[test]
    fn each_routed_window_press_reaches_its_host() {
        let mut h = WindowHosts::new();
        assert_eq!(press(&mut h, &NoRows, "captain", "openStars", &[]).opens, vec![PanelId::Captain]);
        let away = press(&mut h, &Rows(Vec::new()), potion::SCREEN, "Mix", &[]);
        assert!(away.says[0].contains("alchemy station"), "{:?}", away.says);
        assert!(press(&mut h, &NoRows, potion::SCREEN, "Mix", &[]).says.is_empty(), "offline: the classic mix");
        let take = press(&mut h, &NoRows, market_pieces::SCREEN, "Take", &["pv1", "home"]);
        assert_eq!(take.intents, vec![ask(market_pieces::SCREEN, "take", &["pv1", "home"])]);
        let back = press(&mut h, &NoRows, market_pieces::SCREEN, "PutBack", &["pv1", "pack"]);
        assert_eq!(back.intents, vec![ask(market_pieces::SCREEN, "putBack", &["pv1", "pack"])]);
        let hold = press(&mut h, &NoRows, order_house::SCREEN, "Hold", &["3", "70", "12", "Wayrest"]);
        assert_eq!(hold.intents, vec![ask(order_house::SCREEN, "hold", &["3", "70", "12", "Wayrest"])]);
        let hit = press(&mut h, &NoRows, corpse::SCREEN, "Spell", &["dun:1", "2", "3", r#"{"sp":"ash"}"#]);
        let want = json!({ "dmg": 0, "kind": "spell", "sp": "ash", "cs": 1 }).to_string();
        assert_eq!(hit.intents, vec![ask(corpse::SCREEN, "hit", &["dun:1|2", &want])]);
        assert!(press(&mut h, &NoRows, corpse::SCREEN, "Spell", &["dun:1", "3", "3", "{}"]).intents.is_empty());
        assert!(press(&mut h, &NoRows, craft_writ::SCREEN, "Deliver", &["w1"]).says.is_empty(), "no writ held");
        assert!(press(&mut h, &NoRows, lockpick::SCREEN, "Leave", &[]).intents.is_empty(), "no lock picked");
    }

    struct Port(serde_json::Value);
    impl WindowRows for Port {
        fn save(&self) -> Option<&serde_json::Value> {
            Some(&self.0)
        }
        fn port_towns(&self, x: i32, y: i32) -> Vec<harbour::PortTown> {
            vec![harbour::PortTown { id: "p".into(), x, y, name: Some("Wayrest".into()) }]
        }
    }

    #[test]
    fn the_fleet_and_the_shipmasters_presses_reach_their_hosts() {
        let mut h = WindowHosts::new();
        let save = json!({ "modData": { "Fleet": { "ships": [{ "uid": 7, "hull": 2, "title": true }] } } });
        let view = WorldView {
            place: Some(dfo_intent::Place::Exterior {
                px: 100,
                py: 200,
                region: String::new(),
                location: String::new(),
            }),
            ..WorldView::default()
        };
        let player = Player { gold: 50, ..Player::default() };
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: Some(&player), covered: false };
        let mut go = |screen: &str, verb: &str, args: &[&str]| {
            h.step(&f, &Port(save.clone()), &[ask(screen, verb, args)]).clone()
        };
        // the Fleet page: her refusal in the JS's words, a ship not in the ledger refused, the page's door
        assert_eq!(go("fleet", "Act", &["uid=7", "verb=summon"]).says, vec!["Come Sail Away is not running."]);
        assert_eq!(go("fleet", "Rename", &["uid=9", "name=Gull"]).says, vec!["No such ship of yours."]);
        assert_eq!(
            go("fleet", "Rename", &["uid=7", "name=Gull"]).intents,
            vec![ask("fleet", "rename", &["7", "Gull"])]
        );
        assert_eq!(go("fleet", "open", &[]).opens, vec![PanelId::Fleet]);
        // the shipmaster's window at the port the player stands in
        assert_eq!(go("shipyard", "open", &[]).opens, vec![PanelId::Shipyard]);
        let buy = go("shipyard", "Buy", &["1"]);
        assert_eq!(buy.says, vec![dfo_tail::yards::shipyard::SHIPYARD_NO_SAIL.to_string()]);
        assert_eq!(go("shipyard", "Summon", &["7"]).intents, vec![ask("fleet", "Act", &["uid=7", "verb=summon"])]);
        let sell = go("shipyard", "Sell", &["7"]);
        assert_eq!(sell.intents.len() + sell.says.len(), 1, "{sell:?}");
        // off a port: the shipmaster deals at his own yard
        let mut off = WindowHosts::new();
        assert_eq!(press(&mut off, &NoRows, "shipyard", "open", &[]).says.len(), 1);
    }

    #[test]
    fn the_worlds_answers_reach_the_atlas_the_mentor_and_the_order_house() {
        let mut h = WindowHosts::new();
        let a =
            |screen: &str, verb: &str, reply| Answer { screen: screen.into(), verb: verb.into(), args: vec![], reply };
        let rows = Rows(vec![
            a(atlas::SCREEN, "check", json!({ "data": { "problems": [{ "name": "B1", "part": "rmb", "place": 7 }] } })),
            a(mentor::SCREEN, "word", json!({ "data": { "mentor": false } })),
            a(order_house::SCREEN, "hold", json!({ "ok": false, "error": "home-taken" })),
        ]);
        let out = press(&mut h, &rows, "none", "none", &[]);
        assert_eq!(out.says.len(), 3, "{:?}", out.says);
        assert!(out.says[0].starts_with("[atlas] 1 block reference"));
        assert!(h.atlas.report.is_some());
    }

    // pkg-winrows-step
    struct Words(Vec<feed::HostWord>, Option<(f64, f64, i32, i32)>);
    impl WindowRows for Words {
        fn host_words(&self) -> Vec<feed::HostWord> {
            self.0.clone()
        }
        fn econ_town(&self) -> Option<(f64, f64, i32, i32)> {
            self.1
        }
        fn online(&self) -> bool {
            true
        }
    }

    #[test]
    fn the_event_hosts_are_stepped_by_their_words() {
        use feed::HostWord as W;
        use serde_json::json;
        let mut h = WindowHosts::new();
        let rows = Words(
            vec![
                W::BootUnreached,
                W::PieceArrived { name: "Sword".into(), home: true },
                W::PotionOpen,
                W::LordMet { name: "Lord".into(), words: vec!["Wrathful".into()] },
                W::HallsHeard { day: 3.0, halls: Vec::new() },
                W::ChaseRoom { list: Vec::new(), me: None },
                W::FoeGone("f1".into()),
                W::VendorStocked(json!({})),
                W::TownCommand { text: "/town audit".into(), region: Some(1) },
                W::StationWork { through_home: false, station: "anvil".into(), fee: 5.0, free_room: None },
            ],
            None,
        );
        let out = press(&mut h, &rows, "none", "none", &[]);
        assert_eq!(out.opens, vec![PanelId::Potion], "the potion maker opened");
        assert!(out.says.len() >= 3, "boot, piece and lord said: {:?}", out.says);
        assert_eq!(h.zone_halls.day, Some(3.0));
        assert!(out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.screen == town_econ::SCREEN)), "/town sent");
    }

    #[test]
    fn a_lock_met_reaches_the_lockpick_door() {
        let mut h = WindowHosts::new();
        let ask_ = dfo_trades::lockpick::host::LockAsk {
            lock: 5.0,
            chance: 50.0,
            key: "k".into(),
            what: None,
            exterior: true,
            tail: dfo_trades::lockpick::host::Tail::Plain,
        };
        let w = feed::HostWord::LockMet {
            items: Vec::new(),
            level: 1.0,
            skill: 30.0,
            agility: 50.0,
            ask: ask_,
            gentle: false,
        };
        let out = press(&mut h, &Words(vec![w], None), "none", "none", &[]);
        assert_eq!(out.says.len(), 1, "no pick carried: {out:?}");
    }

    #[test]
    fn a_town_walked_into_is_witnessed_once() {
        let mut h = WindowHosts::new();
        let rows = Words(Vec::new(), Some((70.0, 0.0, 10, 20)));
        let first = press(&mut h, &rows, "none", "none", &[]);
        let again = press(&mut h, &rows, "none", "none", &[]);
        assert!(again.intents.is_empty(), "once per entry");
        let _ = first; // the location type decides whether it is an economy town (town_econ's own test)
    }

    // pkg-winrows-econroute
    #[test]
    fn a_mentor_word_pressed_is_said_here() {
        let mut h = WindowHosts::new();
        let out = press(&mut h, &NoRows, mentor::SCREEN, "word", &["off"]);
        assert_eq!(out.says, vec![dfo_sysa::mentor_text::mentor_ended_text()]);
        assert!(press(&mut h, &NoRows, mentor::SCREEN, "word", &[""]).says.is_empty());
    }

    #[test]
    fn a_legacy_topic_pressed_reaches_the_law() {
        let mut h = WindowHosts::new();
        // no line adopted: the law answers nothing, and the press is the host's own (no intent sent)
        let out = press(&mut h, &NoRows, legacy::SCREEN, "Topic", &["family", "{}", "0", "{}"]);
        assert!(out.intents.is_empty() && out.says.is_empty());
    }

    struct EconRows;
    impl WindowRows for EconRows {
        fn econ_town(&self) -> Option<(f64, f64, i32, i32)> {
            Some((70.0, 0.0, 10, 20))
        }
        fn econ_place(&self, map_id: f64) -> Option<(f64, f64)> {
            (map_id == 70.0).then_some((17.0, 4.0))
        }
        fn econ_me(&self) -> Option<String> {
            Some("a1".into())
        }
        fn econ_relay_now_s(&self) -> Option<f64> {
            Some(1000.0)
        }
        fn online(&self) -> bool {
            true
        }
    }

    #[test]
    fn the_town_book_is_fed_its_place_account_and_clock() {
        let mut h = WindowHosts::new();
        press(&mut h, &EconRows, "none", "none", &[]);
        assert_eq!(h.town_econ.place, Some((17.0, 4.0)));
        assert_eq!(h.town_econ.page().me.as_deref(), Some("a1"));
        assert_eq!(h.town_econ.page().relay_now_s, Some(1000.0));
    }

    #[test]
    fn a_start_pressed_is_chosen() {
        let mut h = WindowHosts::new();
        let key = h.starts.options("")[0].key.clone();
        let out = press(&mut h, &NoRows, "startChoice", "Pick", &["0"]);
        assert_eq!(out.intents, vec![ask(starts::SCREEN, "choose", &[&key])]);
        let out = press(&mut h, &NoRows, starts::SCREEN, "choose", &[&key]);
        assert_eq!(out.intents.len(), 1);
    }

    // pkg-winrows-drive
    struct Drive(Vec<feed::DriveWord>);
    impl WindowRows for Drive {
        fn drive_words(&self) -> Vec<feed::DriveWord> {
            self.0.clone()
        }
    }

    #[test]
    fn the_drive_words_reach_their_rules() {
        use feed::DriveWord as D;
        let mut h = WindowHosts::new();
        h.boot_start.far = Some(boot_start::FarStart { id: Some(12), region: "X".into(), loc: "Y".into() });
        let world = dfo_rulesk::starts_begin::BeginWorld {
            online: false,
            classic: false,
            past_bay: false,
            site_found: false,
            moved: false,
        };
        let rows = Drive(vec![
            D::AtlasCheck { places: vec![json!({ "mapId": 1 })], served: Vec::new(), locations: Vec::new() },
            D::ClaimHouse(Default::default()),
            D::HallStand { template: json!({}), salt: f64::NAN, px: 0.0, py: 0.0, place: json!({}), map_id: None },
            D::StartBegin { chosen: None, param: None, world },
            D::StartQuests {
                town: ("A".into(), "B".into()),
                px: (1.0, 2.0),
                map_id: 3,
                quests: Vec::new(),
                story: (false, 0),
                game_start: vec!["Q".into()],
            },
            D::HoldDeeds { houses: json!([]), stood: Vec::new(), layouts: Vec::new() },
            D::FoeMask { name: "Lord".into(), mask: 0.0, leader: true, colossus: false },
            D::FarPixel { places: None, countries: Vec::new(), isles: vec![(12, (12, 1))] },
            D::WardenAt { built: Vec::new(), origins: Vec::new(), size: 10.0, x: 1.0, z: 1.0 },
            D::MentorProfile(Some(json!({ "level": 5, "worldLevel": 3 }))),
        ]);
        let out = press(&mut h, &rows, "none", "none", &[]);
        assert_eq!(h.atlas.report.as_ref().unwrap()["checked"], 1);
        assert!(h.drive.house_flags.is_some());
        assert!(h.drive.stood.is_none());
        assert!(h.drive.begun.is_some());
        assert_eq!(h.drive.restored, vec!["Q".to_string()]);
        assert_eq!(h.drive.far_px, Some((12, 1)));
        assert_eq!(h.drive.warden_town, Some(dfo_rulesj::warden_town::WardenTown::Unbuilt));
        assert!(out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.verb == "claimHouse")));
        assert!(out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.verb == "begin")));
        assert!(out.says.iter().any(|s| s.starts_with("Mentoring")), "{:?}", out.says);
        // pkg-winrows-leftovers: a far start with no pixel says it and lets the start go
        h.boot_start.far = Some(boot_start::FarStart { id: Some(99), region: "X".into(), loc: "Y".into() });
        let rows = Drive(vec![D::FarPixel { places: None, countries: Vec::new(), isles: Vec::new() }]);
        let unr = press(&mut h, &rows, "none", "none", &[]);
        assert!(h.boot_start.far.is_none());
        assert!(unr.says.iter().any(|s| s == starts::NO_SITE_TEXT));
        let off = press(&mut h, &Drive(vec![D::MentorProfile(None)]), "none", "none", &[]);
        assert!(off.says.iter().any(|s| s.starts_with("Mentoring ended")), "{:?}", off.says);
    }
}
