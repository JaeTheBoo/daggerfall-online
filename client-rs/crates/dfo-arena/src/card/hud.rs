//! The card panels' rules and words (`src/ui/card/cardTableHud.js`, `src/ui/card/cardBinderPage.js`): the quick stakes
//! and raise sizes, the showdown's winners and lines, each event's log line, the relay's refusals in words, and the
//! binder's deck refusals, and the table panel's model (`cardHudModel`: what it shows and which presses are on). The
//! panels' layout and painting are the UI crate's.

use serde::{Deserialize, Serialize};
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

// ── THE TABLE PANEL'S MODEL ─────────────────────────────────────────────────────────────────────────────────────

/// The relay table's state as the panel reads it (`online` of `cardHudModel`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HudOnline {
    pub waiting: bool,
    /// Seconds left on my turn's clock (0 when none).
    pub clock: f64,
    pub error: Option<String>,
    /// `false` when no chair is free for the regulars; unsaid is yes.
    pub regulars: Option<bool>,
    pub gold: bool,
}

/// `cardHudModel`'s input. `view` is the table's view (the session's `view()` serialised, or the relay table's), `legal`
/// what the player may do now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HudIn {
    /// `buyin`, `playing` or `over`.
    pub phase: String,
    pub view: Option<Value>,
    pub legal: Option<Value>,
    pub buy_in: Option<super::session::BuyIn>,
    pub stakes: super::session::Stakes,
    pub friendly: bool,
    pub log: Vec<String>,
    pub why: Option<String>,
    pub refused: Option<String>,
    pub online: Option<HudOnline>,
    pub gold: bool,
    pub staking: bool,
    pub top_up: Option<f64>,
    pub iliac: bool,
    pub gambit: bool,
    pub pack_price: Option<f64>,
}

/// A press on the panel. A raise carries its slider (`min`, `max`, `step`, `picks`); All in its `to`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HudAction {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picks: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<f64>,
}

impl HudAction {
    fn plain(id: &str, label: impl Into<String>, enabled: bool) -> Self {
        HudAction {
            id: id.into(),
            label: label.into(),
            enabled,
            min: None,
            max: None,
            step: None,
            picks: None,
            to: None,
        }
    }
}

/// A seat on the panel. `cards` are card ids, -1 a card face down (the faces' words and colours are the render crate's,
/// `src/render/cardFaces.js`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HudSeat {
    pub name: Value,
    pub you: bool,
    pub stack: Value,
    pub bet: Value,
    pub button: bool,
    /// `gone`, `won`, `out`, `folded`, `all in`, `to act` or empty.
    pub state: String,
    pub cards: Vec<i64>,
}

/// The buy-in's slider.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HudBuyIn {
    pub min: i64,
    pub max: i64,
    pub value: i64,
    pub picks: Vec<Value>,
}

/// `src/ui/card/cardTableHud.js` `cardHudModel`'s answer: the panel as it stands. The buy-in phase carries `buy_in`;
/// the others `seats`, `pot`, `board`, `street` and `log`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudModel {
    pub phase: String,
    pub title: String,
    pub note: Option<String>,
    pub unit: String,
    /// `wait`, `warn`, `turn`, or none.
    pub tone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_in: Option<HudBuyIn>,
    pub message: String,
    pub actions: Vec<HudAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seats: Option<Vec<HudSeat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pot: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<Vec<String>>,
}

/// `src/ui/gambitTableWords.js` `playGambitWord` (its English words).
const PLAY_GAMBIT: &str = "Play The King's Gambit";

fn card_ids(v: Option<&Value>) -> Vec<i64> {
    v.and_then(Value::as_array).map_or_else(Vec::new, |a| {
        a.iter().map(|c| c.as_i64().filter(|c| super::law::is_card(*c)).unwrap_or(-1)).collect()
    })
}

fn sum_of(list: Option<&Value>, key: &str) -> f64 {
    list.and_then(Value::as_array).map_or(0.0, |a| a.iter().map(|x| as_num(x.get(key)).unwrap_or(f64::NAN)).sum())
}

/// `src/ui/card/cardTableHud.js` `cardHudModel`: the table's view as the rows, cards and presses the panel shows -
/// every label and every enabled flag decided here.
pub fn card_hud_model(p: &HudIn) -> HudModel {
    let unit = if p.friendly { "chips" } else { "gold" };
    let title = format!("Card table - {}/{} {unit}", p.stakes.sb, p.stakes.bb);
    let refused = p.refused.as_deref().filter(|r| !r.is_empty());
    let pack_price = p.pack_price.filter(|x| *x != 0.0 && !x.is_nan());
    let note = if p.gold {
        Some("A gold table. The realm holds your stake, and you keep what you have when you stand up.")
    } else if p.online.is_some() {
        Some("A friendly game with the room. No gold changes hands.")
    } else if p.friendly {
        Some("A friendly game. Online, no gold changes hands at a patrons' table.")
    } else {
        None
    }
    .map(String::from);
    let pack_label = |x: f64| format!("Buy a card pack ({} gold)", say(Some(&super::js::num(x))));
    if p.phase == "buyin" {
        let tone = if p.staking {
            Some("wait")
        } else if refused.is_some() || p.buy_in.is_none() {
            Some("warn")
        } else {
            None
        };
        let message = if p.staking {
            "The realm is holding your stake...".to_string()
        } else if let Some(r) = refused {
            let tail = p.buy_in.map_or(String::new(), |b| format!(" (Buy in for {}-{} {unit}.)", b.min, b.max));
            format!("{r}{tail}")
        } else if let Some(b) = p.buy_in {
            format!("Buy in for {}-{} {unit}.", b.min, b.max)
        } else {
            format!("You need {} {unit} to sit in at these stakes.", super::session::BUY_IN_MIN_BB * p.stakes.bb)
        };
        let mut actions = vec![HudAction::plain("deal", "Deal me in", p.buy_in.is_some() && !p.staking)];
        if p.iliac {
            actions.push(HudAction::plain("iliac", "Play Iliac Hand", !p.staking));
        }
        if p.gambit {
            actions.push(HudAction::plain("gambit", PLAY_GAMBIT, !p.staking));
        }
        if let Some(x) = pack_price {
            actions.push(HudAction::plain("pack", pack_label(x), !p.staking));
        }
        actions.push(HudAction::plain("stand", "Stand up", true));
        return HudModel {
            phase: p.phase.clone(),
            title,
            note,
            unit: unit.into(),
            tone: tone.map(String::from),
            buy_in: p.buy_in.map(|b| HudBuyIn {
                min: b.min,
                max: b.max,
                value: b.max.min(b.min.max(super::session::BUY_IN_START_BB * p.stakes.bb)),
                picks: buy_in_picks(Some(b))
                    .into_iter()
                    .map(|k| serde_json::json!({"label": k.label, "value": k.value}))
                    .collect(),
            }),
            message,
            actions,
            seats: None,
            pot: None,
            board: None,
            street: None,
            log: None,
        };
    }
    let view = p.view.as_ref();
    let legal = p.legal.as_ref().filter(|l| truthy(Some(l)));
    let hand = view.and_then(|v| v.get("hand")).filter(|h| truthy(Some(h)));
    let sd = if hand.is_none() { view.and_then(|v| v.get("showdown")).filter(|s| truthy(Some(s))) } else { None };
    let vseats: Vec<Value> = view.and_then(|v| v.get("seats")).and_then(Value::as_array).cloned().unwrap_or_default();
    let you = vseats.iter().position(|s| s.get("kind").and_then(Value::as_str) == Some("player"));
    let won: Vec<Value> =
        sd.map(|sd| showdown_winners(sd).into_iter().flat_map(|w| w.seats).collect()).unwrap_or_default();
    let hand_seats = view.and_then(|v| v.get("handSeats")).and_then(Value::as_array).cloned().unwrap_or_default();
    let index_in = |list: &[Value], i: usize| list.iter().position(|x| as_num(Some(x)) == Some(i as f64));
    let to_act = hand.and_then(|h| as_num(h.get("toAct")));
    let seats: Vec<HudSeat> = vseats
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let k = index_in(&hand_seats, i);
            let h = hand.zip(k).and_then(|(h, k)| h.get("seats").and_then(|x| x.get(k)));
            let shown = sd.and_then(|sd| {
                let sseats = sd.get("seats").and_then(Value::as_array).cloned().unwrap_or_default();
                index_in(&sseats, i).and_then(|j| sd.get("holes").and_then(|hs| hs.get(j))).filter(|x| !x.is_null())
            });
            let state = if truthy(s.get("gone")) {
                "gone"
            } else if sd.is_some() {
                if won.iter().any(|w| as_num(Some(w)) == Some(i as f64)) {
                    "won"
                } else {
                    ""
                }
            } else if let Some(h) = h {
                if truthy(h.get("folded")) {
                    "folded"
                } else if truthy(h.get("allIn")) {
                    "all in"
                } else if to_act == k.map(|k| k as f64) {
                    "to act"
                } else {
                    ""
                }
            } else if hand.is_some() {
                "out"
            } else {
                ""
            };
            let cards = if sd.is_some() {
                card_ids(shown)
            } else if let Some(h) = h.filter(|h| truthy(h.get("hole"))) {
                card_ids(h.get("hole"))
            } else if h.is_some_and(|h| !truthy(h.get("folded"))) {
                vec![-1, -1]
            } else {
                Vec::new()
            };
            HudSeat {
                name: s.get("name").cloned().unwrap_or(Value::Null),
                you: Some(i) == you,
                stack: h.map_or_else(|| s.get("stack"), |h| h.get("stack")).cloned().unwrap_or(Value::Null),
                bet: h.and_then(|h| h.get("bet")).cloned().unwrap_or(Value::from(0)),
                button: view.and_then(|v| as_num(v.get("button"))) == Some(i as f64),
                state: state.into(),
                cards,
            }
        })
        .collect();
    let pot = if let Some(h) = hand {
        sum_of(h.get("seats"), "total")
    } else if let Some(sd) = sd {
        sum_of(sd.get("result").and_then(|r| r.get("pots")), "amount")
    } else {
        0.0
    };
    let present: Vec<HudSeat> = seats
        .iter()
        .zip(&vseats)
        .filter(|(_, v)| v.get("kind").and_then(Value::as_str) != Some("empty"))
        .map(|(s, _)| s.clone())
        .collect();
    let mut actions = Vec::new();
    if let (true, Some(l)) = (p.phase == "playing", legal) {
        actions.push(HudAction::plain("fold", "Fold", true));
        let call = as_num(l.get("call")).unwrap_or(0.0);
        if truthy(l.get("check")) {
            actions.push(HudAction::plain("check", "Check", true));
        } else {
            actions.push(HudAction::plain("call", format!("Call {}", say(l.get("call"))), call > 0.0));
        }
        if let Some(r) = l.get("raise").filter(|r| truthy(Some(r))) {
            let current_bet = hand.and_then(|h| as_num(h.get("currentBet"))).unwrap_or(0.0);
            let step = 1f64.max(p.stakes.sb as f64);
            let (min, max) = (as_num(r.get("min")).unwrap_or(0.0), as_num(r.get("max")).unwrap_or(0.0));
            let range = super::law::RaiseRange { min: min as i64, max: max as i64 };
            let picks = raise_picks(range, current_bet, call, pot, step)
                .into_iter()
                .map(|(label, to)| serde_json::json!({"label": label, "to": to}))
                .collect();
            actions.push(HudAction {
                min: Some(min),
                max: Some(max),
                step: Some(step),
                picks: Some(picks),
                ..HudAction::plain("raise", if current_bet == 0.0 { "Bet" } else { "Raise to" }, true)
            });
            actions.push(HudAction {
                to: Some(max),
                ..HudAction::plain("allin", format!("All in ({})", say(r.get("max"))), true)
            });
        }
    }
    let online = p.online.as_ref();
    if online.is_some_and(|o| o.waiting && o.regulars != Some(false)) {
        actions.push(HudAction::plain("regulars", "Play the regulars", true));
    }
    if let Some(t) = p.top_up.filter(|t| p.phase == "playing" && *t > 0.0) {
        actions.push(HudAction::plain("topup", format!("Top up {}", say(Some(&super::js::num(t)))), !p.staking));
    }
    let why = p.why.as_deref();
    let in_hand = hand.is_some() && you.is_some_and(|y| index_in(&hand_seats, y).is_some());
    if (online.is_some() && !in_hand) || (p.phase == "over" && why == Some("other game")) {
        if p.iliac {
            actions.push(HudAction::plain("iliac", "Play Iliac Hand", !p.staking));
        }
        if p.gambit {
            actions.push(HudAction::plain("gambit", PLAY_GAMBIT, !p.staking));
        }
        if let Some(x) = pack_price {
            actions.push(HudAction::plain("pack", pack_label(x), !p.staking));
        }
    }
    actions.push(HudAction::plain("stand", if p.phase == "over" { "Leave the table" } else { "Stand up" }, true));
    let names: Vec<String> = vseats.iter().map(|s| say(s.get("name"))).collect();
    let message = if p.phase == "over" {
        match why {
            Some("broke") => "You are out of chips.".to_string(),
            Some("empty") => "The table has emptied. Every patron is broke.".into(),
            Some("stood") => "You were removed from the table.".into(),
            Some("other game") => holdem_refusal("other game").unwrap_or_default().into(),
            _ => "You leave the table.".into(),
        }
    } else if let Some(sd) = sd {
        showdown_line(sd, &names, you.map_or(-1, |y| y as i64))
    } else if online.is_some_and(|o| o.waiting) {
        "Waiting for another player to sit down.".into()
    } else if hand.is_none() {
        "The next hand is being dealt...".into()
    } else if legal.is_some() {
        match online.map(|o| o.clock).filter(|c| *c != 0.0 && !c.is_nan()) {
            Some(c) => format!("Your turn - {} s.", say(Some(&super::js::num(c)))),
            None => "Your turn.".into(),
        }
    } else {
        let who = seats.iter().find(|s| s.state == "to act").map_or("the table".to_string(), |s| say(Some(&s.name)));
        format!("Waiting on {who}...")
    };
    let error = online.and_then(|o| o.error.as_deref()).filter(|e| !e.is_empty());
    let tone = if error.is_some() && legal.is_none() {
        Some("warn")
    } else if p.phase == "playing" && legal.is_some() {
        Some("turn")
    } else {
        None
    };
    let message = match error {
        Some(e) if legal.is_none() => {
            format!("{message} ({})", holdem_refusal(e).unwrap_or("The table refused that."))
        }
        _ => message,
    };
    let board = if let Some(h) = hand {
        card_ids(h.get("board"))
    } else if let Some(sd) = sd {
        card_ids(sd.get("board"))
    } else {
        Vec::new()
    };
    let street =
        hand.and_then(|h| h.get("street")).and_then(Value::as_str).map(String::from).or(sd.map(|_| "showdown".into()));
    HudModel {
        phase: p.phase.clone(),
        title,
        note,
        unit: unit.into(),
        tone: tone.map(String::from),
        buy_in: None,
        message,
        actions,
        seats: Some(present),
        pot: Some(pot),
        board: Some(board),
        street,
        log: Some(p.log[p.log.len().saturating_sub(6)..].to_vec()),
    }
}
