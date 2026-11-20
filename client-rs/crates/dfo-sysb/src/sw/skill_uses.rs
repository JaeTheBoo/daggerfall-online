//! The skill uses the page and the game server count by one rule (src/systems/skillUses.js).

use dfo_sheet::skills::id;
use serde_json::Value;

/// `backstabCounts(facingAway, foe)`: a blow on a foe facing away teaches Backstabbing, unless the foe is a
/// watchful revenant (`foe.entity.revenant.edge.watchful === true`).
pub fn backstab_counts(facing_away: bool, foe: Option<&Value>) -> bool {
    let watchful =
        foe.and_then(|f| f.pointer("/entity/revenant/edge/watchful")).is_some_and(|w| w == &Value::Bool(true));
    facing_away && !watchful
}

/// `tongueUses(pacified, lang)` (EnemySenses.cs:504-528): 3 for a foe talked down, 1 for a failed monster tongue,
/// none for a failed Etiquette or Streetwise.
pub fn tongue_uses(pacified: bool, lang: f64) -> u32 {
    if pacified {
        3
    } else if lang != id::ETIQUETTE as f64 && lang != id::STREETWISE as f64 {
        1
    } else {
        0
    }
}

/// A jump's air time on flat ground (`JUMP_FLOOR_S`): a jump's use comes at most once in it.
pub const JUMP_FLOOR_S: f64 = 0.45;
/// Jump credits banked (`JUMP_CREDIT_BANK`).
pub const JUMP_CREDIT_BANK: f64 = 2.0;

/// `paceJump(bank, s, jumped)`: `bank` gains a credit each JUMP_FLOOR_S, up to the bank's cap; a jump after `s`
/// seconds takes one. True when it counts.
pub fn pace_jump(bank: &mut f64, s: f64, jumped: bool) -> bool {
    *bank = crate::js::min(JUMP_CREDIT_BANK, *bank + crate::js::max(0.0, s) / JUMP_FLOOR_S);
    if !jumped || *bank < 1.0 {
        return false;
    }
    *bank -= 1.0;
    true
}
