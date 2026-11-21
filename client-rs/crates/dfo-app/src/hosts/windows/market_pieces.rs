//! The market's pieces (src/scenes/marketPiecesHost.js): the crafted pieces the character could list on the market
//! board (each in the pack or among the home's things, carrying its provenance, not locked, not already kept by the
//! market or a writ), a piece's shown name, and the line when a bought piece arrives. Taking a piece off the pack,
//! putting it back, dropping a sold one and minting a bought one move the save: the world's, asked here.

use dfo_items::Item;

use super::{ask, WinOut};

pub const SCREEN: &str = "marketPieces";

// shortcut: the board's list of pieces waits on the market board's feed; read it there.
/// A piece the board names with no mint to read.
#[allow(dead_code)]
pub const UNNAMED_PIECE: &str = "a crafted piece";

// pkg-winrows-drive: marketPiecesHost.js `marketHubs` (createMarketHubs) is dfo-realm's MarketHubs, held once on
// vendor::VendorHost::hubs, which the vendor's buy reads as the JS's vendorHost does.
pub const UNPORTED: &[(&str, &str)] = &[];

/// Where a piece lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Pack,
    Home,
}

impl Where {
    fn word(self) -> &'static str {
        match self {
            Where::Pack => "pack",
            Where::Home => "home",
        }
    }
}

/// A piece the board may list: its index in its list, where it lies, its provenance and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub index: usize,
    pub at: Where,
    pub provenance: String,
    pub name: String,
}

/// `commissionPieces`'s `answers(it)` (src/net/writLaw.js `commissionFilledBy`, through dfo-rulesk): a piece answers
/// commission `c` when the commission names it (where it names any, `c.eligible`), it is of the commission's recipe
/// (`of_recipe`: smithItems.js pieceOfRecipe, the caller's), at least its quality, and whole (marketLaw.js wearOf).
pub fn answers_commission(c: &serde_json::Value, it: &Item, of_recipe: bool, whole: bool) -> bool {
    let pv = it.str("provenance");
    let named = c.get("eligible").and_then(serde_json::Value::as_array);
    let named_ok = named.is_none_or(|n| n.iter().any(|e| e.get("provenance").and_then(|v| v.as_str()) == pv));
    let piece = serde_json::json!({
        "recipe": if of_recipe { c.get("recipe").cloned().unwrap_or_default() } else { serde_json::Value::Null },
        "quality": it.get("quality").cloned().unwrap_or_default(),
    });
    named_ok && dfo_rulesk::commission::commission_filled_by(c, Some(&piece)) && whole
}

#[derive(Default)]
pub struct MarketPieces;

impl MarketPieces {
    /// `marketPieces()`: the pack's pieces (not locked, `kept` false) then the home's, named by `name`. `locked` is
    /// the realm's locked ledger keys (NetRows `locked_keys`).
    #[allow(dead_code)]
    pub fn pieces(
        locked_keys: &[String],
        pack: &[Item],
        home: &[Item],
        kept: &dyn Fn(&str) -> bool,
        name: &dyn Fn(&Item) -> Option<String>,
    ) -> Vec<Piece> {
        let mut out = Vec::new();
        for (list, at) in [(pack, Where::Pack), (home, Where::Home)] {
            for (index, it) in list.iter().enumerate() {
                let Some(pv) = it.str("provenance").filter(|p| !p.is_empty()) else { continue };
                let locked = it.get("locked").is_some_and(|v| v.as_bool() == Some(true));
                // marketPiecesHost.js:marketPieces -> tradePack.js:tradeRefusal (dfo-economy's), the pack's side only
                let refused = at == Where::Pack
                    && dfo_economy::trade_modes::trade_refusal(crate::itemart::rules(), Some(it), locked_keys)
                        .is_some();
                // pkg-winrows-smallports: smithItems.js:asMinted (dfo-rulesd's) - a piece enchanted, honed or spoiled
                // since its mint does not list (the record minted again would lose it)
                if (at == Where::Pack && locked)
                    || refused
                    || kept(pv)
                    || !dfo_rulesd::systems::smith_mint::as_minted(it)
                {
                    continue;
                }
                let name = name(it).unwrap_or_else(|| UNNAMED_PIECE.into());
                out.push(Piece { index, at, provenance: pv.into(), name });
            }
        }
        out
    }

    /// `marketMint`'s line: a bought piece arrived, in the pack or among the home's things.
    #[allow(dead_code)]
    pub fn arrived_line(name: &str, home: bool) -> String {
        format!("{name} is {}.", if home { "among your home's things" } else { "in your pack" })
    }

    // pkg-winrows-smallports
    /// src/scenes/marketPiecesHost.js `mint` -> smithItems.js:mintMarketPiece (dfo-rulesd's): a bought record minted at
    /// its wear, with the arrived line; None where the record mints nothing. CLIENT-DECIDES: the look only; the world
    /// lays the piece in the pack or the home.
    #[allow(dead_code)]
    pub fn mint(
        smith: &dfo_rulesd::systems::smith_mint::Smith,
        piece: &serde_json::Value,
        home: bool,
    ) -> Option<(Item, String)> {
        let it = smith.mint_market_piece(piece)?;
        let name = it.str("name").unwrap_or(UNNAMED_PIECE).to_string();
        Some((it, Self::arrived_line(&name, home)))
    }

    /// `marketTake`: the piece taken off its list for the board.
    pub fn take(p: &Piece) -> WinOut {
        WinOut { intents: vec![ask(SCREEN, "take", &[&p.provenance, p.at.word()])], ..Default::default() }
    }

    /// `marketPutBack`: a piece the board did not keep, put back.
    pub fn put_back(provenance: &str, at: Where) -> WinOut {
        WinOut { intents: vec![ask(SCREEN, "putBack", &[provenance, at.word()])], ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn piece(pv: &str, locked: bool) -> Item {
        serde_json::from_value(json!({ "provenance": pv, "locked": locked })).unwrap()
    }

    #[test]
    fn a_locked_or_kept_piece_is_not_listed() {
        let pack = [piece("a", false), piece("b", true), piece("c", false), Item::default()];
        let home = [piece("d", true)];
        let got = MarketPieces::pieces(&[], &pack, &home, &|pv| pv == "c", &|_| None);
        let pvs: Vec<_> = got.iter().map(|p| (p.provenance.as_str(), p.at)).collect();
        assert_eq!(pvs, vec![("a", Where::Pack), ("d", Where::Home)]);
        assert_eq!(got[0].name, UNNAMED_PIECE);
        assert_eq!(MarketPieces::arrived_line("A Chair", true), "A Chair is among your home's things.");
        assert_eq!(MarketPieces::take(&got[0]).intents, vec![ask(SCREEN, "take", &["a", "pack"])]);
    }

    // pkg-winrows-rulesx
    #[test]
    fn a_piece_the_realm_locked_is_not_listed() {
        let pack = [piece("a", false), piece("b", false)];
        let got = MarketPieces::pieces(&["b".to_string()], &pack, &[], &|_| false, &|_| None);
        assert_eq!(got.iter().map(|p| p.provenance.as_str()).collect::<Vec<_>>(), vec!["a"]);
    }

    // pkg-winrows-smallports
    #[test]
    fn a_piece_changed_since_its_mint_is_not_listed() {
        // node asMinted: {provenance} true; +honed false; +foodStage 1 false; +enchantments [x] (not rare) false
        let it = |v: serde_json::Value| -> Item { serde_json::from_value(v).unwrap() };
        let pack = [
            it(json!({ "provenance": "a" })),
            it(json!({ "provenance": "b", "honed": 1 })),
            it(json!({ "provenance": "c", "foodStage": 1 })),
            it(json!({ "provenance": "d", "enchantments": [{ "type": 1, "param": 2 }] })),
        ];
        let got = MarketPieces::pieces(&[], &pack, &[], &|_| false, &|_| None);
        assert_eq!(got.iter().map(|p| p.provenance.as_str()).collect::<Vec<_>>(), vec!["a"]);
    }

    #[test]
    fn a_piece_answers_a_commission_of_its_recipe_and_quality() {
        let c = json!({ "recipe": "chair", "quality": 3 });
        let it = |q: i64| -> Item { serde_json::from_value(json!({ "provenance": "p1", "quality": q })).unwrap() };
        assert!(answers_commission(&c, &it(3), true, true));
        assert!(!answers_commission(&c, &it(2), true, true));
        assert!(!answers_commission(&c, &it(5), false, true));
        assert!(!answers_commission(&c, &it(5), true, false));
        let named = json!({ "recipe": "chair", "eligible": [{ "provenance": "p2" }] });
        assert!(!answers_commission(&named, &it(5), true, true));
    }
}
