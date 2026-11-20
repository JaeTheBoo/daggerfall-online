//! The bookmaker's book (`src/systems/arena/arenaBook.js`): wagers on the hour's exhibition, the fighters' records and
//! odds from the bout's seed, the house's prices, the settling, and what the stall and the window say.
//!
//! CLIENT-DECIDES: the book is the save's - the client prices a wager, takes the stake, settles it by the verdict it saw
//! or by the house's seeded record of an unseen bout, and owes the winnings (`place_wager`, `settle_book`,
//! `collect_winnings`).

use super::fighters::{fighter_identity, NameDraw};
use super::js::{self, int_i, string_of};
use super::ladder::{arena_hash, enemy_display_name, enemy_level, exhibition_for, Exhibition, Opp, SeededRng};
use super::text::{self, book as tb};
use super::{Choice, ChoiceOption};
use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `BOOK_EDGE`: the house's share of every price.
pub const BOOK_EDGE: f64 = 0.1;
/// `STAKE_MIN`.
pub const STAKE_MIN: f64 = 10.0;
/// `STAKE_MAX`.
pub const STAKE_MAX: f64 = 1000.0;
/// `STAKES`: the stakes the bookmaker's choice offers.
pub const STAKES: [i64; 7] = [10, 25, 50, 100, 250, 500, 1000];
/// `HOUSE_DRAW`: the chance the house records an unseen bout as a draw.
pub const HOUSE_DRAW: f64 = 0.04;
const STRENGTH_SPREAD: f64 = 3.0;
/// `WAGERS_KEPT`.
pub const WAGERS_KEPT: usize = 20;
/// `BOUT_LEFT`: an exhibition walked away from after its word.
pub const BOUT_LEFT: &str = "left";
/// `ODDS_LADDER`: the bookmaker's prices, longest-standing first.
pub const ODDS_LADDER: [[i64; 2]; 40] = [
    [1, 5],
    [2, 9],
    [1, 4],
    [2, 7],
    [1, 3],
    [4, 11],
    [2, 5],
    [4, 9],
    [1, 2],
    [8, 15],
    [4, 7],
    [8, 13],
    [4, 6],
    [8, 11],
    [4, 5],
    [5, 6],
    [10, 11],
    [1, 1],
    [11, 10],
    [6, 5],
    [5, 4],
    [11, 8],
    [6, 4],
    [13, 8],
    [7, 4],
    [15, 8],
    [2, 1],
    [9, 4],
    [5, 2],
    [11, 4],
    [3, 1],
    [10, 3],
    [7, 2],
    [4, 1],
    [9, 2],
    [5, 1],
    [6, 1],
    [7, 1],
    [8, 1],
    [10, 1],
];

/// A wager in the book.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct Wager {
    pub hour: i64,
    pub side: i64,
    pub stake: i64,
    pub num: i64,
    pub den: i64,
    pub names: [String; 2],
    pub at: i64,
    /// 'open', 'won', 'lost', 'draw'.
    pub status: String,
    pub paid: i64,
    pub seen: bool,
}
/// A verdict seen on this screen: its hour and its side (0, 1, `null` a draw, `"left"` the bout left).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeenVerdict {
    /// The hour.
    pub hour: i64,
    /// The side, as the save keeps it.
    pub side: Value,
}
/// The book (`newArenaBook`'s shape).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct ArenaBook {
    pub wagers: Vec<Wager>,
    pub owed: i64,
    pub won: i64,
    pub lost: i64,
    pub staked: i64,
    pub seen: Vec<SeenVerdict>,
}
/// `newArenaBook()`.
pub fn new_arena_book() -> ArenaBook {
    ArenaBook::default()
}
fn seen_side(v: Option<&Value>) -> Value {
    match v {
        Some(Value::Number(n)) if n.as_f64() == Some(0.0) || n.as_f64() == Some(1.0) => {
            v.cloned().unwrap_or(Value::Null)
        }
        Some(Value::String(s)) if s == BOUT_LEFT => Value::String(BOUT_LEFT.into()),
        _ => Value::Null,
    }
}
/// `bookRestore(raw)`: any shape back to a whole book.
pub fn book_restore(raw: &Value) -> ArenaBook {
    let mut b = new_arena_book();
    let Some(o) = raw.as_object() else { return b };
    b.owed = int_i(o.get("owed"), 0, 1_000_000_000, 0);
    b.won = int_i(o.get("won"), 0, 1_000_000_000, 0);
    b.lost = int_i(o.get("lost"), 0, 1_000_000_000, 0);
    b.staked = int_i(o.get("staked"), 0, 1_000_000_000, 0);
    let empty = Vec::new();
    let list = o.get("wagers").and_then(Value::as_array).unwrap_or(&empty);
    b.wagers = list
        .iter()
        .take(WAGERS_KEPT)
        .filter(|w| js::truthy(Some(w)) && js::finite(w.get("hour")))
        .map(|w| {
            let names = match w.get("names").and_then(Value::as_array) {
                Some(n) => {
                    let s = |i: usize| js::slice16(&n.get(i).map(string_of).unwrap_or_default(), 0, 60);
                    [s(0), s(1)]
                }
                None => [String::new(), String::new()],
            };
            let status = js::str_of(w.get("status")).filter(|s| ["open", "won", "lost", "draw"].contains(s));
            Wager {
                hour: int_i(w.get("hour"), 0, 1_000_000_000, 0),
                side: if w.get("side").and_then(Value::as_f64) == Some(1.0) { 1 } else { 0 },
                stake: int_i(w.get("stake"), 0, 1_000_000_000, 0),
                num: int_i(w.get("num"), 1, 100, 1),
                den: int_i(w.get("den"), 1, 100, 1),
                names,
                at: int_i(w.get("at"), 0, 1_000_000_000_000, 0),
                status: status.unwrap_or("open").into(),
                paid: int_i(w.get("paid"), 0, 1_000_000_000, 0),
                seen: w.get("seen") == Some(&Value::Bool(true)),
            }
        })
        .collect();
    let list = o.get("seen").and_then(Value::as_array).unwrap_or(&empty);
    b.seen = list
        .iter()
        .take(WAGERS_KEPT)
        .filter(|s| js::truthy(Some(s)) && js::finite(s.get("hour")))
        .map(|s| SeenVerdict { hour: int_i(s.get("hour"), 0, 1_000_000_000, 0), side: seen_side(s.get("side")) })
        .collect();
    b
}
fn whole(b: &ArenaBook) -> ArenaBook {
    book_restore(&serde_json::to_value(b).unwrap_or(Value::Null))
}

// ── THE RECORDS AND THE ODDS ─────────────────────────────────────────────────────────────────────────────────

fn level_of(o: &Opp) -> f64 {
    o.level.or_else(|| enemy_level(o.mobile)).unwrap_or(1) as f64
}
/// An exhibition fighter's record and strength (`exhibitionRecord`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExRecord {
    /// Bouts won.
    pub wins: i64,
    /// Bouts lost.
    pub losses: i64,
    /// Its form, to the hundredth.
    pub form: f64,
    /// Its level and form.
    pub strength: f64,
}
/// `exhibitionRecord(ex, i)`.
pub fn exhibition_record(ex: &Exhibition, i: usize) -> ExRecord {
    let o = &ex.opponents[i.min(1)];
    let mut rng = SeededRng::new(arena_hash(f64::from(ex.seed), (0x600 + i) as f64));
    let form = (rng.next() - 0.5) * 4.0;
    let bouts = 6 + (rng.next() * 30.0).floor() as i64;
    let share = 0.15f64.max(0.9f64.min(0.52 + form * 0.09));
    let wins = js::round(bouts as f64 * share) as i64;
    ExRecord { wins, losses: bouts - wins, form: js::round(form * 100.0) / 100.0, strength: level_of(o) + form }
}
/// `exhibitionOdds(ex)`: each fighter's chance to win, `[pA, pB]`.
pub fn exhibition_odds(ex: &Exhibition) -> [f64; 2] {
    let a = exhibition_record(ex, 0).strength;
    let b = exhibition_record(ex, 1).strength;
    let pa = 1.0 / (1.0 + jsmath::exp(-(a - b) / STRENGTH_SPREAD));
    [pa, 1.0 - pa]
}
/// `priceFor(p)`: the bookmaker's price `[num, den]` for a chance, or `None` when he lays none.
pub fn price_for(p: f64) -> Option<[i64; 2]> {
    let fair = 1.0 / jsmath::max(0.01, jsmath::min(0.99, p)) - 1.0;
    let net = fair * (1.0 - BOOK_EDGE);
    ODDS_LADDER.iter().copied().rfind(|x| x[0] as f64 / x[1] as f64 <= net + 1e-9)
}
/// `oddsText(pr)`: "evens", "7 to 4", or "no price".
pub fn odds_text(pr: Option<[i64; 2]>) -> String {
    match pr {
        None => tb::NO_PRICE.into(),
        Some([n, d]) if n == d => tb::EVENS.into(),
        Some([n, d]) => tb::price(n, d),
    }
}
/// `payoutFor(stake, [num, den])`: a winning stake's stake and winnings, whole gold.
pub fn payout_for(stake: f64, pr: [i64; 2]) -> i64 {
    let s = 0f64.max(stake.floor());
    (s + ((s * pr[0] as f64) / pr[1] as f64).floor()) as i64
}
/// `houseOutcome(ex)`: the house's record of an unseen bout - 0 or 1, `None` a draw.
pub fn house_outcome(ex: &Exhibition) -> Option<i64> {
    // CLIENT-DECIDES: an unseen exhibition's winner, by the hour's seed.
    let r = SeededRng::new(arena_hash(f64::from(ex.seed), 0x77 as f64)).next();
    if r < HOUSE_DRAW {
        return None;
    }
    Some(if (r - HOUSE_DRAW) / (1.0 - HOUSE_DRAW) < exhibition_odds(ex)[0] { 0 } else { 1 })
}

// ── THE WAGER ────────────────────────────────────────────────────────────────────────────────────────────────

/// `wagerOn(book, hour)`.
pub fn wager_on(book: &ArenaBook, hour: i64) -> Option<Wager> {
    whole(book).wagers.into_iter().find(|w| w.hour == hour)
}
/// `bookSaw(book, hour)`: a verdict seen here (or the bout left) for the bout of `hour`.
pub fn book_saw(book: &ArenaBook, hour: i64) -> bool {
    whole(book).seen.iter().any(|s| s.hour == hour)
}
/// `wagerRefusal(book, ex, stake, { gold, begun, side })`: 'none', 'closed', 'placed', 'price', 'stake', 'gold' or
/// `None` (taken).
pub fn wager_refusal(
    book: &ArenaBook,
    ex: Option<&Exhibition>,
    stake: f64,
    gold: f64,
    begun: bool,
    side: Option<i64>,
) -> Option<&'static str> {
    let Some(ex) = ex else { return Some("none") };
    if !ex.open || begun || book_saw(book, ex.hour) {
        return Some("closed");
    }
    if wager_on(book, ex.hour).is_some() {
        return Some("placed");
    }
    if let Some(s) = side {
        if price_for(exhibition_odds(ex)[if s == 1 { 1 } else { 0 }]).is_none() {
            return Some("price");
        }
    }
    if !(STAKE_MIN..=STAKE_MAX).contains(&stake) {
        return Some("stake");
    }
    if stake > gold {
        return Some("gold");
    }
    None
}
/// `placeWager`'s answer: the new book, why not, and the gold to take from the purse.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Placed {
    /// Taken.
    pub ok: bool,
    /// The new book.
    pub book: ArenaBook,
    /// Why not.
    pub reason: Option<&'static str>,
    /// The stake to take.
    pub cost: i64,
}
/// `placeWager(book, ex, side, stake, { gold, begun, gameMinutes })`.
#[allow(clippy::too_many_arguments)]
pub fn place_wager(
    book: &ArenaBook,
    ex: Option<&Exhibition>,
    side: i64,
    stake: f64,
    gold: f64,
    begun: bool,
    game_minutes: f64,
    draw: &mut NameDraw,
) -> Placed {
    // CLIENT-DECIDES: the wager's price and stake are taken on this screen.
    let mut b = whole(book);
    let s = if stake.is_nan() { 0.0 } else { stake.floor() };
    let side = if side == 1 { 1 } else { 0 };
    let reason = wager_refusal(&b, ex, s, gold, begun, Some(side));
    let Some(ex) = ex.filter(|_| reason.is_none()) else { return Placed { ok: false, book: b, reason, cost: 0 } };
    let odds = exhibition_odds(ex);
    let [num, den] = price_for(odds[side as usize]).unwrap_or([1, 1]);
    let names: Vec<String> =
        (0..2).map(|i| fighter_identity(f64::from(ex.seed), i, ex.opponents[i as usize].mobile, draw).name).collect();
    b.wagers.insert(
        0,
        Wager {
            hour: ex.hour,
            side,
            stake: s as i64,
            num,
            den,
            names: [names[0].clone(), names[1].clone()],
            at: game_minutes.floor() as i64,
            status: "open".into(),
            paid: 0,
            seen: false,
        },
    );
    b.wagers.truncate(WAGERS_KEPT);
    b.staked += s as i64;
    Placed { ok: true, book: b, reason: None, cost: s as i64 }
}
/// `bookVerdict(book, hour, side)`: the verdict seen here for the bout of `hour` kept (`side` 0, 1, null, "left").
pub fn book_verdict(book: &ArenaBook, hour: i64, side: &Value) -> ArenaBook {
    let mut b = whole(book);
    let mut seen = vec![SeenVerdict { hour, side: seen_side(Some(side)) }];
    seen.extend(b.seen.into_iter().filter(|s| s.hour != hour));
    seen.truncate(WAGERS_KEPT);
    b.seen = seen;
    b
}
/// `settleBook`'s answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settled {
    /// The new book.
    pub book: ArenaBook,
    /// The wagers just settled.
    pub settled: Vec<Wager>,
}
/// `settleBook(book, gameMinutes, { liveHour })`: settle what can be settled.
pub fn settle_book(book: &ArenaBook, game_minutes: f64, live_hour: Option<i64>) -> Settled {
    // CLIENT-DECIDES: a wager's win, loss or draw and the gold owed for it.
    let mut b = whole(book);
    let mut settled = Vec::new();
    let seen_list = b.seen.clone();
    for w in b.wagers.iter_mut() {
        if w.status != "open" {
            continue;
        }
        let seen = seen_list.iter().find(|s| s.hour == w.hour);
        let side: Value = if let Some(s) = seen {
            s.side.clone()
        } else if live_hour != Some(w.hour) && game_minutes >= ((w.hour + 1) * 60) as f64 {
            match exhibition_for((w.hour * 60) as f64) {
                Some(ex) => house_outcome(&ex).map_or(Value::Null, Value::from),
                None => Value::Null,
            }
        } else {
            continue;
        };
        w.seen = seen.is_some();
        if side.is_null() {
            w.status = "draw".into();
            w.paid = w.stake;
        } else if side.as_i64() == Some(w.side) {
            w.status = "won".into();
            w.paid = payout_for(w.stake as f64, [w.num, w.den]);
            b.won += w.paid - w.stake;
        } else {
            w.status = "lost".into();
            w.paid = 0;
            b.lost += w.stake;
        }
        b.owed += w.paid;
        settled.push(w.clone());
    }
    Settled { book: b, settled }
}
/// `collectWinnings(book)`: what the bookmaker owed, paid - `(book, gold)`.
pub fn collect_winnings(book: &ArenaBook) -> (ArenaBook, i64) {
    let mut b = whole(book);
    let gold = b.owed;
    b.owed = 0;
    (b, gold)
}

// ── WHAT THE WINDOW AND THE STALL SAY ────────────────────────────────────────────────────────────────────────

/// `wagerLine(w)`: "50 gold on Gorlak at 7 to 4 - won 137 gold".
pub fn wager_line(w: &Wager) -> String {
    let name = &w.names[if w.side == 1 { 1 } else { 0 }];
    let name = if name.is_empty() { text::window::FIGHTER } else { name };
    let on = tb::wager_on(w.stake, name, &odds_text(Some([w.num, w.den])));
    match w.status.as_str() {
        "open" => format!("{on} - {}", tb::OPEN),
        "won" => format!("{on} - {}", tb::won_line(w.paid)),
        "draw" => format!("{on} - {}", tb::DRAW_LINE),
        _ => format!("{on} - {}", tb::LOST_LINE),
    }
}
fn not_laid(ex: &Exhibition, prices: &[Option<[i64; 2]>; 2], draw: &mut NameDraw) -> Vec<String> {
    let mut out = Vec::new();
    for (i, pr) in prices.iter().enumerate() {
        if pr.is_none() {
            out.push(tb::not_laid(&fighter_identity(f64::from(ex.seed), i as i64, ex.opponents[i].mobile, draw).name));
        }
    }
    out
}
/// A line of the book for a page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BookLine {
    /// The wager said.
    pub text: String,
    /// Its status.
    pub status: String,
    /// Its hour.
    pub hour: i64,
}
/// `bookLines(league)`: the book's wagers, newest first.
pub fn book_lines(book: &ArenaBook) -> Vec<BookLine> {
    whole(book)
        .wagers
        .iter()
        .map(|w| BookLine { text: wager_line(w), status: w.status.clone(), hour: w.hour })
        .collect()
}

/// The exhibition's card as the book sees it (`exhibitionCard`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExCard {
    /// Each fighter's record ("12-7").
    pub records: [String; 2],
    /// Each fighter's price said.
    pub odds: [String; 2],
    /// Each fighter's price.
    pub prices: [Option<[i64; 2]>; 2],
    /// The favourite, 0 or 1.
    pub favourite: i64,
    /// Each fighter's chance.
    pub chances: [f64; 2],
    /// Why no wager may be taken now.
    pub why: Option<String>,
    /// The wager standing, said.
    pub wager: String,
    /// The stakes the purse allows.
    pub stakes: Vec<i64>,
    /// A side he lays no price on, said.
    pub lines: Vec<String>,
    /// Each fighter's kind.
    pub kinds: [String; 2],
}
/// `exhibitionCard(league, ex, gameMinutes, { gold, begun, atGate })`.
pub fn exhibition_card(
    book: &ArenaBook,
    ex: &Exhibition,
    gold: f64,
    begun: bool,
    at_gate: bool,
    draw: &mut NameDraw,
) -> ExCard {
    let odds = exhibition_odds(ex);
    let prices = [price_for(odds[0]), price_for(odds[1])];
    let recs = [exhibition_record(ex, 0), exhibition_record(ex, 1)];
    let w = wager_on(book, ex.hour);
    let why = if !ex.open || begun || book_saw(book, ex.hour) {
        Some(tb::WHY_CLOSED)
    } else if w.is_some() {
        Some(tb::WHY_PLACED)
    } else if !at_gate {
        Some(text::window::WHY_GATE)
    } else if gold < STAKE_MIN {
        Some(tb::WHY_GOLD)
    } else {
        None
    };
    ExCard {
        records: [text::window::wl(recs[0].wins, recs[0].losses), text::window::wl(recs[1].wins, recs[1].losses)],
        odds: [odds_text(prices[0]), odds_text(prices[1])],
        prices,
        favourite: if odds[0] >= odds[1] { 0 } else { 1 },
        chances: odds,
        why: why.map(Into::into),
        wager: w.as_ref().map(wager_line).unwrap_or_default(),
        stakes: STAKES.iter().copied().filter(|&s| s as f64 <= gold).collect(),
        lines: not_laid(ex, &prices, draw),
        kinds: [
            enemy_display_name(ex.opponents[0].mobile).unwrap_or("").into(),
            enemy_display_name(ex.opponents[1].mobile).unwrap_or("").into(),
        ],
    }
}

/// `bookmakerChoice`'s answer: the choice and the hour's exhibition.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BookmakerChoice {
    /// The lines.
    pub lines: Vec<String>,
    /// The presses.
    pub options: Vec<ChoiceOption>,
    /// The hour's exhibition.
    pub exhibition: Option<Exhibition>,
}
/// `bookmakerChoice({ league, gameMinutes, gold, begun, window })`: the bookmaker's choice at the gate.
pub fn bookmaker_choice(
    book: &ArenaBook,
    game_minutes: f64,
    gold: f64,
    begun: bool,
    window: bool,
    draw: &mut NameDraw,
) -> BookmakerChoice {
    let book = whole(book);
    let ex = exhibition_for(game_minutes);
    let mut lines: Vec<String> = tb::GREET.iter().map(|s| s.to_string()).collect();
    lines.push(String::new());
    let mut options = Vec::new();
    if book.owed > 0 {
        lines.push(tb::owes(book.owed));
        options.push(ChoiceOption::new("KeyC", Some(tb::collect(book.owed)), "collect"));
    }
    match &ex {
        None => lines.push(tb::SHUT.into()),
        Some(ex) => {
            let names: Vec<String> = (0..2)
                .map(|i| fighter_identity(f64::from(ex.seed), i, ex.opponents[i as usize].mobile, draw).name)
                .collect();
            let odds = exhibition_odds(ex);
            let prices = [price_for(odds[0]), price_for(odds[1])];
            lines.push(tb::bout(&names[0], &names[1]));
            let recs = [exhibition_record(ex, 0), exhibition_record(ex, 1)];
            for i in 0..2 {
                lines.push(tb::priced(
                    &names[i],
                    &odds_text(prices[i]),
                    &text::window::record_line(recs[i].wins, recs[i].losses),
                ));
            }
            let w = wager_on(&book, ex.hour);
            let why = wager_refusal(&book, Some(ex), gold.min(STAKE_MIN), gold, begun, None);
            if let Some(w) = w {
                lines.push(tb::standing(&wager_line(&w)));
            } else if why == Some("closed") {
                lines.push(tb::WHY_CLOSED.into());
            } else if why == Some("gold") || why == Some("stake") {
                lines.push(tb::WHY_GOLD.into());
            } else {
                lines.push(tb::EDGE.into());
                lines.extend(not_laid(ex, &prices, draw));
                if let Some(p) = prices[0] {
                    options.push(ChoiceOption::new(
                        "KeyA",
                        Some(tb::back("A", &names[0], &odds_text(Some(p)))),
                        "back0",
                    ));
                }
                if let Some(p) = prices[1] {
                    options.push(ChoiceOption::new(
                        "KeyB",
                        Some(tb::back("B", &names[1], &odds_text(Some(p)))),
                        "back1",
                    ));
                }
            }
        }
    }
    if window {
        options.push(ChoiceOption::new("KeyW", Some(tb::WINDOW.into()), "window"));
    }
    options.push(ChoiceOption::new("KeyL", Some(tb::LEAVE.into()), "leave"));
    options.push(ChoiceOption::new("Escape", None, "leave"));
    BookmakerChoice { lines, options, exhibition: ex }
}
/// `stakeChoice({ name, price, gold })`: the stakes the purse allows, a key each, and never mind.
pub fn stake_choice(name: &str, price: &str, gold: f64) -> Choice {
    let mut options: Vec<ChoiceOption> = STAKES
        .iter()
        .filter(|&&s| s as f64 <= gold)
        .enumerate()
        .map(|(i, &s)| ChoiceOption {
            code: format!("Digit{}", i + 1),
            label: Some(tb::stake(i as i64 + 1, s)),
            act: "stake",
            stake: Some(s),
        })
        .collect();
    options.push(ChoiceOption::new("KeyN", Some(tb::NEVER.into()), "stay"));
    options.push(ChoiceOption::new("Escape", None, "stay"));
    Choice { lines: vec![tb::how_much(name, price)], options }
}
