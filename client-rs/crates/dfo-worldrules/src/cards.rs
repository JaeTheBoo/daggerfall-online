//! The tables' small rules: src/world/card/cardHand.js `dragBet` (the bet a drag onto the cloth sends), src/world/card/cardTables.js
//! `leavesSeat` (a frame's movement stands a seated player up), src/world/card/cardRegulars.js `regularBark` (what a table's regular
//! says), and src/world/gambitMotion.js's fallen piles (where King's Gambit's taken pieces lie).
//!
//! The rest of those files is the tables' drawing (dfo-scene cards); src/world/gambitMotion.js `monsterClip` picks a sound
//! (the audio crate's), and `createGambitMotion` is the pieces' animation.

use dfo_motor::jsmath::{floor, hypot2, max, min};

/// How far the stick must be thrown to stand a seated player up.
pub const SEAT_STICK_LEAVE: f64 = 0.3;
/// King's Gambit's board, cells (src/net/kingsGambit.js).
pub const KG_COLS: f64 = 15.0;
pub const KG_ROWS: f64 = 13.0;

/// The raise the law allows: its least and most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiseRange {
    pub min: f64,
    pub max: f64,
}

/// The law's legal acts for the player: the raise (if any) and the call's amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Legal {
    pub raise: Option<RaiseRange>,
    pub call: f64,
}

/// A bet the drag sends: the act, its value and the chips that move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragBet {
    pub id: &'static str,
    pub value: f64,
    pub amount: f64,
}

/// The bet a drag of chips onto the cloth makes: a raise to the slider's value held in the law's range (the least
/// raise with no slider and nothing to call), else a call; `None` when neither stands. `my_bet` is what the player
/// has in front of them already.
pub fn drag_bet(legal: Option<&Legal>, slider: Option<f64>, my_bet: f64) -> Option<DragBet> {
    let l = legal?;
    let has_call = l.call > 0.0;
    if let Some(r) = l.raise {
        if slider.is_some() || !has_call {
            let v = slider.filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(r.min);
            let to = min(r.max, max(r.min, floor(v)));
            return Some(DragBet { id: "raise", value: to, amount: to - my_bet });
        }
    }
    has_call.then_some(DragBet { id: "call", value: l.call, amount: l.call })
}

/// A frame's movement: the move keys and the stick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeatMove {
    pub forwards: bool,
    pub backwards: bool,
    pub left: bool,
    pub right: bool,
    pub analog: Option<(f64, f64)>,
}

/// Does this frame stand a seated player up: a move key, a jump (or any press the host hands in), or the stick thrown.
pub fn leaves_seat(mv: Option<&SeatMove>, jump: bool) -> bool {
    let Some(m) = mv else { return jump };
    let n = |v: f64| if v.is_nan() { 0.0 } else { v };
    m.forwards
        || m.backwards
        || m.left
        || m.right
        || jump
        || m.analog.is_some_and(|(x, y)| hypot2(n(x), n(y)) > SEAT_STICK_LEAVE)
}

/// A table event a regular may speak to.
#[derive(Clone, Debug, PartialEq)]
pub enum TableEvent {
    /// An act: its type ('raise', 'call', 'check', 'fold'), whether it was all in, whether it opened the betting,
    /// and the amount raised to, as the event writes it.
    Act {
        kind: String,
        all_in: bool,
        bet: bool,
        to: String,
    },
    Won,
    Leave,
    Other,
}

/// What a regular says to an event; `roll` in [0, 1) picks among the ways to say it.
pub fn regular_bark(e: &TableEvent, roll: f64) -> Option<String> {
    let one = |list: &[&str]| {
        let i = min(list.len() as f64 - 1.0, floor(roll * list.len() as f64));
        list[if i >= 0.0 { i as usize } else { 0 }].to_string()
    };
    match e {
        TableEvent::Act { kind, all_in, bet, to } => {
            if *all_in {
                return Some(one(&["All of it.", "Everything I have.", "I'm all in."]));
            }
            match kind.as_str() {
                "raise" if *bet => Some(one(&[&format!("{to}."), &format!("Bet {to}.")])),
                "raise" => Some(one(&[&format!("Raise. {to}."), &format!("Make it {to}.")])),
                "call" => Some(one(&["I'll see that.", "Call.", "I'm in."])),
                "check" => Some(one(&["Check.", "I'll knock."])),
                "fold" => Some(one(&["Not this one.", "I'm out.", "Fold."])),
                _ => None,
            }
        }
        TableEvent::Won => Some(one(&["Mine, I think.", "Ha! Pay up.", "Lady luck."])),
        TableEvent::Leave => Some(one(&["That's me cleaned out.", "Gods. I'm done for the night."])),
        TableEvent::Other => None,
    }
}

/// The fallen pile of `side`, `[col, row]` in the board's cells: off the board on its owner's right hand, past the
/// board's side from a long side (`end` false) or past its end from an end.
pub fn gambit_pile(end: bool, side: u32) -> [f64; 2] {
    match (end, side == 0) {
        (true, true) => [KG_COLS - 2.0, KG_ROWS + 1.4],
        (true, false) => [1.0, -2.4],
        (false, true) => [KG_COLS + 1.2, KG_ROWS - 2.0],
        (false, false) => [-2.2, 1.0],
    }
}

/// The step from one card of `side`'s pile to the next, cells: along the board's edge, away from its corner.
pub fn gambit_pile_step(end: bool, side: u32) -> [f64; 2] {
    match (end, side == 0) {
        (true, true) => [-0.22, 0.0],
        (true, false) => [0.22, 0.0],
        (false, true) => [0.0, -0.22],
        (false, false) => [0.0, 0.22],
    }
}
