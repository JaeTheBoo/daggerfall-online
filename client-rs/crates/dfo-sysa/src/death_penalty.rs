//! `src/systems/deathPenalty.js`: a death that respawns costs a tenth of the gold carried, rounded down. Where a home
//! holds the purse the home's toll is the cost and the page takes none; the page holds the toll for the death screen
//! and the respawn, and says a toll that comes after its respawn as it comes.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's `!(a > b)` reads NaN as false; kept as written

use serde_json::Value;

use crate::js::{is_safe_integer, jsmath, locale_en};

/// `src/net/realm/deathToll.js` DEATH_GOLD_DIVISOR.
pub const DEATH_GOLD_DIVISOR: f64 = 10.0;
pub const DEATH_GOLD_FRACTION: f64 = 1.0 / DEATH_GOLD_DIVISOR;
/// How long after a respawn the home's toll, if it comes, is said as it comes.
pub const DEATH_TOLL_LATE_MS: f64 = 30_000.0;

/// `deathGoldLoss(gold)`: what a purse loses, rounded down; anything not a usable count loses nothing.
pub fn death_gold_loss(gold: f64) -> f64 {
    let g = if gold.is_finite() { jsmath::max(0.0, gold.floor()) } else { 0.0 };
    (g / DEATH_GOLD_DIVISOR).floor()
}

fn count(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x) && *x > 0.0).unwrap_or(0.0)
}

/// `tollTold(ch)`: the gold a told change says a death took (`dl`), or 0.
pub fn toll_told(ch: &Value) -> f64 {
    let dl = count(ch.get("dl"));
    if dl > 0.0 && ch.get("c").and_then(Value::as_f64) == Some(-dl) {
        dl
    } else {
        0.0
    }
}

/// `refundTold(ch)`: the gold a told change says a Resurrect gave back (`dr`), or 0.
pub fn refund_told(ch: &Value) -> f64 {
    let dr = count(ch.get("dr"));
    if dr > 0.0 && ch.get("c").and_then(Value::as_f64) == Some(dr) {
        dr
    } else {
        0.0
    }
}

/// The page's death state: what the screen said, the home that holds the purse, and the home's toll not yet said.
#[derive(Clone, Debug, PartialEq)]
pub struct DeathPenalty {
    stated: Option<f64>,
    home: Option<u64>,
    toll: Option<f64>,
    late_until: f64,
}

impl Default for DeathPenalty {
    fn default() -> Self {
        DeathPenalty { stated: None, home: None, toll: None, late_until: f64::NEG_INFINITY }
    }
}

impl DeathPenalty {
    /// `stateDeathLoss(lost)`: the screen's word, or a withdrawal (a Resurrect) for anything not a safe count.
    pub fn state_loss(&mut self, lost: Option<f64>) {
        self.stated = lost.filter(|x| is_safe_integer(*x) && *x >= 0.0);
        if self.stated.is_some() {
            self.late_until = f64::NEG_INFINITY;
        } else {
            self.toll = None;
        }
    }

    /// `statedDeathLoss()`: nothing where a home holds the purse.
    pub fn stated(&self) -> Option<f64> {
        if self.home.is_some() {
            None
        } else {
            self.stated
        }
    }

    /// `setDeathHome(session)`.
    pub fn set_home(&mut self, session: Option<u64>) {
        self.home = session;
        self.toll = None;
        self.late_until = f64::NEG_INFINITY;
    }

    /// `deathHomeLeft(session)`.
    pub fn home_left(&mut self, session: u64) {
        if self.home == Some(session) {
            self.set_home(None);
        }
    }

    /// `deathHomeHeld()`.
    pub fn home_held(&self) -> bool {
        self.home.is_some()
    }

    /// `deathChangeTold(ch, say)` at `now` (ms): the lines to say, in order.
    pub fn change_told(&mut self, ch: &Value, now: f64) -> Vec<String> {
        let mut say = Vec::new();
        let took = toll_told(ch);
        if took > 0.0 && now < self.late_until {
            self.late_until = f64::NEG_INFINITY;
            say.push(death_penalty_text(took));
        } else if took > 0.0 {
            self.toll = Some(self.toll.unwrap_or(0.0) + took);
        }
        let back = refund_told(ch);
        if back > 0.0 {
            self.toll = None;
            say.push(resurrect_spared(back));
        }
        say
    }

    /// `deathLossShown(figure)`: the page's figure, or under a home what the home told it took.
    pub fn loss_shown(&self, figure: f64) -> f64 {
        if self.home.is_some() {
            self.toll.unwrap_or(0.0)
        } else {
            figure
        }
    }

    /// `applyDeathPenalty(player)` at `now`: `purse` the player's gold, `casual` its Casual life. Answers the gold lost
    /// and the purse after.
    pub fn apply(&mut self, purse: f64, casual: bool, now: f64) -> (f64, f64) {
        if self.home.is_some() {
            let lost = self.toll.unwrap_or(0.0);
            self.late_until = if self.toll.is_none() { now + DEATH_TOLL_LATE_MS } else { f64::NEG_INFINITY };
            self.toll = None;
            self.stated = None;
            return (lost, purse);
        }
        if casual {
            self.stated = None;
            return (0.0, purse);
        }
        let lost = jsmath::max(0.0, jsmath::min(purse, self.stated.unwrap_or_else(|| death_gold_loss(purse))));
        self.stated = None;
        (lost, if lost > 0.0 { purse - lost } else { purse })
    }
}

/// `deathPenaltyText(lost)`: the respawn's line; empty when nothing was lost.
pub fn death_penalty_text(lost: f64) -> String {
    if lost > 0.0 {
        format!("Death claimed {} gold from your purse.", crate::js::num_str(lost))
    } else {
        String::new()
    }
}

/// `src/systems/resurrect.js` RESURRECT_TEXT.spared.
pub fn resurrect_spared(n: f64) -> String {
    format!("Death takes none of your gold: the {} it claimed stay in your purse.", locale_en(n))
}

/// `deathPenaltyLine(lost, roll)`: one of the death screen's four lines; empty when nothing was lost.
pub fn death_penalty_line(lost: f64, roll: f64) -> String {
    if !(lost > 0.0) {
        return String::new();
    }
    let n = locale_en(lost);
    let i = jsmath::min(3.0, (roll * 4.0).floor());
    match i as i64 {
        0 => format!("Dropped in the dirt, your {n} gold feeds the shadows."),
        1 => format!(
            "{n} {} into the void, leaving only your corpse behind.",
            if lost == 1.0 { "coin scatters" } else { "coins scatter" }
        ),
        2 => format!("The reaper collects his toll in gold, not blood: {n} gold."),
        _ => format!("Your fortune of {n} gold vanished into the abyss where you fell."),
    }
}
