//! The market tab's List form (`src/ui/marketTab.js` `listForm`), drawn inline under My listings.
//!
//! The form keeps the player's choices ([`ListDraft`]); the materials, the pack's pieces, their units and the hint
//! come from [`crate::market::MarketState`]. Four kinds (`LIST_KINDS`): a Stores material (silver), a piece from the
//! pack (`item`, gold), a crafted piece and a Masterwork's auction. A piece is chosen in the pack picker (PACK-PICK);
//! its send takes it out of the pack first (marketBook `postGood`, `postPiece`), which the world does.

/// marketTab.js `LIST_KINDS`: what a listing offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListKind {
    #[default]
    Material,
    Item,
    Piece,
    Auction,
}

impl ListKind {
    pub const ALL: [ListKind; 4] = [ListKind::Material, ListKind::Item, ListKind::Piece, ListKind::Auction];
    pub fn label(self) -> &'static str {
        match self {
            ListKind::Material => "Materials",
            ListKind::Item => "From your pack",
            ListKind::Piece => "Crafted",
            ListKind::Auction => "Auction",
        }
    }
    /// Whether the kind lists a piece chosen in the pack picker.
    pub fn picks(self) -> bool {
        self != ListKind::Material
    }
}

/// A pack piece the List form may name: its pick id (the pack picker's), where it stands in the pack, its words, its
/// wire record (JSON), its maker's record (`provenance`), its wear and whether it is a Masterwork.
#[derive(Debug, Clone, PartialEq)]
pub struct ListGood {
    pub id: String,
    pub pick: usize,
    pub name: String,
    pub item: String,
    pub provenance: Option<String>,
    pub wear: u32,
    pub masterwork: bool,
    /// marketTab heldState: how the service says this crafted piece may list (`data.ways`: yours, other, elsewhere,
    /// none, unasked), None while no "My listings" read said.
    pub held: Option<String>,
    /// Worn (`equipSlot`): goodRefusal's `worn`, left out of the pack's list.
    pub worn: bool,
}

impl ListGood {
    /// pieceListedAsCrafted: the service's `yours` (or unasked); from a read that named no ways, every record.
    fn crafted(&self) -> bool {
        self.provenance.is_some() && self.held.as_deref().is_none_or(|h| h == "yours" || h == "unasked")
    }

    /// marketTab listForm: a pack piece lists for gold with no maker's record (craftedWhy); a crafted piece is the
    /// maker's (pieceListedAsCrafted); an auction takes a Masterwork alone (PROF5b).
    pub fn fits(&self, k: ListKind) -> bool {
        match k {
            ListKind::Material => false,
            // craftedWhy: a piece with a record lists from the pack when its record is another's (other, none, unasked)
            ListKind::Item => {
                !self.worn
                    && (self.provenance.is_none()
                        || matches!(self.held.as_deref(), Some("other" | "none" | "unasked")))
            }
            ListKind::Piece => self.crafted(),
            ListKind::Auction => self.crafted() && self.masterwork,
        }
    }
}

/// One material the Stores may list: its key, its words and the units held (marketTab `listable(key)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listable {
    pub key: String,
    pub name: String,
    pub units: u32,
}

/// marketTab.js `st.list`: the material (an index of the listable ones), the units and the silver each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListDraft {
    pub kind: ListKind,
    pub material: usize,
    pub units: u32,
    pub price: u32,
}

impl Default for ListDraft {
    fn default() -> Self {
        ListDraft { kind: ListKind::Material, material: 0, units: 1, price: 1 }
    }
}

/// `MARKET_UNITS_MAX` and `MARKET_PRICE_MAX` (src/net/marketLaw.js).
pub const UNITS_MAX: u32 = 5_000;
pub const PRICE_MAX: u32 = 1_000_000;

/// Which field a step moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListField {
    Kind,
    Material,
    Units,
    Price,
}

impl ListDraft {
    /// marketTab listForm: the material kept while it is listable, else the first; the units `intOf(units, 1, most)`.
    pub fn settle(&mut self, all: &[Listable]) {
        if self.material >= all.len() {
            self.material = 0;
        }
        let most = all.get(self.material).map_or(1, |m| m.units.clamp(1, UNITS_MAX));
        self.units = self.units.clamp(1, most);
        self.price = self.price.clamp(1, PRICE_MAX);
    }

    /// One step of a field. shortcut: steps of 1 (10 past 100) for typed fields; upgrade with the kit's number field.
    pub fn step(&mut self, all: &[Listable], f: ListField, dir: i32) {
        let by = |v: u32| if v >= 100 { 10 } else { 1 };
        let to = |v: u32, most: u32| (i64::from(v) + i64::from(dir) * by(v)).clamp(1, i64::from(most.max(1))) as u32;
        match f {
            ListField::Kind => {
                let at = ListKind::ALL.iter().position(|k| *k == self.kind).unwrap_or(0) as i64;
                self.kind = ListKind::ALL[(at + i64::from(dir)).rem_euclid(4) as usize];
            }
            ListField::Material => {
                self.material = (self.material as i64 + i64::from(dir)).rem_euclid(all.len().max(1) as i64) as usize
            }
            ListField::Units => self.units = to(self.units, UNITS_MAX),
            ListField::Price => self.price = to(self.price, PRICE_MAX),
        }
        self.settle(all);
    }

    /// The worth the listing asks (marketTab `worth()`: units times the price; a piece's is its price).
    pub fn worth(&self) -> u64 {
        if self.kind.picks() {
            return u64::from(self.price);
        }
        u64::from(self.units) * u64::from(self.price)
    }

    /// marketTab `can()`: a material chosen, held in the units asked.
    pub fn can(&self, all: &[Listable]) -> bool {
        all.get(self.material).is_some_and(|m| m.units >= self.units)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Listable> {
        vec![
            Listable { key: "ore:iron".into(), name: "Iron Ore (12)".into(), units: 12 },
            Listable { key: "ore:tin".into(), name: "Tin Ore (2)".into(), units: 2 },
        ]
    }

    #[test]
    fn units_held_bound_the_draft() {
        let a = all();
        let mut d = ListDraft { units: 9, ..Default::default() };
        d.step(&a, ListField::Material, 1);
        assert_eq!((d.material, d.units), (1, 2));
        assert!(d.can(&a));
        d.step(&a, ListField::Material, 1);
        d.step(&a, ListField::Price, 1);
        assert_eq!((d.material, d.price, d.worth()), (0, 2, 4));
        assert!(!d.can(&[]));
        d.step(&a, ListField::Kind, -1);
        assert_eq!((d.kind, d.worth()), (ListKind::Auction, 2));
    }

    #[test]
    fn each_kind_takes_its_pieces() {
        let g = |pv: Option<&str>, mw| ListGood {
            id: "1".into(),
            pick: 0,
            name: "x".into(),
            item: "{}".into(),
            provenance: pv.map(String::from),
            wear: 100,
            masterwork: mw,
            held: None,
            worn: false,
        };
        assert!(g(None, false).fits(ListKind::Item) && !g(None, true).fits(ListKind::Auction));
        assert!(g(Some("p"), false).fits(ListKind::Piece) && !g(Some("p"), false).fits(ListKind::Auction));
        assert!(g(Some("p"), true).fits(ListKind::Auction) && !g(Some("p"), true).fits(ListKind::Item));
        let other = ListGood { held: Some("other".into()), ..g(Some("p"), false) };
        assert!(other.fits(ListKind::Item) && !other.fits(ListKind::Piece));
        let yours = ListGood { held: Some("yours".into()), ..g(Some("p"), false) };
        assert!(!yours.fits(ListKind::Item) && yours.fits(ListKind::Piece));
        assert!(!ListGood { worn: true, ..g(None, false) }.fits(ListKind::Item));
    }
}
