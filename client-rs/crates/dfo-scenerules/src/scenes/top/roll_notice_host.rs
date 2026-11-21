//! The words of `src/scenes/rollNoticeHost.js`: a Roll faction's name and the standing's line after an adoption.
//! Which of the twenty-two the character belongs to (`rollMembershipsOf`, from the guild book) is the caller's.

use serde_json::json;

use crate::js::t;

/// `ROLL_NAMES`: the twenty-two by the port's own names (faction id, key, English).
const ROLL_NAMES: [(i64, &str, &str); 22] = [
    (41, "chapters.guild.fighters", "Fighters Guild"),
    (40, "chapters.guild.mages", "Mages Guild"),
    (42, "chapters.guild.thieves", "Thieves Guild"),
    (108, "chapters.guild.brotherhood", "Dark Brotherhood"),
    (26, "chapters.guild.akatosh", "Temple of Akatosh"),
    (21, "chapters.guild.arkay", "Temple of Arkay"),
    (29, "chapters.guild.dibella", "Temple of Dibella"),
    (27, "chapters.guild.julianos", "Temple of Julianos"),
    (35, "chapters.guild.kynareth", "Temple of Kynareth"),
    (24, "chapters.guild.mara", "Temple of Mara"),
    (33, "chapters.guild.stendarr", "Temple of Stendarr"),
    (22, "chapters.guild.zenithar", "Temple of Zenithar"),
    (411, "chapters.guild.horn", "Host of the Horn"),
    (368, "chapters.guild.dragon", "Knights of the Dragon"),
    (410, "chapters.guild.flame", "Knights of the Flame"),
    (417, "chapters.guild.hawk", "Knights of the Hawk"),
    (413, "chapters.guild.owl", "Knights of the Owl"),
    (409, "chapters.guild.rose", "Knights of the Rose"),
    (415, "chapters.guild.wheel", "Knights of the Wheel"),
    (408, "chapters.guild.candle", "Order of the Candle"),
    (414, "chapters.guild.raven", "Order of the Raven"),
    (416, "chapters.guild.scarab", "Order of the Scarab"),
];

/// `standingName`: a guild faction's name as the player reads it; any faction outside the twenty-two is its number.
pub fn standing_name(f: i64) -> String {
    ROLL_NAMES.iter().find(|r| r.0 == f).map_or_else(|| f.to_string(), |r| t(r.1, r.2, &json!({})))
}

/// One move of an adoption (src/net/npcChapterLaw.js `rollMovesOf`): the faction, the standing's move and what was owed and
/// paid, the standing now and what is still owed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandingMove {
    pub f: i64,
    pub delta: Option<i64>,
    pub paid: Option<i64>,
    pub now: i64,
    pub owed: i64,
}

/// `Intl.ListFormat(en, { type: 'conjunction' })`.
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// `standingItem`: one move, said.
fn standing_item(c: &StandingMove) -> String {
    let delta = c.delta.unwrap_or(0);
    let args = json!({
        "name": standing_name(c.f),
        "now": c.now,
        "owed": c.owed,
        "paid": c.paid.unwrap_or(0),
        "delta": if delta > 0 { format!("+{delta}") } else { delta.to_string() },
    });
    let owed = c.owed > 0;
    let (moved, paid) = (delta != 0, c.paid.unwrap_or(0) != 0);
    let (key, en) = match (moved && paid, moved, owed) {
        (true, _, true) => (
            "chapters.standing.bothOwed",
            "{name} {delta}, and {paid} of what was owed arrived (now {now}, {owed} more to come)",
        ),
        (true, _, false) => {
            ("chapters.standing.both", "{name} {delta}, and {paid} of what was owed arrived (now {now})")
        }
        (false, true, true) => ("chapters.standing.itemOwed", "{name} {delta} (now {now}, {owed} more to come)"),
        (false, true, false) => ("chapters.standing.item", "{name} {delta} (now {now})"),
        (false, false, true) => {
            ("chapters.standing.paidOwed", "{name}: {paid} of what was owed arrived (now {now}, {owed} more to come)")
        }
        (false, false, false) => ("chapters.standing.paid", "{name}: {paid} of what was owed arrived (now {now})"),
    };
    t(key, en, &args)
}

/// `standingLine`: one line for an adoption's moves, or None when nothing moved. The guilds in `mine` (the
/// character's Roll memberships) are named; the rest are counted.
pub fn standing_line(mine: &[i64], changes: &[StandingMove]) -> Option<String> {
    let moved: Vec<&StandingMove> =
        changes.iter().filter(|c| c.delta.is_some_and(|d| d != 0) || c.paid.is_some_and(|p| p != 0)).collect();
    if moved.is_empty() {
        return None;
    }
    let named: Vec<String> = moved.iter().filter(|c| mine.contains(&c.f)).map(|c| standing_item(c)).collect();
    let others = moved.len() - named.len();
    if named.is_empty() {
        return Some(t(
            "chapters.standing.othersOnly",
            "Standing moved with {n, plural, one {# guild} other {# guilds}} you do not belong to.",
            &json!({ "n": others }),
        ));
    }
    let mut list = named;
    if others > 0 {
        list.push(t(
            "chapters.standing.others",
            "{n, plural, one {# other guild} other {# other guilds}}",
            &json!({ "n": others }),
        ));
    }
    Some(t("chapters.standing.line", "Standing: {list}", &json!({ "list": and_list(&list) })))
}
