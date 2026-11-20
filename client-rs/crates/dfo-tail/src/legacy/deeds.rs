//! The deeds of a courtship (`src/systems/legacy/courtDeeds.js`): a compliment, a gift, a hug and a kiss - the law
//! and the words.

use super::jsv::{self, g, Value};
use super::marriage::{betrothed_elsewhere, courtable, resident_in_house, spouse_of, AFFECTION_MAX};
use super::tables::{event_regard, FRIEND_AT};
use serde_json::json;

/// The deeds, in the page's order.
pub const DEEDS: [&str; 4] = ["compliment", "gift", "embrace", "kiss"];
/// A compliment in a tone they take kindly: this much more affection.
pub const COMPLIMENT_TASTE: f64 = 1.0;
/// The affection a kiss is welcome at.
pub const KISS_AT: f64 = 34.0;
/// What a gift costs.
pub const GIFT_GOLD: f64 = 50.0;

/// `DEED_AFFECTION[kind]`.
pub fn deed_affection_of(kind: &str) -> Option<f64> {
    Some(match kind {
        "compliment" => 3.0,
        "gift" => 6.0,
        "embrace" => 5.0,
        "kiss" => 8.0,
        _ => return None,
    })
}

/// `deedsFor(family, member, res)`: the deeds a resident offers the member, in the page's order.
pub fn deeds_for(family: &Value, member: Option<usize>, res: &Value) -> Vec<&'static str> {
    let rid = g(Some(res), "id");
    let Some(m) = member.filter(|_| jsv::truthy(rid)) else { return Vec::new() };
    let spouse = spouse_of(family, m);
    if let Some(s) = spouse {
        if jsv::strict_eq(g(Some(&family["people"][s]), "residentId"), rid) {
            return DEEDS.to_vec();
        }
    }
    if !courtable(Some(res)) || resident_in_house(family, rid) || betrothed_elsewhere(family, m, &jsv::s_raw(rid)) {
        return Vec::new();
    }
    if spouse.is_some() {
        DEEDS.iter().copied().filter(|k| *k != "kiss").collect()
    } else {
        DEEDS.to_vec()
    }
}

/// `deedLabel(kind)`: the row's label.
pub fn deed_label(kind: &str) -> String {
    match kind {
        "compliment" => "Pay a compliment".into(),
        "gift" => jsv::t("Give a gift ({gold, number} gold)", &[("gold", json!(GIFT_GOLD))]),
        "embrace" => "Hug".into(),
        _ => "Kiss".into(),
    }
}

/// `deedQuestion(kind, tone)`: the player's side, by tone.
pub fn deed_question(kind: &str, tone: Option<&Value>) -> &'static str {
    let tone = match tone {
        None => 1,
        v => jsv::i(v),
    };
    match kind {
        "compliment" => ["May I say, you look very well today.", "You look good today.", "You look great."]
            [tone.clamp(0, 2) as usize],
        "gift" => "I brought you something.",
        "embrace" => "Come here.",
        _ => "You lean in for a kiss.",
    }
}

/// `deedRefusal(kind, { regard, courtship, spouse })`: why a deed is not welcome yet - 'friend', 'court' - or none.
pub fn deed_refusal(kind: &str, regard: f64, courtship: Option<&Value>, spouse: bool) -> Option<&'static str> {
    if spouse {
        return None;
    }
    let c = courtship.filter(|c| jsv::truthy(Some(c)));
    if kind == "embrace" && c.is_none() && regard.partial_cmp(&FRIEND_AT).is_none_or(|o| o == std::cmp::Ordering::Less)
    {
        return Some("friend");
    }
    let welcome = c.is_some_and(|c| jsv::truthy(g(Some(c), "betrothed")) || jsv::n(g(Some(c), "affection")) >= KISS_AT);
    if kind == "kiss" && !welcome {
        return Some("court");
    }
    None
}

/// `deedAffection(kind, taste)`: the affection a deed adds to a courtship begun.
pub fn deed_affection(kind: &str, taste: f64) -> f64 {
    if kind == "compliment" {
        return if taste < 0.0 { 0.0 } else { 3.0 + if taste > 0.0 { COMPLIMENT_TASTE } else { 0.0 } };
    }
    deed_affection_of(kind).unwrap_or(0.0)
}

/// `deedRegard(kind, taste)`: the regard a deed adds, 0 for a compliment taken ill.
pub fn deed_regard(kind: &str, taste: f64) -> f64 {
    if kind == "compliment" && taste < 0.0 {
        0.0
    } else {
        event_regard(kind).unwrap_or(0.0)
    }
}

/// `deedTally({ regard, gained, affection, warmed })`: what the deed moved, said after the answer.
pub fn deed_tally(regard: f64, gained: f64, affection: Option<f64>, warmed: f64) -> String {
    let r = regard.trunc();
    let sign = |x: f64, plus: bool| format!("{}{}", if plus { "+" } else { "" }, jsv::num_str(x));
    let said = jsv::t(
        "Regard {gained}, now {regard}.",
        &[("gained", json!(sign(gained.trunc(), gained >= 0.0))), ("regard", json!(sign(r, r > 0.0)))],
    );
    let Some(a) = affection else { return format!("({said})") };
    let court = jsv::t(
        "Courtship {warmed}, now {affection, number} of {max, number}.",
        &[
            ("warmed", json!(format!("+{}", jsv::num_str(warmed)))),
            ("affection", jsv::num(a)),
            ("max", json!(AFFECTION_MAX)),
        ],
    );
    format!("({said} {court})")
}

/// DEED_TEXT: the resident's answers, `name` their given name.
pub mod text {
    use super::*;
    fn say(f: &str, name: &str) -> String {
        jsv::t(f, &[("name", json!(name)), ("gold", json!(GIFT_GOLD)), ("at", json!(0))])
    }
    pub fn compliment(name: &str) -> String {
        say("{name} smiles. \"Flatterer. Say it again tomorrow.\"", name)
    }
    pub fn flat(name: &str) -> String {
        say("{name} frowns. \"Is that meant to be a compliment?\"", name)
    }
    pub fn gift(name: &str) -> String {
        say("{name} turns the gift over in their hands. \"For me? Thank you.\"", name)
    }
    pub fn poor(name: &str) -> String {
        say("You haven't the {gold, number} gold for a gift worthy of {name}.", name)
    }
    pub fn embrace(name: &str) -> String {
        say("{name} holds you close for a moment.", name)
    }
    pub fn kiss(name: &str) -> String {
        say("{name} kisses you back.", name)
    }
    pub fn again(name: &str) -> String {
        say("{name} laughs. \"Once a day is plenty. Tomorrow.\"", name)
    }
    pub fn not_friend(name: &str) -> String {
        jsv::t(
            "{name} steps back. \"We hardly know each other.\" (A hug needs them to count you a friend: regard +{at, number}.)",
            &[("name", json!(name)), ("at", json!(FRIEND_AT))],
        )
    }
    pub fn not_courting(name: &str) -> String {
        jsv::t(
            "{name} turns their cheek. \"Not yet.\" (A kiss needs a courtship of {at, number} or more - ask about Courtship once you are friends.)",
            &[("name", json!(name)), ("at", json!(KISS_AT))],
        )
    }
}
