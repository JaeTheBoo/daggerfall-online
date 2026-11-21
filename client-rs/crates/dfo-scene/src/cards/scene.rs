//! src/world/card/cardScene.js: the table's evening as card and chip bodies on the cloth. The session's events (the rule thread's,
//! taken here as plain data) throw the hole cards, burn and turn the board, slide a fold to the muck, turn a shown
//! hand and push the bets and the pot; `poses(t)` is the whole picture at clock `t` (seconds). Nothing here draws.

use crate::makers::js::{cos, sin, PI};

use super::motion::{
    chip_discs, deal_motion, flip_motion, flip_shift, gather_motion, hash_seed, push_at, riffle_at, Chip, Deal, Motion,
    Pose, CARD_L, CARD_T, CARD_W, DEAL_LIFT, DEAL_STAGGER, DECK_CARDS, DECK_PLATES, GATHER_S, PUSH_S, RIFFLE_S,
    SCOOP_LIFT, V3,
};
use super::tables::{Frame, SEAT_OUT};

/// The places on the cloth, metres in from a seat's edge.
pub const HOLE_IN: f64 = 0.12;
pub const BET_IN: f64 = 0.26;
pub const STACK_IN: f64 = 0.06;
pub const STACK_SIDE: f64 = 0.13;
/// The board's row and the pot's and muck's offsets across it.
pub const BOARD_SLOTS: usize = 5;
pub const BOARD_GAP: f64 = CARD_W * 1.25;
pub const POT_ACROSS: f64 = 0.13;
/// A bet's clearance from the middle's things, and the least a small table squeezes the places in to.
pub const CHIP_CLEAR: f64 = 0.07;
pub const PLACE_FIT_MIN: f64 = 0.35;
/// From a card's settling to its turning; and the beat between the last card turned and the pot's push.
pub const TURN_DELAY: f64 = 0.12;
pub const POT_BEAT: f64 = 0.35;

/// A physical seat as the cloth needs it (cardTables' Seat's feet and yaw).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatAt {
    pub feet: V3,
    pub yaw: f64,
}

/// A seat's places: its two hole cards, its bet, its stack, the dealer's hand over its edge and its deck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatPlace {
    pub yaw: f64,
    pub holes: [V3; 2],
    pub bet: V3,
    pub stack: V3,
    pub deal: V3,
    pub deck: V3,
}

/// tablePlaces' result.
#[derive(Clone, Debug, PartialEq)]
pub struct Places {
    pub seats: Vec<SeatPlace>,
    pub board: Vec<V3>,
    pub board_yaw: f64,
    pub burn: V3,
    pub muck: V3,
    pub pot: V3,
    pub table: Frame,
}

/// tablePlaces: the places for the session's seats; `seat_of[i]` the physical seat of session seat i.
pub fn table_places(frame: &Frame, seats: &[SeatAt], seat_of: &[usize]) -> Places {
    let top = frame.centre[1];
    let a = [sin(frame.axis_yaw), cos(frame.axis_yaw)];
    let p = [cos(frame.axis_yaw), 0.0 - sin(frame.axis_yaw)];
    let at = |u: f64, v: f64| [frame.centre[0] + a[0] * u + p[0] * v, top, frame.centre[2] + a[1] * u + p[1] * v];
    let seat_place = |s: &SeatAt| {
        let f = [sin(s.yaw), cos(s.yaw)];
        let r = [cos(s.yaw), 0.0 - sin(s.yaw)];
        // A small table's places come no closer than the middle's own things; a big table keeps the full distances.
        let room = (frame.centre[0] - s.feet[0]) * f[0] + (frame.centre[2] - s.feet[2]) * f[1] - SEAT_OUT;
        let along_board = (f[0] * a[0] + f[1] * a[1]).abs() > std::f64::consts::FRAC_1_SQRT_2;
        let clear = if along_board {
            (BOARD_SLOTS as f64 / 2.0 + 1.0) * BOARD_GAP + CARD_L / 2.0 + CHIP_CLEAR
        } else {
            POT_ACROSS + CHIP_CLEAR
        };
        let fit = PLACE_FIT_MIN.max(1f64.min((room - clear) / BET_IN));
        let inward = |d: f64, side: f64| {
            [
                s.feet[0] + f[0] * (SEAT_OUT + d * fit) + r[0] * side,
                top,
                s.feet[2] + f[1] * (SEAT_OUT + d * fit) + r[1] * side,
            ]
        };
        let edge = inward(0.0, 0.0);
        SeatPlace {
            yaw: s.yaw,
            holes: [inward(HOLE_IN, -CARD_W * 0.56), inward(HOLE_IN, CARD_W * 0.56)],
            bet: inward(BET_IN, 0.0),
            stack: inward(STACK_IN, STACK_SIDE),
            deal: [edge[0], top + DEAL_LIFT, edge[2]],
            deck: inward(BET_IN * 0.7, -CARD_W * 2.2),
        }
    };
    let half = BOARD_SLOTS as f64 / 2.0;
    Places {
        seats: seat_of.iter().map(|&k| seat_place(&seats[k])).collect(),
        board: (0..BOARD_SLOTS).map(|i| at((i as f64 - (BOARD_SLOTS as f64 - 1.0) / 2.0) * BOARD_GAP, 0.0)).collect(),
        board_yaw: frame.axis_yaw + PI / 2.0,
        // A gap and a half off the first slot: never on its plane.
        burn: at(-(half + 1.0) * BOARD_GAP, 0.0),
        muck: at(0.0, POT_ACROSS),
        pot: at(0.0, -POT_ACROSS),
        table: *frame,
    }
}

/// A session event (the rule thread's), with its clock `at_ms`.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A hand begins: its number, the button's seat, the seats dealt in (in order) and the relay's seed, if any.
    Hand { at_ms: f64, hand: i64, button: usize, seats: Vec<usize>, seed: Option<u32> },
    /// A seat acts: what it paid in, and whether it folded.
    Act { at_ms: f64, seat: usize, paid: f64, fold: bool },
    /// A street: the board so far.
    Street { at_ms: f64, board: Vec<i32> },
    /// The showdown: the seats in the hand, their holes where known, whether shown, the pots' total and each seat's
    /// payout (by the order of `seats`).
    Showdown { at_ms: f64, seats: Vec<usize>, holes: Vec<Option<[i32; 2]>>, shown: bool, pot: f64, payouts: Vec<f64> },
}

/// Where a card is: a session seat's, or the board, burn, muck, gathered deck or deck pile.
pub const SEAT_BOARD: i32 = -1;
pub const SEAT_BURN: i32 = -2;
pub const SEAT_MUCK: i32 = -3;
pub const SEAT_GATHERED: i32 = -4;
pub const SEAT_PILE: i32 = -5;

#[derive(Clone, Debug, PartialEq)]
struct Card {
    id: String,
    card: i32,
    seat: i32,
    motions: Vec<Motion>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Push {
    amount: f64,
    from: V3,
    to: V3,
    t0: f64,
    yaw: f64,
    into_pot: bool,
    to_seat: Option<usize>,
    pot_share: f64,
}

impl Push {
    fn is_share(&self) -> bool {
        self.pot_share != 0.0 && !self.pot_share.is_nan()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Riffle {
    t0: f64,
    at: V3,
    yaw: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Deck {
    at: V3,
    yaw: f64,
    from: f64,
    up_to: f64,
}

/// A card body's tag: its id, whose it is and whether it rests (the riffle's plates carry none).
#[derive(Clone, Debug, PartialEq)]
pub struct CardTag {
    pub id: String,
    pub seat: i32,
    pub settled: bool,
}

/// A card body at `t`: the card (-1 face unknown), its pose, and its tag.
#[derive(Clone, Debug, PartialEq)]
pub struct CardBody {
    pub card: i32,
    pub pos: V3,
    pub yaw: f64,
    pub roll: f64,
    pub tag: Option<CardTag>,
}

/// The picture at a clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub cards: Vec<CardBody>,
    pub chips: Vec<Chip>,
}

/// A session seat in the view: its stack, and whether it has gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewSeat {
    pub stack: f64,
    pub gone: bool,
}

/// A seat in the hand: its stack, its bet on the street and all it has put in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandSeat {
    pub stack: f64,
    pub bet: f64,
    pub total: f64,
}

/// The session's view(): its seats, the hand's seats (`hand_seats[k]` the session seat of hand seat k) and the hand.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub seats: Vec<ViewSeat>,
    pub hand_seats: Vec<usize>,
    pub hand: Option<Vec<HandSeat>>,
}

/// The table's evening on the cloth.
#[derive(Clone, Debug, PartialEq)]
pub struct CardScene {
    pub places: Places,
    pub player_seat: usize,
    pub table_seed: u32,
    cards: Vec<Card>,
    hand_no: i64,
    board: usize,
    dealer: usize,
    pushes: Vec<Push>,
    last_bets: Vec<(usize, f64)>,
    busy_until: f64,
    riffle: Option<Riffle>,
    deck: Option<Deck>,
}

fn rest(p: V3, layer: f64) -> V3 {
    [p[0], p[1] + CARD_T * (0.5 + layer), p[2]]
}

fn pose_of(c: &Card, t: f64) -> Pose {
    let mut m = &c.motions[0];
    for x in &c.motions {
        if t >= x.t0() {
            m = x;
        }
    }
    m.at(t)
}

fn rest_of(c: &Card) -> Pose {
    c.motions[c.motions.len() - 1].at(f64::INFINITY)
}

impl CardScene {
    pub fn new(places: Places, player_seat: usize, table_seed: u32) -> Self {
        CardScene {
            places,
            player_seat,
            table_seed,
            cards: Vec::new(),
            hand_no: 0,
            board: 0,
            dealer: 0,
            pushes: Vec::new(),
            last_bets: Vec::new(),
            busy_until: 0.0,
            riffle: None,
            deck: None,
        }
    }

    fn set_bet(&mut self, seat: usize, amount: f64) {
        match self.last_bets.iter_mut().find(|b| b.0 == seat) {
            Some(b) => b.1 = amount,
            None => self.last_bets.push((seat, amount)),
        }
    }

    /// One session event. `hole_of(seat, r)` is the card a seat's r-th hole card is when the viewer may know it, else -1.
    pub fn on_event(&mut self, e: &Event, mut hole_of: impl FnMut(usize, usize) -> i32) {
        match e {
            Event::Hand { at_ms, hand, button, seats, seed } => {
                let t = at_ms / 1000.0;
                let (deck_at, deck_yaw) = (self.places.seats[*button].deck, self.places.seats[*button].yaw);
                // The last hand is gathered to the new dealer's deck first, its pile with it as it lies.
                let pile = if self.pile_shown(t) { self.deck_pile(t) } else { Vec::new() };
                let old = std::mem::take(&mut self.cards);
                let mut cards: Vec<Card> = pile
                    .iter()
                    .enumerate()
                    .map(|(k, p)| {
                        let from = Pose { pos: p.pos, yaw: p.yaw, roll: p.roll, moving: false, held: false };
                        Card {
                            card: -1,
                            id: format!("p{hand}:{k}"),
                            seat: SEAT_GATHERED,
                            motions: vec![Motion::Gather(gather_motion(&from, rest(deck_at, k as f64), deck_yaw, t))],
                        }
                    })
                    .collect();
                for (i, c) in old.into_iter().filter(|c| c.seat != SEAT_GATHERED).enumerate() {
                    let from = pose_of(&c, t);
                    let to = rest(deck_at, DECK_PLATES as f64 + i as f64 * 0.1);
                    let mut motions = c.motions;
                    motions.push(Motion::Gather(gather_motion(&from, to, deck_yaw, t)));
                    cards.push(Card { id: format!("g{hand}:{i}"), card: c.card, seat: SEAT_GATHERED, motions });
                }
                self.cards = cards;
                let gather = if self.cards.is_empty() { 0.0 } else { GATHER_S };
                self.pushes.clear();
                self.last_bets.clear();
                self.busy_until = t;
                self.hand_no = *hand;
                if let Some(s) = seed {
                    self.table_seed = *s;
                }
                self.board = 0;
                self.dealer = *button;
                let n = seats.len() as i64;
                let btn = seats.iter().position(|s| s == button).map_or(-1, |i| i as i64);
                let from = self.places.seats[*button].deal;
                self.riffle = Some(Riffle { t0: t + gather, at: deck_at, yaw: deck_yaw });
                let deal_at = t + gather + RIFFLE_S;
                self.deck = Some(Deck { at: deck_at, yaw: deck_yaw, from: t + gather, up_to: deal_at });
                let mut order = 0.0;
                for r in 0..2 {
                    for k in 1..=n {
                        let seat = seats[((btn + k) % n) as usize];
                        let place = self.places.seats[seat];
                        let mine = seat == self.player_seat;
                        let m = deal_motion(Deal {
                            from,
                            to: rest(place.holes[r], r as f64),
                            yaw: place.yaw,
                            roll: PI,
                            t0: deal_at + DEAL_STAGGER * order,
                            seed: hash_seed(&[self.table_seed as i64, self.hand_no, seat as i64, r as i64]),
                            from_yaw: None,
                            from_roll: PI,
                        });
                        order += 1.0;
                        let mut motions = vec![Motion::Deal(m)];
                        if mine {
                            // He turns his own up where they lie.
                            let yaw = m.at(f64::INFINITY).yaw;
                            motions.push(Motion::Flip(flip_motion(m.rest, yaw, PI, m.t1 + TURN_DELAY, false, yaw)));
                        }
                        self.busy_until = self.busy_until.max(motions[motions.len() - 1].t1());
                        self.cards.push(Card {
                            id: format!("h{}:{seat}:{r}", self.hand_no),
                            card: if mine { hole_of(seat, r) } else { -1 },
                            seat: seat as i32,
                            motions,
                        });
                    }
                }
            }
            Event::Act { at_ms, seat, paid, fold } => {
                // A seat's chips go out with its action: the call that closes a street comes in one drain with it.
                if *paid > 0.0 {
                    let was = self.last_bets.iter().find(|b| b.0 == *seat).map_or(0.0, |b| b.1);
                    self.set_bet(*seat, was + paid);
                }
                if *fold {
                    self.fold(at_ms / 1000.0, *seat as i32);
                }
            }
            Event::Street { at_ms, board } => self.street(at_ms / 1000.0, board),
            Event::Showdown { at_ms, seats, holes, shown, pot, payouts } => {
                self.showdown(at_ms / 1000.0, seats, holes, *shown, *pot, payouts)
            }
        }
    }

    fn street(&mut self, t: f64, board: &[i32]) {
        self.push_bets(t);
        // An all-in's run-out says its streets in one drain: each waits for the last one's cards.
        let t0 = t.max(self.busy_until);
        let from = self.places.seats[self.dealer].deal;
        let mut order = 0.0;
        let burns = self.cards.iter().filter(|c| c.seat == SEAT_BURN).count();
        let burn = deal_motion(Deal {
            from,
            to: rest(self.places.burn, burns as f64),
            yaw: self.places.board_yaw,
            roll: PI,
            t0,
            seed: hash_seed(&[self.table_seed as i64, self.hand_no, 90 + self.board as i64]),
            from_yaw: None,
            from_roll: PI,
        });
        self.cards.push(Card {
            id: format!("b{}:{}", self.hand_no, self.board),
            card: -1,
            seat: SEAT_BURN,
            motions: vec![Motion::Deal(burn)],
        });
        order += 1.0;
        for (i, &card) in board.iter().enumerate().skip(self.board) {
            // Thrown a width short: the turn over the edge lays it on its slot; neighbours a millimetre apart.
            let m = deal_motion(Deal {
                from,
                to: flip_shift(rest(self.places.board[i], (i & 1) as f64), self.places.board_yaw),
                yaw: self.places.board_yaw,
                roll: PI,
                t0: t0 + DEAL_STAGGER * order,
                seed: hash_seed(&[self.table_seed as i64, self.hand_no, 100 + i as i64]),
                from_yaw: None,
                from_roll: PI,
            });
            order += 1.0;
            let flip = flip_motion(m.rest, m.at(f64::INFINITY).yaw, PI, m.t1 + TURN_DELAY, true, self.places.board_yaw);
            self.cards.push(Card {
                id: format!("c{}:{i}", self.hand_no),
                card,
                seat: SEAT_BOARD,
                motions: vec![Motion::Deal(m), Motion::Flip(flip)],
            });
            self.busy_until = self.busy_until.max(flip.t1);
        }
        self.board = board.len();
    }

    fn fold(&mut self, t: f64, seat: i32) {
        // The folded hand slides face down to the muck from where it is now.
        let mut layer = self.cards.iter().filter(|c| c.seat == SEAT_MUCK).count() as i64;
        let (muck, yaw, seed, hand) = (self.places.muck, self.places.board_yaw, self.table_seed, self.hand_no);
        for c in self.cards.iter_mut().filter(|c| c.seat == seat) {
            let at = pose_of(c, t);
            let to = rest(muck, layer as f64);
            layer += 1;
            c.motions.push(Motion::Deal(deal_motion(Deal {
                from: at.pos,
                to,
                yaw,
                roll: PI,
                t0: t,
                seed: hash_seed(&[seed as i64, hand, 200 + layer]),
                from_yaw: Some(at.yaw),
                from_roll: at.roll,
            })));
            c.seat = SEAT_MUCK;
        }
    }

    fn showdown(
        &mut self,
        t: f64,
        seats: &[usize],
        holes: &[Option<[i32; 2]>],
        shown: bool,
        pot: f64,
        payouts: &[f64],
    ) {
        self.push_bets(t);
        // The hands turn once the board is down, and the pot goes once they have turned.
        let t0 = t.max(self.busy_until);
        if shown {
            let mut order = 0.0;
            for (k, &seat) in seats.iter().enumerate() {
                let Some(h) = holes.get(k).copied().flatten() else {
                    continue;
                };
                for c in self.cards.iter_mut().filter(|c| c.seat == seat as i32) {
                    let at = rest_of(c);
                    if cos(at.roll) > 0.0 {
                        continue;
                    }
                    let r: usize = c.id.split(':').nth(2).and_then(|s| s.parse().ok()).unwrap_or(0);
                    c.card = h[r];
                    let flip = flip_motion(at.pos, at.yaw, at.roll, t0 + DEAL_STAGGER * order, false, at.yaw);
                    order += 1.0;
                    c.motions.push(Motion::Flip(flip));
                    self.busy_until = self.busy_until.max(flip.t1);
                }
            }
        }
        // The pot to its winners after the turn, a share each, one after another.
        let winners: Vec<usize> = payouts.iter().enumerate().filter(|(_, &p)| p > 0.0).map(|(k, _)| seats[k]).collect();
        let at = t0.max(self.busy_until).max(t + PUSH_S) + POT_BEAT;
        for (n, &w) in winners.iter().enumerate() {
            let k = seats.iter().position(|&s| s == w).unwrap_or(0);
            self.pushes.push(Push {
                amount: payouts[k],
                from: self.places.pot,
                to: self.places.seats[w].stack,
                t0: at + n as f64 * PUSH_S * 0.5,
                yaw: self.places.seats[w].yaw,
                into_pot: false,
                to_seat: Some(w),
                pot_share: pot,
            });
        }
    }

    /// Whether the squared deck lies on the cloth at `t`: not while the riffle holds it, nor before it is gathered.
    fn pile_shown(&self, t: f64) -> bool {
        let Some(deck) = self.deck else {
            return false;
        };
        let riffling = self.riffle.is_some_and(|r| t >= r.t0) && t < deck.up_to;
        t >= deck.from && !riffling
    }

    /// The deck's plates at `t`, fewer as its cards leave the dealer's hand, never fewer than one.
    fn deck_pile(&self, t: f64) -> Vec<CardBody> {
        let Some(deck) = self.deck else {
            return Vec::new();
        };
        let thrown = self.cards.iter().filter(|c| c.seat != SEAT_GATHERED && t > c.motions[0].t0()).count();
        let n = 1f64.max(((DECK_PLATES as f64 * (DECK_CARDS as f64 - thrown as f64)) / DECK_CARDS as f64).ceil());
        (0..n as usize)
            .map(|k| CardBody {
                card: -1,
                pos: rest(deck.at, k as f64),
                yaw: deck.yaw,
                roll: PI,
                tag: Some(CardTag { id: format!("d{}:{k}", self.hand_no), seat: SEAT_PILE, settled: true }),
            })
            .collect()
    }

    /// The clock the cloth is still until: the last card turned and the pot's last share home.
    pub fn settled_at(&self) -> f64 {
        self.pushes.iter().fold(self.busy_until, |a, p| a.max(p.t0 + PUSH_S))
    }

    fn push_bets(&mut self, t: f64) {
        for &(seat, amount) in &self.last_bets {
            if amount > 0.0 {
                let place = self.places.seats[seat];
                self.pushes.push(Push {
                    amount,
                    from: place.bet,
                    to: self.places.pot,
                    t0: t,
                    yaw: place.yaw,
                    into_pot: true,
                    to_seat: None,
                    pot_share: 0.0,
                });
            }
        }
        self.last_bets.clear();
    }

    /// The picture at clock `t`. `view` gives the stacks, bets and pot (and notes each seat's bet for the street's
    /// push); `carried` is chips the player is carrying off a seat's stack: (seat, amount).
    pub fn poses(&mut self, t: f64, view: Option<&View>, carried: Option<(usize, f64)>) -> Picture {
        let mut cards = Vec::new();
        for c in &self.cards {
            let settled = t >= c.motions[c.motions.len() - 1].t1();
            if c.seat == SEAT_GATHERED && settled {
                continue;
            }
            let p = pose_of(c, t);
            if p.held {
                continue;
            }
            cards.push(CardBody {
                card: c.card,
                pos: p.pos,
                yaw: p.yaw,
                roll: p.roll,
                tag: Some(CardTag { id: c.id.clone(), seat: c.seat, settled }),
            });
        }
        if let Some(r) = self.riffle {
            cards.extend(riffle_at(t, r.t0, r.at, r.yaw).into_iter().map(|(pos, yaw, roll)| CardBody {
                card: -1,
                pos,
                yaw,
                roll,
                tag: None,
            }));
        }
        if self.pile_shown(t) {
            cards.extend(self.deck_pile(t));
        }
        let mut chips = Vec::new();
        let live: Vec<Push> = self.pushes.iter().filter(|p| t < p.t0 + PUSH_S).copied().collect();
        // A push is drawn once it begins; a pot share waiting its turn is still in the pot's pile.
        for p in &live {
            if t >= p.t0 || !p.is_share() {
                let lift = if p.is_share() { SCOOP_LIFT } else { 0.0 };
                let at = push_at(p.from, p.to, p.t0, t.max(p.t0), lift);
                chips.extend(chip_discs(p.amount, at, p.yaw, p.to_seat.is_some()));
            }
        }
        if let Some(view) = view {
            let mut pot = 0.0;
            for (i, s) in view.seats.iter().enumerate() {
                let Some(place) = self.places.seats.get(i).copied() else {
                    continue;
                };
                if s.gone {
                    continue;
                }
                let h = view
                    .hand
                    .as_ref()
                    .and_then(|hand| view.hand_seats.iter().position(|&x| x == i).and_then(|k| hand.get(k).copied()));
                // Chips still sliding home are not yet in the stack they slide to.
                let coming: f64 = live
                    .iter()
                    .filter(|p| p.to_seat == Some(i) && t < p.t0 + PUSH_S)
                    .map(|p| p.amount)
                    .fold(0.0, |a, b| a + b);
                let carry = carried.filter(|c| c.0 == i).map_or(0.0, |c| c.1);
                let stack = h.map_or(s.stack, |h| h.stack) - coming - carry;
                let bet = h.map_or(0.0, |h| h.bet);
                if let Some(h) = h {
                    self.set_bet(i, bet);
                    pot += h.total - h.bet;
                }
                chips.extend(chip_discs(stack, place.stack, place.yaw, true));
                if bet > 0.0 {
                    chips.extend(chip_discs(bet, place.bet, place.yaw, false));
                }
            }
            // The pot less the bets still sliding in; at a hand's end, the shares not yet pushed.
            let sliding = live.iter().filter(|p| p.into_pot).fold(0.0, |a, p| a + p.amount);
            let shares: Vec<&Push> = live.iter().filter(|p| p.is_share()).collect();
            let waiting = if shares.is_empty() {
                pot - sliding
            } else {
                shares.iter().filter(|p| t < p.t0).fold(0.0, |a, p| a + p.amount) - sliding
            };
            if waiting > 0.0 {
                chips.extend(chip_discs(waiting, self.places.pot, self.places.board_yaw, false));
            }
        }
        Picture { cards, chips }
    }
}
