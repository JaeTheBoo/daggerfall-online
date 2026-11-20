//! Crew at a port's exchange (src/systems/naval/crewTrade.js): what a man costs and fetches, how many may leave her,
//! the order a headcount sale signs hands off in, and the exchange's words for crew.
//!
//! The client shows the row and asks for a deal; where the server holds the fleet, the judge prices it (yardActs.js).

use dfo_sea::cargo::{exchange_of, Port, Row, Town};
use dfo_sea::crew::{player_crew_count, service_of, FIRST_MATE};
use dfo_sea::yard::{yard_offer, Damage};
use dfo_society::guild_words::{t, Arg, Words};
use serde_json::Value;

/// The fewest men a ship keeps aboard.
pub const CREW_LEAST: f64 = 1.0;

/// What the shipwright asks for a man at `discount` (`yardHandPrice`).
pub fn yard_hand_price(discount: f64) -> f64 {
    let d = Damage { hull: 1.0, max_hull: 1.0, sail: 1.0, max_sail: 1.0, crew: 0.0, max_crew: 1.0 };
    yard_offer(&d, 0.0, 0.0, discount).rows.iter().find(|r| r.id == "crew").map_or(0.0, |r| r.price)
}

/// The most the exchange pays for a man: a gold under the shipwright's price, never under a gold (`crewPayMost`).
pub fn crew_pay_most(discount: f64) -> f64 {
    ((yard_hand_price(discount) - 1e-9).ceil() - 1.0).max(1.0)
}

/// CREW'S ROW AT A PORT'S EXCHANGE TODAY (`crewRowOf`): the exchange's, its pay held under the shipwright's price.
pub fn crew_row_of(port: &Port, day: f64, dealt: &Value, edge: f64, town: Option<Town>, discount: f64) -> Option<Row> {
    let mut r = exchange_of(port, day, dealt, edge, town, true).into_iter().next()?;
    r.buy = dfo_motor::jsmath::min(r.buy, crew_pay_most(discount));
    Some(r)
}

/// A named hand as the exchange reads one.
#[derive(Debug, Clone, PartialEq)]
pub struct Hand {
    pub name: String,
    pub role: String,
    /// A crew hall's recruit.
    pub hall: bool,
    pub fights: f64,
    pub boardings: f64,
    pub prior: f64,
}

impl Hand {
    fn service(&self) -> f64 {
        let z = |v: f64| if v.is_nan() { 0.0 } else { v };
        service_of(z(self.fights), z(self.boardings), z(self.prior))
    }
}

/// Why no man may leave her.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpareWhy {
    Crossed,
    /// A hand of hers is ashore: the last of the shore party, by index in `hands`.
    Ashore(usize),
    LastMan,
}

/// HOW MANY MEN MAY LEAVE HER (`crewSpare`): `crew` her crew now, `away` whether a hand's name is in the shore party,
/// `crossed` whether she came through customs. `(n, why)`.
pub fn crew_spare(
    hull: f64,
    crew: f64,
    hands: &[Hand],
    away: &dyn Fn(&str) -> bool,
    crossed: bool,
) -> (f64, Option<SpareWhy>) {
    if crossed {
        return (0.0, Some(SpareWhy::Crossed));
    }
    let c = if crew.is_nan() { 0.0 } else { crew };
    let now = c.floor().max(0.0);
    let party: Vec<usize> = (0..hands.len()).filter(|&i| away(&hands[i].name)).collect();
    let need = if party.is_empty() { 0.0 } else { party.len() as f64 + 1.0 };
    let mut least = CREW_LEAST;
    while least < now && player_crew_count(hull, least) < need {
        least += 1.0;
    }
    let n = (now - least).max(0.0);
    let why = if n > 0.0 {
        None
    } else if now > CREW_LEAST && !party.is_empty() {
        party.last().map(|i| SpareWhy::Ashore(*i))
    } else {
        Some(SpareWhy::LastMan)
    };
    (n, why)
}

/// The words of a [`SpareWhy`].
pub fn spare_why_text(w: &dyn Words, why: SpareWhy, hands: &[Hand]) -> String {
    match why {
        SpareWhy::Crossed => crossed_text(w),
        SpareWhy::Ashore(i) => ashore_text(w, hands.get(i).map_or("", |h| h.name.as_str())),
        SpareWhy::LastMan => last_man_text(w),
    }
}

/// THE NAMED HANDS IN THE ORDER A HEADCOUNT SALE SIGNS THEM OFF (`signOffOrder`): never one ashore; a plain Deckhand
/// before a post's holder, the First Mate last; the deck's own before a hall's recruit; less service first; then the
/// last to join first. Indexes into `hands`.
pub fn sign_off_order(hands: &[Hand], away: &dyn Fn(&str) -> bool) -> Vec<usize> {
    let worth = |i: usize| {
        let h = &hands[i];
        [
            f64::from(u8::from(h.role == FIRST_MATE)),
            f64::from(u8::from(h.role != "Deckhand")),
            f64::from(u8::from(h.hall)),
            h.service(),
            -(i as f64),
        ]
    };
    let mut out: Vec<usize> = (0..hands.len()).filter(|&i| !away(&hands[i].name)).collect();
    out.sort_by(|&a, &b| {
        let (x, y) = (worth(a), worth(b));
        x.iter()
            .zip(&y)
            .find(|(p, q)| p != q)
            .map_or(std::cmp::Ordering::Equal, |(p, q)| (p - q).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal))
    });
    out
}

/// Named hands as the exchange's note names them (`handsNamed`).
pub fn hands_named(hands: &[Hand]) -> String {
    hands.iter().map(|h| format!("{} ({})", h.name, h.role)).collect::<Vec<_>>().join(", ")
}

/// How many more men she takes (`crewRoom`).
pub fn crew_room(crew: f64, max_crew: f64) -> f64 {
    let z = |v: f64| if v.is_nan() { 0.0 } else { v };
    (z(max_crew) - z(crew)).floor().max(0.0)
}

// The exchange's words for crew (`CREW_TRADE_TEXT`), each asked as it is said.
fn n(x: f64) -> Arg {
    Arg::Num(x)
}
pub fn bought_text(w: &dyn Words, men: f64, gold: f64) -> String {
    t(
        w,
        "sea.crew.bought",
        "Signed on {n, plural, one {# man} other {# men}} for {gold, number} gold.",
        &[("n", n(men)), ("gold", n(gold))],
    )
}
pub fn sold_text(w: &dyn Words, men: f64, gold: f64) -> String {
    t(
        w,
        "sea.crew.sold",
        "Signed off {n, plural, one {# man} other {# men}} for {gold, number} gold.",
        &[("n", n(men)), ("gold", n(gold))],
    )
}
pub fn short_text(w: &dyn Words, gold: f64) -> String {
    t(w, "sea.crew.short", "Not enough gold - {gold, number} gold a man.", &[("gold", n(gold))])
}
pub fn none_today_text(w: &dyn Words) -> String {
    t(w, "sea.crew.noneToday", "The exchange has no more sailors to sign on today.", &[])
}
pub fn none_wanted_text(w: &dyn Words) -> String {
    t(w, "sea.crew.noneWanted", "The exchange will take no more crew today.", &[])
}
pub fn full_text(w: &dyn Words) -> String {
    t(w, "sea.crew.full", "The ship has her whole crew aboard.", &[])
}
pub fn no_crew_text(w: &dyn Words) -> String {
    t(w, "sea.crew.noCrew", "This ship carries no crew.", &[])
}
pub fn crossed_text(w: &dyn Words) -> String {
    t(w, "sea.crew.crossed", "This ship came through customs with her crew. The exchange takes none of them.", &[])
}
pub fn ashore_text(w: &dyn Words, who: &str) -> String {
    t(w, "sea.crew.ashore", "{who} is in your shore party. Send them back aboard first.", &[("who", who.into())])
}
pub fn signed_on_text(w: &dyn Words, names: &str) -> String {
    t(w, "sea.crew.signedOn", "Signed on: {names}.", &[("names", names.into())])
}
pub fn paid_off_text(w: &dyn Words, names: &str) -> String {
    t(w, "sea.crew.paidOff", "Paid off: {names}.", &[("names", names.into())])
}
pub fn fighting_text(w: &dyn Words) -> String {
    t(w, "sea.crew.fighting", "Not while the ship is in combat.", &[])
}
pub fn last_man_text(w: &dyn Words) -> String {
    t(w, "sea.crew.lastMan", "That's your last crew member. The ship would have nobody aboard.", &[])
}
pub fn charter_text(w: &dyn Words) -> String {
    t(w, "sea.crew.charter", "Her crew are her master's. You only booked passage.", &[])
}
pub fn title_text(w: &dyn Words) -> String {
    t(w, "sea.crew.title", "Crew", &[])
}
pub fn buy_at_text(w: &dyn Words, gold: f64, left: f64) -> String {
    t(
        w,
        "sea.crew.buyAt",
        "buy at {gold, number} gold a man ({left} left today)",
        &[("gold", n(gold)), ("left", n(left))],
    )
}
pub fn sell_at_text(w: &dyn Words, gold: f64, wanted: f64) -> String {
    t(
        w,
        "sea.crew.sellAt",
        "sell at {gold, number} gold ({wanted} wanted)",
        &[("gold", n(gold)), ("wanted", n(wanted))],
    )
}
pub fn none_to_buy_text(w: &dyn Words) -> String {
    t(w, "sea.crew.noneToBuy", "none to sign on today", &[])
}
pub fn none_taken_text(w: &dyn Words) -> String {
    t(w, "sea.crew.noneTaken", "none wanted today", &[])
}
