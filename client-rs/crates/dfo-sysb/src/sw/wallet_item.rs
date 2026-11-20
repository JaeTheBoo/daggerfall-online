//! The wallet: src/systems/walletItem.js (what it holds and weighs, its ledger and lines, the letter of credit's
//! worth, the one given to every character).
//!
//! The JS keeps the account's silver reader as module state; here the host passes what it read (`silver`: a count,
//! null while not known, false for an account that holds none) and whether it counts silver at all (`here`, online).
//! Weights are the pack's own (dfo-items `ItemRules::item_weight`).

use dfo_items::item::Item;
use dfo_items::ItemRules;
use dfo_sheet::js::intl_number;
use serde_json::{json, Value};

use crate::js::{to_fixed, to_number, truthy};

/// The wallet's template.
pub const WALLET_TEMPLATE: f64 = 580.0;
/// The save's mark once its character has been given a wallet.
pub const WALLET_GIFT: f64 = 1.0;
/// DFU's Letter of Credit.
pub const LETTER_OF_CREDIT_TEMPLATE: f64 = 275.0;
/// The Deadlands Ember (the gate's sigil stone).
pub const SIGIL_STONE_TEMPLATE: f64 = 570.0;
/// The Welkynd Shard.
pub const WELKYND_SHARD_TEMPLATE: f64 = 571.0;
/// The pieces a wallet holds, by template.
pub const WALLET_HOLDS: [f64; 3] = [LETTER_OF_CREDIT_TEMPLATE, SIGIL_STONE_TEMPLATE, WELKYND_SHARD_TEMPLATE];
/// The card's lines: what a wallet is for.
pub const WALLET_CARD_LINES: [&str; 2] =
    ["Holds your letters of credit, Deadlands Embers and Welkynd Shards,", "and counts your gold and your silver."];

/// The silver's words where no figure is counted, by why.
pub fn silver_why_text(why: &str) -> &'static str {
    match why {
        "asking" => "checking your account",
        "none" => "none",
        _ => "held in your online account",
    }
}

fn template(item: &Value) -> Option<f64> {
    item.get("templateIndex").and_then(Value::as_f64)
}

/// `isWalletItem`: its template and its group.
pub fn is_wallet_item(item: &Value) -> bool {
    template(item) == Some(WALLET_TEMPLATE) && item.get("group").and_then(Value::as_str) == Some("UselessItems2")
}

/// `hasWallet`: the pack holds one.
pub fn has_wallet(items: &Value) -> bool {
    items.as_array().is_some_and(|a| a.iter().any(is_wallet_item))
}

/// `walletHolds`: a piece the wallet holds.
pub fn wallet_holds(item: &Value) -> bool {
    template(item).is_some_and(|t| WALLET_HOLDS.contains(&t))
}

/// `giveWallet`: a character with no wallet in its pack is given `wallet` (the host mints it: `mintWallet`).
/// Answers 1 for a wallet given, 0 for one already carried (or no character).
pub fn give_wallet(entity: &mut Value, wallet: Value) -> u8 {
    let Some(e) = entity.as_object_mut() else { return 0 };
    let items = e.entry("items").or_insert_with(|| json!([]));
    if !items.is_array() {
        *items = json!([]);
    }
    if has_wallet(items) {
        return 0;
    }
    if let Some(a) = items.as_array_mut() {
        a.push(wallet);
    }
    1
}

/// `giveWalletGift`: a character whose save's mark is short of WALLET_GIFT is given one, once, and marked.
pub fn give_wallet_gift(entity: &mut Value, wallet: Value) -> u8 {
    let Some(e) = entity.as_object_mut() else { return 0 };
    let mark =
        e.get("walletGift").and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0);
    if mark.unwrap_or(0.0) >= WALLET_GIFT {
        return 0;
    }
    e.insert("walletGift".into(), json!(1));
    give_wallet(entity, wallet)
}

fn safe_int(v: &Value) -> Option<f64> {
    v.as_f64().filter(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)
}

/// `walletSilver`: the host's read as the wallet counts it: a whole count, `false` for none held, null for not known.
pub fn wallet_silver(read: &Value) -> Value {
    if read == &Value::Bool(false) {
        return Value::Bool(false);
    }
    safe_int(read).filter(|n| *n >= 0.0).map_or(Value::Null, |n| json!(n))
}

/// What the wallet holds (`walletContents`).
#[derive(Debug, Clone, PartialEq)]
pub struct WalletContents {
    /// The purse's gold.
    pub gold: f64,
    /// The account's silver, None where it is not counted here.
    pub silver: Option<f64>,
    /// Why no silver figure: "offline", "none" or "asking"; None with a figure.
    pub silver_why: Option<&'static str>,
    /// How many letters of credit.
    pub letters_count: usize,
    /// The gold they stand for.
    pub letters_gold: f64,
    /// Deadlands Embers, every stack together.
    pub embers: f64,
    /// Welkynd Shards, every stack together.
    pub shards: f64,
    /// What each holding weighs: letters, embers, shards (kg).
    pub weights: [f64; 3],
    /// What all of them weigh (kg).
    pub weight: f64,
    /// The pieces, in the pack's order (worn ones aside).
    pub held: Vec<Value>,
}

/// `walletContents`: from the pack and the purse's `goldPieces`; `silver` the host's read (walletSilver's answer),
/// `here` whether this page counts silver at all.
pub fn wallet_contents(
    items: &Value,
    gold_pieces: Option<&Value>,
    silver: &Value,
    here: bool,
    rules: &ItemRules,
) -> WalletContents {
    let held: Vec<Value> = items
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|it| wallet_holds(it) && matches!(it.get("equipSlot"), None | Some(Value::Null)))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    // src/systems/inventory.js itemWeight: the unit weight times `stackCount ?? 1`, a string count coerced as JS multiplies it
    let weigh = |it: &Value| {
        let n = match it.get("stackCount") {
            None | Some(Value::Null) => 1.0,
            v => to_number(v),
        };
        Item::from_value(it).map_or(0.0, |i| rules.effective_unit_weight_kg(&i)) * n
    };
    let count = |t: f64| {
        held.iter().fold(0.0, |n, it| {
            if template(it) == Some(t) {
                let s = to_number(it.get("stackCount")).trunc();
                n + crate::js::max(1.0, if s.is_nan() || s == 0.0 { 1.0 } else { s })
            } else {
                n
            }
        })
    };
    let kg = |t: f64| held.iter().fold(0.0, |w, it| if template(it) == Some(t) { w + weigh(it) } else { w });
    let whole = |v: Option<&Value>| {
        let n = to_number(v).trunc();
        if n.is_nan() {
            0.0
        } else {
            n
        }
    };
    let letters: Vec<&Value> = held.iter().filter(|it| template(it) == Some(LETTER_OF_CREDIT_TEMPLATE)).collect();
    let silver_n = safe_int(silver);
    WalletContents {
        gold: crate::js::max(0.0, whole(gold_pieces)),
        silver: silver_n,
        silver_why: if silver_n.is_some() {
            None
        } else if !here {
            Some("offline")
        } else if silver == &Value::Bool(false) {
            Some("none")
        } else {
            Some("asking")
        },
        letters_count: letters.len(),
        letters_gold: letters.iter().fold(0.0, |g, it| g + crate::js::max(0.0, whole(it.get("value")))),
        embers: count(SIGIL_STONE_TEMPLATE),
        shards: count(WELKYND_SHARD_TEMPLATE),
        weights: [kg(LETTER_OF_CREDIT_TEMPLATE), kg(SIGIL_STONE_TEMPLATE), kg(WELKYND_SHARD_TEMPLATE)],
        weight: held.iter().fold(0.0, |w, it| w + weigh(it)),
        held,
    }
}

/// `walletKg`: a weight as the pack's card says one ("30.90 kg").
pub fn wallet_kg(kg: f64) -> String {
    format!("{} kg", to_fixed(if kg.is_nan() { 0.0 } else { kg }, 2))
}

/// `letterWorthGold`: a letter of credit's worth ("12,500 gold"), or None for anything else.
pub fn letter_worth_gold(item: &Value) -> Option<String> {
    if template(item) != Some(LETTER_OF_CREDIT_TEMPLATE) {
        return None;
    }
    let n = to_number(item.get("value")).trunc();
    Some(format!("{} gold", intl_number(crate::js::max(0.0, if n.is_nan() { 0.0 } else { n }))))
}

/// `letterWorthLine`: "Worth 12,500 gold", or None.
pub fn letter_worth_line(item: &Value) -> Option<String> {
    letter_worth_gold(item).map(|g| format!("Worth {g}"))
}

fn row(
    key: &str,
    label: &str,
    figure: Option<String>,
    none: bool,
    note: Option<String>,
    weight: Option<String>,
) -> Value {
    json!({ "key": key, "label": label, "figure": figure, "none": none, "note": note, "weight": weight })
}

/// `walletLedger`: the coin and what the wallet holds, each a row (as the JS's objects).
pub fn wallet_ledger(c: &WalletContents) -> Value {
    let count = |key: &str, label: &str, n: f64, kg: f64, note: Option<String>| {
        let has = n != 0.0 && !n.is_nan();
        row(
            key,
            label,
            Some(if has { intl_number(n) } else { "none".into() }),
            !has,
            if has { note } else { None },
            has.then(|| wallet_kg(kg)),
        )
    };
    let silver = match (c.silver, c.silver_why) {
        (Some(n), _) => row("silver", "Silver", Some(intl_number(n)), false, None, None),
        (None, Some("none")) => row("silver", "Silver", Some("none".into()), true, None, None),
        (None, why) => {
            row("silver", "Silver", None, false, Some(silver_why_text(why.unwrap_or("offline")).into()), None)
        }
    };
    json!([
        { "head": "Coin", "rows": [row("gold", "Gold", Some(intl_number(c.gold)), false, None, None), silver] },
        { "head": "In the wallet", "rows": [
            count("letters", "Letters of credit", c.letters_count as f64, c.weights[0],
                Some(format!("worth {} gold", intl_number(c.letters_gold)))),
            count("embers", "Deadlands Embers", c.embers, c.weights[1], None),
            count("shards", "Welkynd Shards", c.shards, c.weights[2], None),
        ] },
    ])
}

/// `walletLine`: a ledger row as the classic box says it.
pub fn wallet_line(r: &Value) -> String {
    let parts: Vec<&str> =
        [&r["figure"], &r["note"]].into_iter().filter(|v| truthy(Some(v))).filter_map(Value::as_str).collect();
    format!("{}: {}", r["label"].as_str().unwrap_or(""), parts.join(", "))
}

/// `walletLines`: the classic window's lines.
pub fn wallet_lines(c: &WalletContents) -> Vec<String> {
    let mut out = vec!["Your wallet holds:".to_string()];
    if let Some(parts) = wallet_ledger(c).as_array() {
        for p in parts {
            for r in p["rows"].as_array().into_iter().flatten() {
                out.push(wallet_line(r));
            }
        }
    }
    out
}
