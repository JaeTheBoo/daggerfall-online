//! A blow evaded in a fight (`src/combat/pvpEvade.js` pvpEvadeHeard): the attacker's own miss is reported as a miss;
//! the one evading reads a line. `pvpDodging` and `pvpGearEvade` are dfo-combat `damage::pvp`.

/// The line the player who evaded reads.
pub const PVP_EVADE_TEXT: &str = "You evade the blow.";

/// What the page does when the referee says a blow was evaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvadeHeard {
    /// The player's own blow: report it as a miss (src/combat/formulas.js reportPlayerAttack).
    Missed,
    /// The player evaded: show the line.
    Line(&'static str),
}

/// `pvpEvadeHeard(mine)`.
pub fn pvp_evade_heard(mine: bool) -> EvadeHeard {
    if mine {
        EvadeHeard::Missed
    } else {
        EvadeHeard::Line(PVP_EVADE_TEXT)
    }
}
