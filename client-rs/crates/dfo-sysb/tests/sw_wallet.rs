//! The wallet against the JS: conformance/fixtures/sysb/sw_wallet.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_items::rri::Rri;
use dfo_items::ItemRules;
use dfo_sysb::sw::wallet_item::{self as w, WalletContents};

fn contents_json(c: &WalletContents) -> Value {
    json!({
        "gold": num(c.gold), "silver": c.silver.map(num), "silverWhy": c.silver_why,
        "letters": { "count": c.letters_count, "gold": num(c.letters_gold) },
        "embers": num(c.embers), "shards": num(c.shards),
        "weights": { "letters": num(c.weights[0]), "embers": num(c.weights[1]), "shards": num(c.weights[2]) },
        "weight": num(c.weight), "held": c.held,
    })
}

#[test]
fn sw_wallet_matches_js() {
    let rules = ItemRules::new(Rri::OFF);
    check("sw_wallet.json", 250, |name, a| match name {
        "contents" => {
            let gold = (!a[1].is_null()).then_some(&a[1]);
            let gold_n = gold.map(|g| if common::tagged(g).is_some() { num(f(g)) } else { g.clone() });
            let c = w::wallet_contents(&a[0], gold_n.as_ref(), &a[2], a[3] == json!(true), &rules);
            json!([contents_json(&c), w::wallet_ledger(&c), w::wallet_lines(&c)])
        }
        "letter" => json!([w::letter_worth_gold(&a[0]), w::letter_worth_line(&a[0])]),
        "kg" => json!(w::wallet_kg(f(&a[0]))),
        "silver" => w::wallet_silver(&a[0]),
        "give" => {
            let wallet = json!({ "group": "UselessItems2", "templateIndex": 580 });
            let (mut x, mut y) = (a[0].clone(), a[0].clone());
            let n1 = w::give_wallet(&mut x, wallet.clone());
            let n2 = w::give_wallet_gift(&mut y, wallet);
            let len = |v: &Value| v["items"].as_array().map_or(0, Vec::len);
            json!([n1, len(&x), n2, y.get("walletGift"), len(&y)])
        }
        "card" => json!(w::WALLET_CARD_LINES),
        _ => panic!("unknown case {name}"),
    });
}
