//! A card's worth and its customs (`src/net/card/cardWorthLaw.js`): a card is worth its tier, a sealed pack its five
//! cards on the average, and an offline character brings no more card worth into the realm than its level allows.
//! A save's records are loose JSON; the lists customs reads (`src/net/realm/realmGoldLaw.js` `carriedItemLists`) are handed in.

use serde_json::Value;

use super::js::{as_num, to_number, truthy};

/// `src/net/card/cardWorthLaw.js` `ILIAC_CARD_TEMPLATE`.
pub const ILIAC_CARD_TEMPLATE: f64 = 581.0;
/// `src/net/card/cardWorthLaw.js` `CARD_PACK_TEMPLATE`.
pub const CARD_PACK_TEMPLATE: f64 = 583.0;
/// `src/net/card/cardWorthLaw.js` `CARD_PACK_WORTH`.
pub const CARD_PACK_WORTH: f64 = 171.0;
/// `src/net/card/cardWorthLaw.js` `CUSTOMS_CARD_WORTH_PER_LEVEL`.
pub const CUSTOMS_CARD_WORTH_PER_LEVEL: f64 = 150.0;
/// `src/net/card/cardWorthLaw.js` `CARD_WORTH`: a card's worth in gold by its tier.
pub const CARD_WORTH: [(&str, f64); 7] = [
    ("common", 5.0),
    ("magic", 20.0),
    ("rare", 75.0),
    ("legendary", 300.0),
    ("aetheric", 1200.0),
    ("artifact", 2500.0),
    ("gilded", 5000.0),
];

/// `src/net/iliac/iliacCards.js` `cardById(id).tier`.
pub fn card_tier(id: &str) -> Option<&'static str> {
    CARD_TIERS.iter().find(|c| c.0 == id).map(|c| c.1)
}

/// `src/net/card/cardWorthLaw.js` `cardWorth`: a card's worth by its catalog id - nothing for one the catalog does not know.
pub fn card_worth(id: Option<&str>) -> f64 {
    id.and_then(card_tier).and_then(|t| CARD_WORTH.iter().find(|w| w.0 == t)).map_or(0.0, |w| w.1)
}

/// `src/net/card/cardWorthLaw.js` `isCardRecord`.
pub fn is_card_record(rec: &Value) -> bool {
    as_num(rec.get("templateIndex")) == Some(ILIAC_CARD_TEMPLATE) && rec.get("card").is_some_and(Value::is_string)
}

/// `src/net/card/cardWorthLaw.js` `isPackRecord`.
pub fn is_pack_record(rec: &Value) -> bool {
    as_num(rec.get("templateIndex")) == Some(CARD_PACK_TEMPLATE)
}

/// `stackOf`: `Math.max(1, Math.trunc(rec.stackCount ?? 1) || 1)`.
fn stack_of(rec: &Value) -> f64 {
    let raw = rec.get("stackCount").filter(|v| !v.is_null());
    let t = raw.map_or(1.0, |v| to_number(Some(v)).trunc());
    let t = if t.is_nan() || t == 0.0 { 1.0 } else { t };
    1f64.max(t)
}

/// `src/net/card/cardWorthLaw.js` `cardRecordWorth`: a record's worth to the cards' customs, times its stack.
pub fn card_record_worth(rec: &Value) -> f64 {
    if is_card_record(rec) {
        card_worth(rec.get("card").and_then(Value::as_str)) * stack_of(rec)
    } else if is_pack_record(rec) {
        CARD_PACK_WORTH * stack_of(rec)
    } else {
        0.0
    }
}

/// One of the owner's own things standing in a room: its scene's index in `sceneCache.scenes`, its piece id, its record.
#[derive(Clone, Debug, PartialEq)]
pub struct DecorOwn {
    pub scene: usize,
    pub id: String,
    pub rec: Value,
}

/// `src/net/card/cardWorthLaw.js` `decorOwnOf`: each cached scene's `decorOwn`, one item a piece.
pub fn decor_own_of(snap: &Value) -> Vec<DecorOwn> {
    let mut out = Vec::new();
    let scenes = snap.get("sceneCache").and_then(|c| c.get("scenes")).and_then(Value::as_array);
    for (i, scene) in scenes.into_iter().flatten().enumerate() {
        let own = scene.get("decorOwn").filter(|o| truthy(Some(o)));
        match own {
            Some(Value::Object(o)) => {
                for k in super::js::keys_js_order(o) {
                    if let Some(rec) = o.get(k).filter(|r| r.is_object() || r.is_array()) {
                        out.push(DecorOwn { scene: i, id: k.clone(), rec: rec.clone() });
                    }
                }
            }
            Some(Value::Array(a)) => {
                for (k, rec) in a.iter().enumerate() {
                    if rec.is_object() || rec.is_array() {
                        out.push(DecorOwn { scene: i, id: k.to_string(), rec: rec.clone() });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// `src/net/card/cardWorthLaw.js` `cardWorthOf`: every card and sealed pack a save carries, at its worth - `lists` its
/// `carriedItemLists(snap)`, and its decor.
pub fn card_worth_of(lists: &[Vec<Value>], snap: &Value) -> f64 {
    let mut n = 0.0;
    for rec in lists.iter().flatten() {
        n += card_record_worth(rec);
    }
    for d in decor_own_of(snap) {
        n += card_record_worth(&d.rec);
    }
    n
}

/// `src/net/card/cardWorthLaw.js` `cardPacksOf`: the sealed packs a save carries, each stack counted.
pub fn card_packs_of(lists: &[Vec<Value>], snap: &Value) -> f64 {
    let mut n = 0.0;
    for rec in lists.iter().flatten().chain(decor_own_of(snap).iter().map(|d| &d.rec)) {
        if is_pack_record(rec) {
            n += stack_of(rec);
        }
    }
    n
}

/// `src/net/card/cardWorthLaw.js` `STARTER_DECK_WORTH`.
pub fn starter_deck_worth() -> f64 {
    STARTER_DECK.iter().map(|id| card_worth(Some(id))).sum()
}

/// `src/net/card/cardWorthLaw.js` `customsCardAllowance`: the card worth an offline character may bring in at a level.
pub fn customs_card_allowance(level: f64) -> f64 {
    let l = level.trunc();
    let l = if l.is_nan() || l == 0.0 { 1.0 } else { l };
    starter_deck_worth() + CUSTOMS_CARD_WORTH_PER_LEVEL * 1f64.max(l)
}

/// `src/net/card/cardWorthLaw.js` `cardCountsOf`: the cards a save holds, by id in first-seen order, stacks counted.
pub fn card_counts_of(lists: &[Vec<Value>]) -> Vec<(String, f64)> {
    let mut n: Vec<(String, f64)> = Vec::new();
    for rec in lists.iter().flatten() {
        if !is_card_record(rec) {
            continue;
        }
        let id = rec.get("card").and_then(Value::as_str).unwrap_or_default();
        let k = stack_of(rec);
        match n.iter_mut().find(|e| e.0 == id) {
            Some(e) => e.1 += k,
            None => n.push((id.to_string(), k)),
        }
    }
    n
}

/// `src/net/card/cardWorthLaw.js` `deckShortOf`: the first card of `deck` the save holds too few of, or `None`.
pub fn deck_short_of(lists: &[Vec<Value>], deck: &[String]) -> Option<String> {
    let have = card_counts_of(lists);
    let mut want: Vec<(&str, f64)> = Vec::new();
    for id in deck {
        match want.iter_mut().find(|e| e.0 == id) {
            Some(e) => e.1 += 1.0,
            None => want.push((id, 1.0)),
        }
    }
    want.into_iter()
        .find(|(id, k)| have.iter().find(|h| h.0 == *id).map_or(0.0, |h| h.1) < *k)
        .map(|(id, _)| id.to_string())
}

// shortcut: private copy of src/net/iliac/iliacCards.js:ILIAC_CARDS (id, tier) and STARTER_DECK (owned by the Iliac
// port), pinned equal by tests/card.rs, dedupe at merge.
/// `src/net/iliac/iliacCards.js` `ILIAC_CARDS`' ids and tiers, in the catalog's order.
pub const CARD_TIERS: [(&str, &str); 113] = [
    ("rat", "common"),
    ("giant-bat", "common"),
    ("giant-scorpion", "common"),
    ("spriggan", "common"),
    ("harpy", "common"),
    ("nymph", "magic"),
    ("centaur", "magic"),
    ("dreugh", "common"),
    ("lamia", "magic"),
    ("gargoyle", "magic"),
    ("werewolf", "magic"),
    ("wereboar", "rare"),
    ("dragonling", "rare"),
    ("giant", "rare"),
    ("grizzly-bear", "common"),
    ("sabretooth-tiger", "common"),
    ("spider", "common"),
    ("slaughterfish", "common"),
    ("skeletal-warrior", "common"),
    ("zombie", "common"),
    ("ghost", "magic"),
    ("wraith", "magic"),
    ("vampire", "rare"),
    ("ancient-vampire", "legendary"),
    ("lich", "rare"),
    ("ancient-lich", "legendary"),
    ("mummy", "magic"),
    ("imp", "common"),
    ("daedra-seducer", "magic"),
    ("daedroth", "rare"),
    ("daedra-lord", "rare"),
    ("fire-atronach", "magic"),
    ("ice-atronach", "magic"),
    ("flesh-atronach", "common"),
    ("iron-atronach", "rare"),
    ("frost-daedra", "rare"),
    ("fire-daedra", "rare"),
    ("orc", "common"),
    ("orc-sergeant", "common"),
    ("orc-shaman", "magic"),
    ("orc-warlord", "rare"),
    ("mages-guild-apprentice", "common"),
    ("mages-guild-battlemage", "magic"),
    ("mages-guild-archmage", "rare"),
    ("fighters-guild-swordsman", "common"),
    ("fighters-guild-champion", "rare"),
    ("thieves-guild-filcher", "common"),
    ("thieves-guild-crook", "magic"),
    ("dark-brotherhood-assassin", "rare"),
    ("nightblade", "magic"),
    ("priest-of-arkay", "common"),
    ("priest-of-stendarr", "common"),
    ("priest-of-dibella", "common"),
    ("priest-of-julianos", "common"),
    ("priest-of-kynareth", "common"),
    ("priest-of-mara", "magic"),
    ("priest-of-zenithar", "common"),
    ("priest-of-akatosh", "magic"),
    ("knight-of-the-dragon", "magic"),
    ("knight-of-the-wheel", "common"),
    ("host-of-the-horn", "magic"),
    ("knight-of-the-rose", "magic"),
    ("knight-of-the-flame", "rare"),
    ("king-gothryd", "legendary"),
    ("archer", "common"),
    ("ranger", "magic"),
    ("frostbite", "common"),
    ("shock", "common"),
    ("fireball", "magic"),
    ("heal", "common"),
    ("recall", "magic"),
    ("turn-undead", "common"),
    ("banish-daedra", "magic"),
    ("animate-dead", "magic"),
    ("mehrunes-razor", "artifact"),
    ("wabbajack", "artifact"),
    ("azuras-star", "artifact"),
    ("oghma-infinium", "artifact"),
    ("chrysamere", "artifact"),
    ("sanguine-rose", "artifact"),
    ("mehrunes-dagon", "aetheric"),
    ("molag-bal", "aetheric"),
    ("sanguine", "legendary"),
    ("hircine", "legendary"),
    ("nocturnal", "legendary"),
    ("clavicus-vile", "legendary"),
    ("namira", "legendary"),
    ("boethiah", "legendary"),
    ("azura", "legendary"),
    ("malacath", "legendary"),
    ("meridia", "legendary"),
    ("valkynaz-ruhn", "aetheric"),
    ("sethrakul", "aetheric"),
    ("brass-remnant", "aetheric"),
    ("eg-grath", "aetheric"),
    ("eg-spellmaster", "aetheric"),
    ("eg-armsmaster", "aetheric"),
    ("eg-ilthys", "aetheric"),
    ("eg-cairnkeeper", "aetheric"),
    ("eg-twins", "aetheric"),
    ("eg-morvayn", "aetheric"),
    ("eg-dusk", "aetheric"),
    ("eg-stalker", "aetheric"),
    ("eg-seyth", "aetheric"),
    ("eg-colossus", "aetheric"),
    ("eg-wyrm", "aetheric"),
    ("eg-garoth", "aetheric"),
    ("warlock", "magic"),
    ("thaumaturge", "magic"),
    ("glenmoril-witch", "rare"),
    ("demonologist", "rare"),
    ("tales-and-tallows", "magic"),
    ("spectre-of-lysandus", "legendary"),
];
/// `src/net/iliac/iliacCards.js` `STARTER_DECK`.
pub const STARTER_DECK: [&str; 30] = [
    "rat",
    "rat",
    "giant-bat",
    "giant-bat",
    "mages-guild-apprentice",
    "mages-guild-apprentice",
    "thieves-guild-filcher",
    "frostbite",
    "heal",
    "knight-of-the-wheel",
    "knight-of-the-wheel",
    "fighters-guild-swordsman",
    "fighters-guild-swordsman",
    "priest-of-arkay",
    "priest-of-dibella",
    "priest-of-dibella",
    "spriggan",
    "shock",
    "fireball",
    "knight-of-the-dragon",
    "knight-of-the-dragon",
    "priest-of-stendarr",
    "priest-of-stendarr",
    "centaur",
    "dreugh",
    "knight-of-the-rose",
    "host-of-the-horn",
    "host-of-the-horn",
    "lamia",
    "priest-of-akatosh",
];
