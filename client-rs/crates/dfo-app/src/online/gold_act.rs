//! A realm character's gold acts at the card tables (src/systems/realmSaves.js realmGoldAct over the home's lease,
//! net/card/cardStakes.js createCardStakes): the purse checkpointed, the home's lease lent for one act, the account
//! service asked (`/v1/cards/stake`, `/v1/cards/cashout`) with `{id, lease, seq}`, the purse's hold kept or given back,
//! the lease handed back at the record's new sequence, and the purse checkpointed again.
//!
//! The service decides every stake and every payout; the client only holds the gold out while it asks.

use std::collections::VecDeque;

use dfo_arena::card::stakes::{CardStakesBook, ClaimAsk, ClaimRound, StakeAsk, StakeEffect};
use serde_json::{json, Value};

/// One gold act waiting for the home's lease.
#[derive(Clone, Debug)]
pub enum GoldAct {
    Stake(StakeAsk),
    Claim(ClaimAsk),
}

impl GoldAct {
    /// The account route and the call's body, `realm` added.
    pub fn call(&self, realm: &Value) -> Option<dfo_net::account_routes::Ask> {
        let (body, route): (&Value, fn(&Value) -> _) = match self {
            GoldAct::Stake(a) => (&a.call, dfo_net::account_routes::account_cards_stake),
            GoldAct::Claim(a) => (&a.call, dfo_net::account_routes::account_cards_cashout),
        };
        let mut b = body.clone();
        b["realm"] = realm.clone();
        route(&b).ok()
    }
}

/// The purse as it stood before a hold (payUndoable's undo): its coins, its letters and the account's gold.
#[derive(Clone, Debug)]
pub struct Undo {
    gold: Value,
    items: Value,
    account: Option<(usize, Value)>,
}

/// The gold acts and the card stakes book.
#[derive(Default)]
pub struct GoldActs {
    /// The device's stakes and receipts (cardStakes.js's book).
    // shortcut: kept for this run only (the JS keeps them in the device's store); persist them with the save's spoils.
    pub book: CardStakesBook,
    queue: VecDeque<GoldAct>,
    /// The act under the lend out: its lend number, the act, and the hold to give back.
    pub out: Option<(Option<i64>, GoldAct, Option<Undo>)>,
    /// Each stake's outcome, for the card table host: `{ok, stake, id}` or `{ok: false, error, unknown}`.
    pub stakes_done: Vec<Value>,
    pub said: Vec<String>,
    round: ClaimRound,
}

impl GoldActs {
    /// cardStakes.stake: the stake kept and queued, or refused at once (into `stakes_done`).
    pub fn stake(&mut self, p: &Value, character: Option<&str>, region: f64, now: f64) {
        let mut rand = || super::driver::rand01();
        match self.book.stake_begin(p, character.is_some(), character, region, now, &mut rand) {
            Ok(a) => self.queue.push_back(GoldAct::Stake(a)),
            Err(r) => self.stakes_done.push(r),
        }
    }

    /// cardStakes.receive: a cash-out the relay handed over kept; its stake id for the `ack`. A claim round follows.
    pub fn receive(&mut self, receipt: &Value, region: f64, character: Option<&str>) -> Option<String> {
        let j = self.book.receive(receipt, region)?;
        self.claim(character);
        Some(j)
    }

    /// cardStakes.claim: every kept receipt of this character's queued, once a round.
    pub fn claim(&mut self, character: Option<&str>) {
        while let Some(a) = self.book.claim_next(&mut self.round, character.is_some(), character) {
            self.queue.push_back(GoldAct::Claim(a));
        }
        self.round = ClaimRound::default();
    }

    /// The next act to lend for, when none is out.
    pub fn next(&mut self) -> Option<GoldAct> {
        if self.out.is_some() {
            return None;
        }
        self.queue.pop_front()
    }

    /// The act's answer `r` (realmGoldAct's: `unknown` for none heard): the book told, the hold kept or given back, the
    /// purse moved as the book says. Answers whether the purse is to be checkpointed (`!unknown`).
    pub fn answered(&mut self, act: GoldAct, undo: Option<Undo>, r: &Value, save: &mut Value, now: f64) -> bool {
        let ok = r["ok"] == json!(true);
        let unknown = r["unknown"] == json!(true);
        if !ok && !unknown {
            if let Some(u) = undo {
                give_back(save, u);
            }
        }
        let effects = match &act {
            GoldAct::Stake(a) if a.first => {
                let (out, fx) = self.book.stake_answered(a, r, now);
                self.stakes_done.push(out);
                fx
            }
            GoldAct::Stake(a) => self.book.recover_answered(a, r, now),
            GoldAct::Claim(a) => self.book.claim_answered(a, r),
        };
        for e in effects {
            match e {
                StakeEffect::Pay { reg, n } => {
                    let _ = pay(save, reg.as_f64().unwrap_or(0.0), n.as_f64().unwrap_or(0.0));
                }
                StakeEffect::Bank { reg, n } => bank(save, reg.as_f64().unwrap_or(0.0), n.as_f64().unwrap_or(0.0)),
                StakeEffect::Say { text } => self.said.push(text),
            }
        }
        !unknown
    }
}

/// realmWallet's account: the save's bank account its gold moves in (goldRegion online: the Empire's).
fn account_of(save: &Value, region: f64) -> Option<usize> {
    let n = save["bankAccounts"].as_array()?.len();
    let r = dfo_economy::bank::gold_region(n, region as i64, true);
    usize::try_from(r).ok().filter(|i| *i < n)
}

/// realmWallet.gold: the purse, its letters and the account's gold.
pub fn purse(save: &Value, region: f64) -> f64 {
    let acct = account_of(save, region).map_or(0.0, |i| save["bankAccounts"][i]["accountGold"].as_f64().unwrap_or(0.0));
    dfo_rulesd::systems::act_place::total_gold_amount(save) + acct.max(0.0)
}

/// payUndoable: the purse and its letters first, the account for the rest; the undo restores exactly what it took.
pub fn pay(save: &mut Value, region: f64, n: f64) -> Undo {
    let acct = account_of(save, region);
    let undo = Undo {
        gold: save["goldPieces"].clone(),
        items: save["items"].clone(),
        account: acct.map(|i| (i, save["bankAccounts"][i]["accountGold"].clone())),
    };
    let owed = dfo_rulesd::systems::act_place::deduct_gold(save, n);
    if let (Some(i), true) = (acct, owed > 0.0) {
        let g = save["bankAccounts"][i]["accountGold"].as_f64().unwrap_or(0.0);
        save["bankAccounts"][i]["accountGold"] = json!(g - owed);
    }
    undo
}

fn give_back(save: &mut Value, u: Undo) {
    (save["goldPieces"], save["items"]) = (u.gold, u.items);
    if let Some((i, g)) = u.account {
        save["bankAccounts"][i]["accountGold"] = g;
    }
}

/// realmWallet.bank: into the region's account, the purse where there is none.
fn bank(save: &mut Value, region: f64, n: f64) {
    match account_of(save, region) {
        Some(i) => {
            let g = save["bankAccounts"][i]["accountGold"].as_f64().unwrap_or(0.0);
            save["bankAccounts"][i]["accountGold"] = json!(g + n);
        }
        None => {
            let g = save["goldPieces"].as_f64().unwrap_or(0.0);
            save["goldPieces"] = json!(g + n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> Value {
        json!({ "goldPieces": 50, "items": [], "bankAccounts": [{ "accountGold": 100 }] })
    }

    #[test]
    fn a_hold_takes_the_purse_then_the_account_and_comes_back_whole() {
        let mut s = save();
        assert_eq!(purse(&s, 0.0), 150.0);
        let u = pay(&mut s, 0.0, 70.0);
        assert_eq!((s["goldPieces"].as_f64(), s["bankAccounts"][0]["accountGold"].as_f64()), (Some(0.0), Some(80.0)));
        give_back(&mut s, u);
        assert_eq!(s, save());
    }

    #[test]
    fn a_refused_stake_gives_the_hold_back_and_is_told() {
        let mut g = GoldActs::default();
        g.stake(&json!({ "room": "r", "table": 1, "bb": 2, "amount": 40 }), Some("c1"), 0.0, 0.0);
        let act = g.next().expect("queued");
        let mut s = save();
        let u = pay(&mut s, 0.0, 40.0);
        let checkpoint = g.answered(act, Some(u), &json!({ "ok": false, "error": "cards-table" }), &mut s, 1.0);
        assert!(checkpoint);
        assert_eq!(s, save());
        assert_eq!(g.stakes_done[0]["ok"], false);
        assert!(g.book.stakes.is_empty(), "a refusal holds nothing");
    }

    #[test]
    fn a_taken_stake_keeps_its_order() {
        let mut g = GoldActs::default();
        g.stake(&json!({ "room": "r", "table": 1, "bb": 2, "amount": 40 }), Some("c1"), 0.0, 0.0);
        let act = g.next().unwrap();
        let mut s = save();
        let r = json!({ "ok": true, "data": { "stake": "ORDER", "id": "s1" } });
        g.answered(act, None, &r, &mut s, 1.0);
        assert_eq!(g.stakes_done[0], json!({ "ok": true, "stake": "ORDER", "id": "s1" }));
        assert_eq!(g.book.stakes[0]["order"], "ORDER");
    }
}
