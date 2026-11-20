//! The magic rules the client shows and predicts, ported from the JS in `src/` and matched to it by
//! `conformance/magic.fixture.mjs`:
//!
//! - [`record`]: spell records as plain structs, a mod's SpellRecords.json merged over SPELLS.STD, and the
//!   [`record::SpellFiles`] trait the file readers (dfo-assets) are handed in through.
//! - [`cost`]: what a spell costs to buy and to cast (both of DFU's cost formulas).
//! - [`maker`]: the spell maker's limits, its record builder and its Buy ladder; whether the maker could have made a
//!   spell, and a spell held to its limits.
//! - [`prices`]: a shop's offer and the maker's price, with the hall's band and the Witches Festival; what a shop
//!   pays a seller.
//! - [`power`]: a school past 100, the named spell power and pierce modifiers, and the school a signature spell
//!   is cast in.
//! - [`casting`]: the cast rate, the casting hands' frames and release, the readied hands, the ready gate.
//! - [`alchemy`]: the potions a station lists, a brew's spend, count, Potent chance and XP, Essences, the
//!   enchanter's discount.
//! - [`enchant`]: the item maker's power (templates, crafted jewels, RRI armour), the catalogue's row costs, the rows a
//!   piece keeps, and the decisions.
//!
//! The servers decide what a cast does, what a brew makes and what is paid: these show the figures and shape the
//! asks. Effects as shown are dfo-sheet's; the cast intent's wire parts (spell key, carried spell, used item) are
//! dfo-wire's and dfo-net's.

pub mod alchemy;
pub mod casting;
pub mod cost;
pub mod enchant;
pub mod maker;
pub mod power;
pub mod prices;
pub mod record;
