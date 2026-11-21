//! The Arena window's presses that pass the gate (dfo-app panels::arena_gate, scenes/arena/arenaGate.js:windowAct),
//! routed as the JS sends them. The hall's words ride the arena hall's own socket and the bouts the relay's floor
//! rooms, neither of which this client opens yet: each is named here, so the world says which word is missing.

use super::UiRoute;

/// The route of arena press `kind`.
pub fn route(kind: &str) -> UiRoute {
    UiRoute::Unported(match kind {
        // arenaOnline.js:act: `{ k: 'q', lv, b?, u? }` on the hall socket (hallSend)
        "queue" | "casual" => "arenaOnline.js act: the hall socket's queue word { k: 'q', lv, b, u }",
        "unqueue" => "arenaOnline.js act: the hall socket's leave word { k: 'x' }",
        "accept" | "decline" => "arenaOnline.js act: the hall socket's offer answer { k: 'y' | 'n', o }",
        "spectate" => "arenaOnline.js act: goTo a watched bout's relay room (kind 'watch', o)",
        k if k.starts_with("priv") => "arenaOnline.js sessionAct: the private session's hall words",
        // arenaGate.js:windowAct hands these to the Herald (heraldAct), whose floor asks accountArena.attempt
        "fight" => "arenaOnline.js fightLadder: goTo the ladder floor, then accountArena.attempt's ticket",
        "watch" => "arenaGate.js heraldAct('watch'): the hour's exhibition room on the relay",
        "wager" => "arenaGate.js wager: the book's stake has no realm act (the save's arenaBook)",
        _ => return UiRoute::Refused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_arena_press_names_its_missing_word() {
        for k in ["queue", "casual", "unqueue", "accept", "decline", "spectate", "privHost", "fight", "watch", "wager"]
        {
            assert!(matches!(route(k), UiRoute::Unported(_)), "{k}");
        }
        assert_eq!(route("nonsense"), UiRoute::Refused);
    }
}
