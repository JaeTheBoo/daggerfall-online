//! The notice board's window (`src/ui/noticeWindow.js`), drawn with the classic [`page`](dfo_ui::page) kit: the
//! Notices tab (the town's and the server's news, the questlines' "Help wanted" letters, the players' notes), a note
//! opened large with its one answer button and its take-down, report and moderator acts, the forms that pin a note,
//! pin a note for the guild and post a developer's notice, the Work tab's Court and chapter writs with the chapters'
//! cards and "How chapters work", and the Guilds tab (the town's recruiting posters and the reader's own guild board).
//!
//! The Market, Seat and Vendors tabs are other screens ([`crate::market`], [`crate::seat`], `dfo_ui::vendor`): pressing
//! one answers [`NoticeIntent::Tab`] and the app draws that screen inside this window's place. The reads and the acts
//! are the board's service's ([`NoticeState`]); typed text lives in this window's drafts and is edited by the caller
//! on [`NoticeIntent::Edit`]. Departures: the cork, pins and wax seals are not drawn (a card is a row and its snippet);
//! the guild banners are not drawn; the Work tab's sift bar, crafting writs, guild writs and commissions
//! (`src/ui/workSift.js`, `src/ui/workTab.js`) are not part of this port; a chapter card's lines come worded by the caller.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;

/// `NOTE_DAYS`, `NOTICE_DAYS_MAX` and the letter law's bounds a note keeps (`src/net/letterLaw.js`).
pub const NOTE_DAYS: [u32; 3] = [1, 3, 7];
pub const NOTICE_DAYS_MAX: u32 = 14;
pub const NOTE_SUBJECT_MAX: usize = 60;
pub const NOTE_BODY_MAX: usize = 800;
pub const NOTE_LINES_MAX: usize = 40;
/// `NOTE_BUTTONS` with their words (`NOTE_BUTTON_LABEL`).
pub const NOTE_BUTTONS: [(&str, &str); 4] = [
    ("party", "Ask to join the party"),
    ("guild", "Ask to join the guild"),
    ("duel", "Challenge to a duel"),
    ("commission", "Commission a piece"),
];
pub const BOUNTY_BOARD_LINE: &str = "The town's bounties are posted on its Bounty Board.";
pub const CHAPTER_GUIDE_TITLE: &str = "How chapters work";

/// `BOARD_WORDS`.
pub mod words {
    pub const READING: &str = "Reading the board...";
    pub const STALE: &str = "This may be out of date. The server is slow to answer.";
    pub const CLOSED: &str = "The Notice Board is closed to you. Only the town's news is shown.";
    pub const SLOW: &str = "Players' notes did not load. Only the town's news is shown.";
    pub const NO_NOTES: &str = "No notes from players yet.";
    pub const NEWS: &str = "News";
    pub const NOTES: &str = "Players' notes";
    pub const WRITS_SHUT: &str = "Court work is closed to you.";
    pub const WRITS_SLOW: &str = "The writs did not load.";
    pub const WRITS_READING: &str = "Reading the writs...";
    pub const NO_RECRUITS: &str = "No guild is recruiting here.";
    pub const HIDDEN: &str = "Hidden after reports until a moderator looks at it. You can still take it down.";
    pub const GUEST_ANSWER: &str = "Only a registered account can answer a note";
    pub const PIN_TIP: &str = "Answers come to you as letters. A recruit button needs a guild rank that can invite.";
    pub const NOTICE_TIP: &str = "Goes up on every board, under the red seal.";
    pub const HELP_WANTED: &str = "Help wanted";
    pub const TAKE_LINE_TIP: &str = "Begin this questline. Its steps are on the Quests tab of the pause menu.";

    pub fn writs_none(region: &str) -> String {
        format!("No Court writs in {region} today. They go up once players have gathered in the region.")
    }
}

/// The seal a card wears (`NOTICE_SEALS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Seal {
    #[default]
    Town,
    Bounty,
    Server,
    Player,
    Guild,
}

impl Seal {
    pub fn words(self) -> &'static str {
        match self {
            Seal::Town => "The town",
            Seal::Bounty => "The bounty board",
            Seal::Server => "The server",
            Seal::Player => "A player",
            Seal::Guild => "A guild",
        }
    }
}

/// `timeLeftText`.
pub fn time_left_text(expires_at: f64, now_s: f64) -> String {
    let s = (expires_at - now_s).max(0.0);
    let plural = |n: f64, w: &str| format!("{n} {w}{} left", if n == 1.0 { "" } else { "s" });
    if s >= 86_400.0 {
        plural((s / 86_400.0).floor(), "day")
    } else if s >= 3600.0 {
        plural((s / 3600.0).floor(), "hour")
    } else {
        "under an hour left".into()
    }
}

/// `snippetOf`: a body's first non-blank lines.
pub fn snippet_of(body: &str, lines: usize) -> String {
    body.split('\n').filter(|l| !l.trim().is_empty()).take(lines).collect::<Vec<_>>().join("\n")
}

/// `GUILD_BOARD_EMPTY`: why the reader's guild board shows nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuildBoardEmpty {
    NoGuild,
    Shut,
    Slow,
    /// No notes yet, from the named guild.
    None(String),
}

impl GuildBoardEmpty {
    pub fn words(&self) -> String {
        match self {
            GuildBoardEmpty::NoGuild => "Join a guild to read its board.".into(),
            GuildBoardEmpty::Shut => "Guild boards are closed to you.".into(),
            GuildBoardEmpty::Slow => "Your guild's board did not load.".into(),
            GuildBoardEmpty::None(name) => format!("No notes from {name} yet."),
        }
    }
}

/// A player's note as the board's read gives it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Note {
    pub id: String,
    /// The answer button's key (`NOTE_BUTTONS`), if any.
    pub button: Option<String>,
    /// A recruiting guild: its tag and name.
    pub guild: Option<(String, String)>,
    /// The poster's title, said.
    pub title: Option<String>,
    pub mine: bool,
    pub hidden: bool,
    pub reports: u32,
}

/// One card on the board (`noticeCards`' record).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub key: String,
    pub seal: Seal,
    pub subject: String,
    pub body: String,
    pub from: Option<String>,
    pub expires_at: Option<f64>,
    pub is_new: bool,
    /// A player's note (or a guild board's note), with its acts.
    pub note: Option<Note>,
    /// A developer's notice (it can be taken down by a developer).
    pub notice: bool,
    /// A questline's letter, taken with "Take it".
    pub line: bool,
}

/// What the board's service read, for [`notice_cards`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardRead {
    pub town: String,
    pub rumour: Vec<String>,
    pub bounty_line: bool,
    /// Today's Oblivion Gate and a found Super dungeon: subject and body.
    pub gate: Option<(String, String)>,
    pub sd: Option<(String, String)>,
    /// The server's notices and the players' notes, `None` while unread or refused.
    pub notices: Vec<Card>,
    pub notes: Option<Vec<Card>>,
}

/// `noticeCards`: the news in the order they hang (the rumour, the bounty line, the gate, a Super dungeon, the
/// server's notices), then the players' notes.
pub fn notice_cards(b: &BoardRead) -> (Vec<Card>, Vec<Card>) {
    let mut news = Vec::new();
    let lines: Vec<&str> = b.rumour.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if !lines.is_empty() {
        let town = if b.town.is_empty() { "the town" } else { &b.town };
        news.push(Card {
            key: "rumour".into(),
            subject: format!("News of {town}"),
            body: lines.join("\n"),
            ..Card::default()
        });
    }
    if b.bounty_line {
        let body = BOUNTY_BOARD_LINE.into();
        news.push(Card {
            key: "bounty".into(),
            seal: Seal::Bounty,
            subject: "Bounties".into(),
            body,
            ..Card::default()
        });
    }
    for (key, w) in [("gate", &b.gate), ("sd", &b.sd)] {
        if let Some((subject, body)) = w {
            let (subject, body) = (subject.clone(), body.clone());
            news.push(Card { key: key.into(), seal: Seal::Server, subject, body, ..Card::default() });
        }
    }
    news.extend(b.notices.iter().cloned().map(|c| Card { seal: Seal::Server, notice: true, ..c }));
    (news, b.notes.clone().unwrap_or_default())
}

/// The board's read state of the players' notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesRead {
    Reading,
    Read,
    /// Closed to this account (board-closed, no session, auth).
    Closed,
    Slow,
}

/// What the reader may do on this board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Me {
    pub can_pin: bool,
    pub live: u32,
    pub max: u32,
    pub developer: bool,
    pub moderator: bool,
    pub registered: bool,
}

/// A Court or chapter writ (the Work tab's card, its words said here from these parts).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Writ {
    /// `court`, `hall` (a chapter's) or `member` (the reader's own chapter writ).
    pub kind: String,
    /// The guild a chapter writ is for (`hallPosterName`).
    pub poster: Option<String>,
    pub qty: u32,
    /// The goods' counted name (`countName`).
    pub goods: String,
    pub pay: u64,
    pub renown: u64,
    /// The reader's own writ earns Merit too.
    pub earns_merit: bool,
    /// `open`, `mine` or `taken`.
    pub state: String,
    pub expires_at: f64,
    /// What the reader holds of it, and whether the pack counts (`held`, else `in your Stores`).
    pub held: u64,
    pub carrying: bool,
    /// Why Take is greyed, if it is (not enough, the day's writs filled, an act under way).
    pub refused: Option<String>,
}

/// `writKindText`.
pub fn writ_kind_text(kind: &str) -> &'static str {
    match kind {
        "member" => "Your chapter writ",
        "hall" => "Chapter writ",
        _ => "Court writ",
    }
}

/// `writNode`'s need line.
pub fn writ_need_text(w: &Writ, region: &str) -> String {
    let poster = w.poster.as_deref().unwrap_or("guild");
    match w.kind.as_str() {
        "member" => format!("Yours to fill: {} {}, for the {poster} in {region}", w.qty, w.goods),
        "hall" => format!("Wanted: {} {}, for the {poster} in {region}", w.qty, w.goods),
        _ => format!("The Court of {region} needs {} {}", w.qty, w.goods),
    }
}

/// Thousands marked, as `toLocaleString('en-US')`.
pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `writNode`'s pay line.
pub fn writ_pay_text(w: &Writ) -> String {
    let tail = match (&w.poster, w.kind.as_str()) {
        (Some(p), "member") if w.earns_merit => format!(", standing and Merit with the {p}"),
        (Some(p), "member" | "hall") => format!(" and standing with the {p}"),
        _ => String::new(),
    };
    format!("Pays {} silver, {} Renown{tail}", grouped(w.pay), grouped(w.renown))
}

/// A chapter's card on the Work tab: its head, its lines (worded by the society crate) and the acts it offers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChapterCard {
    pub head: String,
    pub lines: Vec<String>,
    /// `(label, enabled)` per act: a Focus pick, a side to back, a bid.
    pub acts: Vec<(String, bool)>,
}

/// The Work tab's read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkRead {
    pub region: String,
    pub filled: u32,
    pub max: u32,
    pub stale: bool,
    /// `None` while reading; `Err(shut)` when refused (true: closed to this account).
    pub writs: Option<Result<Vec<Writ>, bool>>,
    /// noticeWindow.js craftNode: the character's own crafting writs (writs.crafts.writs), over the Court's, and their
    /// own day (`crafts.today`: filled, max).
    pub crafts: Vec<CraftCard>,
    pub crafts_today: (u32, u32),
    pub chapters: Vec<ChapterCard>,
    /// `chapterGuide`'s `[name, words]`, worded off the chapter law.
    pub guide: Vec<(String, String)>,
}

/// A crafting writ's card (noticeWindow.js craftNode), worded by the feed (craftWritLaw.js).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CraftCard {
    pub id: String,
    pub need: String,
    pub made: String,
    pub pay: String,
    /// "Filled by you", or the time left.
    pub left: String,
    /// The writ is `open`: its Deliver stands.
    pub open: bool,
    /// craftHeldText, once the pack is read.
    pub held: Option<String>,
    /// Why Deliver waits (craftShortText, or the day's three filled).
    pub why: Option<String>,
}

/// A recruiting poster on the Guilds tab.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Poster {
    pub card: Card,
    pub tag: String,
    pub name: String,
}

/// The reader's own guild board.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuildBoard {
    pub tag: String,
    pub name: String,
    pub notes: Vec<Card>,
    pub me: Me,
}

/// The board's reads.
pub trait NoticeState {
    fn town(&self) -> String;
    /// The hall's private board: this window shows the guild's tab alone, under its name.
    fn guild_only(&self) -> Option<String> {
        None
    }
    fn board(&self) -> BoardRead;
    fn notes_read(&self) -> NotesRead;
    /// The questlines on offer: (id, title, letter, giver).
    fn questlines(&self) -> Vec<Card> {
        vec![]
    }
    fn me(&self) -> Me;
    /// Which other tabs are open to this account: work, market, vendors, guilds, seat.
    fn shown(&self) -> [bool; 5];
    fn work(&self) -> Option<WorkRead> {
        None
    }
    fn posters(&self) -> Vec<Poster> {
        vec![]
    }
    /// The reader's guild board, `Err` saying why it shows nothing; `None` while it is read.
    fn guild_board(&self) -> Option<Result<GuildBoard, GuildBoardEmpty>> {
        None
    }
    /// The last act's word (and whether it went well), or the stale line.
    fn word(&self) -> Option<(bool, String)> {
        None
    }
    fn stale(&self) -> bool {
        false
    }
    /// An act is under way: the pin buttons say "Pinning...".
    fn busy(&self) -> bool {
        false
    }
    fn now_s(&self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeTab {
    #[default]
    Notices,
    Work,
    Market,
    Vendors,
    Guilds,
    Seat,
}

impl NoticeTab {
    fn label(self) -> &'static str {
        match self {
            NoticeTab::Notices => "Notices",
            NoticeTab::Work => "Work",
            NoticeTab::Market => "Market",
            NoticeTab::Vendors => "Vendors",
            NoticeTab::Guilds => "Guilds",
            NoticeTab::Seat => "Seat",
        }
    }
}

/// The window's view.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum NoticeView {
    #[default]
    Board,
    /// A card opened large.
    Read(Box<Card>),
    Pin,
    GuildPin,
    Notice,
}

/// A form field the caller edits with its text entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Subject,
    Body,
    NoticeDays,
}

/// The drafts the forms keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    pub subject: String,
    pub body: String,
    pub days: u32,
    /// Index into [`NOTE_BUTTONS`], or none.
    pub button: Option<usize>,
}

impl Default for Draft {
    fn default() -> Self {
        Draft { subject: String::new(), body: String::new(), days: NOTE_DAYS[NOTE_DAYS.len() - 1], button: None }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NoticeIntent {
    None,
    Close,
    /// A tab chosen; Market, Vendors and Seat are drawn by their own screens.
    Tab(NoticeTab),
    /// The window's view changed (a card opened, a form shown, back to the board).
    View,
    Edit(Field),
    /// Pin the note draft, the guild note draft, or post the notice draft.
    Pin,
    PinGuild,
    PostNotice,
    /// A note's answer button, by card key.
    Answer(String),
    TakeDown(String),
    TakeDownGuild(String),
    Report(String),
    Restore(String),
    Remove(String),
    RemoveNotice(String),
    /// Begin a questline, by card key.
    TakeLine(String),
    /// Take writ `i` of the Work tab.
    TakeWrit(usize),
    /// A crafting writ's Deliver, by the writ's id (noticeWindow.js deliverCraft).
    DeliverCraft(String),
    /// A chapter card's act.
    ChapterAct {
        chapter: usize,
        act: usize,
    },
    /// Read the writs or the guild board again.
    Retry,
    /// The guild writs, contracts and commissions (src/ui/workTab.js), another screen. // pkg-panels-trade
    GuildWork, // pkg-panels-trade
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Open(Box<Card>),
    Head(NoticeView),
    Edit(Field),
    Days(bool),
    Button,
    Intent(NoticeIntent),
    Guide,
}

/// Wraps `text` to the content's width as note rows (the card body opened large).
fn wrapped(font: &Font, text: &str) -> Vec<String> {
    text.split('\n')
        .flat_map(|l| if l.trim().is_empty() { vec![String::new()] } else { wrap_text(&font.fnt, l, 226.0) })
        .collect()
}

#[derive(Debug, Default)]
pub struct NoticeWindow {
    pub tab: NoticeTab,
    pub view: NoticeView,
    pub draft: Draft,
    pub guild_draft: Draft,
    pub notice_draft: Draft,
    guide_open: bool,
    kit: Page,
}

impl NoticeWindow {
    /// The tabs shown: the guild's alone at a hall board, else Notices and those open to this account.
    pub fn tabs(&self, s: &dyn NoticeState) -> Vec<NoticeTab> {
        if s.guild_only().is_some() {
            return vec![NoticeTab::Guilds];
        }
        let [work, market, vendors, guilds, seat] = s.shown();
        let mut t = vec![NoticeTab::Notices];
        for (on, tab) in [
            (work, NoticeTab::Work),
            (market, NoticeTab::Market),
            (vendors, NoticeTab::Vendors),
            (guilds, NoticeTab::Guilds),
            (seat, NoticeTab::Seat),
        ] {
            if on {
                t.push(tab);
            }
        }
        t
    }

    fn title(&self, s: &dyn NoticeState) -> String {
        match s.guild_only() {
            Some(g) => {
                let name = match s.guild_board() {
                    Some(Ok(b)) => b.name,
                    _ => g,
                };
                format!("The board of {name}")
            }
            None => format!("Notice Board of {}", s.town()),
        }
    }

    fn view(&mut self, s: &dyn NoticeState, font: &Font) -> (PageView, Vec<Act>) {
        let tabs = self.tabs(s);
        if !tabs.contains(&self.tab) {
            self.tab = tabs[0];
        }
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        let button = |label: &str, enabled: bool| Cell::Button { label: label.into(), enabled };
        let me = s.me();
        // the header's acts stand as the content's first row
        let head_acts = match (&self.view, self.tab) {
            (NoticeView::Board, NoticeTab::Notices) => {
                let mut cells = Vec::new();
                let mut a = Vec::new();
                if me.can_pin && me.live < me.max {
                    cells.push(button("Pin a note", true));
                    a.push(NoticeView::Pin);
                }
                if me.developer {
                    cells.push(button("Post a notice", true));
                    a.push(NoticeView::Notice);
                }
                (cells, a)
            }
            (NoticeView::Board, NoticeTab::Guilds) => match s.guild_board() {
                Some(Ok(b)) if b.me.can_pin && b.me.live < b.me.max => {
                    (vec![button("Pin a note for the guild", true)], vec![NoticeView::GuildPin])
                }
                _ => (vec![], vec![]),
            },
            _ => (vec![], vec![]),
        };
        let sub = self.sub_line(s);
        if !sub.is_empty() {
            push(Row { label: sub, tone: Tone::Dim, ..Row::default() }, Act::None);
        }
        let (cells, views) = head_acts;
        for (cell, v) in cells.into_iter().zip(views) {
            let Cell::Button { label, .. } = cell else { continue };
            push(press(&label, true), Act::Head(v));
        }
        match self.view.clone() {
            NoticeView::Read(c) => self.read_rows(s, font, &c, &mut push),
            NoticeView::Pin | NoticeView::GuildPin | NoticeView::Notice => self.form_rows(s, font, &mut push),
            NoticeView::Board => match self.tab {
                NoticeTab::Notices => board_rows(s, &mut push),
                NoticeTab::Work => self.work_rows(s, &mut push),
                NoticeTab::Guilds => guild_rows(s, &mut push),
                // drawn by their own screens
                _ => {}
            },
        }
        let (rows, acts) = fit_rows(font, rows, acts);
        let tab_labels = tabs.iter().map(|t| self.tab_label(s, *t)).collect();
        let tab = tabs.iter().position(|t| *t == self.tab).unwrap_or(0);
        let foot = match s.word() {
            Some((_, w)) => w,
            None if s.stale() => words::STALE.into(),
            None => String::new(),
        };
        (PageView { title: self.title(s), tabs: tab_labels, tab, rows, foot }, acts)
    }

    fn tab_label(&self, s: &dyn NoticeState, t: NoticeTab) -> String {
        let n = match t {
            NoticeTab::Notices => notice_cards(&s.board()).1.iter().filter(|c| c.is_new).count(),
            NoticeTab::Work => match s.work().and_then(|w| w.writs) {
                Some(Ok(ws)) => ws.iter().filter(|w| w.state == "open").count(),
                _ => 0,
            },
            _ => 0,
        };
        if n > 0 {
            format!("{} {n}", t.label())
        } else {
            t.label().into()
        }
    }

    /// The header's second line: the notes pinned and the reader's own up.
    fn sub_line(&self, s: &dyn NoticeState) -> String {
        if self.tab == NoticeTab::Guilds {
            return match s.guild_board() {
                Some(Ok(b)) => {
                    let n = b.notes.len();
                    format!(
                        "{n} note{} on {}'s board · yours up: {} of {}",
                        if n == 1 { "" } else { "s" },
                        b.name,
                        b.me.live,
                        b.me.max
                    )
                }
                None => words::READING.into(),
                _ => String::new(),
            };
        }
        if self.tab != NoticeTab::Notices {
            return String::new();
        }
        match (s.notes_read(), s.board().notes) {
            (NotesRead::Read, Some(notes)) => {
                let me = s.me();
                let n = notes.len();
                let mine = if me.can_pin { format!(" · yours up: {} of {}", me.live, me.max) } else { String::new() };
                format!("{n} note{} pinned here{mine}", if n == 1 { "" } else { "s" })
            }
            (NotesRead::Reading, _) => words::READING.into(),
            _ => String::new(),
        }
    }

    fn read_rows(&self, s: &dyn NoticeState, font: &Font, c: &Card, push: &mut impl FnMut(Row, Act)) {
        let me = s.me();
        push(Row::title(c.subject.clone()), Act::None);
        if let Some((tag, name)) = c.note.as_ref().and_then(|n| n.guild.clone()) {
            push(Row::note(format!("Recruiting for <{tag}> {name}")), Act::None);
        }
        for l in wrapped(font, &c.body) {
            push(Row::plain(l, vec![]), Act::None);
        }
        let mut meta = vec![match (&c.from, &c.note) {
            (Some(f), n) => match n.as_ref().and_then(|n| n.title.clone()) {
                Some(t) => format!("Posted by {f}, {t}"),
                None => format!("Posted by {f}"),
            },
            (None, _) => c.seal.words().into(),
        }];
        if let Some(e) = c.expires_at {
            meta.push(time_left_text(e, s.now_s()));
        }
        push(Row::note(meta.join(" · ")), Act::None);
        let n = c.note.clone().unwrap_or_default();
        let plural = |k: u32| if k == 1 { "" } else { "s" };
        if c.note.is_some() {
            if !me.moderator && n.mine && n.hidden {
                push(Row::note(words::HIDDEN), Act::None);
            }
            if me.moderator && n.hidden {
                push(
                    Row::note(format!("Hidden by {} report{} · note {}", n.reports, plural(n.reports), n.id)),
                    Act::None,
                );
            } else if me.moderator {
                let reports = if n.reports > 0 {
                    format!(" · {} report{}", n.reports, plural(n.reports))
                } else {
                    String::new()
                };
                push(Row::note(format!("Note {}{reports}", n.id)), Act::None);
            }
        }
        let key = c.key.clone();
        let act = |label: &str, i: NoticeIntent| (press(label, true), Act::Intent(i));
        if c.line {
            push(Row::note(words::TAKE_LINE_TIP), Act::None);
            let (r, a) = act("Take it", NoticeIntent::TakeLine(key.clone()));
            push(r, a);
        }
        if let Some(b) = n.button.as_deref().and_then(|b| NOTE_BUTTONS.iter().find(|x| x.0 == b)) {
            if !n.mine {
                if !me.registered {
                    push(Row::note(words::GUEST_ANSWER), Act::None);
                }
                push(press(b.1, me.registered), Act::Intent(NoticeIntent::Answer(key.clone())));
            }
        }
        let guild_note = self.tab == NoticeTab::Guilds;
        if n.mine && c.note.is_some() {
            let i =
                if guild_note { NoticeIntent::TakeDownGuild(key.clone()) } else { NoticeIntent::TakeDown(key.clone()) };
            let (r, a) = act("Take it down", i);
            push(r, a);
        } else if c.note.is_some() && !guild_note && me.registered {
            let (r, a) = act("Report", NoticeIntent::Report(key.clone()));
            push(r, a);
        }
        if me.moderator && c.note.is_some() && !guild_note {
            if n.hidden {
                let (r, a) = act("Restore", NoticeIntent::Restore(key.clone()));
                push(r, a);
            }
            let (r, a) = act("Remove", NoticeIntent::Remove(key.clone()));
            push(r, a);
        }
        if c.notice && me.developer {
            let (r, a) = act("Take the notice down", NoticeIntent::RemoveNotice(key));
            push(r, a);
        }
    }

    fn form_rows(&self, s: &dyn NoticeState, font: &Font, push: &mut impl FnMut(Row, Act)) {
        let edit = |label: &str| Cell::Button { label: label.into(), enabled: true };
        let (d, title) = match self.view {
            NoticeView::Notice => (&self.notice_draft, "Post a notice"),
            NoticeView::GuildPin => (&self.guild_draft, "Pin a note for the guild"),
            _ => (&self.draft, "Pin a note"),
        };
        push(Row::title(title), Act::None);
        let subject = if d.subject.is_empty() { "What is it about?".into() } else { d.subject.clone() };
        push(Row::plain(format!("Subject: {subject}"), vec![edit("Edit")]), Act::Edit(Field::Subject));
        let field = if self.view == NoticeView::Notice { "Notice" } else { "Note" };
        let lines = d.body.split('\n').count();
        let count = if self.view == NoticeView::Notice {
            String::new()
        } else if lines > NOTE_LINES_MAX {
            format!("{} / {NOTE_BODY_MAX} - at most {NOTE_LINES_MAX} lines", d.body.chars().count())
        } else {
            format!("{} / {NOTE_BODY_MAX}", d.body.chars().count())
        };
        push(Row::plain(field, vec![Cell::Text(count), edit("Edit")]), Act::Edit(Field::Body));
        let body = if d.body.is_empty() { "Your note".to_string() } else { d.body.clone() };
        for l in wrapped(font, &body).into_iter().take(7) {
            push(Row::note(l), Act::Edit(Field::Body));
        }
        if self.view == NoticeView::Notice {
            let days = format!("Days (1 to {NOTICE_DAYS_MAX})");
            push(Row::plain(days, vec![Cell::Step(d.days.to_string())]), Act::Days(true));
        } else {
            let n = d.days;
            let days = Cell::Step(format!("{n} day{}", if n == 1 { "" } else { "s" }));
            push(Row::plain("Keep it up for", vec![days]), Act::Days(false));
        }
        if self.view == NoticeView::Pin {
            let b = d.button.map_or("None", |i| NOTE_BUTTONS[i].1);
            push(Row::plain("Answer button", vec![Cell::Step(String::new())]), Act::Button);
            push(Row::note(b), Act::Button);
        }
        let tip = match self.view {
            NoticeView::Notice => words::NOTICE_TIP.to_string(),
            NoticeView::GuildPin => {
                let name = match s.guild_board() {
                    Some(Ok(b)) => b.name,
                    _ => "your guild".into(),
                };
                format!("Only members of {name} can read it.")
            }
            _ => words::PIN_TIP.into(),
        };
        push(Row::note(tip), Act::None);
        let (label, intent) = match self.view {
            NoticeView::Notice => ("Post on every board", NoticeIntent::PostNotice),
            NoticeView::GuildPin => (if s.busy() { "Pinning..." } else { "Pin it" }, NoticeIntent::PinGuild),
            _ => (if s.busy() { "Pinning..." } else { "Pin it" }, NoticeIntent::Pin),
        };
        push(press(label, !s.busy()), Act::Intent(intent));
    }

    fn work_rows(&self, s: &dyn NoticeState, push: &mut impl FnMut(Row, Act)) {
        let Some(w) = s.work() else { return };
        let stale = if w.stale { " - the list may be out of date" } else { "" };
        push(Row::note(format!("Writs today: {} of {}{stale}", w.filled, w.max)), Act::None);
        match &w.writs {
            None => push(Row::note(words::WRITS_READING), Act::None),
            Some(Err(true)) => push(Row::note(words::WRITS_SHUT), Act::None),
            Some(Err(false)) => {
                push(Row::note(words::WRITS_SLOW), Act::None);
                push(press("Try again", true), Act::Intent(NoticeIntent::Retry));
            }
            Some(Ok(list)) if list.is_empty() && w.crafts.is_empty() => {
                push(Row::note(words::writs_none(&w.region)), Act::None)
            }
            Some(Ok(list)) => {
                // CRAFT-WRITS: the character's own three over the Court's, never sifted
                if !w.crafts.is_empty() {
                    let (filled, max) = w.crafts_today;
                    push(Row::title(format!("Crafting writs - {filled} of {max} today")), Act::None);
                    for c in &w.crafts {
                        push(Row::title("Crafting writ"), Act::None);
                        push(Row::plain(c.need.clone(), vec![]), Act::None);
                        push(Row::note(c.made.clone()), Act::None);
                        push(Row::note(c.pay.clone()), Act::None);
                        let cells = if c.open {
                            vec![Cell::Button { label: "Deliver".into(), enabled: c.why.is_none() && !s.busy() }]
                        } else {
                            vec![]
                        };
                        let act = if c.open && c.why.is_none() {
                            Act::Intent(NoticeIntent::DeliverCraft(c.id.clone()))
                        } else {
                            Act::None
                        };
                        push(Row::plain(c.left.clone(), cells), act);
                        if let Some(h) = &c.held {
                            push(Row::note(h.clone()), Act::None);
                        }
                        if let Some(why) = &c.why {
                            push(Row::note(why.clone()), Act::None);
                        }
                    }
                    push(Row::title("Court and guild writs"), Act::None);
                }
                for (i, x) in list.iter().enumerate() {
                    push(Row::title(writ_kind_text(&x.kind)), Act::None);
                    push(Row::plain(writ_need_text(x, &w.region), vec![]), Act::None);
                    push(Row::note(writ_pay_text(x)), Act::None);
                    let left = match x.state.as_str() {
                        "mine" => "Taken by you".to_string(),
                        "taken" => "Filled by another".into(),
                        _ => time_left_text(x.expires_at, s.now_s()),
                    };
                    let held = format!("{} {}", grouped(x.held), if x.carrying { "held" } else { "in your Stores" });
                    let cells = if x.state == "open" {
                        vec![Cell::Button { label: "Take".into(), enabled: x.refused.is_none() }]
                    } else {
                        vec![]
                    };
                    push(Row::plain(left, cells), Act::Intent(NoticeIntent::TakeWrit(i)));
                    push(Row::note(held), Act::None);
                    if let Some(why) = &x.refused {
                        push(Row::note(why.clone()), Act::None);
                    }
                }
            }
        }
        push(press("Guild writs, contracts and commissions", true), Act::Intent(NoticeIntent::GuildWork)); // pkg-panels-trade
        if !w.chapters.is_empty() || !w.guide.is_empty() {
            push(Row::title(format!("Chapters in {}", w.region)), Act::None);
            let fold = if self.guide_open { "Hide" } else { "Show" };
            let cell = Cell::Button { label: fold.into(), enabled: true };
            push(Row::plain(CHAPTER_GUIDE_TITLE, vec![cell]), Act::Guide);
            if self.guide_open {
                for (name, words) in &w.guide {
                    push(Row::plain(format!("{name}."), vec![]), Act::None);
                    push(Row::note(words.clone()), Act::None);
                }
            }
            for (ci, c) in w.chapters.iter().enumerate() {
                push(Row::title(c.head.clone()), Act::None);
                for l in &c.lines {
                    push(Row::note(l.clone()), Act::None);
                }
                for (ai, (label, enabled)) in c.acts.iter().enumerate() {
                    push(press(label, *enabled), Act::Intent(NoticeIntent::ChapterAct { chapter: ci, act: ai }));
                }
            }
        }
    }

    pub fn click(&mut self, s: &dyn NoticeState, font: &Font, vx: f64, vy: f64) -> NoticeIntent {
        let (v, acts) = self.view(s, font);
        let tabs = self.tabs(s);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => self.back(),
            Some(PageHit::Tab(i)) => {
                let t = tabs[i];
                if t == self.tab {
                    return NoticeIntent::None;
                }
                (self.tab, self.view, self.kit) = (t, NoticeView::Board, Page::default());
                NoticeIntent::Tab(t)
            }
            Some(PageHit::Cell { row, dir, .. }) => self.act(&acts[row], dir),
            Some(PageHit::Row(row)) => match &acts[row] {
                a @ (Act::Open(_) | Act::Edit(_) | Act::Head(_)) => self.act(a, 0),
                // a press row: its words are the button, lit while it answers
                a @ Act::Intent(_) if v.rows[row].cells.is_empty() && v.rows[row].selected => self.act(a, 0),
                _ => NoticeIntent::None,
            },
            _ => NoticeIntent::None,
        }
    }

    fn act(&mut self, a: &Act, dir: i32) -> NoticeIntent {
        match a {
            Act::Head(v) => {
                (self.view, self.kit) = (v.clone(), Page::default());
                NoticeIntent::View
            }
            Act::Open(c) => {
                (self.view, self.kit) = (NoticeView::Read(c.clone()), Page::default());
                NoticeIntent::View
            }
            Act::Edit(f) => NoticeIntent::Edit(*f),
            Act::Days(notice) => {
                if *notice {
                    let d = &mut self.notice_draft;
                    d.days = (d.days as i64 + dir as i64).clamp(1, NOTICE_DAYS_MAX as i64) as u32;
                } else {
                    let d = if self.view == NoticeView::GuildPin { &mut self.guild_draft } else { &mut self.draft };
                    let i = NOTE_DAYS.iter().position(|n| *n == d.days).unwrap_or(NOTE_DAYS.len() - 1) as i64;
                    d.days = NOTE_DAYS[(i + dir as i64).clamp(0, NOTE_DAYS.len() as i64 - 1) as usize];
                }
                NoticeIntent::None
            }
            Act::Button => {
                // None, then each button in turn
                let n = NOTE_BUTTONS.len() as i64 + 1;
                let at = self.draft.button.map_or(0, |b| b as i64 + 1);
                let next = (at + dir as i64).rem_euclid(n);
                self.draft.button = (next > 0).then(|| next as usize - 1);
                NoticeIntent::None
            }
            Act::Guide => {
                self.guide_open = !self.guide_open;
                NoticeIntent::None
            }
            Act::Intent(i) => i.clone(),
            Act::None => NoticeIntent::None,
        }
    }

    /// Escape and the close box: back to the board from a card or a form, else close.
    fn back(&mut self) -> NoticeIntent {
        if self.view == NoticeView::Board {
            return NoticeIntent::Close;
        }
        (self.view, self.kit) = (NoticeView::Board, Page::default());
        NoticeIntent::View
    }

    pub fn key_down(&mut self, s: &dyn NoticeState, font: &Font, code: &str) -> NoticeIntent {
        if code == "Escape" {
            return self.back();
        }
        let (v, _) = self.view(s, font);
        self.kit.key(&v, code);
        NoticeIntent::None
    }

    pub fn wheel(&mut self, s: &dyn NoticeState, font: &Font, dir: i32) {
        let (v, _) = self.view(s, font);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn NoticeState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s, font);
        self.kit.draw(out, &v, width, height, font);
    }
}

/// A press drawn as a row: the button's whole words on a lit band (the kit's cells are too narrow for them); a
/// greyed press is dim and answers nothing.
fn press(label: &str, enabled: bool) -> Row {
    Row { label: label.into(), tone: if enabled { Tone::Plain } else { Tone::Dim }, selected: enabled, cells: vec![] }
}

/// The rows as the kit draws them: the font's stand-ins for the marks it lacks, and a long cell-less row wrapped
/// onto the rows under it (each keeping its act) rather than cut.
fn fit_rows(font: &Font, rows: Vec<Row>, acts: Vec<Act>) -> (Vec<Row>, Vec<Act>) {
    let mut out = (Vec::new(), Vec::new());
    for (mut r, a) in rows.into_iter().zip(acts) {
        r.label = crate::badge::bitmap_text(&r.label).replace('\u{b7}', "-");
        for c in &mut r.cells {
            if let Cell::Text(t) | Cell::Step(t) | Cell::Button { label: t, .. } = c {
                *t = crate::badge::bitmap_text(t);
            }
        }
        // two presses in a row would read as one lit band: a blank row parts them
        let pressed = |r: &Row| r.selected && r.cells.is_empty();
        if pressed(&r) && out.0.last().is_some_and(pressed) {
            out.0.push(Row::default());
            out.1.push(Act::None);
        }
        let indent = if r.tone == Tone::Title { 0.0 } else { 4.0 };
        let lines = if r.cells.is_empty() && !r.selected {
            wrap_text(&font.fnt, &r.label, 236.0 - indent - 4.0)
        } else {
            vec![]
        };
        if lines.len() > 1 {
            for l in lines {
                out.0.push(Row { label: l, ..r.clone() });
                out.1.push(a.clone());
            }
        } else {
            out.0.push(r);
            out.1.push(a);
        }
    }
    out
}

fn card_rows(c: &Card, push: &mut impl FnMut(Row, Act)) {
    let hidden = c.note.as_ref().is_some_and(|n| n.hidden);
    let cells = if c.is_new { vec![Cell::Text("new".into())] } else { vec![] };
    let mut row = Row::plain(c.subject.clone(), cells);
    if hidden {
        row.tone = Tone::Dim;
    }
    push(row, Act::Open(Box::new(c.clone())));
    for l in snippet_of(&c.body, 2).split('\n').filter(|l| !l.is_empty()) {
        push(Row::note(l.to_string()), Act::Open(Box::new(c.clone())));
    }
    let from = c.from.as_ref().map_or_else(|| c.seal.words().to_string(), |f| format!("- {f}"));
    push(Row { label: from, tone: Tone::Dim, ..Row::default() }, Act::Open(Box::new(c.clone())));
}

fn section(label: &str, count: Option<usize>) -> Row {
    Row::title(match count {
        Some(n) => format!("{label} ({n})"),
        None => label.into(),
    })
}

fn board_rows(s: &dyn NoticeState, push: &mut impl FnMut(Row, Act)) {
    let read = s.board();
    let (news, notes) = notice_cards(&read);
    if !news.is_empty() {
        push(section(words::NEWS, None), Act::None);
        for c in &news {
            card_rows(c, push);
        }
    }
    let lines = s.questlines();
    if !lines.is_empty() {
        push(section(words::HELP_WANTED, Some(lines.len())), Act::None);
        for c in &lines {
            card_rows(&Card { line: true, ..c.clone() }, push);
        }
    }
    let state = s.notes_read();
    push(section(words::NOTES, read.notes.as_ref().map(|n| n.len())), Act::None);
    match state {
        NotesRead::Closed => push(Row::note(words::CLOSED), Act::None),
        NotesRead::Slow if read.notes.is_none() => push(Row::note(words::SLOW), Act::None),
        _ if read.notes.is_some() && notes.is_empty() => {
            let pin = if s.me().can_pin { " Pin the first." } else { "" };
            push(Row::note(format!("{}{pin}", words::NO_NOTES)), Act::None);
        }
        _ => {}
    }
    for c in &notes {
        card_rows(c, push);
    }
}

fn guild_rows(s: &dyn NoticeState, push: &mut impl FnMut(Row, Act)) {
    match s.guild_board() {
        Some(Ok(b)) => {
            push(Row::title(format!("<{}> {} - members only", b.tag, b.name)), Act::None);
            if b.notes.is_empty() {
                push(Row::note(GuildBoardEmpty::None(b.name.clone()).words()), Act::None);
            }
            for c in &b.notes {
                card_rows(c, push);
            }
        }
        Some(Err(why)) => {
            push(Row::title("Your guild"), Act::None);
            if matches!(why, GuildBoardEmpty::Slow) {
                push(Row::note(why.words()), Act::None);
                push(press("Try again", true), Act::Intent(NoticeIntent::Retry));
            } else {
                push(Row::note(why.words()), Act::None);
            }
        }
        None => {
            push(Row::title("Your guild"), Act::None);
            push(Row::note("Reading your guild's board..."), Act::None);
        }
    }
    if s.guild_only().is_some() {
        return;
    }
    push(Row::title(format!("Recruiting in {}", s.town())), Act::None);
    let posters = s.posters();
    if posters.is_empty() {
        push(Row::note(words::NO_RECRUITS), Act::None);
    }
    for p in posters {
        push(Row::plain(format!("<{}> {}", p.tag, p.name), vec![]), Act::Open(Box::new(p.card.clone())));
        push(Row::note(p.card.subject.clone()), Act::Open(Box::new(p.card.clone())));
        let from = p.card.from.clone().unwrap_or_default();
        push(
            Row { label: format!("- {from}"), tone: Tone::Dim, ..Row::default() },
            Act::Open(Box::new(p.card.clone())),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_cards() {
        assert_eq!(time_left_text(100.0 + 2.5 * 86_400.0, 100.0), "2 days left");
        assert_eq!(time_left_text(100.0 + 3600.0, 100.0), "1 hour left");
        assert_eq!(time_left_text(0.0, 100.0), "under an hour left");
        assert_eq!(snippet_of("a\n\n b\nc\nd\ne", 4), "a\n b\nc\nd");
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(grouped(12), "12");
        let b = BoardRead {
            town: "Daggerfall".into(),
            rumour: vec![" The king is ill. ".into(), "".into()],
            bounty_line: true,
            gate: Some(("Gate".into(), "A gate stands.".into())),
            notices: vec![Card { key: "notice:1".into(), ..Card::default() }],
            notes: Some(vec![Card { key: "note:1".into(), seal: Seal::Player, ..Card::default() }]),
            ..BoardRead::default()
        };
        let (news, notes) = notice_cards(&b);
        let keys: Vec<&str> = news.iter().map(|c| c.key.as_str()).collect();
        assert_eq!(keys, ["rumour", "bounty", "gate", "notice:1"]);
        assert_eq!(news[0].subject, "News of Daggerfall");
        assert_eq!(news[0].body, "The king is ill.");
        assert!(news[3].notice && news[3].seal == Seal::Server);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn writ_words() {
        let mut w = Writ {
            kind: "court".into(),
            qty: 12,
            goods: "iron ingots".into(),
            pay: 1500,
            renown: 20,
            state: "open".into(),
            ..Writ::default()
        };
        assert_eq!(writ_need_text(&w, "Daggerfall"), "The Court of Daggerfall needs 12 iron ingots");
        assert_eq!(writ_pay_text(&w), "Pays 1,500 silver, 20 Renown");
        w.kind = "member".into();
        w.poster = Some("Fighters Guild".into());
        w.earns_merit = true;
        assert_eq!(writ_kind_text(&w.kind), "Your chapter writ");
        assert_eq!(writ_pay_text(&w), "Pays 1,500 silver, 20 Renown, standing and Merit with the Fighters Guild");
        w.kind = "hall".into();
        assert_eq!(writ_need_text(&w, "Wayrest"), "Wanted: 12 iron ingots, for the Fighters Guild in Wayrest");
    }
}
