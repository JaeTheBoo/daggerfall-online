//! `src/systems/gsWords.js`: what a player reads when the game server's word differs from what the page showed.

/// A body whose foe the game server should have held and did not.
pub const GS_UNSERVED_BODY_TEXT: &str = "The body has no treasure. The server did not hold this foe.";
/// A body over a map cell's edge, searched from the side it fell on.
pub const GS_BODY_AWAY_TEXT: &str = "You cannot search this body from this side. Walk to its far side and try again.";
/// A swing the server refused: no hit and no miss.
pub const GS_BLOW_REFUSED_TEXT: &str = "That blow did not count.";
