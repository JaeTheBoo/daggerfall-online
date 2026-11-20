//! The court's ledgers (`src/scenes/gate/gateCourt.js` `createGateCourt`), as a plain struct with the JS's state: what
//! my mates healed in me and its word out, my blows' one sequence a frame, the gate on my blows on him, my soul trap
//! on him and its roll at his fall, and the spoils' burst and the Tithe-Imp's tithe taken once.
//! The court's body, sounds, bursts and cards are the drawing thread's; where he stands (`bossPlace`) the host answers.
//!
//! CLIENT-DECIDES:
//! - src/scenes/gate/gateCourt.js:777 `spoilsNow('gate', ...)`: with no home holding the spoils, the client rolls its own spoils
//!   (`gateSpoilsList` off the receipt's seed `c`, at `spoilsLevel`) and spews them. The server needs the receipt and
//!   the roll: it should roll `gateSpoilsList(c, level, claims)` itself and hand the pieces.
//! - src/scenes/gate/gateCourt.js:797 `spoilsNow('tithe', ...)`: the Tithe-Imp's tithe is rolled here (`titheList`) and taken into the
//!   pack. The server needs the tithe's seed and the taker's level.
//! - src/scenes/gate/gateCourt.js:538 `judgeTrap`: my soul trap's roll at his fall (`soulTrap` - the host's attemptSoulTrap) is this
//!   machine's, with the chance frozen at the cast. The server needs the trap's chance, its end and his fall's moment.

use dfo_wire::relay::limits::{GATE_HEAL_ROWS_MAX, GATE_HEAL_WIRE_MAX};

use crate::js::round;

/// `HEAL_SEND_MS`: what my mates healed goes out at most this often.
pub const HEAL_SEND_MS: f64 = 1000.0;
/// `SPEW_AT_MS`: the spoils leave him this long into his fall.
pub const SPEW_AT_MS: f64 = 1700.0;
/// `RECEIPT_WAIT_MS`: a receipt not come this long after his fall never will.
pub const RECEIPT_WAIT_MS: f64 = 4000.0;
/// `COURT_ROUND_MS`: one game round on the relay's clock (a soul trap's rounds).
pub fn court_round_ms() -> f64 {
    round(1.0 / dfo_wire::relay::limits::ONLINE_MINUTES_PER_MS)
}
/// `COURT_STRIKE_TEXT.noSpoils`.
pub const NO_SPOILS: &str = "No spoils. Your part in the fight was too small.";
/// `COURT_STRIKE_TEXT.spilled` / `spilledRite`.
pub const SPILLED: &str = "Your spoils spill across the floor.";
pub const SPILLED_RITE: &str = "Your ember from the broken rite falls to the floor.";

/// My soul trap on him: its chance (frozen at the cast), its end on the relay's clock, and its fight's day.
#[derive(Clone, Debug, PartialEq)]
pub struct TrapMark {
    pub chance: f64,
    pub until: f64,
    pub day: f64,
}

/// What the spoils' burst comes to this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Burst {
    /// Not yet, or done.
    Wait,
    /// No receipt came: said once.
    NoSpoils,
    /// Roll them off the receipt (the caller rolls, or waits on the home, then calls `spew_done`).
    Roll,
}

/// The court's ledgers.
#[derive(Clone, Debug, PartialEq)]
pub struct CourtLedger {
    heal_owed: Vec<(String, f64)>,
    heal_sent_at: f64,
    blow_seq: f64,
    blow_met: Vec<String>,
    pub trap: Option<TrapMark>,
    trap_judged: Option<f64>,
    pub spewed: bool,
    spoils_said: bool,
    tithe_taken: Option<f64>,
}

impl Default for CourtLedger {
    fn default() -> Self {
        CourtLedger {
            heal_owed: Vec::new(),
            heal_sent_at: f64::NEG_INFINITY,
            blow_seq: 0.0,
            blow_met: Vec::new(),
            trap: None,
            trap_judged: None,
            spewed: false,
            spoils_said: false,
            tithe_taken: None,
        }
    }
}

impl CourtLedger {
    /// `reset(d)`'s share: a new fight (`d` its day, None none). A trap of this day's fight outlives it.
    pub fn reset(&mut self, d: Option<f64>) {
        self.spewed = false;
        self.spoils_said = false;
        self.tithe_taken = None;
        self.heal_owed.clear();
        if d.is_some() && self.trap.as_ref().map(|t| t.day) != d {
            self.trap = None;
        }
    }
    /// A frame ends my blow (`blowMet.clear()`).
    pub fn frame_start(&mut self) {
        self.blow_met.clear();
    }
    /// `blowQ(who)`: my blow's sequence - one a frame, whatever it met; a body met twice is a new blow.
    pub fn blow_q(&mut self, who: &str) -> f64 {
        if self.blow_met.is_empty() || self.blow_met.iter().any(|w| w == who) {
            self.blow_seq += 1.0;
            self.blow_met.clear();
        }
        self.blow_met.push(who.to_string());
        self.blow_seq
    }
    /// `healedBy(id, n)`: `live` a fight that lives. False for a watcher, a fight over, or no caster.
    pub fn healed_by(&mut self, live: bool, id: &str, n: f64, watching: bool) -> bool {
        if !live || !(n > 0.0) || id.is_empty() || watching {
            return false;
        }
        match self.heal_owed.iter_mut().find(|(by, _)| by == id) {
            Some(row) => row.1 += n,
            None => self.heal_owed.push((id.to_string(), n)),
        }
        true
    }
    /// Whether the frame sends what is owed (`healOwed.size && t - healSentAt >= HEAL_SEND_MS`).
    pub fn heal_due(&self, t: f64) -> bool {
        !self.heal_owed.is_empty() && t - self.heal_sent_at >= HEAL_SEND_MS
    }
    /// Whether anything is owed (sent on leaving).
    pub fn heal_owed(&self) -> bool {
        !self.heal_owed.is_empty()
    }
    /// `sendOwed(t)`: whole points, each caster once (the fractions kept); taken off only when `send` took them.
    pub fn send_owed(&mut self, t: f64, watching: bool, send: impl FnOnce(&[(String, f64)]) -> bool) {
        self.heal_sent_at = t;
        let mut h: Vec<(String, f64)> = Vec::new();
        for (by, n) in &self.heal_owed {
            if *n >= 1.0 && h.len() < GATE_HEAL_ROWS_MAX as usize {
                h.push((by.clone(), n.floor().min(GATE_HEAL_WIRE_MAX as f64)));
            }
        }
        if h.is_empty() || watching || !send(&h) {
            return;
        }
        for (by, n) in h {
            if let Some(i) = self.heal_owed.iter().position(|(b, _)| *b == by) {
                let left = self.heal_owed[i].1 - n;
                if left > 0.0 {
                    self.heal_owed[i].1 = left;
                } else {
                    self.heal_owed.remove(i);
                }
            }
        }
    }
    /// `trapped({ chance, rounds })`: my soul trap laid on him - renewed (its own chance kept), never stacked.
    pub fn trapped(&mut self, live: bool, day: f64, t: f64, chance: f64, rounds: f64) -> bool {
        if !live || !chance.is_finite() || !(rounds > 0.0) {
            return false;
        }
        let until = t + rounds * court_round_ms();
        match self.trap.as_mut() {
            Some(m) if t < m.until => m.until = m.until.max(until),
            _ => self.trap = Some(TrapMark { chance, until, day }),
        }
        true
    }
    /// `trapNow()`: my trap's chance while it runs.
    pub fn trap_now(&self, t: f64) -> Option<f64> {
        self.trap.as_ref().filter(|m| t < m.until).map(|m| m.chance)
    }
    /// `judgeTrap`: at his fall (`fell_at`, the relay's moment), once a day - the chance to roll when my trap still ran.
    pub fn judge_trap(&mut self, day: f64, fell_at: Option<f64>) -> Option<f64> {
        let at = fell_at?;
        if self.trap_judged == Some(day) {
            return None;
        }
        self.trap_judged = Some(day);
        self.trap.as_ref().filter(|m| at < m.until).map(|m| m.chance)
    }
    /// `burst(s, t)`'s gate: `spoils` a pool to throw them into, `fell_at` his fall, `has_claims` a readable receipt.
    pub fn burst(&mut self, spoils: bool, fell_at: Option<f64>, t: f64, has_claims: bool) -> Burst {
        let Some(at) = fell_at.filter(|_| spoils && !self.spewed) else { return Burst::Wait };
        if t < at + SPEW_AT_MS {
            return Burst::Wait;
        }
        if !has_claims {
            if !self.spoils_said && t >= at + RECEIPT_WAIT_MS {
                self.spoils_said = true;
                return Burst::NoSpoils;
            }
            return Burst::Wait;
        }
        Burst::Roll
    }
    /// The roll came (or was refused): the burst is spent.
    pub fn spew_done(&mut self) {
        self.spewed = true;
    }
    /// `titheFrame`'s gate: a tithe with seed `c` not yet taken, and I am no watcher. Call `tithe_taken` once rolled.
    pub fn tithe_due(&self, c: Option<f64>, watching: bool) -> bool {
        c.is_some_and(|c| Some(c) != self.tithe_taken) && !watching
    }
    pub fn tithe_take(&mut self, c: f64) {
        self.tithe_taken = Some(c);
    }
}

/// The spoils' line once spewed: the rite's ember (`x` "rite") or the spoils.
pub fn spilled_line(rite: bool) -> &'static str {
    if rite {
        SPILLED_RITE
    } else {
        SPILLED
    }
}

/// `hit`'s gate on him: `live` a fight that lives (no fall, no Wrath), `r` a blow kind, his ward (`shield`) and a
/// kneeling Blade's (`sundered`, `stun`), and my feet in his court. The points out (`max(0, round(d))`), or None.
#[allow(clippy::too_many_arguments)]
pub fn court_hit(
    live: bool,
    r: f64,
    t: f64,
    shield: f64,
    sundered: bool,
    stun: f64,
    from_court: bool,
    d: f64,
) -> Option<f64> {
    if !live || !(0.0..=2.0).contains(&r) || r.fract() != 0.0 {
        return None;
    }
    if t < shield || (sundered && t < stun) || !from_court {
        return None;
    }
    Some(0f64.max(round(d)))
}
