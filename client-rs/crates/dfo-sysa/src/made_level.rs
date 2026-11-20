//! The made levels' law (`src/systems/madeLevel.js`): which made level a location is, every rule it bends (the save,
//! the rest, the map, a Mark or a Recall, companions, regeneration, flight, a death), and the words each refusal is
//! said in. Which location is which is the levels' own predicates: the caller hands the level here.

/// `MADE_LEVELS`.
pub const MADE_LEVELS: [&str; 4] = ["court", "hour", "spire", "ketch"];

/// The Spire's forgiveness: a jump buffer and a late press, seconds.
pub const EG_JUMP_BUFFER_S: f64 = 0.12;
pub const EG_LATE_PRESS_S: f64 = 0.12;
pub const EG_NO_FLIGHT_TEXT: &str = "The Spire's spans are walked, not flown.";

/// `MADE_LEVEL_RULE_KEYS`, in order.
pub const MADE_LEVEL_RULE_KEYS: [&str; 21] = [
    "save",
    "rest",
    "automap",
    "mark",
    "recall",
    "portalStone",
    "companions",
    "regen",
    "potions",
    "levitate",
    "slowfall",
    "techFlight",
    "jumpBuffer",
    "latePress",
    "runLeap",
    "resurrect",
    "avoidDeath",
    "death",
    "deathPenalty",
    "unstuck",
    "says",
];

/// A rule's value: the game's own (null), a word, or seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Null,
    Word(&'static str),
    Secs(f64),
}

/// The durations read 0 where no level sets them.
fn none_is_zero(rule: &str) -> bool {
    rule == "jumpBuffer" || rule == "latePress"
}

/// A level's own row: the rules it sets.
fn row(level: &str) -> Option<&'static [(&'static str, Rule)]> {
    use Rule::{Secs, Word as W};
    Some(match level {
        "court" => &[
            ("save", W("refused")),
            ("rest", W("refused")),
            ("automap", W("off")),
            ("mark", W("refused")),
            ("portalStone", W("refused")),
            ("companions", W("out")),
            ("regen", W("held")),
            ("death", W("castOut")),
            ("unstuck", W("refused")),
            ("says", W("mid")),
        ],
        "hour" => &[
            ("save", W("refused")),
            ("rest", W("refused")),
            ("automap", W("off")),
            ("mark", W("refused")),
            ("recall", W("refused")),
            ("portalStone", W("refused")),
            ("companions", W("out")),
            ("regen", W("held")),
            ("levitate", W("banned")),
            ("runLeap", W("refused")),
            ("death", W("final")),
            ("unstuck", W("wayHome")),
            ("says", W("hour")),
        ],
        "spire" => &[
            ("save", W("refused")),
            ("rest", W("refused")),
            ("automap", W("off")),
            ("mark", W("refused")),
            ("recall", W("refused")),
            ("portalStone", W("refused")),
            ("companions", W("out")),
            ("regen", W("held")),
            ("potions", W("timed")),
            ("levitate", W("banned")),
            ("slowfall", W("banned")),
            ("techFlight", W("refused")),
            ("jumpBuffer", Secs(EG_JUMP_BUFFER_S)),
            ("latePress", Secs(EG_LATE_PRESS_S)),
            ("runLeap", W("refused")),
            ("avoidDeath", W("refused")),
            ("death", W("fall")),
            ("deathPenalty", W("none")),
            ("unstuck", W("refused")),
            ("says", W("mid")),
        ],
        "ketch" => &[
            ("save", W("refused")),
            ("rest", W("refused")),
            ("automap", W("off")),
            ("mark", W("refused")),
            ("recall", W("refused")),
            ("portalStone", W("refused")),
            ("companions", W("out")),
            ("regen", W("held")),
            ("levitate", W("banned")),
            ("slowfall", W("banned")),
            ("techFlight", W("refused")),
            ("runLeap", W("refused")),
            ("avoidDeath", W("refused")),
            ("death", W("fall")),
            ("deathPenalty", W("none")),
            ("unstuck", W("refused")),
            ("says", W("mid")),
        ],
        _ => return None,
    })
}

/// `madeLevelRule(level, rule)`: the level's value; a key the law knows but the level leaves is the game's own (0
/// for a duration); no level, or a rule the law does not know, is null (0 for a duration).
pub fn made_level_rule(level: Option<&str>, rule: &str) -> Rule {
    if let Some(r) = level.and_then(row) {
        if MADE_LEVEL_RULE_KEYS.contains(&rule) {
            if let Some((_, v)) = r.iter().find(|(k, _)| *k == rule) {
                return *v;
            }
            return if none_is_zero(rule) { Rule::Secs(0.0) } else { Rule::Null };
        }
    }
    if none_is_zero(rule) {
        Rule::Secs(0.0)
    } else {
        Rule::Null
    }
}

/// `MADE_LEVEL_TEXT`: the words a level refuses a rule in.
fn text(level: &str, rule: &str) -> Option<&'static str> {
    let rows: &[(&str, &str)] = match level {
        "court" => &[
            ("save", "You cannot save in the Deadlands."),
            ("rest", "You cannot rest in the Deadlands."),
            ("automap", "You cannot map the Deadlands."),
            ("mark", "You cannot set a Mark in the Deadlands."),
            ("unstuck", "You cannot find a way free in the Deadlands."),
        ],
        "hour" => &[
            ("save", "You cannot save in the Shattered Hour."),
            ("rest", "You cannot rest in the Shattered Hour."),
            ("automap", "You cannot map the Shattered Hour."),
            ("mark", "You cannot set a Mark in the Shattered Hour."),
            ("recall", "Nothing answers a Recall in the Shattered Hour."),
        ],
        "spire" => &[
            ("save", "The Spire keeps no saves."),
            ("rest", "You can rest only at a Redoubt."),
            ("automap", "The Spire keeps no map."),
            ("mark", "The Spire holds you."),
            ("recall", "The Spire holds you."),
            ("unstuck", "The Spire holds you. The way home stands at a Redoubt."),
            ("techFlight", EG_NO_FLIGHT_TEXT),
        ],
        "ketch" => &[
            ("save", "You cannot save aboard the Ketch."),
            ("rest", "You cannot rest aboard the Ketch."),
            ("automap", "There is no map of the Ketch."),
            ("mark", "You cannot set a Mark here."),
            ("recall", "Recall does not work aboard the Ketch."),
            ("unstuck", "Use the anchor-lift or the stern lift to leave the Ketch."),
            ("techFlight", "The Sailwalk is walked, not flown."),
        ],
        _ => return None,
    };
    rows.iter().find(|(k, _)| *k == rule).map(|(_, v)| *v)
}

/// `madeLevelSays(level, rule)`: the words, or '' for no level or a rule it says nothing of.
pub fn made_level_says(level: Option<&str>, rule: &str) -> &'static str {
    level.and_then(|l| text(l, rule)).unwrap_or("")
}

/// `madeLevelHere()` over the host's word: a made level's name, or None (a word that failed is none).
pub fn made_level_here(word: Option<&str>) -> Option<&'static str> {
    MADE_LEVELS.iter().copied().find(|l| Some(*l) == word)
}
