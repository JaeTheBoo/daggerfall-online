//! The presses whose whole effect is the player's own save or screen, as the JS makes them with no word to a service:
//! the card binder's decks (iliacItems.js setBinderDeck, dropBinderDeck: the binder item's `decks`, kept with the
//! save) and a personal waypoint (mapWaypoints.js: kept on this device alone, nothing said on the wire).

use serde_json::{json, Value};

/// iliacItems.js CARD_BINDER_TEMPLATE and its group.
const BINDER_TEMPLATE: i64 = 582;
const BINDER_GROUP: &str = "UselessItems2";
/// BINDER_DECKS_MAX, DECK_NAME_MAX.
const DECKS_MAX: usize = 12;
const NAME_MAX: usize = 40;

fn binder(save: &mut Value) -> Option<&mut Value> {
    save["items"]
        .as_array_mut()?
        .iter_mut()
        .find(|i| i["templateIndex"].as_i64() == Some(BINDER_TEMPLATE) && i["group"].as_str() == Some(BINDER_GROUP))
}

/// A save-only press: whether `screen`/`verb` was one, and the words to say. The save is changed in place.
pub fn step(screen: &str, verb: &str, args: &[String], save: &mut Value) -> Option<Option<String>> {
    match (screen, verb) {
        ("cardBinder", "keepDeck") => {
            let i = args.first()?.parse::<usize>().ok()?;
            let name = args.get(1).map(|n| n.trim()).filter(|n| !n.is_empty()).unwrap_or("Deck");
            let name: String = name.chars().take(NAME_MAX).collect();
            let cards: Vec<String> = args.iter().skip(2).cloned().collect();
            let Some(b) = binder(save) else { return Some(None) };
            let mut decks = b["decks"].as_array().cloned().unwrap_or_default();
            decks.truncate(DECKS_MAX);
            if i > decks.len() || (i == decks.len() && decks.len() >= DECKS_MAX) {
                return Some(None);
            }
            let deck = json!({ "name": name, "cards": cards });
            if i == decks.len() {
                decks.push(deck);
            } else {
                decks[i] = deck;
            }
            b["decks"] = json!(decks);
            Some(Some(format!("{name} saved to your binder.")))
        }
        ("cardBinder", "dropDeck") => {
            let i = args.first()?.parse::<usize>().ok()?;
            let Some(b) = binder(save) else { return Some(None) };
            let mut decks = b["decks"].as_array().cloned().unwrap_or_default();
            if i >= decks.len() {
                return Some(None);
            }
            let gone = decks.remove(i);
            b["decks"] = json!(decks);
            let name = gone["name"].as_str().unwrap_or("Deck").to_string();
            Some(Some(format!("{name} deleted. Its cards stay in your binder.")))
        }
        // a personal waypoint is the screen's alone; the held map keeps its flags
        ("waypoint", _) => Some(None),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_binders_decks_are_kept_and_dropped_on_the_save() {
        let mut save = json!({ "items": [{ "group": "UselessItems2", "templateIndex": 582, "decks": [] }] });
        let keep = ["0".to_string(), "Rats".into(), "rat".into(), "rat".into()];
        assert_eq!(step("cardBinder", "keepDeck", &keep, &mut save), Some(Some("Rats saved to your binder.".into())));
        assert_eq!(save["items"][0]["decks"][0]["cards"], json!(["rat", "rat"]));
        let said = step("cardBinder", "dropDeck", &["0".into()], &mut save);
        assert_eq!(said, Some(Some("Rats deleted. Its cards stay in your binder.".into())));
        assert_eq!(save["items"][0]["decks"], json!([]));
        assert_eq!(step("waypoint", "add", &[], &mut save), Some(None));
        assert_eq!(step("shop", "buy", &[], &mut save), None);
    }
}
