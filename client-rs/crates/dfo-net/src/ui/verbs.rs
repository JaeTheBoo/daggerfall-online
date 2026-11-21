//! The classic screens' own verbs (dfo-app `screens.rs`): the quest journal's (`journal`), the spellbook's
//! (`spellbook`), the pack's (`inventory`) and the death screen's (`death`). The notebook, the book's order and the
//! pack are the save's, which the realm's checkpoint keeps, so most stay on this client. A rename and a purchase are
//! realm acts (src/systems/spell/bookActs.js `bookAct`), which the realm judges.

use super::args::Args;
use super::UiRoute;
use serde_json::{json, Map, Value};

/// The spell shop the book was opened at (spellbookWindow.js `confirmTrade`'s deps): each offered row's spell index
/// in SPELLS.STD, the hall's quality, its price factor and its guild hall when it has one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellShop {
    pub offers: Vec<i64>,
    pub quality: i64,
    pub factor: f64,
    pub hall: Option<String>,
}

/// What the verbs read beyond the press.
#[derive(Debug, Default)]
pub struct VerbBooks {
    /// The shop the book is open at; None when it is open as the player's own book.
    pub shop: Option<SpellShop>,
}

const NOTEBOOK: &str = "questJournal.js moveEntry, removeEntry, addNote: the save's notebook (notebook.js)";
const BOOK: &str = "spellbookWindow.js confirmDelete, swap, confirmSort: the save's book, held while a book act waits";
const PACK: &str = "nativeInventory.js: the pack, the pile, the wagon and the purse are the save's own on this client";

/// The route for `screen`'s `verb`, or None when `screen` is not one of these screens or the verb is another table's.
pub fn route(screen: &str, verb: &str, a: &Args, b: &VerbBooks) -> Option<UiRoute> {
    use UiRoute::{Local, Refused};
    let r = match (screen, verb) {
        ("journal", "move") => match (a.i64("", 0), a.i64("", 1)) {
            (Some(_), Some(_)) => Local(NOTEBOOK),
            _ => Refused,
        },
        ("journal", "remove") => a.i64("", 0).map_or(Refused, |_| Local(NOTEBOOK)),
        // questJournal.js _enterNote: a note that is not blank, at entry `at`
        ("journal", "note") => match (a.i64("", 0), a.at(1)) {
            (Some(_), Some(t)) if !t.trim().is_empty() => Local(NOTEBOOK),
            _ => Refused,
        },

        ("spellbook", "delete") => a.usize("", 0).map_or(Refused, |_| Local(BOOK)),
        ("spellbook", "swap") => match (a.usize("", 0), a.i64("", 1)) {
            (Some(_), Some(-1 | 1)) => Local(BOOK),
            _ => Refused,
        },
        ("spellbook", "sort") => Local(BOOK),
        // spellbookWindow.js confirmRename: the spellEdit act, entry `x` named `m` (DFU refuses only an empty name)
        ("spellbook", "rename") => match (a.usize("", 0), a.at(1)) {
            (Some(x), Some(m)) if !m.is_empty() => UiRoute::Act { k: "spellEdit", a: json!({ "x": x, "m": m }) },
            _ => Refused,
        },
        ("spellbook", "buy") => match (a.usize("", 0), b.shop.as_ref()) {
            (Some(i), Some(shop)) => shop.offers.get(i).map_or(Refused, |&s| spell_buy(s, shop)),
            _ => Refused,
        },

        ("inventory", "remote") => match (a.usize("", 0), a.at(1)) {
            (Some(_), Some(_)) => Local(PACK),
            _ => Refused,
        },
        ("inventory", "remoteIcon") => a.i64("", 0).map_or(Refused, |_| Local(PACK)),
        ("inventory", "wagon" | "dropGold") => Local(PACK),

        ("death", "Rise") => Local("deathScreen.js onReset: world.js respawnOnlinePlayer, the online respawn"),
        ("death", "End") => Local("deathScreen.js onReset: endRunToTitleMenu, the run ends at the title menu"),

        _ => return None,
    };
    Some(r)
}

/// spellbookWindow.js `confirmTrade`: the spellBuy act, `{ s, q, f, g? }`. Its rule prices it as the shop does.
fn spell_buy(s: i64, shop: &SpellShop) -> UiRoute {
    let mut a = Map::new();
    a.insert("s".into(), json!(s));
    a.insert("q".into(), json!(shop.quality));
    a.insert("f".into(), json!(shop.factor));
    if let Some(g) = &shop.hall {
        a.insert("g".into(), json!(g));
    }
    UiRoute::Act { k: "spellBuy", a: Value::Object(a) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(screen: &str, verb: &str, args: &[&str], b: &VerbBooks) -> Option<UiRoute> {
        let all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&all), b)
    }

    #[test]
    fn the_save_keeps_the_notebook_the_order_and_the_pack() {
        let b = VerbBooks::default();
        for (s, v, a) in [
            ("journal", "move", &["2", "0"][..]),
            ("journal", "remove", &["1"]),
            ("journal", "note", &["3", "Meet at dawn"]),
            ("spellbook", "delete", &["0"]),
            ("spellbook", "swap", &["2", "-1"]),
            ("spellbook", "sort", &[]),
            ("inventory", "remote", &["4", "Equip"]),
            ("inventory", "remoteIcon", &["1"]),
            ("inventory", "wagon", &[]),
            ("inventory", "dropGold", &[]),
            ("death", "Rise", &[]),
            ("death", "End", &[]),
        ] {
            assert!(matches!(go(s, v, a, &b), Some(UiRoute::Local(_))), "{s} {v}");
        }
        assert_eq!(go("journal", "note", &["3", "  "], &b), Some(UiRoute::Refused), "a blank note");
        assert_eq!(go("spellbook", "swap", &["2", "3"], &b), Some(UiRoute::Refused));
        assert_eq!(go("journal", "move", &["x"], &b), Some(UiRoute::Refused));
        assert_eq!(go("inventory", "Sort", &[], &b), None, "the enhanced pack's verbs are enh.rs's");
    }

    #[test]
    fn a_rename_and_a_purchase_are_realm_acts() {
        let mut b = VerbBooks::default();
        assert_eq!(
            go("spellbook", "rename", &["1", "Big Fire"], &b),
            Some(UiRoute::Act { k: "spellEdit", a: json!({"x": 1, "m": "Big Fire"}) })
        );
        assert_eq!(go("spellbook", "rename", &["1", ""], &b), Some(UiRoute::Refused));
        assert_eq!(go("spellbook", "buy", &["0"], &b), Some(UiRoute::Refused), "no shop open");
        b.shop = Some(SpellShop { offers: vec![17, 42], quality: 12, factor: 1.25, hall: None });
        assert_eq!(
            go("spellbook", "buy", &["1"], &b),
            Some(UiRoute::Act { k: "spellBuy", a: json!({"s": 42, "q": 12, "f": 1.25}) })
        );
        b.shop.as_mut().unwrap().hall = Some("mages".into());
        let Some(UiRoute::Act { a, .. }) = go("spellbook", "buy", &["0"], &b) else { panic!() };
        assert_eq!(a, json!({"s": 17, "q": 12, "f": 1.25, "g": "mages"}));
        assert_eq!(go("spellbook", "buy", &["2"], &b), Some(UiRoute::Refused), "past the offers");
    }
}
