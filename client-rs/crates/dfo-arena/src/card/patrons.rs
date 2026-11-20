//! The tavern's patrons at the card table (`src/systems/card/cardPatrons.js`): the Chen formula before the flop, Monte
//! Carlo equity after it, and three tempers that turn the weighing into an action the law allows.

use serde::{Deserialize, Serialize};

use super::js::round;
use super::law::{best_hand, compare_best, draw_below, fresh_deck, rank_of, suit_of, Action, HandView, Legal};

/// `src/systems/card/cardPatrons.js` `EQUITY_SAMPLES`.
pub const EQUITY_SAMPLES: usize = 200;

/// One temper: `play` the preflop score a hand needs, `raise` the strength that bets, `bluff` the chance of betting
/// air, `edge` the margin over the pot's odds a call wants.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Temper {
    pub play: f64,
    pub raise: f64,
    pub bluff: f64,
    pub edge: f64,
}

/// `src/systems/card/cardPatrons.js` `PATRON_TEMPERS`, in its key order (`TEMPER_NAMES`).
pub const PATRON_TEMPERS: [(&str, Temper); 3] = [
    ("tight", Temper { play: 0.5, raise: 0.72, bluff: 0.03, edge: 0.05 }),
    ("loose", Temper { play: 0.3, raise: 0.66, bluff: 0.08, edge: -0.03 }),
    ("bluffer", Temper { play: 0.35, raise: 0.62, bluff: 0.25, edge: 0.0 }),
];

/// `PATRON_TEMPERS[name]`. Departure: only the three tempers' own names; JS would also find `toString` and the like.
pub fn temper_of(name: &str) -> Option<Temper> {
    PATRON_TEMPERS.iter().find(|t| t.0 == name).map(|t| t.1)
}

/// `src/systems/card/cardPatrons.js` `PRICE_PER_DOUBLING`.
pub const PRICE_PER_DOUBLING: f64 = 0.05;
/// `src/systems/card/cardPatrons.js` `PRICE_FREE_BB`.
pub const PRICE_FREE_BB: f64 = 3.0;
/// `src/systems/card/cardPatrons.js` `DEFEND`.
pub const DEFEND: f64 = 0.6;
/// `src/systems/card/cardPatrons.js` `DEFEND_ODDS`.
pub const DEFEND_ODDS: f64 = 0.33;
/// `src/systems/card/cardPatrons.js` `BETTOR_BEND`.
pub const BETTOR_BEND: f64 = 0.5;
/// `src/systems/card/cardPatrons.js` `BETTOR_BET_MAX`.
pub const BETTOR_BET_MAX: f64 = 3.0;

/// `src/systems/card/cardPatrons.js` `unit`: a uniform number in [0, 1) off one 32-bit draw.
pub fn unit(rand32: &mut impl FnMut() -> u32) -> f64 {
    f64::from(rand32()) / 4_294_967_296.0
}

/// `src/systems/card/cardPatrons.js` `chenScore`: the Chen formula's score for two hole cards.
pub fn chen_score(hole: [u8; 2]) -> f64 {
    let [a, b] = hole;
    let hi = rank_of(a).max(rank_of(b));
    let lo = rank_of(a).min(rank_of(b));
    let value = |r: u8| match r {
        12 => 10.0,
        11 => 8.0,
        10 => 7.0,
        9 => 6.0,
        _ => f64::from(r + 2) / 2.0,
    };
    let mut s = value(hi);
    if hi == lo {
        return (s * 2.0).max(5.0).ceil();
    }
    if suit_of(a) == suit_of(b) {
        s += 2.0;
    }
    let gap = hi - lo - 1;
    s -= match gap {
        0 => 0.0,
        1 => 1.0,
        2 => 2.0,
        3 => 4.0,
        _ => 5.0,
    };
    if gap <= 1 && hi < 10 {
        s += 1.0;
    }
    s.ceil()
}

/// `src/systems/card/cardPatrons.js` `equity`: the share of the pot `hole` wins over `board` against `opponents`
/// unseen hands, over `samples` deals of the cards nobody has shown (`dead` known out of play).
pub fn equity(
    hole: &[u8],
    board: &[u8],
    opponents: usize,
    rand32: &mut impl FnMut() -> u32,
    samples: usize,
    dead: &[u8],
) -> f64 {
    if opponents < 1 {
        return 1.0;
    }
    let known = |c: &u8| hole.contains(c) || board.contains(c) || dead.contains(c);
    let mut pool: Vec<u8> = fresh_deck().into_iter().filter(|c| !known(c)).collect();
    let need = (opponents * 2 + 5usize.saturating_sub(board.len())).min(pool.len());
    let mut won = 0.0;
    for _ in 0..samples {
        // a partial Fisher-Yates: the first `need` cards of the pool, each drawn without bias
        for i in 0..need {
            let j = i + draw_below((pool.len() - i) as u32, rand32) as usize;
            pool.swap(i, j);
        }
        let mut full = board.to_vec();
        full.extend_from_slice(&pool[(opponents * 2).min(need)..need]);
        let mut mine_cards = hole.to_vec();
        mine_cards.extend_from_slice(&full);
        let Some(mine) = best_hand(&mine_cards) else { continue };
        let mut best = true;
        let mut ties = 1.0;
        for o in 0..opponents {
            let mut theirs = vec![pool[o * 2], pool[o * 2 + 1]];
            theirs.extend_from_slice(&full);
            let Some(h) = best_hand(&theirs) else { continue };
            let c = compare_best(&h, &mine);
            if c > 0 {
                best = false;
                break;
            }
            if c == 0 {
                ties += 1.0;
            }
        }
        if best {
            won += 1.0 / ties;
        }
    }
    won / samples as f64
}

/// `src/systems/card/cardPatrons.js` `patronDecision`: what a patron does with the action on him - always an action
/// `legal` allows. `view` is the hand as his seat sees it.
/// Departure risk: `**` and `Math.log2` go through Rust's libm, which may differ from V8's in the last bit; a decision
/// flips only on an exact tie with a temper's line.
pub fn patron_decision(
    view: &HandView,
    seat: usize,
    legal: &Legal,
    temper: &Temper,
    rand32: &mut impl FnMut() -> u32,
    samples: usize,
) -> Action {
    let bluffing = unit(rand32) < temper.bluff; // the decision's FIRST draw - the weighing's come after it
    let Some(me) = view.seats.get(seat) else { return Action::of("fold") };
    let opponents = view.seats.iter().enumerate().filter(|(i, s)| *i != seat && !s.folded).count();
    let pot = view.seats.iter().map(|s| s.total).sum::<i64>() as f64;
    let preflop = view.board.is_empty();
    let hole = me.hole.clone().unwrap_or_default();
    let strength = if preflop {
        match hole.as_slice() {
            [a, b] => chen_score([*a, *b]) / 20.0,
            _ => 0.0,
        }
    } else {
        equity(&hole, &view.board, opponents, rand32, samples, &[])
    };
    let call = legal.call as f64;
    let odds = if call > 0.0 { call / (pot + call) } else { 0.0 };
    let pot0 = (pot - call).max(1.0);
    let facing = if !preflop && call > 0.0 {
        strength.powf(1.0 + BETTOR_BEND * BETTOR_BET_MAX.min(call / pot0))
    } else {
        strength
    };
    let strong = facing >= temper.raise;
    if let Some(r) = legal.raise {
        if strong || bluffing {
            let want = view.current_bet as f64 + round(pot * (0.5 + 1f64.min(0f64.max(strength - temper.raise) * 2.0)));
            return Action::raise((r.max as f64).min((r.min as f64).max(want)));
        }
    }
    if legal.check {
        return Action::of("check");
    }
    let bb = (if view.bb != 0 { view.bb } else { 1 }).max(1) as f64;
    let plays = if preflop {
        strength
            >= temper.play + PRICE_PER_DOUBLING * (1f64.max(call / (PRICE_FREE_BB * bb))).log2()
                - DEFEND * 0f64.max(DEFEND_ODDS - odds)
    } else {
        facing >= odds + temper.edge
    };
    if plays || call <= 0.0 {
        return Action::of("call");
    }
    Action::of("fold")
}
