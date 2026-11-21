//! A home's transfer between accounts (`src/ui/homeTransferWindow.js`): the account name and price the owner types,
//! the offer the client sends, the lines each step asks and the line each answer gets. The account service referees
//! the transfer; the client only checks the buyer's carried gold before it asks (a refusal it can say at once).

use serde_json::{json, Value};

use crate::js::{max, min, string_to_number, t, to_number, truthy};

/// The most gold a house is offered for.
pub const PRICE_MAX: f64 = 100_000_000.0;

/// `NAME_RE` on the trimmed entry: an account name of 3 to 16 letters or digits, else None.
pub fn transfer_name(raw: &str) -> Option<String> {
    let to = crate::js::trim(raw);
    let ok = (3..=16).contains(&to.len()) && to.bytes().all(|b| b.is_ascii_alphanumeric());
    ok.then(|| to.to_string())
}

/// The price entry read: a whole number of gold from 0 (a gift) to PRICE_MAX; anything else is 0.
pub fn transfer_price(raw: &str) -> f64 {
    let n = string_to_number(raw);
    let n = if n.is_nan() || n == 0.0 { 0.0 } else { n };
    max(0.0, min(PRICE_MAX, n.floor()))
}

/// The offer the owner sends (`op: 'offer'`).
pub fn offer_body(
    map_id: &Value,
    building_key: &Value,
    to: &str,
    price: f64,
    keep_decor: bool,
    keep_items: bool,
) -> Value {
    json!({ "op": "offer", "mapId": map_id, "buildingKey": building_key, "to": to, "price": price,
        "keepDecor": keep_decor, "keepItems": keep_items })
}

/// The withdraw or answer the client sends: `op` one of cancel, accept, decline.
pub fn act_body(op: &str, id: &Value, map_id: &Value, building_key: &Value) -> Value {
    json!({ "op": op, "id": id, "mapId": map_id, "buildingKey": building_key })
}

/// The owner's last question before the offer goes out.
pub fn confirm_line(to: &str, price: f64, keep_decor: bool, keep_items: bool) -> String {
    let goods = if keep_items { t("housing.transfer.goodsAlso", ", goods stay", &json!({})) } else { String::new() };
    let kept = format!("{}{goods}", if keep_decor { "furnishings stay" } else { "furnishings return" });
    t(
        "housing.transfer.confirm",
        "Offer this house to {to} for {price} gold. {kept}.",
        &json!({ "to": to, "price": price, "kept": kept }),
    )
}

/// `answerHomeTransfer`'s question to the buyer and the price it would pay; None where the home holds no offer.
pub fn answer_line(home: &Value, accept: bool) -> Option<(String, f64)> {
    let offer = home.get("offer").filter(|o| truthy(o.get("id")))?;
    let p = to_number(offer.get("price"));
    let price = max(0.0, if p.is_nan() || p == 0.0 { 0.0 } else { p }.floor());
    let decor = if truthy(offer.get("keepDecor")) {
        t("housing.transfer.furnishingsStay", "The furnishings stay.", &json!({}))
    } else {
        t("housing.transfer.furnishingsGo", "The furnishings do not stay.", &json!({}))
    };
    let goods = if truthy(offer.get("keepItems")) {
        t("housing.transfer.goodsStay", " The goods stay.", &json!({}))
    } else {
        String::new()
    };
    let kept = format!("{decor}{goods}");
    let line = if !accept {
        t("housing.transfer.declineAsk", "Decline this house?", &json!({}))
    } else if price > 0.0 {
        t(
            "housing.transfer.takePriced",
            "Take this house for {price} gold? {kept}",
            &json!({ "price": price, "kept": kept }),
        )
    } else {
        t("housing.transfer.takeFree", "Take this house? {kept}", &json!({ "kept": kept }))
    };
    Some((line, price))
}

/// Before an accept with a price: the buyer carries too little gold (the client says the refusal `realm-gold` and
/// sends nothing).
pub fn accept_short(price: f64, wallet_gold: Option<f64>) -> bool {
    price > 0.0 && !wallet_gold.is_some_and(|g| g >= price)
}

/// The line an answer gets: None where the host's own refusal words say the error.
pub fn result_line(op: &str, ok: bool) -> Option<String> {
    if !ok {
        return None;
    }
    let (k, en) = match op {
        "offer" => ("sent", "The offer is out. It stands for three days."),
        "accept" => ("yours", "The house is yours."),
        "decline" => ("declined", "The offer is declined."),
        "cancel" => ("withdrawn", "The offer is withdrawn."),
        _ => return None,
    };
    Some(t(&format!("housing.transfer.{k}"), en, &json!({})))
}

/// The steps' own lines: the name box's title, the price box's, the furnishings' question and the goods'.
pub fn transfer_title() -> String {
    t("housing.transfer.title", "Transfer this house", &json!({}))
}

/// The price box's line.
pub fn offer_to_line(to: &str) -> String {
    t("housing.transfer.offerTo", "Offer the house to {to}.", &json!({ "to": to }))
}

/// The furnishings' question.
pub fn leave_furnishings_line() -> String {
    t("housing.transfer.leaveFurnishings", "Leave the furnishings with the house?", &json!({}))
}

/// The goods' question (asked only where the furnishings stay).
pub fn leave_goods_line() -> String {
    t("housing.transfer.leaveGoods", "Leave the goods in its chests and stalls?", &json!({}))
}

/// The bad name's line, and the line with an offer already out.
pub fn bad_name_line() -> String {
    t("housing.transfer.badName", "That is not an account name.", &json!({}))
}

/// With an offer already out, the owner is asked to withdraw it instead.
pub fn offer_out_line() -> String {
    t("housing.transfer.offerOut", "An offer for this house is already out.", &json!({}))
}
