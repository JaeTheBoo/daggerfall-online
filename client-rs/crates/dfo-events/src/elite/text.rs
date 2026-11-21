//! The Elite Breach's player words, ported from `EG_TEXT` in `src/net/eliteGates/egLaw.js`.

/// The event's name.
pub const NAME: &str = "Elite Breach";
/// The key's name.
pub const KEY_NAME: &str = "Weir Key";
/// The key's line.
pub const KEY_LINE: &str =
    "One of the Spire's portal keys, surrendered to the Kyn in 3E 398. Use it under open sky to open an Elite Breach.";
/// Offline.
pub const COLD: &str = "The key is cold. Go online to turn it.";
/// Indoors.
pub const SKY: &str = "The key wants open sky.";
/// Another breach near.
pub const NEAR: &str = "Another breach stands near.";
/// One held already.
pub const HELD: &str = "You hold a breach already.";
/// The relay refused.
pub const SHUT: &str = "The Spire's road is shut. Try again soon.";
/// Busy.
pub const HOLDS_BUSY: &str = "You cannot turn the key right now.";
/// In a duel.
pub const HOLDS_DUEL: &str = "You cannot open a breach in a duel.";
/// In a siege.
pub const HOLDS_SIEGE: &str = "The wards of this battle hold the key cold.";
/// Foes near.
pub const HOLDS_ENEMIES: &str = "You cannot open a breach with enemies nearby.";
/// Travelling.
pub const HOLDS_JOURNEY: &str = "You cannot open a breach while you travel.";
/// In water.
pub const WATER: &str = "The key will not turn in the water.";
/// Aboard.
pub const ABOARD: &str = "The key will not turn aboard a boat.";
/// No room.
pub const ROOM: &str = "There is no room for it here.";
/// The start window's first hall.
pub const START_HALL: &str = "Hall 1";
/// A quest falls due.
pub const QUEST_DUE: &str = "A quest falls due before the breach can close.";
/// The Wager's done button.
pub const WAGER_DONE: &str = "Done";
/// One decree a family.
pub const WAGER_FAMILY: &str = "The Wager takes one decree from each family.";
/// Three at most.
pub const WAGER_FULL: &str = "The Wager takes three decrees at most.";
/// The arch's plaque.
pub const PLAQUE_SUB: &str = "The Battlespire";
/// The breach seen.
pub const SIGHT: &str = "an Elite Breach";
/// The key rusts.
pub const RUST: &str = "The key turns to rust.";
/// No keys.
pub const NO_KEYS: &str = "You hold no Weir Key.";
/// A guest.
pub const GUEST: &str = "Sign in to open an Elite Breach.";
/// The key turns.
pub const OPENING: &str = "The Weir Key turns. The Spire answers.";
/// The breach is open.
pub const OPENS: &str = "The breach is open. Step through.";
/// Answer outside.
pub const INDOORS: &str = "Answer from open ground.";
/// The hall wakes.
pub const WAKES: &str = "The hall wakes.";
/// The door opens.
pub const DOOR: &str = "The way down opens.";
/// Pulled down.
pub const PULLED: &str = "The Spire pulls you down.";
/// Torn.
pub const TORN: &str = "The Covenant tears the breach shut.";
/// Fallen for good.
pub const FALLEN: &str = "The Spire will not take you back.";
/// Cast back.
pub const CAST_BACK: &str = "The void casts you back.";
/// A Redoubt's rest.
pub const REST: &str = "The Redoubt holds the count.";
/// The stair down.
pub const DESCEND: &str = "The stair down opens.";
/// The way home.
pub const WAY_HOME: &str = "The way home";
/// Walk home.
pub const WALK_HOME: &str = "Walk home? The Redoubts you took are kept.";
/// Over.
pub const ENDED: &str = "The breach is over.";
/// The Rehearsal.
pub const REHEARSAL: &str = "Rehearse: Halls 1-5, no key";
/// The Rehearsal over.
pub const REHEARSAL_DONE: &str = "The Rehearsal is over. The Spire waits for a key.";
/// No saves.
pub const NO_SAVE: &str = "The Spire keeps no saves.";
/// No map.
pub const NO_MAP: &str = "The Spire keeps no map.";
/// No rest.
pub const NO_REST: &str = "You can rest only at a Redoubt.";
/// No recall.
pub const NO_RECALL: &str = "The Spire holds you.";
/// No companions.
pub const NO_COMPANIONS: &str = "Your companions cannot follow you into the Spire.";

/// Not within a place.
pub fn within(place: &str) -> String {
    format!("You cannot open a breach within {place}.")
}
/// A start from a Redoubt.
pub fn start_redoubt(w: &str, band: &str) -> String {
    format!("Redoubt {w} - {band}")
}
/// The stake.
pub fn stake(n: &str) -> String {
    format!("Weir Keys: {n}. One will be staked.")
}
/// Leave some behind.
pub fn without(names: &str) -> String {
    format!("Go without {names}?")
}
/// A start not earned.
pub fn not_start(w: &str) -> String {
    format!("You have not taken Redoubt {w} this season.")
}
/// The Wager's line (empty names read "none").
pub fn wager(names: &str) -> String {
    if names.is_empty() {
        "The Wager: none".into()
    } else {
        format!("The Wager: {names}")
    }
}
/// The company.
pub fn company(opener: &str) -> String {
    format!("{opener}'s company")
}
/// The call.
pub fn call(opener: &str) -> String {
    format!("{opener} opens an Elite Breach.")
}
/// Answer the call.
pub fn answer(left: &str) -> String {
    format!("Answer the call - {left}")
}
/// Sealed.
pub fn sealed(left: &str) -> String {
    format!("The breach opens in {left}.")
}
/// Too late.
pub fn late(opener: &str) -> String {
    format!("The breach has closed behind {opener}'s company.")
}
/// Not of the company.
pub fn outside(opener: &str) -> String {
    format!("The breach answers only to {opener}'s company.")
}
/// The gathering.
pub fn gather(k: &str, n: &str) -> String {
    format!("{k} of {n} here")
}
/// The count.
pub fn count(left: &str) -> String {
    format!("The count: {left}")
}
/// A body falls.
pub fn falls(who: &str) -> String {
    format!("{who} falls.")
}
/// A Redoubt.
pub fn redoubt(w: &str) -> String {
    format!("Redoubt {w}")
}
/// A Redoubt's subtitle: its band.
pub fn redoubt_sub(band: &str) -> String {
    band.to_string()
}
