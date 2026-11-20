//! The bank's rules held to `src/systems/banking.js` and `src/systems/bankActs.js` (`conformance/economy/bank.mjs`). The
//! fixtures write account and house tables compactly (a blank row as 0) and a call's changes as a diff.

mod common;
use common::{check, f, num};

use dfo_economy::bank::*;
use dfo_items::TemplateBook;
use serde_json::{json, Map, Value};

// ── the compact tables ──

fn int(v: &Value) -> i64 {
    f(v) as i64
}

fn dec_accounts(v: &Value) -> Vec<Account> {
    let rows = v.as_array().expect("accounts");
    rows.iter()
        .enumerate()
        .map(|(i, r)| match r.as_array() {
            None => blank_account(i),
            Some(a) => Account {
                region_index: i as f64,
                account_gold: f(&a[0]),
                loan_total: f(&a[1]),
                loan_due_date: f(&a[2]),
                has_defaulted: f(&a[3]) != 0.0,
            },
        })
        .collect()
}
fn zero(x: f64) -> bool {
    x == 0.0 && x.is_sign_positive()
}
// `tagged` writes a row as the fixture does; `false` as JSON.stringify sees it (NaN null, -0 0), which the diff uses
fn enc_account(i: usize, a: &Account, tagged: bool) -> Value {
    assert_eq!(a.region_index, i as f64, "account {i} keeps its region");
    if zero(a.account_gold) && zero(a.loan_total) && zero(a.loan_due_date) && !a.has_defaulted {
        return json!(0);
    }
    let n = |x: f64| if tagged { num(x) } else { plain(x) };
    json!([n(a.account_gold), n(a.loan_total), n(a.loan_due_date), u8::from(a.has_defaulted)])
}
fn plain(x: f64) -> Value {
    if x.is_finite() {
        json!(x + 0.0)
    } else {
        Value::Null
    }
}
fn enc_accounts(acc: &[Account], tagged: bool) -> Vec<Value> {
    acc.iter().enumerate().map(|(i, a)| enc_account(i, a, tagged)).collect()
}
fn diff_rows(before: &[Value], after: &[Value], after_tagged: &[Value]) -> Value {
    let rows: Vec<Value> = after
        .iter()
        .enumerate()
        .filter(|(i, row)| before.get(*i) != Some(row))
        .map(|(i, _)| json!([i, after_tagged[i]]))
        .collect();
    json!([after.len(), rows])
}
fn acc_diff(before: &[Account], after: &[Account]) -> Value {
    diff_rows(&enc_accounts(before, false), &enc_accounts(after, false), &enc_accounts(after, true))
}

fn dec_house(i: usize, v: &Value) -> House {
    if !v.is_object() {
        return blank_house(i);
    }
    House {
        region_index: f(&v["regionIndex"]),
        location: v["location"].as_str().unwrap_or("").to_string(),
        map_id: f(&v["mapId"]),
        building_key: f(&v["buildingKey"]),
        layout: v.get("layout").and_then(Value::as_str).map(String::from),
        crossed: v.get("crossed") == Some(&Value::Bool(true)),
        more: v.get("more").and_then(Value::as_array).map_or(vec![], |m| m.iter().map(|d| dec_house(i, d)).collect()),
    }
}
fn dec_houses(v: &Value) -> Vec<House> {
    v.as_array().expect("houses").iter().enumerate().map(|(i, h)| dec_house(i, h)).collect()
}
fn house_value(h: &House, tagged: bool) -> Value {
    let n = |x: f64| if tagged { num(x) } else { plain(x) };
    let mut m = Map::new();
    m.insert("regionIndex".into(), n(h.region_index));
    m.insert("location".into(), json!(h.location));
    m.insert("mapId".into(), n(h.map_id));
    m.insert("buildingKey".into(), n(h.building_key));
    if let Some(l) = &h.layout {
        m.insert("layout".into(), json!(l));
    }
    if h.crossed {
        m.insert("crossed".into(), json!(true));
    }
    if !h.more.is_empty() {
        m.insert("more".into(), Value::Array(h.more.iter().map(|d| house_value(d, tagged)).collect()));
    }
    Value::Object(m)
}
fn enc_houses(hs: &[House], tagged: bool) -> Vec<Value> {
    hs.iter()
        .enumerate()
        .map(|(i, h)| {
            let blank = h.region_index == i as f64
                && h.location.is_empty()
                && zero(h.map_id)
                && zero(h.building_key)
                && h.layout.is_none()
                && !h.crossed
                && h.more.is_empty();
            if blank {
                json!(0)
            } else {
                house_value(h, tagged)
            }
        })
        .collect()
}
fn house_diff(before: &[House], after: &[House]) -> Value {
    // JSON.stringify compares key order too: the JS keeps a deed's keys in the order it made them, which the plain
    // form rebuilds, so a row equal in value is equal in text
    diff_rows(&enc_houses(before, false), &enc_houses(after, false), &enc_houses(after, true))
}
fn ref_of(v: &Value) -> Option<DeedRef> {
    let a = v.as_array()?;
    Some(DeedRef { region: int(&a[0]) as usize, at: int(&a[1]) as usize })
}
fn ref_value(d: Option<DeedRef>) -> Value {
    d.map_or(Value::Null, |d| json!([d.region, d.at]))
}

// ── the purse: src/systems/court.js over a character's coins, letters and wagon ──

struct FakePurse {
    coins: f64,
    letters: Vec<f64>,
    wagon: Option<f64>,
    weight: f64,
    max: f64,
}

impl FakePurse {
    fn of(v: &Value) -> Self {
        FakePurse {
            coins: f(&v["coins"]),
            letters: v["letters"].as_array().unwrap().iter().map(f).collect(),
            wagon: if v["wagon"].is_null() { None } else { Some(f(&v["wagon"])) },
            weight: f(&v["weight"]),
            max: f(&v["max"]),
        }
    }
    fn state(&self) -> Value {
        json!([num(self.coins), self.letters.iter().map(|&x| num(x)).collect::<Vec<_>>(), self.wagon.map(num)])
    }
}

impl Purse for FakePurse {
    fn gold(&self) -> f64 {
        self.coins
    }
    fn total_gold(&self) -> f64 {
        self.coins + self.letters.iter().sum::<f64>()
    }
    #[allow(clippy::neg_cmp_op_on_partial_ord)] // src/systems/court.js: a NaN price takes nothing
    fn deduct_gold(&mut self, amount: f64) -> f64 {
        if !(amount > 0.0) {
            return 0.0;
        }
        let purse = self.coins;
        if amount <= purse {
            self.coins = purse - amount;
            return 0.0;
        }
        let mut owed = amount;
        while let Some(&v) = self.letters.first() {
            if owed < v {
                self.letters[0] -= owed;
                owed = 0.0;
                break;
            }
            owed -= v;
            self.letters.remove(0);
        }
        if owed > 0.0 {
            if owed <= purse {
                self.coins = purse - owed;
                return 0.0;
            }
            owed -= purse;
            self.coins = 0.0;
            return owed;
        }
        0.0
    }
    fn add_gold(&mut self, n: f64) {
        self.coins += n;
    }
    fn wagon_gold(&self) -> f64 {
        self.wagon.unwrap_or(0.0)
    }
    fn take_wagon_gold(&mut self, n: f64) {
        if let Some(w) = self.wagon {
            let left = w - n;
            self.wagon = if left < 1.0 { None } else { Some(left) };
        }
    }
    fn has_letter(&self) -> bool {
        !self.letters.is_empty()
    }
    fn take_letter(&mut self) -> Option<f64> {
        (!self.letters.is_empty()).then(|| self.letters.remove(0))
    }
    fn add_letter(&mut self, amount: f64) {
        self.letters.insert(0, amount);
    }
    fn carried_weight_kg(&self) -> f64 {
        self.weight
    }
    fn max_encumbrance_kg(&self) -> f64 {
        self.max
    }
}

/// A transaction on copies: its answer (or the throw), the accounts' diff and the purse after.
fn run(
    acc: &[Account],
    p: &Value,
    op: impl FnOnce(&mut Vec<Account>, &mut FakePurse) -> Result<Value, BadRegion>,
) -> Value {
    let mut a = acc.to_vec();
    let mut purse = FakePurse::of(p);
    let mut out = match op(&mut a, &mut purse) {
        Ok(v) => json!({ "ret": v }),
        Err(BadRegion) => json!({ "threw": true }),
    };
    out["acc"] = acc_diff(acc, &a);
    out["purse"] = purse.state();
    out
}

// ── answers as the JS writes them ──

fn refusal(result: i32, region: Option<i64>, lines: &[String]) -> Value {
    let mut m = json!({ "kind": "refuse", "result": result });
    if let Some(r) = region {
        m["empireRegion"] = json!(r);
    }
    if !lines.is_empty() {
        m["lines"] = json!(lines);
    }
    m
}
fn decision(d: Decision) -> Value {
    match d {
        Decision::Refuse { result, empire_region, lines } => refusal(result, empire_region, &lines),
        Decision::Input(t) => json!({ "kind": "input", "transactionType": t.as_str() }),
        Decision::Pick => json!({ "kind": "pick" }),
    }
}
fn coords(c: Option<(f64, f64)>) -> Value {
    c.map_or(Value::Null, |(x, y)| json!({ "x": x, "y": y }))
}
fn lines<S: AsRef<str>>(xs: &[S]) -> Value {
    json!(xs.iter().map(|s| s.as_ref()).collect::<Vec<_>>())
}
fn opt_lines(x: Option<[&str; 2]>) -> Value {
    x.map_or(Value::Null, |l| json!(l))
}
fn status_rows(rows: Vec<StatusRow>) -> Value {
    Value::Array(
        rows.into_iter()
            .map(|r| match r {
                StatusRow::Cells { highlight, cells } => json!({
                    "center": false,
                    "highlight": highlight,
                    "cells": cells.into_iter().map(|(x, text)| json!({ "x": x, "text": text })).collect::<Vec<_>>(),
                }),
                StatusRow::Text(text) => json!({ "text": text, "center": false }),
            })
            .collect(),
    )
}
fn ship_value(p: &ShipHolder) -> Value {
    let mut m = Map::new();
    if let Some(s) = p.owned_ship {
        m.insert("ownedShip".into(), num(s));
    }
    if let Some(s) = p.lent_ship {
        m.insert("lentShip".into(), num(s));
    }
    if p.ship_crossed {
        m.insert("shipCrossed".into(), json!(true));
    }
    if let Some(l) = &p.boat_cabin_link {
        m.insert("boatCabinLink".into(), l.clone());
    }
    Value::Object(m)
}
fn ship_of(v: &Value) -> ShipHolder {
    ShipHolder {
        owned_ship: v.get("ownedShip").filter(|x| !x.is_null()).map(f),
        lent_ship: v.get("lentShip").filter(|x| !x.is_null()).map(f),
        ship_crossed: v.get("shipCrossed") == Some(&Value::Bool(true)),
        boat_cabin_link: v.get("boatCabinLink").cloned(),
    }
}
fn type_of(v: &Value) -> TransactionType {
    TransactionType::from_name(v.as_str().unwrap()).unwrap()
}
fn region_of(ix: usize, names: &Value) -> String {
    let n = names.as_array().unwrap();
    n[ix % n.len()].as_str().unwrap().to_string()
}

fn constants() -> Value {
    let results: Map<String, Value> = tr::ALL.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    json!({
        "TRANSACTION_RESULT": results,
        "TRANSACTION_TYPE": TransactionType::ALL.iter().map(|t| t.as_str()).collect::<Vec<_>>(),
        "SHIP_TYPES": { "None": SHIP_NONE, "Small": SHIP_SMALL, "Large": SHIP_LARGE },
        "SHIP_PRICES": SHIP_PRICES,
        "SHIP_MODEL_IDS": SHIP_MODEL_IDS,
        "SHIP_CAMERA_DIST": SHIP_CAMERA_DIST,
        "SHIP_COORDS": SHIP_COORDS.iter().map(|&c| coords(Some(c))).collect::<Vec<_>>(),
        "SHIP_INTERIOR_MAP_IDS": SHIP_INTERIOR_MAP_IDS,
        "DEED_SELL_MULT": DEED_SELL_MULT,
        "HOUSE_PRICE_MULT": HOUSE_PRICE_MULT,
        "LOAN_REPAY_MINUTES": LOAN_REPAY_MINUTES,
        "LOAN_MAX_PER_LEVEL": LOAN_MAX_PER_LEVEL,
        "LOC_COMMISSION": LOC_COMMISSION,
        "LOC_MINIMUM": LOC_MINIMUM,
        "LOAN_MINIMUM": LOAN_MINIMUM,
        "MINUTES_PER_MONTH": MINUTES_PER_MONTH,
        "LOAN_REMINDER_MONTHS": LOAN_REMINDER_MONTHS,
        "BANK_REGION_COUNT": BANK_REGION_COUNT,
        "HOUSES_PER_REGION": HOUSES_PER_REGION,
        "MAX_HOUSES_FOR_SALE": MAX_HOUSES_FOR_SALE,
        "EMPIRE_ACCOUNT_REGION": EMPIRE_ACCOUNT_REGION,
        "EMPIRE_LOAN_DIVISOR": EMPIRE_LOAN_DIVISOR,
        "LOAN_AMNESTY": LOAN_AMNESTY,
        "LOAN_DEFAULT_CRIME": CRIME_LOAN_DEFAULT,
        "CROSSED_DEED_LINES": CROSSED_DEED_LINES,
        "BANKING_STATUS_COLUMNS": BANKING_STATUS_COLUMNS,
        "BANKING_STATUS_HEADERS": BANKING_STATUS_HEADERS,
        "NO_ACCOUNT_TEXT": NO_ACCOUNT_TEXT,
        "housesFullText": houses_full_text(),
    })
}

fn arr<T: serde::Serialize>(x: T) -> Value {
    serde_json::to_value(x).unwrap()
}

fn opt_num(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn txn(a: &[Value]) -> Value {
    let acc = dec_accounts(&a[0]);
    let p = &a[1];
    let r = int(&a[2]);
    let amount = f(&a[3]);
    let online = a[4].as_bool().unwrap();
    let (level, now, owed, cap, last) = (f(&a[5]), f(&a[6]), opt_num(&a[7]), f(&a[8]), f(&a[9]));
    let n = |x: f64| num(x);
    let (reminders, overdue) = check_overdue_loans(&acc, last, now);
    json!({
        "depositGold": run(&acc, p, |a, pu| deposit_gold(a, r, amount, pu, online).map(|x| json!(x))),
        "withdrawGold": run(&acc, p, |a, pu| withdraw_gold(a, r, amount, pu, online).map(|x| json!(x))),
        "depositAllLetters": run(&acc, p, |a, pu| deposit_all_letters(a, r, pu, online).map(|x| json!(x))),
        "withdrawLetter": run(&acc, p, |a, pu| withdraw_letter(a, r, amount, pu, online).map(|x| json!(x))),
        "repayLoan": arr([false, true].map(|only| run(&acc, p, |a, pu| {
            repay_loan(a, r, amount, pu, only, online).map(|(res, am)| json!({ "result": res, "amount": n(am) }))
        }))),
        "borrowLoan": run(&acc, p, |a, _| borrow_loan(a, r, amount, level, now, online, None).map(|x| json!(x))),
        "settleOverdueLoan": run(&acc, p, |a, pu| settle_overdue_loan(a, r, pu, online).map(|s| match s {
            Settled::Settled => json!({ "kind": "settled" }),
            Settled::AlreadyDefaulted => json!({ "kind": "alreadyDefaulted" }),
            Settled::Defaulted => json!({ "kind": "defaulted", "crime": CRIME_LOAN_DEFAULT }),
        })),
        "drawEmpireAccounts": run(&acc, p, |a, _| draw_empire_accounts(a, r, owed, online).map(n)),
        "garnishDeposit": run(&acc, p, |a, _| garnish_deposit(a, r, amount).map(n)),
        "callInEmpireDebt": run(&acc, p, |a, pu| {
            let c = call_in_empire_debt(a, pu, cap, now, online);
            Ok(json!({ "called": n(c.called), "paid": n(c.paid), "owed": n(c.owed), "unpaid": c.unpaid }))
        }),
        "checkOverdueLoans": overdue_value(reminders, overdue),
    })
}
fn overdue_value(reminders: Vec<LoanReminder>, overdue: Vec<usize>) -> Value {
    json!({
        "reminders": reminders.iter().map(|r| json!({ "regionIndex": r.region_index, "owed": num(r.owed), "months": num(r.months) })).collect::<Vec<_>>(),
        "overdue": overdue,
    })
}

fn account_reads(a: &[Value]) -> Value {
    let acc = dec_accounts(&a[0]);
    let rows: Vec<Value> = a[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| {
            let (r, g, flag) = (int(&q[0]), f(&q[1]), q[2].as_bool().unwrap());
            let t = |x: Result<f64, BadRegion>| x.map_or(json!("#throw"), num);
            let mut d = acc.clone();
            set_defaulted(&mut d, r, flag);
            json!({
                "totals": [t(account_total(&acc, r)), t(loaned_total(&acc, r)), t(loan_due_date(&acc, r))],
                "loan": [has_loan(&acc, r), has_defaulted(&acc, r)],
                "setDefaulted": acc_diff(&acc, &d),
                "marks": arr([false, true].map(|online| {
                    let mut a2 = acc.clone();
                    let ret = t(credit_marks_sale(&mut a2, r, g, online));
                    json!([ret, acc_diff(&acc, &a2)])
                })),
                "borrowDecision": arr([false, true].map(|online| decision(borrow_decision(&acc, r, online)))),
            })
        })
        .collect();
    json!({
        "rows": rows,
        "bankedGold": num(banked_gold(&acc)),
        "empireLoanRegion": empire_loan_region(&acc),
        "empireRefusal": empire_refusal(&acc).map_or(Value::Null, |(result, r)| json!({ "result": result, "empireRegion": r })),
        "empireDefaultOwed": num(empire_default_owed(&acc)),
    })
}

fn loose_save(a: &[Value]) -> Value {
    let snap = &a[0];
    let mut s1 = snap.clone();
    let fold =
        fold_empire_accounts(&mut s1).map_or(Value::Null, |(g, b)| json!({ "gold": num(g), "branches": num(b) }));
    let mut s2 = snap.clone();
    let forgive =
        forgive_loans(&mut s2).map_or(Value::Null, |(f, d)| json!({ "forgiven": num(f), "defaulted": num(d) }));
    json!({ "fold": { "ret": fold, "snap": s1 }, "forgive": { "ret": forgive, "snap": s2 } })
}

#[test]
fn bank() {
    let book = TemplateBook::embedded(false);
    check("bank.json", 450, |name, a| match name {
        "const" => constants(),
        "ship" => {
            let s = f(&a[0]);
            json!([
                num(ship_price(s)),
                num(ship_sell_price(s)),
                num(ship_model_id(s)),
                num(ship_camera_dist(s)),
                cabin_row(s)
            ])
        }
        "house" => json!([num(house_price(f(&a[0]))), num(house_sell_price(f(&a[0])))]),
        "calculateMaxBankLoan" => {
            let half = |l: f64| if l > 50.0 { None } else { Some(l * 1000.0) };
            let ov: MaxLoanOverride = if a[2].as_bool().unwrap() { Some(&half) } else { None };
            num(calculate_max_bank_loan(f(&a[0]), a[1].as_bool().unwrap(), ov))
        }
        "calculateBankLoanRepayment" => num(calculate_bank_loan_repayment(f(&a[0]))),
        "createBankAccounts" => json!(enc_accounts(&create_bank_accounts(int(&a[0]) as usize), true)),
        "padAccounts" => {
            let before = dec_accounts(&a[0]);
            let mut after = before.clone();
            pad_accounts(&mut after);
            acc_diff(&before, &after)
        }
        "createHouses" => json!(enc_houses(&create_houses(int(&a[0]) as usize), true)),
        "padHouses" => {
            let before = dec_houses(&a[0]);
            let mut after = before.clone();
            pad_houses(&mut after);
            house_diff(&before, &after)
        }
        "goldRegion" => {
            let (n, r) = (int(&a[0]) as usize, int(&a[1]));
            json!([validate_region(n, r), gold_region(n, r, false), gold_region(n, r, true)])
        }
        "accountReads" => account_reads(a),
        "empireLines" => {
            let g = f(&a[0]);
            json!({
                "account": empire_account_lines(g),
                "draw": empire_draw_lines(g, ""),
                "drawIn": empire_draw_lines(g, "Wayrest"),
                "garnish": empire_garnish_lines(g),
                "amnesty": loan_amnesty_lines(Some(g)),
                "callIn": arr([0.0, 5.0, 1_234_567.0].map(|o| empire_call_in_lines(g, o))),
            })
        }
        "loanAmnestyLines" => json!(loan_amnesty_lines(None)),
        "empireRefusalLines" => json!(empire_refusal_lines(int(&a[0]) as i32, a[1].as_str().unwrap())),
        "looseSave" => loose_save(a),
        "txn" => txn(a),
        "reminders" => {
            let acc = dec_accounts(&a[0]);
            Value::Array(
                a[1].as_array()
                    .unwrap()
                    .iter()
                    .map(|t| {
                        let (rem, over) = check_overdue_loans(&acc, f(t) - 21600.0, f(t));
                        overdue_value(rem, over)
                    })
                    .collect(),
            )
        }
        "letterOfCredit" => letter_of_credit(&book, f(&a[0])).to_value(),
        "toggleTransactionInput" => {
            let types: Vec<TransactionType> = a[0].as_array().unwrap().iter().map(type_of).collect();
            json!(types
                .iter()
                .map(|&c| types.iter().map(|&n| toggle_transaction_input(c, n).as_str()).collect::<Vec<_>>())
                .collect::<Vec<_>>())
        }
        "bankButtonEnabled" => {
            let acc = dec_accounts(&a[0]);
            let r = int(&a[1]);
            let mut out = vec![];
            for repay in [true, false] {
                for t in [TransactionType::None, TransactionType::BorrowingLoan] {
                    out.push(bank_button_enabled(repay, t, Some(&acc), r));
                }
                out.push(bank_button_enabled(repay, TransactionType::None, None, r));
            }
            json!(out)
        }
        "parseTransactionAmount" => parse_transaction_amount(a[0].as_str()).map_or(Value::Null, num),
        "buyHouseDecision" => decision(buy_house_decision(a[0].as_bool().unwrap(), f(&a[1]))),
        "buyShipDecision" => decision(buy_ship_decision(a[0].as_bool().unwrap(), a[1].as_bool().unwrap())),
        "sellDecision" => match sell_decision(a[0] == "ship", a[1].as_bool().unwrap(), f(&a[2])) {
            None => json!({ "kind": "ignore" }),
            Some((result, price)) => json!({ "kind": "offer", "result": result, "price": num(price) }),
        },
        "shortenName" => {
            let n = a[0].as_str();
            json!([12.0, 0.0, 1.0, 3.0, -2.0, 100.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 2.7]
                .map(|m| json!([num(m), shorten_name(n, m)])))
        }
        "bankingStatusRows" => {
            let acc = dec_accounts(&a[0]);
            let names = a[1].clone();
            let region = move |i: usize| region_of(i, &names);
            let due = |d: f64| format!("{} min", dfo_economy::js::num_text(d));
            let due_text: Option<&dyn Fn(f64) -> String> = if a[2].as_bool().unwrap() { Some(&due) } else { None };
            status_rows(banking_status_rows(&acc, &region, due_text))
        }
        _ => panic!("no case {name}"),
    });
}

// ── the houses, the ship and the realm acts ──

fn house_reads(a: &[Value]) -> Value {
    let houses = dec_houses(&a[0]);
    let stands = |_: &House| true;
    let map_ids: Vec<Option<f64>> =
        std::iter::once(None).chain(a[2].as_array().unwrap().iter().map(|m| Some(f(m)))).collect();
    let rows: Vec<Value> = a[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| {
            let r = int(&q[0]);
            let any = ref_of(&q[1]);
            let key = f(&q[2]);
            let map_id = opt_num(&q[3]);
            let dir_map = opt_num(&q[4]);
            let dir_keys: Vec<f64> = q[5].as_array().unwrap().iter().map(f).collect();
            let buy = &q[6];
            let mut h = houses.clone();
            let location = buy["location"].as_str().unwrap();
            let hb = HouseBuy {
                building_key: f(&buy["buildingKey"]),
                map_id: f(&buy["mapId"]),
                location,
                layout: None,
                player_name: "Lysandra",
                region_name: "Hammerfell",
            };
            let (ret, effects) = if r < 0 || r as usize >= houses.len() {
                (json!("#throw"), json!([]))
            } else {
                match allocate_house_to_player(&mut h, r, &hb) {
                    None => (Value::Null, json!([])),
                    Some(al) => (
                        ref_value(Some(al.deed)),
                        json!([
                            ["discover", num(hb.building_key), al.residence_name],
                            ["scene", num(hb.map_id), num(hb.building_key)],
                            ["note", al.note],
                        ]),
                    ),
                }
            };
            json!({
                "regionDeeds": region_deeds(&houses, r).into_iter().map(|d| ref_value(Some(d))).collect::<Vec<_>>(),
                "reads": [owns_house(&houses, r), num(owned_house_key(&houses, r)), region_houses_full(&houses, r)],
                "regionDeedOf": ref_value(region_deed_of(&houses, r, map_id.unwrap_or(0.0), key)),
                "isHouseOwned": is_house_owned(&houses, r, key, map_id, &stands),
                "townDeeds": town_deeds(&houses, r, dir_map, &dir_keys, &stands)
                    .into_iter()
                    .map(|(d, b)| json!([ref_value(Some(d)), b]))
                    .collect::<Vec<_>>(),
                "crossed": arr([false, true].map(|online| json!([
                    opt_lines(crossed_house_lines(&houses, r, None, online)),
                    if any.is_some_and(|d| deed(&houses, d).is_some()) {
                        opt_lines(crossed_house_lines(&houses, r, any, online))
                    } else {
                        Value::Null
                    },
                ]))),
                "allocate": { "ret": ret, "houses": house_diff(&houses, &h), "effects": effects },
            })
        })
        .collect();
    let refs: Vec<DeedRef> = houses
        .iter()
        .enumerate()
        .flat_map(|(r, s)| (0..=s.more.len()).map(move |at| DeedRef { region: r, at }))
        .take(5)
        .collect();
    let drops: Vec<Value> = refs
        .iter()
        .map(|&d| {
            let mut h = houses.clone();
            drop_deed(&mut h, d);
            let held: Vec<bool> = map_ids.iter().map(|&m| deed_held_in(deed(&houses, d).unwrap(), m)).collect();
            json!([ref_value(Some(d)), house_diff(&houses, &h), held])
        })
        .collect();
    json!({
        "rows": rows,
        "allDeeds": all_deeds(&houses).into_iter().map(|d| ref_value(Some(d))).collect::<Vec<_>>(),
        "drops": drops,
    })
}

fn house_deal(a: &[Value]) -> Value {
    let houses = dec_houses(&a[0]);
    let acc = dec_accounts(&a[1]);
    let p = &a[2];
    let r = int(&a[3]);
    let online = a[4].as_bool().unwrap();
    let (radius, key, map_id) = (f(&a[5]), f(&a[6]), f(&a[7]));
    let mut hb = houses.clone();
    let mut fx = json!([]);
    let buy = HouseBuy {
        building_key: key,
        map_id,
        location: "Sentinel",
        layout: None,
        player_name: "Lysandra",
        region_name: "Hammerfell",
    };
    let mut bought = run(&acc, p, |a, pu| {
        let out = purchase_house(a, &mut hb, r, &buy, pu, radius, online)?;
        if let Some(al) = &out.allocated {
            fx =
                json!(
                    [["discover", num(key), al.residence_name], ["scene", num(map_id), num(key)], ["note", al.note],]
                );
        }
        let mut v = json!({ "result": out.result });
        if let Some(am) = out.amount {
            v["amount"] = num(am);
        }
        Ok(v)
    });
    bought["houses"] = house_diff(&houses, &hb);
    bought["effects"] = fx;
    let sells: Vec<Value> = a[8]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let d = ref_of(&s[0]);
            let found = s[1].as_bool().unwrap();
            let price = opt_num(&s[2]);
            let mut h = houses.clone();
            let mut sfx = json!([]);
            let mut out = run(&acc, p, |a, _| {
                Ok(match sell_house(a, &mut h, r, radius, found, online, price, d)? {
                    HouseSale::None => json!({ "kind": "none" }),
                    HouseSale::Crossed => json!({ "kind": "crossed" }),
                    HouseSale::Sold { price, map_id, building_key } => {
                        sfx = json!([["scene", num(map_id), num(building_key)], ["undiscover", num(building_key)]]);
                        json!({ "kind": "sold", "price": num(price) })
                    }
                })
            });
            out["houses"] = house_diff(&houses, &h);
            out["effects"] = sfx;
            out
        })
        .collect();
    json!({ "buy": bought, "sells": sells })
}

fn ship_case(a: &[Value]) -> Value {
    let p = ship_of(&a[0]);
    let acc = dec_accounts(&a[1]);
    let pu = &a[2];
    let r = int(&a[3]);
    let s = f(&a[4]);
    let per: Vec<Value> = [-1.0, 0.0, 1.0]
        .iter()
        .map(|&s| {
            let mut q = p.clone();
            let add = assign_ship_to_player(&mut q, s);
            let served: Vec<Value> = [false, true]
                .iter()
                .map(|&on| {
                    let mut q2 = p.clone();
                    let add2 = lend_ship(&mut q2, s, on);
                    let mut q3 = p.clone();
                    return_lent_ship(&mut q3, on);
                    json!({
                        "lend": { "ret": num(s), "player": ship_value(&q2), "scenes": if add2 { json!([num(s)]) } else { json!([]) } },
                        "back": ship_value(&q3),
                    })
                })
                .collect();
            json!({
                "assign": { "ret": num(s), "player": ship_value(&q), "scenes": if add { json!([num(s)]) } else { json!([]) } },
                "served": served,
            })
        })
        .collect();
    let mut q4 = p.clone();
    reset_ship(&mut q4);
    let deals: Vec<Value> = [false, true]
        .iter()
        .map(|&online| {
            let mut q = p.clone();
            let mut sc = json!([]);
            let mut buy = run(&acc, pu, |a, purse| {
                Ok(match purchase_ship(a, r, s, &mut q, purse, online)? {
                    ShipPurchase::None => json!({ "kind": "none", "result": tr::NONE }),
                    ShipPurchase::Refuse(res) => json!({ "kind": "refuse", "result": res }),
                    ShipPurchase::Purchased { price } => {
                        sc = json!([num(s)]);
                        json!({ "kind": "purchased", "result": tr::PURCHASED_SHIP, "price": num(price) })
                    }
                })
            });
            buy["player"] = ship_value(&q);
            buy["scenes"] = sc;
            let mut q5 = p.clone();
            let mut sc5 = json!([]);
            let mut sell = run(&acc, pu, |a, _| {
                Ok(match sell_ship(a, r, &mut q5, online)? {
                    ShipSale::None => json!({ "kind": "none" }),
                    ShipSale::Crossed => json!({ "kind": "crossed" }),
                    ShipSale::Sold { price, ship } => {
                        sc5 = json!([num(ship)]);
                        json!({ "kind": "sold", "price": num(price) })
                    }
                })
            });
            sell["player"] = ship_value(&q5);
            sell["scenes"] = sc5;
            json!({ "buy": buy, "sell": sell })
        })
        .collect();
    json!({
        "reads": [num(owned_ship_type(&p)), owns_ship(&p), coords(ship_coords(&p)), num(sailing_ship(&p)), sails_ship(&p), coords(sailing_ship_coords(&p))],
        "crossed": arr([false, true].map(|online| opt_lines(crossed_ship_lines(&p, online)))),
        "per": per,
        "reset": ship_value(&q4),
        "deals": deals,
    })
}

fn bank_act_case(a: &[Value]) -> Value {
    let kind = a[0].as_str().unwrap();
    let act = &a[1];
    let r = int(&act["r"]);
    let g = f(&act["g"]);
    let opt = |k: &str| act.get(k).map(f);
    let bank_act_of = match kind {
        "deposit" => BankAct::Deposit { g },
        "withdraw" => BankAct::Withdraw { g },
        "depositLetters" => BankAct::DepositLetters,
        "letter" => BankAct::Letter { g },
        "repay" => BankAct::Repay { g },
        "borrow" => BankAct::Borrow { g, m: opt("m"), c: opt("c") },
        "shipBuy" => BankAct::ShipBuy { s: f(&act["s"]), port: act.get("p") == Some(&json!(1)) },
        "shipSell" => BankAct::ShipSell,
        _ => panic!("no act {kind}"),
    };
    let place = match &a[2] {
        Value::Null => ActPlace::Unseated,
        Value::String(_) => ActPlace::Unknown,
        p => ActPlace::At {
            kind: p["kind"].as_str().unwrap().into(),
            region_index: f(&p["regionIndex"]),
            building_type: p.get("building").and_then(|b| b.get("type")).map(f),
        },
    };
    let online = a[3].as_bool().unwrap();
    let w = &a[4];
    let before = if w["bankAccounts"].is_null() { None } else { Some(dec_accounts(&w["bankAccounts"])) };
    let mut who = BankCharacter {
        accounts: before.clone().unwrap_or_default(),
        level: w.get("level").map(f),
        ship: ship_of(w),
        loan_held_due: w.get("loanHeldDue").map(f),
        scene_decor_paid: w
            .get("sceneDecorPaid")
            .and_then(Value::as_object)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), f(v))).collect())
            .unwrap_or_default(),
    };
    let mut purse = FakePurse::of(&a[5]);
    let ans = bank_act(&mut who, &mut purse, r, bank_act_of, &place, online).expect("the act law holds the region");
    let accounts = if before.is_none() && who.accounts.is_empty() {
        Value::Null
    } else {
        acc_diff(&before.unwrap_or_default(), &who.accounts)
    };
    json!({
        "ans": { "ok": ans.ok, "text": ans.text },
        "accounts": accounts,
        "ownedShip": who.ship.owned_ship.map_or(Value::Null, num),
        "shipCrossed": who.ship.ship_crossed,
        "loanHeldDue": who.loan_held_due.map_or(Value::Null, num),
        "sceneDecorPaid": who.scene_decor_paid.iter().map(|(k, v)| (k.clone(), num(*v))).collect::<Map<_, _>>(),
        "purse": purse.state(),
    })
}

#[test]
fn bank_houses() {
    check("bank-houses.json", 230, |name, a| match name {
        "houseReads" => house_reads(a),
        "houseDeal" => house_deal(a),
        "housesForSale" => {
            let types: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            let flags: Vec<i64> = a[1].as_array().unwrap().iter().map(int).collect();
            let ask = int(&a[4]);
            let stands = |i: usize| flags[i] & 1 == 0;
            let owned = |i: usize| flags[i] & 2 != 0;
            let quest = |i: usize| flags[i] & 4 != 0;
            let asks = SaleAsks {
                stands: (ask & 1 != 0).then_some(&stands as &dyn Fn(usize) -> bool),
                owned: (ask & 2 != 0).then_some(&owned as &dyn Fn(usize) -> bool),
                quest_site: (ask & 4 != 0).then_some(&quest as &dyn Fn(usize) -> bool),
            };
            json!(houses_for_sale(&types, f(&a[2]), f(&a[3]), &asks))
        }
        "houseOfferText" => {
            json!([(1.0, 5.0), (2.0, 5.0), (3.0, 3.0), (1.5, f64::NAN)].map(|(n, c)| house_offer_text(n, c)))
        }
        "ship" => ship_case(a),
        "bankAct" => bank_act_case(a),
        _ => panic!("no case {name}"),
    });
}

#[test]
fn texts_are_the_bank_acts() {
    assert_eq!(lines(&empire_garnish_lines(5.0)), json!(["The Empire takes", "5 gold of it for your default."]));
    assert_eq!(answer_of(tr::NONE, deposited_text(1234.0)).text, "You deposited 1,234 gold.");
    assert_eq!(refusal_text(tr::BOUNTY_DEFAULT_LOAN), "The realm refused this change. Try again later.");
}
