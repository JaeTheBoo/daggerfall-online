//! The player's palette for the Sky-Ketch's art (`src/scenes/ketch/ketchDeckHost.js` ketchPaletteRgb): ART_PAL.COL's
//! 256 colours, 768 bytes past the file's header. Reading the file once, off the game's data, is the host's.

use dfo_assets::palette::DfPalette;

/// ketchPaletteRgb's read: the 768 colour bytes of ART_PAL.COL, or None where the bytes are no palette (or there are
/// none: `bytes` None, the JS's null where there is no game data).
pub fn ketch_palette_rgb(bytes: Option<&[u8]>) -> Option<Vec<u8>> {
    let pal = DfPalette::from_file(bytes?, "ART_PAL.COL").ok()?;
    let h = pal.header_length();
    Some(pal.buffer()[h..h + 768].to_vec())
}
