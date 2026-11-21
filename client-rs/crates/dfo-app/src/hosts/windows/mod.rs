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
#[allow(dead_code)]
pub mod door_token;
#[allow(dead_code)]
pub mod enchant;
#[allow(dead_code)]
pub mod ether;
pub mod event_board;
pub mod feed;
#[allow(dead_code)]
pub mod fleet;
pub mod foe_traits;
pub mod harbour;
pub mod homes_boot;
pub mod lockpick;
// pkg-winrows-legacy
pub mod legacy;
pub mod market_pieces;
pub mod mentor;
pub mod order_house;
pub mod portal_book;
#[allow(dead_code)]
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
#[allow(dead_code)]
pub mod town_panel;
#[allow(dead_code)]
pub mod town_walk;
#[allow(dead_code)]
pub mod travel_fare;
pub mod vendor;
#[allow(dead_code)]
pub mod warden;
pub mod zone_halls;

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
}

impl WinOut {
    fn take(&mut self, mut o: WinOut) {
        self.says.append(&mut o.says);
        self.intents.append(&mut o.intents);
        self.opens.append(&mut o.opens);
        self.boxes.append(&mut o.boxes);
        self.lock = o.lock.or(self.lock.take());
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
    #[allow(dead_code)]
    pub fleet: fleet::FleetHost,
    pub craft_writ: craft_writ::CraftWritHost,
    pub portal_book: portal_book::PortalBookHost,
    pub captain: captain::CaptainPage,
    #[allow(dead_code)]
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
    pub warden: warden::WagonWarden,
    #[allow(dead_code)]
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
}

impl WindowHosts {
    pub fn new() -> WindowHosts {
        WindowHosts::default()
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
        for a in rows.answers() {
            out.take(self.answer(&a));
        }
        // pkg-winrows-step
        out.take(self.step_events(rows));
        // pkg-winrows-callers
        out.take(self.lockpick.frame(f.now_ms));
        // pkg-winrows-legacy
        out.take(self.legacy.frame(rows));
        for i in intents {
            if let Intent::Ui(a) = i {
                out.take(self.press(a, f, rows));
            }
        }
        self.last = out;
        &self.last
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
            (captain::SCREEN, "openStars") => self.captain.open_stars(),
            (potion::SCREEN, "Mix") => {
                let gold = f.player.map_or(0.0, |p| p.gold as f64);
                let mixed = rows.potion_mix();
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
            (harbour::SCREEN, "Near") => {
                self.harbour.near((num(0) as i32, num(1) as i32), &|x, y| rows.port_towns(x, y));
                WinOut::default()
            }
            // pkg-winrows-legacy
            (legacy::SUCCESSION, v @ ("Choose" | "End")) => self.legacy.press(v, arg(0)),
            // pkg-winrows-legacy2
            (legacy::SCREEN, v @ ("Rest" | "Wed" | "WedName" | "Mantle")) => self.legacy.press(v, arg(0)),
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
                out.take(self.town_econ.witness(rows.online(), map, ty, px, py).unwrap_or_default());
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
        press(&mut h, &Rows(Vec::new()), harbour::SCREEN, "Near", &["4", "5"]);
        assert_eq!(h.harbour.near((4, 5), &|_, _| Vec::new())[0].id, "4:5", "read once, kept");
        assert!(press(&mut h, &NoRows, craft_writ::SCREEN, "Deliver", &["w1"]).says.is_empty(), "no writ held");
        assert!(press(&mut h, &NoRows, lockpick::SCREEN, "Leave", &[]).intents.is_empty(), "no lock picked");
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

    #[test]
    fn a_start_pressed_is_chosen() {
        let mut h = WindowHosts::new();
        let key = h.starts.options("")[0].key.clone();
        let out = press(&mut h, &NoRows, "startChoice", "Pick", &["0"]);
        assert_eq!(out.intents, vec![ask(starts::SCREEN, "choose", &[&key])]);
        let out = press(&mut h, &NoRows, starts::SCREEN, "choose", &[&key]);
        assert_eq!(out.intents.len(), 1);
    }
}
