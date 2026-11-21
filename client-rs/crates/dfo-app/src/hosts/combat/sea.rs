//! The sea's hosts, as the world host wires them:
//!
//! - Sea Ventures (src/scenes/seaVenturesHost.js): the Aether storm's and the treasure fleet's notices, the storm said
//!   as I sail in and out, a strike on my ship; its boards and wrecks under it:
//! - the sea's season boards (src/scenes/seaSeasonHost.js) and the bounty board (src/scenes/seaBountyHost.js), read
//!   when the harbourmaster's tab is shown and again when stale, retried with backoff;
//! - the wrecks owed (src/scenes/seaWreckHost.js): a captain's and a killer's receipts carried to the service;
//! - the shipmaster's window (src/scenes/shipyardHost.js): its acts;
//! - the flags flown (src/scenes/shipFlagHost.js): which boats fly cloth this frame;
//! - boarding the ship (src/scenes/shipBoardHost.js).
//!
//! The storm's and the fleet's schedules are dfo-rulesc's (`systems::sea::events`); the boards' reads are dfo-rulesc's
//! and dfo-sea's; the flags dfo-hosts'. Each service read and each act of gold is a request: the service decides.

use dfo_arena::pvp::receipt::read_sea_wreck;
use dfo_arena::wild::ether::{ether_band_index, in_ether};
use dfo_arena::wild::text::{ether_ring_name, ether_way_word};
use dfo_hosts::sea::flags::{flags_frame, FlagBoat, FlagDraw};
use dfo_intent::Player;
use dfo_rulesc::systems::sea::events::{fleet_at, fleet_place, storm_at, storm_eye, storm_here};
use dfo_scene::naval::flag::Flag;
use dfo_sysb::naval::quays::DOCK_REFUSED;
use dfo_tail::yards::shipyard::{
    ship_buy_price, ship_spec, shipyard_short, CounterLaw, Skills, SHIPYARD_HULLS, SHIPYARD_NO_SAIL,
};
use dfo_ui_desk::shipyard::{ForSale, ShipyardModel, ShipyardState, YardPage};
use dfo_ui_world::etherchart::compass_point;
use dfo_ui_world::naval::yard::YardState;
use serde_json::Value;
use std::collections::BTreeMap;

use super::{ask, Out};

/// src/scenes/seaSeasonHost.js `SEA_SEASON_FRESH_MS` and `SEA_SEASON_RETRY_MS`.
pub const SEA_SEASON_FRESH_MS: f64 = 60_000.0;
pub const SEA_SEASON_RETRY_MS: f64 = 5_000.0;
/// src/scenes/seaBountyHost.js `SEA_BOARD_FRESH_MS` and `SEA_BOARD_READ_RETRY_MS`.
pub const SEA_BOARD_FRESH_MS: f64 = 30_000.0;
pub const SEA_BOARD_READ_RETRY_MS: f64 = 5_000.0;
/// src/scenes/seaWreckHost.js: a killer's slack, the retries, the transient refusals, the most kept.
pub const SEA_WRECK_SLACK_S: f64 = 5.0;
pub const SEA_WRECK_RETRY_MS: f64 = 15_000.0;
pub const SEA_WRECK_CAPTAIN_RETRY_MS: f64 = 2_000.0;
pub const SEA_WRECK_TRANSIENT: [&str; 8] =
    ["grace", "busy", "offline", "server", "rate", "seq", "no-signing-key", "no-gate-key"];
pub const SEA_WRECK_KEPT_MAX: usize = 16;

/// src/scenes/seaBountyHost.js `boardRetryMs`.
pub fn board_retry_ms(fails: f64) -> f64 {
    SEA_BOARD_FRESH_MS.min(SEA_BOARD_READ_RETRY_MS * 2f64.powf((fails - 1.0).max(0.0)))
}

/// The shipmaster's window's host half (src/scenes/shipyardHost.js `model`): the yard pressed and the buyer at the
/// counter. The ships for sale are the laws' (shipSpec, shipBuyPrice); a deal is the server's (`shipyard_act`).
#[derive(Clone, Debug, Default)]
pub struct YardHere {
    /// The yard's name, its shipmaster's, its town.
    pub title: String,
    pub keeper: Option<String>,
    pub town: String,
    /// The purse, the buyer's Mercantile and Personality, and the counter's law (online, condition prices).
    pub gold: f64,
    pub skills: (f64, f64),
    pub law: CounterLaw,
    /// Come Sail Away is on (a ship can be sailed).
    pub sailing: bool,
}

impl ShipyardState for YardHere {
    fn model(&self, page: YardPage, uid: Option<&str>) -> ShipyardModel {
        let gold = self.gold.max(0.0).floor();
        let base = ShipyardModel {
            page,
            uid: uid.map(str::to_owned),
            title: if self.title.is_empty() { "The Shipyard".into() } else { self.title.clone() },
            keeper: self.keeper.clone(),
            gold,
            ..ShipyardModel::default()
        };
        if page != YardPage::Ships {
            // shortcut: the fleet, the shipwright, the refits and the crew hall read the Fleet's ledger and the sea fight
            // (src/scenes/fleetHost.js, src/scenes/naval/navalHost.js), not in dfo-app; those pages stand empty.
            return base;
        }
        let sk = Skills { mercantile: self.skills.0, personality: self.skills.1 };
        let ships = SHIPYARD_HULLS
            .iter()
            .map(|&hull| {
                let s = ship_spec(hull);
                let asked = ship_buy_price(s.price, sk, self.law);
                let why = if !self.sailing {
                    Some(SHIPYARD_NO_SAIL.to_owned())
                } else {
                    (gold < asked).then(|| shipyard_short(asked))
                };
                ForSale {
                    hull: hull as u32,
                    name: s.name.into(),
                    line: s.line.into(),
                    length: s.length,
                    beam: s.beam,
                    crew: s.crew as i64,
                    hands: s.hands as i64,
                    guns: s.guns as i64,
                    barrels: s.barrels,
                    ram: s.ram,
                    hull_hp: s.hull_hp as i64,
                    sail_hp: s.sail_hp as i64,
                    docks: !DOCK_REFUSED.contains(&hull),
                    asked,
                    why,
                }
            })
            .collect();
        ShipyardModel { ships, ..base }
    }
    fn yard(&self) -> Option<&dyn YardState> {
        None
    }
}

/// What the sea's hosts read each frame.
#[derive(Clone, Debug, Default)]
pub struct SeaFeed {
    /// Online with a realm character (`live()` and a session).
    pub live: bool,
    /// The world pixel I stand on.
    pub pixel: Option<(f64, f64)>,
    /// Lightning's strikes so far (the world's storm counter).
    pub strikes: f64,
    /// The harbourmaster's tab is shown (its boards are read).
    pub office: bool,
    /// Wreck receipts the sea's broadsides said since the last frame, and my peer id.
    pub receipts: Vec<Value>,
    pub me: Option<String>,
    /// The boats offered to the flags this frame with their deed uids (world/boats.rs `flag_boats`), the colours the
    /// Fleet's ledger gives my ships by uid (flownFlag's answer), and whether the exterior's pass draws cloth.
    pub flag_boats: Vec<(Option<String>, FlagBoat)>,
    pub colours: BTreeMap<String, Flag>,
    pub flags_shown: bool,
}

/// A board read from the account service (the season's, the bounty's): read when stale, one at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    name: &'static str,
    fresh_ms: f64,
    /// The board as last read.
    pub board: Option<Value>,
    next_at: f64,
    fails: f64,
    reading: bool,
    /// The refusal's line while the read fails.
    pub line: Option<String>,
}

impl Board {
    fn new(name: &'static str, fresh_ms: f64) -> Board {
        Board { name, fresh_ms, board: None, next_at: f64::NEG_INFINITY, fails: 0.0, reading: false, line: None }
    }

    /// The tab asks the board (`office`): a read asked when it is stale.
    fn office(&mut self, now: f64, out: &mut Out) {
        if !self.reading && now >= self.next_at {
            self.reading = true;
            out.intents.push(ask("account", self.name, vec![]));
        }
    }

    /// The service answered: the board, or the refusal's line and the retry.
    pub fn answered(&mut self, now: f64, board: Result<Value, String>) {
        self.reading = false;
        match board {
            Ok(b) => {
                self.board = Some(b);
                self.line = None;
                self.fails = 0.0;
                self.next_at = now + self.fresh_ms;
            }
            Err(why) => {
                self.line = Some(why);
                self.fails += 1.0;
                self.next_at = now
                    + if self.name == "sea-season" {
                        SEA_SEASON_FRESH_MS.min(SEA_SEASON_RETRY_MS * 2f64.powf(self.fails - 1.0))
                    } else {
                        board_retry_ms(self.fails)
                    };
            }
        }
    }
}

/// A wreck owed: her receipt, her claims, my role, when it is next carried.
#[derive(Clone, Debug, PartialEq)]
struct Wreck {
    rc: String,
    r: String,
    expires: f64,
    captain: bool,
    at: f64,
    busy: bool,
}

pub struct SeaHosts {
    heard_storm: Option<f64>,
    heard_fleet: Option<f64>,
    in_storm: Option<f64>,
    strikes_seen: Option<f64>,
    /// The storm's word over me for the weather (`seaStormShown`).
    pub storm_word: Option<&'static str>,
    pub season: Board,
    pub bounty: Board,
    wrecks: Vec<Wreck>,
    seen: Vec<String>,
    /// This frame's flags and the boats that fly cloth in their pennant's place.
    pub flags: Vec<FlagDraw>,
    pub flies: Vec<bool>,
}

impl Default for SeaHosts {
    fn default() -> Self {
        SeaHosts {
            heard_storm: None,
            heard_fleet: None,
            in_storm: None,
            strikes_seen: None,
            storm_word: None,
            season: Board::new("sea-season", SEA_SEASON_FRESH_MS),
            bounty: Board::new("sea-bounty", SEA_BOARD_FRESH_MS),
            wrecks: Vec::new(),
            seen: Vec::new(),
            flags: Vec::new(),
            flies: Vec::new(),
        }
    }
}

fn band_name(x: f64) -> String {
    ether_ring_name(ether_band_index(x) as f64 + 1.0)
}

/// `wayTo(p, q)`: the compass word from the middle of pixel `p` to `q`.
fn way_to(p: (f64, f64), q: (f64, f64)) -> String {
    let w = ether_way_word(compass_point(q.0 - (p.0 + 0.5), q.1 - (p.1 + 0.5)));
    if w.is_empty() {
        ether_way_word(Some("north"))
    } else {
        w
    }
}

impl SeaHosts {
    /// One frame: the ventures' step (the exterior's, `seaVentures.step(strikes)`), the wrecks carried, the boards
    /// read while the tab is shown, the flags flown.
    pub fn step(&mut self, now: f64, feed: &SeaFeed, out: &mut Out) {
        self.ventures(now, feed, out);
        self.wrecks_frame(now, feed, out);
        if feed.live && feed.office {
            self.season.office(now, out);
            self.bounty.office(now, out);
        }
        let boats: Vec<FlagBoat> = (feed.flag_boats.iter())
            .map(|(uid, b)| FlagBoat { flag: uid.as_ref().and_then(|u| feed.colours.get(u)).cloned(), ..b.clone() })
            .collect();
        (self.flags, self.flies) = flags_frame(&boats, feed.flags_shown);
    }

    /// src/scenes/seaVenturesHost.js `step`.
    fn ventures(&mut self, now: f64, feed: &SeaFeed, out: &mut Out) {
        let here = feed.pixel.and_then(|p| storm_here(p.0 + 0.5, p.1 + 0.5, now));
        self.storm_word = here.as_ref().map(|_| "thunder");
        let Some(p) = feed.pixel.filter(|p| in_ether(p.0, p.1)) else {
            self.in_storm = None;
            self.strikes_seen = None;
            return;
        };
        if let Some(s) = storm_at(now).filter(|s| self.heard_storm != Some(s.n)) {
            self.heard_storm = Some(s.n);
            let e = storm_eye(&s, now);
            out.mid.push(format!("An Aether storm gathers to the {} ({}).", way_to(p, e), band_name(e.0)));
        }
        // shortcut: a fleet sunk by the hub's word or my own hand (`down`) is the naval host's book, not in dfo-app
        // yet; every sailing is told once.
        if let Some(f) = fleet_at(now).filter(|f| self.heard_fleet != Some(f.n)) {
            self.heard_fleet = Some(f.n);
            let q = fleet_place(&f, now);
            out.mid.push(format!(
                "A treasure fleet weighs anchor ({}): the {} and her escorts, bound east. It lies to the {}.",
                ether_ring_name(
                    ["shallows", "reaches", "deep", "abyss"]
                        .iter()
                        .position(|b| *b == f.band)
                        .map_or(0.0, |i| i as f64 + 1.0)
                ),
                f.name,
                way_to(p, (q.0, q.1))
            ));
        }
        let n = here.as_ref().map(|s| s.n);
        if n != self.in_storm {
            if n.is_some() {
                out.mid.push(
                    "You sail into the Aether storm. Lightning seeks the masts, and wrack rides the swell.".into(),
                );
            } else if self.in_storm.is_some() {
                out.mid.push("You sail out of the Aether storm.".into());
            }
            self.in_storm = n;
        }
        if here.is_some() && self.strikes_seen.is_some_and(|s| feed.strikes > s) {
            // CLIENT-DECIDES (seaEvents.js stormStrikeOf, the naval host's stormStrike): the strike's roll and its
            // harm to my ship are asked of the server.
            out.intents.push(ask("sea", "storm-strike", vec![]));
        }
        self.strikes_seen = here.map(|_| feed.strikes);
    }

    /// src/scenes/seaWreckHost.js `receipt` and `frame`: a wreck I sank or captained, owed to the service.
    fn wrecks_frame(&mut self, now: f64, feed: &SeaFeed, out: &mut Out) {
        let Some(me) = feed.me.as_deref() else { return };
        for rc in &feed.receipts {
            let Some(c) = read_sea_wreck(rc) else { continue };
            let claim = |k: &str| c.claims.get(k).and_then(Value::as_str).map(str::to_owned);
            let captain = claim("f").as_deref() == Some(me);
            let killer = claim("k").as_deref() == Some(me);
            let r = claim("r").unwrap_or_default();
            let e = c.claims.get("e").and_then(Value::as_f64).unwrap_or(0.0);
            if !(captain || killer) || self.seen.contains(&r) || now / 1000.0 >= e {
                continue;
            }
            self.seen.push(r.clone());
            if self.seen.len() > 64 {
                self.seen.remove(0);
            }
            let boarded = c.claims.get("b").and_then(Value::as_f64) == Some(1.0);
            if killer && !boarded {
                out.mid.push("You did not board her in time. Her hold stays her captain's.".into());
            }
            let at = if killer { now + SEA_WRECK_SLACK_S * 1000.0 } else { now };
            self.wrecks.push(Wreck { rc: rc.as_str().unwrap_or("").into(), r, expires: e, captain, at, busy: false });
            while self.wrecks.len() > SEA_WRECK_KEPT_MAX {
                self.wrecks.remove(0);
            }
        }
        if !feed.live {
            return;
        }
        self.wrecks.retain(|w| now / 1000.0 < w.expires || w.busy);
        for w in self.wrecks.iter_mut().filter(|w| !w.busy && now >= w.at) {
            w.busy = true;
            out.intents.push(ask(
                "account",
                "sea-wreck",
                vec![w.rc.clone(), if w.captain { "captain" } else { "killer" }.into()],
            ));
        }
    }

    /// The service answered a wreck's carry: settled, or tried again later for a transient refusal.
    pub fn wreck_answered(&mut self, now: f64, r: &str, error: Option<&str>) {
        let Some(i) = self.wrecks.iter().position(|w| w.r == r) else { return };
        match error.filter(|e| SEA_WRECK_TRANSIENT.contains(e)) {
            None => {
                self.wrecks.remove(i);
            }
            Some(_) => {
                let w = &mut self.wrecks[i];
                w.busy = false;
                w.at = now + if w.captain { SEA_WRECK_CAPTAIN_RETRY_MS } else { SEA_WRECK_RETRY_MS };
            }
        }
    }

    /// The account's answer to one of my asks (`{ ok, error, data }`): a board read (its data, or the refusal's
    /// sentence, `accountRefusalText`) or a wreck's carry (the receipt is the ask's first word).
    pub fn heard(&mut self, now: f64, verb: &str, args: &[String], reply: &Value) {
        let ok = reply.get("ok") == Some(&Value::Bool(true));
        let error = reply.get("error").and_then(Value::as_str).unwrap_or("server");
        let board = if ok {
            Ok(reply.get("data").cloned().unwrap_or(Value::Null))
        } else {
            Err(dfo_net::account::account_refusal_text(error).to_owned())
        };
        match verb {
            "sea-season" => self.season.answered(now, board),
            "sea-bounty" => self.bounty.answered(now, board),
            "sea-wreck" => {
                let rc = Value::String(args.first().cloned().unwrap_or_default());
                let r = read_sea_wreck(&rc).and_then(|c| c.claims.get("r").and_then(Value::as_str).map(str::to_owned));
                if let Some(r) = r {
                    self.wreck_answered(now, &r, (!ok).then_some(error));
                }
            }
            _ => {}
        }
    }

    /// A press in the shipmaster's window (createShipyardHost `act`): every act of gold or a ship goes to the server.
    pub fn shipyard_act(&self, site: &str, verb: &str, a: Option<&str>, b: Option<&str>, out: &mut Out) {
        let mut args = vec![site.to_owned()];
        args.extend(a.into_iter().chain(b).map(str::to_owned));
        out.intents.push(ask("shipyard", verb, args));
    }

    /// The ship's key (createShipBoard `boardOrDisembark`): aboard, or ashore where the boarding was remembered.
    /// CLIENT-DECIDES in the JS (the teleport is the page's): asked of the server with where I stand, and only by a
    /// player who sails a ship (dfo-sysb `ship_transition` answers none for the rest).
    pub fn board_or_disembark(
        &self,
        player: Option<&Player>,
        pixel: (f64, f64),
        feet: [f64; 3],
        yaw: f64,
        out: &mut Out,
    ) {
        let holder = dfo_economy::bank::ShipHolder {
            owned_ship: player.and_then(|p| p.owned_ship),
            lent_ship: player.and_then(|p| p.lent_ship),
            ..Default::default()
        };
        if !dfo_economy::bank::sails_ship(&holder) {
            return;
        }
        out.intents.push(ask(
            "ship",
            "board",
            vec![format!("{},{}", pixel.0, pixel.1), format!("{},{},{}", feet[0], feet[1], feet[2]), yaw.to_string()],
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_player_who_sails_a_ship_asks_to_board() {
        let sea = SeaHosts::default();
        let mut out = Out::default();
        sea.board_or_disembark(None, (2.0, 2.0), [0.0; 3], 0.0, &mut out);
        sea.board_or_disembark(
            Some(&Player { owned_ship: Some(-1.0), ..Player::default() }),
            (2.0, 2.0),
            [0.0; 3],
            0.0,
            &mut out,
        );
        assert!(out.intents.is_empty(), "no ship, no board");
        let lent = Player { lent_ship: Some(0.0), ..Player::default() };
        sea.board_or_disembark(Some(&lent), (2.0, 2.0), [1.0, 2.0, 3.0], 0.5, &mut out);
        assert_eq!(out.intents, vec![ask("ship", "board", vec!["2,2".into(), "1,2,3".into(), "0.5".into()])]);
    }

    #[test]
    fn the_boards_are_read_once_at_a_time_and_retried_with_backoff() {
        let mut h = SeaHosts::default();
        let feed = SeaFeed { live: true, office: true, ..SeaFeed::default() };
        let mut out = Out::default();
        h.step(0.0, &feed, &mut out);
        assert_eq!(out.intents.len(), 2, "the season's and the bounty's read");
        let mut out = Out::default();
        h.step(10.0, &feed, &mut out);
        assert!(out.intents.is_empty(), "one read at a time");
        h.bounty.answered(10.0, Err("offline".into()));
        assert_eq!(board_retry_ms(1.0), 5000.0);
        assert_eq!(board_retry_ms(9.0), SEA_BOARD_FRESH_MS);
        let mut out = Out::default();
        h.step(5011.0, &feed, &mut out);
        assert_eq!(out.intents.len(), 1, "the bounty read again after its retry");
    }

    #[test]
    fn the_accounts_answers_land_on_their_boards_and_a_refusal_says_its_sentence() {
        let mut h = SeaHosts::default();
        let feed = SeaFeed { live: true, office: true, ..SeaFeed::default() };
        h.step(0.0, &feed, &mut Out::default());
        let board = serde_json::json!({ "ok": true, "data": { "season": 2 } });
        h.heard(10.0, "sea-season", &[], &board);
        assert_eq!(h.season.board, Some(serde_json::json!({ "season": 2 })));
        h.heard(10.0, "sea-bounty", &[], &serde_json::json!({ "ok": false, "error": "rate" }));
        assert_eq!(h.bounty.line.as_deref(), Some(dfo_net::account::account_refusal_text("rate")));
        let mut out = Out::default();
        h.step(20.0, &feed, &mut out);
        assert!(out.intents.is_empty(), "both boards wait their time");
    }

    #[test]
    fn a_ship_of_mine_flies_her_ledgers_colours_where_her_flag_node_stands() {
        let b = FlagBoat {
            hull: 3,
            top: Some([0.0, 10.0, 0.0]),
            forward: [1.0, 0.0, 0.0],
            active: true,
            fade: 1.0,
            phase: 7.0,
            flag: None,
        };
        let feed = SeaFeed {
            flag_boats: vec![(Some("7".into()), b.clone()), (None, b)],
            colours: [("7".to_string(), dfo_scene::naval::flag::flag_default())].into(),
            flags_shown: true,
            ..SeaFeed::default()
        };
        let mut h = SeaHosts::default();
        h.step(0.0, &feed, &mut Out::default());
        assert_eq!(h.flies, vec![true, false], "only the ship with colours flies cloth");
        assert_eq!(h.flags[0].top, [0.0, 10.0, 0.0]);
    }

    #[test]
    fn the_slips_show_every_hull_at_the_counters_price_and_why_not() {
        let yard = YardHere { gold: 100.0, sailing: true, skills: (5.0, 50.0), ..YardHere::default() };
        let m = yard.model(YardPage::Ships, None);
        assert_eq!(m.ships.len(), SHIPYARD_HULLS.len());
        assert!(m.ships.iter().all(|s| s.asked > 100.0 && s.why == Some(shipyard_short(s.asked))));
        assert!(m.ships.iter().any(|s| !s.docks), "the big ship anchors off");
        let off = YardHere { gold: 1e9, ..YardHere::default() }.model(YardPage::Ships, None);
        assert!(off.ships.iter().all(|s| s.why.as_deref() == Some(SHIPYARD_NO_SAIL)));
        assert!(yard.model(YardPage::Fleet, None).fleet.is_empty());
    }

    #[test]
    fn a_storm_is_told_as_i_sail_into_it() {
        // the first storm's eye at its start, a pixel of the Aether
        let mut now = 0.0;
        let s = loop {
            if let Some(s) = storm_at(now) {
                break s;
            }
            now += 60_000.0;
        };
        let e = storm_eye(&s, now);
        let feed = SeaFeed { pixel: Some((e.0.floor(), e.1.floor())), ..SeaFeed::default() };
        let mut h = SeaHosts::default();
        let mut out = Out::default();
        h.step(now, &feed, &mut out);
        if in_ether(e.0, e.1) {
            assert!(out.mid.iter().any(|l| l.contains("gathers")), "{:?}", out.mid);
            assert!(out.mid.iter().any(|l| l.contains("sail into")), "{:?}", out.mid);
        }
        assert_eq!(h.storm_word, Some("thunder"));
    }
}
