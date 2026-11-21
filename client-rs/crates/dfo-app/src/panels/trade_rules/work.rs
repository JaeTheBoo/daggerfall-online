//! The Work tab's guild writs, guild contracts and commissions (src/ui/workTab.js createWorkTab: entries,
//! guildWritCard, contractCard, commissionCard, yoursNode's lines) over the writs' list the service answered. The
//! acts (Deliver, Withdraw, Fill, Decline) are intents the host sends through the writs' book; the pay is the service's.

use dfo_economy::market::{marks_text, sale_tax};
use serde_json::Value;

/// workTab.js WORK_ARM_MS: how long a Decline stays armed after its first press.
pub const WORK_ARM_MS: f64 = 4000.0;
const QUALITY_NAMES: [&str; 5] = ["Crude", "Standard", "Fine", "Superior", "Masterwork"];

fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn int(x: f64) -> String {
    let t = (x.abs() as i64).to_string();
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

/// workTab.js writLeftText.
pub fn writ_left_text(at_s: f64, now_s: f64) -> String {
    let d = at_s - now_s;
    if d <= 0.0 {
        return "ended".into();
    }
    let plural = |k: f64, one: &str| format!("{} {one}{} left", int(k), if k == 1.0 { "" } else { "s" });
    if d >= 86400.0 {
        plural((d / 86400.0).floor(), "day")
    } else if d >= 3600.0 {
        plural((d / 3600.0).floor(), "hour")
    } else {
        "under an hour left".into()
    }
}

/// workTab.js commissionPieceText: "a Mithril Longsword, Fine or better".
pub fn commission_piece_text(c: &Value, recipe_name: &dyn Fn(&str) -> String) -> String {
    let name = recipe_name(s(c, "recipe"));
    let article = if name.chars().next().is_some_and(|ch| "AEIOUaeiou".contains(ch)) { "an" } else { "a" };
    match c.get("quality").and_then(Value::as_u64) {
        Some(q) => format!("{article} {name}, {} or better", QUALITY_NAMES.get(q as usize).unwrap_or(&"?")),
        None => format!("{article} {name}"),
    }
}

/// workTab.js paidText.
pub fn paid_text(pay: f64, tax: f64) -> String {
    if tax > 0.0 {
        format!("{} struck to your account ({} tax taken)", marks_text(pay), marks_text(tax))
    } else {
        format!("{} struck to your account", marks_text(pay))
    }
}

/// workTab.js seatWritPlace (lower case, as "for ..." says it).
fn seat_writ_place(name: &str, camp: bool) -> String {
    match (camp, name.is_empty()) {
        (true, true) => "the Siege Camp at the seat".into(),
        (true, false) => format!("the Siege Camp at {name}"),
        (false, true) => "the seat's stockpile".into(),
        (false, false) => format!("{name}{} stockpile", if name.to_lowercase().ends_with('s') { "'" } else { "'s" }),
    }
}

// writLaw.js writDeliverMay and contractPaidMay: no rank, or a rank without the guild's writ powers (WRIT_POWERS: 0, 1)
fn rank_free(rank: Option<i64>) -> bool {
    rank.is_none_or(|r| !(0..=1).contains(&r))
}

fn guild_name(g: &Value) -> String {
    match (g.get("name").and_then(Value::as_str), g.get("tag").and_then(Value::as_str)) {
        (Some(nm), Some(t)) if !t.is_empty() => format!("{nm} [{t}]"),
        (Some(nm), _) => nm.to_string(),
        _ => "A guild".into(),
    }
}

/// A card's kind (workSift.js WorkEntry kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    Guild,
    Contract,
    Commission,
}

/// A press a card offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkPress {
    /// Deliver up to `most` units to guild writ `id` (the field starts at the typed count or `most`).
    Deliver {
        id: String,
        most: i64,
    },
    Withdraw {
        id: String,
    },
    WithdrawContract {
        id: String,
    },
    /// A commission's Fill (the piece the host picks), and its Decline (armed: the second press sends it).
    Fill {
        id: String,
    },
    Decline {
        id: String,
        armed: bool,
    },
    /// Withdraw my own commission.
    Cancel {
        id: String,
    },
}

/// One card of the Work tab (workTab.js entries' entry and its card's words).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkCard {
    pub kind: WorkKind,
    pub open: bool,
    /// Fillable now (the bar's "Only what I can fill").
    pub fill: bool,
    pub pay: f64,
    pub ends: f64,
    pub name: String,
    pub title: String,
    pub need: String,
    pub pay_line: String,
    pub left: String,
    /// The bar's words when no press stands (why not, or how it is earned).
    pub note: String,
    pub presses: Vec<WorkPress>,
}

/// What the cards read of the player's side.
pub struct WorkSide<'a> {
    /// The Stores' (and carried) count of a material.
    pub held: &'a dyn Fn(&str) -> i64,
    /// A material's name counted (`countName`).
    pub count_name: &'a dyn Fn(&str, f64) -> String,
    pub region_name_of: &'a dyn Fn(f64) -> String,
    pub recipe_name: &'a dyn Fn(&str) -> String,
    /// The pieces in the save that answer a commission (workTab.js `w.pieces(c).length`).
    pub pieces_for: &'a dyn Fn(&Value) -> usize,
    pub now_s: f64,
    /// The Decline armed: (commission id, when, ms) and the clock now, ms.
    pub armed: Option<(&'a str, f64)>,
    pub now_ms: f64,
}

/// workTab.js entries(data): this region's guild writs, contracts and commissions as cards; none while the
/// service says they are not this account's (`writsOpen`).
pub fn work_cards(data: &Value, w: &WorkSide) -> Vec<WorkCard> {
    if data.get("writsOpen") != Some(&Value::Bool(true)) {
        return Vec::new();
    }
    let my_guild = data.get("guild").filter(|g| g.is_object());
    let my_rank = my_guild.and_then(|g| g.get("rank")).and_then(Value::as_i64);
    let same_guild = |x: &Value| my_guild.is_some_and(|g| g.get("id") == x.get("guild").and_then(|xg| xg.get("id")));
    let may_deliver = |x: &Value| !same_guild(x) || rank_free(my_rank);
    let id_of = |x: &Value| x.get("id").map(|v| v.as_str().map_or(v.to_string(), str::to_string)).unwrap_or_default();
    let mut out = Vec::new();
    for x in arr(data, "guildWrits") {
        let open = s(x, "state") == "open";
        let mat = s(x, "material");
        let held = (w.held)(mat);
        let left_units = n(x, "left");
        let room = x.get("room").and_then(Value::as_i64);
        // workTab.js guildWritMost
        let most = (left_units as i64).min(held).min(room.unwrap_or(i64::MAX));
        let gname = guild_name(&x["guild"]);
        let material = (w.count_name)(mat, left_units);
        let need = if x.get("seat").is_some_and(|v| !v.is_null()) {
            let place = seat_writ_place(s(x, "seatName"), x.get("camp").and_then(Value::as_bool) == Some(true));
            format!("{gname} needs {} more {material} for {place}", int(left_units))
        } else {
            format!("{gname} needs {} more {material}", int(left_units))
        };
        let mut presses = Vec::new();
        let mut note = String::new();
        if open && !may_deliver(x) {
            note = "Officers and the Guildmaster do not deliver to their own guild's writs.".into();
        } else if open && most > 0 {
            presses.push(WorkPress::Deliver { id: id_of(x), most });
        } else if open {
            note = if held > 0 {
                "The guild's Stores can take no more of it.".into()
            } else {
                "Your Stores hold none of it.".into()
            };
        }
        if x.get("may").and_then(Value::as_bool) == Some(true) {
            presses.push(WorkPress::Withdraw { id: id_of(x) });
        }
        out.push(WorkCard {
            kind: WorkKind::Guild,
            open,
            fill: open && may_deliver(x) && most > 0,
            pay: n(x, "pay") * left_units,
            ends: n(x, "expiresAt"),
            name: (w.count_name)(mat, 2.0),
            title: if x.get("seat").is_some_and(|v| !v.is_null()) { "Seat writ" } else { "Guild writ" }.into(),
            need,
            pay_line: format!(
                "Pays {} each - {} / {} delivered",
                marks_text(n(x, "pay")),
                int(n(x, "units") - left_units),
                int(n(x, "units"))
            ),
            left: writ_left_text(n(x, "expiresAt"), w.now_s),
            note,
            presses,
        });
    }
    for x in arr(data, "contracts") {
        let gname = guild_name(&x["guild"]);
        let own = same_guild(x) && !rank_free(my_rank);
        let left_n = n(x, "left");
        out.push(WorkCard {
            kind: WorkKind::Contract,
            open: s(x, "state") == "open",
            fill: false,
            pay: n(x, "pay"),
            ends: n(x, "expiresAt"),
            name: gname.clone(),
            title: "Guild contract".into(),
            need: format!("{gname} pays the defenders of {}'s towns against raiders", (w.region_name_of)(n(x, "region"))),
            pay_line: format!(
                "{} each - {} {} left of {}",
                marks_text(n(x, "pay")),
                int(left_n),
                if left_n == 1.0 { "defender" } else { "defenders" },
                int(n(x, "deeds"))
            ),
            left: writ_left_text(n(x, "expiresAt"), w.now_s),
            note: if own {
                "Officers and the Guildmaster are not paid by their own guild's contracts.".into()
            } else {
                format!(
                    "Hit a raider in a town here and stay until the town is cleansed. You are paid when the raid is counted, less {} tax.",
                    marks_text(sale_tax(n(x, "pay")))
                )
            },
            presses: if x.get("may").and_then(Value::as_bool) == Some(true) {
                vec![WorkPress::WithdrawContract { id: id_of(x) }]
            } else {
                vec![]
            },
        });
    }
    for c in arr(data, "commissions") {
        let open = s(c, "state") == "open";
        let for_me = c.get("forMe").and_then(Value::as_bool) == Some(true);
        let piece = commission_piece_text(c, w.recipe_name);
        let id = id_of(c);
        let mut presses = Vec::new();
        if open && for_me {
            presses.push(WorkPress::Fill { id: id.clone() });
            let armed = w.armed.is_some_and(|(a, at)| a == id && w.now_ms - at < WORK_ARM_MS);
            presses.push(WorkPress::Decline { id: id.clone(), armed });
        }
        if open && c.get("mine").and_then(Value::as_bool) == Some(true) {
            presses.push(WorkPress::Cancel { id: id.clone() });
        }
        out.push(WorkCard {
            kind: WorkKind::Commission,
            open,
            fill: open && for_me && (w.pieces_for)(c) > 0,
            pay: n(c, "pay"),
            ends: n(c, "expiresAt"),
            name: (w.recipe_name)(s(c, "recipe")),
            title: "Commission".into(),
            need: match c.get("crafter").and_then(Value::as_str) {
                Some(cr) => format!("For {cr} only: {piece}"),
                None => format!("For a crafter only: {piece}"),
            },
            pay_line: match c.get("poster").and_then(Value::as_str).filter(|p| !p.is_empty()) {
                Some(p) => format!("Pays {} - from {p}", marks_text(n(c, "pay"))),
                None => format!("Pays {}", marks_text(n(c, "pay"))),
            },
            left: writ_left_text(n(c, "expiresAt"), w.now_s),
            note: String::new(),
            presses,
        });
    }
    out
}

/// workTab.js node(data)'s openers: which forms this account may open (a guild writ, a guild contract, a commission).
pub fn work_forms(data: &Value) -> Vec<&'static str> {
    if data.get("writsOpen") != Some(&Value::Bool(true)) {
        return Vec::new();
    }
    let g = data.get("guild").filter(|g| g.is_object());
    let mut out = Vec::new();
    if g.is_some_and(|g| g.get("mayPost").and_then(Value::as_bool) == Some(true)) {
        out.push("Post a guild writ");
    }
    if g.is_some() && data.get("contractPost") == Some(&Value::Bool(true)) {
        out.push("Post a guild contract");
    }
    out.push("Commission a piece");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_cards_say_the_writs() {
        let held = |_: &str| 30;
        let count = |m: &str, _n: f64| m.to_string();
        let region = |_r: f64| "Wayrest".to_string();
        let recipe = |r: &str| r.to_string();
        let pieces = |_c: &Value| 0;
        let side = WorkSide {
            held: &held,
            count_name: &count,
            region_name_of: &region,
            recipe_name: &recipe,
            pieces_for: &pieces,
            now_s: 0.0,
            armed: Some(("c1", 0.0)),
            now_ms: 1000.0,
        };
        let data = json!({"writsOpen": true, "guild": {"id": "g1", "rank": 3},
            "guildWrits": [{"id": "w1", "state": "open", "material": "ore", "left": 50, "units": 80, "pay": 3,
                "room": 20, "expiresAt": 90000, "guild": {"id": "g2", "name": "Smiths", "tag": "SM"}}],
            "contracts": [{"id": "k1", "state": "open", "pay": 20, "left": 1, "deeds": 5, "region": 2, "guild": {"id": "g1", "name": "Mine"}}],
            "commissions": [{"id": "c1", "state": "open", "forMe": true, "recipe": "Axe", "quality": 2, "pay": 100}]});
        let c = work_cards(&data, &side);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].need, "Smiths [SM] needs 50 more ore");
        assert_eq!(c[0].presses[0], WorkPress::Deliver { id: "w1".into(), most: 20 });
        assert_eq!(c[0].left, "1 day left");
        assert!(c[1].pay_line.contains("1 defender left of 5"));
        assert_eq!(c[2].need, "For a crafter only: an Axe, Fine or better");
        assert!(c[2].presses.contains(&WorkPress::Decline { id: "c1".into(), armed: true }));
        assert!(work_cards(&json!({}), &side).is_empty());
        assert_eq!(work_forms(&data), vec!["Commission a piece"]);
    }
}
