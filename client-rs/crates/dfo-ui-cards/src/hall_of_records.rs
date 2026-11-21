//! A seat's Hall of Records (src/ui/hallOfRecords.js): the Chronicle of the Seats as one book page for dfo-ui's book reader.
//! The chapters, the chronicle lines and each guild's arms in words are the seat rules' (dfo-seats
//! `hall_of_records_chapters`, `chronicle_line`, `guild_words`, the heraldry text); this lays them out as the book's
//! rows.

pub const HALL_OF_RECORDS_AUTHOR: &str = "the Chronicle of the Seats";
pub const HALL_OF_RECORDS_ROLL: &str = "The Roll of Arms";
/// The title's font (FONT0005 in the book's faces).
pub const TITLE_FONT: u8 = 5;

/// One row of the page: centred or left, in the title's font or the body's. An empty row is the blank between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookRow {
    pub text: String,
    pub centre: bool,
    pub title: bool,
}

fn row(text: &str, centre: bool) -> BookRow {
    BookRow { text: text.into(), centre, title: false }
}

fn upper(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// `hallOfRecordsChaptersTitle`.
pub fn chapters_title(region_name: Option<&str>) -> String {
    format!("The Chapters of {}", region_name.unwrap_or("the Region"))
}

/// A guild a chronicle line names, as the roll reads it: its words now and then, and its arms in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollGuild {
    /// `guildWords(g)` as the line names it.
    pub words: String,
    /// The tag it goes by now (its rename), and its words now.
    pub tag: String,
    pub now_words: Option<String>,
    /// `heraldryText(arms)`; none for a guild with no arms.
    pub arms: Option<String>,
}

/// `hallOfRecordsRoll`: each guild once (by its tag now), in the order the lines name them, with its arms.
pub fn hall_of_records_roll(lines: &[Vec<RollGuild>]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for named in lines {
        for g in named {
            if !seen.insert(g.tag.clone()) {
                continue;
            }
            let Some(arms) = &g.arms else { continue };
            let now = g.now_words.as_ref().map(|n| format!(" (now {n})")).unwrap_or_default();
            out.push(format!("{}{now}: {arms}.", upper(&g.words)));
        }
    }
    out
}

/// `hallOfRecordsTokens`: the title, each chapter (heading centred, lines left, a blank after each), the Roll of Arms
/// and the region's chapters; or the empty line.
pub fn hall_of_records_rows(
    title: &str,
    empty: &str,
    chapters: &[(Option<String>, Vec<String>)],
    roll: &[String],
    region_title: &str,
    said: &[String],
) -> Vec<BookRow> {
    let blank = || row("", true);
    let mut out = vec![BookRow { text: title.into(), centre: true, title: true }, blank()];
    if chapters.is_empty() && said.is_empty() {
        out.push(row(empty, true));
        return out;
    }
    if chapters.is_empty() {
        out.extend([row(empty, true), blank()]);
    }
    let mut block = |head: Option<&str>, lines: &[String]| {
        if let Some(h) = head {
            out.extend([row(&upper(h), true), blank()]);
        }
        for l in lines {
            out.extend([row(l, false), blank()]);
        }
    };
    for (h, lines) in chapters {
        block(h.as_deref(), lines);
    }
    if !roll.is_empty() {
        block(Some(HALL_OF_RECORDS_ROLL), roll);
    }
    if !said.is_empty() {
        block(Some(region_title), said);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roll_and_rows() {
        let g = |w: &str, t: &str, arms: Option<&str>| RollGuild {
            words: w.into(),
            tag: t.into(),
            now_words: None,
            arms: arms.map(String::from),
        };
        let roll = hall_of_records_roll(&[
            vec![g("the Wolves [WLF]", "WLF", Some("Azure, a wolf Or"))],
            vec![g("the Wolves [WLF]", "WLF", Some("x")), g("the Crows [CRW]", "CRW", None)],
        ]);
        assert_eq!(roll, ["The Wolves [WLF]: Azure, a wolf Or."]);
        let rows = hall_of_records_rows("T", "Nothing yet.", &[], &[], "R", &[]);
        assert_eq!(rows.len(), 3);
        let rows = hall_of_records_rows("T", "E", &[(Some("in the year".into()), vec!["a".into()])], &roll, "R", &[]);
        assert_eq!(rows[2].text, "In the year");
        assert!(!rows[4].centre);
    }
}
