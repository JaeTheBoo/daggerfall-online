//! The town economy as the world host wires it (src/scenes/townEconHost.js): a port's sea lanes counted, a market
//! town's band kept for its day, a developer's `/town` word, and the town walked into witnessed. The reading itself
//! (Prosperity, its band) is the TE1 law's; the band a page keeps is the one it was handed.

use std::collections::{HashMap, VecDeque};

use dfo_net::account::account_refusal_text;
use dfo_netrest::laws::commands::{parse_town_command, town_audit_lines, BookCommand};
use dfo_netrest::laws::town_econ::is_econ_town;
use dfo_rulesm::town_econ::{band_of, exchange_of, prosperity_of, shop_factor, TownEconHost as TownEconRead, TownRow};
use serde_json::Value;

use super::{ask, WinOut};

pub const SCREEN: &str = "town";

/// The market bands kept, a town a living-world day.
pub const MARKET_BANDS_MAX: usize = 4096;

pub const UNPORTED: &[(&str, &str)] = &[];

/// A sea lane between two ports' map pixels.
pub type Lane = ((i32, i32), (i32, i32));

#[derive(Default)]
pub struct TownEconHost {
    lane_counts: HashMap<(i32, i32), u32>,
    counted: Option<u64>,
    bands: HashMap<(u32, i64), Option<String>>,
    asked: VecDeque<(u32, i64)>,
    ready: bool,
    // pkg-winrows-drive
    /// townEconBook.js `table` (TOWN_ECON_REPORTED_KEY): the town day each town was last witnessed on.
    reported: HashMap<u32, f64>,
    /// townEconBook.js `due`: the page time the Watch's claim is next asked at.
    claim_at: Option<f64>,
    // pkg-winrows-rulesp
    /// townEconHost.js `createTownEconBook(...)`: made on the first online frame.
    book: Option<dfo_rulesp::town_book::TownBook>,
    /// The book's page: its storage, the signed-in account, the clocks and the die.
    page: BookPage,
    // pkg-winrows-econroute
    /// The town walked into: its (region, location index) off the registry, which the book's report carries.
    pub place: Option<(f64, f64)>,
    // pkg-winrows-wtwin
    /// The `/town` lines typed since the last frame's rows (world.js onSend -> `townEcon.command`).
    pub typed: Vec<String>,
}

/// The book's door onto the page (townEconHost.js's `storage`, `me`, `isTownPixel`, `relayNowS`).
#[derive(Default)]
pub struct BookPage {
    pub now_ms: f64,
    /// The signed-in account (`towns.me`), None before sign-in.
    pub me: Option<String>,
    /// The relay's clock, s, once heard (`clockHeard()`).
    pub relay_now_s: Option<f64>,
    /// The econ towns' map pixels (`isEconTown(locAt(x, y))`).
    pub town_pixels: std::collections::HashSet<(i64, i64)>,
    store: HashMap<String, String>,
    die: u64,
    // pkg-winrows-econday
    /// The wall clock, ms (`Date.now()`, the book's `nowMs`), fed each frame; 0 until fed.
    pub wall_ms: f64,
    /// Where the store is kept on this device (appStorage.js: the device's storage, not the save or the service).
    store_file: Option<std::path::PathBuf>,
}

// pkg-winrows-econday
impl BookPage {
    /// The store read from `file` (a JSON object of the book's keys) and written back there at each set.
    // CLIENT-DECIDES: one JSON file under the client's config folder stands for the page's localStorage keys.
    pub fn keep_in(&mut self, file: Option<std::path::PathBuf>) {
        if let Some(f) = &file {
            let kept: Option<HashMap<String, String>> =
                std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok());
            self.store.extend(kept.unwrap_or_default());
        }
        self.store_file = file;
    }
}

/// dayTurn.js `dayTurnMs`: this page's moment in the day's turn, chosen once a run, at random, inside
/// DAY_TURN_SPREAD_MS (ten minutes) past 00:00 UTC.
// CLIENT-DECIDES: the run's own die (the clock's nanoseconds) stands for Math.random.
pub fn day_turn_ms() -> f64 {
    static TURN: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *TURN.get_or_init(|| {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        (n as f64 / 1e9 * DAY_TURN_SPREAD_MS).floor() % DAY_TURN_SPREAD_MS
    })
}

/// dayTurn.js DAY_TURN_SPREAD_MS.
pub const DAY_TURN_SPREAD_MS: f64 = 600_000.0;

impl dfo_rulesp::town_book::TownBookHost for BookPage {
    fn now_ms(&self) -> f64 {
        self.now_ms
    }
    fn me(&self) -> Option<String> {
        self.me.clone()
    }
    fn is_town_pixel(&self, x: f64, y: f64) -> bool {
        self.town_pixels.contains(&(x as i64, y as i64))
    }
    fn relay_now_s(&self) -> Option<f64> {
        self.relay_now_s
    }
    // CLIENT-DECIDES: a failed claim's jitter (src/net/backoff.js jittered) is the page's own die.
    fn rand(&mut self) -> f64 {
        self.die = self.die.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.die >> 11) as f64 / (1u64 << 53) as f64
    }
    fn get_item(&self, key: &str) -> Option<String> {
        self.store.get(key).cloned()
    }
    fn set_item(&mut self, key: &str, value: String) {
        self.store.insert(key.into(), value);
        // a store that cannot be written is the page's alone (the JS's storage full or gone)
        if let Some(f) = &self.store_file {
            let _ = f.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(f, serde_json::to_string(&self.store).unwrap_or_default());
        }
    }
}

// pkg-winrows-drive
/// A town's reading (src/net/townEconLaw.js via dfo-netrest laws::town_econ): Prosperity, its band, the exchange's
/// (buy, sale) factors and the economy line against the day before.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub prosperity: f64,
    pub band: &'static str,
    pub factors: (f64, f64),
    pub line: String,
}

impl TownEconHost {
    /// `lanesAt(px, py)`: a port's lanes, counted again when the lanes' `generation` moves. A Bay port's are the Bay's
    /// alone: a lane across the edge counts at its far port only.
    pub fn lanes_at(&mut self, px: i32, py: i32, generation: u64, lanes: &[Lane]) -> u32 {
        if self.counted != Some(generation) {
            self.counted = Some(generation);
            self.lane_counts.clear();
            for &(a, b) in lanes {
                for (p, q) in [(a, b), (b, a)] {
                    if dfo_terrain::in_bay(p.0, p.1) && !dfo_terrain::in_bay(q.0, q.1) {
                        continue;
                    }
                    *self.lane_counts.entry(p).or_default() += 1;
                }
            }
        }
        self.lane_counts.get(&(px, py)).copied().unwrap_or(0)
    }

    /// `marketBandOf(town, day)`: before the shares and the seats have answered (`heard`) the band is answered and
    /// never kept; then each (town, day) keeps the band it was first asked with, the oldest let go past the cap.
    pub fn market_band_of(
        &mut self,
        map: f64,
        day: i64,
        heard: bool,
        band: impl Fn() -> Option<String>,
    ) -> Option<String> {
        if !self.ready {
            if !heard {
                return band();
            }
            self.ready = true;
            self.bands.clear();
            self.asked.clear();
        }
        let k = (map as i64 as u32, day);
        if !self.bands.contains_key(&k) {
            if self.bands.len() >= MARKET_BANDS_MAX {
                if let Some(old) = self.asked.pop_front() {
                    self.bands.remove(&old);
                }
            }
            self.bands.insert(k, band());
            self.asked.push_back(k);
        }
        self.bands.get(&k).cloned().flatten()
    }

    /// `command(text)`: `/town audit [page]` or `/town strike <map id>`, sent for the service to judge (never guarded
    /// here); None when the line is not the word. `online` whether the towns' door stands.
    pub fn command(&self, text: &str, online: bool, region: Option<i64>) -> Option<WinOut> {
        let said = |l: &str| WinOut { says: vec![l.into()], ..Default::default() };
        Some(match parse_town_command(text)? {
            BookCommand::Error(usage) => said(usage),
            _ if !online => said(account_refusal_text("towns-closed")),
            BookCommand::Strike(k) => {
                WinOut { intents: vec![ask(SCREEN, "strike", &[&k.to_string()])], ..Default::default() }
            }
            BookCommand::Audit(page) => {
                let (r, p) = (region.map_or(String::new(), |r| r.to_string()), page.unwrap_or(0.0).to_string());
                WinOut { intents: vec![ask(SCREEN, "audit", &[&r, &p])], ..Default::default() }
            }
            BookCommand::NoteRemove(_) => return None,
        })
    }

    // pkg-winrows-wtwin
    /// world.js onSend: a chat line the town's command takes is claimed here, kept for the frame's rows and not sent
    /// on as chat (`townEcon.command(text, say)` returning true).
    pub fn claim(&mut self, intents: Vec<dfo_intent::Intent>) -> Vec<dfo_intent::Intent> {
        intents
            .into_iter()
            .filter(|i| match i {
                dfo_intent::Intent::Ui(a) if a.screen == "chat" && a.verb == "Send" => {
                    let text = a.args.get(1).map_or("", String::as_str);
                    let mine = parse_town_command(text).is_some_and(|c| !matches!(c, BookCommand::NoteRemove(_)));
                    if mine {
                        self.typed.push(text.to_string());
                    }
                    !mine
                }
                _ => true,
            })
            .collect()
    }

    /// A strike's answer.
    pub fn struck(r: &Value, key: &str) -> String {
        if r.get("ok").and_then(Value::as_bool) == Some(true) {
            let n = r.pointer("/data/reports").and_then(Value::as_f64).unwrap_or(0.0);
            return format!("Town {key} is struck from the registry ({n} reports).");
        }
        account_refusal_text(r.get("error").and_then(Value::as_str).unwrap_or("server")).into()
    }

    /// An audit's answer: its lines, each town set beside the one this client's map holds there (`map_at`).
    pub fn audited(r: &Value, map_at: &dyn Fn(&Value, &Value) -> Option<f64>) -> Vec<String> {
        if r.get("ok").and_then(Value::as_bool) != Some(true) {
            return vec![account_refusal_text(r.get("error").and_then(Value::as_str).unwrap_or("server")).into()];
        }
        town_audit_lines(&r["data"], map_at)
    }

    // pkg-winrows-drive
    /// townEcon.js `prosperity`/`band`/`exchange`: the law read over the town's state (`prev` its Prosperity the day
    /// before, for the trend).
    pub fn reading(t: &dfo_netrest::laws::town_econ::TownState, prev: f64) -> Reading {
        use dfo_netrest::laws::town_econ as law;
        let p = law::town_prosperity(t);
        Reading {
            prosperity: p,
            band: law::town_band_of(p),
            factors: law::town_exchange_factors(p),
            line: law::town_economy_line(p, prev),
        }
    }

    /// townEconBook.js `witness` through its day's table: a town is witnessed once a town day (`wall_ms` the wall
    /// clock), the table let go whole past MARKET_BANDS_MAX towns.
    // shortcut: the table lives for the page, not in storage; upgrade when the book's storage is fed here.
    pub fn witness_day(
        &mut self,
        online: bool,
        map: f64,
        location_type: f64,
        px: i32,
        py: i32,
        wall_ms: f64,
    ) -> Option<WinOut> {
        let mut out = self.witness(online, map, location_type, px, py)?;
        if let Some(book) = self.book.as_mut() {
            // townEconBook.js `witness(town)`: the book reports once a day with the Watch's receipt.
            // townEconHost.js witness: `{ map, px, py, region, location }` off `locAt`; with no place read the book
            // refuses the report.
            let mut town = serde_json::json!({ "map": map, "px": px, "py": py });
            if let Some((region, location)) = self.place {
                town["region"] = region.into();
                town["location"] = location.into();
            }
            book.witness(&mut self.page, &town);
            out = self.book_asks();
            if out.intents.is_empty() {
                return None;
            }
            return Some(out);
        }
        let day = dfo_netrest::laws::town_econ::town_day_of(wall_ms);
        let k = map as i64 as u32;
        if self.reported.get(&k) == Some(&day) {
            return None;
        }
        if self.reported.len() >= MARKET_BANDS_MAX {
            self.reported.clear();
        }
        self.reported.insert(k, day);
        Some(out)
    }

    /// townEconBook.js `due`/`claim`: the book made once online, its Watch's ticks claimed when due and its shares read
    /// again past their keeping; the book's asks become the frame's intents.
    pub fn claim_frame(&mut self, online: bool, now_ms: f64) -> WinOut {
        if !online {
            return WinOut::default();
        }
        // townEconBook.js `nowMs = () => Date.now()`: the book's clock is the wall's once fed (its day the UTC day)
        self.page.now_ms = if self.page.wall_ms > 0.0 { self.page.wall_ms } else { now_ms };
        // townEconHost.js `turnMs: dayTurnMs()`, the store appStorage's (the device's)
        if self.book.is_none() {
            self.page.keep_in(crate::store::config_dir().map(|d| d.join("townecon.json")));
        }
        let book = self.book.get_or_insert_with(|| dfo_rulesp::town_book::TownBook::new(day_turn_ms()));
        book.claim(&mut self.page, false);
        book.refresh(&self.page);
        self.book_asks()
    }

    /// The book's asks as requests to the world.
    fn book_asks(&mut self) -> WinOut {
        use dfo_rulesp::town_book::Ask;
        let Some(book) = self.book.as_mut() else { return WinOut::default() };
        let n = |x: f64| x.to_string();
        let intents = book
            .take_asks()
            .into_iter()
            .map(|a| match a {
                Ask::Econ => ask(SCREEN, "econ", &[]),
                Ask::Witness { town, receipt } => {
                    let v = [n(town.map), n(town.px), n(town.py), n(town.region), n(town.location), receipt];
                    ask(SCREEN, "witness", &v.iter().map(String::as_str).collect::<Vec<_>>())
                }
                Ask::Watch { receipts, sea } => {
                    let (r, s) = (serde_json::json!(receipts).to_string(), serde_json::json!(sea).to_string());
                    ask(SCREEN, "watch", &[&r, &s])
                }
            })
            .collect();
        WinOut { intents, ..Default::default() }
    }

    /// The book's door answered (`econ`, `witness`, `watch`), `None` where it failed. What it asks next goes out
    /// with the next frame's asks.
    pub fn book_answered(&mut self, verb: &str, r: Option<&Value>) {
        let Some(book) = self.book.as_mut() else { return };
        match verb {
            "econ" => book.econ_answered(r),
            "witness" => book.witness_answered(&mut self.page, r),
            "watch" => {
                book.watch_answered(&mut self.page, r);
            }
            _ => {}
        }
    }

    /// townEconBook.js `keepWatch(r)`: the Watch's signed tick heard off the relay, kept (and claimed when due).
    pub fn keep_watch(&mut self, r: &Value) -> WinOut {
        let Some(book) = self.book.as_mut() else { return WinOut::default() };
        book.keep_watch(&mut self.page, r);
        self.book_asks()
    }

    /// townEconBook.js `seaDeal(px, py)`: a captain's dealing at a port vouched by a tick there.
    pub fn sea_deal(&mut self, px: f64, py: f64) -> bool {
        self.book.as_mut().is_some_and(|b| b.sea_deal(&mut self.page, px, py))
    }

    /// townEconBook.js `shareOf(mapId)`: the players' share of a town, 0 before the shares are heard.
    pub fn share_of(&mut self, map: f64) -> f64 {
        self.book.as_mut().map_or(0.0, |b| b.share_of(&mut self.page, &serde_json::json!(map)))
    }

    /// The book's page, for the host to feed the account and the relay's clock.
    pub fn page(&mut self) -> &mut BookPage {
        &mut self.page
    }

    /// `witness(mapId)`: the town walked into, reported once a day by the book; a town with an economy alone.
    pub fn witness(&self, online: bool, map: f64, location_type: f64, px: i32, py: i32) -> Option<WinOut> {
        if !online || !map.is_finite() || !is_econ_town(location_type) {
            return None;
        }
        let args = [map.to_string(), px.to_string(), py.to_string()];
        Some(WinOut { intents: vec![ask(SCREEN, "witness", &[&args[0], &args[1], &args[2]])], ..Default::default() })
    }
}

// pkg-winrows-legacy2: src/scenes/townEconHost.js `createTownEcon({ ...reading, players, patronsIn, lanesAt, regional })`
// - the reading (dfo_rulesm::town_econ) fed by the host's rows and this host's lane counts.

/// What the town economy reads of the world (townEconHost.js's `host`): every row None or nothing by default.
pub trait EconRows {
    fn online(&self) -> bool {
        false
    }
    /// `townOf(mapId)`.
    fn town_of(&self, _id: u32) -> Option<TownRow> {
        None
    }
    /// `seatAt(mapId)`: its own seat, dressed; Null where none.
    fn seat_at(&self, _id: u32) -> Value {
        Value::Null
    }
    /// `raidedAt(px, py)`.
    fn raided_at(&self, _px: f64, _py: f64) -> bool {
        false
    }
    /// `book.shareOf(mapId)`: TE2's players' share.
    fn players(&self, _id: u32) -> f64 {
        0.0
    }
    /// `book.regionalOf(region)`.
    fn regional(&self, _region: f64) -> f64 {
        0.0
    }
    /// `nowMs()`.
    fn now_ms(&self) -> f64 {
        0.0
    }
    /// `portLanes()` with the generation they were stood at.
    fn port_lanes(&self) -> Option<(u64, Vec<Lane>)> {
        None
    }
    /// `seats()`: the seats known here, None where they are not.
    fn seats(&self) -> Option<Vec<Value>> {
        None
    }
    /// `patronsIn(region)`: the region's chapters' patron guilds (`{ name, tag }`), most chapters first.
    fn patrons_in(&self, _region: f64) -> Vec<Value> {
        Vec::new()
    }
    /// `locAt(px, py)?.mapId`: a port's town by its map pixel.
    fn map_at(&self, _px: i32, _py: i32) -> Option<f64> {
        None
    }
}

/// The reading's host: the rows, and the lanes counted.
struct Reader<'a> {
    rows: &'a dyn EconRows,
    lanes: &'a HashMap<(i32, i32), u32>,
}

impl TownEconRead for Reader<'_> {
    fn online(&self) -> bool {
        self.rows.online()
    }
    fn town_of(&self, id: u32) -> Option<TownRow> {
        self.rows.town_of(id)
    }
    fn seat_at(&self, id: u32) -> Value {
        self.rows.seat_at(id)
    }
    fn raided_at(&self, px: f64, py: f64) -> bool {
        self.rows.raided_at(px, py)
    }
    fn players(&self, id: u32) -> f64 {
        self.rows.players(id)
    }
    fn lanes_at(&self, px: f64, py: f64) -> f64 {
        f64::from(self.lanes.get(&(px as i32, py as i32)).copied().unwrap_or(0))
    }
    fn regional(&self, region: f64) -> f64 {
        self.rows.regional(region)
    }
    fn now_ms(&self) -> f64 {
        self.rows.now_ms()
    }
}

/// A port as the sea trade names it (`{ px, py, ether }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Port {
    pub px: i32,
    pub py: i32,
    pub ether: bool,
}

impl TownEconHost {
    /// The lanes counted at the rows' generation (`lanesAt`'s recount), before a reading.
    fn recount(&mut self, rows: &dyn EconRows) {
        if let Some((gen, lanes)) = rows.port_lanes() {
            self.lanes_at(0, 0, gen, &lanes);
        }
    }

    /// `bandOf(mapId)`: a town's band today, None offline or for a place with no economy.
    pub fn band_of(&mut self, rows: &dyn EconRows, map: f64) -> Option<String> {
        self.recount(rows);
        band_of(&Reader { rows, lanes: &self.lane_counts }, Some(map)).map(String::from)
    }

    /// `prosperityOf(mapId)`.
    pub fn prosperity_of(&mut self, rows: &dyn EconRows, map: f64) -> Option<f64> {
        self.recount(rows);
        prosperity_of(&Reader { rows, lanes: &self.lane_counts }, Some(map))
    }

    /// `shopFactor(b, mode, seatFactor)`: a counter's factor in a building of the town `map`.
    pub fn shop_factor(&mut self, rows: &dyn EconRows, map: Option<f64>, mode: &str, seat_factor: f64) -> f64 {
        self.recount(rows);
        shop_factor(&Reader { rows, lanes: &self.lane_counts }, map, mode, seat_factor)
    }

    /// `portTown(port)`: the town of a port's map pixel, None past the Veil.
    fn port_town(rows: &dyn EconRows, port: &Port) -> Option<f64> {
        if port.ether {
            return None;
        }
        rows.map_at(port.px, port.py).map(|m| f64::from(m as i64 as u32))
    }

    /// `exchangeAt(port)`: a port town's exchange factors `(ask, pay)`, or None.
    pub fn exchange_at(&mut self, rows: &dyn EconRows, port: &Port) -> Option<(f64, f64)> {
        let id = Self::port_town(rows, port)?;
        self.recount(rows);
        exchange_of(&Reader { rows, lanes: &self.lane_counts }, Some(id))
    }

    /// `bandAt(port)`: a port town's band, for the exchange's lede, or None.
    pub fn band_at(&mut self, rows: &dyn EconRows, port: &Port) -> Option<String> {
        let id = Self::port_town(rows, port)?;
        self.band_of(rows, id)
    }

    /// `marketBandOf(town, day)` read off the rows: `heard` the shares' and the seats' first answers.
    pub fn market_band(&mut self, rows: &dyn EconRows, map: f64, day: i64, heard: bool) -> Option<String> {
        self.recount(rows);
        let band = band_of(&Reader { rows, lanes: &self.lane_counts }, Some(map)).map(String::from);
        self.market_band_of(map, day, heard, || band.clone())
    }
}

// pkg-winrows-econtips: src/net/townEconLaw.js townTipOf / townPanelLinesOf, wired as src/systems/town/townEcon.js
// tipAt / panelLinesAt.

/// A card's facts (townTipOf's argument). `area`: None where the seats are not known here (JS undefined), Some(None)
/// for a region with no seat (null).
pub struct TipFacts<'a> {
    pub name: &'a str,
    pub p: f64,
    pub prev: f64,
    pub raided: bool,
    pub players: f64,
    pub seat: &'a Value,
    pub area: Option<Option<&'a Value>>,
    pub patrons: &'a [Value],
    pub lanes: f64,
}

fn seat_of(seat: &Value) -> Option<&Value> {
    (!seat.is_null()).then_some(seat)
}

/// The economy, the prices and the strongest reason (both builders' shared tail).
fn econ_lines(f: &TipFacts) -> Vec<String> {
    use dfo_netrest::laws::town_econ::{town_economy_line, town_price_line, town_reason_line};
    let seat = seat_of(f.seat);
    let mut lines =
        vec![town_economy_line(f.p, f.prev), town_price_line(f.p, dfo_seats::seat_law::seat_shop_factor(seat, None))];
    let edict = seat.and_then(|s| s.pointer("/holder/edict")).and_then(Value::as_str);
    if let Some(r) = town_reason_line(f.raided, edict, f.players, f.lanes) {
        lines.push(r.into());
    }
    lines
}

/// `townEconLaw.js:townTipOf`: a town's card `(title, lines)`, None with no name.
pub fn town_tip_of(f: &TipFacts, now_ms: f64) -> Option<(String, Vec<String>)> {
    use dfo_netrest::laws::town_econ::{town_area_line, town_patrons_line, TOWN_TIP_PATRONS_ROOM};
    if f.name.is_empty() {
        return None;
    }
    let mut lines = econ_lines(f);
    let seat = seat_of(f.seat);
    match seat.and_then(|s| dfo_seats::seat_law::seat_tip_of(Some(s), now_ms)) {
        Some((_, card)) => {
            let held = seat.and_then(|s| s.pointer("/holder/guild")).is_some_and(|g| !g.is_null() && g != false);
            lines.extend(card.into_iter().skip(usize::from(held)));
        }
        None => {
            if let Some(area) = f.area {
                lines.push(town_area_line(area.unwrap_or(&Value::Null)));
            }
        }
    }
    if let Some(b) = town_patrons_line(f.patrons) {
        if lines.len() <= TOWN_TIP_PATRONS_ROOM {
            lines.push(b);
        }
    }
    Some((f.name.to_string(), lines))
}

/// `townEconLaw.js:townPanelLinesOf`: the seat's card lines or the area's holder, then the economy lines.
pub fn town_panel_lines_of(f: &TipFacts, now_ms: f64) -> Vec<String> {
    use dfo_netrest::laws::town_econ::town_area_line;
    let mut lines = match (seat_of(f.seat), f.area) {
        (Some(s), _) => dfo_seats::seat_law::seat_tip_of(Some(s), now_ms).map(|c| c.1).unwrap_or_default(),
        (None, Some(Some(a))) if dfo_netrest::laws::util::truthy(Some(a)) => vec![town_area_line(a)],
        _ => Vec::new(),
    };
    lines.extend(econ_lines(f));
    lines
}

impl TownEconHost {
    /// `areaOf(r)` then a builder over the reading's facts.
    fn with_facts<T>(
        &mut self,
        rows: &dyn EconRows,
        map: f64,
        patrons: bool,
        build: impl FnOnce(&TipFacts) -> T,
    ) -> Option<T> {
        self.recount(rows);
        let r = dfo_rulesm::town_econ::reading_of(&Reader { rows, lanes: &self.lane_counts }, Some(map))?;
        let seats = if r.seat.is_null() { rows.seats() } else { None };
        let pixel = [r.town.px, r.town.py];
        let area = seats.as_deref().map(|s| dfo_seats::seat_law::bailiwick_of(s, r.town.region, Some(pixel)));
        let patrons = if patrons { rows.patrons_in(r.town.region) } else { Vec::new() };
        let f = TipFacts {
            name: &r.town.name,
            p: r.p,
            prev: r.prev(),
            raided: r.raided,
            players: r.players,
            seat: &r.seat,
            area,
            patrons: &patrons,
            lanes: r.lanes,
        };
        Some(build(&f))
    }

    /// `townEcon.js:tipAt(mapId)`: a town's card, or a seat's own where the place has no economy; None offline.
    pub fn tip_at(&mut self, rows: &dyn EconRows, map: f64) -> Option<(String, Vec<String>)> {
        let now = rows.now_ms();
        if let Some(t) = self.with_facts(rows, map, true, |f| town_tip_of(f, now)) {
            return t;
        }
        if !rows.online() || !map.is_finite() {
            return None;
        }
        let seat = rows.seat_at(map as i64 as u32);
        dfo_seats::seat_law::seat_tip_of(seat_of(&seat), now)
    }

    /// `townEcon.js:panelLinesAt(mapId)`: the town panel's lines, none offline or for a town with no economy.
    pub fn panel_lines_at(&mut self, rows: &dyn EconRows, map: f64) -> Vec<String> {
        let now = rows.now_ms();
        self.with_facts(rows, map, false, |f| town_panel_lines_of(f, now)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_is_made_online_and_reads_its_shares() {
        let mut h = TownEconHost::default();
        assert!(h.claim_frame(false, 0.0).intents.is_empty());
        let out = h.claim_frame(true, 1.0);
        assert_eq!(out.intents, vec![ask(SCREEN, "econ", &[])]);
        assert!(h.claim_frame(true, 2.0).intents.is_empty(), "asked once while busy");
        let r = serde_json::json!({ "ok": true, "data": { "towns": [] } });
        h.book_answered("econ", Some(&r));
        assert_eq!(h.share_of(5.0), 0.0);
        assert!(!h.sea_deal(1.0, 1.0));
    }
    use serde_json::json;

    // pkg-winrows-drive
    #[test]
    fn a_town_is_witnessed_once_a_day_and_the_claim_ticks() {
        let mut h = TownEconHost::default();
        let ty = (0..20).map(f64::from).find(|t| is_econ_town(*t)).unwrap();
        assert!(h.witness_day(true, 70.0, ty, 1, 2, 0.0).is_some());
        assert!(h.witness_day(true, 70.0, ty, 1, 2, 1000.0).is_none(), "same day");
        assert!(h.witness_day(true, 70.0, ty, 1, 2, 3.0 * 86_400_000.0).is_some(), "a later day");
        assert_eq!(h.claim_frame(true, 0.0).intents.len(), 1);
        assert!(h.claim_frame(true, 1.0).intents.is_empty());
        assert!(h.claim_frame(false, 1e12).intents.is_empty());
    }

    #[test]
    fn a_reading_is_the_laws() {
        let seat = Value::Null;
        let t = dfo_netrest::laws::town_econ::TownState {
            key: 1.0,
            kind: 0.0,
            day: 1.0,
            seat: &seat,
            raided: false,
            players: 0.0,
            lanes: 0.0,
            regional: 50.0,
        };
        let r = TownEconHost::reading(&t, 50.0);
        assert!((0.0..=100.0).contains(&r.prosperity) && !r.band.is_empty() && !r.line.is_empty());
    }

    // pkg-winrows-legacy2
    struct Econ;
    impl EconRows for Econ {
        fn online(&self) -> bool {
            true
        }
        fn town_of(&self, id: u32) -> Option<TownRow> {
            (id == 7).then(|| TownRow { name: "Gate".into(), px: 300.0, py: 300.0, region: 17.0, kind: 0.0 })
        }
        fn map_at(&self, px: i32, _py: i32) -> Option<f64> {
            (px == 300).then_some(7.0)
        }
    }

    #[test]
    fn the_reading_answers_only_for_an_econ_town_and_a_sale_never_pays_above_the_seat() {
        let mut h = TownEconHost::default();
        let econ = is_econ_town(0.0);
        assert_eq!(h.band_of(&Econ, 7.0).is_some(), econ);
        assert_eq!(h.band_of(&Econ, 8.0), None, "no such town");
        assert_eq!(h.band_at(&Econ, &Port { px: 300, py: 300, ether: true }), None, "past the Veil");
        assert_eq!(h.exchange_at(&Econ, &Port { px: 300, py: 300, ether: false }).is_some(), econ);
        struct Off;
        impl EconRows for Off {}
        assert_eq!(h.shop_factor(&Off, Some(7.0), "Sell", 1.4), 1.0);
    }

    #[test]
    fn a_bay_port_counts_no_lane_across_the_edge() {
        let mut h = TownEconHost::default();
        let (bay, past) = ((300, 300), (-900, 300));
        assert!(dfo_terrain::in_bay(bay.0, bay.1) && !dfo_terrain::in_bay(past.0, past.1));
        let lanes = [(bay, past), (bay, (310, 300))];
        assert_eq!(h.lanes_at(bay.0, bay.1, 1, &lanes), 1);
        assert_eq!(h.lanes_at(past.0, past.1, 1, &lanes), 1);
        assert_eq!(h.lanes_at(bay.0, bay.1, 2, &[]), 0, "counted again on a new generation");
    }

    #[test]
    fn a_band_is_kept_for_its_day_once_heard() {
        let mut h = TownEconHost::default();
        assert_eq!(h.market_band_of(1.0, 5, false, || Some("low".into())), Some("low".into()));
        assert_eq!(h.market_band_of(1.0, 5, true, || Some("high".into())), Some("high".into()));
        assert_eq!(h.market_band_of(1.0, 5, true, || Some("low".into())), Some("high".into()), "the day's band stands");
        assert_eq!(h.market_band_of(1.0, 6, true, || None), None);
    }

    #[test]
    fn the_town_word_goes_to_the_service() {
        let h = TownEconHost::default();
        assert!(h.command("hello", true, None).is_none());
        assert_eq!(
            h.command("/town strike 12", true, None).map(|o| o.intents),
            Some(vec![ask(SCREEN, "strike", &["12"])])
        );
        assert_eq!(h.command("/town strike 12", false, None).map(|o| o.says.len()), Some(1));
        assert_eq!(
            TownEconHost::struck(&json!({ "ok": true, "data": { "reports": 3 } }), "12"),
            "Town 12 is struck from the registry (3 reports)."
        );
        assert!(h.witness(true, 5.0, 99.0, 0, 0).is_none(), "no economy there");
    }

    // pkg-winrows-econtips
    #[test]
    fn the_card_and_the_panel_read_the_town() {
        let mut h = TownEconHost::default();
        if !is_econ_town(0.0) {
            return;
        }
        let (title, lines) = h.tip_at(&Econ, 7.0).expect("a card");
        assert_eq!(title, "Gate");
        assert_eq!(lines.len(), 2, "economy and prices; seats unknown, no area line");
        assert_eq!(h.panel_lines_at(&Econ, 7.0), lines, "no seat, no area: the economy lines alone");
        assert!(h.panel_lines_at(&Econ, 8.0).is_empty());
        struct Seats;
        impl EconRows for Seats {
            fn online(&self) -> bool {
                true
            }
            fn town_of(&self, id: u32) -> Option<TownRow> {
                Econ.town_of(id)
            }
            fn seats(&self) -> Option<Vec<Value>> {
                Some(vec![])
            }
            fn patrons_in(&self, _r: f64) -> Vec<Value> {
                vec![json!({ "name": "A", "tag": "a" })]
            }
        }
        let (_, lines) = h.tip_at(&Seats, 7.0).unwrap();
        assert_eq!(lines[2], "No guild holds this area.");
        assert!(lines[3].contains("A <a>"));
        assert_eq!(h.panel_lines_at(&Seats, 7.0).len(), 2, "a null area leaves control out");
    }

    // pkg-winrows-wtwin
    #[test]
    fn a_town_line_is_claimed_and_chat_passes() {
        let send = |t: &str| {
            dfo_intent::Intent::Ui(dfo_intent::UiAsk {
                screen: "chat".into(),
                verb: "Send".into(),
                args: vec!["local".into(), t.into()],
            })
        };
        let mut h = TownEconHost::default();
        let left = h.claim(vec![send("/town audit"), send("hello"), send("/town strike 12")]);
        assert_eq!(left, vec![send("hello")]);
        assert_eq!(h.typed, vec!["/town audit".to_string(), "/town strike 12".to_string()]);
    }

    // pkg-winrows-econday
    #[test]
    fn the_page_turns_its_day_inside_the_spread_once_a_run() {
        let t = super::day_turn_ms();
        assert!((0.0..super::DAY_TURN_SPREAD_MS).contains(&t));
        assert_eq!(super::day_turn_ms(), t, "chosen once");
    }

    #[test]
    fn the_books_store_outlives_the_page_on_this_device() {
        use dfo_rulesp::town_book::TownBookHost;
        let dir = std::env::temp_dir().join(format!("dfo-econday-{}", std::process::id()));
        let f = dir.join("townecon.json");
        let mut a = super::BookPage::default();
        a.keep_in(Some(f.clone()));
        a.set_item("townecon.towns", "{\"1\":5}".into());
        let mut b = super::BookPage::default();
        b.keep_in(Some(f));
        assert_eq!(b.get_item("townecon.towns").as_deref(), Some("{\"1\":5}"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_books_clock_is_the_walls_once_fed() {
        let mut h = TownEconHost::default();
        h.page().wall_ms = 1.7e12;
        let _ = h.claim_frame(true, 5.0);
        assert_eq!(h.page().now_ms, 1.7e12);
    }
}
