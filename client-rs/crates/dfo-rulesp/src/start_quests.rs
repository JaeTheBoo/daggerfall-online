//! A new character's first quests: `src/scenes/quest/questBridge.js` `gameStartQuests` and `GAME_START_QUESTS`.

use dfo_realm::starts::{is_start_quest_name, BAY_START_QUEST};

/// The curse's quest, every character's first.
pub const CURSE_QUEST: &str = "S0000977";

/// `GAME_START_QUESTS`: the curse's quest, then the Bay's start.
pub const GAME_START_QUESTS: [&str; 2] = [CURSE_QUEST, BAY_START_QUEST];

/// `gameStartQuests(start)`: the curse's quest, then the start's quest the character chose, or the Bay's. `start` is
/// `None` where the JS passes nothing (the default), else the JS `String(start)`.
pub fn game_start_quests(start: Option<&str>) -> [String; 2] {
    let s = start.filter(|s| is_start_quest_name(s)).unwrap_or(BAY_START_QUEST);
    [CURSE_QUEST.into(), s.into()]
}
