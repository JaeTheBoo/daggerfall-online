//! The Sigil Broker's window (`src/ui/brokerWindow.js`): the day's offers, each its name, its set and tier, its price
//! in Deadlands Embers and a Buy that says why not ("Need 3 more", "Bought", "Gone"); the account's Insignia (titles,
//! auras, the Aura Armory) with Buy, Wear or Take off; the Battlemage's Panoply, one piece a week; the purse and the
//! time to new stock in the header, and the last word of a sale under them. A row pressed shows its card under it.
//! Drawn with the classic [`page`](dfo_ui::page) kit.
//!
//! The stock, the purse and each offer's state come through [`BrokerState`]; a press answers a [`BrokerIntent`]. A
//! refused press says its reason on the note line and asks nothing (`refusePress`). The labels' "Need N more" is the
//! JS's own subtraction for the button's words; the service still decides the sale. Departures: the pictures, the
//! tier frames, the insignia's preview canvas and the set and sigil blocks of the card are not drawn; the card's lines
//! are the state's ([`BrokerState::card`]).

use crate::market::Lines;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row};
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// `stonesText` (src/systems/sigil/sigilBroker.js): "1 Deadlands Ember", "3 Deadlands Embers".
pub fn stones_text(n: i64) -> String {
    format!("{n} Deadlands Ember{}", if n == 1 { "" } else { "s" })
}

/// `brokerTurnText`: "5h 12m", "38m".
pub fn broker_turn_text(ms: f64) -> String {
    let m = (ms / 60_000.0).ceil().max(0.0) as i64;
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

/// `purseText`.
pub fn purse_text(have: i64, locked: i64) -> String {
    if locked > 0 {
        format!("{} · {locked} locked", stones_text(have))
    } else {
        stones_text(have)
    }
}

/// `BROKER_SOLD`.
pub fn broker_sold(name: &str, price: i64) -> String {
    format!("Bought: {name}, for {}.", stones_text(price))
}

/// `BROKER_REFUSALS` (src/systems/sigil/sigilBroker.js): the whole reason a Buy cannot.
pub fn broker_refusal(reason: &str) -> &'static str {
    match reason {
        "bought" => "You bought this one today. You can buy each piece once a day.",
        "stones" => "Not enough Deadlands Embers",
        "gone" => "No longer in stock",
        "heavy" => "Too heavy to carry",
        _ => "The Broker will not sell that.",
    }
}

pub const INSIGNIA_HEAD: &str = "Insignia";
pub const INSIGNIA_SUB: &str = "Account-wide. Bought once.";
pub const PANOPLY_HEAD: &str = "The Battlemage's Panoply";
pub const PANOPLY_SUB: &str = "One a week.";
/// `PANOPLY_NAMES` and `PANOPLY_KINDS`, in `EG_PANOPLY_IDS`' order.
pub const PANOPLY: [(&str, &str, &str); 9] = [
    ("panoply-warhelm", "The Battlemage's Warhelm", "Helm"),
    ("panoply-right-pauldron", "The Battlemage's Right Pauldron", "Pauldron"),
    ("panoply-left-pauldron", "The Battlemage's Left Pauldron", "Pauldron"),
    ("panoply-cuirass", "The Battlemage's Cuirass", "Cuirass"),
    ("panoply-gauntlets", "The Battlemage's Gauntlets", "Gauntlets"),
    ("panoply-greaves", "The Battlemage's Greaves", "Greaves"),
    ("panoply-boots", "The Battlemage's Boots", "Boots"),
    ("panoply-shield", "The Spire-Shield", "Kite Shield"),
    ("panoply-saber", "The Spire-Saber", "Saber"),
];
pub const PANOPLY_CARD: [&str; 2] = [
    "The war-gear the Imperial Battlemages wore in the Spire, taken by the Kyn. A Sigil Set of Mithril.",
    "Paid from your account's embers. One piece a week, of your choosing.",
];

/// An offer's state (`brokerOfferState`): whether it may be bought, else why (`bought`, `stones`, `gone`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OfferState {
    pub ok: bool,
    pub reason: String,
}

/// One of the day's offers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrokerOffer {
    pub name: String,
    /// "Dagon's Set · Legendary".
    pub set_line: String,
    pub price: i64,
    pub state: OfferState,
}

/// `buyLabel`.
pub fn buy_label(o: &BrokerOffer, have: i64) -> String {
    if o.state.ok {
        return "Buy".into();
    }
    match o.state.reason.as_str() {
        "stones" => format!("Need {} more", o.price - have),
        "bought" => "Bought".into(),
        _ => "Gone".into(),
    }
}

/// An insignia as the account holds it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Insignia {
    pub name: String,
    /// "title", "aura" or "armory".
    pub kind: String,
    /// Its line in the row: `INSIGNIA_LINE`'s, or the Armory's "Aura Armory · Helm".
    pub line: String,
    pub price: i64,
    pub owned: bool,
    pub worn: bool,
}

/// `insigniaLabel`.
pub fn insignia_label(g: &Insignia, have: i64, busy: bool, pending: bool) -> String {
    if pending {
        return if g.owned { "A moment..." } else { "Buying..." }.into();
    }
    if g.owned {
        return if g.worn { "Take off" } else { "Wear" }.into();
    }
    if busy || have >= g.price {
        "Buy".into()
    } else {
        format!("Need {} more", g.price - have)
    }
}

/// A Panoply row (`panoplyRows`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PanoplyRow {
    pub name: &'static str,
    pub kind: &'static str,
    /// This week's piece is this one.
    pub bought: bool,
    /// This week's piece is taken.
    pub spent: bool,
}

/// `panoplyRows` off the week's sale: the piece bought this week, `None` while unknown or none.
pub fn panoply_rows(piece: Option<&str>) -> Vec<PanoplyRow> {
    PANOPLY
        .iter()
        .map(|(id, name, kind)| PanoplyRow { name, kind, bought: piece == Some(*id), spent: piece.is_some() })
        .collect()
}

/// `panoplyLabel`; `price` is the sink's embers.
pub fn panoply_label(r: &PanoplyRow, have: i64, price: i64, pending: bool) -> String {
    if pending {
        "Buying...".into()
    } else if r.bought {
        "Bought".into()
    } else if r.spent {
        "Next week".into()
    } else if have >= price {
        "Buy".into()
    } else {
        format!("Need {} more", price - have)
    }
}

/// `panoplyWhy`: the whole reason where the Panoply's button cannot buy ("" where it can).
pub fn panoply_why(r: &PanoplyRow, have: i64, price: i64) -> String {
    if r.bought {
        "Bought this week".into()
    } else if r.spent {
        "One a week. This week's is bought".into()
    } else if have >= price {
        String::new()
    } else {
        broker_refusal("stones").into()
    }
}

/// What the window may press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokerPick {
    Offer(usize),
    Insignia(usize),
    Panoply(usize),
}

/// The Broker's reads.
pub trait BrokerState {
    fn offers(&self) -> Vec<BrokerOffer>;
    /// The embers a sale may take, and those locked out of it.
    fn purse(&self) -> (i64, i64);
    /// Milliseconds to the turn of the day.
    fn turns_in_ms(&self) -> f64;
    fn insignia(&self) -> Vec<Insignia> {
        vec![]
    }
    /// The week's Panoply sale: `None` hides the part, `Some(None)` is no piece bought yet.
    fn panoply(&self) -> Option<Option<&'static str>> {
        None
    }
    /// The Panoply's price in embers (`EG_SINK_EMBERS`), as the server states it.
    fn panoply_price(&self) -> i64;
    /// An insignia or Panoply sale under way.
    fn pending(&self) -> Option<BrokerPick> {
        None
    }
    /// The picked row's card lines (its tier's lines, its set's).
    fn card(&self, pick: BrokerPick) -> Vec<String>;
    /// The last word of a sale.
    fn word(&self) -> String {
        String::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokerIntent {
    None,
    Close,
    BuyOffer(usize),
    BuyInsignia(usize),
    /// Wear or take off an owned insignia.
    WearInsignia(usize),
    BuyPanoply(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Pick(BrokerPick),
}

#[derive(Debug, Default)]
pub struct BrokerWindow {
    pub picked: Option<BrokerPick>,
    /// The note line: a refused press's reason.
    pub note: Option<String>,
    kit: Page,
}

impl BrokerWindow {
    fn view(&self, s: &dyn BrokerState) -> (PageView, Vec<Act>) {
        let mut l = Lines::new();
        let (have, locked) = s.purse();
        l.push(Row::note(format!("New stock in {}", broker_turn_text(s.turns_in_ms()))), Act::None);
        l.push(Row::plain(purse_text(have, locked), vec![]), Act::None);
        let pending = s.pending();
        // the price stands on the line under the name: a cell cuts "12 Deadlands Embers"
        let row = |l: &mut Lines<Act>, pick: BrokerPick, name: &str, price: String, button: String, sub: &str| {
            let mut r = Row::plain(name, vec![Cell::Button { label: button, enabled: true }]);
            r.selected = self.picked == Some(pick);
            l.push(r, Act::Pick(pick));
            l.push(Row::note(if sub.is_empty() { price } else { format!("{sub} \u{b7} {price}") }), Act::None);
            if self.picked == Some(pick) {
                for line in s.card(pick) {
                    l.note(&line, Act::None);
                }
            }
        };
        for (i, o) in s.offers().iter().enumerate() {
            row(&mut l, BrokerPick::Offer(i), &o.name, stones_text(o.price), buy_label(o, have), &o.set_line);
        }
        let insignia = s.insignia();
        if !insignia.is_empty() {
            l.title(INSIGNIA_HEAD, Act::None);
            l.note(INSIGNIA_SUB, Act::None);
        }
        let busy = matches!(pending, Some(BrokerPick::Insignia(_)));
        for (i, g) in insignia.iter().enumerate() {
            let pick = BrokerPick::Insignia(i);
            let price = match (g.owned, g.worn) {
                (true, true) => "Worn".into(),
                (true, false) => "Owned".into(),
                _ => stones_text(g.price),
            };
            let label = insignia_label(g, have, busy, pending == Some(pick));
            row(&mut l, pick, &g.name, price, label, &g.line);
        }
        if let Some(week) = s.panoply() {
            let price = s.panoply_price();
            l.title(&format!("{PANOPLY_HEAD} - {}. {PANOPLY_SUB}", stones_text(price)), Act::None);
            for (i, p) in panoply_rows(week).iter().enumerate() {
                let pick = BrokerPick::Panoply(i);
                let shown = if p.bought { "Bought".into() } else { stones_text(price) };
                let label = panoply_label(p, have, price, pending == Some(pick));
                row(&mut l, pick, p.name, shown, label, p.kind);
            }
        }
        let foot = self.note.clone().unwrap_or_else(|| s.word());
        (PageView { title: "The Sigil Broker".into(), tabs: vec![], tab: 0, rows: l.rows, foot }, l.acts)
    }

    pub fn click(&mut self, s: &dyn BrokerState, vx: f64, vy: f64) -> BrokerIntent {
        let (v, acts) = self.view(s);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => BrokerIntent::Close,
            Some(PageHit::Cell { row, .. }) => match acts[row] {
                Act::Pick(p) => self.press(s, p),
                Act::None => BrokerIntent::None,
            },
            Some(PageHit::Row(row)) => {
                if let Act::Pick(p) = acts[row] {
                    self.picked = if self.picked == Some(p) { None } else { Some(p) };
                }
                BrokerIntent::None
            }
            _ => BrokerIntent::None,
        }
    }

    /// A Buy, Wear or Take off; a refused one says why on the note line and asks nothing.
    fn press(&mut self, s: &dyn BrokerState, p: BrokerPick) -> BrokerIntent {
        let (have, _) = s.purse();
        self.note = None;
        let refused = |why: String| (BrokerIntent::None, Some(why));
        let (intent, note) = match p {
            BrokerPick::Offer(i) => match s.offers().get(i) {
                Some(o) if o.state.ok => (BrokerIntent::BuyOffer(i), None),
                Some(o) => refused(broker_refusal(&o.state.reason).into()),
                None => (BrokerIntent::None, None),
            },
            BrokerPick::Insignia(i) => match s.insignia().get(i) {
                _ if s.pending().is_some() => (BrokerIntent::None, None),
                Some(g) if g.owned => (BrokerIntent::WearInsignia(i), None),
                Some(g) if have >= g.price => (BrokerIntent::BuyInsignia(i), None),
                Some(_) => refused(broker_refusal("stones").into()),
                None => (BrokerIntent::None, None),
            },
            BrokerPick::Panoply(i) => {
                let rows = panoply_rows(s.panoply().flatten());
                match rows.get(i) {
                    _ if s.pending().is_some() => (BrokerIntent::None, None),
                    Some(r) => match panoply_why(r, have, s.panoply_price()) {
                        why if why.is_empty() => (BrokerIntent::BuyPanoply(i), None),
                        why => refused(why),
                    },
                    None => (BrokerIntent::None, None),
                }
            }
        };
        self.note = note;
        intent
    }

    pub fn key_down(&mut self, s: &dyn BrokerState, code: &str) -> BrokerIntent {
        if code == "Escape" {
            return BrokerIntent::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        BrokerIntent::None
    }

    pub fn wheel(&mut self, s: &dyn BrokerState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn BrokerState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct Stall;
    impl BrokerState for Stall {
        fn panoply_price(&self) -> i64 {
            20
        }
        fn offers(&self) -> Vec<BrokerOffer> {
            let ok = BrokerOffer {
                name: "Dagon's Helm".into(),
                price: 4,
                state: OfferState { ok: true, ..OfferState::default() },
                ..BrokerOffer::default()
            };
            let short = BrokerOffer {
                name: "Regalia".into(),
                price: 12,
                state: OfferState { ok: false, reason: "stones".into() },
                ..BrokerOffer::default()
            };
            vec![ok, short]
        }
        fn purse(&self) -> (i64, i64) {
            (5, 1)
        }
        fn turns_in_ms(&self) -> f64 {
            3_600_000.0 * 5.0 + 12.0 * 60_000.0
        }
        fn panoply(&self) -> Option<Option<&'static str>> {
            Some(None)
        }
        fn card(&self, _pick: BrokerPick) -> Vec<String> {
            vec!["A line.".into()]
        }
    }

    #[test]
    fn presses_buy_or_say_why() {
        let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        let mut w = BrokerWindow::default();
        // clock, purse, offer, set, offer, set, panoply head, its rows
        assert_eq!(w.click(&Stall, right, y(2)), BrokerIntent::BuyOffer(0));
        assert_eq!(w.click(&Stall, right, y(4)), BrokerIntent::None);
        assert_eq!(w.note.as_deref(), Some("Not enough Deadlands Embers"));
        assert_eq!(w.click(&Stall, CONTENT[0] + 10.0, y(2)), BrokerIntent::None);
        assert_eq!(w.picked, Some(BrokerPick::Offer(0)));
        // the card's line now stands under the first offer's set line
        assert_eq!(w.click(&Stall, right, y(5)), BrokerIntent::None);
        assert_eq!(w.note.as_deref(), Some("Not enough Deadlands Embers"));
    }

    #[test]
    fn words() {
        assert_eq!(broker_turn_text(3_600_000.0 * 5.0 + 12.0 * 60_000.0), "5h 12m");
        assert_eq!(broker_turn_text(38.0 * 60_000.0 - 1.0), "38m");
        assert_eq!(purse_text(3, 1), "3 Deadlands Embers · 1 locked");
        assert_eq!(stones_text(1), "1 Deadlands Ember");
        let r = panoply_rows(Some("panoply-boots"));
        assert!(r[6].bought && r[0].spent && !r[0].bought);
        assert_eq!(panoply_label(&r[0], 50, 20, false), "Next week");
        assert_eq!(panoply_label(&panoply_rows(None)[0], 5, 20, false), "Need 15 more");
        let g = Insignia { price: 40, ..Insignia::default() };
        assert_eq!(insignia_label(&g, 10, false, false), "Need 30 more");
    }
}
