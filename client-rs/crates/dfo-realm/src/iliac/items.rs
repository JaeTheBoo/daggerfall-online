//! The cards, the sealed pack and the card binder as items (`src/systems/iliac/iliacItems.js`): what a record is, its
//! name and lines, the pack's collection, the binder's decks, and the gift of a binder with the starter deck.
//!
//! CLIENT-DECIDES: `mint_iliac_card`, `mint_card_pack`, `mint_binder` and the binder gift mint items on the device
//! (`src/systems/iliac/iliacItems.js` mintIliacCard / mintCardPack / mintBinder / giveBinder); the realm's customs bound what comes in.
//! The template rows and the binder's Use handler are installers into the item tables and are not ported here.

use serde_json::{json, Map, Value};

use super::cards::{card_by_value, card_flavor, card_rules, starter_deck};
use crate::js::{to_js_string, truthy, utf16_slice};

/// `src/net/card/cardWorthLaw.js ILIAC_CARD_TEMPLATE`.
pub const ILIAC_CARD_TEMPLATE: f64 = 581.0;
/// `src/systems/iliac/iliacItems.js CARD_BINDER_TEMPLATE`.
pub const CARD_BINDER_TEMPLATE: f64 = 582.0;
/// `src/net/card/cardWorthLaw.js CARD_PACK_TEMPLATE`.
pub const CARD_PACK_TEMPLATE: f64 = 583.0;
const GROUP: &str = "UselessItems2";
/// `src/systems/iliac/iliacItems.js CARD_PACK_LINES`.
pub const CARD_PACK_LINES: [&str; 2] = ["Five sealed Iliac Hand cards. One is rare or better.", "Use it to open it."];
/// `src/systems/iliac/iliacItems.js BINDER_CARD_LINES`.
pub const BINDER_CARD_LINES: [&str; 2] =
    ["Holds your Iliac Hand cards and your decks.", "Your collection is on the Holdings page, under Collections."];
/// `src/systems/iliac/iliacItems.js BINDER_DECKS_MAX`.
pub const BINDER_DECKS_MAX: usize = 12;
/// `src/systems/iliac/iliacItems.js DECK_NAME_MAX` (`src/systems/item/itemFields.js BINDER_DECK_NAME_MAX`).
pub const DECK_NAME_MAX: usize = 40;
/// `src/systems/iliac/iliacItems.js BINDER_GIFT`.
pub const BINDER_GIFT: f64 = 1.0;

// shortcut: private copy of src/net/card/cardWorthLaw.js:CARD_WORTH (dfo-arena worth.rs holds another), dedupe at merge.
const CARD_WORTH: [(&str, f64); 7] = [
    ("common", 5.0),
    ("magic", 20.0),
    ("rare", 75.0),
    ("legendary", 300.0),
    ("aetheric", 1200.0),
    ("artifact", 2500.0),
    ("gilded", 5000.0),
];

/// `src/net/card/cardWorthLaw.js cardWorth`: a card's worth by its tier, 0 for an id the catalog does not know.
pub fn card_worth(id: Option<&Value>) -> f64 {
    card_by_value(id).and_then(|c| CARD_WORTH.iter().find(|w| w.0 == c.tier)).map_or(0.0, |w| w.1)
}

fn num_is(v: Option<&Value>, x: f64) -> bool {
    v.and_then(Value::as_f64) == Some(x)
}

fn group_ok(item: &Value) -> bool {
    item.get("group").and_then(Value::as_str) == Some(GROUP)
}

/// `src/systems/iliac/iliacItems.js isIliacCard`.
pub fn is_iliac_card(item: &Value) -> bool {
    num_is(item.get("templateIndex"), ILIAC_CARD_TEMPLATE)
        && group_ok(item)
        && item.get("card").is_some_and(Value::is_string)
}

/// `src/systems/iliac/iliacItems.js isCardPack`.
pub fn is_card_pack(item: &Value) -> bool {
    num_is(item.get("templateIndex"), CARD_PACK_TEMPLATE) && group_ok(item)
}

/// `src/systems/iliac/iliacItems.js isCardBinder`.
pub fn is_card_binder(item: &Value) -> bool {
    num_is(item.get("templateIndex"), CARD_BINDER_TEMPLATE) && group_ok(item)
}

/// `src/systems/iliac/iliacItems.js binderOf`: the pack's binder.
pub fn binder_of(items: &Value) -> Option<&Value> {
    items.as_array()?.iter().find(|x| is_card_binder(x))
}

/// `src/systems/iliac/iliacItems.js iliacCardName`: "Card: Rat", or "Card".
pub fn iliac_card_name(item: &Value) -> String {
    card_by_value(item.get("card")).map_or("Card".into(), |c| format!("Card: {}", c.name))
}

/// `src/systems/iliac/iliacItems.js iliacCardLines`: a card's lines on its item card.
pub fn iliac_card_lines(item: &Value) -> Vec<String> {
    let Some(c) = card_by_value(item.get("card")) else {
        return vec!["An unknown card.".into()];
    };
    let kind = match c.kind.as_str() {
        "unit" => "Unit",
        "spell" => "Spell",
        "prince" => "Prince",
        "location" => "Location",
        k => k,
    };
    let mut tier = c.tier.chars();
    let tier = tier.next().map(|f| f.to_uppercase().collect::<String>() + tier.as_str()).unwrap_or_default();
    let card = json!({ "id": c.id });
    let costs = if c.kind == "location" { String::new() } else { format!(" - costs {}", c.cost) };
    let power = if c.kind == "unit" || c.kind == "prince" { format!(", power {}", c.power) } else { String::new() };
    let mut out = vec![format!("{tier} {kind}{costs}{power}"), card_rules(&card)];
    let flavor = card_flavor(&card);
    if !flavor.is_empty() {
        out.push(flavor);
    }
    out
}

fn minted(template: f64, name: &str, value: f64) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("group".into(), json!(GROUP));
    m.insert("templateIndex".into(), crate::js::num(template));
    m.insert("name".into(), json!(name));
    m.insert("value".into(), crate::js::num(value));
    m.insert("maxCondition".into(), json!(0));
    m.insert("currentCondition".into(), json!(0));
    m
}

/// `src/systems/iliac/iliacItems.js mintIliacCard`: `count` cards of `id`, one stack, or `None` for an id the catalog does not know
/// (`count` `None` is the default 1).
pub fn mint_iliac_card(id: &Value, count: Option<&Value>) -> Option<Value> {
    let count = count.map_or(Some(1.0), |c| c.as_f64().filter(|x| crate::js::is_integer(*x) && *x >= 1.0))?;
    card_by_value(Some(id))?;
    let mut m = minted(ILIAC_CARD_TEMPLATE, "Card", 1.0);
    m.insert("card".into(), id.clone());
    m.insert("stackCount".into(), crate::js::num(count));
    m.insert("value".into(), crate::js::num(card_worth(Some(id))));
    Some(Value::Object(m))
}

/// `src/systems/iliac/iliacItems.js mintCardPack`: a sealed pack (`count` `None` is the default 1).
pub fn mint_card_pack(count: Option<&Value>) -> Value {
    let c = count.map_or(1.0, |c| crate::js::trunc(crate::js::to_number(Some(c))));
    let c = if c.is_nan() || c == 0.0 { 1.0 } else { c };
    let mut m = minted(CARD_PACK_TEMPLATE, "Card Pack", 40.0);
    m.insert("stackCount".into(), crate::js::num(c.max(1.0)));
    Value::Object(m)
}

fn deck_copy(d: &Value, default_name: Option<&str>) -> Option<Value> {
    let name = match default_name {
        Some(def) if !truthy(d.get("name")) => def.to_string(),
        _ => to_js_string(d.get("name")),
    };
    // `d.cards.slice()`: an array or a string copies, anything else throws.
    let cards = d.get("cards").filter(|c| c.is_array() || c.is_string())?.clone();
    Some(json!({ "name": utf16_slice(&name, 0, DECK_NAME_MAX), "cards": cards }))
}

/// `src/systems/iliac/iliacItems.js mintBinder`: a binder holding `decks`, or `None` where the JS throws (a deck with no card list).
pub fn mint_binder(decks: &Value) -> Option<Value> {
    let decks = match decks {
        Value::Array(a) => a.iter().map(|d| deck_copy(d, None)).collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    let mut m = minted(CARD_BINDER_TEMPLATE, "Card Binder", 1.0);
    m.insert("decks".into(), Value::Array(decks));
    Some(Value::Object(m))
}

fn stack_count(it: &Value) -> f64 {
    let n = match it.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        v => crate::js::to_number(v),
    };
    // `Math.max(1, n)`: NaN wins.
    if n.is_nan() {
        f64::NAN
    } else {
        n.max(1.0)
    }
}

/// `src/systems/iliac/iliacItems.js collectionOf`: catalog id to how many the pack holds, in the order first met.
pub fn collection_of(items: &Value) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for it in items.as_array().into_iter().flatten().filter(|x| is_iliac_card(x)) {
        let id = it["card"].as_str().unwrap_or_default().to_string();
        let n = stack_count(it);
        match out.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1 += n,
            None => out.push((id, n)),
        }
    }
    out
}

/// `src/systems/iliac/iliacItems.js deckHeldRefusal`: `not held` when the pack holds fewer copies of a card than the deck needs.
pub fn deck_held_refusal(cards: &[Value], items: &Value) -> Option<&'static str> {
    let have = collection_of(items);
    let mut need: Vec<(String, f64)> = Vec::new();
    for c in cards {
        // A Map keys by value: only strings meet the pack's ids.
        let k = match c {
            Value::String(s) => s.clone(),
            other => format!("\u{0}{other}"),
        };
        match need.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 += 1.0,
            None => need.push((k, 1.0)),
        }
    }
    for (id, n) in need {
        let h = have.iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
        if h < n {
            return Some("not held");
        }
    }
    None
}

/// `src/systems/item/itemFields.js validBinderDeck`.
pub fn valid_binder_deck(d: &Value) -> bool {
    let Some(o) = d.as_object() else { return false };
    o.get("name").and_then(Value::as_str).is_some_and(|n| crate::js::utf16_len(n) <= DECK_NAME_MAX)
        && o.get("cards").and_then(Value::as_array).is_some_and(|c| {
            c.len() <= 40 && c.iter().all(|x| x.as_str().is_some_and(|s| (1..=40).contains(&crate::js::utf16_len(s))))
        })
}

/// `src/systems/iliac/iliacItems.js binderDecks`: the binder's decks a reader may trust.
pub fn binder_decks(binder: &Value) -> Vec<Value> {
    binder
        .get("decks")
        .and_then(Value::as_array)
        .map(|d| d.iter().filter(|x| valid_binder_deck(x)).take(BINDER_DECKS_MAX).cloned().collect())
        .unwrap_or_default()
}

/// `src/systems/iliac/iliacItems.js cleanBinders`: every binder's decks made sound and every card worth its tier, in place.
pub fn clean_binders(items: &mut Value) {
    let Some(list) = items.as_array_mut() else { return };
    for it in list {
        if is_iliac_card(it) {
            let w = card_worth(it.get("card"));
            if w > 0.0 && it.get("value").and_then(Value::as_f64) != Some(w) {
                it["value"] = crate::js::num(w);
            }
            continue;
        }
        if !is_card_binder(it) {
            continue;
        }
        let ok = binder_decks(it);
        let same = it.get("decks").and_then(Value::as_array).is_some_and(|d| d.len() == ok.len());
        if !same {
            it["decks"] = Value::Array(ok);
        }
    }
}

/// `src/systems/iliac/iliacItems.js setBinderDeck`: deck `i` replaced (or added at the end). `None` where the JS throws (no card list).
pub fn set_binder_deck(binder: &mut Value, i: &Value, deck: &Value) -> Option<bool> {
    if !is_card_binder(binder) {
        return Some(false);
    }
    let mut decks = binder_decks(binder);
    let i = match i.as_f64().filter(|x| crate::js::is_integer(*x) && *x >= 0.0 && *x <= decks.len() as f64) {
        Some(x) => x as usize,
        None => return Some(false),
    };
    if i == decks.len() && decks.len() >= BINDER_DECKS_MAX {
        return Some(false);
    }
    let d = deck_copy(deck, Some("Deck"))?;
    if i == decks.len() {
        decks.push(d);
    } else {
        decks[i] = d;
    }
    binder["decks"] = Value::Array(decks);
    Some(true)
}

/// `src/systems/iliac/iliacItems.js dropBinderDeck`: deck `i` taken out.
pub fn drop_binder_deck(binder: &mut Value, i: &Value) -> bool {
    let decks = binder_decks(binder);
    let at = i.as_f64().filter(|x| crate::js::is_integer(*x) && *x >= 0.0 && (*x as usize) < decks.len());
    let Some(at) = at.filter(|_| is_card_binder(binder)) else { return false };
    let at = at as usize;
    binder["decks"] = Value::Array(decks.into_iter().enumerate().filter(|(k, _)| *k != at).map(|(_, d)| d).collect());
    true
}

/// `src/systems/iliac/iliacItems.js giveBinder`: a character with no binder is given one, the starter deck laid in it and its cards
/// with it, each added through `add_item` (`src/systems/inventory.js addItem`, which stacks). 1 given, 0 not.
pub fn give_binder(entity: &mut Value, add_item: &mut dyn FnMut(&mut Vec<Value>, Value)) -> u32 {
    let Some(e) = entity.as_object_mut() else { return 0 };
    if !e.get("items").is_some_and(Value::is_array) {
        e.insert("items".into(), json!([]));
    }
    let items = e.get_mut("items").and_then(Value::as_array_mut).expect("items set above");
    if items.iter().any(is_card_binder) {
        return 0;
    }
    let starter: Vec<Value> = starter_deck().iter().map(|s| json!(s)).collect();
    if let Some(b) = mint_binder(&json!([{ "name": "Starter Deck", "cards": starter }])) {
        add_item(items, b);
    }
    let mut n: Vec<(String, f64)> = Vec::new();
    for id in starter_deck() {
        match n.iter_mut().find(|x| &x.0 == id) {
            Some(x) => x.1 += 1.0,
            None => n.push((id.clone(), 1.0)),
        }
    }
    for (id, count) in n {
        if let Some(c) = mint_iliac_card(&json!(id), Some(&json!(count))) {
            add_item(items, c);
        }
    }
    1
}

/// `src/systems/iliac/iliacItems.js giveBinderGift`: the gift once, by the entity's `binderGift` mark.
pub fn give_binder_gift(entity: &mut Value, add_item: &mut dyn FnMut(&mut Vec<Value>, Value)) -> u32 {
    let Some(e) = entity.as_object_mut() else { return 0 };
    let mark = e.get("binderGift").and_then(Value::as_f64).filter(|x| crate::js::is_safe_integer(*x)).unwrap_or(0.0);
    if mark >= BINDER_GIFT {
        return 0;
    }
    e.insert("binderGift".into(), crate::js::num(BINDER_GIFT));
    give_binder(entity, add_item)
}

/// `src/systems/iliac/iliacItems.js giveBinderAtChargen`: the binder given and the mark set, ungated.
pub fn give_binder_at_chargen(entity: &mut Value, add_item: &mut dyn FnMut(&mut Vec<Value>, Value)) -> u32 {
    if !entity.is_object() {
        return 0;
    }
    let n = give_binder(entity, add_item);
    entity["binderGift"] = crate::js::num(BINDER_GIFT);
    n
}
