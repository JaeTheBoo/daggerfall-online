//! DFO Online's front screens, ported from `src/ui` (the JS stays the source of truth): the leveling question and the
//! virtue level-up, the intro film's cue, map and shaders, the title flame, the controller's front-door loop, the
//! Tamriel trace and tiles, the character slots, the pack picker, the tutorial popup and the small front-door pieces.
//! Each screen draws with dfo-ui's kit, reads its state through a small struct or trait and answers a press as a
//! request enum. Nothing here decides an outcome.

pub mod character_slots;
pub mod film_build;
pub mod front;
pub mod intro_cue;
pub mod intro_film;
pub mod intro_landscape;
pub mod intro_map;
pub mod intro_screen;
pub mod intro_sky;
pub mod leveling;
pub mod menu_pad;
pub mod pack_pages;
pub mod pack_picker;
pub mod tamriel_tiles;
pub mod tamriel_trace;
pub mod title_flame;
pub mod tutorial;
pub mod virtue;
