//! Port of src/ui/menu/menuPicture.js: a piece's picture for a menu's row. A material in the Stores, a row on the
//! Market and a trader's piece show the game's own item picture beside their name: the item the Stores would hand
//! out (mint_material_item), or the piece itself, read off its inventory record and fitted to a row's box. With no
//! game data there is none, and the row is words.
//!
//! Departure: the JS asks the fitted icon here and hands back `{ src, w, h }`; this hands back the request (archive,
//! record, box, dye) and the host's fitted-icon door draws it.

use dfo_items::picture::{inventory_item_image, Identity};
use dfo_items::{Item, ItemRules};
use dfo_trades::professions::items::mint_material_item;
use dfo_ui::itemicon::slot_box;

/// A menu row's picture box: the shop's row's.
pub const MENU_PICTURE_BOX: f64 = slot_box::ROW;

/// The fitted icon a row asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuPicture {
    pub archive: u16,
    pub record: u16,
    pub box_px: f64,
    /// The dye and its swatch, or none: drawn as it is.
    pub dye: Option<(u8, i64)>,
}

/// itemPicture: a piece's picture, or None for none.
pub fn item_picture(item: Option<&Item>, rules: &ItemRules, who: Identity, box_px: f64) -> Option<MenuPicture> {
    let img = inventory_item_image(item?, &rules.book, &rules.rri, who)?;
    let (archive, record) = img.address()?;
    // the JS's `!img?.archive`: archive 0 is no picture
    (archive != 0).then_some(MenuPicture { archive, record, box_px, dye: img.dye_pair() })
}

/// materialPicture: the item the Stores would withdraw `key` as, pictured; None for a key with no item.
pub fn material_picture(key: &str, rules: &ItemRules, cc_on: bool, who: Identity, box_px: f64) -> Option<MenuPicture> {
    item_picture(mint_material_item(rules, key, cc_on).as_ref(), rules, who, box_px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_picture_as_the_js() {
        let rules = ItemRules::default();
        let at = |k| {
            material_picture(k, &rules, false, Identity::default(), MENU_PICTURE_BOX)
                .map(|p| (p.archive, p.record, p.dye))
        };
        // node: inventoryItemImage(mintMaterialItem(k)) for each key
        assert_eq!(at("metal:iron"), Some((254, 63, None)));
        assert_eq!(at("metal:copper"), Some((254, 66, None)));
        assert_eq!(at("food:orange"), Some((213, 0, None)));
        assert_eq!(at("p1:0"), None);
        assert_eq!(at("bogus"), None);
        assert_eq!(item_picture(None, &rules, Identity::default(), MENU_PICTURE_BOX), None);
    }
}
