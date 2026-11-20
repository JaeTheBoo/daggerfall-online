//! The card panels' rules and words (`src/ui/card/cardTableHud.js`, `src/ui/card/cardBinderPage.js`): the quick stakes
//! and raise sizes, the showdown's winners and lines, each event's log line, the relay's refusals in words, and the
//! binder's deck refusals. The panels' layout, painting and `cardHudModel`'s rows are the UI crate's.

use serde_json::Value;

use super::js::{as_num, round, strict_eq, truthy};

/// A quick pick: a label and the amount a press sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub label: &'static str,
    pub value: i64,
}

/// `src/ui/card/cardTableHud.js` `buyInPicks`: the buy-in's floor and ceiling, none when the two are one.
pub fn buy_in_picks(b: Option<super::session::BuyIn>) -> Vec<Pick> {
    match b {
        Some(b) if b.max > b.min => vec![Pick { label: "Min", value: b.min }, Pick { label: "Max", value: b.max }],
        _ => Vec::new(),
    }
}

/// `src/ui/card/cardTableHud.js` `raisePicks`: half the pot and the pot, as a raise TO, on the slider's step, strictly
/// inside the law's range, one per amount.
pub fn raise_picks(
    raise: super::law::RaiseRange,
    current_bet: f64,
    call: f64,
    pot: f64,
    step: f64,
) -> Vec<(&'static str, f64)> {
    // `step | 0`: ToInt32
    let int32 = if step.is_finite() { (step.trunc() as i64 as i32) as f64 } else { 0.0 };
    let s = 1f64.max(int32);
    let (min, max) = (raise.min as f64, raise.max as f64);
    let mut out: Vec<(&'static str, f64)> = Vec::new();
    for (label, add) in [("½ pot", ((pot + call) / 2.0).floor()), ("Pot", pot + call)] {
        let to = max.min(min + round((current_bet + add - min) / s) * s);
        if to > min && to < max && !out.iter().any(|p| p.1 == to) {
            out.push((label, to));
        }
    }
    out
}

/// A showdown's contested pot won: the pot's index, its chips, the winners' table seats, the shown hand's category.
#[derive(Clone, Debug, PartialEq)]
pub struct Winner {
    pub pot: usize,
    pub amount: Value,
    pub seats: Vec<Value>,
    pub cat: Option<Value>,
}

/// `src/ui/card/cardTableHud.js` `showdownWinners`: only a contested pot is won. `sd` a showdown event (or kept one).
pub fn showdown_winners(sd: &Value) -> Vec<Winner> {
    let result = sd.get("result");
    let shown = truthy(result.and_then(|r| r.get("shown")));
    let pots: Vec<(usize, &Value)> = result
        .and_then(|r| r.get("pots"))
        .and_then(Value::as_array)
        .map(|p| p.iter().enumerate().collect())
        .unwrap_or_default();
    let contested: Vec<(usize, &Value)> = if shown {
        pots.into_iter()
            .filter(|(_, p)| p.get("eligible").and_then(Value::as_array).is_some_and(|e| e.len() > 1))
            .collect()
    } else {
        pots.into_iter().take(1).collect()
    };
    contested
        .into_iter()
        .map(|(i, p)| {
            let winners: Vec<Value> = p.get("winners").and_then(Value::as_array).cloned().unwrap_or_default();
            let seats = winners
                .iter()
                .map(|k| {
                    k.as_u64()
                        .and_then(|k| sd.get("seats").and_then(|s| s.get(k as usize)))
                        .filter(|v| !v.is_null())
                        .cloned()
                        .unwrap_or_else(|| k.clone())
                })
                .collect();
            let cat = (shown && !winners.is_empty())
                .then(|| {
                    let key = winners[0].as_u64().map(|k| k.to_string()).unwrap_or_default();
                    result.and_then(|r| r.get("hands")).and_then(|h| h.get(key)).and_then(|h| h.get("cat")).cloned()
                })
                .flatten()
                .filter(|c| !c.is_null());
            Winner { pot: i, amount: p.get("amount").cloned().unwrap_or(Value::Null), seats, cat }
        })
        .collect()
}

/// `src/ui/card/cardTableHud.js` `HAND_SAID`: a hand as the log says it.
pub const HAND_SAID: [&str; 9] = [
    "high card",
    "a pair",
    "two pair",
    "three of a kind",
    "a straight",
    "a flush",
    "a full house",
    "four of a kind",
    "a straight flush",
];

/// A JSON value as a JS template literal writes it.
fn say(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(x) if super::js::is_safe_integer(x) => (x as i64).to_string(),
            Some(x) => x.to_string(),
            None => n.to_string(),
        },
        Some(other) => other.to_string(),
    }
}

/// `names[i] ?? fallback` for a seat number.
fn name_at(names: &[String], i: Option<&Value>, fallback: &str) -> String {
    as_num(i)
        .filter(|x| super::js::is_integer(*x) && *x >= 0.0)
        .and_then(|x| names.get(x as usize))
        .cloned()
        .unwrap_or_else(|| fallback.into())
}

/// `src/ui/card/cardTableHud.js` `showdownLine`: who took which pot, and with what (`you` said as "You").
pub fn showdown_line(sd: &Value, names: &[String], you: i64) -> String {
    let you_v = Value::from(you);
    let lines: Vec<String> = showdown_winners(sd)
        .iter()
        .enumerate()
        .map(|(n, w)| {
            let who: Vec<String> =
                w.seats
                    .iter()
                    .map(|i| {
                        if strict_eq(Some(i), Some(&you_v)) {
                            "You".into()
                        } else {
                            name_at(names, Some(i), "Someone")
                        }
                    })
                    .collect();
            let verb = if who.len() != 1 {
                "split"
            } else if strict_eq(w.seats.first(), Some(&you_v)) {
                "take"
            } else {
                "takes"
            };
            let what = if n == 0 { "the pot" } else { "a side pot" };
            let how = match &w.cat {
                Some(c) => format!(
                    " with {}",
                    as_num(Some(c)).and_then(|c| HAND_SAID.get(c as usize).copied()).unwrap_or("undefined")
                ),
                None => String::new(),
            };
            format!("{} {verb} {what}{how}.", who.join(" and "))
        })
        .collect();
    if lines.is_empty() {
        "The hand is over.".into()
    } else {
        lines.join(" ")
    }
}

/// `src/ui/card/cardTableHud.js` `HOLDEM_REFUSALS`: the relay's refusals as the panel says them.
pub const HOLDEM_REFUSALS: [(&str, &str); 23] = [
    ("other game", "Another game is being played at this table."),
    ("taken", "That chair is taken."),
    ("seated", "You already sit at this table."),
    ("not your turn", "It is not your turn."),
    ("refused", "The table refused that."),
    ("no table", "The table has closed."),
    ("bad table", "The table cannot open."),
    ("no such chair", "No such chair."),
    ("no hand", "No hand is being played."),
    ("table differs", "That table is set up for different seats or stakes."),
    ("account seated", "You already sit at a table here."),
    ("busy", "The table is busy. Try again."),
    ("gold table", "That table plays for gold. Only a realm character can stake there."),
    ("friendly table", "That table plays for chips."),
    ("bad stake", "That stake is outside the table's buy-in."),
    ("stake spent", "That stake has been spent. Buy in again to sit."),
    ("stake refused", "The table will not take that stake."),
    ("stake elsewhere", "That stake was for another table. It has been returned to you."),
    ("stakes closed", "The table cannot take stakes right now."),
    ("stake too old", "That stake is too old to return here."),
    ("cashed out", "Your stake there has been returned. Buy in again to sit."),
    ("in hand", "Top up between hands."),
    ("not seated", "You are not seated at that table."),
];

/// `HOLDEM_REFUSALS[word]`.
pub fn holdem_refusal(word: &str) -> Option<&'static str> {
    HOLDEM_REFUSALS.iter().find(|r| r.0 == word).map(|r| r.1)
}

/// `src/ui/card/cardTableHud.js` `eventLine`: a one-line account of an event for the panel's log (`you` the player's
/// seat, said in the second person). `e` a session event (serialised) or a relay's.
pub fn event_line(e: &Value, names: &[String], you: i64) -> String {
    let you_v = Value::from(you);
    let me = strict_eq(e.get("seat"), Some(&you_v));
    let who = if me { "You".to_string() } else { name_at(names, e.get("seat"), "Someone") };
    let s = if me { "" } else { "s" };
    let pick = |a: &'static str, b: &'static str| if me { a } else { b };
    let name = say(e.get("name"));
    match e.get("t").and_then(Value::as_str) {
        Some("hand") => {
            let deals = if strict_eq(e.get("button"), Some(&you_v)) {
                "you deal".to_string()
            } else {
                format!("{} deals", name_at(names, e.get("button"), "someone"))
            };
            format!("Hand {}: {deals}.", say(e.get("hand")))
        }
        Some("act") => {
            let kind = say(e.get("type"));
            if truthy(e.get("timeout")) {
                let what = if kind == "check" { pick("check", "checks") } else { pick("fold", "folds") };
                return format!("{who} {} out of time and {what}.", pick("are", "is"));
            }
            if truthy(e.get("allIn")) {
                let paid = as_num(e.get("paid"))
                    .filter(|p| *p > 0.0)
                    .map_or(String::new(), |_| format!(" ({})", say(e.get("paid"))));
                return format!("{who} {} all in{paid}.", pick("go", "goes"));
            }
            match kind.as_str() {
                "raise" if truthy(e.get("bet")) => format!("{who} bet{s} {}.", say(e.get("to"))),
                "raise" => format!("{who} raise{s} to {}.", say(e.get("to"))),
                "call" => format!("{who} call{s} {}.", say(e.get("paid"))),
                _ => format!("{who} {kind}{s}."),
            }
        }
        Some("street") => format!("The {}.", say(e.get("street"))),
        Some("showdown") => showdown_line(e, names, you),
        Some("leave") => {
            let broke = e.get("broke");
            match (broke, me) {
                (None, _) => format!("{name} is broke and leaves for the night."),
                (Some(b), true) if truthy(Some(b)) => "You are out of chips and stand up.".into(),
                (Some(_), true) => "You stand up.".into(),
                (Some(b), false) if truthy(Some(b)) => format!("{name} is out of chips and stands up."),
                (Some(_), false) => format!("{name} stands up."),
            }
        }
        Some("sit") => {
            if me {
                "You sit down.".into()
            } else {
                format!("{name} sits down.")
            }
        }
        Some("topup") => {
            if me {
                format!("You top up by {} gold.", say(e.get("amount")))
            } else {
                format!("{name} tops up by {}.", say(e.get("amount")))
            }
        }
        Some("over") => match e.get("why").and_then(Value::as_str) {
            Some("broke") => "You are broke.".into(),
            Some("empty") => "The table has emptied.".into(),
            _ => "You stand up.".into(),
        },
        _ => String::new(),
    }
}

/// `src/ui/card/cardBinderPage.js` `DECK_REFUSAL_WORDS`: the rules' and the pack's refusals of a deck, in words.
pub const DECK_REFUSAL_WORDS: [(&str, &str); 5] = [
    ("size", "A deck holds exactly 30 cards."),
    ("copies", "At most two of one card."),
    ("legendary", "At most one of a Legendary or rarer card."),
    ("unknown card", "The deck holds an unknown card."),
    ("not held", "Your binder does not hold every card this deck names."),
];

// shortcut: private copy of src/net/iliac/iliacCards.js:ILIAC_TIERS and src/net/iliac/iliacHand.js:ILIAC_COPIES_MAX,
// ILIAC_LEGENDARY_COPIES_MAX (owned by the Iliac port), dedupe at merge.
const ILIAC_TIERS: [&str; 7] = ["common", "magic", "rare", "legendary", "aetheric", "artifact", "gilded"];

/// `src/ui/card/cardBinderPage.js` `copiesAllowed`: how many of a card of `tier` a deck may hold.
pub fn copies_allowed(tier: Option<&str>) -> u32 {
    let at = |t: &str| ILIAC_TIERS.iter().position(|x| *x == t).map_or(-1, |i| i as i32);
    if tier.map_or(-1, at) >= at("legendary") {
        1
    } else {
        2
    }
}
