//! The crafting writ's host (src/scenes/craftWritHost.js): what the pack holds of a writ's goods, and the delivery
//! asked. The writ law (which records a writ takes) is dfo-economy's `craft_writ`; the delivery's taking out and
//! putting back, its realm act and its pay are the world's.

use dfo_economy::craft_writ::CraftBook;
use serde_json::Value;

use super::{ask, WinOut};

pub const SCREEN: &str = "craftWrit";

pub const UNPORTED: &[(&str, &str)] =
    &[("craftWrit", "src/systems/realmSaves.js:realmGoldAct (the delivery's act through the realm: the world's)")];

/// A writ as the Work tab holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Writ {
    pub id: String,
    pub kind: String,
    pub product: String,
    pub qty: f64,
    /// A potion writ's bottles brewed toward it.
    pub brewed: f64,
    /// A dish or kit writ's pieces made for it (provenance ids).
    pub pieces: Vec<String>,
}

// shortcut: the Work tab's held row waits on its feed; read it there.
/// `held(w)`: what the pack holds, what was made for it, and whether it may be delivered.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub pack: f64,
    pub made: f64,
    pub ready: bool,
}

#[derive(Default)]
pub struct CraftWritHost;

/// A writ's pieces the pack holds (`piecesOf`).
fn pieces_of(book: &CraftBook, items: &[Value], w: &Writ) -> Vec<String> {
    items
        .iter()
        .filter(|it| {
            it.get("provenance").and_then(Value::as_str).is_some_and(|p| w.pieces.iter().any(|q| q == p))
                && book.piece_of(it, &w.product)
        })
        .filter_map(|it| it.get("provenance").and_then(Value::as_str).map(str::to_string))
        .collect()
}

impl CraftWritHost {
    #[allow(dead_code)]
    pub fn held(&self, book: &CraftBook, items: &[Value], w: &Writ) -> Held {
        let pack = book.craft_goods_held(items, &w.product);
        if w.kind == "potion" {
            let made = w.brewed.max(0.0);
            return Held { pack, made, ready: pack >= w.qty && made >= w.qty };
        }
        let made = pieces_of(book, items, w).len() as f64;
        Held { pack, made, ready: made >= w.qty }
    }

    /// `deliver(w)`: refused where the pack lacks the goods (the JS's error words), else asked of the world with the
    /// pieces it takes.
    pub fn deliver(&self, book: &CraftBook, items: &[Value], w: &Writ) -> Result<WinOut, &'static str> {
        let pieces: Option<Vec<Value>> = (w.kind != "potion")
            .then(|| pieces_of(book, items, w).into_iter().take(w.qty.max(0.0) as usize).map(Value::String).collect());
        if book.craft_goods_pick(items, &w.product, w.qty, pieces.as_deref()).is_none() {
            return Err(if w.kind == "potion" { "craft-goods-gone" } else { "craft-pieces" });
        }
        let mut args = vec![w.id.as_str()];
        let ids: Vec<&str> = pieces.iter().flatten().filter_map(Value::as_str).collect();
        args.extend(ids);
        Ok(WinOut { intents: vec![ask(SCREEN, "deliver", &args)], ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kit_writ_with_no_pieces_is_refused() {
        let book = CraftBook::default();
        let w = Writ { id: "w1".into(), kind: "kit".into(), product: "x".into(), qty: 1.0, ..Default::default() };
        let h = CraftWritHost;
        assert_eq!(h.held(&book, &[], &w), Held { pack: 0.0, made: 0.0, ready: false });
        assert_eq!(h.deliver(&book, &[], &w), Err("craft-pieces"));
    }
}
