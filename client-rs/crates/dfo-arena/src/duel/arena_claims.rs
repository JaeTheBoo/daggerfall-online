//! The bouts' receipts this device carries to the account service: kept one a bout, offered at once and again every
//! ARENA_CLAIM_RETRY_MS, let go when an answer settles them. Ported from `src/net/arena/arenaClaims.js`. The JS
//! carrier awaits each claim; here the host makes the calls - [`ArenaClaims::offers`] lists them and
//! [`ArenaClaims::settle`] takes each answer - so the carrier stays a plain state.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

use super::arena_receipt::{read_arena_receipt, ArenaReceiptClaims};
use super::js;

/// `ARENA_CLAIMS_KEY`: where the device keeps them.
pub const ARENA_CLAIMS_KEY: &str = "arena4.claims";
/// `ARENA_CLAIMS_MAX`.
pub const ARENA_CLAIMS_MAX: usize = 32;
/// `ARENA_CLAIM_RETRY_MS`.
pub const ARENA_CLAIM_RETRY_MS: f64 = 5.0 * 60.0 * 1000.0;
/// `ARENA_CLAIM_MENDABLE`: refusals the service can mend - kept.
pub const ARENA_CLAIM_MENDABLE: [&str; 4] = ["signature", "verify-threw", "future", "clock"];

/// `arenaClaimVerdict`: what the service's answer does to a kept receipt - "done" (let it go) or "keep".
pub fn arena_claim_verdict(answer: &Value) -> &'static str {
    if js::truthy(answer.get("ok")) {
        let guest = answer.get("data").and_then(|d| d.get("why")).and_then(Value::as_str) == Some("guest");
        return if guest { "keep" } else { "done" };
    }
    let receipt = answer.get("error").and_then(Value::as_str) == Some("receipt");
    let why = answer.get("why").and_then(Value::as_str);
    if receipt && !why.is_some_and(|w| ARENA_CLAIM_MENDABLE.contains(&w)) {
        "done"
    } else {
        "keep"
    }
}

/// `arenaReceiptIsMine`: does the receipt name `me` (a ladder one's `s`, among a players' one's `f`).
pub fn arena_receipt_is_mine(c: Option<&ArenaReceiptClaims>, me: Option<&str>) -> bool {
    let (Some(c), Some(me)) = (c, me.filter(|m| !m.is_empty())) else { return false };
    if c.a == "l" {
        c.s.as_deref() == Some(me)
    } else {
        c.f.as_ref().is_some_and(|f| f.iter().any(|x| x == me))
    }
}

/// A kept receipt: bare (a build before the fighter rode with it), or with the character that fought it and its name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KeptEntry {
    /// The receipt alone.
    Bare(String),
    /// `{ r, c, n? }`.
    WithFighter {
        /// The receipt.
        r: String,
        /// The character.
        c: String,
        /// Its name.
        #[serde(skip_serializing_if = "Option::is_none")]
        n: Option<String>,
    },
}

impl KeptEntry {
    /// `arenaKeptReceipt`: the entry's receipt.
    pub fn receipt(&self) -> &str {
        match self {
            KeptEntry::Bare(r) | KeptEntry::WithFighter { r, .. } => r,
        }
    }
}

/// `arenaKeptReceipt` on a stored value: a bare string, or `{ r }`'s receipt.
pub fn arena_kept_receipt(e: &Value) -> Option<&str> {
    e.as_str().or_else(|| e.get("r").and_then(Value::as_str))
}

/// `arenaKeptEntry`: the entry a receipt is kept as - with the character (and its name) when there is one.
pub fn arena_kept_entry(r: &str, character: Option<&str>, name: Option<&str>) -> KeptEntry {
    match character.filter(|c| !c.is_empty()) {
        Some(c) => {
            KeptEntry::WithFighter { r: r.into(), c: c.into(), n: name.filter(|n| !n.is_empty()).map(str::to_string) }
        }
        None => KeptEntry::Bare(r.into()),
    }
}

/// One claim to make: the receipt and the fighter it is for.
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimOffer {
    /// The receipt.
    pub r: String,
    /// The character.
    pub character: Option<String>,
    /// Its name.
    pub name: Option<String>,
}

/// What one answer did (the JS's `onCounted`, `onGuest` and `onRenown` calls, and the settling).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClaimOutcome {
    /// The bout was recorded now (`onCounted`).
    pub recorded: bool,
    /// A guest carried it, said once a receipt (`onGuest`).
    pub guest: bool,
    /// The answer carries Renown (`onRenown`).
    pub renown: bool,
    /// Let go.
    pub done: bool,
}

/// `createArenaClaims`: the device's unsettled receipts (the host persists [`ArenaClaims::entries`] under
/// ARENA_CLAIMS_KEY).
#[derive(Clone, Debug)]
pub struct ArenaClaims {
    kept: Vec<KeptEntry>,
    settled: HashSet<String>,
    guest_said: HashSet<String>,
    last_at: f64,
    last_me: Option<Option<String>>,
}

impl Default for ArenaClaims {
    fn default() -> Self {
        Self::load(&Value::Null)
    }
}

/// A receipt's claims when it is one, signed and unexpired at `now_s` (None: no clock - never expired).
fn live(r: &str, now_s: Option<i64>) -> Option<ArenaReceiptClaims> {
    let c = read_arena_receipt(r)?;
    (c.signed && now_s.is_none_or(|t| c.e > t)).then_some(c)
}

impl ArenaClaims {
    /// The carrier over what the store held: an array of entries (anything else is nothing kept).
    pub fn load(stored: &Value) -> Self {
        let kept = stored
            .as_array()
            .map(|a| a.iter().filter_map(|e| serde_json::from_value::<KeptEntry>(e.clone()).ok()).collect())
            .unwrap_or_default();
        ArenaClaims {
            kept,
            settled: HashSet::new(),
            guest_said: HashSet::new(),
            last_at: f64::NEG_INFINITY,
            last_me: None,
        }
    }

    /// `kept`: what is kept and still live.
    pub fn kept(&mut self, now_s: Option<i64>) -> &[KeptEntry] {
        self.kept.retain(|e| live(e.receipt(), now_s).is_some());
        &self.kept
    }

    /// What the store should hold now.
    pub fn entries(&self) -> &[KeptEntry] {
        &self.kept
    }

    /// `add`: a receipt the relay handed this socket - kept once a bout with the fighter standing here now. True when
    /// it is kept: the host then offers what [`ArenaClaims::offers`] lists.
    pub fn add(&mut self, r: &str, now_s: Option<i64>, character: Option<&str>, name: Option<&str>) -> bool {
        let Some(c) = live(r, now_s) else { return false };
        if self.settled.contains(r) {
            return false;
        }
        self.kept(now_s);
        let dup =
            self.kept.iter().any(|k| k.receipt() == r || read_arena_receipt(k.receipt()).is_some_and(|x| x.j == c.j));
        if !dup {
            self.kept.push(arena_kept_entry(r, character, name));
            let n = self.kept.len();
            if n > ARENA_CLAIMS_MAX {
                self.kept.drain(..n - ARENA_CLAIMS_MAX);
            }
        }
        true
    }

    /// A flush begins at `now_ms`: the claims to make, `me`'s receipts only.
    pub fn offers(&mut self, me: Option<&str>, now_ms: f64, now_s: Option<i64>) -> Vec<ClaimOffer> {
        self.last_at = now_ms;
        self.kept(now_s);
        self.kept
            .iter()
            .filter(|e| arena_receipt_is_mine(live(e.receipt(), now_s).as_ref(), me))
            .map(|e| match e {
                KeptEntry::Bare(r) => ClaimOffer { r: r.clone(), character: None, name: None },
                KeptEntry::WithFighter { r, c, n } => {
                    ClaimOffer { r: r.clone(), character: Some(c.clone()), name: n.clone() }
                }
            })
            .collect()
    }

    /// One claim's answer (`{ ok, data }` or `{ ok: false, error, why? }`; a failed call is `{ ok: false, error:
    /// 'offline' }`).
    pub fn settle(&mut self, r: &str, answer: &Value, now_s: Option<i64>) -> ClaimOutcome {
        let ok = js::truthy(answer.get("ok"));
        let data = answer.get("data");
        let mut out = ClaimOutcome::default();
        if ok && data.and_then(|d| d.get("recorded")) == Some(&Value::Bool(true)) {
            out.recorded = true;
        } else if ok
            && data.and_then(|d| d.get("why")).and_then(Value::as_str) == Some("guest")
            && !self.guest_said.contains(r)
        {
            self.guest_said.insert(r.to_string());
            out.guest = true;
        }
        out.renown = ok && js::truthy(data.and_then(|d| d.get("renown")));
        if arena_claim_verdict(answer) == "done" {
            self.settled.insert(r.to_string());
            self.kept(now_s);
            self.kept.retain(|k| k.receipt() != r);
            out.done = true;
        }
        out
    }

    /// `tick`: whether to flush now - ARENA_CLAIM_RETRY_MS since the last, or another account signed in, and a receipt
    /// of `me`'s kept. The host must not call it while a flush runs.
    pub fn tick(&mut self, me: Option<&str>, now_ms: f64, now_s: Option<i64>) -> bool {
        let due = now_ms - self.last_at >= ARENA_CLAIM_RETRY_MS;
        let me_now = me.map(str::to_string);
        let signed_in = self.last_me.as_ref() != Some(&me_now);
        self.last_me = Some(me_now);
        if !signed_in && !due {
            return false;
        }
        self.kept(now_s);
        if !self.kept.iter().any(|e| arena_receipt_is_mine(live(e.receipt(), now_s).as_ref(), me)) {
            self.last_at = now_ms;
            return false;
        }
        true
    }

    /// `ladderKept`: a ladder receipt of `me`'s still kept that carries an attempt's ticket.
    pub fn ladder_kept(&mut self, me: Option<&str>, now_s: Option<i64>) -> bool {
        self.kept(now_s);
        self.kept.iter().any(|e| {
            live(e.receipt(), now_s).is_some_and(|c| arena_receipt_is_mine(Some(&c), me) && c.a == "l" && c.z.is_some())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn receipt(j: &str, z: bool) -> String {
        let mut c = json!({ "a": "l", "j": j, "s": "me01", "q": 0, "u": 0, "r": 1, "h": "fall", "i": 100, "e": 200 });
        if z {
            c["z"] = json!("aaaaaaaaaaaaaaaa");
        }
        let body = c.to_string();
        let b64 = b64url(body.as_bytes());
        format!("a1.{b64}.c2ln")
    }

    fn b64url(bytes: &[u8]) -> String {
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for ch in bytes.chunks(3) {
            let n = ch.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
            for i in 0..=ch.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        out
    }

    #[test]
    fn carrier() {
        let mut k = ArenaClaims::default();
        let r1 = receipt("0123456789abcdef", true);
        let r2 = receipt("0123456789abcdee", false);
        assert!(k.add(&r1, Some(150), Some("ch1"), Some("Ana")));
        assert!(k.add(&r1, Some(150), None, None));
        assert_eq!(k.entries().len(), 1);
        assert!(!k.add(&r2, Some(250), None, None));
        assert!(k.add(&r2, None, None, None));
        assert!(k.ladder_kept(Some("me01"), Some(150)));
        assert!(k.tick(Some("me01"), 0.0, Some(150)));
        let offers = k.offers(Some("me01"), 10.0, Some(150));
        assert!(!k.tick(Some("me01"), 11.0, Some(150)));
        assert_eq!(offers.len(), 2);
        assert_eq!(offers[0].character.as_deref(), Some("ch1"));
        let o = k.settle(&r1, &json!({ "ok": true, "data": { "why": "guest" } }), Some(150));
        assert!(o.guest && !o.done);
        let o = k.settle(&r1, &json!({ "ok": true, "data": { "why": "guest" } }), Some(150));
        assert!(!o.guest);
        let o = k.settle(&r1, &json!({ "ok": true, "data": { "recorded": true, "renown": 5 } }), Some(150));
        assert!(o.recorded && o.renown && o.done);
        assert!(!k.add(&r1, Some(150), None, None));
        assert!(!k.ladder_kept(Some("me01"), Some(150)));
        assert!(!k.tick(Some("me01"), 20.0, Some(150)));
        assert!(k.tick(Some("me01"), 10.0 + ARENA_CLAIM_RETRY_MS, Some(150)));
        assert_eq!(serde_json::to_value(k.entries()).unwrap(), json!([r2]));
    }
}
