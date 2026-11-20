//! The cards' law: No-Limit Texas Hold'em as a pure state machine (`src/net/card/cardLaw.js`). A card is 0..51, its
//! rank `c % 13` (0 the deuce .. 12 the ace) and its suit `c / 13` (clubs, diamonds, hearts, spades). Every step returns
//! a new state and never changes the one handed in; a refused step is `None`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::js::is_safe_integer;

/// `src/net/card/cardLaw.js` `RANKS`.
pub const RANKS: &str = "23456789TJQKA";
/// `src/net/card/cardLaw.js` `SUITS`.
pub const SUITS: &str = "cdhs";
/// `src/net/card/cardLaw.js` `DECK_SIZE`.
pub const DECK_SIZE: usize = 52;
/// `src/net/card/cardLaw.js` `HOLDEM_SEATS_MIN`.
pub const HOLDEM_SEATS_MIN: usize = 2;
/// `src/net/card/cardLaw.js` `HOLDEM_SEATS_MAX`.
pub const HOLDEM_SEATS_MAX: usize = 6;

/// `src/net/card/cardLaw.js` `rankOf`.
pub fn rank_of(c: u8) -> u8 {
    c % 13
}
/// `src/net/card/cardLaw.js` `suitOf`.
pub fn suit_of(c: u8) -> u8 {
    c / 13
}
/// `src/net/card/cardLaw.js` `isCard`.
pub fn is_card(c: i64) -> bool {
    (0..DECK_SIZE as i64).contains(&c)
}

/// `src/net/card/cardLaw.js` `cardText`: `As`, `Td`, `2c`, or `None` for what is not a card.
pub fn card_text(c: i64) -> Option<String> {
    if !is_card(c) {
        return None;
    }
    let c = c as u8;
    let r = RANKS.as_bytes()[rank_of(c) as usize] as char;
    let s = SUITS.as_bytes()[suit_of(c) as usize] as char;
    Some(format!("{r}{s}"))
}

/// `src/net/card/cardLaw.js` `parseCard`: the card a two-letter name names (`As`, `td`), or `None`.
pub fn parse_card(text: &str) -> Option<u8> {
    // JS counts UTF-16 units: a two-unit name is two chars of the BMP or one astral char (never a card either way).
    let chars: Vec<char> = text.chars().collect();
    if chars.len() != 2 || text.encode_utf16().count() != 2 {
        return None;
    }
    let r = RANKS.find(chars[0].to_uppercase().next()?)?;
    let s = SUITS.find(chars[1].to_lowercase().next()?)?;
    Some((s * 13 + r) as u8)
}

/// `src/net/card/cardLaw.js` `freshDeck`: the deck in its box order.
pub fn fresh_deck() -> Vec<u8> {
    (0..DECK_SIZE as u8).collect()
}

// shortcut: private copy of src/net/dice.js:drawBelow (owned by module gambit), dedupe at merge.
/// `src/net/dice.js` `drawBelow`: an unbiased draw in 0..m off a source of uniform 32-bit integers.
pub fn draw_below(m: u32, rand32: &mut impl FnMut() -> u32) -> u32 {
    let m = u64::from(m.max(1));
    let limit = (1u64 << 32) - ((1u64 << 32) % m);
    loop {
        let x = u64::from(rand32());
        if x < limit {
            return (x % m) as u32;
        }
    }
}

/// `src/net/card/cardLaw.js` `shuffleDeck`: a Fisher-Yates copy of `deck`, from the top down.
pub fn shuffle_deck(rand32: &mut impl FnMut() -> u32, deck: Option<&[u8]>) -> Vec<u8> {
    let mut d = deck.map_or_else(fresh_deck, <[u8]>::to_vec);
    for i in (1..d.len()).rev() {
        let j = draw_below((i + 1) as u32, rand32) as usize;
        d.swap(i, j);
    }
    d
}

/// `src/net/card/cardLaw.js` `HAND_HIGH_CARD` .. `HAND_STRAIGHT_FLUSH`.
pub const HAND_HIGH_CARD: u8 = 0;
/// See [`HAND_HIGH_CARD`].
pub const HAND_PAIR: u8 = 1;
/// See [`HAND_HIGH_CARD`].
pub const HAND_TWO_PAIR: u8 = 2;
/// See [`HAND_HIGH_CARD`].
pub const HAND_TRIPS: u8 = 3;
/// See [`HAND_HIGH_CARD`].
pub const HAND_STRAIGHT: u8 = 4;
/// See [`HAND_HIGH_CARD`].
pub const HAND_FLUSH: u8 = 5;
/// See [`HAND_HIGH_CARD`].
pub const HAND_FULL_HOUSE: u8 = 6;
/// See [`HAND_HIGH_CARD`].
pub const HAND_QUADS: u8 = 7;
/// See [`HAND_HIGH_CARD`].
pub const HAND_STRAIGHT_FLUSH: u8 = 8;
/// `src/net/card/cardLaw.js` `HAND_NAMES`.
pub const HAND_NAMES: [&str; 9] = [
    "High Card",
    "Pair",
    "Two Pair",
    "Three of a Kind",
    "Straight",
    "Flush",
    "Full House",
    "Four of a Kind",
    "Straight Flush",
];

/// A hand's rank: its category, then the ranks that break a tie inside it, highest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankedHand {
    pub cat: u8,
    pub ranks: Vec<u8>,
}

/// `src/net/card/cardLaw.js` `bestHand`'s answer: the rank and the five cards that make it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BestHand {
    pub cat: u8,
    pub ranks: Vec<u8>,
    pub cards: Vec<u8>,
}

/// `src/net/card/cardLaw.js` `rankFive`: five cards' rank.
pub fn rank_five(five: &[u8]) -> RankedHand {
    let mut counts = [0u8; 13];
    for &c in five {
        counts[rank_of(c) as usize] += 1;
    }
    let mut groups: Vec<(u8, u8)> =
        (0..13u8).rev().filter(|&r| counts[r as usize] > 0).map(|r| (counts[r as usize], r)).collect();
    groups.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let ranks: Vec<u8> = groups.iter().map(|g| g.1).collect();
    let flush = five.first().is_some_and(|&f| five.iter().all(|&c| suit_of(c) == suit_of(f)));
    let mut top: i32 = -1;
    if groups.len() == 5 {
        if ranks[0] - ranks[4] == 4 {
            top = i32::from(ranks[0]);
        } else if ranks[0] == 12 && ranks[1] == 3 {
            top = 3; // the wheel: A-5-4-3-2, the five its top
        }
    }
    if top >= 0 {
        return RankedHand { cat: if flush { HAND_STRAIGHT_FLUSH } else { HAND_STRAIGHT }, ranks: vec![top as u8] };
    }
    if flush {
        return RankedHand { cat: HAND_FLUSH, ranks };
    }
    let shape: Vec<u8> = groups.iter().map(|g| g.0).collect();
    let cat = match shape.as_slice() {
        [4, 1] => HAND_QUADS,
        [3, 2] => HAND_FULL_HOUSE,
        [3, 1, 1] => HAND_TRIPS,
        [2, 2, 1] => HAND_TWO_PAIR,
        [2, 1, 1, 1] => HAND_PAIR,
        _ => HAND_HIGH_CARD,
    };
    RankedHand { cat, ranks }
}

/// `src/net/card/cardLaw.js` `compareHands`: <0, 0, >0 as hand `a` loses to, ties or beats hand `b`.
pub fn compare_hands(a_cat: u8, a_ranks: &[u8], b_cat: u8, b_ranks: &[u8]) -> i32 {
    if a_cat != b_cat {
        return i32::from(a_cat) - i32::from(b_cat);
    }
    for i in 0..a_ranks.len().max(b_ranks.len()) {
        let d = a_ranks.get(i).map_or(-1, |&r| i32::from(r)) - b_ranks.get(i).map_or(-1, |&r| i32::from(r));
        if d != 0 {
            return d;
        }
    }
    0
}

/// `compare_hands` over two best hands.
pub fn compare_best(a: &BestHand, b: &BestHand) -> i32 {
    compare_hands(a.cat, &a.ranks, b.cat, &b.ranks)
}

/// `src/net/card/cardLaw.js` `bestHand`: the best five of five, six or seven cards, or `None` for fewer than five.
pub fn best_hand(cards: &[u8]) -> Option<BestHand> {
    let n = cards.len();
    if n < 5 {
        return None;
    }
    let mut best: Option<BestHand> = None;
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for d in c + 1..n {
                    for e in d + 1..n {
                        let five = [cards[a], cards[b], cards[c], cards[d], cards[e]];
                        let h = rank_five(&five);
                        if best.as_ref().is_none_or(|bh| compare_hands(h.cat, &h.ranks, bh.cat, &bh.ranks) > 0) {
                            best = Some(BestHand { cat: h.cat, ranks: h.ranks, cards: five.to_vec() });
                        }
                    }
                }
            }
        }
    }
    best
}

/// `src/net/card/cardLaw.js` `pokerHandName`: "Full House", "Pair".
pub fn poker_hand_name(cat: u8) -> Option<&'static str> {
    HAND_NAMES.get(cat as usize).copied()
}

/// One pot: its chips and the seats still in that reached it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pot {
    pub amount: i64,
    pub eligible: Vec<usize>,
}

/// `src/net/card/cardLaw.js` `sidePots`: the pots one hand's contributions make, the main pot first.
pub fn side_pots(totals: &[i64], folded: &[bool]) -> Vec<Pot> {
    let mut levels: Vec<i64> = totals.iter().copied().filter(|&t| t > 0).collect();
    levels.sort_unstable();
    levels.dedup();
    let mut pots: Vec<Pot> = Vec::new();
    let mut prev = 0;
    for level in levels {
        let amount: i64 = totals.iter().map(|&t| (t.min(level) - prev).max(0)).sum();
        let eligible: Vec<usize> = totals
            .iter()
            .enumerate()
            .filter(|&(i, &t)| !folded.get(i).copied().unwrap_or(false) && t >= level)
            .map(|(i, _)| i)
            .collect();
        match pots.last_mut() {
            // A layer the same seats contest is the same pot; a layer nobody live reached joins the one below it.
            Some(last) if eligible.is_empty() || eligible == last.eligible => last.amount += amount,
            _ => pots.push(Pot { amount, eligible }),
        }
        prev = level;
    }
    pots
}

/// `src/net/card/cardLaw.js` `STREETS`: the streets in order; `showdown` is the hand's end either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Street {
    Preflop,
    Flop,
    Turn,
    River,
    Showdown,
}

impl Street {
    fn next(self) -> Street {
        match self {
            Street::Preflop => Street::Flop,
            Street::Flop => Street::Turn,
            Street::Turn => Street::River,
            Street::River | Street::Showdown => Street::Showdown,
        }
    }
    /// `BOARD_AFTER`: the cards a street turns.
    fn board_after(self) -> usize {
        match self {
            Street::Flop => 3,
            Street::Turn | Street::River => 1,
            _ => 0,
        }
    }
}

/// One seat of a hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandSeat {
    pub id: String,
    pub stack: i64,
    pub bet: i64,
    pub total: i64,
    pub hole: Vec<u8>,
    pub folded: bool,
    pub all_in: bool,
    pub acted: bool,
    pub acted_at: i64,
}

/// A pot as the hand's end awarded it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AwardedPot {
    pub amount: i64,
    pub eligible: Vec<usize>,
    pub winners: Vec<usize>,
}

/// The hand's end: shown down or won uncontested, the pots, each seat's payout, the shown hands by seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandResult {
    pub shown: bool,
    pub pots: Vec<AwardedPot>,
    pub payouts: Vec<i64>,
    pub hands: BTreeMap<usize, BestHand>,
}

/// `src/net/card/cardLaw.js` `newHand`'s state: one hand of Hold'em.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandState {
    pub seats: Vec<HandSeat>,
    pub button: usize,
    pub sb: i64,
    pub bb: i64,
    pub deck: Vec<u8>,
    pub burned: Vec<u8>,
    pub board: Vec<u8>,
    pub street: Street,
    pub to_act: i32,
    pub current_bet: i64,
    pub min_raise: i64,
    pub result: Option<HandResult>,
}

/// A seat at a new table: its id and its stack (a JS number, checked to be a whole count of chips).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeatIn {
    pub id: String,
    pub stack: f64,
}

/// A raise's range: the totals this round a raise may make.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaiseRange {
    pub min: i64,
    pub max: i64,
}

/// `src/net/card/cardLaw.js` `legalActions`' answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Legal {
    pub seat: usize,
    pub fold: bool,
    pub check: bool,
    pub call: i64,
    pub raise: Option<RaiseRange>,
}

/// An action: `{type: 'fold'|'check'|'call'}` or `{type: 'raise', to}` (`to` a JS number, checked by the law).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Action {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<f64>,
}

impl Action {
    /// `{type}` with no `to`.
    pub fn of(kind: &str) -> Action {
        Action { kind: kind.to_string(), to: None }
    }
    /// `{type: 'raise', to}`.
    pub fn raise(to: f64) -> Action {
        Action { kind: "raise".to_string(), to: Some(to) }
    }
}

/// A count of chips: a safe integer, never negative.
fn chips(v: f64) -> bool {
    is_safe_integer(v) && v >= 0.0
}

fn next_seat(n: usize, i: usize) -> usize {
    (i + 1) % n
}

fn can_act(s: &HandSeat) -> bool {
    !s.folded && !s.all_in
}

/// What seat `i` owes to stay in (`owedBy`): the round's bet, or with nobody left to act only what another live seat bet.
fn owed_by(st: &HandState, i: usize) -> i64 {
    let mut top = 0;
    let mut others = false;
    for (k, o) in st.seats.iter().enumerate() {
        if k == i || o.folded {
            continue;
        }
        if can_act(o) {
            others = true;
        }
        top = top.max(o.bet);
    }
    let bet = if others { st.current_bet } else { st.current_bet.min(top) };
    (bet - st.seats[i].bet).max(0)
}

/// `src/net/card/cardLaw.js` `newHand`: a new hand, the blinds posted and the holes dealt, or `None` for a refused table.
pub fn new_hand(seats: &[SeatIn], button: f64, sb: f64, bb: f64, deck: &[i64]) -> Option<HandState> {
    let n = seats.len();
    if !(HOLDEM_SEATS_MIN..=HOLDEM_SEATS_MAX).contains(&n) {
        return None;
    }
    if seats.iter().any(|s| s.id.is_empty() || !chips(s.stack) || s.stack < 1.0) {
        return None;
    }
    let mut ids: Vec<&str> = seats.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != n {
        return None;
    }
    if !chips(sb) || !chips(bb) || sb < 1.0 || bb < sb {
        return None;
    }
    if !super::js::is_integer(button) || button < 0.0 || button >= n as f64 {
        return None;
    }
    if deck.len() != DECK_SIZE || !deck.iter().all(|&c| is_card(c)) {
        return None;
    }
    let mut seen = [false; DECK_SIZE];
    for &c in deck {
        if std::mem::replace(&mut seen[c as usize], true) {
            return None;
        }
    }
    let button = button as usize;
    let mut st = HandState {
        seats: seats
            .iter()
            .map(|s| HandSeat {
                id: s.id.clone(),
                stack: s.stack as i64,
                bet: 0,
                total: 0,
                hole: Vec::new(),
                folded: false,
                all_in: false,
                acted: false,
                acted_at: 0,
            })
            .collect(),
        button,
        sb: sb as i64,
        bb: bb as i64,
        deck: deck.iter().map(|&c| c as u8).collect(),
        burned: Vec::new(),
        board: Vec::new(),
        street: Street::Preflop,
        to_act: -1,
        current_bet: 0,
        min_raise: bb as i64,
        result: None,
    };
    // Heads-up the button is the small blind; otherwise the two seats after it.
    let sb_seat = if n == 2 { button } else { next_seat(n, button) };
    let bb_seat = next_seat(n, sb_seat);
    post(&mut st, sb_seat, sb as i64);
    post(&mut st, bb_seat, bb as i64);
    st.current_bet = bb as i64;
    for _ in 0..2 {
        for k in 1..=n {
            let c = take(&mut st.deck);
            st.seats[(button + k) % n].hole.extend(c);
        }
    }
    st.to_act = first_to_act(&st, next_seat(n, bb_seat));
    Some(settle_if_done(st))
}

/// `deck.shift()`.
fn take(deck: &mut Vec<u8>) -> Option<u8> {
    if deck.is_empty() {
        None
    } else {
        Some(deck.remove(0))
    }
}

fn post(st: &mut HandState, i: usize, amount: i64) {
    let s = &mut st.seats[i];
    let paid = amount.min(s.stack);
    s.stack -= paid;
    s.bet += paid;
    s.total += paid;
    if s.stack == 0 {
        s.all_in = true;
    }
}

/// The first seat from `from` round that still owes an action this round, or -1.
fn first_to_act(st: &HandState, from: usize) -> i32 {
    let n = st.seats.len();
    let bettors = st.seats.iter().filter(|s| can_act(s)).count();
    for k in 0..n {
        let i = (from + k) % n;
        let s = &st.seats[i];
        if can_act(s) && (owed_by(st, i) > 0 || (!s.acted && bettors >= 2)) {
            return i as i32;
        }
    }
    -1
}

/// `src/net/card/cardLaw.js` `legalActions`: what the seat to act may do, or `None` when it is not this seat's turn.
pub fn legal_actions(st: &HandState, seat: i32) -> Option<Legal> {
    if st.result.is_some() || st.to_act != seat || seat < 0 {
        return None;
    }
    let seat = seat as usize;
    let s = st.seats.get(seat)?;
    let owe = owed_by(st, seat);
    let call = owe.min(s.stack);
    let reach = s.bet + s.stack;
    // A seat that acted may raise again only when the raising since its action adds up to a full raise.
    let open = !s.acted || st.current_bet - s.acted_at >= st.min_raise;
    let others = st.seats.iter().enumerate().any(|(i, o)| i != seat && can_act(o));
    let raise = (open && others && reach > st.current_bet)
        .then(|| RaiseRange { min: (st.current_bet + st.min_raise).min(reach), max: reach });
    Some(Legal { seat, fold: true, check: owe <= 0, call: if owe > 0 { call } else { 0 }, raise })
}

/// `src/net/card/cardLaw.js` `act`: the hand after the seat to act acts, or `None` for an action the law refuses.
pub fn act(st: &HandState, seat: i32, action: &Action) -> Option<HandState> {
    let legal = legal_actions(st, seat)?;
    let mut next = st.clone();
    let si = legal.seat;
    match action.kind.as_str() {
        "fold" => next.seats[si].folded = true,
        "check" => {
            if !legal.check {
                return None;
            }
        }
        "call" => {
            if legal.call == 0 {
                return None;
            }
            let s = &mut next.seats[si];
            s.stack -= legal.call;
            s.bet += legal.call;
            s.total += legal.call;
            if s.stack == 0 {
                s.all_in = true;
            }
        }
        "raise" => {
            let r = legal.raise?;
            let to = action.to?;
            if !chips(to) || to < r.min as f64 || to > r.max as f64 {
                return None;
            }
            let to = to as i64;
            let s = &mut next.seats[si];
            let put = to - s.bet;
            s.stack -= put;
            s.bet = to;
            s.total += put;
            if s.stack == 0 {
                s.all_in = true;
            }
            if to - next.current_bet >= next.min_raise {
                next.min_raise = to - next.current_bet; // a full raise sets the next
            }
            next.current_bet = to;
        }
        _ => return None,
    }
    let cb = next.current_bet;
    let s = &mut next.seats[si];
    s.acted = true;
    s.acted_at = cb;
    next.to_act = first_to_act(&next, next_seat(next.seats.len(), si));
    Some(settle_if_done(next))
}

/// `src/net/card/cardLaw.js` `foldSeat`: a seat folded out of turn, or `None` for a hand over or a seat already out.
pub fn fold_seat(st: &HandState, seat: i32) -> Option<HandState> {
    if st.result.is_some() || seat < 0 || st.seats.get(seat as usize).is_none_or(|s| s.folded) {
        return None;
    }
    if st.to_act == seat {
        return act(st, seat, &Action::of("fold"));
    }
    let mut next = st.clone();
    next.seats[seat as usize].folded = true;
    next.to_act = if next.to_act >= 0 { first_to_act(&next, next.to_act as usize) } else { -1 };
    Some(settle_if_done(next))
}

/// `src/net/card/cardLaw.js` `timeoutAction`: check when the seat to act can, fold when it cannot.
pub fn timeout_action(st: &HandState) -> Option<Action> {
    let legal = legal_actions(st, st.to_act)?;
    Some(Action::of(if legal.check { "check" } else { "fold" }))
}

fn live_count(st: &HandState) -> usize {
    st.seats.iter().filter(|s| !s.folded).count()
}

/// `settleIfDone`: ends the round when nobody owes an action, deals on, runs the board out, settles.
fn settle_if_done(mut st: HandState) -> HandState {
    if live_count(&st) == 1 {
        return finish(st, false);
    }
    while st.to_act < 0 {
        if st.street == Street::River {
            return finish(st, true);
        }
        for s in &mut st.seats {
            s.bet = 0;
            s.acted = false;
            s.acted_at = 0;
        }
        st.current_bet = 0;
        st.min_raise = st.bb;
        st.street = st.street.next();
        let burn = take(&mut st.deck);
        st.burned.extend(burn);
        for _ in 0..st.street.board_after() {
            let c = take(&mut st.deck);
            st.board.extend(c);
        }
        st.to_act = first_to_act(&st, next_seat(st.seats.len(), st.button));
    }
    st
}

/// `finish`: every pot to the best hand among its eligible seats, odd chips from the seat left of the button.
fn finish(mut st: HandState, shown: bool) -> HandState {
    let n = st.seats.len();
    let totals: Vec<i64> = st.seats.iter().map(|s| s.total).collect();
    let folded: Vec<bool> = st.seats.iter().map(|s| s.folded).collect();
    let pots = side_pots(&totals, &folded);
    let mut hands: BTreeMap<usize, BestHand> = BTreeMap::new();
    if shown {
        for (i, s) in st.seats.iter().enumerate() {
            if !s.folded {
                let mut cards = s.hole.clone();
                cards.extend_from_slice(&st.board);
                if let Some(h) = best_hand(&cards) {
                    hands.insert(i, h);
                }
            }
        }
    }
    let mut payouts = vec![0i64; n];
    let order: Vec<usize> = (0..n).map(|k| (st.button + 1 + k) % n).collect();
    let still_in: Vec<usize> = (0..n).filter(|&i| !st.seats[i].folded).collect();
    let awarded = pots
        .into_iter()
        .map(|pot| {
            let mut winners = if shown { pot.eligible.clone() } else { still_in.clone() };
            if shown && winners.len() > 1 {
                let mut best: Option<&BestHand> = None;
                for i in &winners {
                    if let Some(h) = hands.get(i) {
                        if best.is_none_or(|b| compare_best(h, b) > 0) {
                            best = Some(h);
                        }
                    }
                }
                if let Some(b) = best {
                    winners.retain(|i| hands.get(i).is_some_and(|h| compare_best(h, b) == 0));
                }
            }
            let w = winners.len().max(1) as i64;
            let share = pot.amount / w;
            let mut odd = pot.amount - share * winners.len() as i64;
            for &i in &order {
                if !winners.contains(&i) {
                    continue;
                }
                payouts[i] += share + i64::from(odd > 0);
                if odd > 0 {
                    odd -= 1;
                }
            }
            AwardedPot { amount: pot.amount, eligible: pot.eligible, winners }
        })
        .collect();
    for (s, p) in st.seats.iter_mut().zip(&payouts) {
        s.stack += p;
        s.bet = 0;
    }
    st.street = Street::Showdown;
    st.to_act = -1;
    st.result = Some(HandResult { shown, pots: awarded, payouts, hands });
    st
}

/// A seat as `viewFor` shows it: another seat's hole only when shown down and still in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewSeat {
    pub id: String,
    pub stack: i64,
    pub bet: i64,
    pub total: i64,
    pub folded: bool,
    pub all_in: bool,
    pub hole: Option<Vec<u8>>,
}

/// `src/net/card/cardLaw.js` `viewFor`'s answer: the hand as one seat may see it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandView {
    pub button: usize,
    pub sb: i64,
    pub bb: i64,
    pub board: Vec<u8>,
    pub street: Street,
    pub to_act: i32,
    pub current_bet: i64,
    pub min_raise: i64,
    pub seats: Vec<ViewSeat>,
    pub result: Option<HandResult>,
}

/// `src/net/card/cardLaw.js` `viewFor`: the hand as seat `seat` sees it (-1 a spectator): never the deck or the burns.
pub fn view_for(st: &HandState, seat: i32) -> HandView {
    let shown = st.result.as_ref().is_some_and(|r| r.shown);
    HandView {
        button: st.button,
        sb: st.sb,
        bb: st.bb,
        board: st.board.clone(),
        street: st.street,
        to_act: st.to_act,
        current_bet: st.current_bet,
        min_raise: st.min_raise,
        seats: st
            .seats
            .iter()
            .enumerate()
            .map(|(i, s)| ViewSeat {
                id: s.id.clone(),
                stack: s.stack,
                bet: s.bet,
                total: s.total,
                folded: s.folded,
                all_in: s.all_in,
                hole: (i as i32 == seat || (shown && !s.folded)).then(|| s.hole.clone()),
            })
            .collect(),
        result: st.result.clone(),
    }
}
