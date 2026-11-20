//! The bank window's rules against the real BankWindow: conformance/fixtures/scenerules/ui_bank.json.

mod common;

use common::{check, f};
use dfo_economy::bank::{Account, TransactionType};
use dfo_scenerules::ui::top::bank_window::{
    bank_button, bank_commit, bank_enabled, offer_house, one_house_offer, popup_yes, BankCommit, BankPress, BankSeen,
    Field, HouseOffer, HouseOfferStep, MarksSeen,
};
use serde_json::{json, Value};

fn field(v: &Value) -> Field {
    match v.as_str() {
        Some("marks") => Field::Marks,
        Some(s) => Field::Bank(TransactionType::ALL.into_iter().find(|t| t.as_str() == s).unwrap()),
        None => Field::Bank(TransactionType::None),
    }
}

fn lines(v: &Value) -> Option<Vec<String>> {
    v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect())
}

fn offers(v: &Value) -> Vec<HouseOffer> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|o| HouseOffer { price: o["price"].as_f64().unwrap_or(0.0), crossed: lines(&o["crossed"]) })
        .collect()
}

#[test]
fn ui_bank_matches_js() {
    check("ui_bank.json", 120, |name, a| match name {
        "press" => {
            let x = &a[1];
            let accounts: Vec<Account> = x["accounts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| Account {
                    region_index: f(&r["regionIndex"]),
                    account_gold: f(&r["accountGold"]),
                    loan_total: f(&r["loanTotal"]),
                    loan_due_date: f(&r["loanDueDate"]),
                    has_defaulted: r["hasDefaulted"].as_bool().unwrap(),
                })
                .collect();
            let m = &x["marks"];
            let s = BankSeen {
                accounts: &accounts,
                region: f(&x["region"]) as i64,
                online: false,
                field: field(&x["field"]),
                boxed: x["boxed"] == json!(true),
                marks: m.is_object().then(|| MarksSeen {
                    open: m["open"].as_bool().unwrap(),
                    balance: f(&m["balance"]),
                    pending: m["pending"].as_bool().unwrap(),
                }),
                online_home_lines: lines(&x["onlineHome"]),
                houses_full: x["full"] == json!(true),
                houses_for_sale: x["forSale"].as_f64().unwrap_or(0.0),
                owns_ship: x["ownsShip"] == json!(true),
                is_port_town: x["port"] == json!(true),
                owned_ship: x["ship"].as_f64().unwrap_or(-1.0),
                crossed_ship: lines(&x["crossedShip"]),
            };
            let b = a[0].as_str().unwrap();
            let out = match bank_button(b, &s) {
                BankPress::Nothing => Value::Null,
                BankPress::Open(Field::Bank(t)) => json!({ "field": t.as_str() }),
                BankPress::Open(Field::Marks) => json!({ "field": "marks" }),
                BankPress::Popup(r, amount) => json!({ "popup": r, "amount": amount, "yes": popup_yes(r).is_some() }),
                BankPress::Lines(l) => json!({ "lines": l }),
                BankPress::OpenHousePurchase => json!({ "open": "house" }),
                BankPress::OpenShipPurchase => json!({ "open": "ship" }),
                BankPress::OfferHouses => match offer_house(&[], 0) {
                    HouseOfferStep::Silent => Value::Null,
                    other => panic!("{other:?}"),
                },
                BankPress::EmpireRefusal { .. } => panic!("offline"),
            };
            json!([bank_enabled(b, &s), out])
        }
        "commit" => {
            let out = match bank_commit(field(&a[0]), a[1].as_str().unwrap()) {
                BankCommit::Nothing => Value::Null,
                BankCommit::SellMarks(n) => json!({ "marks": n }),
                BankCommit::Act(..) => json!({ "acted": true }),
            };
            json!(["None", out])
        }
        "offerHouse" => match offer_house(&offers(&a[0]), f(&a[1]) as usize) {
            HouseOfferStep::Offer { price, of, .. } => json!({ "offer": price, "of": of.is_some(), "yes": true }),
            HouseOfferStep::Crossed(l) => json!({ "lines": l }),
            HouseOfferStep::Silent => Value::Null,
        },
        "oneHouse" => json!(one_house_offer(lines(&a[0]), a[1].as_bool().unwrap(), a[2].as_bool().unwrap(), f(&a[3]))
            .into_iter()
            .map(|o| match o.crossed {
                Some(c) => json!({ "crossed": c }),
                None => json!({ "price": o.price, "crossed": null }),
            })
            .collect::<Vec<_>>()),
        _ => panic!("unknown case {name}"),
    });
}
