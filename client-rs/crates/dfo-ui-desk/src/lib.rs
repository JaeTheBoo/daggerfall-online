//! DFO Online's larger windows beyond classic Daggerfall, ported from `src/ui` (the JS stays the source of truth).
//! Each window draws with dfo-ui's kit (classic art at DFU's 320x200, or the page kit for the JS's DOM panels), reads
//! its state through a small trait and answers every press as a request enum for the app to send on. Nothing here
//! decides an outcome, a price or a chance.

pub mod bank;
pub mod captain;
pub mod iconpicker;
pub mod itemmaker;
pub mod lockpick;
pub mod menu_picture;
pub mod plus;
pub mod profile;
pub mod pvpmenu;
pub mod shipyard;
pub mod sky;
pub mod social;
pub mod spyglass;
pub mod stats;
pub mod wyrd;

/// A font of 4-pixel glyphs for the tests: a word of n letters is 5n - 1 wide.
#[cfg(test)]
pub(crate) fn test_font() -> dfo_ui::text::Font {
    use dfo_assets::fnt::{FntFile, FntGlyph, FNT_GLYPH_COUNT};
    let glyphs = (0..FNT_GLYPH_COUNT).map(|_| FntGlyph { width: 4, data: vec![0; 32] }).collect();
    dfo_ui::text::Font { fnt: FntFile { fixed_width: 4, fixed_height: 7, glyphs }, tex: dfo_ui::TexId(0) }
}
