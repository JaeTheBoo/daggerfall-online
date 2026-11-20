//! A Royal Tourney as this client fights it (`src/net/royalSession.js`), its rule parts: the session's words, the
//! wait before a pass is asked again while the ring settles, and what an entered contender sends and keeps to. The
//! room referees every bout; these say what the page sends and shows.
//!
//! Left out, the session's glue: asking the pass and minting it again on each hello, joining and leaving the room, the
//! mint slot, the HUD and the bout's receipt kept for the service. The room's words fold through dfo-netrest
//! (`laws::royal::fold_royal`).

use serde_json::{json, Value};

use dfo_events::siege::claims::{pass_retry_ms, BATTLE_AWAY_MS};
use dfo_events::siege::referee::ROYAL_RING;
use dfo_netrest::laws::royal::{royal_ask_stands, Bout, RoyalState};

/// `ROYAL_PASS_RETRY_MS`: the first wait before an unsettled ring's pass is asked again.
pub const ROYAL_PASS_RETRY_MS: f64 = 5000.0;

/// `ROYAL_SESSION_TEXT`: the session's words.
pub mod text {
    /// `notHere(town)`.
    pub fn not_here(town: &str) -> String {
        format!("Go to {town} to enter the Royal Tourney. Its ring stands before the castle.")
    }
    /// `old`.
    pub const OLD: &str = "The server does not keep Royal Tourneys yet.";
    /// `entered(side)`.
    pub fn entered(side: &str) -> &'static str {
        if side == "watch" {
            "You are watching the Royal Tourney as a spectator."
        } else {
            "You have entered the Royal Tourney. Challenge a contender from their card."
        }
    }
    /// `left`.
    pub const LEFT: &str = "You have left the Royal Tourney.";
    /// `refused(why)`.
    pub fn refused(why: &str) -> String {
        format!("The Royal Tourney would not have you: {why}")
    }
    /// `asked(who)`.
    pub fn asked(who: &str) -> String {
        format!("{who} challenges you to a bout. Challenge them back from their card to accept.")
    }
    /// `sent(who)`.
    pub fn sent(who: &str) -> String {
        format!("You challenge {who} to a bout.")
    }
    /// `away(city)`.
    pub fn away(city: &str) -> String {
        format!("You have left {city}, and the Royal Tourney with it.")
    }
    /// `closed`.
    pub const CLOSED: &str = "The connection to the Royal Tourney closed. You have left it.";
}

/// When an unsettled ring's pass is asked again: the `tries`th wait (1 the first) after `now`, doubling.
pub fn pass_retry_at(now: f64, tries: f64) -> f64 {
    now + pass_retry_ms(tries, Some(ROYAL_PASS_RETRY_MS))
}

/// Whether a player away from the crown's city since `away_at` has been away long enough to leave the tourney.
pub fn away_leaves(away_at: f64, now: f64) -> bool {
    now - away_at >= BATTLE_AWAY_MS
}

/// `fighting(now)`: the bout `me` fights, its countdown run, or None.
pub fn fighting<'a>(s: &'a RoyalState, me: &str, now: f64) -> Option<&'a Bout> {
    s.bout.as_ref().filter(|b| now >= b.s && now < b.e && (b.a == me || b.b == me))
}

/// `foes()`: the peers `me` may strike, its bout's opponent once the countdown has run. A spectator strikes none.
pub fn foes(s: &RoyalState, me: &str, side: &str, now: f64) -> Vec<String> {
    if side == "watch" {
        return Vec::new();
    }
    fighting(s, me, now).map(|b| vec![if b.a == me { b.b.clone() } else { b.a.clone() }]).unwrap_or_default()
}

/// `challenge(peer)`: the profile card's Challenge while entered, the frame it sends: an accept (`yes`) where the
/// peer's challenge at `me` stands, else a challenge (`ask`). None while not joined, as a spectator, or at no one.
pub fn challenge(s: &RoyalState, me: &str, side: &str, joined: bool, peer: Option<&str>, now: f64) -> Option<Value> {
    let peer = peer.filter(|p| !p.is_empty() && *p != me)?;
    if !joined || side == "watch" {
        return None;
    }
    let k = if royal_ask_stands(s, peer, now) { "yes" } else { "ask" };
    Some(json!({ "k": k, "to": peer }))
}

/// `blow(to, { w, m, d, r })`: the blow's frame to the referee, when `to` is a foe `me` may strike.
pub fn blow(s: &RoyalState, me: &str, side: &str, now: f64, to: &str, wmdr: [&Value; 4]) -> Option<Value> {
    foes(s, me, side, now)
        .iter()
        .any(|f| f == to)
        .then(|| json!({ "k": "blow", "to": to, "w": wmdr[0], "m": wmdr[1], "d": wmdr[2], "r": wmdr[3] }))
}

/// `ring()`'s radius while `me`'s bout stands (the countdown included), else None. Its centre is the pass's point.
pub fn ring_radius(s: &RoyalState, me: &str) -> Option<f64> {
    s.bout.as_ref().filter(|b| b.a == me || b.b == me).map(|_| ROYAL_RING.0)
}
