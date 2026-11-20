//! The classic art's pure parts (`src/ui/enhanced/enhancedArt.js`): an item's shown name, and where spell icon `n`
//! stands on ICON00I0.IMG.
//!
//! Departure: the pictures themselves (`itemIconUrl`, `sheetCutUrl`, `spellIconPicture`, `paintFrame`) are the app's,
//! handed in as `TexId`s; `itemLongName` is the item law's, and `item_name` takes its answer.

/// `SPELL_ICON_COUNT` (src/systems/spell/spellMaker.js): the icons on ICON00I0.
pub const SPELL_ICON_COUNT: i64 = 69;
/// `SPELL_ICON_ROW_COUNT`: twenty to a row.
pub const SPELL_ICON_ROW_COUNT: i64 = 20;

/// `itemName`: the item law's long name, or "Item" when it has none.
pub fn item_name(long: Option<&str>) -> String {
    long.filter(|n| !n.is_empty()).unwrap_or("Item").to_string()
}

/// `spellIconRect`: icon `index`'s 16px square `[x, y, w, h]` on the sheet, or none past it.
pub fn spell_icon_rect(index: i64) -> Option<[i64; 4]> {
    (0..SPELL_ICON_COUNT)
        .contains(&index)
        .then(|| [(index % SPELL_ICON_ROW_COUNT) * 16, (index / SPELL_ICON_ROW_COUNT) * 16, 16, 16])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_icon_rects() {
        assert_eq!(item_name(None), "Item");
        assert_eq!(item_name(Some("")), "Item");
        assert_eq!(item_name(Some("Dwarven Longsword")), "Dwarven Longsword");
        assert_eq!(spell_icon_rect(0), Some([0, 0, 16, 16]));
        assert_eq!(spell_icon_rect(21), Some([16, 16, 16, 16]));
        assert_eq!(spell_icon_rect(-1), None);
        assert_eq!(spell_icon_rect(SPELL_ICON_COUNT), None);
    }
}
