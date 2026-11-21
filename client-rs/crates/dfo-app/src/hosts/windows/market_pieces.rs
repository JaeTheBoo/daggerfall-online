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

pub const UNPORTED: &[(&str, &str)] = &[
    ("marketPieces", "src/systems/market/marketMint.js:mintMarketPiece, asMinted (a piece minted: the world's)"),
    ("marketPieces", "src/systems/trade/tradeModes.js:tradeRefusal (a piece no trade takes: the feed's row)"),
    ("marketPieces", "src/systems/market/commissions.js:commissionFilledBy (a commission's pieces)"),
    ("marketPieces", "src/systems/market/marketHubs.js:createMarketHubs (the hubs a board reaches)"),
];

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

#[derive(Default)]
pub struct MarketPieces;

impl MarketPieces {
    /// `marketPieces()`: the pack's pieces (not locked, `kept` false) then the home's, named by `name`.
    #[allow(dead_code)]
    pub fn pieces(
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
                if (at == Where::Pack && locked) || kept(pv) {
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
        let got = MarketPieces::pieces(&pack, &home, &|pv| pv == "c", &|_| None);
        let pvs: Vec<_> = got.iter().map(|p| (p.provenance.as_str(), p.at)).collect();
        assert_eq!(pvs, vec![("a", Where::Pack), ("d", Where::Home)]);
        assert_eq!(got[0].name, UNNAMED_PIECE);
        assert_eq!(MarketPieces::arrived_line("A Chair", true), "A Chair is among your home's things.");
        assert_eq!(MarketPieces::take(&got[0]).intents, vec![ask(SCREEN, "take", &["a", "pack"])]);
    }
}
