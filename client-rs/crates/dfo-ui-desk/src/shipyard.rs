//! The shipmaster's window (`src/ui/shipyardWindow.js`): five pages on the page kit, a tab each. Ships for sale, your
//! fleet, the shipwright, refits and the crew hall.
//!
//! The model and every act are the host's (the JS's scenes/shipyardHost.js), read through [`ShipyardState`]. A press
//! answers a [`ShipyardRequest`], and the host's answer comes back through [`ShipyardWindow::answer`]. An act that
//! cannot be taken back (a ship bought or sold, a hand paid off) asks once and goes on the next press of the same
//! button, never on the click that asked.

use std::collections::HashMap;

use dfo_ui::text::Font;
use dfo_ui_world::fleet::{
    refit_line, refit_row_words, where_words, RefitOffer, Ship, CREW_ROLES, REFIT_NUMERALS, SHIP_NAME_MAX,
};
use dfo_ui_world::kit::{Cell, Page, PageHit, Row, Tone};
use dfo_ui_world::naval::yard::{yard_text, YardState};
use dfo_ui_world::naval::{gold, plural, ActPage, WIDE_LABEL_W};

/// The pages, in the host's order (scenes/shipyardHost.js SHIPYARD_PAGES).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum YardPage {
    #[default]
    Ships,
    Fleet,
    Yard,
    Refits,
    Crew,
}

pub const SHIPYARD_TABS: [(YardPage, &str); 5] = [
    (YardPage::Ships, "Ships for sale"),
    (YardPage::Fleet, "Your fleet"),
    (YardPage::Yard, "Shipwright"),
    (YardPage::Refits, "Refits"),
    (YardPage::Crew, "Crew Hall"),
];

/// How long (ms) the second press of a two-press act must wait after the first.
pub const CONFIRM_MS: f64 = 350.0;
/// crewHall.js CREW_SIGN_TEXT.asking and .unread.
pub const CREW_ASKING: &str = "The crewmaster checks the roster.";
pub const CREW_UNREAD: &str = "The crewmaster cannot check the roster now. Try again.";

/// A hull on the slips.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ForSale {
    pub hull: u32,
    pub name: String,
    pub line: String,
    pub length: f64,
    pub beam: f64,
    pub crew: i64,
    pub hands: i64,
    pub guns: i64,
    pub barrels: bool,
    pub ram: bool,
    pub hull_hp: i64,
    pub sail_hp: i64,
    /// She ties up at the quay; a big ship anchors off.
    pub docks: bool,
    pub asked: f64,
    /// Why she can't be bought, or `None`.
    pub why: Option<String>,
}

/// One ship of yours, as the yard sees her: the Fleet page's card, her worth and the shipmaster's offer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FleetRow {
    pub ship: Ship,
    pub worth: f64,
    pub offer: f64,
    /// Why she can't be sold, or `None`.
    pub sell: Option<String>,
}

/// One named hand on the chosen ship.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CrewHand {
    pub name: String,
    pub role: String,
    pub bard: bool,
    pub ashore: bool,
    pub female: bool,
    pub fights: i64,
    pub boardings: i64,
}

/// A sailor at the crewmaster's table.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recruit {
    pub id: String,
    pub name: String,
    pub grade_label: String,
    pub trade: String,
    pub class_name: String,
    pub female: bool,
    pub fights: i64,
    pub boardings: i64,
    pub line: String,
    /// The deck is full: he signs on in a hand's place.
    pub swap: bool,
    pub fee: f64,
    /// What this ship's hire comes to, when it differs from the fee.
    pub price: Option<f64>,
    pub why: Option<String>,
}

/// The page's model (shipyardHost.js `model(view)`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShipyardModel {
    pub page: YardPage,
    pub uid: Option<String>,
    pub title: String,
    pub keeper: Option<String>,
    pub gold: f64,
    pub ships: Vec<ForSale>,
    pub fleet: Vec<FleetRow>,
    /// The ships the shipwright, refit and crew pages can choose between, `(uid, label)`.
    pub choices: Vec<(String, String)>,
    /// The chosen ship's label.
    pub ship: Option<String>,
    pub why: Option<String>,
    pub refit: Option<RefitOffer>,
    pub crew_name: Option<String>,
    pub crewmaster: Option<String>,
    pub hands: Vec<CrewHand>,
    /// Room for another hand, and whether the deck is full.
    pub room_ok: bool,
    pub room_full: bool,
    pub recruits: Vec<Recruit>,
}

pub trait ShipyardState {
    fn model(&self, page: YardPage, uid: Option<&str>) -> ShipyardModel;
    /// The shipwright's offer for the chosen ship, or `None` when there is nothing to work on.
    fn yard(&self) -> Option<&dyn YardState>;
}

/// What the window asks of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum ShipyardRequest {
    Buy(u32),
    Sell(String),
    Summon(String),
    Away(String),
    Rename {
        uid: String,
        name: String,
    },
    /// A yard row (`provision`: a stores or grog row).
    YardBuy {
        id: String,
        provision: bool,
    },
    YardAll,
    Refit {
        uid: String,
        line: String,
    },
    Role {
        uid: String,
        hand: String,
        role: String,
    },
    PayOff {
        uid: String,
        hand: String,
    },
    Hire {
        uid: String,
        id: String,
        replace: Option<String>,
    },
    Exit,
}

/// The host's answer to a request.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    pub ok: bool,
    pub text: String,
    /// A bought ship's page.
    pub page: Option<YardPage>,
    pub uid: Option<String>,
    /// A summons that wants the water clicked: the window makes way.
    pub door: bool,
}

/// `shipCardText`'s words.
#[derive(Debug, Clone, PartialEq)]
pub struct CardText {
    pub figs: String,
    pub note: Option<String>,
    pub press: String,
}

/// `shipCardText`.
pub fn ship_card_text(s: &ForSale) -> CardText {
    let mut figs = vec![format!("{} m long, {} m in the beam", s.length, s.beam)];
    if s.crew > 0 {
        figs.push(format!("a crew of {}, {} named on deck", s.crew, s.hands));
    } else {
        figs.push("no crew (you sail it alone)".into());
    }
    if s.guns > 0 {
        let g = if s.guns == 1 { "gun" } else { "guns" };
        figs.push(format!("{} {g}{}", s.guns, if s.barrels { " and fire barrels" } else { "" }));
    } else if s.barrels {
        figs.push("fire barrels".into());
    }
    if s.ram {
        figs.push("a ram".into());
    }
    let canvas = if s.sail_hp > 0 { format!(", canvas {}", s.sail_hp) } else { String::new() };
    figs.push(format!("hull {}{canvas}", s.hull_hp));
    CardText {
        figs: figs.join(" - "),
        note: (!s.docks).then(|| "Too big for the quay. It anchors off the harbor.".into()),
        press: format!("Buy - {}", gold(s.asked)),
    }
}

/// `fleetRowText`'s sub line and worth line.
pub fn fleet_row_text(r: &FleetRow) -> (String, String, String) {
    let (state, line) = where_words(&r.ship);
    let fits = refit_line(&r.ship.upgrades).map(|f| format!(" Refits: {f}.")).unwrap_or_default();
    let worth = format!("Worth {}. The shipmaster offers {}.{fits}", gold(r.worth), gold(r.offer));
    (format!("{} - {state}", r.ship.hull_name), line, worth)
}

fn record(fights: i64, boardings: i64) -> String {
    format!("{}, {}", plural(fights, "fight", "fights"), plural(boardings, "boarding", "boardings"))
}

/// `recruitText`: who he is, his quote, and the press.
pub fn recruit_text(r: &Recruit) -> (String, String, String) {
    let rec =
        if r.fights > 0 || r.boardings > 0 { record(r.fights, r.boardings) } else { "never been in a fight".into() };
    let who =
        format!("{} {} - {}, {} has {rec}.", r.grade_label, r.trade, r.class_name, if r.female { "she" } else { "he" });
    let press = format!("{} - {}", if r.swap { "Sign on in place" } else { "Sign on" }, gold(r.price.unwrap_or(r.fee)));
    (who, format!("\"{}\"", r.line), press)
}

/// A press inside the window: the host's requests, and the window's own steps.
#[derive(Debug, Clone, PartialEq)]
pub enum YardPress {
    Ask(ShipyardRequest),
    /// The first press of a two-press act: its key, the question, and the act.
    Confirm(String, String, ShipyardRequest),
    Choose(String),
    StartRename(String),
    SaveName,
    /// Step a hand's post (`hand`), or the hand a recruit replaces (`recruit`).
    Post {
        hand: String,
    },
    Swap {
        recruit: String,
    },
}

/// The window's own state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShipyardWindow {
    pub page: Page,
    pub view: YardPage,
    pub uid: Option<String>,
    pub note: Option<(String, bool)>,
    confirm: Option<(String, f64)>,
    swap_pick: HashMap<String, String>,
    /// The ship being renamed, and the name typed.
    pub draft: Option<(String, String)>,
    /// A hire is out with the account service: no press is taken.
    pub asking: bool,
}

impl ShipyardWindow {
    pub fn new(page: YardPage) -> ShipyardWindow {
        ShipyardWindow { view: page, ..ShipyardWindow::default() }
    }

    fn confirming(&self, key: &str) -> bool {
        self.confirm.as_ref().is_some_and(|(k, _)| k == key)
    }

    /// The page as it stands now; the host's model moves the page and the chosen ship.
    pub fn build(&mut self, s: &dyn ShipyardState, font: &Font) -> ActPage<YardPress> {
        let m = s.model(self.view, self.uid.as_deref());
        self.view = m.page;
        if m.uid.is_some() {
            self.uid = m.uid.clone();
        }
        let mut p = ActPage::default();
        p.view.title = m.title.clone();
        p.view.tabs = SHIPYARD_TABS
            .iter()
            .map(|(id, l)| if *id == YardPage::Crew { m.crew_name.clone().unwrap_or((*l).into()) } else { (*l).into() })
            .collect();
        p.view.tab = SHIPYARD_TABS.iter().position(|(id, _)| *id == m.page).unwrap_or(0);
        let keeper = m.keeper.as_ref().map_or("The shipmaster".into(), |k| format!("{k}, the shipmaster"));
        p.row(Row { label: format!("{keeper} - your purse: {}", gold(m.gold)), tone: Tone::Dim, ..Row::default() });
        p.view.foot = self.note.as_ref().map(|n| n.0.clone()).unwrap_or_default();
        match m.page {
            YardPage::Ships => self.ships_page(&mut p, &m, font),
            YardPage::Fleet => self.fleet_page(&mut p, &m, font),
            YardPage::Yard => self.yard_page(&mut p, &m, s, font),
            YardPage::Refits => self.refits_page(&mut p, &m, font),
            YardPage::Crew => self.crew_page(&mut p, &m, font),
        }
        p
    }

    fn section(p: &mut ActPage<YardPress>, label: &str, count: &str) {
        let sep = if count.is_empty() { String::new() } else { format!(" ({count})") };
        p.row(Row::title(format!("{label}{sep}")));
    }

    fn chooser(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel) {
        if m.choices.len() < 2 {
            return;
        }
        for (uid, label) in &m.choices {
            let on = Some(uid) == m.uid.as_ref();
            let row =
                Row { selected: on, ..Row::plain(label, vec![Cell::Button { label: "Choose".into(), enabled: !on }]) };
            p.push(row, vec![(!on).then(|| YardPress::Choose(uid.clone()))]);
        }
    }

    fn ships_page(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel, font: &Font) {
        let w = WIDE_LABEL_W;
        Self::section(p, "Ships for sale", &format!("{} on the slips", m.ships.len()));
        for s in &m.ships {
            let t = ship_card_text(s);
            p.row(Row::plain(s.name.to_uppercase(), vec![]));
            p.text(font, &s.line, Tone::Plain, w);
            p.text(font, &t.figs, Tone::Dim, w);
            if let Some(n) = &t.note {
                p.text(font, n, Tone::Dim, w);
            }
            if let Some(why) = &s.why {
                p.text(font, why, Tone::Bad, w);
            }
            let key = format!("buy:{}", s.hull);
            let label = if self.confirming(&key) { format!("Yes - buy for {}", gold(s.asked)) } else { t.press };
            let ask = format!("Buy the {} for {}? Press again to confirm.", s.name, gold(s.asked));
            p.push(
                Row::plain(label, vec![Cell::Button { label: "Buy".into(), enabled: s.why.is_none() }]),
                vec![s.why.is_none().then_some(YardPress::Confirm(key, ask, ShipyardRequest::Buy(s.hull)))],
            );
        }
    }

    fn fleet_page(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel, font: &Font) {
        let w = WIDE_LABEL_W;
        let count = if m.fleet.is_empty() { "none".into() } else { plural(m.fleet.len() as i64, "ship", "ships") };
        Self::section(p, "Your fleet", &count);
        if m.fleet.is_empty() {
            p.text(font, "You don't own a ship. The shipmaster has a few for sale.", Tone::Plain, w);
        }
        for r in &m.fleet {
            let sh = &r.ship;
            let (sub, line, worth) = fleet_row_text(r);
            p.row(Row::plain(sh.label.to_uppercase(), vec![]));
            p.text(font, &sub, Tone::Dim, w);
            p.text(font, &line, Tone::Plain, w);
            p.text(font, &worth, Tone::Plain, w);
            if let Some(sell) = &r.sell {
                p.text(font, sell, Tone::Bad, w);
            }
            let key = format!("sell:{}", sh.uid);
            let sell_label =
                if self.confirming(&key) { format!("Yes - sell for {}", gold(r.offer)) } else { "Sell".into() };
            let ask = format!("Sell {} for {}? This can't be undone. Press again to confirm.", sh.label, gold(r.offer));
            let (summon, away) = (sh.can.summon.is_none(), sh.can.away.is_none());
            p.push(
                Row::plain(
                    "",
                    vec![
                        Cell::Button { label: sell_label, enabled: r.sell.is_none() },
                        Cell::Button { label: "Bring here".into(), enabled: summon },
                        Cell::Button { label: "Lay up".into(), enabled: away },
                    ],
                ),
                vec![
                    r.sell.is_none().then(|| YardPress::Confirm(key, ask, ShipyardRequest::Sell(sh.uid.clone()))),
                    summon.then(|| YardPress::Ask(ShipyardRequest::Summon(sh.uid.clone()))),
                    away.then(|| YardPress::Ask(ShipyardRequest::Away(sh.uid.clone()))),
                ],
            );
            match &self.draft {
                Some((uid, text)) if *uid == sh.uid => p.push(
                    Row::plain(format!("Name: {text}_"), vec![Cell::Button { label: "Rename".into(), enabled: true }]),
                    vec![Some(YardPress::SaveName)],
                ),
                _ => p.push(
                    Row::plain(
                        format!("Name: {}", sh.name.clone().unwrap_or_default()),
                        vec![Cell::Button { label: "Rename".into(), enabled: true }],
                    ),
                    vec![Some(YardPress::StartRename(sh.uid.clone()))],
                ),
            }
        }
    }

    fn yard_page(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel, s: &dyn ShipyardState, font: &Font) {
        let w = WIDE_LABEL_W;
        Self::section(p, "The shipwright", m.ship.as_deref().unwrap_or(""));
        self.chooser(p, m);
        let Some(yard) = s.yard() else {
            let why = m.why.as_deref().unwrap_or("The shipwright has nothing to work on.");
            p.text(font, why, Tone::Plain, w);
            return;
        };
        let t = yard_text(yard);
        p.text(font, &t.lede, Tone::Plain, w);
        let rows = t.rows.iter().map(|r| (r, false)).chain(t.provisions.iter().map(|r| (r, true)));
        for (r, provision) in rows {
            p.push(
                Row::plain(
                    format!("{} - {}", r.label, r.state),
                    vec![Cell::Button { label: r.press.clone(), enabled: r.can }],
                ),
                vec![r.can.then(|| YardPress::Ask(ShipyardRequest::YardBuy { id: r.id.clone(), provision }))],
            );
        }
        if let Some(whole) = &t.whole {
            p.button("", whole.clone(), t.can_whole, YardPress::Ask(ShipyardRequest::YardAll));
        }
    }

    fn refits_page(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel, font: &Font) {
        let w = WIDE_LABEL_W;
        Self::section(p, "Refits", m.ship.as_deref().unwrap_or(""));
        self.chooser(p, m);
        let Some(o) = &m.refit else {
            p.text(font, m.why.as_deref().unwrap_or("No ship to refit."), Tone::Plain, w);
            return;
        };
        if let Some(why) = &o.why {
            p.text(font, why, Tone::Plain, w);
        }
        for r in &o.rows {
            let words = refit_row_words(r);
            p.row(Row::plain(words.name.to_uppercase(), vec![]));
            p.text(font, &words.gain, Tone::Dim, w);
            let mid = if r.next.is_some() {
                [&words.asks, &words.melt, &words.lock].into_iter().flatten().cloned().collect::<Vec<_>>().join(" ")
            } else {
                "This upgrade line is complete.".into()
            };
            p.text(font, &mid, Tone::Plain, w);
            let can = r.next.is_some() && r.afford && o.why.is_none();
            let label = if r.next.is_some() {
                format!("Refit - {}", REFIT_NUMERALS[(r.tier + 1).min(12)])
            } else {
                "Done".into()
            };
            let ask = m.uid.clone().map(|uid| YardPress::Ask(ShipyardRequest::Refit { uid, line: r.id.clone() }));
            p.push(Row::plain("", vec![Cell::Button { label, enabled: can }]), vec![ask.filter(|_| can)]);
        }
    }

    fn crew_page(&self, p: &mut ActPage<YardPress>, m: &ShipyardModel, font: &Font) {
        let w = WIDE_LABEL_W;
        let cm = m.crewmaster.as_ref().map(|c| format!("Crewmaster: {c}")).unwrap_or_default();
        Self::section(p, m.crew_name.as_deref().unwrap_or("Crew Hall"), &cm);
        self.chooser(p, m);
        if let Some(why) = &m.why {
            p.text(font, why, Tone::Plain, w);
        }
        let uid = m.uid.clone().unwrap_or_default();
        if let Some(label) = &m.ship {
            let room = if m.room_ok {
                "a place for another"
            } else if m.room_full {
                "the deck is full"
            } else {
                "no place"
            };
            Self::section(p, &format!("{label}'s hands"), room);
            for h in &m.hands {
                let ashore = if h.ashore { " - ashore with you" } else { "" };
                p.push(
                    Row::plain(h.name.to_uppercase(), vec![Cell::Step(h.role.clone())]),
                    vec![Some(YardPress::Post { hand: h.name.clone() })],
                );
                p.text(font, &format!("{}{ashore}", record(h.fights, h.boardings)), Tone::Dim, w);
                let key = format!("payoff:{uid}:{}", h.name);
                let (her, she) = if h.female { ("her", "She") } else { ("him", "He") };
                let btn = if self.confirming(&key) { format!("Yes - pay {her} off") } else { "Pay off".into() };
                let ask = format!("Pay off {}? {she} leaves {label} for good. Press again.", h.name);
                let req = ShipyardRequest::PayOff { uid: uid.clone(), hand: h.name.clone() };
                p.push(
                    Row::plain(
                        if h.ashore { "Ashore with you" } else { "" },
                        vec![Cell::Button { label: btn, enabled: !h.ashore }],
                    ),
                    vec![(!h.ashore).then_some(YardPress::Confirm(key, ask, req))],
                );
            }
        }
        let count = if m.recruits.is_empty() { "none".into() } else { format!("{} at the table", m.recruits.len()) };
        Self::section(p, "Looking for a berth", &count);
        let lede = if m.recruits.is_empty() {
            "No one is looking for a berth today. Come back tomorrow."
        } else {
            "Sailors at the crewmaster's table, looking for a berth today:"
        };
        p.text(font, lede, Tone::Plain, w);
        let free: Vec<&CrewHand> = m.hands.iter().filter(|h| !h.ashore).collect();
        for r in &m.recruits {
            let (who, quote, press) = recruit_text(r);
            p.row(Row::plain(r.name.to_uppercase(), vec![]));
            p.text(font, &who, Tone::Dim, w);
            p.text(font, &quote, Tone::Plain, w);
            if let Some(why) = &r.why {
                p.text(font, why, Tone::Bad, w);
            }
            let can = r.why.is_none();
            if r.swap && !free.is_empty() {
                let chosen = self.swap_choice(r, &free);
                let h = free.iter().find(|h| h.name == chosen).expect("chosen is one of the free hands");
                p.push(
                    Row::plain(format!("in place of {}, {}", h.name, h.role), vec![Cell::Step(h.name.clone())]),
                    vec![Some(YardPress::Swap { recruit: r.id.clone() })],
                );
                let req = ShipyardRequest::Hire { uid: uid.clone(), id: r.id.clone(), replace: Some(chosen) };
                p.push(
                    Row::plain(press, vec![Cell::Button { label: "Sign on".into(), enabled: can }]),
                    vec![can.then_some(YardPress::Ask(req))],
                );
            } else {
                let req = ShipyardRequest::Hire { uid: uid.clone(), id: r.id.clone(), replace: None };
                p.push(
                    Row::plain(press, vec![Cell::Button { label: "Sign on".into(), enabled: can }]),
                    vec![can.then_some(YardPress::Ask(req))],
                );
            }
        }
    }

    /// The hand a swapping recruit replaces: the one picked, else the newest free hand.
    fn swap_choice(&self, r: &Recruit, free: &[&CrewHand]) -> String {
        match self.swap_pick.get(&r.id) {
            Some(n) if free.iter().any(|h| h.name == *n) => n.clone(),
            _ => free.last().map(|h| h.name.clone()).unwrap_or_default(),
        }
    }

    /// A press on the built page at `now` (ms).
    pub fn press(
        &mut self,
        s: &dyn ShipyardState,
        built: &ActPage<YardPress>,
        hit: PageHit,
        now: f64,
    ) -> Option<ShipyardRequest> {
        match hit {
            PageHit::Close => return Some(ShipyardRequest::Exit),
            PageHit::Tab(i) => {
                if let Some((id, _)) = SHIPYARD_TABS.get(i) {
                    self.view = *id;
                    self.page = Page::default();
                    self.confirm = None;
                    self.note = None;
                }
                return None;
            }
            _ => {}
        }
        if self.asking {
            return None;
        }
        let dir = if let PageHit::Cell { dir, .. } = hit { dir } else { 0 };
        match built.request(hit)? {
            YardPress::Ask(r) => {
                self.confirm = None;
                Some(r)
            }
            YardPress::Confirm(key, ask, r) => {
                if let Some((k, at)) = &self.confirm {
                    if *k == key {
                        if now - at >= CONFIRM_MS {
                            self.confirm = None;
                            return Some(r);
                        }
                        return None;
                    }
                }
                self.confirm = Some((key, now));
                self.note = Some((ask, true));
                None
            }
            YardPress::Choose(uid) => {
                self.uid = Some(uid);
                None
            }
            YardPress::StartRename(uid) => {
                let m = s.model(self.view, self.uid.as_deref());
                let name = m.fleet.iter().find(|r| r.ship.uid == uid).and_then(|r| r.ship.name.clone());
                self.draft = Some((uid, name.unwrap_or_default()));
                None
            }
            YardPress::SaveName => self.save_name(),
            YardPress::Post { hand } => {
                let m = s.model(self.view, self.uid.as_deref());
                let h = m.hands.iter().find(|h| h.name == hand)?;
                let roles: Vec<&str> = CREW_ROLES
                    .iter()
                    .copied()
                    .filter(|r| !(h.bard && *r == "Lookout"))
                    .chain(h.bard.then_some("Bard"))
                    .collect();
                let at = roles.iter().position(|r| *r == h.role).unwrap_or(0) as i64;
                let next = roles[(at + if dir == 0 { 1 } else { dir as i64 }).rem_euclid(roles.len() as i64) as usize];
                self.confirm = None;
                Some(ShipyardRequest::Role { uid: m.uid.unwrap_or_default(), hand, role: next.into() })
            }
            YardPress::Swap { recruit } => {
                let m = s.model(self.view, self.uid.as_deref());
                let free: Vec<&CrewHand> = m.hands.iter().filter(|h| !h.ashore).collect();
                let r = m.recruits.iter().find(|r| r.id == recruit)?;
                let at = free.iter().position(|h| h.name == self.swap_choice(r, &free)).unwrap_or(0) as i64;
                let step = if dir == 0 { 1 } else { dir as i64 };
                let next = free[(at + step).rem_euclid(free.len() as i64) as usize].name.clone();
                self.swap_pick.insert(recruit, next);
                None
            }
        }
    }

    fn save_name(&mut self) -> Option<ShipyardRequest> {
        let (uid, name) = self.draft.take()?;
        self.confirm = None;
        Some(ShipyardRequest::Rename { uid, name })
    }

    /// Typing into the name field: characters, Backspace, Enter renames. Escape with no field open leaves.
    pub fn key(&mut self, code: &str, ch: Option<char>) -> Option<ShipyardRequest> {
        let Some((_, text)) = self.draft.as_mut() else {
            return (code == "Escape").then_some(ShipyardRequest::Exit);
        };
        match code {
            "Enter" => return self.save_name(),
            "Escape" => self.draft = None,
            "Backspace" => {
                text.pop();
            }
            _ => {
                if let Some(c) = ch.filter(|c| !c.is_control()) {
                    if text.chars().count() < SHIP_NAME_MAX {
                        text.push(c);
                    }
                }
            }
        }
        None
    }

    /// A hire went out to the account service: say so, and take no press until it answers.
    pub fn ask_out(&mut self) {
        self.asking = true;
        self.note = Some((CREW_ASKING.into(), false));
    }

    /// The host's answer (`None`: the account service could not be read). `true`: the window makes way for a door.
    pub fn answer(&mut self, r: Option<Answer>) -> bool {
        self.asking = false;
        let r = r.unwrap_or(Answer { text: CREW_UNREAD.into(), ..Answer::default() });
        if r.door {
            return true;
        }
        if !r.text.is_empty() {
            self.note = Some((r.text.clone(), !r.ok));
        }
        if r.ok {
            if let Some(p) = r.page {
                self.view = p;
                if r.uid.is_some() {
                    self.uid = r.uid;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_words_match_the_js() {
        let s = ForSale {
            length: 18.0,
            beam: 5.0,
            crew: 6,
            hands: 2,
            guns: 1,
            barrels: true,
            ram: true,
            hull_hp: 300,
            sail_hp: 120,
            asked: 12500.0,
            ..ForSale::default()
        };
        let t = ship_card_text(&s);
        assert_eq!(
            t.figs,
            "18 m long, 5 m in the beam - a crew of 6, 2 named on deck - 1 gun and fire barrels - a ram - hull 300, canvas 120"
        );
        assert_eq!(t.press, "Buy - 12,500 gold");
        assert!(t.note.is_some());
    }

    #[test]
    fn recruit_words() {
        let r = Recruit {
            grade_label: "Able".into(),
            trade: "Gunner".into(),
            class_name: "Warrior".into(),
            female: true,
            fights: 1,
            line: "Aye.".into(),
            fee: 80.0,
            price: Some(120.0),
            swap: true,
            ..Recruit::default()
        };
        let (who, quote, press) = recruit_text(&r);
        assert_eq!(who, "Able Gunner - Warrior, she has 1 fight, 0 boardings.");
        assert_eq!(quote, "\"Aye.\"");
        assert_eq!(press, "Sign on in place - 120 gold");
    }

    struct One;
    impl ShipyardState for One {
        fn model(&self, _: YardPage, _: Option<&str>) -> ShipyardModel {
            ShipyardModel {
                title: "Port".into(),
                ships: vec![ForSale { hull: 2, name: "Cog".into(), docks: true, asked: 900.0, ..ForSale::default() }],
                ..ShipyardModel::default()
            }
        }
        fn yard(&self) -> Option<&dyn YardState> {
            None
        }
    }

    #[test]
    fn a_purchase_needs_a_second_press_after_the_wait() {
        let mut w = ShipyardWindow::new(YardPage::Ships);
        let font_less = |w: &mut ShipyardWindow| {
            let m = One.model(w.view, None);
            let mut p = ActPage::default();
            w.ships_page(&mut p, &m, &test_font());
            p
        };
        let p = font_less(&mut w);
        let row = p.acts.iter().position(|a| a.first().is_some_and(|x| x.is_some())).unwrap();
        let hit = PageHit::Cell { row, cell: 0, dir: 0 };
        assert_eq!(w.press(&One, &p, hit, 1000.0), None);
        assert!(w.note.as_ref().unwrap().1);
        assert_eq!(w.press(&One, &p, hit, 1100.0), None, "too soon: a double click buys nothing");
        assert_eq!(w.press(&One, &p, hit, 1400.0), Some(ShipyardRequest::Buy(2)));
    }

    fn test_font() -> Font {
        crate::test_font()
    }
}
