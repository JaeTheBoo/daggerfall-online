//! A realm character's card-table stakes, on the device (`src/net/card/cardStakes.js`): the measures, the service's
//! words read, a stake request's id, and the book's synchronous half - the kept stakes and receipts, what is owed where,
//! what may be voided, a receipt received. The book's asking half (`stake`, `recover`, `claim`) awaits the account
//! service through the realm's act and stays with the host that owns those doors.

use serde_json::{json, Value};

use super::js::{as_num, strict_eq, truthy};
use super::receipt::{read_card_receipt, CARD_RECEIPT_TTL_S};

/// `src/net/card/cardStakes.js` `CARD_STAKES_KEY`.
pub const CARD_STAKES_KEY: &str = "cards6.stakes";
/// `src/net/card/cardStakes.js` `CARD_RECEIPTS_KEY`.
pub const CARD_RECEIPTS_KEY: &str = "cards6.receipts";
/// `src/net/card/cardStakes.js` `CARD_KEPT_MAX`.
pub const CARD_KEPT_MAX: usize = 64;
/// `src/net/card/cardStakes.js` `CARD_STAKE_KEEP_MS`.
pub const CARD_STAKE_KEEP_MS: f64 = (CARD_RECEIPT_TTL_S * 1000) as f64;
// shortcut: private copy of src/net/identityToken.js:ORDER_TTL_S (owned by the wire crate), dedupe at merge.
const ORDER_TTL_S: f64 = 60.0;
/// `src/net/card/cardStakes.js` `CARD_VOID_AFTER_MS`.
pub const CARD_VOID_AFTER_MS: f64 = (ORDER_TTL_S + 10.0) * 1000.0;
/// `src/net/card/cardStakes.js` `CARD_CLAIM_DONE`.
pub const CARD_CLAIM_DONE: [&str; 2] = ["cards-not-yours", "cards-no-stake"];
/// `src/net/card/cardStakes.js` `CARD_RECEIPT_DEAD`.
pub const CARD_RECEIPT_DEAD: [&str; 7] = ["shape", "version", "unsigned", "sig-shape", "body-shape", "json", "claims"];

/// `src/net/card/cardStakes.js` `cardBankedText` (its English words): where a paid cash-out's gold went.
pub fn card_banked_text(gold: i64) -> String {
    let digits = gold.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let sign = if gold < 0 { "-" } else { "" };
    format!("The card table paid {sign}{grouped} gold into your account at the Bank of the Empire.")
}

/// `src/net/card/cardStakes.js` `stakeNeverAsked`: the session's words for an act it never asked.
pub fn stake_never_asked(r: &Value) -> bool {
    let error = r.get("error").and_then(Value::as_str);
    !truthy(r.get("unknown"))
        && (error == Some("busy")
            || (error == Some("offline") && r.get("why").and_then(Value::as_str) == Some("offline")))
}

/// `src/net/card/cardStakes.js` `cardStakeRefused`: the service's own refusals of a stake.
pub fn card_stake_refused(e: Option<&str>) -> bool {
    e.is_some_and(|e| e.starts_with("cards-") || e.starts_with("bad-") || e == "realm-gold")
}

/// `src/net/card/cardStakes.js` `mintCardRid`: a stake request's id off `rand` (Math.random's stand-in).
pub fn mint_card_rid(rand: &mut impl FnMut() -> f64) -> String {
    const ABC: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let tail: String = (0..20).map(|_| ABC[((rand() * 36.0).floor() as usize).min(35)] as char).collect();
    format!("card-{tail}")
}

/// The book's kept records (`createCardStakes`' storage): the stakes not yet settled and the receipts not yet claimed.
/// Departure: the device's storage cannot refuse a write here; the host persists `stakes` and `receipts` itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardStakesBook {
    pub stakes: Vec<Value>,
    pub receipts: Vec<Value>,
}

fn s<'a>(x: &'a Value, k: &str) -> Option<&'a Value> {
    x.get(k)
}

impl CardStakesBook {
    /// A book over what the device kept.
    pub fn new(stakes: Vec<Value>, receipts: Vec<Value>) -> Self {
        CardStakesBook { stakes, receipts }
    }

    /// `fit`: past the bound, stakes drop their sat ones first (oldest first); receipts keep the first kept.
    fn write_stakes(&mut self, v: Vec<Value>) {
        let mut out = v;
        while out.len() > CARD_KEPT_MAX {
            let i = out.iter().position(|x| truthy(s(x, "sat"))).unwrap_or(0);
            out.remove(i);
        }
        self.stakes = out;
    }

    fn write_receipts(&mut self, mut v: Vec<Value>) {
        v.truncate(CARD_KEPT_MAX);
        self.receipts = v;
    }

    /// `seated`: the relay sat this stake - kept, never voided now.
    pub fn seated(&mut self, id: &str) {
        let v = self
            .stakes
            .iter()
            .map(|x| {
                let mut x = x.clone();
                if s(&x, "id").and_then(Value::as_str) == Some(id) {
                    if let Some(o) = x.as_object_mut() {
                        o.insert("sat".into(), Value::Bool(true));
                    }
                }
                x
            })
            .collect();
        self.write_stakes(v);
    }

    /// `owed`: the rooms where a cash-out is still owed this character - `{room, amount, at}` each.
    pub fn owed(&self, character: Option<&str>) -> Vec<Value> {
        let who = character.map(Value::from);
        self.stakes
            .iter()
            .filter(|x| truthy(s(x, "sat")) && strict_eq(s(x, "c"), Some(who.as_ref().unwrap_or(&Value::Null))))
            .map(|x| json!({"room": s(x, "room"), "amount": s(x, "amount"), "at": s(x, "at")}))
            .collect()
    }

    /// `elsewhere`: this character's gold at card tables in rooms other than `room` - `{room, place, amount}` each.
    pub fn elsewhere(&self, room: &str, character: Option<&str>) -> Vec<Value> {
        let who = character.map(Value::from).unwrap_or(Value::Null);
        self.stakes
            .iter()
            .filter(|x| {
                !strict_eq(s(x, "room"), Some(&Value::from(room)))
                    && strict_eq(s(x, "c"), Some(&who))
                    && (truthy(s(x, "sat")) || truthy(s(x, "order")))
            })
            .map(|x| {
                let place = s(x, "place").filter(|p| !p.is_null()).cloned().unwrap_or(Value::from(""));
                json!({"room": s(x, "room"), "place": place, "amount": s(x, "amount")})
            })
            .collect()
    }

    /// `prune`: stakes past what anything can bring home let go.
    pub fn prune(&mut self, now: f64) {
        let left: Vec<Value> = self
            .stakes
            .iter()
            .filter(|x| {
                let age = now - as_num(s(x, "at")).unwrap_or(f64::NAN);
                age.is_nan() || age <= CARD_STAKE_KEEP_MS
            })
            .cloned()
            .collect();
        if left.len() != self.stakes.len() {
            self.write_stakes(left);
        }
    }

    /// `voidable`: room `room`'s stakes whose orders the relay never sat - `{table, order, id}` each.
    pub fn voidable(&self, room: &str, now: f64) -> Vec<Value> {
        self.stakes
            .iter()
            .filter(|x| {
                let at = as_num(s(x, "at")).unwrap_or(f64::NAN);
                let voided = as_num(s(x, "voided")).unwrap_or(f64::NAN);
                strict_eq(s(x, "room"), Some(&Value::from(room)))
                    && truthy(s(x, "order"))
                    && !truthy(s(x, "sat"))
                    && now - at >= CARD_VOID_AFTER_MS
                    && (voided.is_nan() || voided <= now - 60_000.0)
            })
            .map(|x| json!({"table": s(x, "table"), "order": s(x, "order"), "id": s(x, "id")}))
            .collect()
    }

    /// `voiding`: a void said for `id` - not said again for a minute.
    pub fn voiding(&mut self, id: &str, now: f64) {
        let v = self
            .stakes
            .iter()
            .map(|x| {
                let mut x = x.clone();
                if s(&x, "id").and_then(Value::as_str) == Some(id) {
                    if let Some(o) = x.as_object_mut() {
                        o.insert("voided".into(), super::js::num(now));
                    }
                }
                x
            })
            .collect();
        self.write_stakes(v);
    }

    /// `receive`: a cash-out the relay handed over, kept (and its stake let go): the stake's id to `ack`, or `None` for
    /// anything that is no receipt - or one the book could not keep (the room keeps owing it).
    pub fn receive(&mut self, receipt: &Value, region: f64) -> Option<String> {
        let c = read_card_receipt(receipt)?;
        let j = c.get("j").and_then(Value::as_str)?.to_string();
        let stake = self.stakes.iter().find(|x| s(x, "id").and_then(Value::as_str) == Some(&j)).cloned();
        if !self.receipts.iter().any(|x| s(x, "j").and_then(Value::as_str) == Some(&j)) {
            let who = stake.as_ref().and_then(|x| s(x, "c")).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
            let reg = stake
                .as_ref()
                .and_then(|x| s(x, "reg"))
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or_else(|| super::js::num(region));
            let mut v = self.receipts.clone();
            v.push(json!({"j": j, "receipt": receipt, "c": who, "reg": reg}));
            self.write_receipts(v);
        }
        if !self.receipts.iter().any(|x| s(x, "j").and_then(Value::as_str) == Some(&j)) {
            return None;
        }
        if stake.is_some() {
            let v = self.stakes.iter().filter(|x| s(x, "id").and_then(Value::as_str) != Some(&j)).cloned().collect();
            self.write_stakes(v);
        }
        Some(j)
    }

    /// `kept`: the stakes not yet settled and the receipts not yet claimed.
    pub fn kept(&self) -> Value {
        json!({"stakes": self.stakes, "receipts": self.receipts})
    }
}
