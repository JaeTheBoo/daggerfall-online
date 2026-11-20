//! The acts (`src/systems/questlines/qlActs.js`): what a player did in one of the game's features, heard by every running stamped quest
//! ([`crate::Machine::questlines_act`]), and the elite foe's act (`src/systems/questlines/qlEliteFoe.js`).
//!
//! Full paths of the JS this module ports (in part): `src/systems/questlines/qlActs.js`,
//! `src/systems/questlines/qlEliteFoe.js`.

/// Every act a feature says, and its family (`ACT_KINDS`).
pub const ACT_KINDS: [(&str, &str); 29] = [
    ("fish-caught", "gather"),
    ("herb-gathered", "gather"),
    ("ore-mined", "gather"),
    ("wood-chopped", "gather"),
    ("piece-crafted", "make"),
    ("gem-socketed", "loot"),
    ("piece-reforged", "loot"),
    ("gambit-won", "tavern"),
    ("cards-won", "tavern"),
    ("port-reached", "sea"),
    ("cargo-delivered", "sea"),
    ("ship-struck", "sea"),
    ("raid-repelled", "world"),
    ("arena-won", "world"),
    ("revenant-knelt", "world"),
    ("star-taken", "world"),
    ("wyrd-met", "world"),
    ("rite-broken", "endgame"),
    ("breach-closed", "endgame"),
    ("elite-foe-slain", "endgame"),
    ("redoubt-taken", "endgame"),
    ("valkynaz-felled", "endgame"),
    ("hour-broken", "endgame"),
    ("serpent-slain", "endgame"),
    ("dragon-slain", "endgame"),
    ("star-held", "endgame"),
    ("heart-star-held", "endgame"),
    ("ketch-boarded", "endgame"),
    ("ketch-cell-banked", "endgame"),
];
/// `warden-felled` closes the list; kept apart so the array above stays a line per family.
pub const ACT_WARDEN: &str = "warden-felled";

/// The acts no find pays (`ACT_NOT_FOUND`).
pub const ACT_NOT_FOUND: [&str; 4] = ["elite-foe-slain", "wyrd-met", "ketch-boarded", "ketch-cell-banked"];

/// An act this file names.
pub fn is_act(kind: &str) -> bool {
    kind == ACT_WARDEN || ACT_KINDS.iter().any(|(k, _)| *k == kind)
}

/// `eliteFoeSlainIn`: a kill of the player's of an elite foe standing as an Elite-tier dungeon's.
pub fn elite_foe_slain_in(elite_foe: bool, elite: bool, dungeon_tier: &str) -> bool {
    elite_foe && elite && dungeon_tier == "elite"
}
