//! An item's own picture for the world's GL, from `src/ui/item/itemIconColor32.js`: the key that names a picture
//! (its archive, record and dye, and the swatch the classic arm dyes by), so two pieces that look alike share one
//! upload, and how long one is waited for.
//!
//! Departures: finding the picture (`inventoryItemImage`), asking the pack's door and reading the pixels back are the
//! host's asset loader; the dye's token (`dyeToken`) is the dye law's and comes in as text.

/// How long a picture is waited for before the piece keeps its pile, and how often it is asked for meanwhile.
pub const ICON_WAIT_MS: u32 = 4000;
pub const ICON_ASK_MS: u32 = 200;

/// `itemIconKey`: `dye` the raw dye as the JS prints it (none for null or ''), `dye_token` its token.
pub fn item_icon_key(archive: i64, record: i64, dye_token: &str, dye: Option<&str>, dye_target: Option<i64>) -> String {
    let mut k = format!("{archive}_{record}");
    if !dye_token.is_empty() {
        k += &format!("_{dye_token}");
    }
    if let (Some(t), Some(d)) = (dye_target, dye.filter(|d| !d.is_empty())) {
        k += &format!("_t{t}d{d}");
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(item_icon_key(301, 4, "", None, None), "301_4");
        assert_eq!(item_icon_key(301, 4, "Blue", Some("Blue"), None), "301_4_Blue");
        assert_eq!(item_icon_key(301, 4, "Red", Some("2"), Some(7)), "301_4_Red_t7d2");
    }
}
