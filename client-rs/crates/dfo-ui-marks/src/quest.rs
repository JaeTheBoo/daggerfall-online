//! The quest faces' words and map marks: the journal rail's reading (`src/ui/quest/questRail.js`: the lines a
//! journal shows, an entry's opening sentence, a quest's title without its kind label, a finished quest's header,
//! the time left), the lens's place words (`src/ui/quest/questLens.js`: `targetWords`, `WHERE_TEXT`,
//! `currentObjective`) and the held map's quest marks (`src/ui/quest/questMarks.js`: one mark a pixel, its label
//! and its tip).
//!
//! The lens's reading of the quest engine (expanding a message quietly, which place it names, the diff into
//! started/updated/urgent/ended events) is the quest rules' (dfo-quest / dfo-scenerules): this takes its answers as
//! plain values. English only: the JS reads these through the text core's `t()`, whose defaults are kept here.

/// `JOURNAL_LINE_FORMATTINGS`: the token kinds a journal shows.
pub const JOURNAL_LINE_FORMATTINGS: [&str; 5] = ["text", "newline", "highlight", "question", "answer"];

/// A message token: its words and its formatting.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub text: String,
    pub formatting: String,
}

/// `journalLines`: the shown tokens' words.
pub fn journal_lines(tokens: &[Token]) -> Vec<String> {
    tokens
        .iter()
        .filter(|t| JOURNAL_LINE_FORMATTINGS.contains(&t.formatting.as_str()))
        .map(|t| t.text.clone())
        .collect()
}

pub const DAY_NAMES: [&str; 7] = ["Sundas", "Morndas", "Tirdas", "Middas", "Turdas", "Fredas", "Loredas"];
pub const MONTH_NAMES: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];

/// The date header an entry opens with (`dateFormatString` "{0} the {1}{2} of {3:00}"): "Sundas the 3rd of
/// Morning Star", an optional colon, spaces about it.
pub fn is_date_header(line: &str) -> bool {
    let s = line.trim();
    let s = s.strip_suffix(':').unwrap_or(s).trim_end();
    let Some(rest) = DAY_NAMES.iter().find_map(|d| s.strip_prefix(d)) else { return false };
    let Some(rest) = rest.strip_prefix(" the ") else { return false };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if !(1..=2).contains(&digits) {
        return false;
    }
    let rest = &rest[digits..];
    let Some(rest) = ["st", "nd", "rd", "th"].iter().find_map(|x| rest.strip_prefix(x)) else { return false };
    let Some(rest) = rest.strip_prefix(" of ") else { return false };
    MONTH_NAMES.contains(&rest)
}

const SMALL_WORDS: [&str; 22] = [
    "a", "an", "the", "of", "to", "in", "on", "at", "for", "and", "or", "but", "with", "by", "from", "as", "his",
    "her", "its", "their", "my", "your",
];
const ABBREVIATIONS: [&str; 14] =
    ["St", "Mr", "Mrs", "Ms", "Dr", "Mt", "Sr", "Jr", "Lt", "Sgt", "Capt", "Gen", "Col", "Prof"];
const CLOSERS: [char; 6] = ['"', '\'', '\u{201d}', '\u{2019}', ')', ']'];
const OPENERS: [char; 6] = ['"', '\'', '\u{201c}', '\u{2018}', '(', '['];

/// `OPENING_MAX`: the most an entry's opening keeps.
pub const OPENING_MAX: usize = 140;

/// The end of the first sentence in `c` (an index past its closers), or `None`: a run of `.!?` and closers that
/// the end or a space and a capital (after any openers) follows, and not an abbreviation's or an initial's dot.
fn first_sentence_end(c: &[char]) -> Option<usize> {
    let mut i = 0;
    while i < c.len() {
        if !matches!(c[i], '.' | '!' | '?') {
            i += 1;
            continue;
        }
        let start = i;
        let mut j = i;
        while j < c.len() && matches!(c[j], '.' | '!' | '?') {
            j += 1;
        }
        let punct_end = j;
        while j < c.len() && CLOSERS.contains(&c[j]) {
            j += 1;
        }
        let ends = j == c.len() || {
            let mut k = j;
            let mut ws = false;
            while k < c.len() && c[k].is_whitespace() {
                k += 1;
                ws = true;
            }
            while ws && k < c.len() && OPENERS.contains(&c[k]) {
                k += 1;
            }
            ws && k < c.len() && c[k].is_uppercase()
        };
        // the regex's lookahead is at the run's end after its greedy closers; a lone dot may be an abbreviation's
        if ends {
            let lone_dot = punct_end == start + 1 && c[start] == '.';
            if lone_dot {
                let before: String = c[..start].iter().collect();
                let word: String = before
                    .chars()
                    .rev()
                    .take_while(|ch| !ch.is_whitespace())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                let initial = word.chars().count() == 1 && word.chars().all(char::is_uppercase);
                if initial || ABBREVIATIONS.contains(&word.as_str()) {
                    i = j.max(start + 1);
                    continue;
                }
            }
            return Some(j);
        }
        i = punct_end;
    }
    None
}

fn trim_edge(s: &str) -> String {
    s.trim_end_matches(|ch: char| ch.is_whitespace() || matches!(ch, ',' | ';' | ':' | '-')).to_string()
}

/// `entryOpening`: an entry's first sentence (its date header dropped), cut at a word under `max` characters with
/// no small word left dangling, and an ellipsis.
pub fn entry_opening(lines: &[String], max: usize) -> String {
    let head = lines.iter().position(|l| !l.trim().is_empty());
    let body: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| !(Some(*i) == head && is_date_header(l)))
        .map(|(_, l)| l.as_str())
        .collect();
    let text = body.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return String::new();
    }
    let c: Vec<char> = text.chars().collect();
    let first: Vec<char> = match first_sentence_end(&c) {
        Some(e) => c[..e].to_vec(),
        None => c.clone(),
    };
    if first.len() <= max {
        return first.iter().collect();
    }
    let cut = first[..max - 1].iter().rposition(|&ch| ch == ' ');
    let take = match cut {
        Some(k) if k as f64 > max as f64 / 2.0 => k,
        _ => max - 1,
    };
    let mut kept = trim_edge(&first[..take].iter().collect::<String>());
    while let Some(sp) = kept.rfind(char::is_whitespace) {
        let last = &kept[sp..].trim_start();
        if SMALL_WORDS.iter().any(|w| w.eq_ignore_ascii_case(last)) {
            kept = trim_edge(&kept[..sp]);
        } else {
            break;
        }
    }
    format!("{kept}\u{2026}")
}

/// `questTitleOf`: a quest's name without a leading kind label ("Main Quest: ", "Guild quest - ").
pub fn quest_title_of(name: &str) -> String {
    let raw = name.trim();
    let lower = raw.to_lowercase();
    let mut i = 0;
    let b = lower.as_str();
    let skip_ws = |i: &mut usize| {
        while b[*i..].starts_with(char::is_whitespace) {
            *i += b[*i..].chars().next().map_or(1, char::len_utf8);
        }
    };
    skip_ws(&mut i);
    if b[i..].starts_with("the") && b[i + 3..].starts_with(char::is_whitespace) {
        i += 3;
        skip_ws(&mut i);
    }
    const KINDS: [&str; 10] =
        ["miscellaneous", "main", "side", "guild", "daedric", "faction", "misc", "holiday", "class", "racial"];
    const NOUNS: [&str; 5] = ["questline", "quests", "quest", "storyline", "story"];
    let Some(k) = KINDS.iter().find(|k| b[i..].starts_with(*k)) else { return raw.to_string() };
    i += k.len();
    while b[i..].starts_with(|ch: char| ch.is_whitespace() || ch == '-' || ch == '\u{2013}') {
        i += b[i..].chars().next().map_or(1, char::len_utf8);
    }
    let Some(n) = NOUNS.iter().find(|n| b[i..].starts_with(*n)) else { return raw.to_string() };
    i += n.len();
    skip_ws(&mut i);
    let Some(sep) =
        b[i..].chars().next().filter(|ch| matches!(ch, ':' | '\u{2013}' | '\u{2014}' | '|' | '-' | '\u{2022}'))
    else {
        return raw.to_string();
    };
    i += sep.len_utf8();
    skip_ws(&mut i);
    let cut = raw[i..].trim();
    if cut.is_empty() {
        raw.to_string()
    } else {
        cut.to_string()
    }
}

/// A finished quest's record (`parseFinished`).
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    pub key: String,
    pub name: String,
    pub success: Option<bool>,
    pub when: Option<String>,
    pub lines: Vec<String>,
}

/// `parseFinished`: "<name> completed at <when>:" (or "ended") read off the entry's highlight header.
pub fn parse_finished(entry: &[Token], index: usize) -> Finished {
    let header = entry.first().filter(|t| t.formatting == "highlight").map(|t| t.text.clone());
    let parsed = header.as_deref().and_then(|h| {
        for verb in ["completed", "ended"] {
            if let Some(p) = h.find(&format!(" {verb} at ")) {
                let name = &h[..p];
                let when = &h[p + verb.len() + 5..];
                return Some((
                    name.to_string(),
                    verb == "completed",
                    when.strip_suffix(':').unwrap_or(when).to_string(),
                ));
            }
        }
        None
    });
    let rest = if header.is_some() { &entry[1..] } else { entry };
    let all = journal_lines(rest);
    let lines = all
        .iter()
        .enumerate()
        .filter(|(i, l)| !l.is_empty() || *i == 0 || !all[i - 1].is_empty())
        .map(|(_, l)| l.clone())
        .collect();
    match parsed {
        Some((name, ok, when)) => {
            Finished { key: format!("f:{index}"), name, success: Some(ok), when: Some(when), lines }
        }
        None => Finished {
            key: format!("f:{index}"),
            name: header.unwrap_or_else(|| "Quest record".into()),
            success: None,
            when: None,
            lines,
        },
    }
}

/// `QUEST_URGENT_SECONDS`: a day.
pub const QUEST_URGENT_SECONDS: f64 = 86400.0;

fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `remainWords`: "2 days 3 hours", "4 hours 12 min", "1 min".
pub fn remain_words(s: f64) -> String {
    let d = (s / 86400.0).floor() as i64;
    let h = ((s % 86400.0) / 3600.0).floor() as i64;
    let m = ((s % 3600.0) / 60.0).floor() as i64;
    if d > 0 {
        return if h != 0 {
            format!("{} {}", plural(d, "day", "days"), plural(h, "hour", "hours"))
        } else {
            plural(d, "day", "days")
        };
    }
    if h > 0 {
        return if m != 0 { format!("{} {m} min", plural(h, "hour", "hours")) } else { plural(h, "hour", "hours") };
    }
    format!("{} min", m.max(1))
}

/// `timeLeftWords`.
pub fn time_left_words(s: f64) -> String {
    format!("{} left", remain_words(s))
}

/// Where the latest entry points (`entryTarget`'s answer, made by the quest rules).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Target {
    pub location_name: Option<String>,
    pub region_name: Option<String>,
    pub building_name: Option<String>,
    /// Whether the map holds the place (`None`: no map asked).
    pub on_map: Option<bool>,
    pub here: bool,
    pub past_bay: bool,
    /// What a map's Find takes (the place's region and name), when it can be shown.
    pub find: Option<Find>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Find {
    pub region_index: i64,
    pub region_name: String,
    pub location_name: String,
    /// The Find's own world pixel where the quest rules set one (a place past the Bay the maps' names cannot find).
    pub world_pixel: Option<(i64, i64)>,
}

/// `WHERE_TEXT`.
pub mod where_text {
    pub fn somewhere(region: &str) -> String {
        format!("Somewhere in {region} province")
    }
    pub const HERE: &str = "you are here";
    pub const OFF_MAP: &str = "Not on your map yet. Ask around for directions.";
    pub const OFF_MAP_PAST_BAY: &str = "Beyond the Iliac Bay, past the edge of your map.";
    pub const SHOW: &str = "Show on map";
    pub fn show_label(place: &str) -> String {
        format!("Show on map: {place}")
    }
}

/// `locationInRegionText`.
pub fn location_in_region_text(location: &str, region: &str) -> String {
    format!("{location} in {region} province")
}

/// `targetWords`' answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub where_: String,
    pub note: Option<&'static str>,
    pub find: Option<Find>,
    /// The place without its building.
    pub town: Option<String>,
}

/// `targetWords`: the place line ("The Lusty Wench, Daggerfall in Daggerfall province (you are here)") and its note.
pub fn target_words(t: &Target) -> Option<Words> {
    let place = match (&t.location_name, &t.region_name) {
        (Some(l), Some(r)) => Some(location_in_region_text(l, r)),
        (Some(l), None) => Some(l.clone()),
        (None, Some(r)) => Some(where_text::somewhere(r)),
        (None, None) => None,
    };
    if place.is_none() && t.building_name.is_none() {
        return None;
    }
    let where_ = [t.building_name.clone(), place.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
    let note = (t.location_name.is_some() && t.on_map == Some(false) && !t.here).then_some(if t.past_bay {
        where_text::OFF_MAP_PAST_BAY
    } else {
        where_text::OFF_MAP
    });
    Some(Words {
        where_: if t.here { format!("{where_} ({})", where_text::HERE) } else { where_ },
        note,
        find: t.find.clone(),
        town: place,
    })
}

/// A questline objective: its words, whether it is optional and its state.
#[derive(Debug, Clone, PartialEq)]
pub struct Objective {
    pub text: String,
    pub optional: bool,
    pub open: bool,
}

/// `currentObjective`: the first open objective that is not optional, else the first open one.
pub fn current_objective(objectives: &[Objective]) -> Option<&str> {
    let open: Vec<&Objective> = objectives.iter().filter(|o| o.open).collect();
    open.iter().find(|o| !o.optional).or(open.first()).map(|o| o.text.as_str())
}

/// src/ui/quest/questMarks.js constants.
pub const QUEST_MARK_CSS: &str = "#c9962c";
pub const QUEST_LEGEND_TEXT: &str = "Quest";
pub const QUEST_HIT_PX: f64 = 16.0;
pub const QUEST_MARK_LIFT: f64 = 17.0;
pub const QUEST_RAID_LIFT: f64 = 42.0;
pub const QUEST_FOLLOWED_TEXT: &str = "Followed quest";
pub const QUEST_TIP_LINES: usize = 5;
pub const QUEST_TIP_TEXT: usize = 80;
pub const QUEST_LABEL_MAX: usize = 120;

/// `fitHead`: `head` cut at a word (with an ellipsis) so that `head - tail` fits `max` characters.
pub fn fit_head(head: &str, tail: &str, max: usize) -> String {
    let sep = " - ";
    let tl = tail.chars().count();
    let room = max as i64 - if tl > 0 { (tl + sep.len()) as i64 } else { 0 };
    let mut h: Vec<char> = head.chars().collect();
    if h.len() as i64 > room {
        let lim = (room - 1).max(0) as usize;
        let cut = h[..lim.min(h.len())].iter().rposition(|&c| c == ' ');
        let take = match cut {
            Some(k) if k as f64 > room as f64 / 2.0 => k,
            _ => lim,
        };
        let s: String = h[..take.min(h.len())].iter().collect();
        let s = s.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '/' | '-'));
        h = format!("{s}\u{2026}").chars().collect();
    }
    let h: String = h.into_iter().collect();
    match (tl > 0, h.is_empty()) {
        (true, false) => format!("{h}{sep}{tail}"),
        (true, true) => tail.to_string(),
        _ => h,
    }
}

/// One quest's view as the marks read it (the lens's row).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuestView {
    pub id: Option<String>,
    pub title: String,
    pub clock_seconds: Option<f64>,
    pub target: Target,
    pub words: Option<Words>,
}

/// A quest mark's tip.
#[derive(Debug, Clone, PartialEq)]
pub struct Tip {
    pub title: String,
    pub lines: Vec<String>,
}

/// One mark: its world pixel, whether it holds the followed quest, its label and tip, its quests.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestMark {
    pub key: String,
    pub px: i64,
    pub py: i64,
    pub tracked: bool,
    pub place_name: String,
    pub label: String,
    pub tip: Tip,
    pub quests: Vec<(String, String)>,
}

/// `questMapMarks`: one mark a pixel for every quest whose place the map can show (`pixel_of` finds it), the
/// followed quest first in each.
pub fn quest_map_marks(
    views: &[QuestView],
    tracked_id: Option<&str>,
    pixel_of: &dyn Fn(&Find) -> Option<(i64, i64)>,
) -> Vec<QuestMark> {
    type Held = (String, Option<f64>, bool, Option<String>, String);
    struct At {
        px: i64,
        py: i64,
        town: String,
        place: String,
        quests: Vec<Held>,
        tracked: bool,
    }
    let mut by: Vec<At> = Vec::new();
    for v in views {
        let Some(find) = &v.target.find else { continue };
        let Some((px, py)) = pixel_of(find) else { continue };
        let tracked = v.id.is_some() && v.id.as_deref() == tracked_id;
        let i = match by.iter().position(|a| a.px == px && a.py == py) {
            Some(i) => i,
            None => {
                let town = v.words.as_ref().and_then(|w| w.town.clone()).filter(|t| !t.is_empty());
                by.push(At {
                    px,
                    py,
                    town: town.unwrap_or_else(|| find.location_name.clone()),
                    place: find.location_name.clone(),
                    quests: Vec::new(),
                    tracked: false,
                });
                by.len() - 1
            }
        };
        let where_ = v.words.as_ref().map(|w| w.where_.clone()).filter(|w| !w.is_empty());
        by[i].quests.push((
            v.title.clone(),
            v.clock_seconds,
            tracked,
            v.target.building_name.clone(),
            where_.unwrap_or_else(|| find.location_name.clone()),
        ));
        by[i].tracked |= tracked;
    }
    let left = |c: Option<f64>| c.filter(|s| s.is_finite()).map(time_left_words).unwrap_or_default();
    by.into_iter()
        .map(|m| {
            let mut quests = m.quests;
            quests.sort_by_key(|q| !q.2);
            let titles: Vec<&str> = quests.iter().map(|q| q.0.as_str()).filter(|t| !t.is_empty()).collect();
            let one = quests.len() == 1;
            let place = if one { quests[0].4.clone() } else { m.town.clone() };
            let room = QUEST_TIP_LINES - 1;
            let listed = if quests.len() <= room { quests.len() } else { room - 1 };
            let more = quests.len() - listed;
            let tip = if one {
                let first = if titles.is_empty() { QUEST_LEGEND_TEXT } else { titles[0] };
                let l = left(quests[0].1);
                Tip {
                    title: fit_head(first, "", QUEST_TIP_TEXT),
                    lines: [fit_head(&place, "", QUEST_TIP_TEXT), l].into_iter().filter(|s| !s.is_empty()).collect(),
                }
            } else {
                let mut lines = vec![fit_head(&place, "", QUEST_TIP_TEXT)];
                for q in &quests[..listed] {
                    let head = match &q.3 {
                        Some(b) => format!("{} ({b})", q.0),
                        None => q.0.clone(),
                    };
                    lines.push(fit_head(&head, &left(q.1), QUEST_TIP_TEXT));
                }
                if more > 0 {
                    lines.push(format!("+{more} more"));
                }
                Tip { title: format!("{} quests", quests.len()), lines }
            };
            QuestMark {
                key: format!("quest:{},{}", m.px, m.py),
                px: m.px,
                py: m.py,
                tracked: m.tracked,
                place_name: m.place.clone(),
                label: if titles.is_empty() {
                    place.clone()
                } else {
                    fit_head(&titles.join(" / "), &place, QUEST_LABEL_MAX)
                },
                tip,
                quests: quests.iter().map(|q| (q.0.clone(), left(q.1))).collect(),
            }
        })
        .collect()
}

/// `readQuestMarks`' frame test: the marks whose pixel lies in `[x0, y0, w, h]`.
pub fn marks_in_frame(marks: &[QuestMark], frame: [i64; 4]) -> Vec<&QuestMark> {
    let [x0, y0, w, h] = frame;
    marks.iter().filter(|m| m.px >= x0 && m.py >= y0 && m.px < x0 + w && m.py < y0 + h).collect()
}

/// `questMarksKey`: what changes a drawn mark.
pub fn quest_marks_key(marks: &[QuestMark]) -> String {
    marks
        .iter()
        .map(|m| format!("{}@{},{}|{}|{}", m.key, m.px, m.py, u8::from(m.tracked), m.label))
        .collect::<Vec<_>>()
        .join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn openings_drop_the_date_and_stop_at_the_sentence() {
        assert!(is_date_header("Sundas the 3rd of Morning Star:"));
        assert!(!is_date_header("Sundas the third of Morning Star"));
        let lines = s(&["Sundas the 3rd of Morning Star", "I met St. Alessia's priest. He asked me", "to wait."]);
        assert_eq!(entry_opening(&lines, OPENING_MAX), "I met St. Alessia's priest.");
        assert_eq!(entry_opening(&s(&["Ask J. Smith about it"]), OPENING_MAX), "Ask J. Smith about it");
        let long = "word ".repeat(40) + "the end";
        let o = entry_opening(&s(&[&long]), 30);
        assert!(o.ends_with('\u{2026}') && o.chars().count() <= 30, "{o}");
        assert_eq!(entry_opening(&s(&["I go to the castle of the"]), 20), "I go to the castle\u{2026}");
    }

    #[test]
    fn titles_lose_their_kind_label() {
        assert_eq!(quest_title_of("Main Quest: The Wayrest Prison"), "The Wayrest Prison");
        assert_eq!(quest_title_of("guild quest - Fetch"), "Fetch");
        assert_eq!(quest_title_of("The Main Quest"), "The Main Quest");
        assert_eq!(quest_title_of("Main Quest:"), "Main Quest:");
    }

    #[test]
    fn finished_headers_and_time_left() {
        let tok = |t: &str, f: &str| Token { text: t.into(), formatting: f.into() };
        let f = parse_finished(
            &[tok("Rats completed at noon:", "highlight"), tok("a", "text"), tok("", "text"), tok("", "text")],
            2,
        );
        assert_eq!(
            (f.name.as_str(), f.success, f.when.as_deref(), f.lines.len()),
            ("Rats", Some(true), Some("noon"), 2)
        );
        assert_eq!(remain_words(2.0 * 86400.0 + 3600.0), "2 days 1 hour");
        assert_eq!(remain_words(3.0 * 3600.0 + 120.0), "3 hours 2 min");
        assert_eq!(time_left_words(5.0), "1 min left");
    }

    #[test]
    fn target_words_say_where() {
        let t = Target {
            location_name: Some("Daggerfall".into()),
            region_name: Some("Daggerfall".into()),
            building_name: Some("The Lusty Wench".into()),
            on_map: Some(true),
            here: true,
            ..Default::default()
        };
        let w = target_words(&t).unwrap();
        assert_eq!(w.where_, "The Lusty Wench, Daggerfall in Daggerfall province (you are here)");
        let far = Target { location_name: Some("X".into()), on_map: Some(false), past_bay: true, ..Default::default() };
        assert_eq!(target_words(&far).unwrap().note, Some(where_text::OFF_MAP_PAST_BAY));
        assert_eq!(target_words(&Target::default()), None);
        let o = |t: &str, optional, open| Objective { text: t.into(), optional, open };
        assert_eq!(current_objective(&[o("a", true, true), o("b", false, true)]), Some("b"));
    }

    #[test]
    fn marks_gather_by_pixel_and_put_the_followed_first() {
        let find = Find { region_index: 0, region_name: "R".into(), location_name: "Town".into(), world_pixel: None };
        let view = |id: &str, title: &str| QuestView {
            id: Some(id.into()),
            title: title.into(),
            clock_seconds: Some(7200.0),
            target: Target { find: Some(find.clone()), ..Default::default() },
            words: None,
        };
        let marks = quest_map_marks(&[view("1", "A"), view("2", "B")], Some("2"), &|_| Some((5, 6)));
        assert_eq!(marks.len(), 1);
        let m = &marks[0];
        assert!(m.tracked);
        assert_eq!(m.label, "B / A - Town");
        assert_eq!(m.tip.title, "2 quests");
        assert_eq!(m.tip.lines, ["Town", "B - 2 hours left", "A - 2 hours left"]);
        assert_eq!(quest_marks_key(&marks), "quest:5,6@5,6|1|B / A - Town");
        assert_eq!(marks_in_frame(&marks, [0, 0, 5, 10]).len(), 0);
        assert_eq!(fit_head("a long long title here", "", 10), "a long\u{2026}");
    }
}
