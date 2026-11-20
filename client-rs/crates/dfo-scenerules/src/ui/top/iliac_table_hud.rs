//! The Iliac Hand table's words and checks (`src/ui/iliacTableHud.js`): what a staged play costs the viewer, why
//! the table would refuse it (said before the intent is sent; the relay referees), the result and the season board
//! said. The panel's drawing is the drawing thread's. `view` is the relay's table view, as the wire carries it.

use dfo_realm::iliac::cards::{card_by_value, card_rules, Card};
use dfo_realm::iliac::hand::{ILIAC_HAND_MAX, ILIAC_HOLDINGS};
use serde_json::{json, Value};

use crate::js::{ge, max, strict_eq, template_string, to_number, truthy, value_to_string};

/// `TEMPER_WORDS`: a regular's temper, said.
pub const TEMPER_WORDS: [(&str, &str); 3] = [("tight", "careful"), ("loose", "reckless"), ("bluffer", "sly")];

/// `ILIAC_REFUSAL_WORDS`: a refusal's code, said.
pub const ILIAC_REFUSAL_WORDS: [(&str, &str); 8] = [
    ("over", "The game is over."),
    ("committed", "You have committed this turn."),
    ("shape", "That is not a valid play."),
    ("hand", "That card is not in your hand."),
    ("holding", "No such holding."),
    ("spell", "Spells cannot be played there."),
    ("magicka", "Not enough magicka."),
    ("room", "No room on your side there."),
];

/// A field read as an array index.
fn idx(v: &Value) -> Option<usize> {
    v.as_f64().filter(|x| x.fract() == 0.0 && *x >= 0.0).map(|x| x as usize)
}

/// `obj[key]` for an array read by a JS value key: a whole number, or a string that is one's canonical form.
fn at_key<'a>(arr: &'a Value, key: &Value) -> Option<&'a Value> {
    let i = match key {
        Value::String(k) => k.parse::<usize>().ok().filter(|i| i.to_string() == *k),
        k => idx(k),
    }?;
    arr.get(i)
}

/// `1 - viewer`: the other seat, a number whatever the viewer's type.
fn other(me: &Value) -> Value {
    json!(1.0 - to_number(Some(me)))
}

/// The discounts the ongoing text of `card` gives a card of `kind`.
fn discount(card: Option<&Card>, kind: &str) -> f64 {
    card.map_or(0.0, |c| {
        c.fx.iter()
            .filter(|f| f.on == "ongoing" && f.verb == "discount" && f.kind.as_deref() == Some(kind))
            .fold(0.0, |s, f| s + f.n.unwrap_or(f64::NAN))
    })
}

/// `viewCostOf(view, card, h)`: what `card` costs the viewer at holding `h`: its cost less the holding's discount
/// and his own face-up cards' discounts for its kind, never below 0.
pub fn view_cost_of(view: &Value, card: &Card, h: usize) -> f64 {
    let p = idx(&view["viewer"]).unwrap_or(0);
    let holdings = view["holdings"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut off = discount(holdings.get(h).and_then(|x| card_by_value(x.get("id"))), &card.kind);
    for hd in holdings {
        for c in hd["sides"][p].as_array().map(Vec::as_slice).unwrap_or_default() {
            if truthy(c.get("down")) {
                continue;
            }
            let id = match c.get("form") {
                None | Some(Value::Null) => c.get("id"),
                f => f,
            };
            off += discount(card_by_value(id), &card.kind);
        }
    }
    max(0.0, card.cost as f64 - off)
}

/// `stagedSpend(view, plays)`: the magicka the staged plays cost, each `{ card, holding }` a hand index and a holding.
pub fn staged_spend(view: &Value, plays: &[Value]) -> f64 {
    let me = idx(&view["viewer"]).unwrap_or(0);
    plays
        .iter()
        .map(|x| {
            let id = idx(&x["card"]).and_then(|i| view["players"][me]["hand"].get(i)).and_then(|c| c.get("id"));
            match card_by_value(id.filter(|v| truthy(Some(v)))) {
                Some(c) => view_cost_of(view, c, idx(&x["holding"]).unwrap_or(usize::MAX)),
                None => 0.0,
            }
        })
        // fold from +0: JS's reduce starts at 0, std's sum at -0
        .fold(0.0, |s, x| s + x)
}

/// `stagedRefusal(view, plays)`: why the viewer may not commit `plays` (a code of `ILIAC_REFUSAL_WORDS`), or None.
pub fn staged_refusal(view: &Value, plays: &Value) -> Option<&'static str> {
    if !truthy(Some(view)) || truthy(view.get("over")) {
        return Some("over");
    }
    let me = &view["players"][idx(&view["viewer"]).unwrap_or(usize::MAX)];
    let Some(hand) = me.get("hand").filter(|h| truthy(Some(h))) else { return Some("over") };
    if truthy(me.get("committed")) {
        return Some("committed");
    }
    let Some(plays) = plays.as_array().filter(|p| p.len() <= ILIAC_HAND_MAX) else { return Some("shape") };
    let hand_len = hand.as_array().map_or(0, Vec::len) as f64;
    let mut seen: Vec<f64> = Vec::new();
    let mut units = [0usize; ILIAC_HOLDINGS];
    for x in plays {
        let int = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|n| n.is_finite() && n.fract() == 0.0);
        let (Some(c), Some(h)) = (int(x.get("card")), int(x.get("holding"))) else { return Some("shape") };
        if c < 0.0 || c >= hand_len || seen.contains(&c) {
            return Some("hand");
        }
        if h < 0.0 || h >= ILIAC_HOLDINGS as f64 {
            return Some("holding");
        }
        seen.push(c);
        let card = card_by_value(hand[c as usize].get("id"));
        if card.is_some_and(|k| k.kind == "spell") {
            let holding = card_by_value(view["holdings"][h as usize].get("id"));
            if holding.is_some_and(|k| k.fx.iter().any(|f| f.on == "ongoing" && f.verb == "nospell")) {
                return Some("spell");
            }
        } else {
            units[h as usize] += 1;
        }
    }
    if staged_spend(view, plays) > to_number(me.get("magicka")) {
        return Some("magicka");
    }
    let viewer = idx(&view["viewer"]).unwrap_or(0);
    for (h, n) in units.iter().enumerate() {
        let hd = &view["holdings"][h];
        let mine = hd["sides"][viewer].as_array().map_or(0, Vec::len) as f64;
        if *n as f64 > to_number(hd.get("room")) - mine {
            return Some("room");
        }
    }
    None
}

/// `iliacFace(c)` (no extra fields): the face a table card shows.
pub fn iliac_face(c: &Value) -> Value {
    if !truthy(Some(c)) || (truthy(c.get("down")) && !truthy(c.get("id"))) {
        return json!({ "id": null, "name": "Face down", "title": "A card face down" });
    }
    let id = match c.get("form") {
        None | Some(Value::Null) => c.get("id"),
        f => f,
    };
    let card = card_by_value(id);
    let mut out = json!({
        "id": card.map(|k| k.id.clone()),
        "name": card.map_or("?".into(), |k| k.name.clone()),
        "power": match c.get("power") { None | Some(Value::Null) => json!(card.map_or(0, |k| k.power)), Some(p) => p.clone() },
        "cost": card.map_or(0, |k| k.cost),
        "title": card.map_or("?".into(), |k| format!("{} - {}", k.name, card_rules(&json!({ "id": k.id })))),
    });
    if truthy(c.get("down")) {
        out["down"] = json!(true);
    }
    out
}

/// `resultLine(view, end)`: the result said ('' while there is none).
pub fn result_line(view: &Value, end: &str) -> String {
    match end {
        "left" => return "You concede the game.".into(),
        "won-left" => return "Your opponent concedes. You win.".into(),
        "void" => return "No contest. The game is called off.".into(),
        _ => {}
    }
    let r = &view["result"];
    if !truthy(Some(r)) {
        return String::new();
    }
    // `view.viewer ?? 0`, kept as the JS value: a string seat matches no number under ===
    let me = match view.get("viewer") {
        None | Some(Value::Null) => json!(0),
        Some(v) => v.clone(),
    };
    let them = other(&me);
    let held_by =
        |who: &Value| r["held"].as_array().map_or(0, |a| a.iter().filter(|x| strict_eq(Some(x), Some(who))).count());
    let (held, theirs) = (held_by(&me), held_by(&them));
    let total = |who: &Value| template_string(at_key(&r["total"], who));
    if r["winner"].is_null() {
        return format!("A draw: {held} holdings each, and {} power to {}.", total(&me), total(&them));
    }
    let won = strict_eq(r.get("winner"), Some(&me));
    let say = if won { "You win" } else { "You lose" };
    if r["by"].as_str() == Some("holdings") {
        format!("{say} - {} of three holdings {}.", if won { held } else { theirs }, if won { "held" } else { "lost" })
    } else {
        format!("{say} on power, {} to {}.", total(&me), total(&them))
    }
}

/// `holdingLead(view, h)`: who leads holding `h` ("mine", "theirs", or None for a tie or a decided holding held
/// by nobody).
pub fn holding_lead(view: &Value, h: usize) -> Option<&'static str> {
    // `view?.viewer >= 0 ? view.viewer : 0`: undefined fails the test, null passes it (null reads 0)
    let viewer = view.get("viewer");
    let me = match viewer {
        Some(v) if ge(Some(v), Some(&json!(0))) => v.clone(),
        _ => json!(0),
    };
    let them = other(&me);
    let held = view["result"]["held"].get(h);
    if strict_eq(held, Some(&me)) {
        return Some("mine");
    }
    if strict_eq(held, Some(&them)) {
        return Some("theirs");
    }
    if truthy(view.get("result")) {
        return None;
    }
    let p = &view["holdings"][h]["power"];
    let (mine, theirs) = if p.is_null() {
        (0.0, 0.0)
    } else {
        let at = |w: &Value| at_key(p, w).map_or(f64::NAN, |v| to_number(Some(v)));
        (at(&me), at(&them))
    };
    if mine > theirs {
        Some("mine")
    } else if theirs > mine {
        Some("theirs")
    } else {
        None
    }
}

/// `iliacOutcome(view, end)`: the game's end for the viewer (won, lost, drawn, void), None for a watcher or an
/// open game.
pub fn iliac_outcome(view: &Value, end: &str) -> Option<&'static str> {
    if truthy(Some(view)) && !ge(view.get("viewer"), Some(&json!(0))) {
        return None;
    }
    match end {
        "left" => return Some("lost"),
        "won-left" => return Some("won"),
        "void" => return Some("void"),
        _ => {}
    }
    let r = &view["result"];
    if !truthy(Some(r)) {
        return None;
    }
    Some(if r["winner"].is_null() {
        "drawn"
    } else if strict_eq(r.get("winner"), view.get("viewer")) {
        "won"
    } else {
        "lost"
    })
}

/// `x ?? d` said as a template does.
fn or_q(v: Option<&Value>, d: &str) -> String {
    match v {
        None | Some(Value::Null) => d.into(),
        Some(x) => value_to_string(x),
    }
}

/// `boardLines(b)`: the season board's lines.
pub fn board_lines(b: &Value) -> Vec<String> {
    if !truthy(Some(b)) {
        return Vec::new();
    }
    if truthy(b.get("error")) {
        return vec![value_to_string(&b["error"])];
    }
    let row = |r: &Value| {
        format!(
            "{}. {} - {} ({}-{}-{}){}",
            template_string(r.get("rank")),
            or_q(r.get("name"), "?"),
            template_string(r.get("rating")),
            template_string(r.get("wins")),
            template_string(r.get("losses")),
            template_string(r.get("draws")),
            if truthy(r.get("you")) { " - you" } else { "" }
        )
    };
    let mut out =
        vec![format!("Season {}, day {}.", or_q(b["season"].get("n"), "?"), or_q(b["season"].get("day"), "?"))];
    let rows = b["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
    if rows.is_empty() {
        out.push("No ranked game has been played this season.".into());
    }
    out.extend(rows.iter().map(row));
    if truthy(b.get("pinned")) {
        out.push("...".into());
        out.push(row(&b["pinned"]));
    }
    out.push(if truthy(b.get("champion")) {
        format!("Iliac Champion: {}.", template_string(b["champion"].get("name")))
    } else {
        format!(
            "No Iliac Champion yet. The top player needs {} games against {} different players.",
            or_q(b["titleNeeds"].get("games"), "10"),
            or_q(b["titleNeeds"].get("foes"), "5")
        )
    });
    if truthy(b.get("me")) {
        let games = &b["me"]["games"];
        out.push(format!(
            "Your rating {}, {} {} this season.",
            template_string(b["me"].get("rating")),
            template_string(b["me"].get("games")),
            if games.as_f64() == Some(1.0) { "game" } else { "games" }
        ));
    }
    out
}

/// `prizeLine(prize, other)`: the card a game paid or took ('' with none).
pub fn prize_line(prize: &Value, other: &str) -> String {
    if !truthy(prize.get("card")) {
        return String::new();
    }
    let name = card_by_value(prize.get("card")).map_or("a card", |c| c.name.as_str());
    if prize["from"].as_str() == Some("patron") {
        format!("{other} pays you a card: {name}.")
    } else {
        format!("{other} takes a card from your deck: {name}.")
    }
}
