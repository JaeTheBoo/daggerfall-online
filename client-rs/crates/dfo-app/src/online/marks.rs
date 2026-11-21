//! This device's Marks at the Bank (src/net/marksBook.js createMarksBook's balance, `sell` and `settle`): the balance
//! as the account service last said it, and the Bank's sale carried to its end.
//!
//! A sale burns Marks on the service and pays gold into the save; the two can part only if the answer is lost. So each
//! sale carries its own request id and is kept (in the store, under MARKS_PENDING_KEY, by account and character) before
//! it is asked. A sale whose answer did not come is asked again with the same id, which the service answers with the
//! sale it already made, never a second one. The gold is credited only on the service's yes, once, into the account
//! of the bank the sale was made at; the kept sale goes in the same step. A refusal after the service looked for the
//! line (MARKS_FINAL) lets the sale go with nothing paid; any other leaves it kept.
//!
//! Departure: the JS awaits its asks; here the book answers the ask to send and the caller hands the service's answer
//! to [`MarksBook::answered`], and the retries wait on [`MarksBook::poll`]. The realm record's lane (`realm`,
//! realmGoldAct) is not taken: the sale is always the account service's, credited here on its word.

use dfo_netrest::side::marks_book::{
    text_settled, text_sold, MARKS_FINAL, MARKS_PENDING_KEY, MARKS_RETRY_MS, MARKS_TRIES, TEXT_KEPT,
};
use serde_json::{json, Map, Value};

/// marksLaw.js MARKS_BANK: the gold a Mark buys, and the most sold a day.
pub const GOLD_PER_MARK: u64 = 8;
#[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
pub const MARKS_PER_DAY: u64 = 300;
/// marksBook.js RETRY: the errors asked again.
const RETRY: [&str; 2] = ["offline", "server"];

/// A sale, as it is kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Sale {
    pub rid: String,
    pub marks: u64,
    pub account: String,
    pub character: Option<String>,
    /// The bank's region the sale was made at.
    pub at: Option<i64>,
}

impl Sale {
    fn to_json(&self) -> Value {
        json!({ "rid": self.rid, "marks": self.marks, "account": self.account, "character": self.character,
            "where": self.at })
    }
    fn of(v: &Value) -> Option<Sale> {
        Some(Sale {
            rid: v.get("rid")?.as_str()?.to_string(),
            marks: v.get("marks")?.as_u64()?,
            account: v.get("account").and_then(Value::as_str).unwrap_or_default().to_string(),
            character: v.get("character").and_then(Value::as_str).map(str::to_string),
            at: v.get("where").and_then(Value::as_i64),
        })
    }
}

/// The one ask in flight: a sale or a settle, its tries and when it is asked again.
#[derive(Clone, Debug, PartialEq)]
struct Busy {
    sale: Sale,
    settle: bool,
    tries: u32,
    again_at: Option<f64>,
}

/// What an answer did: the gold to credit (and the region it goes to), and the words to say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Landed {
    pub credit: Option<(u64, Option<i64>)>,
    pub text: Option<String>,
}

/// The book's store: the kept sales by `account|character`, as one JSON text.
pub trait MarksStore {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: Option<String>);
}

#[derive(Default)]
pub struct MarksBook {
    pub balance: Option<i64>,
    pub today: Option<Value>,
    pub open: Option<bool>,
    busy: Option<Busy>,
}

fn slot(account: &str, character: Option<&str>) -> String {
    format!("{account}|{}", character.unwrap_or(""))
}

fn table(store: &dyn MarksStore) -> Map<String, Value> {
    let v: Value = store.get(MARKS_PENDING_KEY).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    // one sale, as MARKS1 kept it
    if v.get("rid").is_some_and(Value::is_string) {
        let k = slot(v["account"].as_str().unwrap_or(""), v["character"].as_str());
        return Map::from_iter([(k, v)]);
    }
    v.as_object().cloned().unwrap_or_default()
}

fn keep(store: &mut dyn MarksStore, key: &str, sale: Option<&Sale>) {
    let mut t = table(store);
    match sale {
        Some(s) => {
            t.insert(key.to_string(), s.to_json());
        }
        None => {
            t.remove(key);
        }
    }
    store.set(MARKS_PENDING_KEY, (!t.is_empty()).then(|| Value::Object(t).to_string()));
}

impl MarksBook {
    /// The kept sale of this account and character, if one waits.
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn kept(store: &dyn MarksStore, account: &str, character: Option<&str>) -> Option<Sale> {
        table(store).get(&slot(account, character)).and_then(Sale::of)
    }

    /// `pending`: a sale of this account's and character's waits to settle, or an ask is out.
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn pending(&self, store: &dyn MarksStore, account: Option<&str>, character: Option<&str>) -> bool {
        self.busy.is_some() || account.is_some_and(|a| Self::kept(store, a, character).is_some())
    }

    /// `refresh`'s answer: the balance and today's counts; a closed currency or a guest reads `open` false.
    pub fn balance_answered(&mut self, answer: &Value) {
        if answer.get("ok") == Some(&Value::Bool(true)) {
            self.open = Some(true);
            self.balance = answer.pointer("/data/balance").and_then(Value::as_i64);
            self.today = answer.pointer("/data/today").cloned().filter(|t| !t.is_null());
        } else if matches!(answer.get("error").and_then(Value::as_str), Some("marks-closed" | "marks-need-account")) {
            self.open = Some(false);
            self.balance = None;
        }
    }

    /// `sell(marks, credit, where)`: the sale kept, then asked (the sale to send), or the words why not.
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn sell(
        &mut self,
        store: &mut dyn MarksStore,
        marks: u64,
        account: Option<&str>,
        character: Option<&str>,
        at: Option<i64>,
        rid: String,
    ) -> Result<Sale, String> {
        if !(1..=MARKS_PER_DAY).contains(&marks) {
            return Err(dfo_net::account::account_refusal_text("bad-marks").into());
        }
        let Some(account) = account else { return Err(dfo_net::account::account_refusal_text("no-session").into()) };
        if self.busy.is_some() || Self::kept(store, account, character).is_some() {
            return Err(TEXT_KEPT.into());
        }
        let sale = Sale { rid, marks, account: account.into(), character: character.map(str::to_string), at };
        keep(store, &slot(account, character), Some(&sale));
        self.busy = Some(Busy { sale: sale.clone(), settle: false, tries: 1, again_at: None });
        Ok(sale)
    }

    /// `settle(credit)`: this account's and character's kept sale asked again under its own id (the sale to send).
    pub fn settle(
        &mut self,
        store: &mut dyn MarksStore,
        account: Option<&str>,
        character: Option<&str>,
    ) -> Option<Sale> {
        if self.busy.is_some() {
            return None;
        }
        let account = account?;
        let key = slot(account, character);
        let t = table(store);
        let raw = t.get(&key)?;
        let Some(sale) = Sale::of(raw) else {
            keep(store, &key, None);
            return None;
        };
        self.busy = Some(Busy { sale: sale.clone(), settle: true, tries: 1, again_at: None });
        Some(sale)
    }

    /// The service's answer to the sale `rid`: the credit (once, on its yes) and the words; a retryable failure waits
    /// for [`MarksBook::poll`] while tries remain, then the sale stays kept.
    pub fn answered(&mut self, store: &mut dyn MarksStore, rid: &str, answer: &Value, now: f64) -> Landed {
        let Some(b) = self.busy.as_mut().filter(|b| b.sale.rid == rid && b.again_at.is_none()) else {
            return Landed::default();
        };
        let key = slot(&b.sale.account, b.sale.character.as_deref());
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let error = answer.get("error").and_then(Value::as_str).unwrap_or("");
        if !ok && RETRY.contains(&error) && b.tries < MARKS_TRIES {
            b.again_at = Some(now + MARKS_RETRY_MS[(b.tries as usize - 1).min(MARKS_RETRY_MS.len() - 1)]);
            b.tries += 1;
            return Landed::default();
        }
        let b = self.busy.take().expect("held");
        if ok {
            keep(store, &key, None);
            if let Some(n) = answer.pointer("/data/balance").and_then(Value::as_i64) {
                self.balance = Some(n);
            }
            if let Some(n) = answer.pointer("/data/exchangedToday").and_then(Value::as_i64) {
                let mut t = self.today.take().filter(Value::is_object).unwrap_or_else(|| json!({}));
                t["exchanged"] = json!(n);
                self.today = Some(t);
            }
            let gold = answer.pointer("/data/gold").and_then(Value::as_u64).unwrap_or(b.sale.marks * GOLD_PER_MARK);
            let text = if b.settle {
                text_settled(b.sale.marks as f64, gold as f64)
            } else {
                text_sold(b.sale.marks as f64, gold as f64)
            };
            return Landed { credit: Some((gold, b.sale.at)), text: Some(text) };
        }
        if MARKS_FINAL.contains(&error) {
            // the service looked and said no: nothing burnt, nothing owed
            keep(store, &key, None);
            let text = (!b.settle).then(|| dfo_net::account::account_refusal_text(error).to_string());
            return Landed { credit: None, text };
        }
        // the line may be there: kept, asked again at the next settle
        Landed { credit: None, text: (!b.settle).then(|| TEXT_KEPT.to_string()) }
    }

    /// The sale to ask again now, under its own id, once its wait is over.
    pub fn poll(&mut self, now: f64) -> Option<Sale> {
        let b = self.busy.as_mut()?;
        if b.again_at.is_some_and(|t| now >= t) {
            b.again_at = None;
            return Some(b.sale.clone());
        }
        None
    }

    /// The session dropped with an ask out: the ask is let go (the sale stays kept, to settle under the same id).
    #[allow(dead_code, reason = "the bank window's Marks hook; pkg-panels wires the button")]
    pub fn dropped(&mut self) {
        self.busy = None;
    }
}

/// banking.js creditMarksSale: `gold` into the bank account of `region` in the save's `bankAccounts` (online, the
/// Empire's own account: goldRegion). The new total, None for no such account.
pub fn credit_sale(save: &mut Value, region: i64, gold: u64) -> Option<i64> {
    let accounts = save.get_mut("bankAccounts")?.as_array_mut()?;
    let r = dfo_economy::bank::gold_region(accounts.len(), region, true);
    let bank = accounts.get_mut(usize::try_from(r).ok()?)?;
    let total = bank.get("accountGold").and_then(Value::as_i64).unwrap_or(0) + gold as i64;
    bank["accountGold"] = json!(total);
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Store(std::collections::HashMap<String, String>);
    impl MarksStore for Store {
        fn get(&self, k: &str) -> Option<String> {
            self.0.get(k).cloned()
        }
        fn set(&mut self, k: &str, v: Option<String>) {
            match v {
                Some(v) => self.0.insert(k.into(), v),
                None => self.0.remove(k),
            };
        }
    }

    fn yes(gold: u64) -> Value {
        json!({ "ok": true, "data": { "gold": gold, "balance": 40 } })
    }

    #[test]
    fn a_sale_is_credited_once_on_the_services_yes() {
        let (mut s, mut b) = (Store::default(), MarksBook::default());
        let sale = b.sell(&mut s, 10, Some("acc"), Some("ch"), Some(17), "rid-0000001".into()).unwrap();
        assert!(MarksBook::kept(&s, "acc", Some("ch")).is_some(), "kept before it is asked");
        assert_eq!(b.sell(&mut s, 5, Some("acc"), Some("ch"), Some(17), "rid-0000002".into()), Err(TEXT_KEPT.into()));
        let l = b.answered(&mut s, &sale.rid, &yes(80), 0.0);
        assert_eq!(l.credit, Some((80, Some(17))));
        assert!(MarksBook::kept(&s, "acc", Some("ch")).is_none());
        // the same answer heard again pays nothing
        assert_eq!(b.answered(&mut s, &sale.rid, &yes(80), 0.0), Landed::default());
        assert!(b.settle(&mut s, Some("acc"), Some("ch")).is_none(), "nothing kept, nothing to settle");
        assert_eq!(b.balance, Some(40));
    }

    #[test]
    fn a_lost_answer_is_asked_again_with_its_id_and_resumes_after_a_drop() {
        let (mut s, mut b) = (Store::default(), MarksBook::default());
        let sale = b.sell(&mut s, 3, Some("acc"), None, Some(2), "rid-0000003".into()).unwrap();
        let off = json!({ "ok": false, "error": "offline" });
        assert_eq!(b.answered(&mut s, &sale.rid, &off, 0.0), Landed::default(), "retried, nothing said");
        assert!(b.poll(100.0).is_none(), "waits its turn");
        assert_eq!(b.poll(400.0).map(|x| x.rid), Some(sale.rid.clone()), "the same id");
        b.answered(&mut s, &sale.rid, &off, 400.0);
        assert_eq!(b.poll(2000.0).map(|x| x.rid), Some(sale.rid.clone()));
        let l = b.answered(&mut s, &sale.rid, &off, 2000.0);
        assert_eq!(l, Landed { credit: None, text: Some(TEXT_KEPT.into()) }, "tries spent: kept, never paid");
        // the session drops; a new book (the next visit) settles the kept sale under the same id
        let mut b = MarksBook::default();
        let again = b.settle(&mut s, Some("acc"), None).expect("kept");
        assert_eq!(again.rid, sale.rid);
        let l = b.answered(&mut s, &again.rid, &json!({ "ok": true, "data": { "gold": 24, "repeat": true } }), 0.0);
        assert_eq!(l.credit, Some((24, Some(2))), "the sale made once, paid once, at the bank it was made at");
        assert!(b.settle(&mut s, Some("acc"), None).is_none());
        // another account's kept sale is not this one's
        let _ = b.sell(&mut s, 1, Some("other"), None, None, "rid-0000004".into()).unwrap();
        b.dropped();
        assert!(b.settle(&mut s, Some("acc"), None).is_none());
        assert!(MarksBook::kept(&s, "other", None).is_some());
    }

    #[test]
    fn a_final_refusal_lets_the_sale_go_unpaid() {
        let (mut s, mut b) = (Store::default(), MarksBook::default());
        let sale = b.sell(&mut s, 3, Some("acc"), None, None, "rid-0000005".into()).unwrap();
        let l = b.answered(&mut s, &sale.rid, &json!({ "ok": false, "error": "marks-short" }), 0.0);
        assert!(l.credit.is_none() && l.text.is_some());
        assert!(MarksBook::kept(&s, "acc", None).is_none());
        assert!(b.sell(&mut s, 0, Some("acc"), None, None, "r".into()).is_err(), "no Marks is no sale");
    }

    #[test]
    fn a_credit_lands_in_the_sales_bank() {
        let mut save = json!({ "bankAccounts": [{ "accountGold": 5 }, { "accountGold": 0 }, { "accountGold": 1 }] });
        let t = credit_sale(&mut save, 2, 24);
        assert!(t.is_some());
    }
}
