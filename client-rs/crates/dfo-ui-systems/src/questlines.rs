//! The Quests tab's questline parts (`src/ui/questlines/qlJournal.js`): a stamped quest's objectives, choices, ending
//! and reward line; a reward waiting with its three pieces and their Take (armed twice); a questline's page with its
//! steps as a path; a guild's ladder by rank. [`QlJournal`] lays them on the page kit with one rail row an entry.
//!
//! What a piece is (`pieceStatWords`: its damage, armour, hands and weight) and its magic (`affixLine`) are the item
//! rules': the caller hands them as words in [`Piece`]. The reward pick itself is the questline layer's. The marks
//! (◆ ✕ ◇ ◈) are not in the classic fonts: rows draw `*`, `x`, `o` and `>` in their place, and say the state in words.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;

/// The text width of a page row: beside the rail, and on a page with no rail.
pub const TEXT_W_RAIL: f64 = 228.0;
pub const TEXT_W_FULL: f64 = 300.0;

/// The JS's typography the classic fonts lack, in letters they have: the middle dot, curly quotes, the ellipsis.
pub fn fold(s: &str) -> String {
    s.replace('\u{b7}', "-")
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
        .replace('\u{2026}', "...")
}

/// [`fold`] over every word a page draws.
pub fn fold_view(mut v: PageView) -> PageView {
    v.title = fold(&v.title);
    v.foot = fold(&v.foot);
    v.tabs = v.tabs.iter().map(|t| fold(t)).collect();
    for r in &mut v.rows {
        r.label = fold(&r.label);
        for c in &mut r.cells {
            match c {
                Cell::Text(t) | Cell::Step(t) | Cell::Button { label: t, .. } => *t = fold(t),
                Cell::Toggle(_) => {}
            }
        }
    }
    v
}

/// A paragraph as page rows, wrapped to `width` (folded first, so the widths are the drawn ones).
pub fn para(font: &Font, text: &str, tone: Tone, width: f64) -> Vec<Row> {
    wrap_text(&font.fnt, &fold(text), width).into_iter().map(|l| Row { label: l, tone, ..Row::default() }).collect()
}

/// A press too long for a page cell: the whole row lit, its words the label (a press of the row is the press).
pub fn act_row(label: impl Into<String>, enabled: bool) -> Row {
    Row { label: label.into(), tone: if enabled { Tone::Title } else { Tone::Dim }, cells: vec![], selected: enabled }
}

/// `REWARD_CHOICES` (`src/systems/questlines/qlRewards.js`).
pub const REWARD_CHOICES: u32 = 3;

/// `floorWords`: the tier's floor (`TIER_FLOORS`: tiers 1-2 Magic, 3-4 Rare).
pub fn floor_words(tier: i32) -> &'static str {
    if tier.clamp(1, 4) >= 3 {
        "Rare or better"
    } else {
        "Magic or better"
    }
}

/// `rewardWords`.
pub fn reward_words(tier: i32) -> String {
    format!(
        "Finish it to choose one of {REWARD_CHOICES} pieces of gear fitted to you ({}), beside its own reward.",
        floor_words(tier)
    )
}

/// `offerWaitingWords`: the HUD's line for a reward waiting, and the way to it on the skin worn.
pub fn offer_waiting_words(title: &str, enhanced: bool) -> String {
    if enhanced {
        format!("A reward waits for {title}: choose it under Quests in the pause menu.")
    } else {
        format!(
            "A reward waits for {title}: in the pause menu, press Controls, then Escape, and choose it under Quests."
        )
    }
}

/// `offerRowWords`.
pub fn offer_row_words(title: &str) -> String {
    format!("Reward: {title}")
}

/// `lineStateWords`.
pub fn line_state_words(state: &str) -> String {
    match state {
        "running" => "Under way",
        "waiting" => "Waiting for its next step",
        "retry" => "Its last step failed: it will be offered again",
        "shelved" => "Its step is set aside in your journal",
        "done" => "Finished",
        "offered" => "On offer: nothing comes until you take it up",
        other => return other.to_string(),
    }
    .into()
}

/// `linePostWords`.
pub fn line_post_words(post: &str) -> Option<&'static str> {
    Some(match post {
        "board" => "You can also take it from the notice board in any town.",
        "magery" => "A Mages Guild questor in any guild hall offers it too.",
        "temple" => "A questor in any temple offers it too.",
        "tavern" => "Someone with work in a tavern offers it too.",
        _ => return None,
    })
}

/// A piece's tier and kind in words.
pub fn tier_word(tier: &str) -> String {
    match tier {
        "magic" => "Magic".into(),
        "rare" => "Rare".into(),
        "legendary" => "Legendary".into(),
        t => t.into(),
    }
}
pub fn kind_word(kind: &str) -> String {
    match kind {
        "weapon" => "Weapon".into(),
        "armor" => "Armor".into(),
        "jewel" => "Jewelry".into(),
        k => k.into(),
    }
}

/// The objective's mark, as the classic fonts draw it.
fn mark(state: &str) -> &'static str {
    match state {
        "done" => "*",
        "failed" => "x",
        "current" => ">",
        _ => "o",
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Objective {
    pub text: String,
    /// "done", "failed", "open" or "hidden".
    pub state: String,
    pub optional: bool,
    /// Alternatives share an `any` and are joined by "or".
    pub any: Option<String>,
}

/// The questLog row's `ql`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QlQuest {
    pub objectives: Vec<Objective>,
    /// Each branch taken: the question and the answer.
    pub choices: Vec<(String, String)>,
    /// How it ended, and whether that was a failure.
    pub outcome: Option<(String, bool)>,
    pub gear: bool,
    pub tier: i32,
}

/// `qlObjectivesBlock`: the rows under a quest's name, or none for a quest with nothing to say.
pub fn objectives_rows(font: &Font, ql: &QlQuest, width: f64) -> Vec<Row> {
    let objectives: Vec<&Objective> = ql.objectives.iter().filter(|o| o.state != "hidden").collect();
    let mut rows = Vec::new();
    if objectives.is_empty() && ql.choices.is_empty() && ql.outcome.is_none() {
        return rows;
    }
    if !objectives.is_empty() {
        rows.push(Row::title("What to do"));
        let mut last_any: Option<&String> = None;
        for o in objectives {
            if o.any.is_some() && o.any.as_ref() == last_any {
                rows.push(Row::note("or"));
            }
            last_any = o.any.as_ref();
            let mut cells = Vec::new();
            match o.state.as_str() {
                "done" => cells.push(Cell::Text("done".into())),
                "failed" => cells.push(Cell::Text("failed".into())),
                _ => {}
            }
            if o.optional {
                cells.push(Cell::Text("optional".into()));
            }
            let tone = match o.state.as_str() {
                "done" => Tone::Dim,
                "failed" => Tone::Bad,
                _ => Tone::Plain,
            };
            rows.push(Row { label: format!("{} {}", mark(&o.state), o.text), tone, cells, selected: false });
        }
    }
    if !ql.choices.is_empty() {
        rows.push(Row::title("Your choices"));
        for (q, a) in &ql.choices {
            rows.extend(para(font, q, Tone::Note, width));
            rows.extend(para(font, a, Tone::Plain, width));
        }
    }
    if let Some((text, failure)) = &ql.outcome {
        rows.push(Row::title("How it ended"));
        rows.extend(para(font, text, if *failure { Tone::Bad } else { Tone::Plain }, width));
    } else if ql.gear && ql.tier != 0 {
        rows.extend(para(font, &reward_words(ql.tier), Tone::Good, width));
    }
    rows
}

/// One piece of a reward waiting: its name, tier and kind, `pieceStatWords`' line and its affix lines.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Piece {
    pub name: String,
    pub named: bool,
    pub tier: String,
    pub kind: String,
    pub stat: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offer {
    pub id: String,
    pub title: String,
    pub pieces: Vec<Piece>,
}

/// `qlOfferDetail`: the lead and each piece's card, its Take on the piece's name row. Answers the rows and, for each
/// piece, the row its Take stands on.
pub fn offer_rows(font: &Font, offer: &Offer, armed: Option<usize>, width: f64) -> (Vec<Row>, Vec<usize>) {
    let mut rows = para(font, "Choose one piece. The others are gone once you take it.", Tone::Good, width);
    let mut takes = Vec::new();
    for (i, p) in offer.pieces.iter().enumerate() {
        takes.push(rows.len());
        let label = if armed == Some(i) { "Click again to take" } else { "Take this" };
        let name = if p.name.is_empty() { "?" } else { &p.name };
        rows.push(Row {
            label: name.into(),
            tone: Tone::Title,
            cells: vec![Cell::Button { label: label.into(), enabled: true }],
            selected: armed == Some(i),
        });
        if p.named {
            rows.push(Row::note("This quest\u{2019}s own"));
        }
        rows.push(Row::note(format!("{} \u{b7} {}", tier_word(&p.tier), kind_word(&p.kind))));
        if !p.stat.is_empty() {
            rows.extend(para(font, &p.stat, Tone::Plain, width));
        }
        for l in &p.lines {
            rows.extend(para(font, l, Tone::Good, width));
        }
    }
    (rows, takes)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Step {
    pub title: String,
    /// "done", "current" or "next".
    pub state: String,
    pub witnessed: bool,
    pub seen: bool,
    pub unseen: bool,
    pub outcome: Option<String>,
    /// A refused claim, in the account service's words (`accountRefusalText`).
    pub refused: Option<String>,
}

/// A row of the questLog's `lines` (`src/systems/questlines/qlLineRunner.js rows`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QlLine {
    pub lead: String,
    pub giver: String,
    pub state: String,
    pub opens: Option<String>,
    pub post: Option<String>,
    pub steps: Vec<Step>,
    pub outcome: Option<String>,
    /// The title the line pays, in words (`TITLE_TEXT`).
    pub honour: Option<String>,
}

pub const LINE_WHAT: &str =
    "A questline is a story told in several quests, one after another. Each step is given when the last one ends.";
pub const WITNESSED_WHY: &str = "A witnessed step is done in a Dagon\u{2019}s Breach, an Elite Breach\u{2019}s Redoubts, the Abyss Dungeon\u{2019}s Shattered Hour, against the Sea Serpent or at a fallen star. The account service checks it against that place\u{2019}s own record before it pays.";
pub const UNSEEN_WHY: &str = "Not yet seen: the account service has no record of that deed since this questline began. Do it again and it will count.";

/// `qlLineDetail`.
pub fn line_rows(font: &Font, line: &QlLine, width: f64) -> Vec<Row> {
    let mut rows = para(font, LINE_WHAT, Tone::Note, width);
    rows.extend(para(font, &line.lead, Tone::Plain, width));
    rows.push(Row { label: format!("Given by {}", line.giver), tone: Tone::Note, ..Row::default() });
    let state_tone = if line.state == "done" { Tone::Good } else { Tone::Plain };
    rows.extend(para(font, &line_state_words(&line.state), state_tone, width));
    if let Some(o) = &line.opens {
        rows.extend(para(font, o, Tone::Good, width));
    }
    if line.state == "offered" {
        if let Some(p) = line.post.as_deref().and_then(line_post_words) {
            rows.extend(para(font, p, Tone::Good, width));
        }
    }
    rows.push(Row::title("The steps"));
    for (k, s) in line.steps.iter().enumerate() {
        let mut cells = Vec::new();
        match s.state.as_str() {
            "done" => cells.push(Cell::Text("done".into())),
            "current" => cells.push(Cell::Text("now".into())),
            _ => {}
        }
        if s.witnessed {
            cells.push(Cell::Text(
                if s.state != "done" {
                    "needs a witness"
                } else if s.seen {
                    "witnessed"
                } else {
                    "not yet seen"
                }
                .into(),
            ));
        }
        let tone = match s.state.as_str() {
            "done" => Tone::Dim,
            "current" => Tone::Plain,
            _ => Tone::Note,
        };
        rows.push(Row { label: format!("{} {}", mark(&s.state), s.title), tone, cells, selected: false });
        let last = k + 1 == line.steps.len();
        if let (true, Some(o)) = (s.state == "done", &s.outcome) {
            if !(last && line.outcome.is_some()) {
                rows.extend(para(font, o, Tone::Note, width));
            }
        }
        if let Some(r) = &s.refused {
            rows.extend(para(font, r, Tone::Bad, width));
        }
    }
    if line.steps.iter().any(|s| s.witnessed) {
        rows.extend(para(font, WITNESSED_WHY, Tone::Note, width));
    }
    let unseen = line.steps.iter().any(|s| s.unseen);
    if unseen {
        rows.extend(para(font, UNSEEN_WHY, Tone::Good, width));
    }
    if let Some(o) = &line.outcome {
        rows.push(Row::title("How it ended"));
        rows.extend(para(font, o, Tone::Plain, width));
    }
    if let Some(title) = &line.honour {
        let words = if line.state != "done" {
            format!("Finish it to earn the title {title}, held by your account.")
        } else if unseen {
            format!("The title {title} waits until the account service has seen every deed this questline asks.")
        } else {
            format!("This questline earns the title {title}, held by your account.")
        };
        rows.extend(para(font, &words, Tone::Good, width));
    }
    rows
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LadderQuest {
    pub title: String,
    pub done: bool,
    pub flagship: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rung {
    pub title: String,
    pub reached: bool,
    pub quests: Vec<LadderQuest>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ladder {
    pub rank_title: String,
    pub rungs: Vec<Rung>,
}

/// `qlLadderDetail`.
pub fn ladder_rows(font: &Font, ladder: &Ladder, width: f64) -> Vec<Row> {
    let mut rows = para(
        font,
        "A guild\u{2019}s own quests, by the rank that opens them. Each rank is a promotion.",
        Tone::Note,
        width,
    );
    rows.push(Row { label: format!("Your rank: {}", ladder.rank_title), ..Row::default() });
    for rung in &ladder.rungs {
        rows.push(Row::title(if rung.reached { rung.title.clone() } else { format!("{} (not yet)", rung.title) }));
        for q in &rung.quests {
            let mut cells = Vec::new();
            if q.done {
                cells.push(Cell::Text("done".into()));
            }
            if q.flagship {
                cells.push(Cell::Text("a choice".into()));
            }
            let tone = if q.done {
                Tone::Dim
            } else if rung.reached {
                Tone::Plain
            } else {
                Tone::Note
            };
            rows.push(Row {
                label: format!("{} {}", if q.done { "*" } else { "o" }, q.title),
                tone,
                cells,
                selected: false,
            });
        }
    }
    if ladder.rungs.iter().any(|r| r.quests.iter().any(|q| q.flagship)) {
        let why = "A quest marked \u{201c}a choice\u{201d} asks you to choose, and ends differently for each choice.";
        rows.extend(para(font, why, Tone::Note, width));
    }
    rows
}

/// One rail row of the journal.
#[derive(Debug, Clone, PartialEq)]
pub enum QlEntry {
    Quest { title: String, ql: QlQuest },
    Offer(Offer),
    Line { title: String, line: QlLine },
    Ladder { title: String, ladder: Ladder },
}

impl QlEntry {
    fn rail(&self) -> String {
        match self {
            QlEntry::Quest { title, .. } | QlEntry::Line { title, .. } | QlEntry::Ladder { title, .. } => title.clone(),
            QlEntry::Offer(o) => offer_row_words(&o.title),
        }
    }
}

/// The journal's entries, from the quest bridge's questLog.
pub trait QlJournalState {
    fn entries(&self) -> Vec<QlEntry>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QlRequest {
    None,
    Select(usize),
    /// The second press of a piece's Take: the layer's `take(offer, index)`.
    Take {
        offer: String,
        index: usize,
    },
    Close,
}

/// The questline journal page: the entries listed first (the picked one lit), the picked one's block under them.
#[derive(Debug, Default)]
pub struct QlJournal {
    pub picked: usize,
    armed: Option<(String, usize)>,
    page: Page,
}

impl QlJournal {
    fn view(&self, s: &dyn QlJournalState, font: &Font) -> (PageView, usize, Vec<usize>) {
        let entries = s.entries();
        let w = TEXT_W_FULL;
        let mut rows: Vec<Row> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| Row { label: e.rail(), selected: i == self.picked, ..Row::default() })
            .collect();
        let n = rows.len();
        let (block, takes) = match entries.get(self.picked) {
            Some(QlEntry::Quest { ql, .. }) => (objectives_rows(font, ql, w), vec![]),
            Some(QlEntry::Offer(o)) => {
                let armed = self.armed.as_ref().filter(|(id, _)| *id == o.id).map(|(_, i)| *i);
                offer_rows(font, o, armed, w)
            }
            Some(QlEntry::Line { line, .. }) => (line_rows(font, line, w), vec![]),
            Some(QlEntry::Ladder { ladder, .. }) => (ladder_rows(font, ladder, w), vec![]),
            None => (vec![], vec![]),
        };
        if let Some(e) = entries.get(self.picked) {
            rows.push(Row::title(e.rail()));
        }
        let at = rows.len();
        rows.extend(block);
        (
            PageView { title: "Quests".into(), rows, ..PageView::default() },
            n,
            takes.into_iter().map(|r| r + at).collect(),
        )
    }

    fn select(&mut self, i: usize) -> QlRequest {
        self.picked = i;
        self.armed = None;
        QlRequest::Select(i)
    }

    pub fn click(&mut self, s: &dyn QlJournalState, font: &Font, vx: f64, vy: f64) -> QlRequest {
        let (v, n, takes) = self.view(s, font);
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) => QlRequest::Close,
            Some(PageHit::Row(r)) if r < n => self.select(r),
            Some(PageHit::Cell { row, .. }) => {
                match (takes.iter().position(|r| *r == row), s.entries().get(self.picked)) {
                    (Some(i), Some(QlEntry::Offer(o))) => {
                        if self.armed.as_ref() == Some(&(o.id.clone(), i)) {
                            self.armed = None;
                            QlRequest::Take { offer: o.id.clone(), index: i }
                        } else {
                            self.armed = Some((o.id.clone(), i));
                            QlRequest::None
                        }
                    }
                    _ => QlRequest::None,
                }
            }
            _ => QlRequest::None,
        }
    }

    /// Up and Down walk the entries; Escape closes; the page keys scroll.
    pub fn key_down(&mut self, s: &dyn QlJournalState, font: &Font, code: &str) -> QlRequest {
        let n = s.entries().len().max(1);
        match code {
            "ArrowUp" => self.select((self.picked + n - 1) % n),
            "ArrowDown" => self.select((self.picked + 1) % n),
            "Escape" => QlRequest::Close,
            _ => {
                let (v, _, _) = self.view(s, font);
                self.page.key(&v, code);
                QlRequest::None
            }
        }
    }

    pub fn wheel(&mut self, s: &dyn QlJournalState, font: &Font, dir: i32) {
        let (v, _, _) = self.view(s, font);
        self.page.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn QlJournalState, width: f64, height: f64, font: &Font) {
        let (v, _, _) = self.view(s, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(floor_words(0), "Magic or better");
        assert_eq!(floor_words(3), "Rare or better");
        assert!(reward_words(4).contains("one of 3 pieces"));
        assert_eq!(line_state_words("offered"), "On offer: nothing comes until you take it up");
        assert_eq!(line_post_words("x"), None);
    }
}
