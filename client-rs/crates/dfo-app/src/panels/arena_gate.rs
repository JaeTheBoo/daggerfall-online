//! scenes/arena/arenaGate.js `windowAct`: the Arena window's presses, each refused at the gate in its own words before
//! it leaves the client - a press the window allowed a frame ago may not stand now. What passes goes to the server as
//! the window's `arena` ask; the online acts (the hall's queue, an offer's answer, the stands, a private session) are
//! never refused here, as the JS hands them to the realm whatever stands.
//!
//! This client is always online, so the save's own paths (the book's offline wager, a kept replay) are the online ones.

use dfo_arena::arena::herald::FIGHT_HEALTH_MIN;
use dfo_arena::arena::text;

/// What the gate reads when a press comes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GateIn {
    /// `deps.atGate()`: standing at the colosseum's gate.
    pub at_gate: bool,
    /// The share of health left (`P.health / P.maxHealth`).
    pub health_share: f64,
    /// The account's climb is known (`on.climb()`), and with it whether a ladder bout is left (`nextLadderBout`).
    pub climb: Option<bool>,
}

/// `windowAct(kind, data)`: `Err(text)` when the gate refuses (the window says `text`), `Ok` when the press goes on.
// CLIENT-DECIDES: the gate's refusals are the JS host's own checks (arenaGate.js:windowAct); the server judges again.
pub fn press(kind: &str, g: &GateIn) -> Result<(), &'static str> {
    match kind {
        "wager" | "watch" | "fight" if !g.at_gate => Err(text::window::WHY_GATE),
        "wager" | "watch" => Ok(()),
        "queue" | "casual" | "unqueue" | "accept" | "decline" | "spectate" => Ok(()),
        k if k.starts_with("priv") => Ok(()),
        "replay" => Err(text::replay::OFFLINE),
        "fight" => match g.climb {
            None => Err(text::online::CLIMB_WAIT),
            Some(false) => Err(text::herald::LADDER_DONE),
            Some(true) if g.health_share < FIGHT_HEALTH_MIN => Err(text::window::WHY_HURT),
            Some(true) => Ok(()),
        },
        _ => Err(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gate_refuses_in_the_windows_words() {
        let away = GateIn { at_gate: false, health_share: 1.0, climb: Some(true) };
        assert_eq!(press("fight", &away), Err(text::window::WHY_GATE));
        assert_eq!(press("wager", &away), Err(text::window::WHY_GATE));
        assert_eq!(press("queue", &away), Ok(()));
        assert_eq!(press("privHost", &away), Ok(()));
        let here = GateIn { at_gate: true, ..away };
        assert_eq!(press("fight", &here), Ok(()));
        assert_eq!(press("fight", &GateIn { health_share: 0.2, ..here }), Err(text::window::WHY_HURT));
        assert_eq!(press("fight", &GateIn { climb: None, ..here }), Err(text::online::CLIMB_WAIT));
        assert_eq!(press("fight", &GateIn { climb: Some(false), ..here }), Err(text::herald::LADDER_DONE));
        assert_eq!(press("replay", &here), Err(text::replay::OFFLINE));
        assert_eq!(press("nonsense", &here), Err(""));
    }
}
