//! The market tab's own sections and its courier list from the service's read (src/ui/marketTab.js mineNode,
//! orderRow, historyNode and roadNode). The prices are the service's; nothing here charges or decides.

use dfo_economy::market::{gold_text, marks_text, median_text};
use dfo_ui_social::market::{MarketLine, MarketSection, MarketView};
use serde_json::Value;

fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn int(x: f64) -> String {
    // toLocaleString('en-US') of a whole number
    let t = (x as i64).abs().to_string();
    let mut out = String::new();
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if x < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}
/// marketTab.js plural.
fn plural(x: f64, one: &str) -> String {
    format!("{} {one}{}", int(x), if x == 1.0 { "" } else { "s" })
}
/// marketTab.js priceText.
fn price_text(x: f64, currency: &str) -> String {
    if currency == "gold" {
        gold_text(x)
    } else {
        marks_text(x)
    }
}
/// marketTab.js arrivalText.
pub fn arrival_text(at_s: f64, now_s: f64) -> String {
    let left = at_s - now_s;
    if left <= 0.0 {
        return "arrived".into();
    }
    let m = (left / 60.0).ceil();
    if m < 90.0 {
        plural(m, "minute")
    } else {
        plural((m / 60.0).round(), "hour")
    }
}
/// marketTab.js agoText.
fn ago_text(at_s: f64, now_s: f64) -> String {
    let d = (now_s - at_s).max(0.0);
    if d >= 86400.0 {
        format!("{} ago", plural((d / 86400.0).floor(), "day"))
    } else if d >= 3600.0 {
        format!("{} ago", plural((d / 3600.0).floor(), "hour"))
    } else {
        "just now".into()
    }
}
fn region_name(r: f64) -> String {
    dfo_assets::maps::REGION_NAMES.get(r.max(0.0) as usize).map_or("", |n| n).to_string()
}
// shortcut: a piece's and a good's own record name stand for pieceName and goodName (itemLongName of the minted
// piece); materials are the catalogue's (names.rs). Upgrade when the piece mint reads the market's records.
fn piece_name(p: &Value) -> String {
    p.get("name").and_then(Value::as_str).unwrap_or("a crafted piece").to_string()
}
fn good_name(p: &Value) -> String {
    let c = p.get("stackCount").and_then(Value::as_f64).unwrap_or(1.0);
    let name = p.get("name").and_then(Value::as_str).unwrap_or("a piece");
    if c > 1.0 {
        format!("{name} x{c}")
    } else {
        name.to_string()
    }
}

/// marketTab.js roadNode: each delivery on its way to this account (the read's `road`), and when it comes.
/// `me` the character playing (marketTab.js mine(x)).
pub fn road_lines(data: &Value, me: Option<&str>, now_s: f64) -> Vec<String> {
    arr(data, "road")
        .iter()
        .map(|x| {
            let from =
                x.get("from").and_then(Value::as_f64).map_or(String::new(), |f| format!(" from {}", region_name(f)));
            let kind = s(x, "kind");
            let what = match kind {
                "material" => format!(
                    "{} {}",
                    int(n(x, "units")),
                    super::names::material_count_name(s(x, "material"), n(x, "units"))
                ),
                "item" => good_name(&x["item"]),
                _ => piece_name(&x["piece"]),
            };
            let mine = me.is_some_and(|m| s(x, "character") == m) || x.get("character").is_none_or(Value::is_null);
            let when = if kind == "material" {
                if x.get("waiting").and_then(Value::as_bool) == Some(true) {
                    "arrived, and waiting for room in your Stores".into()
                } else {
                    arrival_text(n(x, "arrivesAt"), now_s)
                }
            } else if !mine && x.get("ready").and_then(Value::as_bool) == Some(true) {
                "waiting for another of your characters".into()
            } else if s(x, "why") == "returned" {
                "back from the market".into()
            } else {
                arrival_text(n(x, "arrivesAt"), now_s)
            };
            format!("{what}{from} - {when}")
        })
        .collect()
}

/// marketTab.js orderRow: an order's line (an own order's Withdraw; another's Fill, which the tab's form sets).
fn order_line(o: &Value, data: &Value, now_s: f64) -> MarketLine {
    let mat = s(o, "material");
    let mut note =
        format!("{} of {} wanted at {} each", int(n(o, "left")), int(n(o, "units")), marks_text(n(o, "price")));
    if let Some(med) = data.get("medians").and_then(|m| m.get(mat)).and_then(|m| m.get("median")) {
        note = format!("{note} - median {}", median_text(med.as_f64()));
    }
    let mine = o.get("mine").and_then(Value::as_bool) == Some(true);
    if mine {
        let open = s(o, "state") == "open";
        let state = if open {
            format!("{} left", plural(((n(o, "expiresAt") - now_s) / 86400.0).ceil().max(0.0), "day"))
        } else {
            s(o, "state").to_string()
        };
        return MarketLine {
            name: super::names::material_name(mat),
            note: format!("{note} - yours - {state}"),
            button: open.then(|| ("Withdraw".to_string(), true)),
        };
    }
    // CLIENT-DECIDES: the fill's count and pay are the tab's form (fillPay, courierOf); the line offers Fill only
    MarketLine {
        name: super::names::material_name(mat),
        note: format!("{note} - {}", region_name(n(o, "region"))),
        button: Some(("Fill".into(), true)),
    }
}

fn ends_text(ends: f64, now_s: f64) -> String {
    if ends - now_s <= 0.0 {
        "ended".into()
    } else {
        format!("ends in {}", arrival_text(ends, now_s))
    }
}

/// The tab's own sections for `view` (marketTab.js mineNode for My listings, the orders view's list, historyNode).
/// `region` the board's region (a listing here says "here").
pub fn sections_of(view: MarketView, data: Option<&Value>, region: i64, now_s: f64) -> Vec<MarketSection> {
    let Some(d) = data else { return Vec::new() };
    let sec = |title: &str, lines: Vec<MarketLine>, empty: &str| MarketSection {
        title: title.into(),
        lines,
        empty: empty.into(),
    };
    match view {
        MarketView::Mine => {
            let mut out = Vec::new();
            let listings = arr(d, "rows")
                .iter()
                .map(|l| {
                    let open = s(l, "state") == "open";
                    let name = match s(l, "kind") {
                        "piece" => piece_name(&l["piece"]),
                        "item" => good_name(&l["item"]),
                        _ if open => format!(
                            "{} - {} of {} left",
                            super::names::material_name(s(l, "material")),
                            n(l, "units"),
                            n(l, "listed")
                        ),
                        _ => format!("{} x{}", super::names::material_name(s(l, "material")), n(l, "listed")),
                    };
                    let each = if s(l, "kind") == "material" { " each" } else { "" };
                    let at = if n(l, "region") as i64 == region { "here".into() } else { region_name(n(l, "region")) };
                    let state = if open {
                        format!("{} left", plural(((n(l, "expiresAt") - now_s) / 3600.0).ceil().max(0.0), "hour"))
                    } else {
                        s(l, "state").to_string()
                    };
                    MarketLine {
                        name,
                        note: format!("{}{each} - {at} - {state}", price_text(n(l, "price"), s(l, "currency"))),
                        button: open.then(|| ("Cancel".to_string(), true)),
                    }
                })
                .collect();
            out.push(sec("Your listings", listings, "You have nothing on the market."));
            let auctions: Vec<MarketLine> = arr(d, "auctions")
                .iter()
                .map(|a| {
                    let standing = match a.get("high").and_then(Value::as_f64) {
                        None => format!("opening {} - no bids yet", marks_text(n(a, "opening"))),
                        Some(h) => format!("{} ({})", marks_text(h), plural(n(a, "bids"), "bid")),
                    };
                    let st = s(a, "state");
                    let said = match st {
                        "open" => ends_text(n(a, "endsAt"), now_s),
                        "sold" => format!("sold for {}", marks_text(n(a, "high"))),
                        "unsold" => "no bid came, and it is on its way back".into(),
                        "cancelled" => "cancelled".into(),
                        "removed" => "removed by a moderator".into(),
                        x => x.into(),
                    };
                    MarketLine {
                        name: piece_name(&a["piece"]),
                        note: format!("{standing} - {said}"),
                        button: (st == "open" && n(a, "bids") == 0.0).then(|| ("Cancel".to_string(), true)),
                    }
                })
                .collect();
            if !auctions.is_empty() {
                out.push(sec("Your auctions", auctions, ""));
            }
            let bids: Vec<MarketLine> = arr(d, "bids")
                .iter()
                .map(|b| {
                    let returned = b.get("returned").and_then(Value::as_bool) == Some(true);
                    let word = match s(b, "state") {
                        "high" if s(b, "auctionState") == "open" => {
                            format!("leading - {}", ends_text(n(b, "endsAt"), now_s))
                        }
                        "high" => "leading".into(),
                        "won" => "won, and it is on its way to you".into(),
                        "void" if returned => "void. Your silver is back".into(),
                        "void" => "void. Your silver comes back the next time you look".into(),
                        _ if returned => "outbid. Your silver is back".into(),
                        _ => "outbid. Your silver comes back the next time you look".into(),
                    };
                    let courier = n(b, "courier");
                    let courier = if courier != 0.0 { format!(" + {courier} courier") } else { String::new() };
                    MarketLine {
                        name: piece_name(&b["piece"]),
                        note: format!("{}{courier} - {word}", marks_text(n(b, "amount"))),
                        button: None,
                    }
                })
                .collect();
            if !bids.is_empty() {
                out.push(sec("Your bids", bids, ""));
            }
            let orders: Vec<MarketLine> = arr(d, "orders").iter().map(|o| order_line(o, d, now_s)).collect();
            if !orders.is_empty() {
                out.push(sec("Your buy orders", orders, ""));
            }
            out
        }
        MarketView::Orders => {
            let orders = arr(d, "orders").iter().map(|o| order_line(o, d, now_s)).collect();
            vec![sec("Buy orders", orders, "No buy orders right now.")]
        }
        MarketView::History => {
            let week = arr(d, "history")
                .iter()
                .map(|h| MarketLine {
                    name: super::names::material_name(s(h, "material")),
                    note: format!(
                        "{} sold this week - median {}",
                        int(n(h, "units")),
                        median_text(h.get("median").and_then(Value::as_f64))
                    ),
                    button: None,
                })
                .collect();
            let mut out = vec![sec("This week", week, "Nothing has sold this week.")];
            let trades: Vec<MarketLine> = arr(d, "trades")
                .iter()
                .map(|t| {
                    let what = match s(t, "kind") {
                        "piece" => "a crafted piece".to_string(),
                        "item" => good_name(&t["item"]),
                        _ => format!(
                            "{} {}",
                            n(t, "units"),
                            super::names::material_count_name(s(t, "material"), n(t, "units"))
                        ),
                    };
                    let (v, way) = match s(t, "side") {
                        "bought" => ("Bought", "paid"),
                        "sold" => ("Sold", "to you"),
                        "filled" => ("Filled an order with", "to you"),
                        "ordered" => ("Your order took", "paid"),
                        "won" => ("Won at auction", "paid"),
                        "auctioned" => ("Sold at auction", "to you"),
                        x => (x, ""),
                    };
                    MarketLine {
                        name: format!("{v} {what}"),
                        note: format!(
                            "{} {way} - {}",
                            price_text(n(t, "total"), s(t, "currency")),
                            ago_text(n(t, "at"), now_s)
                        ),
                        button: None,
                    }
                })
                .collect();
            if !trades.is_empty() {
                out.push(sec("Your trades", trades, ""));
            }
            out
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_road_and_the_sections_read_the_answer() {
        let d = json!({"road": [{"kind": "material", "units": 1200, "material": "ingot:iron", "arrivesAt": 1000, "from": 0},
                                {"kind": "piece", "piece": {"name": "Blade"}, "ready": true, "character": "c2"}],
            "rows": [{"kind": "material", "material": "ore", "state": "open", "units": 5, "listed": 10, "price": 3,
                      "region": 4, "expiresAt": 7200}],
            "orders": [{"material": "ore", "left": 2, "units": 4, "price": 9, "mine": true, "state": "open", "expiresAt": 86400}]});
        let r = road_lines(&d, Some("c1"), 0.0);
        assert!(r[0].starts_with("1,200 Iron Ingots") && r[0].ends_with("17 minutes"), "{}", r[0]);
        assert!(r[1].ends_with("waiting for another of your characters"));
        let m = sections_of(MarketView::Mine, Some(&d), 4, 0.0);
        assert_eq!(m[0].lines[0].name, "ore - 5 of 10 left");
        assert!(m[0].lines[0].note.contains("here - 2 hours left"));
        assert_eq!(m[1].title, "Your buy orders");
        assert_eq!(m[1].lines[0].button, Some(("Withdraw".into(), true)));
        assert_eq!(sections_of(MarketView::History, Some(&d), 4, 0.0)[0].empty, "Nothing has sold this week.");
        assert!(sections_of(MarketView::Orders, None, 0, 0.0).is_empty());
    }
}
