//! A realm character's card-table stakes, on the device (`src/net/card/cardStakes.js`): the measures, the service's
//! words read, a stake request's id, and the book's synchronous half - the kept stakes and receipts, what is owed where,
//! what may be voided, a receipt received - and its asking half (`stake`, `recover`, `claim`) as plain steps: each
//! `*_begin`/`*_next` answers the request the client sends through the realm's act (`StakeAsk`, `ClaimAsk`), and each
//! `*_answered` lays the realm act's answer (or its failure) on the book and answers the wallet moves it makes. The host
//! does the awaiting, the realm act's checkpoints, its `reserve` and its undo.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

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

// ── THE ASKING HALF, AS STEPS ───────────────────────────────────────────────────────────────────────────────────

/// A wallet move the realm act makes (`wallet(reg).pay(n)`, `wallet(reg).bank(n)`), or the words a claim says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum StakeEffect {
    /// Gold out of the purse of region `reg`.
    Pay { reg: Value, n: Value },
    /// Gold into the bank account of region `reg`.
    Bank { reg: Value, n: Value },
    /// `say(cardBankedText(gold))`.
    Say { text: String },
}

/// What a stake asks of the realm: `stake`'s (or `recover`'s) realm act. `call` is `door.stake`'s request (the realm
/// act adds `realm`); `reserve` the purse the act takes the gold from before its checkpoint (a first asking only).
#[derive(Clone, Debug, PartialEq)]
pub struct StakeAsk {
    /// The request as `ask` holds it (`x`).
    pub x: Value,
    /// A first asking (`stake`), or one asked again (`recover`).
    pub first: bool,
    pub reserve: Option<StakeEffect>,
    pub call: Value,
}

/// What a claim asks of the realm: one kept receipt cashed out. `call` is `door.cashout`'s request (the realm act adds
/// `realm`).
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimAsk {
    pub j: String,
    pub reg: Value,
    pub call: Value,
}

/// One claim's round (`claim`'s `tried`): each kept receipt asked once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClaimRound {
    pub tried: Vec<String>,
}

/// `stake`'s place: `String(place).slice(0, 80)` in UTF-16 units.
fn slice80(place: &str) -> String {
    let units: Vec<u16> = place.encode_utf16().take(80).collect();
    String::from_utf16_lossy(&units)
}

fn get_str<'a>(x: &'a Value, k: &str) -> Option<&'a str> {
    x.get(k).and_then(Value::as_str)
}

/// `door.stake`'s request for a kept stake (`ask`'s `call`).
fn stake_call(x: &Value) -> Value {
    let mut c = Map::new();
    for (k, from) in [
        ("character", "c"),
        ("region", "reg"),
        ("room", "room"),
        ("table", "table"),
        ("bb", "bb"),
        ("amount", "amount"),
        ("rid", "rid"),
    ] {
        c.insert(k.into(), x.get(from).cloned().unwrap_or(Value::Null));
    }
    if truthy(x.get("topup")) {
        c.insert("topup".into(), Value::Bool(true));
    }
    Value::Object(c)
}

impl CardStakesBook {
    /// `stake`'s first half: the stake kept and the request to ask - or the answer at once (`{ok: false, error}`) when
    /// the character plays for no gold (`realm` false: no realm or no wallet) or the book is full.
    /// `p` is `{room, table, bb, amount, topup?, place?}`; `rand` Math.random's stand-in for the request's id.
    pub fn stake_begin(
        &mut self,
        p: &Value,
        realm: bool,
        character: Option<&str>,
        region: f64,
        now: f64,
        rand: &mut impl FnMut() -> f64,
    ) -> Result<StakeAsk, Value> {
        let Some(c) = character.filter(|c| realm && !c.is_empty()) else {
            return Err(json!({"ok": false, "error": "cards-realm"}));
        };
        let reg = super::js::num(region);
        let rid = mint_card_rid(rand);
        self.prune(now);
        if self.stakes.iter().filter(|x| !truthy(s(x, "sat"))).count() >= CARD_KEPT_MAX {
            return Err(json!({"ok": false, "error": "cards-kept-full"}));
        }
        let field = |k: &str| p.get(k).cloned().unwrap_or(Value::Null);
        let topup = truthy(p.get("topup"));
        let mut rec = json!({
            "rid": rid, "room": field("room"), "table": field("table"), "bb": field("bb"), "amount": field("amount"),
            "c": c, "reg": reg, "at": super::js::num(now),
        });
        if let Some(o) = rec.as_object_mut() {
            if topup {
                o.insert("topup".into(), Value::Bool(true));
            }
            if let Some(place) = get_str(p, "place").filter(|x| !x.is_empty()) {
                o.insert("place".into(), Value::from(slice80(place)));
            }
        }
        let mut v = self.stakes.clone();
        v.push(rec);
        self.write_stakes(v);
        if !self.stakes.iter().any(|x| get_str(x, "rid") == Some(&rid)) {
            return Err(json!({"ok": false, "error": "cards-kept-full"}));
        }
        let x = json!({
            "rid": rid, "room": field("room"), "table": field("table"), "bb": field("bb"), "amount": field("amount"),
            "c": c, "reg": reg, "topup": topup,
        });
        Ok(StakeAsk {
            call: stake_call(&x),
            reserve: Some(StakeEffect::Pay { reg: x["reg"].clone(), n: x["amount"].clone() }),
            first: true,
            x,
        })
    }

    /// `ask`'s answer laid on the book: a held stake keeps its order and id; asked again, a stake the service took now
    /// leaves the purse (`apply`, the realm act's on an answer). `r` is the realm act's answer, `null` for none.
    fn ask_answered(&mut self, ask: &StakeAsk, r: &Value, now: f64) -> Vec<StakeEffect> {
        let ok = truthy(r.get("ok"));
        let data = r.get("data");
        let mut effects = Vec::new();
        if ok && !ask.first && !truthy(data.and_then(|d| d.get("repeat"))) {
            effects.push(StakeEffect::Pay {
                reg: ask.x.get("reg").cloned().unwrap_or(Value::Null),
                n: ask.x.get("amount").cloned().unwrap_or(Value::Null),
            });
        }
        if ok && truthy(data.and_then(|d| d.get("stake"))) {
            let d = data.cloned().unwrap_or(Value::Null);
            let got =
                [("order", d.get("stake").cloned()), ("id", d.get("id").cloned()), ("at", Some(super::js::num(now)))];
            let rid = get_str(&ask.x, "rid").map(String::from);
            let merge = |x: &Value| {
                let mut x = x.clone();
                if let Some(o) = x.as_object_mut() {
                    for (k, v) in &got {
                        match v {
                            Some(v) => o.insert((*k).into(), v.clone()),
                            None => o.remove(*k),
                        };
                    }
                }
                x
            };
            let held = self.stakes.iter().any(|y| get_str(y, "rid").map(String::from) == rid);
            let v = if held {
                self.stakes
                    .iter()
                    .map(|y| if get_str(y, "rid").map(String::from) == rid { merge(y) } else { y.clone() })
                    .collect()
            } else {
                let mut v = self.stakes.clone();
                v.push(merge(&ask.x));
                v
            };
            self.write_stakes(v);
        }
        effects
    }

    /// `stake`'s second half: the realm act's answer `r` (`null` for none) laid on the book - `{ok, stake, id}`, or
    /// `{ok: false, error, unknown}` with a refused or never-asked request let go - and the wallet moves it made.
    pub fn stake_answered(&mut self, ask: &StakeAsk, r: &Value, now: f64) -> (Value, Vec<StakeEffect>) {
        let effects = self.ask_answered(ask, r, now);
        if truthy(r.get("ok")) {
            let d = r.get("data");
            let mut out = Map::new();
            out.insert("ok".into(), Value::Bool(true));
            for k in ["stake", "id"] {
                if let Some(v) = d.and_then(|d| d.get(k)) {
                    out.insert(k.into(), v.clone());
                }
            }
            return (Value::Object(out), effects);
        }
        let error = r.get("error").filter(|e| !e.is_null());
        if card_stake_refused(error.and_then(Value::as_str)) || stake_never_asked(r) {
            let rid = get_str(&ask.x, "rid").map(String::from);
            let v = self.stakes.iter().filter(|x| get_str(x, "rid").map(String::from) != rid).cloned().collect();
            self.write_stakes(v);
        }
        let error = error.cloned().unwrap_or(Value::from("offline"));
        (json!({"ok": false, "error": error, "unknown": truthy(r.get("unknown"))}), effects)
    }

    /// `recover`'s first half: the kept requests whose answer was lost, each to be asked again (the same request id).
    /// With no realm (`realm` false) each is answered `cards-realm` at once and let go, and none is asked.
    pub fn recover_begin(&mut self, realm: bool, character: Option<&str>) -> Vec<StakeAsk> {
        let who = character.map(Value::from).unwrap_or(Value::Null);
        let list: Vec<Value> = self
            .stakes
            .iter()
            .filter(|y| !truthy(s(y, "order")) && strict_eq(s(y, "c"), Some(&who)))
            .cloned()
            .collect();
        let asks: Vec<StakeAsk> =
            list.into_iter().map(|x| StakeAsk { call: stake_call(&x), reserve: None, first: false, x }).collect();
        if realm {
            return asks;
        }
        let refused = json!({"ok": false, "error": "cards-realm"});
        for a in &asks {
            self.recover_answered(a, &refused, 0.0);
        }
        Vec::new()
    }

    /// `recover`'s second half for one request: its answer laid on the book, a refusal letting it go; the wallet moves.
    pub fn recover_answered(&mut self, ask: &StakeAsk, r: &Value, now: f64) -> Vec<StakeEffect> {
        let effects = self.ask_answered(ask, r, now);
        if !r.is_null() && !truthy(r.get("ok")) && card_stake_refused(r.get("error").and_then(Value::as_str)) {
            let rid = get_str(&ask.x, "rid").map(String::from);
            let v = self.stakes.iter().filter(|y| get_str(y, "rid").map(String::from) != rid).cloned().collect();
            self.write_stakes(v);
        }
        effects
    }

    /// `claim`'s next request this round: the first kept receipt of this character's (or of nobody's yet) not asked
    /// this round - `None` when the round is done or there is no realm to ask (`realm` false).
    pub fn claim_next(&self, round: &mut ClaimRound, realm: bool, character: Option<&str>) -> Option<ClaimAsk> {
        if !realm {
            return None;
        }
        let who = character.map(Value::from).unwrap_or(Value::Null);
        let k = self.receipts.iter().find(|x| {
            let c = s(x, "c").filter(|c| !c.is_null());
            (c.is_none() || strict_eq(c, Some(&who)))
                && !get_str(x, "j").is_some_and(|j| round.tried.iter().any(|t| t == j))
        })?;
        let j = get_str(k, "j").unwrap_or_default().to_string();
        round.tried.push(j.clone());
        let by = s(k, "c").filter(|c| !c.is_null()).cloned().unwrap_or(who);
        Some(ClaimAsk {
            j,
            reg: s(k, "reg").cloned().unwrap_or(Value::Null),
            call: json!({"character": by, "receipt": s(k, "receipt").cloned().unwrap_or(Value::Null)}),
        })
    }

    /// `claim`'s answer for one receipt: the gold the service paid banked at the region it was staked from (and said),
    /// the receipt let go when paid or never payable.
    pub fn claim_answered(&mut self, ask: &ClaimAsk, r: &Value) -> Vec<StakeEffect> {
        let ok = truthy(r.get("ok"));
        let mut effects = Vec::new();
        if ok {
            let data = r.get("data");
            let g = data.and_then(|d| super::js::safe_int_of(d.get("gold")));
            if let Some(g) = g.filter(|g| *g > 0.0 && !truthy(data.and_then(|d| d.get("repeat")))) {
                effects.push(StakeEffect::Bank { reg: ask.reg.clone(), n: super::js::num(g) });
                effects.push(StakeEffect::Say { text: card_banked_text(g as i64) });
            }
        }
        let error = r.get("error").and_then(Value::as_str);
        let why = r.get("why").and_then(Value::as_str);
        let done = ok
            || error.is_some_and(|e| CARD_CLAIM_DONE.contains(&e))
            || (error == Some("cards-receipt") && why.is_some_and(|w| CARD_RECEIPT_DEAD.contains(&w)));
        if done {
            let v = self.receipts.iter().filter(|x| get_str(x, "j") != Some(&ask.j)).cloned().collect();
            self.write_receipts(v);
        }
        effects
    }
}
