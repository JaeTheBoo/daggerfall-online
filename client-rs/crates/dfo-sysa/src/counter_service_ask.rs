//! `src/systems/counterServiceAsk.js`: a counter's Repair or Identify asked of the realm. The lot is split into acts
//! of at most SERVICE_PIECES_MOST pieces, the price shared out by each part's cost; the server's judge rules each act.

use serde_json::{json, Value};

/// `src/net/realm/actKinds.js` SERVICE_PIECES_MOST.
pub const SERVICE_PIECES_MOST: usize = 16;
/// `src/systems/tradeActs.js` SERVICE_ACTS: the trade mode and the act it asks.
pub const SERVICE_ACTS: [(&str, &str); 2] = [("Repair", "repair"), ("Identify", "identify")];
/// The refusal when a piece has no realm uid yet.
pub const UNNAMED_TEXT: &str = "The realm does not hold one of those pieces yet. Try again in a moment.";

/// The act a mode asks, if it is a service.
pub fn service_act(mode: &str) -> Option<&'static str> {
    SERVICE_ACTS.iter().find(|(m, _)| *m == mode).map(|(_, a)| *a)
}

/// `serviceServed(mode)`: a service, with acts going through the home and every skill held there.
pub fn service_served(mode: &str, act_through_home: bool, skills_all_held: bool) -> bool {
    service_act(mode).is_some() && act_through_home && skills_all_held
}

/// One act's share: its pieces and the gold it pays.
#[derive(Debug, Clone, PartialEq)]
pub struct ServicePart {
    pub lot: Vec<Value>,
    pub g: f64,
}

/// The pieces still to serve: Repair skips one already at the smith, Identify one already known. `is_open(piece)`
/// is that test (`!isBeingRepaired` or `!itemIsIdentified`).
pub fn open_of(lot: &[Value], is_open: impl Fn(&Value) -> bool) -> Vec<Value> {
    lot.iter().filter(|it| is_open(it)).cloned().collect()
}

/// `serviceParts(mode, lot, price, ctx)`: `cost_of(part)` is `tradeCost(mode, part, ctx).cost`. Each part pays
/// `floor(price * cost / whole)`, the last what is left.
pub fn service_parts(open: &[Value], price: f64, cost_of: impl Fn(&[Value]) -> f64) -> Vec<ServicePart> {
    let parts: Vec<&[Value]> = open.chunks(SERVICE_PIECES_MOST).collect();
    let costs: Vec<f64> = parts.iter().map(|p| cost_of(p)).collect();
    let whole = costs.iter().fold(0.0, |a, b| a + b);
    let mut left = price;
    let last = parts.len().saturating_sub(1);
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let g = if i == last {
                left
            } else if whole > 0.0 {
                (price * costs[i] / whole).floor()
            } else {
                0.0
            };
            left -= g;
            ServicePart { lot: p.to_vec(), g }
        })
        .collect()
}

/// A realm uid (`src/net/realm/pieceBookShape.js` PIECE_UID_RE): 16 lower-case hex digits.
pub fn piece_uid_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `askService`'s acts, in order: `{ u: uids, g, x: 1 on every part after the first }`, or the refusal when nothing
/// is open or a piece has no uid. The page sends each act and stops at the first refusal; the first one's half also
/// commits the pieces already at the counter.
pub fn service_acts(open: &[Value], parts: &[ServicePart]) -> Result<Vec<Value>, &'static str> {
    if open.is_empty() || !open.iter().all(|it| it.get("uid").is_some_and(piece_uid_ok)) {
        return Err(UNNAMED_TEXT);
    }
    Ok(parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let u: Vec<Value> = p.lot.iter().map(|it| it["uid"].clone()).collect();
            let mut a = json!({ "u": u, "g": crate::js::jnum(p.g) });
            if i > 0 {
                a["x"] = json!(1);
            }
            a
        })
        .collect())
}
