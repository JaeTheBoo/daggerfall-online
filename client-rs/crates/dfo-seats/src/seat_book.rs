//! The seats' book's own pure parts (`src/net/townSeatBook.js`, `src/net/seatLive.js`): a moderator's chat words for the
//! registry and the week's battle, and the page's clock of a dungeon room's named seat. The book's reads and asks ride
//! dfo-net's account routes (accountSeats.*); whether a player may strike or void is the service's question.

use crate::seat_law::seat_key_ok;

/// `SEAT_USAGE`.
pub const SEAT_USAGE: &str = "Usage: /seat strike <seat key> - the map id a developer sees on the seat.";
/// `SIEGE_USAGE`.
pub const SIEGE_USAGE: &str =
    "Usage: /siege void <seat key> - the map id of the seat whose battle this week was won by an exploit.";

/// A moderator's chat word: the op and the seat key, or the usage in words.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatCommand {
    /// `{ op, key }`.
    Op { op: &'static str, key: f64 },
    /// `{ error }`.
    Usage(&'static str),
}

/// `/word <op> <key>`: None when the line is not `/word`.
fn parse(text: &str, word: &str, op: &'static str, usage: &'static str) -> Option<SeatCommand> {
    let t = dfo_items::js::trim(text);
    let head = t.get(..word.len()).filter(|h| h.eq_ignore_ascii_case(word))?;
    let rest = &t[head.len()..];
    // `(?:\s+([\s\S]*))?$`: nothing, or a space and the rest
    if !rest.is_empty() && !rest.starts_with(dfo_items::js::is_js_space) {
        return None;
    }
    let parts: Vec<&str> = rest.split(dfo_items::js::is_js_space).filter(|p| !p.is_empty()).collect();
    let key = parts.get(1).copied().unwrap_or("");
    let k: f64 = if key.is_empty() { f64::NAN } else { key.parse().unwrap_or(f64::NAN) };
    let ok = parts.first().is_some_and(|o| o.to_lowercase() == op)
        && !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_digit())
        && seat_key_ok(k)
        && parts.len() == 2;
    Some(if ok { SeatCommand::Op { op, key: k } } else { SeatCommand::Usage(usage) })
}
/// `parseSeatCommand`: `/seat strike <key>`.
pub fn parse_seat_command(text: &str) -> Option<SeatCommand> {
    parse(text, "/seat", "strike", SEAT_USAGE)
}
/// `parseSiegeCommand`: `/siege void <key>`.
pub fn parse_siege_command(text: &str) -> Option<SeatCommand> {
    parse(text, "/siege", "void", SIEGE_USAGE)
}

/// `createSeatClock`: the page's clock of a dungeon room's named seat - heard when its stream lands or its word comes,
/// alive while heard within `stale_ms`. A gap of `stale_ms` between this page's own frames is the page's absence (a
/// hidden tab draws none) and gives the seat its patience again.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatClock {
    stale_ms: f64,
    heard_at: f64,
    frame_at: Option<f64>,
}
impl SeatClock {
    /// A clock of `stale_ms` patience (src/net/wire.js FOES_STALE_MS by default).
    pub fn new(stale_ms: f64) -> Self {
        SeatClock { stale_ms, heard_at: f64::NEG_INFINITY, frame_at: None }
    }
    /// The seat was heard.
    pub fn heard(&mut self, now: f64) {
        self.heard_at = now;
    }
    /// This page drew a frame.
    pub fn frame(&mut self, now: f64) {
        if self.frame_at.is_some_and(|f| now - f >= self.stale_ms) {
            self.heard_at = crate::js::max(self.heard_at, now);
        }
        self.frame_at = Some(now);
    }
    /// Whether the named seat is alive.
    pub fn live(&self, now: f64) -> bool {
        now - self.heard_at < self.stale_ms
    }
}
impl Default for SeatClock {
    fn default() -> Self {
        SeatClock::new(dfo_wire::relay::limits::FOES_STALE_MS as f64)
    }
}
