//! The Resonant Maul's claim (src/scenes/seasonHost.js `claimMaul`, `colossusFell`, the proof's hearer and
//! `tendMaul`): what the page asks the account service, when, with which proof, and what it makes of each answer.
//! The post itself, its wait and the mint on a yes stay the host's: [`MaulClaim`] hands out each ask and reads each
//! answer, so an async host drives it one step at a time. `colossusFell` claims with a fresh id and no proof, and only
//! for a character whose blow landed on the fallen Colossus.
//!
//! The service decides (server-account/src/seasonClaim.js, once a UTC day an account). CLIENT-DECIDES: on its yes the
//! page mints the piece itself (seasonHost.js:473 `mintResonantMaul`, its uid the claim's id).

use std::collections::HashSet;

use dfo_trades::pass::host::{HeldMaul, SEASON_MAUL_ASKS, SEASON_MAUL_ASK_MS, SEASON_MAUL_REASK_MS};
use serde_json::{json, Value};

/// accountClient.js `accountSeasonMaul`: where the claim is posted.
pub const SEASON_MAUL_PATH: &str = "/v1/season/maul";

/// The claim's body: `{ rid, proof? }` - the proof only where one came (a non-empty string).
pub fn maul_claim_body(rid: &str, proof: Option<&str>) -> Value {
    match proof.filter(|p| !p.is_empty()) {
        Some(p) => json!({ "rid": rid, "proof": p }),
        None => json!({ "rid": rid }),
    }
}

/// One answer, read as `claimMaul` reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum MaulAnswer {
    /// `a.ok`: the service said yes (`a.data.day`, null where none).
    Yes { day: Value },
    /// A refusal: today's taken, the stage closed, no session. Nothing more is asked.
    Refused,
    /// No answer reached the service (`offline`, `server`, a status of 500 or more): asked again.
    Unreached,
}

/// Reads one answer (`None`: no answer object at all).
pub fn maul_answer(a: Option<&Value>) -> MaulAnswer {
    let a = a.unwrap_or(&Value::Null);
    if dfo_items::js::truthy(a.get("ok")) {
        let day = a.get("data").and_then(|d| d.get("day")).filter(|d| !d.is_null()).cloned();
        return MaulAnswer::Yes { day: day.unwrap_or(Value::Null) };
    }
    let e = a.get("error").and_then(Value::as_str);
    // `(a?.status ?? 0) >= 500`: a missing or null status is 0
    let status = a.get("status").filter(|s| !s.is_null()).map_or(0.0, |s| dfo_items::js::to_number(Some(s)));
    if matches!(e, Some("offline" | "server")) || status >= 500.0 {
        MaulAnswer::Unreached
    } else {
        MaulAnswer::Refused
    }
}

/// Whether an answer says the day's Maul is already taken (the page says why no Maul came).
pub fn maul_says_taken(a: Option<&Value>) -> bool {
    a.and_then(|a| a.get("error")).and_then(Value::as_str) == Some("taken")
}

/// An ask to post: wait `wait_ms` first, then post `body` to [`SEASON_MAUL_PATH`].
#[derive(Clone, Debug, PartialEq)]
pub struct MaulAsk {
    pub wait_ms: f64,
    pub body: Value,
}

/// What follows an answer.
#[derive(Clone, Debug, PartialEq)]
pub enum MaulStep {
    /// No answer reached the service and asks are left: call [`MaulClaim::ask`] again.
    Again,
    /// The claim ends: `Yes` taken, `Refused`, or `Unreached` after the last ask (claimMaul's null).
    End(MaulAnswer),
}

/// One claim's asks: the same id every time, so a lost answer asked again is the service's yes to the same id.
#[derive(Clone, Debug)]
pub struct MaulClaim {
    pub rid: String,
    pub proof: Option<String>,
    asked: u32,
}

impl MaulClaim {
    /// A claim for ask id `rid`, with the relay's proof where one came.
    pub fn new(rid: &str, proof: Option<&str>) -> Self {
        MaulClaim { rid: rid.into(), proof: proof.map(Into::into), asked: 0 }
    }
    /// The next ask, or None once SEASON_MAUL_ASKS went unanswered (the claim ends with no answer).
    pub fn ask(&mut self) -> Option<MaulAsk> {
        if self.asked >= SEASON_MAUL_ASKS {
            return None;
        }
        let wait_ms = if self.asked == 0 { 0.0 } else { SEASON_MAUL_ASK_MS };
        self.asked += 1;
        Some(MaulAsk { wait_ms, body: maul_claim_body(&self.rid, self.proof.as_deref()) })
    }
    /// The last ask's answer, and what follows it.
    pub fn answer(&self, a: Option<&Value>) -> MaulStep {
        match maul_answer(a) {
            MaulAnswer::Unreached if self.asked < SEASON_MAUL_ASKS => MaulStep::Again,
            other => MaulStep::End(other),
        }
    }
}

/// The proof's hearer: a relay's proof that the game server saw me strike a fallen Colossus is claimed with its own
/// id (`n`) while online. Answers the claim to make, or None.
pub fn maul_claim_of_proof(proof: &Value, online: bool) -> Option<MaulClaim> {
    let c = dfo_wire::relay::law::hub::read_maul_proof(proof);
    let n = c.get("n").and_then(Value::as_str)?;
    online.then(|| MaulClaim::new(n, proof.as_str()))
}

/// `tendMaul`'s asks: each held Maul of character `who` not in this page's pack, not being asked, and due (`t` past
/// its `ask_at`) is asked again by its own id; its `ask_at` moves SEASON_MAUL_REASK_MS on. A refusal lets it go, the
/// host's part. Answers the ids to claim.
pub fn maul_reasks(held: &mut [(String, HeldMaul)], who: &str, asking: &HashSet<String>, t: f64) -> Vec<String> {
    let mut out = Vec::new();
    for (rid, h) in held.iter_mut() {
        if h.who != who || h.taken || asking.contains(rid) || t < h.ask_at {
            continue;
        }
        h.ask_at = t + SEASON_MAUL_REASK_MS;
        out.push(rid.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(who: &str, taken: bool, ask_at: f64) -> HeldMaul {
        HeldMaul { day: Value::Null, who: who.into(), taken, ask_at }
    }

    #[test]
    fn a_held_maul_is_asked_again_only_when_due() {
        let mut list = vec![
            ("a".to_string(), held("me|c", false, f64::NEG_INFINITY)),
            ("b".to_string(), held("me|c", true, f64::NEG_INFINITY)),
            ("c".to_string(), held("you|c", false, f64::NEG_INFINITY)),
            ("d".to_string(), held("me|c", false, 500.0)),
            ("e".to_string(), held("me|c", false, 0.0)),
        ];
        let asking: HashSet<String> = ["e".to_string()].into();
        assert_eq!(maul_reasks(&mut list, "me|c", &asking, 100.0), ["a"]);
        assert_eq!(list[0].1.ask_at, 100.0 + SEASON_MAUL_REASK_MS);
        assert!(maul_reasks(&mut list, "me|c", &asking, 200.0).is_empty());
    }
}
