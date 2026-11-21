//! DFO Online's small windows, cards and doors, ported from `src/ui` (the JS stays the source of truth): the plain
//! parchment boxes, the transport, loot, history and Daedra windows, the item cards (armour, set, sigil, temperature),
//! the guild pages, the map marks and the shop and service doors. Each window draws with dfo-ui's kit, reads its
//! state through plain structs or a small trait, and answers presses as a request enum for the app to send on.
//! Nothing here decides an outcome, a price or a chance.

pub mod armory_text;
pub mod armour;
pub mod bank_ask;
pub mod boxes;
pub mod card;
pub mod chat_link;
pub mod daedra;
pub mod doors;
pub mod guild;
pub mod guild_art;
pub mod hall_of_records;
pub mod heraldry;
pub mod history;
pub mod loot_panel;
pub mod magic_item;
pub mod map_marks;
pub mod page_window;
pub mod panel;
pub mod peer_bind;
pub mod profile_body;
pub mod scrollbar;
pub mod set_card;
pub mod sigil_card;
pub mod sigil_rune;
pub mod sockets;
pub mod staff_flat_map;
pub mod temperature;
pub mod transport;
