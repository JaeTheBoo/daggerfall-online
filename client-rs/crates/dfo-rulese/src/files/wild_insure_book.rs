//! The character's zone insurance as this game holds it (`src/net/wild/wildInsureBook.js`): the policies read from
//! the account service, the pack card's line and Insure offer, the Insure refusal, the act's body and its answer, and
//! the fall's spend. The service keeps and spends the policies; this is the page's read of them.
//!
//! Left out: the door's requests, the realm act's reserve and refund, and the listeners (the host's). The item law's
//! answers (insureKeyOf, wildInsurable, wildPremium) come in from the caller; a plain piece's minted id (wildInsureKey)
//! is the caller's too. The account service's refusal words (src/net/accountClient.js REFUSALS) come in as `words`.

use serde_json::{json, Value};

use dfo_arena::wild::insure::WILD_INSURE_SETTLE_S;
use dfo_arena::wild::text::{insure_done, insure_in_zone, insure_offline, insured_line, insured_soon};
use dfo_items::js::to_number;
use dfo_motor::jsmath;
use dfo_rulesc::net::v::is_safe;

/// `WILD_POLICIES_STALE_MS`: how long a read stands before the card asks again.
pub const WILD_POLICIES_STALE_MS: f64 = 10.0 * 60_000.0;

/// A policy in force or settling: its key, premium, when written and when in force (epoch seconds).
#[derive(Clone, Debug, PartialEq)]
pub struct WildPolicy {
    /// The piece's insurance key.
    pub key: String,
    /// The premium paid.
    pub premium: f64,
    /// When it was written.
    pub at: f64,
    /// When it is in force.
    pub live: f64,
}

impl WildPolicy {
    /// The policy as the JS book holds it.
    pub fn to_json(&self) -> Value {
        json!({ "key": self.key, "premium": self.premium, "at": self.at, "live": self.live })
    }
}

/// What the Insure refusal reads of the page and the piece.
#[derive(Clone, Copy, Debug)]
pub struct InsureAsk<'a> {
    /// A realm, a wallet and a joined character are all there.
    pub online: bool,
    /// `wildInsurable(item)`.
    pub insurable: bool,
    /// `insureKeyOf(item)`.
    pub key: Option<&'a str>,
    /// Inside an open PvP zone.
    pub in_zone: bool,
    /// The wallet's gold in the region.
    pub gold: f64,
    /// `wildPremium(item)`.
    pub premium: f64,
}

/// `createWildInsureBook`'s state.
#[derive(Clone, Debug)]
pub struct WildInsureBook {
    policies: Vec<WildPolicy>,
    read_for: Option<String>,
    read_at: f64,
    reading: bool,
    busy: bool,
}

impl Default for WildInsureBook {
    fn default() -> Self {
        Self { policies: Vec::new(), read_for: None, read_at: f64::NEG_INFINITY, reading: false, busy: false }
    }
}

impl WildInsureBook {
    /// `take`: the service's list laid in, each key once (a later row in its earlier place), a bad row skipped.
    pub fn take(&mut self, list: Option<&Value>) {
        for p in list.and_then(Value::as_array).into_iter().flatten() {
            let (Some(key), true) = (p.get("key").and_then(Value::as_str), is_safe(p.get("at"))) else { continue };
            let at = p["at"].as_f64().unwrap_or(0.0);
            let premium = to_number(p.get("premium"));
            let live =
                if is_safe(p.get("live")) { p["live"].as_f64().unwrap_or(0.0) } else { at + WILD_INSURE_SETTLE_S };
            let row = WildPolicy {
                key: key.to_owned(),
                premium: if premium.is_nan() { 0.0 } else { premium + 0.0 },
                at,
                live,
            };
            match self.policies.iter_mut().find(|q| q.key == key) {
                Some(q) => *q = row,
                None => self.policies.push(row),
            }
        }
    }

    /// `read()`: the body to ask the service for `who`'s policies (`{ character }`), or None when there is no one to
    /// read for or that read is already asked. A new character's book starts empty.
    pub fn read(&mut self, who: Option<&str>, now: f64) -> Option<Value> {
        let who = who.filter(|w| !w.is_empty())?;
        if self.reading && self.read_for.as_deref() == Some(who) {
            return None;
        }
        if self.read_for.as_deref() != Some(who) {
            self.policies.clear();
            self.read_for = Some(who.to_owned());
        }
        self.read_at = now;
        self.reading = true;
        Some(json!({ "character": who }))
    }

    /// A read for `who` answered: on a yes for the character still read, its policies replace the book's.
    pub fn read_answered(&mut self, who: &str, ok: bool, policies: Option<&Value>) {
        self.reading = false;
        if self.read_for.as_deref() == Some(who) && ok {
            self.policies.clear();
            self.take(policies);
        }
    }

    /// `fresh()`: a read when the character changed or the last read is stale.
    pub fn fresh(&mut self, who: Option<&str>, now: f64) -> Option<Value> {
        if who != self.read_for.as_deref() || now - self.read_at > WILD_POLICIES_STALE_MS {
            self.read(who, now)
        } else {
            None
        }
    }

    /// `policyOf(item)` by the piece's insurance key.
    pub fn policy_of(&self, key: Option<&str>) -> Option<&WildPolicy> {
        key.and_then(|k| self.policies.iter().find(|p| p.key == k))
    }

    /// `lineOf(item)` after its `fresh()`: the card's line, in force or the minutes until it is, or None.
    pub fn line_of(&self, key: Option<&str>, now: f64) -> Option<String> {
        let p = self.policy_of(key)?;
        let left = p.live - jsmath::floor(now / 1000.0);
        Some(if left > 0.0 { insured_soon(jsmath::ceil(left / 60.0)) } else { insured_line() })
    }

    /// `offers(item)`: the pack's card offers Insure (online, insurable, not insured).
    pub fn offers(&self, online: bool, insurable: bool, key: Option<&str>) -> bool {
        online && insurable && self.policy_of(key).is_none()
    }

    /// `refusal(item)`: why the piece cannot be insured now, in words, or None. `words` reads REFUSALS.
    pub fn refusal(&self, ask: &InsureAsk, words: &dyn Fn(&str) -> String) -> Option<String> {
        if !ask.online {
            return Some(insure_offline());
        }
        if !ask.insurable {
            return Some(words("insure-piece"));
        }
        if self.policy_of(ask.key).is_some() {
            return Some(words("insure-held"));
        }
        if ask.in_zone {
            return Some(insure_in_zone());
        }
        if self.busy {
            return Some(words("busy"));
        }
        (ask.gold < ask.premium).then(|| words("realm-gold"))
    }

    /// `insure(item)`'s start: refused in words, or the service's body for the realm act at `realm` (key `key`,
    /// `wildInsureKey`'s, in `region`), the book busy until it answers.
    pub fn insure_begin(
        &mut self,
        ask: &InsureAsk,
        key: Option<&str>,
        realm: &Value,
        region: f64,
        words: &dyn Fn(&str) -> String,
    ) -> Result<Value, String> {
        if let Some(no) = self.refusal(ask, words) {
            return Err(no);
        }
        let key = key.ok_or_else(|| words("insure-piece"))?;
        self.busy = true;
        Ok(json!({ "realm": realm, "keys": [key], "region": region }))
    }

    /// The act answered: `(ok, text)`. A yes with the policies lays them; a yes without asks them again (the caller
    /// sends `read`'s body). A refusal is the service's words, or its plain one.
    pub fn insure_answered(
        &mut self,
        ok: bool,
        error: Option<&str>,
        data: Option<&Value>,
        premium: f64,
        words: &dyn Fn(&str) -> Option<String>,
    ) -> (bool, String) {
        self.busy = false;
        if !ok {
            let text = error.and_then(words).or_else(|| words("server")).unwrap_or_default();
            return (false, text);
        }
        match data.and_then(|d| d.get("policies")).filter(|p| p.is_array()) {
            Some(p) => self.take(Some(p)),
            None => self.read_at = f64::NEG_INFINITY,
        }
        (true, insure_done(premium))
    }

    /// `spent(keys)`: the fall's kept keys forgotten. Answers how many strings it named.
    pub fn spent(&mut self, keys: &Value) -> usize {
        let list: Vec<&str> = keys.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        self.policies.retain(|p| !list.contains(&p.key.as_str()));
        list.len()
    }
}
