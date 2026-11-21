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
use dfo_rulesc::systems::sea::events::{fleet_at, fleet_of, fleet_place, storm_at, storm_eye, storm_here};
use dfo_scene::naval::flag::Flag;
use dfo_sysb::naval::quays::DOCK_REFUSED;
use dfo_tail::yards::shipyard::{
    ship_buy_price, ship_spec, shipyard_short, CounterLaw, Skills, SHIPYARD_HULLS, SHIPYARD_NO_SAIL,
};
use dfo_ui_desk::shipyard::{ForSale, ShipyardModel, ShipyardState, YardPage};
use dfo_ui_world::etherchart::compass_point;
use dfo_ui_world::naval::yard::{Season, Wanted, WantedRow, YardState};
use serde_json::Value;
use std::collections::BTreeMap;

use super::{ask, Out};
use crate::world::treasure_fleet::{FleetList, ListShip};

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
/// src/scenes/seaVenturesHost.js: the fleet fed to the naval host this often, each ship's station this far on, and a
/// sinking of mine the hub has not said told it again this often (ms).
pub const FLEET_FEED_MS: f64 = 500.0;
pub const FLEET_LEAD_MS: f64 = 60_000.0;
pub const FLEET_TELL_MS: f64 = 30_000.0;

/// src/scenes/seaBountyHost.js `boardRetryMs`.
pub fn board_retry_ms(fails: f64) -> f64 {
    SEA_BOARD_FRESH_MS.min(SEA_BOARD_READ_RETRY_MS * 2f64.powf((fails - 1.0).max(0.0)))
}

/// The shipmaster's window's host half (src/scenes/shipyardHost.js `model`): the yard pressed and the buyer at the
/// counter. The ships for sale are the laws' (shipSpec, shipBuyPrice); a deal is the realm's act (`press`).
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
    /// The player's ships (the Fleet page's cards) and the save's fleet ledger (`modData.Fleet`), which the fleet,
    /// shipwright, refit and crew pages read.
    pub fleet: Vec<dfo_ui_world::fleet::Ship>,
    pub ledger: Value,
}

impl YardHere {
    /// The shipmaster's counter in port town `town` online (shipyardHost.js deps): the purse and the haggle's skills
    /// the player's, the fleet the save's ledger.
    // shortcut: the yard's own name and shipmaster (portPlaces.js portKeeper) wait on the port's sites (portHost.js,
    // not fed online), and Come Sail Away runs on no online build, so the slips say why not; read them when they do.
    pub fn online(town: &str, player: Option<&Player>, save: &Value) -> YardHere {
        let p = player.cloned().unwrap_or_default();
        let mercantile = p.skills.iter().find(|s| s.name == "Mercantile").map_or(0.0, |s| s.value as f64);
        YardHere {
            town: town.into(),
            gold: p.gold as f64,
            skills: (mercantile, f64::from(p.stats[5].0)),
            law: CounterLaw { online: true, condition_prices: false },
            fleet: crate::online::sea::SaveFleet::of(Some(save)).map(|f| f.0).unwrap_or_default(),
            ledger: save.pointer("/modData/Fleet").cloned().unwrap_or(Value::Null),
            ..YardHere::default()
        }
    }

    /// The pages past the slips (dfo-rulesn `yard_pages::yard_page`) over the player's ships as the save holds them.
    // shortcut: no sea fight or Come Sail Away runs online, so a ship is laid up or lost, holds and hands nothing, and
    // the shipwright, the refits and the crew hall say why not; read the naval host's boats when it runs online.
    fn page_past_ships(&self, page: YardPage, uid: Option<&str>, base: ShipyardModel) -> ShipyardModel {
        use dfo_rulesn::yard_pages::{yard_page, YardShip, YardWorld, SHIPYARD_PAGES};
        use dfo_ui_world::fleet::Where;
        let mut book = dfo_rulesn::fleet::Fleet::default();
        book.restore(&self.ledger);
        let ships: Vec<YardShip> = (self.fleet.iter())
            .map(|s| {
                let n: f64 = s.uid.parse().unwrap_or(f64::NAN);
                let rec = book.fleet_ship(n).map(|r| serde_json::json!({ "hull": r.hull, "value": r.value }));
                let hull = rec.as_ref().map_or(Value::Null, |r| r["hull"].clone());
                YardShip {
                    row: serde_json::json!({ "uid": n, "label": s.label, "hullName": s.hull_name, "hull": hull }),
                    rec,
                    at: if s.place == Where::LaidUp { "laidup" } else { "lost" }.into(),
                    crossed: book.fleet_crossed(n),
                    ..YardShip::default()
                }
            })
            .collect();
        let world = YardWorld {
            gold: self.gold.into(),
            skills: Skills { mercantile: self.skills.0, personality: self.skills.1 },
            law: self.law,
            sailing: self.sailing,
            sea: false,
            recruits: Vec::new(),
            slots: Vec::new(),
            wait: Value::Null,
        };
        let site = serde_json::json!({ "name": self.title, "keeper": { "name": self.keeper }, "townName": self.town });
        let name = SHIPYARD_PAGES[page as usize];
        let uid = uid.and_then(|u| u.parse::<f64>().ok()).map(Value::from);
        let Some(m) = yard_page(&site, &name.into(), uid.as_ref(), &ships, &world) else { return base };
        let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned);
        let fleet = (self.fleet.iter().zip(m["fleet"].as_array().into_iter().flatten()))
            .map(|(ship, r)| dfo_ui_desk::shipyard::FleetRow {
                ship: ship.clone(),
                worth: r["worth"].as_f64().unwrap_or(0.0),
                offer: r["offer"].as_f64().unwrap_or(0.0),
                sell: text(&r["sell"]),
            })
            .collect();
        let uid_text = |v: &Value| v.as_f64().map(|n| (n as u64).to_string());
        let choices = (m["choices"].as_array().into_iter().flatten())
            .filter_map(|c| Some((uid_text(&c["uid"])?, text(&c["label"]).unwrap_or_default())))
            .collect();
        ShipyardModel {
            uid: uid_text(&m["uid"]).or(base.uid.clone()),
            fleet,
            choices,
            ship: text(&m["ship"]["label"]),
            why: text(&m["why"]),
            crew_name: text(&m["crewName"]),
            crewmaster: text(&m["crewmaster"]),
            ..base
        }
    }

    /// A press in the shipmaster's window (createShipyardHost `act`): a purchase or a sale asked of the realm as its
    /// act (yardBuy, yardSell: the server holds the fleet online), the Fleet's acts handed to the Fleet page's host,
    /// the shipwright's and the crew hall's refused while no sea fight runs. Answers its lines and its asks.
    pub fn press(&self, verb: &str, args: &[String]) -> (Vec<String>, Vec<dfo_intent::Intent>) {
        use dfo_tail::yards::acts::{shipyard_buy_args, shipyard_sell_args};
        let first = args.first().map_or("", String::as_str);
        let realm = |k: &str, a: Value| ask(dfo_net::realm_acts::REALM_ACT_SCREEN, k, vec![a.to_string()]);
        let fleet = |v: &str, a: Vec<String>| (Vec::new(), vec![ask("fleet", v, a)]);
        let say = |s: &str| (vec![s.to_string()], Vec::new());
        match verb {
            "Buy" => {
                let hull = first.parse::<i64>().ok().filter(|h| SHIPYARD_HULLS.contains(h));
                let Some(hull) = hull else { return say("The shipmaster builds no such ship.") };
                let price = ship_buy_price(
                    ship_spec(hull).price,
                    Skills { mercantile: self.skills.0, personality: self.skills.1 },
                    self.law,
                );
                if !self.sailing {
                    say(SHIPYARD_NO_SAIL)
                } else if self.gold < price {
                    (vec![shipyard_short(price)], Vec::new())
                } else {
                    (Vec::new(), vec![realm("shipyardBuy", shipyard_buy_args(hull as f64))])
                }
            }
            "Sell" => {
                let row = self.model(YardPage::Fleet, None).fleet.into_iter().find(|r| r.ship.uid == first);
                match (row, first.parse::<f64>()) {
                    (Some(r), Ok(n)) => match r.sell {
                        Some(why) => (vec![why], Vec::new()),
                        // a laid-up ship's hull is whole (no sea fight reads her hurts)
                        None => (Vec::new(), vec![realm("shipyardSell", shipyard_sell_args(n, 1.0))]),
                    },
                    _ => say("No such ship of yours."),
                }
            }
            "Summon" => fleet("Act", vec![format!("uid={first}"), "verb=summon".into()]),
            "Away" => fleet("Act", vec![format!("uid={first}"), "verb=away".into()]),
            "Rename" | "Refit" | "Role" => fleet(verb, args.to_vec()),
            "YardBuy" | "YardAll" => say("Turn on Naval Combat to use the shipwrights."),
            "Hire" | "PayOff" => say(dfo_sysa::crew_hall::CREW_HALL_TEXT_NO_SEA),
            _ => (Vec::new(), Vec::new()),
        }
    }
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
            return self.page_past_ships(page, uid, base);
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
    // naval
    /// The hub's words of the fleets since the last frame (`wdun` `st` at hello, `fd` when a flagship goes down), and
    /// the streamed ground's pixel origin the fleet's stations are laid in the scene from.
    pub hub: Vec<Value>,
    pub origin: Option<(i32, i32)>,
    /// The shared clock (`raidNowMs`: the relay's ms online, the wall's offline) the storms, the fleets and the
    /// receipts' ends are read on; none steps on the frame's clock.
    pub clock: Option<f64>,
    /// The gold a bounty post here may be paid from (seaBountyHost.js `purseOf`; none known reads any) and the
    /// region its account is banked in (`deps.region`).
    pub purse: Option<f64>,
    pub region: Option<i64>,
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
    /// Her killer boarded her in time (`b === 1`).
    boarded: bool,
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
    // naval
    /// The sailings whose flagship is down: the hub's word, and mine (told the hub until it says so).
    sunk: Vec<f64>,
    mine: Vec<f64>,
    fed_at: f64,
    fk_at: f64,
    /// The fleet fed to the naval host this frame (FLEET_FEED_MS apart): the sailing about me (or none) and whether
    /// its flagship is down.
    pub fleet: Option<(Option<FleetList>, bool)>,
    /// A sailing to tell the hub is down this frame (`{ k: 'fk', n }`); the client calls `told` when the word left.
    pub tell: Option<f64>,
    /// The bounty board's act asked and not yet answered, the line its answer said (seaBountyHost.js `busy`,
    /// `actLine`), and the posts asked so far (each its own request id).
    bounty_busy: bool,
    bounty_act: Option<(String, bool)>,
    posts: u64,
    /// The lines and asks an answer left for the next frame (an answer comes between frames).
    said: Vec<String>,
    owed: Vec<dfo_intent::Intent>,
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
            sunk: Vec::new(),
            mine: Vec::new(),
            fed_at: f64::NEG_INFINITY,
            fk_at: f64::NEG_INFINITY,
            fleet: None,
            tell: None,
            bounty_busy: false,
            bounty_act: None,
            posts: 0,
            said: Vec::new(),
            owed: Vec::new(),
        }
    }
}

fn pieces(n: usize) -> String {
    format!("{n} {}", if n == 1 { "piece" } else { "pieces" })
}

fn band_name(x: f64) -> String {
    ether_ring_name(ether_band_index(x) as f64 + 1.0)
}

// naval
/// src/scenes/seaVenturesHost.js `fleetList`: the sailing under way, each ship where her station on the route is now
/// and FLEET_LEAD_MS on, in the scene; none in port, off the sea, or with no ground under the scene.
fn fleet_list(now: f64, feed: &SeaFeed) -> Option<FleetList> {
    let f = fleet_at(now)?;
    feed.pixel.filter(|p| in_ether(p.0, p.1))?;
    let o = feed.origin?;
    let a = fleet_place(&f, now);
    let b = fleet_place(&f, now + FLEET_LEAD_MS);
    // the map point (fractional pixels) in the scene: a pixel's metres east of the origin's, north of its south edge
    let size = dfo_terrain::TERRAIN_SIZE;
    let to_scene = |x: f64, y: f64| ((x - f64::from(o.0)) * size, (f64::from(o.1) + 1.0 - y) * size);
    let ((ax, az), (bx, bz)) = (to_scene(a.0, a.1), to_scene(b.0, b.1));
    // `Math.hypot(...) || 1`
    let len = Some((bx - ax).hypot(bz - az)).filter(|l| *l != 0.0 && !l.is_nan()).unwrap_or(1.0);
    let (dx, dz) = ((bx - ax) / len, (bz - az) / len);
    let at = |x: f64, z: f64, st: [f64; 2]| [x + dz * st[0] - dx * st[1], 0.0, z - dx * st[0] - dz * st[1]];
    let ships = (f.ships.iter())
        .map(|s| ListShip {
            seed: s.seed,
            class_id: s.class_id.into(),
            flag: s.flag,
            pos: at(ax, az, s.station),
            ahead: at(bx, bz, s.station),
            yaw: dx.atan2(dz),
        })
        .collect();
    Some(FleetList { n: f.n, band: f.band.into(), ships })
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
        out.mid.append(&mut self.said);
        out.intents.append(&mut self.owed);
        for w in &feed.hub {
            self.hub_word(now, w, feed.pixel, out);
        }
        self.fleet = None;
        if now - self.fed_at >= FLEET_FEED_MS {
            self.fed_at = now;
            let list = fleet_list(now, feed);
            let down = list.as_ref().is_some_and(|l| self.down(l.n));
            self.fleet = Some((list, down));
        }
        let cur = fleet_at(now).map(|f| f.n);
        self.tell =
            cur.filter(|n| !self.sunk.contains(n) && self.mine.contains(n) && now - self.fk_at >= FLEET_TELL_MS);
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
        if let Some(f) = fleet_at(now).filter(|f| self.heard_fleet != Some(f.n) && !self.down(f.n)) {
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
            // harm to my ship are the page's own step (dfo-net ui::sea_asks routes it Local).
            // shortcut: the naval host keeps no ship of mine, so no strike harms one and none is said; roll
            // storm_strike_of and strike her when it boards one.
            out.intents.push(ask("sea", "storm-strike", vec![]));
        }
        self.strikes_seen = here.map(|_| feed.strikes);
    }

    // naval
    /// A sailing's flagship down (`down`): the hub's word or mine.
    pub fn down(&self, n: f64) -> bool {
        self.sunk.contains(&n) || self.mine.contains(&n)
    }

    /// My word to the hub that a sailing's flagship went down left (`tellHub` answered true).
    pub fn told(&mut self, now: f64) {
        self.fk_at = now;
    }

    /// src/scenes/seaVenturesHost.js `fleetEnded`: the flagship down by my hand, said once a sailing and told to the
    /// hub. The purse is the server's to pay: it is asked of it (the JS credits it on the page). Answers the purse
    /// said, or 0 a second time.
    pub fn fleet_ended(&mut self, n: f64, act: &str, out: &mut Out) -> f64 {
        let f = fleet_of(n);
        let first = !self.mine.contains(&f.n);
        if first {
            self.mine.push(f.n);
        }
        self.tell = Some(f.n);
        if !first {
            return 0.0;
        }
        // CLIENT-DECIDES (seaVenturesHost.js fleetEnded's `credit`): the purse is asked of the server.
        out.intents.push(ask("sea", "fleet-ended", vec![f.n.to_string(), act.to_owned()]));
        out.mid.push(if act == "board" {
            format!("The {} is taken! {} gold from her strongroom.", f.name, f.purse)
        } else {
            format!("The {} is sunk! {} gold floats up from her strongroom.", f.name, f.purse)
        });
        f.purse
    }

    /// src/scenes/seaVenturesHost.js `hubWord`: the hub's book of the sailings scattered (`st`, `fd`); one this
    /// sailing's that was not is said to a player at sea. Answers whether it was a flagship's going down.
    pub fn hub_word(&mut self, now: f64, w: &Value, pixel: Option<(f64, f64)>, out: &mut Out) -> bool {
        let k = w.get("k").and_then(Value::as_str);
        if k != Some("st") && k != Some("fd") {
            return false;
        }
        let cur = fleet_at(now).map(|f| f.n);
        let was = cur.is_some_and(|n| self.down(n));
        self.sunk = w
            .get("fleets")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_f64).collect());
        let at_sea = pixel.is_some_and(|p| in_ether(p.0, p.1));
        if k == Some("fd") && !was && at_sea && cur.is_some_and(|n| self.sunk.contains(&n)) {
            out.mid.push("The treasure fleet's flagship has gone down. The fleet scatters.".into());
        }
        k == Some("fd")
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
            let rc = rc.as_str().unwrap_or("").into();
            self.wrecks.push(Wreck { rc, r, expires: e, captain, boarded, at, busy: false });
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

    /// The service answered a wreck's carry: settled (her role and whether she was boarded answered), or tried again
    /// later for a transient refusal.
    pub fn wreck_answered(&mut self, now: f64, r: &str, error: Option<&str>) -> Option<(bool, bool)> {
        let i = self.wrecks.iter().position(|w| w.r == r)?;
        match error.filter(|e| SEA_WRECK_TRANSIENT.contains(e)) {
            None => {
                let w = self.wrecks.remove(i);
                return Some((w.captain, w.boarded));
            }
            Some(_) => {
                let w = &mut self.wrecks[i];
                w.busy = false;
                w.at = now + if w.captain { SEA_WRECK_CAPTAIN_RETRY_MS } else { SEA_WRECK_RETRY_MS };
            }
        }
        None
    }

    /// The account's answer to one of my asks (`{ ok, error, data }`): a board read (its data, or the refusal's
    /// sentence, `accountRefusalText`) or a wreck's carry (the receipt is the ask's first word).
    pub fn heard(&mut self, now: f64, verb: &str, args: &[String], reply: &Value) {
        let ok = reply.get("ok") == Some(&Value::Bool(true));
        let error = reply.get("error").and_then(Value::as_str).unwrap_or("server");
        let data = reply.get("data").cloned().unwrap_or(Value::Null);
        // seaSeasonHost.js read: a season answer that is no board (readSeaSeasonBoard) is refused as a failed read
        let good = verb != "sea-season" || dfo_sea::law::read_sea_season_board(&data).is_some();
        let board = if ok && good { Ok(data) } else { Err(dfo_net::account::account_refusal_text(error).to_owned()) };
        match verb {
            "sea-season" => self.season.answered(now, board),
            "sea-bounty" => self.bounty.answered(now, board),
            "sea-wreck" => {
                let rc = Value::String(args.first().cloned().unwrap_or_default());
                let r = read_sea_wreck(&rc).and_then(|c| c.claims.get("r").and_then(Value::as_str).map(str::to_owned));
                let settled = r.and_then(|r| self.wreck_answered(now, &r, (!ok).then_some(error)));
                let data = reply.get("data").unwrap_or(&Value::Null);
                match settled {
                    // asCaptain's apply: her hold's pieces taken, said
                    // shortcut: the naval host's `takeHold` (the pieces out of her live hold) is not run here; the
                    // count is the service's `took`, else its `n`. Upgrade when the naval host runs online.
                    Some((true, boarded)) if ok => {
                        let took = data.get("took").and_then(Value::as_array).map_or(0, Vec::len);
                        let n = if took > 0 {
                            took
                        } else {
                            data.get("n").and_then(Value::as_f64).unwrap_or(0.0).floor().max(0.0) as usize
                        };
                        if n > 0 {
                            self.said
                                .push(format!("Your wreck was boarded and her hold plundered: {} taken.", pieces(n)));
                        } else if boarded {
                            self.said
                                .push("Your wreck was boarded, but nothing in her hold was worth the taking.".into());
                        }
                    }
                    // asKiller: boarded, my prizes collected after the wreck
                    Some((false, true)) if ok => {
                        self.owed.push(ask("account", "sea-prize-collect", vec!["wreck".into()]))
                    }
                    _ => {}
                }
            }
            "sea-bounty-post" | "sea-bounty-collect" | "sea-prize-collect" | "sea-prize-reclaim" => {
                self.bounty_acted(verb, args, ok, error, reply.get("data").unwrap_or(&Value::Null));
            }
            _ => {}
        }
    }

    /// The harbourmaster tab's season section (seaSeasonHost.js `office`): None off the realm (`live` false), the
    /// asking page before the first board, else the board as last read with its days left at `now` (ms).
    pub fn season_page(&self, now: f64, live: bool) -> Option<Season> {
        if !live {
            return None;
        }
        let line = self.season.line.clone().map(|l| (l, true));
        let Some(b) = self.season.board.as_ref().and_then(dfo_sea::law::read_sea_season_board) else {
            return Some(Season { asking: true, line, ..Season::default() });
        };
        let rows = |l: &[dfo_sea::law::SeasonRow]| l.iter().map(|r| (r.name.clone(), r.n as f64)).collect::<Vec<_>>();
        let first = |l: &[dfo_sea::law::SeasonRow]| l.first().map(|r| (r.name.clone(), r.n as f64));
        Some(Season {
            asking: false,
            season: b.season,
            days_left: (((b.ends as f64) * 1000.0 - now) / 86_400_000.0).ceil().max(0.0) as i64,
            deep: rows(&b.deep),
            legends: rows(&b.legends),
            mine_deep: b.mine.deep.map(|m| (m.rank, m.n as f64)),
            mine_legends: b.mine.legends.map(|m| (m.rank, m.n as f64)),
            last_deep: first(&b.last.deep),
            last_legends: first(&b.last.legends),
            line,
        })
    }

    /// src/scenes/seaBountyHost.js `office`: the harbourmaster's tab's Wanted section as last read; None off the realm.
    /// `purse` is what a post here may be paid from (none known reads any).
    pub fn wanted(&self, live: bool, purse: Option<f64>) -> Option<Wanted> {
        if !live {
            return None;
        }
        let b = self.bounty.board.as_ref().and_then(dfo_sea::law::read_sea_board);
        let n = |f: fn(&dfo_sea::law::SeaBoard) -> i64| b.as_ref().map_or(0, f);
        Some(Wanted {
            asking: b.is_none(),
            busy: self.bounty_busy || self.bounty.reading,
            purse,
            rows: (b.iter().flat_map(|b| &b.wanted))
                .map(|w| WantedRow {
                    id: w.char.clone(),
                    name: w.name.clone(),
                    kills: w.kills,
                    bounty: w.bounty as f64,
                })
                .collect(),
            posts: dfo_sea::law::SEA_BOUNTY_POSTS.iter().map(|&p| p as f64).collect(),
            owed: n(|b| b.owed) as f64,
            refund: n(|b| b.refund) as f64,
            mine: n(|b| b.mine) as f64,
            prizes: n(|b| b.prizes),
            back: n(|b| b.back),
            line: self.bounty_act.clone().or_else(|| self.bounty.line.clone().map(|l| (l, true))),
        })
    }

    /// The Wanted section's presses (the yard window's `Post`, `Collect`, `CollectPrizes`, `Reclaim`): seaBountyHost.js
    /// `post`, `collect` and `prizesAct`, one at a time. Each act of gold or of the prizes is asked of the service.
    pub fn yard_press(&mut self, _now: f64, intents: &[dfo_intent::Intent], feed: &SeaFeed, out: &mut Out) {
        for a in intents.iter().filter_map(|i| match i {
            dfo_intent::Intent::Ui(a) if a.screen == "yard" => Some(a),
            _ => None,
        }) {
            // etherHost.js buyChart: the freeport the ship lies at (navalPortHere: a port isle within sight of her)
            if a.verb == "BuyChart" {
                let port = feed.pixel.and_then(|p| {
                    let near = dfo_terrain::ether::isles_near(p.0, p.1, 3.0);
                    near.into_iter().find(|(_, i)| i.kind == dfo_terrain::ether::Kind::Port)
                });
                if let Some((_, i)) = port {
                    out.intents.push(ask("ether", "buyChart", vec![i.px.to_string(), i.py.to_string()]));
                }
                continue;
            }
            if !feed.live || self.bounty_busy {
                continue;
            }
            let arg = |k: &str| a.args.iter().find_map(|x| x.strip_prefix(k)?.strip_prefix('='));
            let (verb, args) = match a.verb.as_str() {
                "Post" => {
                    let (Some(id), Some(name)) = (arg("id"), arg("name")) else { continue };
                    let Some(gold) = arg("gold").and_then(|g| g.parse::<f64>().ok()) else { continue };
                    if feed.purse.is_some_and(|p| p < gold) {
                        // never asked: the purse and the bank would be held below nothing
                        let g = dfo_economy::market::gold_text(gold.round());
                        self.bounty_act = Some((format!("You do not have {g} to post."), true));
                        continue;
                    }
                    // CLIENT-DECIDES: only the post's request id (`ridOf`); one asked twice is one post
                    self.posts += 1;
                    // the wall clock, not the host's, so a restarted client never repeats an earlier session's id
                    let wall =
                        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
                    let rid = format!("sb{wall:x}{:04x}", self.posts);
                    ("sea-bounty-post", vec![id.to_owned(), gold.to_string(), rid, name.to_owned()])
                }
                "Collect" => ("sea-bounty-collect", vec![]),
                "CollectPrizes" => ("sea-prize-collect", vec![]),
                "Reclaim" => ("sea-prize-reclaim", vec![]),
                _ => continue,
            };
            let mut args = args;
            args.push(format!("region={}", feed.region.unwrap_or(0)));
            self.bounty_busy = true;
            out.intents.push(ask("account", verb, args));
        }
    }

    /// The board's act answered (seaBountyHost.js `act` and `prizesAct`): its line said, the board read again. A
    /// killer's own prize collect (`wreck`) says its line mid-screen instead.
    fn bounty_acted(&mut self, verb: &str, args: &[String], ok: bool, error: &str, d: &Value) {
        let own = args.first().is_some_and(|a| a == "wreck");
        let gold = |k: &str| dfo_economy::market::gold_text(d.get(k).and_then(Value::as_f64).unwrap_or(0.0).round());
        let items = d.get("items").and_then(Value::as_array).map_or(0, Vec::len);
        let line = if !ok {
            Some(dfo_net::account::account_refusal_text(error).to_owned())
        } else {
            match verb {
                "sea-bounty-post" if d.get("repeat").is_some_and(|r| r.as_bool() == Some(true)) => {
                    Some("That bounty was already posted.".into())
                }
                "sea-bounty-post" => {
                    let n = args.get(1).and_then(|g| g.parse::<f64>().ok()).unwrap_or(0.0);
                    let name = args.get(3).map_or("", String::as_str);
                    let posted = dfo_economy::market::gold_text(n.round());
                    Some(format!("You post {posted} on {name}'s head. The bounty stands at {}.", gold("bounty")))
                }
                "sea-bounty-collect" if d.get("gold").and_then(Value::as_f64).unwrap_or(0.0) > 0.0 => {
                    Some(format!("You collect {} in bounties. It is in your account here.", gold("gold")))
                }
                "sea-bounty-collect" => Some("Nothing is owed you.".into()),
                "sea-prize-collect" if items > 0 => {
                    Some(format!("Plunder from a wreck's hold is in your pack: {}.", pieces(items)))
                }
                "sea-prize-reclaim" if items > 0 => {
                    Some(format!("Goods your killer never collected are back in your pack: {}.", pieces(items)))
                }
                _ => None,
            }
        };
        if own {
            self.said.extend(line.filter(|_| ok));
            return;
        }
        if let Some(l) = line {
            self.bounty_act = Some((l, !ok));
        }
        self.bounty_busy = false;
        self.bounty.next_at = f64::NEG_INFINITY;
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
    fn the_season_page_asks_then_shows_the_board_and_a_bad_board_is_a_failed_read() {
        let mut h = SeaHosts::default();
        assert_eq!(h.season_page(0.0, false), None, "off the realm: no section");
        assert!(h.season_page(0.0, true).is_some_and(|s| s.asking));
        h.heard(0.0, "sea-season", &[], &serde_json::json!({ "ok": true, "data": { "season": 0 } }));
        assert_eq!(h.season.board, None, "no board");
        assert!(h.season.line.is_some(), "said as a refusal");
        let data = serde_json::json!({
            "season": 3, "ends": 2 * 86_400,
            "deep": [{ "name": "Ana", "n": 40 }], "legends": [],
            "mine": { "deep": { "rank": 1, "n": 40 } },
            "last": { "deep": [{ "name": "Bo", "n": 9 }, { "name": "Cy", "n": 2 }] },
        });
        h.heard(0.0, "sea-season", &[], &serde_json::json!({ "ok": true, "data": data }));
        let s = h.season_page(86_400_000.0 - 1.0, true).expect("a page");
        assert!(!s.asking);
        assert_eq!((s.season, s.days_left), (3, 2), "a part day counts whole");
        assert_eq!(s.deep, vec![("Ana".to_string(), 40.0)]);
        assert_eq!(s.mine_deep, Some((1, 40.0)));
        assert_eq!(s.last_deep, Some(("Bo".to_string(), 9.0)), "last season's first");
        assert_eq!(s.line, None);
    }

    #[test]
    fn the_wanted_section_posts_and_collects_one_act_at_a_time_and_says_each_answer() {
        use serde_json::json;
        let press = |verb: &str, args: &[&str]| {
            dfo_intent::Intent::Ui(dfo_intent::UiAsk {
                screen: "yard".into(),
                verb: verb.into(),
                args: args.iter().map(|a| a.to_string()).collect(),
            })
        };
        let mut h = SeaHosts::default();
        assert!(h.wanted(false, None).is_none(), "offline: no section");
        assert!(h.wanted(true, None).expect("a section").asking);
        let board = json!({ "ok": true, "data": { "wanted": [{ "char": "k9", "name": "Vess", "kills": 2, "bounty": 900 }], "owed": 50, "prizes": 1 } });
        h.heard(0.0, "sea-bounty", &[], &board);
        let w = h.wanted(true, Some(600.0)).expect("a section");
        assert!(!w.asking && !w.busy);
        assert_eq!((w.rows[0].id.as_str(), w.rows[0].bounty, w.owed, w.prizes), ("k9", 900.0, 50.0, 1));
        assert_eq!(w.posts, vec![500.0, 2000.0, 10_000.0]);
        let feed = SeaFeed { live: true, purse: Some(600.0), region: Some(17), ..SeaFeed::default() };
        let mut out = Out::default();
        h.yard_press(5.0, &[press("Post", &["id=k9", "name=Vess", "gold=2000"])], &feed, &mut out);
        assert!(out.intents.is_empty(), "a post the purse cannot pay is never asked");
        assert_eq!(h.wanted(true, None).unwrap().line, Some(("You do not have 2,000 gold to post.".into(), true)));
        h.yard_press(
            5.0,
            &[press("Post", &["id=k9", "name=Vess", "gold=500"]), press("Collect", &[])],
            &feed,
            &mut out,
        );
        let [dfo_intent::Intent::Ui(a)] = &out.intents[..] else { panic!("one act at a time: {:?}", out.intents) };
        assert_eq!(
            (a.verb.as_str(), &a.args[0], &a.args[1], &a.args[3], &a.args[4]),
            ("sea-bounty-post", &"k9".to_string(), &"500".to_string(), &"Vess".to_string(), &"region=17".to_string())
        );
        assert!(dfo_sea::law::sea_bounty_rid_ok(&a.args[2]), "{}", a.args[2]);
        assert!(h.wanted(true, None).unwrap().busy);
        let args = a.args.clone();
        h.heard(6.0, "sea-bounty-post", &args, &json!({ "ok": true, "data": { "bounty": 1400 } }));
        let w = h.wanted(true, None).unwrap();
        assert_eq!(w.line, Some(("You post 500 gold on Vess's head. The bounty stands at 1,400 gold.".into(), false)));
        assert!(!w.busy);
        let mut out = Out::default();
        h.step(7.0, &SeaFeed { office: true, ..feed.clone() }, &mut out);
        assert_eq!(out.intents.len(), 2, "the board read again after the act (and the season's): {:?}", out.intents);
        h.heard(8.0, "sea-prize-collect", &[], &json!({ "ok": true, "data": { "items": [{}, {}] } }));
        assert_eq!(
            h.wanted(true, None).unwrap().line,
            Some(("Plunder from a wreck's hold is in your pack: 2 pieces.".into(), false))
        );
        h.heard(9.0, "sea-bounty-collect", &[], &json!({ "ok": false, "error": "realm-needed" }));
        assert_eq!(
            h.wanted(true, None).unwrap().line,
            Some((dfo_net::account::account_refusal_text("realm-needed").into(), true))
        );
    }

    /// A wreck's receipt as the referee words it (`n1.<claims>.<sig>`), unpadded base64url.
    fn wreck_rc(f: &str, k: &str, b: u8) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let c = serde_json::json!({ "f": f, "k": k, "c": "r00000000000000000001", "kc": "r00000000000000000002",
            "r": "0123456789ab", "u": 7, "b": b, "m": "sea:1", "i": 0, "e": 3000 })
        .to_string();
        let (bytes, mut s) = (c.as_bytes(), String::new());
        for ch in bytes.chunks(3) {
            let n = ch.iter().enumerate().fold(0u32, |n, (i, &v)| n | u32::from(v) << (16 - 8 * i));
            for i in 0..=ch.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        format!("n1.{s}.sig")
    }

    #[test]
    fn a_wreck_carried_says_her_hold_and_a_boarding_killer_collects_his_prizes() {
        use serde_json::json;
        let mut h = SeaHosts::default();
        let cap = wreck_rc("capt", "kill", 1);
        let feed = SeaFeed { live: true, me: Some("capt".into()), receipts: vec![json!(cap)], ..SeaFeed::default() };
        let mut out = Out::default();
        h.step(0.0, &feed, &mut out);
        let [dfo_intent::Intent::Ui(a)] = &out.intents[..] else { panic!("{:?}", out.intents) };
        assert_eq!((a.verb.as_str(), a.args[1].as_str()), ("sea-wreck", "captain"));
        h.heard(1.0, "sea-wreck", &a.args.clone(), &json!({ "ok": true, "data": { "took": [{}, {}] } }));
        let mut out = Out::default();
        h.step(2.0, &SeaFeed { receipts: vec![], ..feed }, &mut out);
        assert_eq!(out.mid, vec!["Your wreck was boarded and her hold plundered: 2 pieces taken.".to_string()]);
        assert!(out.intents.is_empty(), "settled: never asked again");

        let mut h = SeaHosts::default();
        let rc = wreck_rc("capt", "kill", 1);
        let feed = SeaFeed { live: true, me: Some("kill".into()), receipts: vec![json!(rc)], ..SeaFeed::default() };
        h.step(0.0, &feed, &mut Out::default());
        let mut out = Out::default();
        h.step(SEA_WRECK_SLACK_S * 1000.0, &SeaFeed { receipts: vec![], ..feed.clone() }, &mut out);
        let [dfo_intent::Intent::Ui(a)] = &out.intents[..] else { panic!("{:?}", out.intents) };
        assert_eq!(a.args[1], "killer");
        h.heard(6000.0, "sea-wreck", &a.args.clone(), &json!({ "ok": true, "data": {} }));
        let mut out = Out::default();
        h.step(6001.0, &SeaFeed { receipts: vec![], ..feed }, &mut out);
        let [dfo_intent::Intent::Ui(p)] = &out.intents[..] else { panic!("{:?}", out.intents) };
        assert_eq!((p.verb.as_str(), p.args.as_slice()), ("sea-prize-collect", &["wreck".to_string()][..]));
        h.heard(6002.0, "sea-prize-collect", &p.args.clone(), &json!({ "ok": true, "data": { "items": [{}] } }));
        let mut out = Out::default();
        h.step(6003.0, &SeaFeed::default(), &mut out);
        assert_eq!(out.mid, vec!["Plunder from a wreck's hold is in your pack: 1 piece.".to_string()]);
        assert!(
            h.wanted(true, None).unwrap().line.is_none(),
            "the killer's own collect is said mid-screen, not on the board"
        );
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
    fn the_fleet_book_keeps_the_hubs_word_and_mine() {
        let mut h = SeaHosts::default();
        let mut out = Out::default();
        assert!(!h.hub_word(0.0, &serde_json::json!({ "k": "x" }), None, &mut out));
        // `st` is the hello's book, not a flagship's going down
        assert!(!h.hub_word(0.0, &serde_json::json!({ "k": "st", "fleets": [4, 5] }), None, &mut out));
        assert!(h.down(4.0) && !h.down(6.0));
        let purse = h.fleet_ended(6.0, "sink", &mut out);
        assert_eq!(purse, fleet_of(6.0).purse);
        assert!(out.mid[0].contains("is sunk!"), "{:?}", out.mid);
        assert_eq!(out.intents.len(), 1, "the purse is asked of the server");
        assert_eq!(h.fleet_ended(6.0, "board", &mut out), 0.0, "paid once a sailing");
        assert_eq!(h.tell, Some(6.0));
        // the hub's next word puts its own book in place, never mine
        h.hub_word(0.0, &serde_json::json!({ "k": "fd", "fleets": [] }), None, &mut out);
        assert!(h.down(6.0) && !h.down(4.0));
    }

    #[test]
    fn the_fleet_is_laid_in_the_scene_from_the_ground_origin() {
        let mut now = 0.0;
        let f = loop {
            if let Some(f) = fleet_at(now) {
                break f;
            }
            now += 60_000.0;
        };
        let (x, y, _) = fleet_place(&f, now);
        let p = (x.floor(), y.floor());
        let feed = SeaFeed { pixel: Some(p), origin: Some((p.0 as i32, p.1 as i32)), ..SeaFeed::default() };
        let l = fleet_list(now, &feed).expect("the fleet's own pixel is the open sea");
        assert_eq!(l.ships.len(), f.ships.len());
        let size = dfo_terrain::TERRAIN_SIZE;
        let at = ((x - p.0) * size, (p.1 + 1.0 - y) * size);
        let flag = l.ships.iter().zip(&f.ships).find(|(_, s)| s.station == [0.0, 0.0]).map(|(l, _)| l.pos);
        if let Some(pos) = flag {
            assert!((pos[0] - at.0).abs() < 1e-6 && (pos[2] - at.1).abs() < 1e-6, "{pos:?} {at:?}");
        }
        assert!(fleet_list(now, &SeaFeed { origin: None, ..feed }).is_none());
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
