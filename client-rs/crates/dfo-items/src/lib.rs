//! The item rules the client shows and predicts with, ported from the JS that the servers also run:
//! templates (`src/systems/item/itemTemplates.js`), materials and armour (`src/systems/armorMaterials.js`,
//! `src/characters/weapons.js`), worth and condition, stacks and weights (`src/systems/inventory.js`), equipping
//! (`src/systems/equip.js`), the card's words (`src/systems/item/itemInfo.js`), the piece book's print
//! (`src/net/realm/pieceBook.js`) and the loot list's bounds; the item law the wire judges a piece by (`law`), an item's
//! names and the name filter (`naming`, `namefilter`), a sigil's and a set's words (`sigils`), and the DFRandom draws
//! (`dfrandom`, `painting`).
//!
//! The server decides: these rules only show an item and predict what the server will answer. `conformance/
//! items.fixture.mjs` runs the JS over every template and a few thousand items; `tests/conformance.rs` holds this
//! port to every answer.

pub mod armor;
pub mod dfrandom;
pub mod enchant;
pub mod equip;
pub mod fields;
pub mod info;
pub mod inventory;
pub mod item;
pub mod js;
pub mod law;
pub mod lawdata;
pub mod locale;
pub mod loot;
pub mod marks;
pub mod namefilter;
pub mod naming;
pub mod painting;
pub mod piece;
pub mod powers;
pub mod rarity;
pub mod rri;
pub mod sigils;
pub mod templates;
pub mod value;
pub mod weapons;

pub use item::Item;
pub use rri::Rri;
pub use templates::{Template, TemplateBook};

/// The rules with the client's state they read: the template book and the mod's switches.
#[derive(Clone, Debug)]
pub struct ItemRules {
    pub book: TemplateBook,
    /// Roleplay & Realism: Items' switches, read live; the patches to the classic rows are laid at construction.
    pub rri: Rri,
    /// The player's language and its tables, and MAGIC.DEF's names: what the item names are read through.
    pub text: locale::LocaleText,
}

impl ItemRules {
    /// The rules as the client boots: the embedded book, the mod's patches laid where it is on.
    pub fn new(rri: Rri) -> Self {
        ItemRules {
            book: TemplateBook::embedded(rri.enabled),
            rri,
            text: locale::LocaleText::default(),
        }
    }
}

impl Default for ItemRules {
    fn default() -> Self {
        Self::new(Rri::default())
    }
}
