//! The rule files no crate cited (src/net, src/systems).

// src/net/realm/spoilBook.js
pub mod spoil_book;
// src/systems/killEffects.js (ghostOf)
pub mod kill_effects;
// src/systems/item/heldOut.js
pub mod held_out;
// src/systems/spell/bookActs.js (the acts' count and words)
pub mod book_acts;
// src/systems/card/cardPackAsk.js (the buy's ask, the cards laid)
pub mod card_pack_ask;
// src/systems/item/craftAsk.js (the presses' gate and acts, the salvage's parts)
pub mod craft_ask;
// src/net/wild/wildInsureBook.js (the book's reads, refusal, act and spend)
pub mod wild_insure_book;
// src/net/royalSession.js (the words, the pass's wait, the contender's frames and ring)
pub mod royal_session;
// src/net/sailingCabinLink.js (the cabin lane's decisions)
pub mod sailing_cabin_link;
