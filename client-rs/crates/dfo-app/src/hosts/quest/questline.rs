//! The questlines' seam with the page (src/scenes/quest/questlineHost.js): a claim's answer that paid a purse is said
//! as the Soul Cakes found, and the festival's count is read again. The claim itself is the account's
//! (dfo-net account_routes); the service stands only on an online page with an account signed in.

use dfo_hosts::wires::questline_host::{hear_purse, service_ready};
use dfo_quest::questlines::layer::{Claim, ClaimAnswer};
use dfo_society::guild_words::English;
use dfo_trades::festival::words::cakes_found_text;
use serde_json::{json, Value};

/// `hearPurse(answer)`: the line a claim's purse says ("+30 Soul Cakes"), None where it paid none. The caller reads
/// the festival's count again when it says one.
pub fn claim_heard(answer: &Value) -> Option<String> {
    hear_purse(answer).map(|n| cakes_found_text(&English, n))
}

/// `serviceReady`: the questlines' service is there to ask.
pub fn ready(online_page: bool, signed_in: bool) -> bool {
    service_ready(online_page, signed_in)
}

/// qlLineRunner.js `ask(c)`'s body: `{ line, step, phase, choice? }`.
fn claim_body(c: &Claim) -> Value {
    let mut b = json!({ "line": c.line, "step": c.step, "phase": c.phase });
    if let Some(choice) = &c.choice {
        b["choice"] = json!(choice);
    }
    b
}

impl super::QuestHost {
    /// The questline layer's claims due now (qlLineRunner.js `ask`), each sent as a `quest claim` request with the
    /// claim's body; on a page whose service is not there none is asked.
    pub fn ask_claims(&mut self, ready: bool, now_ms: f64) {
        let Some(layer) = self.machine.as_mut().and_then(|m| m.questlines.as_mut()).filter(|_| ready) else { return };
        for c in layer.due_claims(now_ms) {
            self.acts.intents.push(crate::hosts::combat::ask("quest", "claim", vec![claim_body(&c).to_string()]));
        }
    }

    /// The questlines' claim state, read-only (the journal's qlJournal rows): `pending` the claims asked and not yet
    /// answered, `lines` each line's record with the claims its answers settled. None before the machine stands.
    // shortcut: read by the panels' journal once it shows the claims (the pkg-panels track).
    #[allow(dead_code)]
    pub fn questlines(&self) -> Option<&dfo_quest::questlines::layer::Layer> {
        self.machine.as_ref()?.questlines.as_ref()
    }

    /// The service's answer to a claim the body names: the layer's `ask` second half, and the purse's line when one
    /// was paid.
    pub fn claim_answered(
        &mut self,
        body: &Value,
        answer: &Value,
        now_ms: f64,
        player: Option<&dfo_intent::Player>,
    ) -> Option<String> {
        let now = self.now;
        let layer = self.machine.as_mut()?.questlines.as_mut()?;
        let same = |c: &&Claim| {
            claim_body(c) == *body || (c.line == body["line"] && c.step == body["step"] && c.phase == body["phase"])
        };
        let claim = layer.pending.iter().find(same)?.clone();
        let a = ClaimAnswer {
            ok: answer.get("ok") == Some(&Value::Bool(true)),
            data: answer.get("data").cloned().unwrap_or(Value::Null),
            error: answer.get("error").and_then(Value::as_str).map(str::to_owned),
            status: answer.get("status").and_then(Value::as_u64).and_then(|s| u16::try_from(s).ok()),
        };
        let mut world = super::world::ClientWorld { now, player, acts: &mut self.acts, places: None };
        layer.answer_claim(&claim, &a, now_ms, &mut world);
        claim_heard(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_paid_claim_says_its_cakes() {
        assert_eq!(claim_heard(&json!({ "ok": true, "data": { "purse": 30 } })).as_deref(), Some("+30 Soul Cakes"));
        assert_eq!(claim_heard(&json!({ "ok": true, "data": { "purse": 1 } })).as_deref(), Some("+1 Soul Cake"));
        assert_eq!(claim_heard(&json!({ "ok": false })), None);
        assert!(ready(true, true) && !ready(false, true));
    }
}
