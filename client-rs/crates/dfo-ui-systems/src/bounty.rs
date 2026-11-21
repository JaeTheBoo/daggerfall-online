//! The bounty board and the payday notice (`src/ui/bounty/bountyWindow.js`), the hunter's rank in words
//! (`src/ui/bounty/huntRank.js`) and the map's bounty and revenant circles (`src/ui/bounty/bountyMapMark.js`), on the page kit.
//!
//! The board's rail lists the week's named mark and the town's notices; the page shows the one picked: the notice, who
//! pinned it, the map line, the purse and the piece, then Take, Give up (pressed twice) and Share with party, and
//! under it every bounty the hunter holds. The postings, the purse and the piece are the bounty host's: the window
//! reads them through [`BountyState`] and answers [`BountyRequest`]s; the host's answer comes back through
//! [`BountyBoard::taken`] and [`BountyBoard::shared`].

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::questlines::{act_row, fold_view, para, TEXT_W_FULL};

/// `BOUNTY_ACTIVE_MAX` (`src/systems/bounty/bountyBoard.js`) and the board's repaint beat.
pub const BOUNTY_ACTIVE_MAX: usize = 4;
pub const BOUNTY_REPAINT_MS: f64 = 5000.0;
/// `LANDED_LINE`: the card a take stayed on asks a pick before it offers a press.
pub const LANDED_LINE: &str = "Taken. Pick it on the left to share it or give it up.";

/// `bountyTimeText(minutes)`: "2h 05m", "45m".
pub fn bounty_time_text(minutes: f64) -> String {
    let m = minutes.ceil().max(0.0) as i64;
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

/// The piece a posting pays: its condition (1, 0.75 or 0.5) and whether it may be Magic.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ItemRule {
    pub condition: f64,
    pub magic: bool,
}

/// `itemHint`.
pub fn item_hint(r: ItemRule) -> String {
    let cond = if r.condition >= 1.0 {
        "in full condition"
    } else if r.condition >= 0.75 {
        "lightly worn (75% condition)"
    } else {
        "well worn (50% condition)"
    };
    if r.magic {
        format!("a weapon or armor piece {cond}, Common or Magic")
    } else {
        format!("a Common weapon or armor piece, {cond}")
    }
}

/// Where the hunter stands with a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeState {
    #[default]
    Open,
    Held,
    Paid,
    Full,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Posting {
    pub id: String,
    pub slot_key: String,
    pub title: String,
    pub tier: u32,
    pub tier_label: String,
    pub count: u32,
    pub foes: String,
    pub graveyard: bool,
    pub dungeon: bool,
    /// The way, in words ("north-east").
    pub far: String,
    pub gold: u32,
    pub story: String,
    pub poster: String,
    pub map_line: String,
    pub item: ItemRule,
    pub town: String,
}

/// A held bounty: its kills, minutes left, a mate's name when shared by one, and whether I shared it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    pub id: String,
    pub posting: Posting,
    pub killed: u32,
    pub left: f64,
    pub from: Option<String>,
    pub shared: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoticeRow {
    pub posting: Posting,
    pub state: NoticeState,
    pub held: Option<Held>,
    pub mates: Vec<String>,
}

/// `stateWord`.
pub fn state_word(r: &NoticeRow) -> String {
    match r.state {
        NoticeState::Held => format!("{}/{} slain", r.held.as_ref().map_or(0, |h| h.killed), r.posting.count),
        NoticeState::Paid => "Claimed".into(),
        NoticeState::Full => "Hands full".into(),
        NoticeState::Open => r.mates.first().map_or_else(|| "Open".into(), |m| format!("{m} is hunting")),
    }
}

/// `markStateWord`.
pub fn mark_state_word(state: NoticeState) -> &'static str {
    match state {
        NoticeState::Held => "Hunting",
        NoticeState::Paid => "Slain",
        _ => "Open",
    }
}

/// `nextOpenNotice`: the next open notice below `from`, round to the top, or `from` itself.
pub fn next_open_notice(states: &[NoticeState], from: usize) -> usize {
    (1..states.len()).map(|k| (from + k) % states.len()).find(|&i| states[i] == NoticeState::Open).unwrap_or(from)
}

// ---- the hunter's rank (src/ui/bounty/huntRank.js) ----

/// `HUNT_RUNGS` (`src/net/huntLaw.js`): each rung's id and the clears it starts at.
pub const HUNT_RUNGS: [(&str, u32); 6] =
    [("unblooded", 0), ("tracker", 5), ("hunter", 15), ("stalker", 40), ("slayer", 100), ("huntmaster", 250)];

/// `rungName`.
pub fn rung_name(id: &str) -> String {
    match id {
        "unblooded" => "Unblooded",
        "tracker" => "Tracker",
        "hunter" => "Hunter",
        "stalker" => "Stalker",
        "slayer" => "Slayer",
        "huntmaster" => "Huntmaster",
        other => return other.into(),
    }
    .into()
}

/// The bounty host's `boardRank`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rank {
    pub closed: bool,
    pub reading: bool,
    pub rung: String,
    pub clears: u32,
    pub region: Option<u32>,
    /// The next rung's id and clears.
    pub next: Option<(String, u32)>,
    /// The current rung's start.
    pub from: u32,
    pub waiting: u32,
}

pub const HUNT_NEED_ACCOUNT: &str = "Only a registered account keeps a hunter's rank.";

/// `rankWords`: `(head, region, next)`.
pub fn rank_words(rank: Option<&Rank>) -> (String, String, String) {
    match rank {
        Some(r) if r.closed => (HUNT_NEED_ACCOUNT.into(), String::new(), String::new()),
        Some(r) if !r.reading => (
            format!(
                "{} \u{b7} {}",
                rung_name(&r.rung),
                if r.clears == 1 { "1 bounty".to_string() } else { format!("{} bounties", r.clears) }
            ),
            r.region.map_or(String::new(), |n| format!("{n} in this region")),
            r.next.as_ref().map_or_else(|| "The top rung".into(), |(id, at)| format!("{} at {at}", rung_name(id))),
        ),
        _ => ("Reading your hunter's rank\u{2026}".into(), String::new(), String::new()),
    }
}

/// `rankShare`: how far to the next rung, 0..1 (1 at the top).
pub fn rank_share(r: &Rank) -> f64 {
    match &r.next {
        None => 1.0,
        Some((_, at)) => ((r.clears as f64 - r.from as f64) / (*at as f64 - r.from as f64).max(1.0)).clamp(0.0, 1.0),
    }
}

// ---- the map's circles (src/ui/bounty/bountyMapMark.js) ----

pub const BOUNTY_RING_RGB: [u8; 3] = [12, 12, 12];
pub const BOUNTY_LEGEND_TEXT: &str = "Bounty";
pub const BOUNTY_RING_R: f64 = 1.5;
pub const REVENANT_RING_RGB: [u8; 3] = [122, 10, 10];
pub const REVENANT_LEGEND_TEXT: &str = "Revenant lair";
pub const BOUNTY_MARKS_MAX: usize = 8;

/// A circle in map pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct MapMark {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
}

/// `readBountyMarks`: the host's marks checked (finite, a positive radius, touching the `w`x`h` map), the label cut to
/// 40 characters, `max` at most.
pub fn read_bounty_marks(list: &[MapMark], w: f64, h: f64, max: usize) -> Vec<MapMark> {
    list.iter()
        .filter(|m| [m.cx, m.cy, m.r].iter().all(|v| v.is_finite()) && m.r > 0.0)
        .filter(|m| !(m.cx + m.r < 0.0 || m.cy + m.r < 0.0 || m.cx - m.r > w || m.cy - m.r > h))
        .take(max)
        .map(|m| MapMark { label: m.label.chars().take(40).collect(), ..m.clone() })
        .collect()
}

// ---- the board ----

/// The week's named mark (HUNTERS-MARK).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarkNotice {
    pub posting: Posting,
    pub state: NoticeState,
    /// Its traits, by name (`BOSS_TRAIT_WORDS`).
    pub traits: Vec<String>,
}

pub trait BountyState {
    fn town(&self) -> String;
    fn rows(&self) -> Vec<NoticeRow>;
    fn held(&self) -> Vec<Held>;
    /// Minutes to the next notices.
    fn next_day_in(&self) -> f64;
    fn in_party(&self) -> bool;
    /// `None` offline.
    fn rank(&self) -> Option<Rank> {
        None
    }
    fn mark(&self) -> Option<MarkNotice> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BountyRequest {
    None,
    Pick,
    Take(String),
    Drop(String),
    Share(String),
    TakeMark(String),
    DropMark(String),
    Close,
}

/// What the board picked: the mark, or a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picked {
    Mark,
    Notice(usize),
}

impl Default for Picked {
    fn default() -> Self {
        Picked::Notice(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    Take,
    Drop,
    Share,
}

#[derive(Debug, Default)]
pub struct BountyBoard {
    pub picked: Picked,
    /// The line under the title: the last act's answer, and whether it went well.
    word: Option<(bool, String)>,
    armed: Option<String>,
    landed: Option<String>,
    page: Page,
}

fn join_names(names: &[String]) -> String {
    names.join(", ")
}

impl BountyBoard {
    /// The list rows at the page's top: the mark first, then each notice, as "title - state"; the picked one lit.
    fn list(&self, mark: &Option<MarkNotice>, rows: &[NoticeRow]) -> Vec<Row> {
        let at = match self.picked {
            Picked::Mark => 0,
            Picked::Notice(i) => i + mark.is_some() as usize,
        };
        mark.iter()
            .map(|m| format!("{} - {}", m.posting.title, mark_state_word(m.state)))
            .chain(rows.iter().map(|r| format!("{} - {}", r.posting.title, state_word(r))))
            .enumerate()
            .map(|(i, label)| Row { label, selected: i == at, ..Row::default() })
            .collect()
    }

    /// The page, the list's length, and which row presses which act.
    fn view(&mut self, s: &dyn BountyState, font: &Font) -> (PageView, usize, Vec<(usize, Act)>) {
        let w = TEXT_W_FULL;
        let (rows_in, held, mark) = (s.rows(), s.held(), s.mark());
        if self.picked == Picked::Mark && mark.is_none() {
            self.picked = Picked::Notice(0);
        }
        let mut rows = self.list(&mark, &rows_in);
        let n_list = rows.len();
        rows.push(Row::note(format!(
            "New notices in {} \u{b7} {} of {BOUNTY_ACTIVE_MAX} bounties held",
            bounty_time_text(s.next_day_in()),
            held.len()
        )));
        if let Some(r) = s.rank() {
            let (head, region, next) = rank_words(Some(&r));
            rows.push(Row::plain(head, vec![]));
            if !region.is_empty() {
                rows.push(Row::note(region));
            }
            if !r.reading && !r.closed {
                let pct = (rank_share(&r) * 100.0).round();
                rows.push(Row::plain(next, vec![Cell::Text(format!("{pct}%"))]));
                if r.waiting > 0 {
                    rows.push(Row::note(format!("{} still to count", r.waiting)));
                }
            }
        }
        if let Some((ok, text)) = &self.word {
            rows.extend(para(font, text, if *ok { Tone::Good } else { Tone::Bad }, w));
        }
        let mut acts = Vec::new();
        let mut act = |rows: &mut Vec<Row>, label: &str, a: Act| {
            acts.push((rows.len(), a));
            rows.push(act_row(label, true));
        };
        match (self.picked, &mark) {
            (Picked::Mark, Some(mk)) => {
                let p = &mk.posting;
                rows.push(Row::title(&p.title));
                rows.push(Row::note(format!(
                    "Named beast \u{b7} Tier {} \u{b7} {} gold \u{b7} a trophy \u{b7} {}",
                    p.tier,
                    p.gold,
                    mark_state_word(mk.state)
                )));
                rows.extend(para(font, &p.tier_label, Tone::Note, w));
                rows.extend(para(font, &p.story, Tone::Plain, w));
                if !mk.traits.is_empty() {
                    rows.extend(para(font, &format!("Its traits: {}.", join_names(&mk.traits)), Tone::Plain, w));
                }
                rows.extend(para(font, &format!("- posted by {}", p.poster), Tone::Note, w));
                rows.extend(para(font, &p.map_line, Tone::Good, w));
                rows.push(Row::title("Reward"));
                rows.push(Row::plain(format!("{} gold pieces", p.gold), vec![]));
                rows.extend(para(font, "a mounted trophy of the beast, to hang in your home", Tone::Note, w));
                match mk.state {
                    NoticeState::Open => act(&mut rows, "Take bounty", Act::Take),
                    NoticeState::Held => {
                        let armed = self.armed.as_deref() == Some(p.id.as_str());
                        act(&mut rows, if armed { "Click again to give up" } else { "Give up" }, Act::Drop)
                    }
                    _ => rows.extend(para(
                        font,
                        "You have slain this week's named beast. A new one is posted at the Turning.",
                        Tone::Note,
                        w,
                    )),
                }
            }
            _ => {
                let i = match self.picked {
                    Picked::Notice(i) => i,
                    Picked::Mark => 0,
                };
                if rows_in.is_empty() {
                    rows.push(Row::note("No bounties are posted here today."));
                }
                if let Some(r) = rows_in.get(i).or(rows_in.first()) {
                    let p = &r.posting;
                    let place = if p.graveyard {
                        "graveyard".to_string()
                    } else if p.dungeon {
                        "dungeon".to_string()
                    } else {
                        p.far.clone()
                    };
                    // The state word stands in the list row above.
                    rows.push(Row::title(&p.title));
                    rows.push(Row::note(format!(
                        "Tier {} \u{b7} {} {} \u{b7} {place} \u{b7} {} gold",
                        p.tier, p.count, p.foes, p.gold
                    )));
                    rows.extend(para(font, &p.tier_label, Tone::Note, w));
                    rows.extend(para(font, &p.story, Tone::Plain, w));
                    rows.extend(para(font, &format!("- posted by {}", p.poster), Tone::Note, w));
                    rows.extend(para(font, &p.map_line, Tone::Good, w));
                    rows.push(Row::title("Reward"));
                    rows.push(Row::plain(format!("{} gold pieces", p.gold), vec![]));
                    rows.extend(para(font, &item_hint(p.item), Tone::Note, w));
                    if let Some(h) = &r.held {
                        rows.push(Row::plain(
                            format!("{} of {} slain \u{b7} {} left", h.killed, p.count, bounty_time_text(h.left)),
                            vec![],
                        ));
                    }
                    if !r.mates.is_empty() && r.state != NoticeState::Held {
                        let verb = if r.mates.len() > 1 { "are" } else { "is" };
                        let line =
                            format!("{} {verb} already on this hunt. Take it to join them.", join_names(&r.mates));
                        rows.extend(para(font, &line, Tone::Good, w));
                    }
                    match r.state {
                        NoticeState::Open => {
                            act(&mut rows, if r.mates.is_empty() { "Take bounty" } else { "Join the hunt" }, Act::Take)
                        }
                        NoticeState::Held if self.landed.as_deref() == Some(p.slot_key.as_str()) => {
                            rows.extend(para(font, LANDED_LINE, Tone::Note, w))
                        }
                        NoticeState::Held => {
                            let id = held_id(&held, p);
                            let armed = self.armed.as_deref() == Some(id.as_str());
                            act(&mut rows, if armed { "Click again to give up" } else { "Give up" }, Act::Drop);
                            if s.in_party() && !r.held.as_ref().is_some_and(|h| h.shared) {
                                act(&mut rows, "Share with party", Act::Share);
                            }
                        }
                        NoticeState::Paid => {
                            rows.extend(para(font, "You have already claimed this bounty today.", Tone::Note, w))
                        }
                        NoticeState::Full => rows.extend(para(
                            font,
                            &format!("You can hold no more than {BOUNTY_ACTIVE_MAX} bounties at once."),
                            Tone::Note,
                            w,
                        )),
                    }
                }
            }
        }
        if !held.is_empty() {
            rows.push(Row::title("Your bounties"));
            for h in &held {
                rows.push(Row::plain(
                    format!("{} \u{b7} {} \u{b7} Tier {}", h.posting.title, h.posting.town, h.posting.tier),
                    vec![],
                ));
                let from = h.from.as_ref().map_or(String::new(), |f| format!(" \u{b7} from {f}"));
                rows.push(Row::note(format!(
                    "{}/{} slain \u{b7} {} left{from}",
                    h.killed,
                    h.posting.count,
                    bounty_time_text(h.left)
                )));
            }
        }
        let title = format!("Bounty Board of {}", s.town());
        (PageView { title, rows, ..PageView::default() }, n_list, acts)
    }

    fn pick(&mut self, p: Picked) -> BountyRequest {
        self.picked = p;
        self.word = None;
        self.armed = None;
        self.landed = None;
        self.page = Page::default();
        BountyRequest::Pick
    }

    fn press(&mut self, s: &dyn BountyState, a: Act) -> BountyRequest {
        let mark = s.mark();
        if let (Picked::Mark, Some(mk)) = (self.picked, &mark) {
            let id = mk.posting.id.clone();
            return match a {
                Act::Take => {
                    self.armed = None;
                    BountyRequest::TakeMark(id)
                }
                Act::Drop if self.armed.as_deref() != Some(id.as_str()) => {
                    self.armed = Some(id);
                    BountyRequest::None
                }
                Act::Drop => {
                    self.armed = None;
                    self.word = Some((false, format!("You gave up the hunt for {}.", mk.posting.title)));
                    BountyRequest::DropMark(id)
                }
                Act::Share => BountyRequest::None,
            };
        }
        let rows = s.rows();
        let Picked::Notice(i) = self.picked else { return BountyRequest::None };
        let Some(r) = rows.get(i).or(rows.first()) else { return BountyRequest::None };
        let held_id = held_id(&s.held(), &r.posting);
        match a {
            Act::Take => BountyRequest::Take(r.posting.id.clone()),
            Act::Drop if self.armed.as_deref() != Some(held_id.as_str()) => {
                self.armed = Some(held_id);
                BountyRequest::None
            }
            Act::Drop => {
                self.armed = None;
                self.word = Some((false, format!("You gave up the hunt for the {}.", r.posting.foes)));
                BountyRequest::Drop(held_id)
            }
            Act::Share => BountyRequest::Share(held_id),
        }
    }

    /// The host's answer to a Take: the line, and on a take the card moves on to the next open notice (or stays,
    /// landed, when none is open). `rows` the board's notices after the take.
    pub fn taken(&mut self, s: &dyn BountyState, ok: bool, refusal: Option<String>) {
        self.armed = None;
        if self.picked == Picked::Mark {
            let title = s.mark().map(|m| m.posting.title).unwrap_or_default();
            self.word = Some(if ok {
                (true, format!("Taken: {title}. Look for the black circle on your map."))
            } else {
                (false, refusal.unwrap_or_else(|| "You cannot take that.".into()))
            });
            return;
        }
        let rows = s.rows();
        let Picked::Notice(at) = self.picked else { return };
        let Some(p) = rows.get(at).map(|r| r.posting.clone()) else { return };
        if !ok {
            self.word = Some((false, refusal.unwrap_or_else(|| "You cannot take that.".into())));
            return;
        }
        self.word = Some((true, format!("Taken: {}. Look for the black circle on your map.", p.title)));
        let states: Vec<NoticeState> = rows.iter().map(|r| r.state).collect();
        let next = next_open_notice(&states, at);
        self.landed = (next == at).then(|| p.slot_key.clone());
        self.picked = Picked::Notice(next);
    }

    /// The host's answer to a Share: the mates the bounty's tier shuts out, `(name, level, too low)`.
    pub fn shared(&mut self, shut: &[(String, u32, bool)]) {
        let lines: Vec<String> = shut
            .iter()
            .map(|(n, lv, low)| {
                format!("{n} (level {lv}) is too {} level to take it but can help", if *low { "low" } else { "high" })
            })
            .collect();
        self.word = Some(if lines.is_empty() {
            (true, "Shared with your party.".into())
        } else {
            (false, format!("Shared. {}.", lines.join("; ")))
        });
    }

    pub fn click(&mut self, s: &dyn BountyState, font: &Font, vx: f64, vy: f64) -> BountyRequest {
        let (v, n_list, acts) = self.view(s, font);
        let has_mark = s.mark().is_some();
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) => BountyRequest::Close,
            Some(PageHit::Row(0)) if has_mark => self.pick(Picked::Mark),
            Some(PageHit::Row(r)) if r < n_list => self.pick(Picked::Notice(r - has_mark as usize)),
            Some(PageHit::Row(row) | PageHit::Cell { row, .. }) => match acts.iter().find(|(r, _)| *r == row) {
                Some((_, a)) => self.press(s, *a),
                None => BountyRequest::None,
            },
            _ => BountyRequest::None,
        }
    }

    /// Escape (the overlay's back) closes; Up and Down walk the rail; the page keys scroll.
    pub fn key_down(&mut self, s: &dyn BountyState, font: &Font, code: &str) -> BountyRequest {
        let n = s.rows().len() + s.mark().is_some() as usize;
        let has_mark = s.mark().is_some() as usize;
        let tab = match self.picked {
            Picked::Mark => 0,
            Picked::Notice(i) => i + has_mark,
        };
        let to = |t: usize| if has_mark == 1 && t == 0 { Picked::Mark } else { Picked::Notice(t - has_mark) };
        match code {
            "Escape" => BountyRequest::Close,
            "ArrowUp" if n > 0 => self.pick(to((tab + n - 1) % n)),
            "ArrowDown" if n > 0 => self.pick(to((tab + 1) % n)),
            _ => {
                let (v, _, _) = self.view(s, font);
                self.page.key(&v, code);
                BountyRequest::None
            }
        }
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn BountyState, width: f64, height: f64, font: &Font) {
        let (v, _, _) = self.view(s, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

fn held_id(held: &[Held], p: &Posting) -> String {
    held.iter().find(|h| h.posting.slot_key == p.slot_key).map_or_else(|| p.id.clone(), |h| h.id.clone())
}

/// The payday notice: `bountyHost`'s `{ title, heading, story, byMate, reward }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PaydayNotice {
    pub title: String,
    pub heading: String,
    pub story: String,
    pub by_mate: Option<String>,
    pub gold: u32,
    pub item: String,
    pub tier: String,
    pub condition: String,
}

/// `mountBountyNotice`: the story, then the reward in plain words and one press to take it. Any press of Take, Enter
/// or Escape answers `true` (closed).
#[derive(Debug, Default)]
pub struct PaydayWindow {
    page: Page,
}

impl PaydayWindow {
    fn view(n: &PaydayNotice, font: &Font) -> PageView {
        let w = crate::questlines::TEXT_W_FULL;
        let mut rows = vec![Row::note(&n.heading)];
        if let Some(m) = &n.by_mate {
            rows.extend(para(font, &format!("{m} struck the last blow for your party."), Tone::Good, w));
        }
        rows.extend(para(font, &n.story, Tone::Plain, w));
        rows.push(Row::title("You received"));
        rows.push(Row::plain(format!("+{}", n.gold), vec![]));
        rows.push(Row { label: format!("+{}", n.item), tone: Tone::Good, ..Row::default() });
        let hint: Vec<&str> = [n.tier.as_str(), n.condition.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
        rows.push(Row::note(hint.join(" \u{b7} ")));
        rows.push(act_row("Take the reward", true));
        PageView { title: n.title.clone(), rows, ..PageView::default() }
    }

    pub fn click(&mut self, n: &PaydayNotice, font: &Font, vx: f64, vy: f64) -> bool {
        let v = Self::view(n, font);
        let take = v.rows.len() - 1;
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) => true,
            Some(PageHit::Row(r)) => r == take,
            _ => false,
        }
    }

    pub fn key_down(&mut self, code: &str) -> bool {
        matches!(code, "Escape" | "Enter" | "NumpadEnter" | "Space")
    }

    pub fn draw(&mut self, out: &mut Quads, n: &PaydayNotice, width: f64, height: f64, font: &Font) {
        let v = Self::view(n, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(bounty_time_text(125.0), "2h 05m");
        assert_eq!(bounty_time_text(44.2), "45m");
        assert_eq!(
            item_hint(ItemRule { condition: 0.75, magic: true }),
            "a weapon or armor piece lightly worn (75% condition), Common or Magic"
        );
        assert_eq!(
            item_hint(ItemRule { condition: 0.5, magic: false }),
            "a Common weapon or armor piece, well worn (50% condition)"
        );
        use NoticeState::*;
        assert_eq!(next_open_notice(&[Open, Held, Paid, Open], 3), 0);
        assert_eq!(next_open_notice(&[Held, Held], 1), 1);
        let r = Rank {
            rung: "stalker".into(),
            clears: 52,
            region: Some(7),
            next: Some(("slayer".into(), 100)),
            from: 40,
            ..Default::default()
        };
        let (h, reg, n) = rank_words(Some(&r));
        assert_eq!(
            (h.as_str(), reg.as_str(), n.as_str()),
            ("Stalker \u{b7} 52 bounties", "7 in this region", "Slayer at 100")
        );
        assert_eq!(rank_share(&r), 0.2);
        let marks = [
            MapMark { cx: 5.0, cy: 5.0, r: 1.5, label: "x".repeat(50) },
            MapMark { cx: f64::NAN, cy: 5.0, r: 1.5, label: String::new() },
            MapMark { cx: -3.0, cy: 5.0, r: 1.5, label: String::new() },
        ];
        let got = read_bounty_marks(&marks, 100.0, 100.0, BOUNTY_MARKS_MAX);
        assert_eq!((got.len(), got[0].label.len()), (1, 40));
    }
}
