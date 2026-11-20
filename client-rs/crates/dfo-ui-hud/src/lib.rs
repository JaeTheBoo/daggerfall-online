//! DFO Online's HUD pieces beyond classic Daggerfall, ported from `src/ui` (the JS stays the source of truth): the
//! movable HUD and its editor, the card table's panel, the escort faces, the tips, tags, readouts and dials. Each piece
//! draws with dfo-ui's quads in window pixels ([`kit`]), reads its state from a plain struct or a small trait and
//! answers a press as a request enum for the app to send on. Nothing here decides an outcome, a price or a chance.

pub mod escort;
pub mod fps;
pub mod gfx_prep;
pub mod iliac;
pub mod mode_wheel;
pub mod pad_glyphs;
pub mod pixel_dial;
pub mod kit;
pub mod layout;
pub mod staff_tags;
pub mod tips;
