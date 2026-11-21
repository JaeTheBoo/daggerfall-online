//! The market tab's List form (`src/ui/marketTab.js` `listForm`), drawn inline under My listings.
//!
//! The form keeps the player's choices ([`ListDraft`]); the materials, their units and the hint come from
//! [`crate::market::MarketState`]. Only a Stores material listed for silver is offered (the `material` kind).
//! Departures: the pack's pieces (`item`, gold), the crafted pieces and the auction are not offered here, as their
//! sends take the piece out of the pack first (marketBook `postPiece`, `postGood`).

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
    pub material: usize,
    pub units: u32,
    pub price: u32,
}

impl Default for ListDraft {
    fn default() -> Self {
        ListDraft { material: 0, units: 1, price: 1 }
    }
}

/// `MARKET_UNITS_MAX` and `MARKET_PRICE_MAX` (src/net/marketLaw.js).
pub const UNITS_MAX: u32 = 5_000;
pub const PRICE_MAX: u32 = 1_000_000;

/// Which field a step moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListField {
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
            ListField::Material => {
                self.material = (self.material as i64 + i64::from(dir)).rem_euclid(all.len().max(1) as i64) as usize
            }
            ListField::Units => self.units = to(self.units, UNITS_MAX),
            ListField::Price => self.price = to(self.price, PRICE_MAX),
        }
        self.settle(all);
    }

    /// The worth the listing asks (marketTab `worth()`: units times the price).
    pub fn worth(&self) -> u64 {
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
    }
}
