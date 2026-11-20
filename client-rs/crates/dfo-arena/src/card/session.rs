//! The tavern table's evening (`src/systems/card/cardTableSession.js`): the player and the tavern's patrons at one card
//! table, hand after hand of the law, the patrons playing by their tempers, clocked by the `now` it is handed.
//!
//! CLIENT-DECIDES: the whole offline evening - the shuffle, the patrons' play and every pot - runs on the device, and the
//! host turns the chips the player stands up with back into gold.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js::{is_safe_integer, round};
use super::law::{
    act, fold_seat, legal_actions, new_hand, shuffle_deck, view_for, Action, HandResult, HandState, HandView, Legal,
    SeatIn, Street, HOLDEM_SEATS_MAX, HOLDEM_SEATS_MIN,
};
use super::patrons::{patron_decision, temper_of, unit, EQUITY_SAMPLES, PATRON_TEMPERS};

/// `src/systems/card/cardTableSession.js` `THINK_MS`.
pub const THINK_MS: f64 = 900.0;
/// `src/systems/card/cardTableSession.js` `THINK_SPREAD_MS`.
pub const THINK_SPREAD_MS: f64 = 1300.0;
/// `src/systems/card/cardTableSession.js` `HAND_GAP_MS`.
pub const HAND_GAP_MS: f64 = 3000.0;

// shortcut: private copy of src/world/card/cardMotion.js:DEAL_STAGGER, THROW_LAND_S, FLIP_S, RIFFLE_S, GATHER_S (owned by
// the render crate), dedupe at merge.
const DEAL_STAGGER: f64 = 0.11;
const THROW_LAND_S: f64 = 0.7;
const FLIP_S: f64 = 0.32;
const RIFFLE_S: f64 = 0.8;
const GATHER_S: f64 = 0.8;

/// `src/systems/card/cardTableSession.js` `STREET_OF`: the street a board of this length is.
pub fn street_of(len: usize) -> Option<Street> {
    match len {
        3 => Some(Street::Flop),
        4 => Some(Street::Turn),
        5 => Some(Street::River),
        _ => None,
    }
}

/// `src/systems/card/cardTableSession.js` `settleMs`: how long the cloth takes to show `cards` thrown.
pub fn settle_ms(cards: f64, turned: bool) -> f64 {
    if cards > 0.0 {
        round(((cards - 1.0) * DEAL_STAGGER + THROW_LAND_S + if turned { FLIP_S } else { 0.0 }) * 1000.0)
    } else {
        0.0
    }
}

/// `src/systems/card/cardTableSession.js` `TABLE_STAKES`: `(up to quality, big blind)`.
pub const TABLE_STAKES: [(f64, i64); 3] = [(7.0, 2), (13.0, 10), (20.0, 50)];
/// `src/systems/card/cardTableSession.js` `BUY_IN_MIN_BB`.
pub const BUY_IN_MIN_BB: i64 = 20;
/// `src/systems/card/cardTableSession.js` `BUY_IN_MAX_BB`.
pub const BUY_IN_MAX_BB: i64 = 100;
/// `src/systems/card/cardTableSession.js` `BUY_IN_START_BB`.
pub const BUY_IN_START_BB: i64 = 40;
/// `src/systems/card/cardTableSession.js` `PURSE_MIN_BB`.
pub const PURSE_MIN_BB: i64 = 30;
/// `src/systems/card/cardTableSession.js` `PURSE_MAX_BB`.
pub const PURSE_MAX_BB: i64 = 120;
/// `src/systems/card/cardTableSession.js` `REGULARS_BOOK_MAX`.
pub const REGULARS_BOOK_MAX: usize = 24;

/// The blinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stakes {
    pub sb: i64,
    pub bb: i64,
}

/// `src/systems/card/cardTableSession.js` `stakesFor`: the stakes a tavern of `quality` (already `Number(quality)`) sets.
pub fn stakes_for(quality: f64) -> Stakes {
    let q0 = if quality.is_nan() || quality == 0.0 { 1.0 } else { quality };
    let q = 1f64.max(20f64.min(round(q0)));
    let bb = TABLE_STAKES.iter().find(|s| q <= s.0).map_or(TABLE_STAKES[2].1, |s| s.1);
    Stakes { sb: (bb / 2).max(1), bb }
}

/// A buy-in's range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuyIn {
    pub min: i64,
    pub max: i64,
}

/// `src/systems/card/cardTableSession.js` `buyInRange`: what a player with `gold` may buy in for, or `None`.
pub fn buy_in_range(gold: f64, bb: i64) -> Option<BuyIn> {
    let min = (BUY_IN_MIN_BB * bb) as f64;
    let g = if gold.is_nan() { 0.0 } else { gold.floor() };
    let max = ((BUY_IN_MAX_BB * bb) as f64).min(if g.is_nan() { 0.0 } else { g });
    (max >= min).then_some(BuyIn { min: min as i64, max: max as i64 })
}

/// A patron as `seatPatrons` seats him.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patron {
    pub id: String,
    pub name: String,
    pub temper: String,
    pub stack: i64,
}

/// `src/systems/card/cardTableSession.js` `seatPatrons`: one patron per name, each a temper and a purse drawn.
pub fn seat_patrons(names: &[String], bb: i64, rand32: &mut impl FnMut() -> u32, seats: usize) -> Vec<Patron> {
    names
        .iter()
        .take(seats.saturating_sub(1))
        .enumerate()
        .map(|(i, name)| {
            let t = (unit(rand32) * PATRON_TEMPERS.len() as f64).floor() as usize;
            let temper = PATRON_TEMPERS[t.min(PATRON_TEMPERS.len() - 1)].0.to_string();
            let span = (PURSE_MAX_BB - PURSE_MIN_BB + 1) as f64;
            let stack = (PURSE_MIN_BB + (unit(rand32) * span).floor() as i64) * bb;
            Patron { id: format!("patron:{i}"), name: name.clone(), temper, stack }
        })
        .collect()
}

/// One tavern's regulars in the book: the day, the stakes, each purse and temper by the names' order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegularsEntry {
    pub day: i64,
    pub bb: i64,
    pub purses: Vec<f64>,
    #[serde(default)]
    pub tempers: Vec<Option<String>>,
}

/// The regulars' book, keyed by building, in the order JS keeps the object's keys.
pub type RegularsBook = Vec<(String, RegularsEntry)>;

fn book_get<'a>(book: &'a RegularsBook, key: &str) -> Option<&'a RegularsEntry> {
    book.iter().find(|e| e.0 == key).map(|e| &e.1)
}

/// JS own-key order: array-index keys first, ascending; the rest as inserted.
fn js_key_order(book: RegularsBook) -> RegularsBook {
    let is_index = |k: &str| {
        k == "0"
            || (!k.starts_with('0')
                && !k.is_empty()
                && k.len() < 11
                && k.bytes().all(|b| b.is_ascii_digit())
                && k.parse::<u64>().is_ok_and(|n| n < u64::from(u32::MAX)))
    };
    let (mut idx, rest): (RegularsBook, RegularsBook) = book.into_iter().partition(|e| is_index(&e.0));
    idx.sort_by_key(|e| e.0.parse::<u64>().unwrap_or(0));
    idx.extend(rest);
    idx
}

/// `src/systems/card/cardTableSession.js` `regularsFor`: the regulars at a table today - the book's own, else fresh.
pub fn regulars_for(
    book: &RegularsBook,
    key: &str,
    day: i64,
    names: &[String],
    bb: i64,
    rand32: &mut impl FnMut() -> u32,
    seats: usize,
) -> Vec<Patron> {
    let fresh = seat_patrons(names, bb, rand32, seats);
    let Some(kept) = book_get(book, key).filter(|k| k.day == day && k.bb == bb) else { return fresh };
    fresh
        .into_iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let stack = kept.purses.get(i).map_or(f64::NAN, |x| x.floor());
            let temper = match kept.tempers.get(i) {
                Some(Some(t)) if temper_of(t).is_some() => t.clone(),
                _ => p.temper.clone(),
            };
            (is_safe_integer(stack) && stack > 0.0).then_some(Patron { temper, stack: stack as i64, ..p })
        })
        .collect()
}

// CLIENT-DECIDES: the regulars' purses after an evening, kept in the save.
/// `src/systems/card/cardTableSession.js` `regularsAfter`: the book after an evening at `key` on `day`.
pub fn regulars_after(
    book: &RegularsBook,
    key: &str,
    day: i64,
    names: &[String],
    bb: i64,
    seats: &[TableSeat],
) -> RegularsBook {
    let by = |n: &str| seats.iter().rev().find(|s| s.kind == "patron" && s.name == n);
    let kept = book_get(book, key).filter(|k| k.day == day && k.bb == bb);
    let purses: Vec<f64> = names
        .iter()
        .enumerate()
        .map(|(i, n)| match by(n) {
            Some(s) => s.stack.max(0) as f64,
            None => kept.and_then(|k| k.purses.get(i).copied()).unwrap_or(0.0),
        })
        .collect();
    let tempers: Vec<Option<String>> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            by(n).and_then(|s| s.temper.clone()).or_else(|| kept.and_then(|k| k.tempers.get(i).cloned().flatten()))
        })
        .collect();
    let entry = RegularsEntry { day, bb, purses, tempers };
    let mut next = book.clone();
    match next.iter_mut().find(|e| e.0 == key) {
        Some(e) => e.1 = entry,
        None => next.push((key.to_string(), entry)),
    }
    let mut next = js_key_order(next);
    next.sort_by_key(|e| std::cmp::Reverse(e.1.day)); // stable, as Array.prototype.sort
    next.truncate(REGULARS_BOOK_MAX);
    js_key_order(next)
}

/// `src/systems/card/cardTableSession.js` `regularsBookRestore`: the book as the save keeps it, only well-formed entries.
/// The raw object's keys are read in `js::keys_js_order`'s order (serde_json keeps no insertion order).
pub fn regulars_book_restore(raw: &Value) -> RegularsBook {
    let Some(o) = raw.as_object() else { return Vec::new() };
    let mut out = Vec::new();
    for k in super::js::keys_js_order(o).into_iter().take(REGULARS_BOOK_MAX) {
        let Some(v) = o.get(k).and_then(Value::as_object) else { continue };
        let day = super::js::safe_int_of(v.get("day"));
        let bb = super::js::safe_int_of(v.get("bb"));
        let purses = v.get("purses").and_then(Value::as_array);
        let (Some(day), Some(bb), Some(purses)) = (day, bb, purses) else { continue };
        if purses.len() > HOLDEM_SEATS_MAX {
            continue;
        }
        let purses = purses
            .iter()
            .map(|x| {
                let f = super::js::to_number(Some(x)).floor();
                let f = if f.is_nan() || f == 0.0 { 0.0 } else { f };
                0f64.max(f)
            })
            .collect();
        let tempers = v
            .get("tempers")
            .and_then(Value::as_array)
            .map(|ts| ts.iter().map(|t| t.as_str().filter(|s| temper_of(s).is_some()).map(str::to_string)).collect())
            .unwrap_or_default();
        out.push((k.clone(), RegularsEntry { day: day as i64, bb: bb as i64, purses, tempers }));
    }
    out
}

/// One seat at the evening's table: the player or a patron.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableSeat {
    pub id: String,
    pub name: String,
    pub stack: i64,
    /// `player` or `patron`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temper: Option<String>,
    #[serde(default)]
    pub gone: bool,
}

/// The player sitting down: his id, name and chips.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerIn {
    pub id: String,
    pub name: String,
    pub stack: i64,
}

/// A hand's end as the presenter is told it (`showdown`), kept as `lastShowdown` without its clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Showdown {
    pub hand: u32,
    pub seats: Vec<usize>,
    pub result: HandResult,
    pub board: Vec<u8>,
    pub holes: Vec<Option<Vec<u8>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<f64>,
}

/// One event for the presenter, with the clock it happened on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum SessionEvent {
    /// A hand dealt.
    Hand { hand: u32, button: usize, seats: Vec<usize>, at: f64 },
    /// An action taken.
    Act {
        seat: usize,
        #[serde(rename = "type")]
        kind: String,
        to: Option<f64>,
        paid: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bet: Option<bool>,
        #[serde(default, rename = "allIn", skip_serializing_if = "Option::is_none")]
        all_in: Option<bool>,
        at: f64,
    },
    /// A street turned.
    Street { street: Street, board: Vec<u8>, at: f64 },
    /// A hand's end.
    Showdown(Showdown),
    /// A broke patron leaving.
    Leave { seat: usize, name: String, at: f64 },
    /// The evening's end: `empty`, `broke` or `left`.
    Over { why: String, at: f64 },
}

/// `CardTableSession.view()`'s answer: the table as the player sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub hand_no: u32,
    pub button: i32,
    pub stakes: Stakes,
    pub over: Option<String>,
    pub seats: Vec<ViewTableSeat>,
    pub hand_seats: Vec<usize>,
    pub hand: Option<HandView>,
    /// The last hand's end, as its `showdown` event without its clock.
    pub showdown: Option<SessionEvent>,
}

/// A seat in `SessionView`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewTableSeat {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub stack: i64,
    pub gone: bool,
}

/// `src/systems/card/cardTableSession.js` `CardTableSession`: the evening.
// CLIENT-DECIDES: the shuffle, the patrons' play and every pot of an offline evening (the gold won off the regulars).
pub struct CardTableSession<R: FnMut() -> u32> {
    pub seats: Vec<TableSeat>,
    pub stakes: Stakes,
    pub rand32: R,
    /// A seat index into `seats`, -1 before the first hand.
    pub button: i32,
    pub hand: Option<HandState>,
    /// The hand's seat index -> `seats` index.
    pub hand_seats: Vec<usize>,
    pub hand_no: u32,
    pub next_deal_at: f64,
    pub think_until: f64,
    /// Why the evening ended, once it has.
    pub over: Option<String>,
    /// The last hand's end (a `SessionEvent::Showdown` without its clock), until the next deal.
    pub last_showdown: Option<SessionEvent>,
    pub events: Vec<SessionEvent>,
    /// The quest hooks the JS calls (`noteAct('cards-won')`), for the host to hand on; drain it as it likes.
    pub noted_acts: Vec<&'static str>,
}

impl<R: FnMut() -> u32> CardTableSession<R> {
    /// `new CardTableSession({player, patrons, stakes, rand32, now})`.
    pub fn new(player: PlayerIn, patrons: &[Patron], stakes: Stakes, rand32: R, now: f64) -> Self {
        let mut seats = vec![TableSeat {
            id: player.id,
            name: player.name,
            stack: player.stack,
            kind: "player".into(),
            temper: None,
            gone: false,
        }];
        seats.extend(patrons.iter().map(|p| TableSeat {
            id: p.id.clone(),
            name: p.name.clone(),
            stack: p.stack,
            kind: "patron".into(),
            temper: Some(p.temper.clone()),
            gone: false,
        }));
        CardTableSession {
            seats,
            stakes,
            rand32,
            button: -1,
            hand: None,
            hand_seats: Vec::new(),
            hand_no: 0,
            next_deal_at: now,
            think_until: 0.0,
            over: None,
            last_showdown: None,
            events: Vec::new(),
            noted_acts: Vec::new(),
        }
    }

    /// `playerSeat`: `seats`' index of the player.
    pub fn player_seat(&self) -> usize {
        self.seats.iter().position(|s| s.kind == "player").unwrap_or(0)
    }

    /// `playerInHand`: the player's index in the running hand, or -1.
    pub fn player_in_hand(&self) -> i32 {
        let p = self.player_seat();
        self.hand_seats.iter().position(|&i| i == p).map_or(-1, |k| k as i32)
    }

    /// `liveSeats`: the seats that can play the next hand.
    pub fn live_seats(&self) -> Vec<usize> {
        self.seats.iter().enumerate().filter(|(_, s)| s.stack > 0 && !s.gone).map(|(i, _)| i).collect()
    }

    fn deal(&mut self, now: f64) {
        let live = self.live_seats();
        let p = self.player_seat();
        if live.len() < HOLDEM_SEATS_MIN || !live.contains(&p) {
            let why = if self.seats[p].stack > 0 { "empty" } else { "broke" };
            self.over = Some(why.into());
            self.events.push(SessionEvent::Over { why: why.into(), at: now });
            return;
        }
        let at = live.iter().position(|&i| i as i32 > self.button);
        self.button = live[at.unwrap_or(0)] as i32;
        self.hand_seats = live.clone();
        self.hand_no += 1;
        self.last_showdown = None;
        let seats: Vec<SeatIn> =
            live.iter().map(|&i| SeatIn { id: self.seats[i].id.clone(), stack: self.seats[i].stack as f64 }).collect();
        let button = live.iter().position(|&i| i as i32 == self.button).unwrap_or(0);
        let deck: Vec<i64> = shuffle_deck(&mut self.rand32, None).into_iter().map(i64::from).collect();
        self.hand = new_hand(&seats, button as f64, self.stakes.sb as f64, self.stakes.bb as f64, &deck);
        self.events.push(SessionEvent::Hand {
            hand: self.hand_no,
            button: self.button as usize,
            seats: live.clone(),
            at: now,
        });
        self.think(now, settle_ms((live.len() * 2) as f64, false) + round((GATHER_S + RIFFLE_S) * 1000.0));
        self.after_action(0, now);
    }

    fn think(&mut self, now: f64, settle: f64) {
        let spread = (unit(&mut self.rand32) * THINK_SPREAD_MS).floor();
        self.think_until = now + settle.max(THINK_MS + spread);
    }

    /// `_afterAction`: a street turned, the hand's end. `from` is the board's length before the action (0 at the deal).
    fn after_action(&mut self, from: usize, now: f64) {
        let Some(h) = self.hand.as_ref() else { return };
        let board = h.board.clone();
        for len in [3, 4, 5] {
            if from < len && board.len() >= len {
                if let Some(street) = street_of(len) {
                    self.events.push(SessionEvent::Street { street, board: board[..len].to_vec(), at: now });
                }
            }
        }
        let Some(result) = h.result.clone() else {
            if board.len() > from {
                self.think_until = self.think_until.max(now + settle_ms((board.len() - from) as f64, true));
            }
            return;
        };
        for (k, s) in h.seats.iter().enumerate() {
            if let Some(&i) = self.hand_seats.get(k) {
                self.seats[i].stack = s.stack;
            }
        }
        let holes = view_for(h, -1).seats.into_iter().map(|s| s.hole).collect();
        let end = Showdown { hand: self.hand_no, seats: self.hand_seats.clone(), result, board, holes, at: None };
        self.last_showdown = Some(SessionEvent::Showdown(end.clone()));
        self.events.push(SessionEvent::Showdown(Showdown { at: Some(now), ..end.clone() }));
        let pih = self.player_in_hand();
        if pih >= 0 && end.result.pots.first().is_some_and(|p| p.winners.contains(&(pih as usize))) {
            self.noted_acts.push("cards-won");
        }
        for &i in &self.hand_seats {
            let s = &mut self.seats[i];
            if s.kind == "patron" && s.stack <= 0 && !s.gone {
                s.gone = true;
                self.events.push(SessionEvent::Leave { seat: i, name: s.name.clone(), at: now });
            }
        }
        self.next_deal_at = now + HAND_GAP_MS;
        self.hand = None;
        self.hand_seats.clear();
    }

    /// `_act`: one action at the hand by `seats` index; false when the law refuses it.
    fn act_at(&mut self, seat: usize, action: &Action, now: f64) -> bool {
        let Some(k) = self.hand_seats.iter().position(|&i| i == seat) else { return false };
        let Some(prev) = self.hand.as_ref() else { return false };
        let Some(next) = act(prev, k as i32, action) else { return false };
        let paid = next.seats[k].total - prev.seats[k].total;
        let event = SessionEvent::Act {
            seat,
            kind: action.kind.clone(),
            to: action.to,
            paid,
            bet: Some(action.kind == "raise" && prev.current_bet == 0),
            all_in: Some(next.seats[k].all_in && !prev.seats[k].all_in),
            at: now,
        };
        let from = prev.board.len();
        self.hand = Some(next);
        self.events.push(event);
        self.think(now, 0.0);
        self.after_action(from, now);
        true
    }

    /// `tick`: a patron whose thought is done acts; a finished hand's pause runs out and the next is dealt.
    pub fn tick(&mut self, now: f64) {
        if self.over.is_some() {
            return;
        }
        let Some(h) = self.hand.as_ref() else {
            if now >= self.next_deal_at {
                self.deal(now);
            }
            return;
        };
        let k = h.to_act;
        if k < 0 {
            return;
        }
        let Some(&seat) = self.hand_seats.get(k as usize) else { return };
        let s = &self.seats[seat];
        if s.kind != "patron" || now < self.think_until {
            return;
        }
        let temper = s.temper.as_deref().and_then(temper_of).unwrap_or(PATRON_TEMPERS[0].1);
        let view = view_for(h, k);
        let Some(legal) = legal_actions(h, k) else { return };
        let action = patron_decision(&view, k as usize, &legal, &temper, &mut self.rand32, EQUITY_SAMPLES);
        self.act_at(seat, &action, now);
    }

    /// `legal`: what the player may do now, or `None` when it is not his turn.
    pub fn legal(&self) -> Option<Legal> {
        let k = self.player_in_hand();
        self.hand.as_ref().filter(|_| k >= 0).and_then(|h| legal_actions(h, k))
    }

    /// `playerAct`: the player acts; false when it is not his turn or the law refuses it.
    pub fn player_act(&mut self, action: &Action, now: f64) -> bool {
        if self.legal().is_none() {
            return false;
        }
        self.act_at(self.player_seat(), action, now)
    }

    /// `view`: the hand at the player's seat, and every seat's name, kind, stack and whether gone.
    pub fn view(&self) -> SessionView {
        let k = self.player_in_hand();
        SessionView {
            hand_no: self.hand_no,
            button: self.button,
            stakes: self.stakes,
            over: self.over.clone(),
            seats: self
                .seats
                .iter()
                .map(|s| ViewTableSeat {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    kind: s.kind.clone(),
                    stack: s.stack,
                    gone: s.gone,
                })
                .collect(),
            hand_seats: self.hand_seats.clone(),
            hand: self.hand.as_ref().map(|h| view_for(h, k)),
            showdown: self.last_showdown.clone(),
        }
    }

    /// `drain`: the events since the last drain.
    pub fn drain(&mut self) -> Vec<SessionEvent> {
        std::mem::take(&mut self.events)
    }

    // CLIENT-DECIDES: the chips the player stands up with, which the host turns back into gold.
    /// `leave`: the player stands up - his hand folded out of turn - and takes these chips away.
    pub fn leave(&mut self, now: f64) -> i64 {
        let p = self.player_seat();
        let k = self.player_in_hand();
        if k >= 0 {
            if let Some(prev) = self.hand.as_ref().filter(|h| !h.seats[k as usize].folded) {
                if let Some(next) = fold_seat(prev, k) {
                    let from = prev.board.len();
                    self.hand = Some(next);
                    self.events.push(SessionEvent::Act {
                        seat: p,
                        kind: "fold".into(),
                        to: None,
                        paid: 0,
                        bet: None,
                        all_in: None,
                        at: now,
                    });
                    self.after_action(from, now);
                }
            }
        }
        // Mid-hand, his stack is the hand's (what he had not put in); between hands, the seat's.
        let chips = match self.hand.as_mut() {
            Some(h) if k >= 0 => {
                let c = h.seats[k as usize].stack;
                h.seats[k as usize].stack = 0;
                c
            }
            _ => self.seats[p].stack,
        };
        self.seats[p].stack = 0;
        self.seats[p].gone = true;
        if self.over.is_none() {
            self.over = Some("left".into());
            self.events.push(SessionEvent::Over { why: "left".into(), at: now });
        }
        chips
    }
}
