//! DFO Online's HUD pieces beyond classic Daggerfall, ported from `src/ui` (the JS stays the source of truth): the
//! movable HUD and its editor, the card table's panel, the escort faces, the tips, tags, readouts and dials. Each piece
//! draws with dfo-ui's quads in window pixels ([`kit`]), reads its state from a plain struct or a small trait and
//! answers a press as a request enum for the app to send on. Nothing here decides an outcome, a price or a chance.

pub mod action_text;
pub mod bar_loss;
pub mod bow_bloom;
pub mod combat_feel;
pub mod dial_classic_art;
pub mod dragon_bar;
pub mod escort;
pub mod event_board;
pub mod fps;
pub mod gfx_prep;
pub mod hit_numbers;
pub mod iliac;
pub mod iliac_back;
pub mod interior_load;
pub mod kit;
pub mod layout;
pub mod mode_icons;
pub mod mode_wheel;
pub mod name_plate;
pub mod pad_glyphs;
pub mod pixel_dial;
pub mod quickslot_tags;
pub mod screenshot;
pub mod sounds;
pub mod staff_pilot;
pub mod staff_tags;
pub mod technique_glyph;
pub mod tips;
pub mod touch_held;
pub mod town_panel;
pub mod waypoint_flags;
