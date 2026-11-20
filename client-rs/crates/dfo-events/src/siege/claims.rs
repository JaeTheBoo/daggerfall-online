//! The siege, Royal Tourney and duel claims' verdicts, ported from `src/net/siege/siegeClaims.js`, and the session's
//! waits and words from `src/net/siege/siegeSession.js`.
//!
//! The carriers (`createSiegeClaims`, `createRoyalClaims`, `createDuelClaims`: the store, the retries, the calls) and
//! the session (`createSiegeSession`: the socket, the pass, the HUD) are the host's wiring; they are not here.

use serde_json::Value;

/// The device's siege receipts not yet settled with the account service.
pub const SIEGE_CLAIMS_KEY: &str = "seat2a.siegeClaims";
/// The most it keeps.
pub const SIEGE_CLAIMS_MAX: usize = 16;
/// The least time between two offers of what is kept, ms.
pub const SIEGE_CLAIM_RETRY_MS: f64 = 10.0 * 60.0 * 1000.0;
/// The device's bout receipts not yet settled.
pub const ROYAL_CLAIMS_KEY: &str = "crown1.royalClaims";
pub const ROYAL_CLAIMS_MAX: usize = 40;
/// The device's duel receipts not yet settled.
pub const DUEL_CLAIMS_KEY: &str = "int8.duelClaims";
pub const DUEL_CLAIMS_MAX: usize = 24;
/// A `receipt` refusal the service can mend: kept, and offered again.
const MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

fn settles(r: &Value, good: &[&str]) -> bool {
    let truthy = match r.get("ok") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
        _ => false,
    };
    if truthy {
        return true;
    }
    match r.get("error").and_then(Value::as_str) {
        Some(e) if good.contains(&e) => true,
        Some("receipt") => !r.get("why").and_then(Value::as_str).is_some_and(|w| MENDABLE.contains(&w)),
        _ => false,
    }
}
/// Whether an answer settles a siege receipt (let go) or keeps it.
pub fn siege_claim_settles(r: &Value) -> bool {
    settles(r, &["honours-twice", "battle-none", "battle-void"])
}
/// Whether an answer settles a bout's receipt.
pub fn royal_claim_settles(r: &Value) -> bool {
    settles(r, &["royal-none", "royal-over"])
}
/// Whether an answer settles a duel's receipt.
pub fn duel_claim_settles(r: &Value) -> bool {
    settles(r, &["not-yours"])
}

/// How long an unsettled field waits before the pass is asked again, ms: the first wait.
pub const SIEGE_PASS_RETRY_MS: f64 = 5000.0;
/// The longest wait.
pub const PASS_RETRY_MAX_MS: f64 = 60_000.0;
/// The wait before the `n`th ask again (1 the first), doubling from `first` to the longest.
pub fn pass_retry_ms(n: f64, first: Option<f64>) -> f64 {
    use crate::js::JsMath;
    let first = first.unwrap_or(SIEGE_PASS_RETRY_MS);
    let e = 0f64.js_max(n - 1.0);
    // shortcut: a whole count's power of two is exact; a fractional count (never asked) may miss V8's last bit.
    let p = if crate::js::is_integer(e) && e <= 1024.0 { 2f64.powi(e as i32) } else { 2f64.powf(e) };
    PASS_RETRY_MAX_MS.js_min(first * p)
}
/// How long the player may be away from the seat's town before the battle is left, ms.
pub const BATTLE_AWAY_MS: f64 = 5000.0;
/// Whether a chat line is the word that leaves a battle or a Royal Tourney: `/leave`.
pub fn is_battle_leave_command(text: Option<&str>) -> bool {
    text.unwrap_or("").trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').eq_ignore_ascii_case("/leave")
}
/// What the chat says to a `/leave` with nothing entered.
pub const BATTLE_NONE_TEXT: &str = "You are in no battle and no Royal Tourney.";

/// The session's words.
pub mod session_text {
    pub fn not_here(town: &str) -> String {
        format!("Go to {town} to fight for it. The battle is fought in the town itself.")
    }
    pub const OLD: &str = "The server does not fight sieges yet.";
    pub fn entered(side: &str) -> String {
        if side == "watch" {
            "You are watching the battle as a spectator.".into()
        } else {
            let who = if side == "attack" { "attackers" } else { "defenders" };
            format!("You fight for the {who}. Make for your camp's banner.")
        }
    }
    pub const LEFT: &str = "You have left the battle.";
    pub fn refused(why: &str) -> String {
        format!("The battle would not have you: {why}")
    }
    pub fn away(town: &str) -> String {
        format!("You have left {town}, and the battle with it.")
    }
    pub const CLOSED: &str = "The connection to the battle closed. You have left it.";
    pub fn breach(town: &str) -> String {
        format!("The Gatehouse of {town} is breached.")
    }
    pub const RAM_DOWN: &str = "A Ram is destroyed at the gate.";
    pub const CAPTAIN_DOWN: &str = "The Rebel Captain falls at the palace door!";
    pub fn struck_by(kind: &str) -> &'static str {
        match kind {
            "guard" => "A town guard cuts you down.",
            "captain" => "The Rebel Captain cuts you down.",
            _ => "A rebel cuts you down.",
        }
    }
}
