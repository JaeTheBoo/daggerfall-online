//! What the Roll's tracker says in chat (`src/scenes/rollNoticeHost.js`): a guild standing that moved, the book held
//! at rank 7, the day's cap on quest standing, and a reward lost to the most a standing holds. The numbers are the
//! Roll's (the server's); this only words them. The words are English: the locale tables are the text core's.
//!
//! Left to the rule side: which guilds the character belongs to (`rollMembershipsOf`, read off the active book) and
//! what is owed (`standingOwedOf`). The caller hands both in.

/// The guilds' faction ids (DFU's constants: Guild.cs, Temple.Divines, KnightlyOrder.Orders) and the port's names for
/// them, the twenty-two the Roll keeps.
pub const ROLL_NAMES: [(i64, &str); 22] = [
    (41, "Fighters Guild"),
    (40, "Mages Guild"),
    (42, "Thieves Guild"),
    (108, "Dark Brotherhood"),
    (26, "Temple of Akatosh"),
    (21, "Temple of Arkay"),
    (29, "Temple of Dibella"),
    (27, "Temple of Julianos"),
    (35, "Temple of Kynareth"),
    (24, "Temple of Mara"),
    (33, "Temple of Stendarr"),
    (22, "Temple of Zenithar"),
    (411, "Host of the Horn"),
    (368, "Knights of the Dragon"),
    (410, "Knights of the Flame"),
    (417, "Knights of the Hawk"),
    (413, "Knights of the Owl"),
    (409, "Knights of the Rose"),
    (415, "Knights of the Wheel"),
    (408, "Order of the Candle"),
    (414, "Order of the Raven"),
    (416, "Order of the Scarab"),
];

/// `MAX_REPUTATION`: the most a standing holds.
pub const MAX_REPUTATION: i64 = 100;

/// `standingName`: a guild's name, or its number for any other faction.
pub fn standing_name(f: i64) -> String {
    ROLL_NAMES.iter().find(|(id, _)| *id == f).map_or_else(|| f.to_string(), |(_, n)| n.to_string())
}

/// English's conjunction list (`Intl.ListFormat`): "a", "a and b", "a, b, and c".
pub fn list_of(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// One move the Roll reports (`rollMovesOf`): the faction, what quests moved, what was paid of the owed, the
/// standing now and what is still owed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StandingMove {
    pub f: i64,
    pub delta: Option<i64>,
    pub paid: Option<i64>,
    pub now: i64,
    pub owed: i64,
}

fn standing_item(c: &StandingMove) -> String {
    let name = standing_name(c.f);
    let (now, owed) = (c.now, c.owed);
    let delta = match c.delta {
        Some(d) if d > 0 => format!("+{d}"),
        Some(d) => d.to_string(),
        None => "0".into(),
    };
    let paid = c.paid.unwrap_or(0);
    let more = if owed > 0 { format!(", {owed} more to come") } else { String::new() };
    let d = c.delta.unwrap_or(0);
    if d != 0 && paid != 0 {
        return format!("{name} {delta}, and {paid} of what was owed arrived (now {now}{more})");
    }
    if d != 0 {
        return format!("{name} {delta} (now {now}{more})");
    }
    format!("{name}: {paid} of what was owed arrived (now {now}{more})")
}

/// `standingLine`: one line for an adoption's moves, or None when nothing moved. `mine`: the guilds the character
/// belongs to; those are named, the rest counted.
pub fn standing_line(mine: &[i64], changes: &[StandingMove]) -> Option<String> {
    let moved: Vec<&StandingMove> =
        changes.iter().filter(|c| c.delta.is_some_and(|d| d != 0) || c.paid.is_some_and(|p| p != 0)).collect();
    if moved.is_empty() {
        return None;
    }
    let named: Vec<String> = moved.iter().filter(|c| mine.contains(&c.f)).map(|c| standing_item(c)).collect();
    let others = moved.len() - named.len();
    let guilds = |n: usize| if n == 1 { "guild" } else { "guilds" };
    if named.is_empty() {
        return Some(format!("Standing moved with {others} {} you do not belong to.", guilds(others)));
    }
    let mut list = named;
    if others > 0 {
        list.push(format!("{others} other {}", guilds(others)));
    }
    Some(format!("Standing: {}", list_of(&list)))
}

/// `bookCappedLine` (src/net/npcChapterLaw.js): the book held at rank 7, or None when no guild is named.
pub fn book_capped_line(factions: &[i64]) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for f in factions {
        let Some((_, n)) = ROLL_NAMES.iter().find(|(id, _)| id == f) else { continue };
        let n = format!("the {n}");
        if !names.contains(&n) {
            names.push(n);
        }
    }
    if names.is_empty() {
        return None;
    }
    let one = names.len() == 1;
    // the npcChapterLaw list: commas and a final "and", no serial comma
    let said = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names[0].clone(),
    };
    let mut c = said.chars();
    let said = c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str());
    let (keep, its) = if one { ("keeps", "its") } else { ("keep", "their") };
    Some(format!(
        "{said} {keep} ranks 8 and 9 for {its} chapters' Masters and councils, won by Merit. Your rank there is 7."
    ))
}

/// What a tracker event makes the host do: chat lines, and whether the Chapters tutorial page shows (read once on
/// this device).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RollNotice {
    pub lines: Vec<String>,
    pub chapters_page: bool,
}

/// `onCapped`: the book held at 7, said once a hold, with the Chapters page.
pub fn on_capped(factions: &[i64]) -> RollNotice {
    RollNotice { lines: book_capped_line(factions).into_iter().collect(), chapters_page: true }
}

/// `onStanding`: the moves since the Roll's last word. `first`: the first word since coming online, which shows the
/// Chapters page to a member of any of the twenty-two.
pub fn on_standing(mine: &[i64], changes: &[StandingMove], first: bool) -> RollNotice {
    RollNotice { lines: standing_line(mine, changes).into_iter().collect(), chapters_page: first && !mine.is_empty() }
}

/// `onCeiling`: a gain the day's room cut; `owed_of(f)` what is now owed.
pub fn on_ceiling(factions: &[i64], owed_of: impl Fn(i64) -> i64) -> RollNotice {
    let lines = factions
        .iter()
        .map(|&f| {
            format!(
                "{}: quests cannot raise your standing any further today. {} more is owed and arrives over the coming days.",
                standing_name(f),
                owed_of(f)
            )
        })
        .collect();
    RollNotice { lines, chapters_page: false }
}

/// `onFull`: a gain the most a standing holds turned away, said lost.
pub fn on_full(factions: &[i64]) -> RollNotice {
    let lines = factions
        .iter()
        .map(|&f| {
            format!(
                "{}: your standing and what is owed already reach {MAX_REPUTATION}, so the rest of that reward is lost.",
                standing_name(f)
            )
        })
        .collect();
    RollNotice { lines, chapters_page: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(f: i64, delta: Option<i64>, paid: Option<i64>, now: i64, owed: i64) -> StandingMove {
        StandingMove { f, delta, paid, now, owed }
    }

    #[test]
    fn the_standing_line_names_mine_and_counts_the_rest() {
        let mages = mv(40, Some(25), None, 40, 10);
        assert_eq!(
            standing_line(&[40], &[mages]).as_deref(),
            Some("Standing: Mages Guild +25 (now 40, 10 more to come)")
        );
        let both = mv(26, Some(-2), Some(3), 12, 0);
        let other = mv(368, Some(1), None, 1, 0);
        assert_eq!(
            standing_line(&[40, 26], &[mages, both, other]).as_deref(),
            Some(
                "Standing: Mages Guild +25 (now 40, 10 more to come), Temple of Akatosh -2, and 3 of what was owed \
                 arrived (now 12), and 1 other guild"
            )
        );
        assert_eq!(
            standing_line(&[], &[other, mv(411, Some(1), None, 1, 0)]).as_deref(),
            Some("Standing moved with 2 guilds you do not belong to.")
        );
        assert_eq!(
            standing_line(&[42], &[mv(42, None, Some(5), 50, 0)]).as_deref(),
            Some("Standing: Thieves Guild: 5 of what was owed arrived (now 50)")
        );
        assert_eq!(standing_line(&[40], &[mv(40, Some(0), Some(0), 4, 0)]), None);
    }

    #[test]
    fn notices() {
        assert_eq!(
            book_capped_line(&[41, 41, 26]).as_deref(),
            Some(
                "The Fighters Guild and the Temple of Akatosh keep ranks 8 and 9 for their chapters' Masters and \
                 councils, won by Merit. Your rank there is 7."
            )
        );
        assert_eq!(book_capped_line(&[7]), None);
        let n = on_capped(&[7]);
        assert!(n.lines.is_empty() && n.chapters_page);
        assert!(on_standing(&[40], &[], true).chapters_page);
        assert!(!on_standing(&[], &[], true).chapters_page);
        assert_eq!(
            on_ceiling(&[40], |_| 15).lines[0].split(". ").nth(1),
            Some("15 more is owed and arrives over the coming days.")
        );
        assert!(on_full(&[999]).lines[0].starts_with("999: your standing"));
    }
}
