//! The Seat tab of the Notice Board (`src/ui/seatTab.js`): the Charter and who holds it; What this is and the reader's
//! next step (with its Pledge); How the seat war works and Words on this board, folded; This week (the phase strip,
//! the Season, the Tide, the clock); This week's battle; the Standings with each guild's share of what it needs and the
//! claim line; Your guild with its pledge and Tribute levers; the holder's orders with Give up the Charter (armed by
//! a first press); and the Chronicle with Read the Hall of Records. Drawn with the classic [`page`](dfo_ui::page) kit.
//!
//! The standings and the law's lines come through [`SeatState`]; a press answers a [`SeatIntent`]. Ported here: the
//! tab's own words (`seatAbout`, `seatNextStep`, `seatMayPledgeHere`, `seatGuideOpen`, the pledge lever's choice and
//! the panels' names). The guide's steps and the glossary carry the law's numbers, so they are the state's.
//! Departures: the banners, the heraldry swatches and the bars are not drawn (a standing's share is a percent cell);
//! the Tithe, Edict, siege window, politics, battle rosters, the Works and the gifts are the state's order lines,
//! each with its one press ([`SeatIntent::Order`]).

use crate::market::{grouped, Lines};
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// `SEAT_PLEDGE_REGIONS_MAX` (src/net/townSeatLaw.js).
pub const SEAT_PLEDGE_REGIONS_MAX: usize = 5;
/// `SEAT_MEMBER_WAIT_S`.
pub const SEAT_MEMBER_WAIT_S: f64 = 7.0 * 86_400.0;
/// `TRIBUTE_MARKS_PER_INFLUENCE`.
pub const TRIBUTE_MARKS_PER_INFLUENCE: i64 = 10;
/// `SEAT_RELINQUISH_ARM_MS`.
pub const SEAT_RELINQUISH_ARM_MS: f64 = 4000.0;

/// `SEAT_TAB_WORDS`.
pub const READING: &str = "Reading the week's standings...";
pub const SLOW: &str = "The standings did not load.";
pub const SHUT: &str = "The seats are not open to you yet.";

/// `SEAT_PANELS`.
pub mod panels {
    pub const ABOUT: &str = "What this is";
    pub const GUIDE: &str = "How the seat war works";
    pub const WORDS: &str = "Words on this board";
    pub const WEEK: &str = "This week";
    pub const BATTLE: &str = "This week's battle";
    pub const STANDINGS: &str = "Standings";
    pub const MINE: &str = "Your guild";
    pub const HOLDING: &str = "The holder's orders";
    pub const CHRONICLE: &str = "The Chronicle";
}

/// `SEAT_PHASES`.
pub const SEAT_PHASES: [(&str, &str); 3] = [("muster", "Muster"), ("reckoning", "Reckoning"), ("turning", "Turning")];

/// `SEAT_PLEDGE_WORDS`.
pub fn pledge_word(seat: &str) -> String {
    format!("Pledge to {seat}")
}
pub fn move_word(seat: &str) -> String {
    format!("Move the pledge to {seat}")
}
pub const DROP_WORD: &str = "Take the pledge down";
pub fn full_word() -> String {
    format!("Your guild has pledged in {SEAT_PLEDGE_REGIONS_MAX} regions this week.")
}
/// `SEAT_RELINQUISH_WORDS`.
pub const RELINQUISH_ARM: &str = "Give up the Charter";
pub const RELINQUISH_SURE: &str = "Press again to give up the Charter";

/// The seat the board stands at.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Seat {
    pub key: i64,
    pub name: String,
    pub region: i64,
}

/// One of the guild's pledges this week.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pledge {
    pub region: i64,
    pub key: i64,
    /// The guild holds that seat's Charter.
    pub held: bool,
}

/// The reader's guild at the seat (`data.mine`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeatMine {
    /// `seatMay(rank, 'pledge')` and `seatMay(rank, 'tribute')`.
    pub may_pledge: bool,
    pub may_tribute: bool,
    pub pledges: Vec<Pledge>,
    /// In the guild long enough to count.
    pub seasoned: bool,
    /// The account fights for another guild this week.
    pub bound_elsewhere: bool,
    /// Tribute's room this week, silver.
    pub tribute_room: i64,
}

/// The standings' answer, as far as the tab's own words read it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeatData {
    /// `muster`, `reckoning` or `turning`.
    pub phase: String,
    pub reckoning_at: Option<f64>,
    pub turning_at: Option<f64>,
    pub mine: Option<SeatMine>,
}

/// `seatSpanWords` (src/net/townSeatLaw.js): "2d 3h", "4h 10m", "12m".
pub fn seat_span_words(s: f64) -> String {
    let t = s.floor().max(0.0) as i64;
    let (d, h, m) = (t / 86_400, (t % 86_400) / 3600, (t % 3600) / 60);
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

/// `seatAbout`.
pub fn seat_about(seat: &Seat) -> String {
    format!(
        "{} is a seat: one player guild at a time holds its Charter and rules the town. Each week the guilds \
         pledged here earn influence; at the week's end the strongest takes an unheld Charter, or wins the right to \
         fight its holder for it.",
        seat.name
    )
}

/// `seatMayPledgeHere`.
pub fn seat_may_pledge_here(seat: &Seat, data: &SeatData) -> bool {
    data.mine.as_ref().is_some_and(|m| {
        data.phase == "muster"
            && m.may_pledge
            && !m.pledges.iter().any(|p| p.region == seat.region)
            && m.pledges.len() < SEAT_PLEDGE_REGIONS_MAX
    })
}

/// `seatGuideOpen`: How the seat war works stands open for a reader not in this war yet.
pub fn seat_guide_open(seat: &Seat, data: Option<&SeatData>) -> bool {
    !data.and_then(|d| d.mine.as_ref()).is_some_and(|m| m.pledges.iter().any(|p| p.region == seat.region))
}

/// `seatNextStep`: the reader's next step at this seat, in one sentence.
pub fn seat_next_step(seat: &Seat, data: &SeatData, name_of: &dyn Fn(i64) -> Option<String>, now_s: f64) -> String {
    let Some(mine) = &data.mine else {
        return "You need a guild to take part. Open Social (beside the chat), then its Guild page to join or found \
                one. A guild needs an account with a username and a password."
            .into();
    };
    let left = |at: Option<f64>| match at {
        Some(at) if at.is_finite() && now_s.is_finite() => format!(" (in {})", seat_span_words(at - now_s)),
        _ => String::new(),
    };
    let Some(here) = mine.pledges.iter().find(|p| p.region == seat.region) else {
        if data.phase != "muster" {
            return format!(
                "Pledges are locked until the Turning, Sunday 18:00 UTC{}. Your guild can pledge here in next week's \
                 Muster.",
                left(data.turning_at)
            );
        }
        if mine.pledges.len() >= SEAT_PLEDGE_REGIONS_MAX {
            return format!(
                "Your guild has pledged in {SEAT_PLEDGE_REGIONS_MAX} regions this week, the most it can. Take one \
                 pledge down to pledge here."
            );
        }
        let by = left(data.reckoning_at);
        return if mine.may_pledge {
            format!("Pledge your guild to {} before Friday 18:00 UTC{by}.", seat.name)
        } else {
            format!(
                "Ask an Officer or your Guildmaster to pledge your guild to {} before Friday 18:00 UTC{by}.",
                seat.name
            )
        };
    };
    if here.key != seat.key {
        let other = name_of(here.key).unwrap_or_else(|| "another seat of this region".into());
        return format!("Your guild fights for {other} this week, and what you earn counts there.");
    }
    if !mine.seasoned {
        return format!("You count for your guild once you have been in it {} days.", SEAT_MEMBER_WAIT_S / 86_400.0);
    }
    if mine.bound_elsewhere {
        return "Your account fights for another guild this week, and what you earn counts there.".into();
    }
    if here.held {
        "Your guild holds this Charter. Earn influence here to keep its defense above every challenger: walk the town, \
         close Dagon's Breaches, keep a home here, gain Renown, fill seat writs."
            .into()
    } else {
        "Earn influence for your guild here: walk the town, close Dagon's Breaches, keep a home here, gain Renown, fill \
         seat writs."
            .into()
    }
}

/// `seatTributeLine`.
pub fn seat_tribute_line(room: i64) -> String {
    if room > 0 {
        format!(
            "Tribute: up to {} silver more this week, 1 influence per {TRIBUTE_MARKS_PER_INFLUENCE} silver (the silver \
             is spent).",
            grouped(room as u64)
        )
    } else {
        "Tribute: no room left this week. It may be no more than a fifth of your guild's influence here.".into()
    }
}

/// A standing: `seatStandingLine`'s words, and its share of what it needs (`None` for the holder).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Standing {
    pub line: String,
    pub share: Option<f64>,
    /// The reader's guild.
    pub mine: bool,
}

/// A line with its one press: the holder's orders, a battle's roster, a Work.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeatLine {
    pub text: String,
    pub button: Option<(String, bool)>,
    /// A typed field's value, stepped left and right (seatTab.js's number box and select).
    pub step: Option<String>,
}

/// What the standings answer, as the tab shows it.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatRead {
    Reading,
    /// The read failed: its words, and whether Try again is offered.
    Failed {
        text: String,
        retry: bool,
    },
    Data(SeatData),
}

/// The seat book's reads and the law's lines.
pub trait SeatState {
    fn seat(&self) -> Seat;
    fn read(&self) -> SeatRead;
    fn now_s(&self) -> f64;
    /// A seat's name by its key.
    fn name_of(&self, key: i64) -> Option<String>;
    /// The Charter's lines: `seatInfoLine`, the holding's, the holder's, the rule, the holding's lines.
    fn charter(&self) -> Vec<String>;
    /// `seatGuide`'s five steps, `[name, words]`.
    fn guide(&self) -> Vec<(String, String)>;
    /// `seatWords`, `[word, meaning]`.
    fn glossary(&self) -> Vec<(String, String)>;
    /// The Season, the Tide and `seatWeekLine`.
    fn week(&self) -> Vec<String>;
    /// This week's battle: the fight, the royal Tourney, each with its press.
    fn battle(&self) -> Vec<SeatLine>;
    fn standings(&self) -> Vec<Standing>;
    /// `seatNoStandingsLine`, the towers' lines and `seatClaimLine` under the standings.
    fn standings_notes(&self) -> Vec<String>;
    /// `seatMineLines`, then the politics' lines with their presses.
    fn mine_lines(&self) -> Vec<SeatLine>;
    /// The holder's orders (Tithe, Edict, the window), the Works and the gifts.
    fn orders(&self) -> Vec<SeatLine>;
    /// The Guildmaster of the holding guild may give up the Charter.
    fn may_relinquish(&self) -> bool;
    fn chronicle(&self) -> Vec<String>;
    fn can_read_records(&self) -> bool;
    fn busy(&self) -> bool {
        false
    }
    fn word(&self) -> String {
        String::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatIntent {
    None,
    Close,
    Retry,
    Pledge,
    Unpledge,
    /// Tribute of this many silver.
    PayTribute(i64),
    Relinquish,
    /// A battle line's press.
    Battle(usize),
    /// A Your guild line's press (the politics).
    Mine(usize),
    /// An order line's press.
    Order(usize),
    /// An order line's typed field stepped: the line, and -1 or +1.
    OrderStep(usize, i32),
    ReadRecords,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Retry,
    Fold(u8),
    Pledge,
    Unpledge,
    Tribute,
    Pay,
    Battle(usize),
    Mine(usize),
    Order(usize),
    Relinquish,
    Records,
}

#[derive(Debug, Default)]
pub struct SeatTab {
    /// The reader's choice of the folds; `None` is the draw's own.
    pub guide_open: Option<bool>,
    pub words_open: bool,
    /// Silver typed for Tribute (0: the default).
    pub tribute: i64,
    /// When Give up the Charter was armed, ms.
    pub armed_at: Option<f64>,
    kit: Page,
}

impl SeatTab {
    fn armed(&self, now_s: f64) -> bool {
        self.armed_at.is_some_and(|at| now_s * 1000.0 - at < SEAT_RELINQUISH_ARM_MS)
    }

    /// The silver Tribute asks: what was typed, else 100 or the room in whole tenths.
    fn tribute_now(&self, room: i64) -> i64 {
        if self.tribute == 0 || self.tribute > room {
            100.min(room - room % TRIBUTE_MARKS_PER_INFLUENCE)
        } else {
            self.tribute
        }
    }

    fn view(&self, s: &dyn SeatState) -> (PageView, Vec<Act>) {
        let mut l = Lines::new();
        let seat = s.seat();
        let read = s.read();
        let data = match &read {
            SeatRead::Data(d) => Some(d),
            _ => None,
        };
        let busy = s.busy();
        for line in s.charter() {
            l.note(&line, Act::None);
        }
        if let SeatRead::Failed { text, retry } = &read {
            l.note(text, Act::None);
            if *retry {
                l.button("", "Try again", true, Act::Retry);
            }
        } else if data.is_none() {
            l.note(READING, Act::None);
        }
        // What this is, How the seat war works, Words on this board
        l.title(panels::ABOUT, Act::None);
        l.note(&seat_about(&seat), Act::None);
        if let Some(d) = data {
            l.note(&seat_next_step(&seat, d, &|k| s.name_of(k), s.now_s()), Act::None);
            if seat_may_pledge_here(&seat, d) {
                l.button("", &pledge_word(&seat.name), !busy, Act::Pledge);
            }
        }
        let guide_open = self.guide_open.unwrap_or_else(|| seat_guide_open(&seat, data));
        fold(&mut l, panels::GUIDE, guide_open, 0);
        if guide_open {
            for (name, words) in s.guide() {
                l.note(&format!("{name}. {words}"), Act::None);
            }
        }
        fold(&mut l, panels::WORDS, self.words_open, 1);
        if self.words_open {
            for (word, meaning) in s.glossary() {
                l.push(Row::plain(word, vec![]), Act::None);
                l.note(&meaning, Act::None);
            }
        }
        let Some(d) = data else {
            return page(l, s);
        };
        l.title(panels::WEEK, Act::None);
        let strip = SEAT_PHASES
            .iter()
            .map(|(id, name)| if *id == d.phase { format!("[{name}]") } else { (*name).into() })
            .collect::<Vec<_>>()
            .join(" - ");
        l.push(Row::plain(strip, vec![]), Act::None);
        for line in s.week() {
            l.note(&line, Act::None);
        }
        let battle = s.battle();
        if !battle.is_empty() {
            l.title(panels::BATTLE, Act::None);
            lines(&mut l, battle, Act::Battle);
        }
        l.title(panels::STANDINGS, Act::None);
        for st in s.standings() {
            let cells = st.share.map(|f| vec![Cell::Text(format!("{}%", (f.clamp(0.0, 1.0) * 100.0).round()))]);
            let mut r = Row::plain(st.line, cells.unwrap_or_default());
            r.selected = st.mine;
            l.push(r, Act::None);
        }
        for line in s.standings_notes() {
            l.note(&line, Act::None);
        }
        l.title(panels::MINE, Act::None);
        lines(&mut l, s.mine_lines(), Act::Mine);
        if let Some(mine) = &d.mine {
            self.levers(&mut l, &seat, d, mine, busy);
        }
        let orders = s.orders();
        if !orders.is_empty() || s.may_relinquish() {
            l.title(panels::HOLDING, Act::None);
            lines(&mut l, orders, Act::Order);
            if s.may_relinquish() {
                let word = if self.armed(s.now_s()) { RELINQUISH_SURE } else { RELINQUISH_ARM };
                l.button(word, "Give up", !busy, Act::Relinquish);
            }
        }
        let chronicle = s.chronicle();
        if !chronicle.is_empty() || s.can_read_records() {
            l.title(panels::CHRONICLE, Act::None);
            for line in chronicle {
                l.note(&line, Act::None);
            }
            if s.can_read_records() {
                l.button("Read the Hall of Records", "Read", !busy, Act::Records);
            }
        }
        page(l, s)
    }

    /// `leversNode`: the pledge's one press, and the Guildmaster's Tribute.
    fn levers(&self, l: &mut Lines<Act>, seat: &Seat, d: &SeatData, mine: &SeatMine, busy: bool) {
        let here = mine.pledges.iter().find(|p| p.region == seat.region);
        if mine.may_pledge && d.phase == "muster" && !here.is_some_and(|h| h.held) {
            match here {
                Some(h) if h.key == seat.key => l.button(DROP_WORD, "Take down", !busy, Act::Unpledge),
                Some(_) => l.button(&move_word(&seat.name), "Move", !busy, Act::Pledge),
                None if mine.pledges.len() >= SEAT_PLEDGE_REGIONS_MAX => l.note(&full_word(), Act::None),
                None => l.button(&pledge_word(&seat.name), "Pledge", !busy, Act::Pledge),
            }
        }
        if mine.may_tribute && here.is_some_and(|h| h.key == seat.key) {
            let room = mine.tribute_room.max(0);
            l.note(&seat_tribute_line(room), Act::None);
            if room >= TRIBUTE_MARKS_PER_INFLUENCE {
                let n = self.tribute_now(room);
                l.push(Row::plain("Silver for Tribute", vec![Cell::Step(grouped(n as u64))]), Act::Tribute);
                l.button("", "Pay Tribute", !busy, Act::Pay);
            }
        }
    }

    pub fn click(&mut self, s: &dyn SeatState, vx: f64, vy: f64) -> SeatIntent {
        let (v, acts) = self.view(s);
        let hit = self.kit.hit(&v, vx, vy);
        let (row, col, dir) = match hit {
            Some(PageHit::Close) => return SeatIntent::Close,
            Some(PageHit::Cell { row, cell, dir }) => (row, cell, dir),
            // a fold's title opens or closes it
            Some(PageHit::Row(row)) if matches!(acts[row], Act::Fold(_)) => (row, 0, 0),
            _ => return SeatIntent::None,
        };
        let room = match s.read() {
            SeatRead::Data(SeatData { mine: Some(m), .. }) => m.tribute_room.max(0),
            _ => 0,
        };
        match acts[row] {
            Act::Retry => SeatIntent::Retry,
            Act::Fold(0) => {
                let seat = s.seat();
                let open = self.guide_open.unwrap_or_else(|| match s.read() {
                    SeatRead::Data(d) => seat_guide_open(&seat, Some(&d)),
                    _ => seat_guide_open(&seat, None),
                });
                self.guide_open = Some(!open);
                SeatIntent::None
            }
            Act::Fold(_) => {
                self.words_open = !self.words_open;
                SeatIntent::None
            }
            Act::Pledge => SeatIntent::Pledge,
            Act::Unpledge => SeatIntent::Unpledge,
            Act::Tribute => {
                let most = room - room % TRIBUTE_MARKS_PER_INFLUENCE;
                let n = self.tribute_now(room) + dir as i64 * TRIBUTE_MARKS_PER_INFLUENCE;
                self.tribute = n.clamp(TRIBUTE_MARKS_PER_INFLUENCE, most.max(TRIBUTE_MARKS_PER_INFLUENCE));
                SeatIntent::None
            }
            Act::Pay => {
                let n = self.tribute_now(room);
                SeatIntent::PayTribute(n / TRIBUTE_MARKS_PER_INFLUENCE * TRIBUTE_MARKS_PER_INFLUENCE)
            }
            Act::Relinquish => {
                let now = s.now_s();
                if self.armed(now) {
                    self.armed_at = None;
                    SeatIntent::Relinquish
                } else {
                    self.armed_at = Some(now * 1000.0);
                    SeatIntent::None
                }
            }
            Act::Battle(i) => SeatIntent::Battle(i),
            Act::Mine(i) => SeatIntent::Mine(i),
            Act::Order(i) if cell_of(&v, row, col) == Some(true) => SeatIntent::OrderStep(i, dir),
            Act::Order(i) => SeatIntent::Order(i),
            Act::Records => SeatIntent::ReadRecords,
            Act::None => SeatIntent::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn SeatState, code: &str) -> SeatIntent {
        if code == "Escape" {
            return SeatIntent::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        SeatIntent::None
    }

    pub fn wheel(&mut self, s: &dyn SeatState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn SeatState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

/// A fold's title row, `+` closed and `-` open (`boardFold`).
fn fold(l: &mut Lines<Act>, title: &str, open: bool, which: u8) {
    let mut r = Row::plain(title, vec![Cell::Text(if open { "-" } else { "+" }.into())]);
    r.tone = Tone::Title;
    l.push(r, Act::Fold(which));
}

/// Whether a row's cell is a stepper.
fn cell_of(v: &PageView, row: usize, cell: usize) -> Option<bool> {
    v.rows.get(row)?.cells.get(cell).map(|c| matches!(c, Cell::Step(_)))
}

fn lines(l: &mut Lines<Act>, from: Vec<SeatLine>, act: fn(usize) -> Act) {
    for (i, line) in from.into_iter().enumerate() {
        let mut cells: Vec<Cell> = line.step.into_iter().map(Cell::Step).collect();
        cells.extend(line.button.map(|(label, enabled)| Cell::Button { label, enabled }));
        if cells.is_empty() {
            l.note(&line.text, Act::None);
        } else {
            l.push(Row::plain(line.text, cells), act(i));
        }
    }
}

fn page(l: Lines<Act>, s: &dyn SeatState) -> (PageView, Vec<Act>) {
    (PageView { title: s.seat().name, tabs: vec![], tab: 0, rows: l.rows, foot: s.word() }, l.acts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    fn seat() -> Seat {
        Seat { key: 7, name: "Wayrest".into(), region: 17 }
    }

    #[test]
    fn next_step_reads_where_the_reader_stands() {
        let none = |_| None;
        let mut d = SeatData { phase: "muster".into(), reckoning_at: Some(3600.0 * 5.0), ..SeatData::default() };
        assert!(seat_next_step(&seat(), &d, &none, 0.0).starts_with("You need a guild"));
        d.mine = Some(SeatMine { may_pledge: true, ..SeatMine::default() });
        assert_eq!(
            seat_next_step(&seat(), &d, &none, 0.0),
            "Pledge your guild to Wayrest before Friday 18:00 UTC (in 5h 0m)."
        );
        assert!(seat_may_pledge_here(&seat(), &d));
        d.mine.as_mut().unwrap().pledges.push(Pledge { region: 17, key: 9, held: false });
        assert_eq!(
            seat_next_step(&seat(), &d, &|_| Some("Kambria".into()), 0.0),
            "Your guild fights for Kambria this week, and what you earn counts there."
        );
        d.mine.as_mut().unwrap().pledges[0].key = 7;
        assert_eq!(
            seat_next_step(&seat(), &d, &none, 0.0),
            "You count for your guild once you have been in it 7 days."
        );
        assert!(!seat_guide_open(&seat(), Some(&d)));
        assert_eq!(seat_span_words(2.0 * 86_400.0 + 3.0 * 3600.0 + 59.0), "2d 3h");
        assert_eq!(
            seat_tribute_line(1250),
            "Tribute: up to 1,250 silver more this week, 1 influence per 10 silver (the silver is spent)."
        );
    }

    struct Board;
    impl SeatState for Board {
        fn seat(&self) -> Seat {
            seat()
        }
        fn read(&self) -> SeatRead {
            let mine = SeatMine {
                may_pledge: true,
                may_tribute: true,
                seasoned: true,
                pledges: vec![Pledge { region: 17, key: 7, held: false }],
                tribute_room: 45,
                ..SeatMine::default()
            };
            SeatRead::Data(SeatData { phase: "muster".into(), mine: Some(mine), ..SeatData::default() })
        }
        fn now_s(&self) -> f64 {
            100.0
        }
        fn name_of(&self, _key: i64) -> Option<String> {
            None
        }
        fn charter(&self) -> Vec<String> {
            vec![]
        }
        fn guide(&self) -> Vec<(String, String)> {
            vec![]
        }
        fn glossary(&self) -> Vec<(String, String)> {
            vec![]
        }
        fn week(&self) -> Vec<String> {
            vec![]
        }
        fn battle(&self) -> Vec<SeatLine> {
            vec![]
        }
        fn standings(&self) -> Vec<Standing> {
            vec![]
        }
        fn standings_notes(&self) -> Vec<String> {
            vec![]
        }
        fn mine_lines(&self) -> Vec<SeatLine> {
            vec![]
        }
        fn orders(&self) -> Vec<SeatLine> {
            vec![]
        }
        fn may_relinquish(&self) -> bool {
            true
        }
        fn chronicle(&self) -> Vec<String> {
            vec![]
        }
        fn can_read_records(&self) -> bool {
            false
        }
    }

    #[test]
    fn levers_answer() {
        let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        let mut t = SeatTab::default();
        let (v, acts) = t.view(&Board);
        let at = |a: Act| acts.iter().position(|x| *x == a).unwrap();
        let (drop, tribute, pay, give) = (at(Act::Unpledge), at(Act::Tribute), at(Act::Pay), at(Act::Relinquish));
        t.kit.scroll = drop.min(v.rows.len() - dfo_ui::page::VISIBLE_ROWS);
        let r = |row: usize, s: usize| y(row - s);
        let s0 = t.kit.scroll;
        assert_eq!(t.click(&Board, right, r(drop, s0)), SeatIntent::Unpledge);
        // the room is 45: Tribute starts at 40 and steps by ten
        t.click(&Board, right - 50.0, r(tribute, s0));
        assert_eq!(t.click(&Board, right, r(pay, s0)), SeatIntent::PayTribute(30));
        assert_eq!(t.click(&Board, right, r(give, s0)), SeatIntent::None);
        assert_eq!(t.click(&Board, right, r(give, s0)), SeatIntent::Relinquish);
    }
}
