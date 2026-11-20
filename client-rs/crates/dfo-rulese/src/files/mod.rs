//! The rule files no crate cited (src/net, src/systems).

// net/realm/spoilBook.js
pub mod spoil_book;
// systems/killEffects.js (ghostOf)
pub mod kill_effects;
// systems/item/heldOut.js
pub mod held_out;
// systems/spell/bookActs.js (the acts' count and words)
pub mod book_acts;
// systems/card/cardPackAsk.js (the buy's ask, the cards laid)
pub mod card_pack_ask;
// systems/item/craftAsk.js (the presses' gate and acts, the salvage's parts)
pub mod craft_ask;
// net/wild/wildInsureBook.js (the book's reads, refusal, act and spend)
pub mod wild_insure_book;
// net/royalSession.js (the words, the pass's wait, the contender's frames and ring)
pub mod royal_session;
// net/sailingCabinLink.js (the cabin lane's decisions)
pub mod sailing_cabin_link;
