//! The ranked games' receipts this device carries to the account service (`src/net/iliac/iliacClaims.js`): the verdict
//! an answer gives a kept receipt, and the book's rules - which receipts are kept, which are offered, when they are
//! offered again. The store and the network are the caller's: `flush` takes the claim call, and the book keeps its list
//! in memory as the JS does with no store.

use std::collections::HashSet;

use serde_json::Value;

use super::receipt::read_iliac_receipt;
use crate::js::truthy;

/// `src/net/iliac/iliacClaims.js ILIAC_CLAIMS_KEY`.
pub const ILIAC_CLAIMS_KEY: &str = "cards10.iliacClaims";
/// `src/net/iliac/iliacClaims.js ILIAC_CLAIMS_MAX`.
pub const ILIAC_CLAIMS_MAX: usize = 32;
/// `src/net/iliac/iliacClaims.js ILIAC_CLAIM_RETRY_MS`.
pub const ILIAC_CLAIM_RETRY_MS: f64 = 5.0 * 60.0 * 1000.0;
// shortcut: private copy of src/net/arena/arenaClaims.js:ARENA_CLAIM_MENDABLE (owned by the arena port), dedupe at merge.
const ARENA_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// `src/net/iliac/iliacClaims.js iliacClaimVerdict`: `done` (let it go) or `keep`.
pub fn iliac_claim_verdict(answer: &Value) -> &'static str {
    if truthy(answer.get("ok")) {
        let guest = answer.get("data").and_then(|d| d.get("why")).and_then(Value::as_str) == Some("guest");
        return if guest { "keep" } else { "done" };
    }
    let receipt = answer.get("error").and_then(Value::as_str) == Some("receipt");
    let mendable = answer.get("why").and_then(Value::as_str).is_some_and(|w| ARENA_CLAIM_MENDABLE.contains(&w));
    if receipt && !mendable {
        "done"
    } else {
        "keep"
    }
}

/// What an answer told the page (`createIliacClaims`'s callbacks).
#[derive(Clone, Debug, PartialEq)]
pub enum ClaimNote {
    /// `onCounted(data)`: a game recorded, or found recorded with this account's rating.
    Counted(Value),
    /// `onGuest()`: a receipt a guest carried (once a receipt).
    Guest,
    /// `onFoeGuest()`: the other seat no registered account.
    FoeGuest,
}

/// `src/net/iliac/iliacClaims.js createIliacClaims`, without its store: the receipts kept and their offers.
#[derive(Debug, Default)]
pub struct IliacClaims {
    memory: Vec<String>,
    settled: HashSet<String>,
    guest_said: HashSet<String>,
    last_at: Option<f64>,
    last_me: Option<Option<String>>,
}

fn live(r: &str, now_s: Option<f64>) -> Option<Value> {
    let c = read_iliac_receipt(&Value::String(r.to_string()))?;
    let e = c.get("e").and_then(Value::as_f64).unwrap_or(f64::NAN);
    (truthy(c.get("signed")) && now_s.is_none_or(|t| e > t)).then_some(c)
}

fn mine_of(c: Option<&Value>, id: Option<&str>) -> bool {
    match (c, id) {
        (Some(c), Some(id)) if !id.is_empty() => {
            c.get("f").and_then(Value::as_array).is_some_and(|f| f.iter().any(|x| x.as_str() == Some(id)))
        }
        _ => false,
    }
}

impl IliacClaims {
    /// A book with nothing kept.
    pub fn new() -> Self {
        Self::default()
    }

    /// `kept`: the receipts kept and still live at `now_s` (none: no clock).
    pub fn kept(&self, now_s: Option<f64>) -> Vec<String> {
        self.memory.iter().filter(|r| live(r, now_s).is_some()).cloned().collect()
    }

    /// `add`: a receipt the relay handed this socket, kept once a game. Answers whether it is kept; when it is, the
    /// caller runs `flush` at once.
    pub fn add(&mut self, r: &Value, now_s: Option<f64>) -> bool {
        let Some(rs) = r.as_str() else { return false };
        let Some(c) = live(rs, now_s) else { return false };
        if self.settled.contains(rs) {
            return false;
        }
        let list = self.kept(now_s);
        let j = c.get("j").cloned();
        let dup = list
            .iter()
            .any(|k| k == rs || read_iliac_receipt(&Value::String(k.clone())).and_then(|x| x.get("j").cloned()) == j);
        if !dup {
            let mut next = list;
            next.push(rs.to_string());
            let skip = next.len().saturating_sub(ILIAC_CLAIMS_MAX);
            self.memory = next.split_off(skip);
        }
        true
    }

    /// `tick`: whether what is kept is due to be offered again (`ILIAC_CLAIM_RETRY_MS` passed, or another account
    /// signed in); when it is, the caller runs `flush`.
    pub fn tick(&mut self, now_ms: f64, now_s: Option<f64>, me: Option<&str>) -> bool {
        let due = self.last_at.is_none_or(|at| now_ms - at >= ILIAC_CLAIM_RETRY_MS);
        let id = me.map(str::to_string);
        let signed_in = self.last_me.as_ref() != Some(&id);
        self.last_me = Some(id);
        if !signed_in && !due {
            return false;
        }
        if !self.kept(now_s).iter().any(|r| mine_of(live(r, now_s).as_ref(), me)) {
            self.last_at = Some(now_ms);
            return false;
        }
        true
    }

    /// `flush` (one run): each kept receipt of the signed-in account offered through `claim`, its answer's notes told
    /// to `note`, the settled let go. Answers how many recorded a game.
    pub fn flush(
        &mut self,
        now_ms: f64,
        now_s: &mut dyn FnMut() -> Option<f64>,
        me: Option<&str>,
        claim: &mut dyn FnMut(&str) -> Value,
        note: &mut dyn FnMut(ClaimNote),
    ) -> u32 {
        self.last_at = Some(now_ms);
        let mut recorded = 0;
        let list = self.kept(now_s());
        self.memory = list.clone();
        for r in list {
            if !mine_of(live(&r, now_s()).as_ref(), me) {
                continue;
            }
            let answer = claim(&r);
            let ok = truthy(answer.get("ok"));
            let data = answer.get("data").cloned().unwrap_or(Value::Null);
            let why = data.get("why").and_then(Value::as_str);
            if ok && data.get("recorded") == Some(&Value::Bool(true)) {
                recorded += 1;
                note(ClaimNote::Counted(data.clone()));
            } else if ok
                && why == Some("claimed")
                && data.get("rating").and_then(Value::as_f64).is_some_and(f64::is_finite)
            {
                note(ClaimNote::Counted(data.clone()));
            } else if ok && why == Some("guest") && !self.guest_said.contains(&r) {
                self.guest_said.insert(r.clone());
                note(ClaimNote::Guest);
            } else if ok && why == Some("foe-unregistered") {
                note(ClaimNote::FoeGuest);
            }
            if iliac_claim_verdict(&answer) == "done" {
                self.settled.insert(r.clone());
                self.memory = self.kept(now_s()).into_iter().filter(|k| *k != r).collect();
            }
        }
        recorded
    }
}
