//! The pure rules of `src/player/mobileEnemyActivate.js`: the info line's article, whether a peaceful foe passes the
//! click to the door behind it, and whether a foe is hostile to me. The pick, the talk and the pocket are the host's.
//!
//! CLIENT-DECIDES: `activateMobileEnemy`'s pickpocket (src/player/mobileEnemyActivate.js:216) rolls the theft and its gold on
//! the page where no server pocket answers; the server would roll it and grant the gold.

/// src/player/activate.js `DOOR_ACTIVATION_DISTANCE`: 128 x GLOBAL_SCALE.
pub const DOOR_ACTIVATION_DISTANCE: f64 = 128.0 * 0.025;
/// `YOU_SEE_A_TEXT`.
pub const YOU_SEE_A_TEXT: &str = "You see a %s.";
/// `YOU_SEE_AN_TEXT`.
pub const YOU_SEE_AN_TEXT: &str = "You see an %s.";
/// `YOU_SEE_PROPER_TEXT`.
pub const YOU_SEE_PROPER_TEXT: &str = "You see %s.";

/// `youSeeEnemyText(name)` in English: "an" before a vowel, "a" otherwise. An empty name reads "an", as the JS's
/// `includes('')` does.
pub fn you_see_enemy_text(name: &str) -> String {
    let vowel = name.chars().next().is_none_or(|c| "aeiouAEIOU".contains(c));
    (if vowel { YOU_SEE_AN_TEXT } else { YOU_SEE_A_TEXT }).replace("%s", name)
}

/// What the door test reads off a foe.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoeFlags {
    pub companion: bool,
    pub puppet: bool,
    /// `_pupMine`: another player's puppet that is on me.
    pub pup_mine: bool,
    /// `ai.isHostile`.
    pub hostile: bool,
}

/// `hostileToMe(foe)`.
pub fn hostile_to_me(foe: Option<&FoeFlags>) -> bool {
    match foe {
        None => false,
        Some(f) if f.puppet => f.pup_mine,
        Some(f) => f.hostile,
    }
}

/// `yieldsToDoor(foe, doorBehind, mode)`: a foe not hostile to me, before a door within its reach, passes the click.
pub fn yields_to_door(foe: Option<&FoeFlags>, door_behind: f64, steal_mode: bool) -> bool {
    let Some(f) = foe else { return false };
    if f.companion || steal_mode {
        return false;
    }
    !hostile_to_me(foe) && door_behind.is_finite() && door_behind <= DOOR_ACTIVATION_DISTANCE
}
