//! The arena window (`src/ui/arena/arenaWindow.js`, its look `ARENA_WINDOW_CSS`): the header (crest pennant, title,
//! season, the status note, the fighter's name, title, banner, laurel, rating, rank, purses and record), six tabs and
//! their pages: BOUTS (the exhibition's two fighters and the bet panel, the players' bouts, the next ladder bout, a
//! challenge, a private session's members, results and join field), LADDER (the ten tiers and the picked tier's card),
//! TEAM (the season's split, the banners or the joined banner's roster), LEADERBOARDS (four boards as tables, the
//! Hall), RECORDS (the stats, titles, last bouts and wagers) and RULES.
//!
//! The model is `src/systems/arena/arenaBoard.js`'s (`deps.board()`), built by the rules crate from the arena's state and words; the
//! window draws it and answers presses as [`ArenaRequest`]s (`deps.act(kind, data)`). The window keeps its own page,
//! the tier and board picked, the bet panel's side and stake, and the typed session code.

use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

use crate::flow::{button_w, ellipsis, Flow};

pub const PAGES: [&str; 6] = ["bouts", "ladder", "team", "boards", "records", "rules"];
pub const BOARDS: [&str; 4] = ["pve", "fast", "pvp", "team"];

/// The window's own words (`ARENA_TEXT.window`), English by default.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaWords {
    pub title: String,
    pub tabs: [String; 6],
    pub close: String,
    pub vs: String,
    pub favourite: String,
    pub beaten: String,
    pub next_fight: String,
    pub laurel: String,
    pub place_wager: String,
    pub your_titles: String,
    pub no_titles: String,
    pub beast_tier: String,
    pub melee_tier: String,
    pub standing_head: String,
    pub your_points: String,
    pub your_wins: String,
    pub last_bouts: String,
    pub wagers_head: String,
    pub no_wagers: String,
    pub rank: String,
    pub name: String,
    pub priv_results: String,
    /// `tierState`: cleared, current, locked, waiting.
    pub tier_state: [String; 4],
    /// `ARENA_TEXT.teams`: the Red's and the Blue's names and short names.
    pub team_name: [String; 2],
    pub team_short: [String; 2],
}

impl Default for ArenaWords {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        ArenaWords {
            title: s("The Arena of Daggerfall"),
            team_name: ["The Red Banner", "The Blue Banner"].map(s),
            team_short: ["Red", "Blue"].map(s),
            tabs: ["Bouts", "Ladder", "Team", "Leaderboards", "Records", "Rules"].map(s),
            close: s("Close"),
            vs: s("vs"),
            favourite: s("Favourite"),
            beaten: s("Beaten"),
            next_fight: s("Next"),
            laurel: s("Laurel"),
            place_wager: s("Place bet"),
            your_titles: s("Your titles"),
            no_titles: s("No titles yet."),
            beast_tier: s("Beast fights. The crowd thinks them unfair."),
            melee_tier: s("Grand Melees. Every fighter for themselves."),
            standing_head: s("This season"),
            your_points: s("Your points"),
            your_wins: s("Ladder wins"),
            last_bouts: s("Last bouts"),
            wagers_head: s("Your bets"),
            no_wagers: s("No bets placed."),
            rank: s("Rank"),
            name: s("Fighter"),
            priv_results: s("Results"),
            tier_state: ["Cleared", "You are here", "Locked", "Not loaded"].map(s),
        }
    }
}

impl ArenaWords {
    /// A banner's (name, short name); none for no banner.
    pub fn team(&self, b: Banner) -> Option<(&str, &str)> {
        let i = match b {
            Banner::Red => 0,
            Banner::Blue => 1,
            Banner::None => return None,
        };
        Some((&self.team_name[i], &self.team_short[i]))
    }

    pub fn gold(&self, n: i64) -> String {
        format!("{n} gold")
    }
    pub fn purses_won(&self, n: i64) -> String {
        format!("Purses won: {n} gold")
    }
    pub fn owed(&self, n: i64) -> String {
        format!("The bookmaker owes you {n} gold")
    }
    pub fn back(&self, name: &str) -> String {
        format!("Bet on {name}")
    }
    pub fn cleared(&self, n: u32, tier: &str) -> String {
        format!("Tier {n}, {tier}")
    }
    pub fn tier_purse(&self, bout: i64, champ: i64) -> String {
        format!("Purse: {bout} gold a bout, {champ} for the champion")
    }
    pub fn title_given(&self, t: &str) -> String {
        format!("Beat the champion to earn the title {t}.")
    }
    pub fn roster_head(&self, b: &str) -> String {
        format!("{b}: top ten")
    }
    pub fn points_word(&self, n: i64) -> String {
        format!("+{n} for the banner")
    }
    pub fn wager_on(&self, stake: i64, name: &str, odds: &str) -> String {
        format!("Bet {stake} gold on {name} at {odds}")
    }
}

/// A side's banner (`data-banner`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Banner {
    #[default]
    None,
    Red,
    Blue,
}

/// A press the model offers: its act, label, and why it is refused.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Act {
    pub act: String,
    pub label: String,
    pub why: Option<String>,
    /// The press's own data (`a.data`), as the act's arguments.
    pub data: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Header {
    pub season: String,
    pub name: String,
    pub title: Option<String>,
    pub banner: Banner,
    pub laurel: bool,
    pub rating: Option<String>,
    pub rank: Option<String>,
    pub champion: bool,
    pub purses: i64,
    pub record: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fighter {
    pub name: String,
    pub banner: Banner,
    pub billing: String,
    pub kind: String,
    pub record: String,
    pub odds: String,
    pub favourite: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveSide {
    pub name: String,
    pub banner: Banner,
    pub rating: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveBout {
    pub o: String,
    pub a: LiveSide,
    pub b: Option<LiveSide>,
    pub title: String,
    pub watching: String,
    pub acts: Vec<Act>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Member {
    pub name: String,
    pub banner: Banner,
    pub roles: Vec<String>,
    pub acts: Vec<Act>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct JoinField {
    pub field: String,
    pub hint: String,
    pub label: String,
    pub why: Option<String>,
}

/// A card of the bouts page; `kind` is exhibition, ladder, players, challenge or session.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoutCard {
    pub kind: String,
    pub title: String,
    pub state: String,
    pub hour: i64,
    pub tier: Option<String>,
    pub fighters: Vec<Fighter>,
    pub wager: Option<String>,
    pub stakes: Vec<i64>,
    pub opponents: Option<String>,
    pub live: Vec<LiveBout>,
    pub offer: Option<LiveSide>,
    pub code: Option<String>,
    pub lines: Vec<String>,
    pub acts: Vec<Act>,
    pub members: Vec<Member>,
    pub results: Vec<String>,
    pub join: Option<JoinField>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TierBout {
    pub label: String,
    pub opponents: String,
    pub won: bool,
    pub next: bool,
}

/// `state`: 0 cleared, 1 current, 2 locked, 3 waiting.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tier {
    pub n: u32,
    pub name: String,
    pub state: usize,
    pub won: u32,
    pub bouts: Vec<TierBout>,
    pub champion: TierBout,
    pub purse: i64,
    pub champ_purse: i64,
    pub title: String,
    pub beasts: bool,
    pub free: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ladder {
    pub tiers: Vec<Tier>,
    pub current: usize,
    pub titles: Vec<String>,
    pub waiting: bool,
    pub online: Option<String>,
}

/// A table row: rank, name, banner, home, the cells, `you`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub rank: u32,
    pub name: String,
    pub banner: Banner,
    pub home: Option<String>,
    pub cells: Vec<String>,
    pub you: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BannerCard {
    pub banner: Banner,
    pub name: String,
    pub motto: String,
    pub lore: String,
    pub laurel: bool,
    /// Its best three: name and points.
    pub best: Vec<(String, i64)>,
    pub cols: Vec<String>,
    pub rows: Vec<Row>,
    pub pinned: Option<Row>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Team {
    pub season: String,
    pub red: i64,
    pub blue: i64,
    pub red_share: f64,
    pub laurel: Banner,
    pub lines: Vec<String>,
    pub laurel_you: Option<String>,
    /// The joined banner's index in `banners`.
    pub joined: Option<usize>,
    pub banners: Vec<BannerCard>,
    pub given: i64,
    pub bouts_for: i64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    pub title: String,
    pub sub: String,
    pub champion: Option<String>,
    /// The lead columns (rank and name unless the board names its own).
    pub heads: Option<Vec<String>>,
    pub cols: Vec<String>,
    pub rows: Vec<Row>,
    pub pinned: Option<Row>,
    pub empty: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hall {
    pub title: String,
    pub sub: String,
    pub rows: Vec<(String, String, bool)>,
    pub empty: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecordBout {
    pub result: String,
    /// won, draw or lost.
    pub outcome: i8,
    pub opp: String,
    pub what: String,
    pub when: Option<String>,
    pub purse: i64,
    pub points: i64,
    pub replay: Option<Act>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Records {
    pub online: Option<String>,
    pub stats: Vec<(String, String)>,
    pub titles: Vec<String>,
    pub bouts: Vec<RecordBout>,
    pub empty: String,
    pub wagers: Vec<String>,
}

/// `deps.board()`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArenaModel {
    pub header: Header,
    pub bouts: Vec<BoutCard>,
    pub owed: i64,
    pub ladder: Ladder,
    pub team: Team,
    /// The four boards, in `BOARDS` order.
    pub boards: Vec<Board>,
    pub hall: Option<Hall>,
    pub records: Records,
    pub rules: Vec<(String, Vec<String>)>,
}

/// A press.
#[derive(Debug, Clone, PartialEq)]
pub enum ArenaRequest {
    /// `deps.act(kind, data)`.
    Act(String, Vec<String>),
    Exit,
}

impl ArenaRequest {
    pub fn ask(&self) -> Option<UiAsk> {
        match self {
            ArenaRequest::Act(kind, data) => {
                Some(UiAsk { screen: "arena".into(), verb: kind.clone(), args: data.clone() })
            }
            ArenaRequest::Exit => None,
        }
    }
}

/// What a hit does: the window's own state, or a request.
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Page(usize),
    Tier(usize),
    Board(usize),
    WagerToggle,
    Side(usize),
    Stake(i64),
    /// The bet panel's Place: hour, side and stake.
    Place(i64),
    Req(ArenaRequest),
}

// colours (ARENA_WINDOW_CSS)
/// The kit's press and tab heights (the frame kit's button, measured in the JS window).
const PRESS_H: f64 = 46.0;
const TAB_H: f64 = 44.0;
const BONE: &str = "#efe8d6";
const MUTE: &str = "#b9ab93";
const BRASS_HI: &str = "#f3cf86";
const BRASS: &str = "#c08a3e";
const TITLE: &str = "#efe0b8";
const LINE: &str = "#e6dccb";

fn ink(css: &str) -> dfo_ui_enhanced::kit::Ink {
    dfo_ui_enhanced::kit::Ink { color: c(css), shadow: Some(c("#050608")), outline: false }
}

fn banner_colours(b: Banner) -> (&'static str, &'static str, &'static str) {
    match b {
        Banner::Red => ("#f2a597", "#c23a2b", "#6e1a12"),
        Banner::Blue => ("#a9c8f2", "#3768b8", "#172f5c"),
        Banner::None => ("#8d8270", "#4a4237", "#4a4237"),
    }
}

/// `.aw-pennant`: a swallow-tailed flag, drawn as columns cut at the notch.
fn pennant(s: &mut Sheet<Hit>, r: Rect, b: Banner) {
    let (hi, mid, lo) = banner_colours(b);
    s.fill(r.shift(1.0, 1.0), c("#050608"));
    let cols = r.w.round() as usize;
    for i in 0..cols {
        let t = (i as f64 + 0.5) / r.w;
        // the tail's notch: full height at the edges, 74% at the middle
        let cut = 1.0 - 0.26 * (1.0 - (2.0 * t - 1.0).abs());
        let h = (r.h * cut).round();
        let x = r.x + i as f64;
        s.fill(Rect::new(x, r.y, 1.0, 2.0f64.min(h)), c(hi));
        s.fill(Rect::new(x, r.y + 2.0, 1.0, (h * 0.7 - 2.0).max(0.0)), c(mid));
        s.fill(Rect::new(x, r.y + h * 0.7, 1.0, (h * 0.3).max(0.0)), c(lo));
    }
}

/// The window's own state between draws.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArenaWindow {
    pub page: usize,
    pub tier: Option<usize>,
    pub board: usize,
    pub wager_open: bool,
    pub wager_side: Option<usize>,
    pub wager_stake: Option<i64>,
    pub code: String,
    /// The status line (`say`): ok and its words.
    pub note: Option<(bool, String)>,
    pub scroll: f64,
}

impl ArenaWindow {
    /// The window's box: `min(1040px, 96vw)` by `min(760px, 92vh)`, centred.
    pub fn frame(v: &View) -> Rect {
        let (w, h) = (1040f64.min(v.w * 0.96), 760f64.min(v.h * 0.92));
        Rect::new(((v.w - w) / 2.0).round(), ((v.h - h) / 2.0).round(), w, h)
    }

    /// A key: Escape leaves, 1-6 pick a page, the arrows step the tabs.
    pub fn key(&mut self, code: &str) -> Option<ArenaRequest> {
        match code {
            "Escape" => return Some(ArenaRequest::Exit),
            "ArrowLeft" => self.page = (self.page + PAGES.len() - 1) % PAGES.len(),
            "ArrowRight" => self.page = (self.page + 1) % PAGES.len(),
            _ => {
                let d =
                    code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()).filter(|d| (1..=6).contains(d))?;
                self.page = d - 1;
            }
        }
        self.wager_open = false;
        None
    }

    /// A press on what was last drawn; the window's own presses change its state and answer nothing.
    pub fn press(&mut self, hit: Hit) -> Option<ArenaRequest> {
        match hit {
            Hit::Page(p) => {
                self.page = p;
                self.wager_open = false;
            }
            Hit::Tier(t) => self.tier = Some(t),
            Hit::Board(b) => self.board = b,
            Hit::WagerToggle => {
                self.wager_open = !self.wager_open;
                self.wager_side = None;
                self.wager_stake = None;
            }
            Hit::Side(s) => self.wager_side = Some(s),
            Hit::Stake(s) => self.wager_stake = Some(s),
            Hit::Place(hour) => {
                let (side, stake) = (self.wager_side?, self.wager_stake?);
                self.wager_open = false;
                self.wager_side = None;
                self.wager_stake = None;
                return Some(ArenaRequest::Act(
                    "wager".into(),
                    vec![hour.to_string(), side.to_string(), stake.to_string()],
                ));
            }
            Hit::Req(r) => return Some(r),
        }
        None
    }

    /// The act's answer (`{ok, text}`) for the status line.
    pub fn answered(&mut self, ok: bool, text: &str) {
        self.note = (!text.is_empty()).then(|| (ok, text.to_string()));
    }

    /// Builds the window.
    pub fn sheet(&mut self, v: &View, m: &ArenaModel, w: &ArenaWords) -> Sheet<Hit> {
        let mut s = Sheet::new();
        s.fill(v.screen(), c("rgba(0,0,0,0.5)"));
        let win = Self::frame(v);
        s.boxed(win, Role::Window, Look::REST);
        s.fill(win.inset(2.0), c("rgba(14,12,11,0.97)"));
        // the header
        let mut f = Flow::new(&mut s, v, win.x + 2.0 + 16.0, win.w - 4.0 - 32.0, win.y + 2.0 + 12.0);
        let top = f.y;
        pennant(f.sheet, Rect::new(f.x, top + 4.0, 26.0, 38.0), m.header.banner);
        let close_w = button_w(v, Face::Small, &w.close, 14.0);
        let close = Rect::new(f.x + f.w - close_w, top, close_w, PRESS_H);
        f.sheet.button(v, close, &w.close, Role::Button, Look::REST, Hit::Req(ArenaRequest::Exit));
        let (x0, w0) = (f.x, f.w);
        f.x = x0 + 26.0 + 16.0;
        f.w = w0 - 26.0 - 16.0 - close_w - 16.0;
        f.line(&w.title.to_uppercase(), Face::Title, ink(TITLE), 24.0);
        f.gap(2.0);
        f.line(&m.header.season, Face::Small, ink(MUTE), 15.0);
        if let Some((ok, text)) = &self.note {
            f.gap(4.0);
            f.para(text, Face::Small, ink(if *ok { BRASS_HI } else { "#e59a8e" }), 15.0, 0.0);
        }
        f.x = x0;
        f.w = w0;
        f.y = f.y.max(top + 42.0) + 8.0;
        // the id row: padding-left 42, a rule above
        f.sheet.fill(Rect::new(f.x, f.y, f.w, 1.0), c("rgba(243,207,134,0.14)"));
        f.y += 8.0;
        self.id_row(&mut f, m, w);
        f.y += 10.0;
        let head_bottom = f.y;
        f.sheet.fill(Rect::new(win.x + 2.0, head_bottom, win.w - 4.0, 2.0), c("rgba(5,6,8,0.6)"));
        // the tabs
        let mut tx = win.x + 2.0 + 16.0;
        let ty = head_bottom + 2.0 + 8.0;
        for (i, label) in w.tabs.iter().enumerate() {
            let tw = button_w(v, Face::Small, &label.to_uppercase(), 14.0);
            let r = Rect::new(tx, ty, tw, TAB_H);
            let look = Look { on: i == self.page, ..v.look_at(r) };
            f.sheet.boxed(r, Role::Button, look); // a tab is the kit's button (`button('aw-tab')`)
            let col = if i == self.page { BRASS_HI } else { BONE };
            f.sheet.label(v, r, &label.to_uppercase(), Face::Small, ink(col));
            f.sheet.hit(r, Hit::Page(i));
            tx += tw + 4.0;
        }
        let tabs_bottom = ty + TAB_H - 2.0;
        f.sheet.fill(Rect::new(win.x + 2.0, tabs_bottom, win.w - 4.0, 2.0), c("rgba(5,6,8,0.6)"));
        // the body, scrolled inside its box
        let body = Rect::new(win.x + 2.0, tabs_bottom + 2.0, win.w - 4.0, win.bottom() - 2.0 - tabs_bottom - 2.0);
        let mut b: Sheet<Hit> = Sheet::new();
        let mut bf = Flow::new(&mut b, v, body.x + 16.0, body.w - 32.0, body.y + 14.0);
        match PAGES[self.page.min(5)] {
            "bouts" => self.bouts(&mut bf, m, w),
            "ladder" => self.ladder(&mut bf, m, w),
            "team" => team(&mut bf, m, w),
            "boards" => self.boards(&mut bf, m, w),
            "records" => records(&mut bf, m, w),
            _ => rules(&mut bf, m),
        }
        let content_h = bf.y + 18.0 - body.y;
        self.scroll = self.scroll.clamp(0.0, (content_h - body.h).max(0.0));
        let b = crate::flow::shift(b, 0.0, -self.scroll);
        s.clip(body);
        s.extend(b);
        s.unclip();
        s
    }

    fn id_row(&self, f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
        let h = &m.header;
        let v = f.v;
        let mut items: Vec<(String, &str, &str)> = vec![(h.name.clone(), "name", BONE)];
        if let Some(t) = &h.title {
            items.push((t.to_uppercase(), "chip", BRASS_HI));
        }
        if let Some((n, _)) = w.team(h.banner) {
            items.push((n.to_string(), "chip", banner_colours(h.banner).0));
        }
        if h.laurel {
            items.push((w.laurel.clone(), "chip", "#d9f0a8"));
        }
        if let Some(r) = &h.rating {
            items.push((r.clone(), "chip", BONE));
        }
        if let Some(r) = &h.rank {
            items.push((r.clone(), "chip", if h.champion { BRASS_HI } else { BONE }));
        }
        if h.purses > 0 {
            items.push((w.purses_won(h.purses), "chip", BONE));
        }
        let mut x = f.x + 42.0;
        let y = f.y;
        for (text, kind, col) in &items {
            if *kind == "name" {
                f.sheet.text(x, y + 1.0, text.clone(), Face::Body, ink(col), Align::Left);
                x += v.measure.width(Face::Body, text) + 8.0;
            } else {
                x += chip(f.sheet, v, x, y + 2.0, text, col) + 8.0;
            }
        }
        f.sheet.text(f.x + f.w, y + 3.0, h.record.clone(), Face::Small, ink(MUTE), Align::Right);
        f.y = y + 20.0;
    }

    fn bouts(&self, f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
        let v = f.v;
        // repeat(auto-fill, minmax(300px, 1fr)), 12px gaps; a row stands as tall as its tallest card
        let cols = ((f.w + 12.0) / 312.0).floor().max(1.0) as usize;
        let cw = ((f.w - 12.0 * (cols - 1) as f64) / cols as f64).floor();
        let (x0, w0) = (f.x, f.w);
        // `.k-exhibition { grid-column: 1 / -1 }`: an exhibition takes a whole row, the others fill rows around it
        let mut rows: Vec<Vec<&BoutCard>> = Vec::new();
        let mut open: Vec<&BoutCard> = Vec::new();
        for card in &m.bouts {
            if card.kind == "exhibition" {
                if !open.is_empty() {
                    rows.push(std::mem::take(&mut open));
                }
                rows.push(vec![card]);
            } else {
                open.push(card);
                if open.len() == cols {
                    rows.push(std::mem::take(&mut open));
                }
            }
        }
        if !open.is_empty() {
            rows.push(open);
        }
        for row in rows {
            let full = row.len() == 1 && row[0].kind == "exhibition";
            let cw = if full { w0 } else { cw };
            let top = f.y;
            let mut bottom = top;
            let mut boxes = Vec::new();
            for (i, card) in row.iter().enumerate() {
                let at = f.sheet.items.len();
                f.x = x0 + i as f64 * (cw + 12.0);
                f.w = cw;
                f.y = top;
                self.bout_card(f, card, w);
                bottom = bottom.max(f.y);
                boxes.push((at, f.x));
            }
            for (at, x) in boxes.into_iter().rev() {
                let r = Rect::new(x, top, cw, bottom - top);
                f.sheet.items.insert(at, dfo_ui_enhanced::sheet::Item::Box { r, role: Role::Panel, look: Look::REST });
            }
            f.x = x0;
            f.w = w0;
            f.y = bottom + 12.0;
        }
        if m.owed > 0 {
            let r = Rect::new(f.x, f.y, f.w, 27.0);
            f.sheet.fill(r, c("rgba(243,207,134,0.06)"));
            f.sheet.fill(Rect::new(r.x, r.y, 2.0, r.h), c(BRASS));
            f.sheet.text(
                r.x + 12.0,
                r.y + 6.0,
                format!("{}.", w.owed(m.owed)),
                Face::Small,
                ink(BRASS_HI),
                Align::Left,
            );
            f.y = r.bottom();
        } else {
            f.y -= 12.0;
        }
        let _ = v;
    }

    fn bout_card(&self, f: &mut Flow<'_, '_, Hit>, c0: &BoutCard, w: &ArenaWords) {
        let v = f.v;
        let (x0, w0) = (f.x, f.w);
        f.x += 2.0 + 14.0;
        f.w -= 4.0 + 28.0;
        f.y += 2.0 + 12.0;
        // the head: the title and its state chip
        let sw = chip_w(v, &c0.state);
        let title = ellipsis(v, Face::Body, &c0.title, f.w - sw - 10.0);
        f.sheet.text(f.x, f.y, title, Face::Body, ink(TITLE), Align::Left);
        chip(f.sheet, v, f.x + f.w - sw, f.y + 1.0, &c0.state, BRASS_HI);
        f.y += 20.0 + 8.0;
        if c0.kind == "exhibition" {
            if let Some(t) = &c0.tier {
                f.y -= 4.0;
                f.line(&t.to_uppercase(), Face::Small, ink(MUTE), 15.0);
                f.y += 8.0;
            }
            let vs_w = v.measure.width(Face::Small, &w.vs.to_uppercase()) + 6.0;
            let fw = ((f.w - vs_w - 20.0) / 2.0).floor();
            let top = f.y;
            let h = 10.0 + 18.0 + 3.0 + 14.0 + 3.0 + 14.0 + 4.0 + 18.0 + 10.0;
            for (i, ft) in c0.fighters.iter().take(2).enumerate() {
                let x = if i == 0 { f.x } else { f.x + fw + vs_w + 20.0 };
                fighter(f.sheet, v, Rect::new(x, top, fw, h), ft, w);
            }
            f.sheet.text(
                f.x + fw + 10.0,
                top + h / 2.0 - 7.0,
                w.vs.to_uppercase(),
                Face::Small,
                ink(BRASS_HI),
                Align::Left,
            );
            f.y = top + h;
            if let Some(l) = &c0.wager {
                f.y += 8.0;
                f.para(l, Face::Small, ink(BRASS_HI), 15.0, 0.0);
            }
        }
        if c0.kind == "ladder" {
            if let Some(o) = &c0.opponents {
                f.para(o, Face::Body, ink(BONE), 19.0, 0.0);
            }
        }
        if c0.kind == "players" {
            for b in &c0.live {
                f.y += 6.0;
                live_bout(f, b, w);
            }
        }
        if c0.kind == "challenge" {
            if let Some(o) = &c0.offer {
                pennant(f.sheet, Rect::new(f.x, f.y + 3.0, 9.0, 13.0), o.banner);
                f.sheet.text(f.x + 15.0, f.y, o.name.clone(), Face::Body, ink(BONE), Align::Left);
                if let Some(r) = o.rating {
                    let x = f.x + 15.0 + v.measure.width(Face::Body, &o.name) + 6.0;
                    chip(f.sheet, v, x, f.y + 1.0, &r.to_string(), BONE);
                }
                f.y += 20.0;
            }
        }
        if let (Some(code), true) = (&c0.code, c0.kind == "session") {
            f.line(code, Face::Title, ink(BRASS_HI), 26.0);
        }
        for l in &c0.lines {
            f.y += 6.0;
            f.para(l, Face::Small, ink(LINE), 19.0, 0.0);
        }
        if !c0.acts.is_empty() {
            f.y += 10.0;
            let acts: Vec<(Act, Hit, bool)> = c0
                .acts
                .iter()
                .map(|a| {
                    let hit = if a.act == "wager" {
                        Hit::WagerToggle
                    } else {
                        let data = if a.data.is_empty() { vec![c0.hour.to_string()] } else { a.data.clone() };
                        Hit::Req(ArenaRequest::Act(a.act.clone(), data))
                    };
                    let primary = matches!(a.act.as_str(), "fight" | "queue" | "accept" | "privHost" | "privGo");
                    (a.clone(), hit, primary || (a.act == "wager" && self.wager_open))
                })
                .collect();
            presses(f, &acts, c0.kind != "session");
        }
        if c0.kind == "session" {
            self.session(f, c0, w);
        }
        let wager_ok = c0.acts.iter().find(|a| a.act == "wager").is_some_and(|a| a.why.is_none());
        if c0.kind == "exhibition" && self.wager_open && wager_ok {
            self.wager_panel(f, c0, w);
        }
        f.y += 12.0 + 2.0;
        f.x = x0;
        f.w = w0;
    }

    fn session(&self, f: &mut Flow<'_, '_, Hit>, c0: &BoutCard, w: &ArenaWords) {
        let v = f.v;
        for mb in &c0.members {
            f.y += 6.0;
            let top = f.y;
            pennant(f.sheet, Rect::new(f.x + 8.0, top + 9.0, 9.0, 13.0), mb.banner);
            f.sheet.text(f.x + 23.0, top + 6.0, mb.name.clone(), Face::Body, ink(BONE), Align::Left);
            let mut x = f.x + 23.0 + v.measure.width(Face::Body, &mb.name) + 6.0;
            for r in &mb.roles {
                x += chip(f.sheet, v, x, top + 7.0, r, BRASS_HI) + 4.0;
            }
            f.y = top + 30.0;
            if !mb.acts.is_empty() {
                let acts: Vec<(Act, Hit, bool)> = mb
                    .acts
                    .iter()
                    .map(|a| (a.clone(), Hit::Req(ArenaRequest::Act(a.act.clone(), a.data.clone())), false))
                    .collect();
                presses(f, &acts, false);
            }
        }
        if !c0.results.is_empty() {
            f.y += 10.0;
            f.line(&w.priv_results.to_uppercase(), Face::Small, ink(MUTE), 15.0);
            for r in &c0.results {
                f.y += 6.0;
                f.para(r, Face::Small, ink(LINE), 19.0, 0.0);
            }
        }
        if let Some(j) = &c0.join {
            f.y += 10.0;
            f.line(&j.field, Face::Small, ink(MUTE), 15.0);
            let field = Rect::new(f.x, f.y + 2.0, (f.w * 0.5).min(220.0), PRESS_H);
            f.sheet.boxed(field, Role::Input, Look::disabled(j.why.is_some()));
            let (shown, col) = if self.code.is_empty() { (j.hint.as_str(), MUTE) } else { (self.code.as_str(), BONE) };
            f.sheet.text(field.x + 8.0, field.y + 6.0, shown.to_string(), Face::Body, ink(col), Align::Left);
            let a = Act {
                act: "privJoin".into(),
                label: j.label.clone(),
                why: j.why.clone(),
                data: vec![self.code.clone()],
            };
            let bw = button_w(v, Face::Small, &a.label, 14.0).max(96.0);
            let br = Rect::new(field.right() + 10.0, field.y, bw, PRESS_H);
            f.sheet.button(
                v,
                br,
                &a.label,
                Role::Button,
                Look::disabled(a.why.is_some()),
                Hit::Req(ArenaRequest::Act(a.act, a.data)),
            );
            f.y = field.bottom();
        }
    }

    fn wager_panel(&self, f: &mut Flow<'_, '_, Hit>, c0: &BoutCard, w: &ArenaWords) {
        let v = f.v;
        f.y += 10.0;
        let top = f.y;
        let at = f.sheet.items.len();
        f.x += 10.0;
        f.w -= 20.0;
        f.y += 10.0;
        let sides: Vec<(String, Hit, bool)> = c0
            .fighters
            .iter()
            .enumerate()
            .map(|(i, ft)| (format!("{} - {}", w.back(&ft.name), ft.odds), Hit::Side(i), self.wager_side == Some(i)))
            .collect();
        toggles(f, &sides);
        f.y += 8.0;
        let stakes: Vec<(String, Hit, bool)> =
            c0.stakes.iter().map(|&s| (w.gold(s), Hit::Stake(s), self.wager_stake == Some(s))).collect();
        toggles(f, &stakes);
        f.y += 8.0;
        let ready = match (self.wager_side, self.wager_stake) {
            (Some(i), Some(s)) => c0.fighters.get(i).map(|ft| w.wager_on(s, &ft.name, &ft.odds)),
            _ => None,
        };
        let label = ready.clone().unwrap_or_else(|| w.place_wager.clone());
        let r = Rect::new(f.x, f.y, button_w(v, Face::Small, &label, 14.0).max(96.0), PRESS_H);
        f.sheet.button(v, r, &label, Role::Primary, Look::disabled(ready.is_none()), Hit::Place(c0.hour));
        f.y = r.bottom() + 10.0;
        f.x -= 10.0;
        f.w += 20.0;
        let panel = Rect::new(f.x, top, f.w, f.y - top);
        f.sheet.items.insert(at, dfo_ui_enhanced::sheet::Item::Box { r: panel, role: Role::Well, look: Look::REST });
    }

    fn ladder(&mut self, f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
        let v = f.v;
        let l = &m.ladder;
        if l.tiers.is_empty() {
            return;
        }
        if self.tier.is_none_or(|t| t >= l.tiers.len()) {
            self.tier = Some(l.current.min(l.tiers.len() - 1));
        }
        let shown = self.tier.unwrap_or(0);
        // the list: a column, the tenth rank on top (`column-reverse`), 3px gaps
        let list_w = 300f64.min(f.w * 0.4);
        let top = f.y;
        let mut y = top;
        for (i, t) in l.tiers.iter().enumerate().rev() {
            let r = Rect::new(f.x, y, list_w, 30.0);
            if i == shown {
                f.sheet.fill(r, c("rgba(243,207,134,0.14)"));
            }
            f.sheet.text(r.x + 8.0, r.y + 7.0, t.n.to_string(), Face::Body, ink(MUTE), Align::Left);
            let state = &w.tier_state[t.state.min(3)];
            let state_w = v.measure.width(Face::Small, state);
            let name = ellipsis(v, Face::Body, &t.name, list_w - 8.0 - 26.0 - 8.0 - 60.0 - state_w);
            f.sheet.text(r.x + 8.0 + 26.0 + 8.0, r.y + 7.0, name, Face::Body, ink(BONE), Align::Left);
            let px = r.right() - 8.0 - state_w - 8.0 - 46.0;
            for k in 0..3u32 {
                let p = Rect::new(px + k as f64 * 11.0, r.y + 11.0, 8.0, 8.0);
                f.sheet.fill(p.grow(1.0), c("#050608"));
                f.sheet.fill(p, if k < t.won { c(BRASS_HI) } else { c("rgba(4,5,7,0.8)") });
            }
            let cr = Rect::new(px + 34.0, r.y + 10.0, 10.0, 10.0);
            f.sheet.fill(cr, if t.champion.won { c(BRASS_HI) } else { c("#5a5446") });
            f.sheet.text(r.right() - 8.0, r.y + 9.0, state.clone(), Face::Small, ink(MUTE), Align::Right);
            f.sheet.hit(r, Hit::Tier(i));
            y = r.bottom() + 3.0;
        }
        let list_bottom = y - 3.0;
        // the tier's card beside it
        let t = &l.tiers[shown];
        let (x0, w0) = (f.x, f.w);
        f.x = x0 + list_w + 12.0;
        f.w = w0 - list_w - 12.0;
        f.y = top;
        let at = f.sheet.items.len();
        let (cx0, cw0) = (f.x, f.w);
        f.x += 16.0;
        f.w -= 32.0;
        f.y += 14.0;
        let state = &w.tier_state[t.state.min(3)];
        let sw = chip_w(v, state);
        f.sheet.text(f.x, f.y, w.cleared(t.n, &t.name), Face::Body, ink(TITLE), Align::Left);
        chip(f.sheet, v, f.x + f.w - sw, f.y + 1.0, state, BRASS_HI);
        f.y += 28.0;
        for b in t.bouts.iter().chain(std::iter::once(&t.champion)) {
            let r = Rect::new(f.x, f.y, f.w, 26.0);
            if b.next {
                f.sheet.fill(r, c("rgba(243,207,134,0.1)"));
            }
            f.sheet.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c("rgba(5,6,8,0.6)"));
            f.sheet.text(
                r.x + 6.0,
                r.y + 6.0,
                b.label.clone(),
                Face::Small,
                ink(if b.won { BRASS_HI } else { BONE }),
                Align::Left,
            );
            let mark = if b.won {
                &w.beaten
            } else if b.next {
                &w.next_fight
            } else {
                ""
            };
            let mw = v.measure.width(Face::Small, mark);
            let opp = ellipsis(v, Face::Small, &b.opponents, r.w - 150.0 - mw - 12.0);
            f.sheet.text(r.x + 140.0, r.y + 6.0, opp, Face::Small, ink(MUTE), Align::Left);
            f.sheet.text(r.right() - 6.0, r.y + 6.0, mark.to_string(), Face::Small, ink(BRASS_HI), Align::Right);
            f.y = r.bottom();
        }
        let lines = [
            Some((w.tier_purse(t.purse, t.champ_purse), LINE)),
            Some((w.title_given(&t.title), BRASS_HI)),
            t.beasts.then(|| (w.beast_tier.clone(), "#e59a8e")),
            t.free.then(|| (w.melee_tier.clone(), "#e59a8e")),
        ];
        for (l, col) in lines.into_iter().flatten() {
            f.y += 6.0;
            f.para(&l, Face::Small, ink(col), 19.0, 0.0);
        }
        if !l.waiting {
            f.y += 10.0;
            f.line(&w.your_titles.to_uppercase(), Face::Small, ink(MUTE), 15.0);
            f.y += 6.0;
            if l.titles.is_empty() {
                f.para(&w.no_titles, Face::Small, ink(LINE), 19.0, 0.0);
            } else {
                chips(f, &l.titles, BRASS_HI);
            }
        }
        if let Some(o) = &l.online {
            f.y += 6.0;
            f.para(o, Face::Small, ink(BRASS_HI), 19.0, 0.0);
        }
        f.y += 12.0 + 2.0;
        let card = Rect::new(cx0, top, cw0, f.y - top);
        f.sheet.items.insert(at, dfo_ui_enhanced::sheet::Item::Box { r: card, role: Role::Panel, look: Look::REST });
        f.x = x0;
        f.w = w0;
        f.y = f.y.max(list_bottom);
    }

    fn boards(&self, f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
        let v = f.v;
        let labels: Vec<(String, Hit, bool)> =
            m.boards.iter().enumerate().map(|(i, b)| (b.title.clone(), Hit::Board(i), i == self.board)).collect();
        toggles(f, &labels);
        f.y += 12.0;
        let Some(bd) = m.boards.get(self.board) else { return };
        card(f, |f| {
            f.line(&bd.title, Face::Body, ink(TITLE), 20.0);
            f.para(&bd.sub, Face::Small, ink(MUTE), 16.0, 0.0);
            if let Some(ch) = &bd.champion {
                f.y += 6.0;
                f.para(ch, Face::Small, ink(BRASS_HI), 19.0, 0.0);
            }
            if !bd.rows.is_empty() {
                f.y += 8.0;
                table(f, w, bd.heads.as_deref(), &bd.cols, &bd.rows, bd.pinned.as_ref());
            }
            if let Some(e) = &bd.empty {
                f.y += 8.0;
                f.para(e, Face::Small, ink(MUTE), 19.0, 0.0);
            }
        });
        if BOARDS.get(self.board) == Some(&"fast") {
            if let Some(h) = &m.hall {
                f.y += 12.0;
                card(f, |f| {
                    f.line(&h.title, Face::Body, ink(TITLE), 20.0);
                    f.para(&h.sub, Face::Small, ink(MUTE), 16.0, 0.0);
                    for (name, season, you) in &h.rows {
                        f.y += 4.0;
                        f.sheet.text(
                            f.x,
                            f.y,
                            name.clone(),
                            Face::Small,
                            ink(if *you { BRASS_HI } else { BONE }),
                            Align::Left,
                        );
                        f.sheet.text(f.x + f.w, f.y, season.clone(), Face::Small, ink(MUTE), Align::Right);
                        f.y += 16.0;
                    }
                    if let Some(e) = &h.empty {
                        f.para(e, Face::Small, ink(MUTE), 19.0, 0.0);
                    }
                });
            }
        }
        let _ = v;
    }
}

fn chip_w(v: &View, text: &str) -> f64 {
    v.measure.width(Face::Small, text) + 14.0
}

/// `.aw-chip`: a small readout; answers its width.
fn chip(s: &mut Sheet<Hit>, v: &View, x: f64, y: f64, text: &str, col: &str) -> f64 {
    let w = chip_w(v, text);
    let r = Rect::new(x, y, w, 17.0);
    s.fill(r, c("#5a5446"));
    s.fill(r.inset(1.0), c("rgba(5,6,8,0.55)"));
    s.text(x + 7.0, y + 2.0, text.to_string(), Face::Small, ink(col), Align::Left);
    w
}

fn chips(f: &mut Flow<'_, '_, Hit>, texts: &[String], col: &str) {
    let v = f.v;
    let sizes: Vec<(f64, f64)> = texts.iter().map(|t| (chip_w(v, &t.to_uppercase()), 17.0)).collect();
    f.wrap_row(&sizes, (6.0, 6.0), |sh, r, i| {
        chip(sh, v, r.x, r.y, &texts[i].to_uppercase(), col);
    });
}

/// A row of toggles (the sides, the stakes, the board tabs).
fn toggles(f: &mut Flow<'_, '_, Hit>, items: &[(String, Hit, bool)]) {
    let v = f.v;
    let sizes: Vec<(f64, f64)> = items.iter().map(|(l, _, _)| (button_w(v, Face::Small, l, 12.0), PRESS_H)).collect();
    f.wrap_row(&sizes, (8.0, 8.0), |sh, r, i| {
        let (l, hit, on) = &items[i];
        sh.boxed(r, Role::Button, Look { on: *on, ..v.look_at(r) });
        sh.label(v, r, l, Face::Small, ink(if *on { BRASS_HI } else { BONE }));
        sh.hit(r, hit.clone());
    });
}

/// `.aw-acts`: each press with its refusal under it (unless `quiet`).
fn presses(f: &mut Flow<'_, '_, Hit>, acts: &[(Act, Hit, bool)], say_why: bool) {
    let v = f.v;
    let sizes: Vec<(f64, f64)> = acts
        .iter()
        .map(|(a, _, _)| {
            let bw = button_w(v, Face::Small, &a.label, 14.0).max(96.0);
            let why = a.why.as_ref().filter(|_| say_why).map_or(0.0, |w| v.measure.width(Face::Small, w));
            (bw.max(why), if a.why.is_some() && say_why { PRESS_H + 3.0 + 15.0 } else { PRESS_H })
        })
        .collect();
    f.wrap_row(&sizes, (10.0, 8.0), |sh, r, i| {
        let (a, hit, primary) = &acts[i];
        let bw = button_w(v, Face::Small, &a.label, 14.0).max(96.0);
        let br = Rect::new(r.x, r.y, bw, PRESS_H);
        let role = if *primary { Role::Primary } else { Role::Button };
        sh.button(v, br, &a.label, role, Look::disabled(a.why.is_some()), hit.clone());
        if let (Some(why), true) = (&a.why, say_why) {
            sh.text(r.x, br.bottom() + 3.0, why.clone(), Face::Small, ink(MUTE), Align::Left);
        }
    });
}

fn fighter(s: &mut Sheet<Hit>, v: &View, r: Rect, ft: &Fighter, w: &ArenaWords) {
    let edge = c("#3a352a");
    s.fill(Rect::new(r.x, r.y, r.w, 1.0), edge);
    s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), edge);
    s.fill(Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), edge);
    s.fill(Rect::new(r.right() - 1.0, r.y + 1.0, 1.0, r.h - 2.0), edge);
    let inner = r.inset(1.0);
    s.fill(inner, c("rgba(5,6,8,0.4)"));
    let blue = ft.banner == Banner::Blue;
    // the banner's tint fading out by 60% of the width (`linear-gradient(90deg, ...)`), in bands
    if let Some(tint) = match ft.banner {
        Banner::Red => Some((194, 58, 43, 0.16)),
        Banner::Blue => Some((55, 104, 184, 0.18)),
        Banner::None => None,
    } {
        const BANDS: usize = 12;
        let span = inner.w * 0.6;
        for i in 0..BANDS {
            let a = tint.3 * (1.0 - (i as f64 + 0.5) / BANDS as f64);
            let bw = span / BANDS as f64;
            let x = if blue { inner.right() - (i + 1) as f64 * bw } else { inner.x + i as f64 * bw };
            s.fill(Rect::new(x, inner.y, bw, inner.h), c(&format!("rgba({},{},{},{a:.3})", tint.0, tint.1, tint.2)));
        }
    }
    match ft.banner {
        Banner::Red => s.fill(Rect::new(r.x, r.y, 3.0, r.h), c("#c23a2b")),
        Banner::Blue => s.fill(Rect::new(r.right() - 3.0, r.y, 3.0, r.h), c("#3768b8")),
        Banner::None => {}
    }
    let (x0, x1) = (r.x + 12.0, r.right() - 12.0);
    let mut y = r.y + 10.0;
    let name = ellipsis(v, Face::Body, &ft.name, r.w - 24.0 - 15.0);
    let nw = v.measure.width(Face::Body, &name);
    if blue {
        pennant(s, Rect::new(x1 - 9.0, y + 3.0, 9.0, 13.0), ft.banner);
        s.text(x1 - 15.0 - nw, y, name, Face::Body, ink(BONE), Align::Left);
    } else {
        pennant(s, Rect::new(x0, y + 3.0, 9.0, 13.0), ft.banner);
        s.text(x0 + 15.0, y, name, Face::Body, ink(BONE), Align::Left);
    }
    y += 21.0;
    for t in [&ft.billing, &ft.kind] {
        let t = ellipsis(v, Face::Small, t, r.w - 24.0);
        let (x, al) = if blue { (x1, Align::Right) } else { (x0, Align::Left) };
        s.text(x, y, t, Face::Small, ink(MUTE), al);
        y += 17.0;
    }
    y += 4.0;
    let mut chips_: Vec<(String, &str)> = Vec::new();
    if let Some((_, sh)) = w.team(ft.banner) {
        chips_.push((sh.to_string(), banner_colours(ft.banner).0));
    }
    chips_.push((ft.record.clone(), BONE));
    chips_.push((ft.odds.clone(), BRASS_HI));
    if ft.favourite {
        chips_.push((w.favourite.to_uppercase(), "#d9f0a8"));
    }
    let total: f64 = dfo_js::sum(chips_.iter().map(|(t, _)| chip_w(v, t) + 4.0)) - 4.0;
    let mut x = if blue { x1 - total } else { x0 };
    for (t, col) in &chips_ {
        x += chip(s, v, x, y, t, col) + 4.0;
    }
}

fn live_bout(f: &mut Flow<'_, '_, Hit>, b: &LiveBout, w: &ArenaWords) {
    let v = f.v;
    let top = f.y;
    let r = Rect::new(f.x, top, f.w, 52.0);
    f.sheet.fill(r, c("rgba(5,6,8,0.35)"));
    let mut x = r.x + 8.0;
    let side = |s: &mut Sheet<Hit>, x: &mut f64, ls: &LiveSide| {
        pennant(s, Rect::new(*x, top + 9.0, 9.0, 13.0), ls.banner);
        s.text(*x + 15.0, top + 6.0, ls.name.clone(), Face::Body, ink(BONE), Align::Left);
        *x += 15.0 + v.measure.width(Face::Body, &ls.name) + 6.0;
        if let Some(rt) = ls.rating {
            *x += chip(s, v, *x, top + 7.0, &rt.to_string(), BONE) + 6.0;
        }
    };
    side(f.sheet, &mut x, &b.a);
    if let Some(bb) = &b.b {
        f.sheet.text(x, top + 8.0, w.vs.to_uppercase(), Face::Small, ink(BRASS_HI), Align::Left);
        x += v.measure.width(Face::Small, &w.vs.to_uppercase()) + 8.0;
        side(f.sheet, &mut x, bb);
    }
    f.sheet.text(r.x + 8.0, top + 30.0, b.title.clone(), Face::Small, ink(MUTE), Align::Left);
    chip(f.sheet, v, r.x + 16.0 + v.measure.width(Face::Small, &b.title), top + 29.0, &b.watching, BRASS_HI);
    let mut ax = r.right() - 8.0;
    for a in b.acts.iter().rev() {
        let bw = button_w(v, Face::Small, &a.label, 14.0).max(96.0);
        ax -= bw;
        let br = Rect::new(ax, top + 12.0, bw, PRESS_H);
        let data = vec![b.o.clone()];
        f.sheet.button(
            v,
            br,
            &a.label,
            Role::Button,
            Look::disabled(a.why.is_some()),
            Hit::Req(ArenaRequest::Act(a.act.clone(), data)),
        );
        ax -= 10.0;
    }
    f.y = r.bottom();
}

/// A card (`.aw-card`: 12px 14px padding, a 2px edge) around what `body` lays.
fn card(f: &mut Flow<'_, '_, Hit>, body: impl FnOnce(&mut Flow<'_, '_, Hit>)) {
    f.section(Role::Panel, [12.0, 14.0, 12.0], body);
}

fn team(f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
    let v = f.v;
    let t = &m.team;
    card(f, |f| {
        let sw = chip_w(v, &t.season);
        f.sheet.text(f.x, f.y, w.standing_head.clone(), Face::Body, ink(TITLE), Align::Left);
        chip(f.sheet, v, f.x + f.w - sw, f.y + 1.0, &t.season, BRASS_HI);
        f.y += 28.0;
        for (i, (b, n)) in [(Banner::Red, t.red), (Banner::Blue, t.blue)].into_iter().enumerate() {
            let short = w.team(b).map_or("", |t| t.1);
            let words = format!("{short} {n}");
            let ww = v.measure.width(Face::Body, &words) + 15.0;
            let x = if i == 0 { f.x } else { f.x + f.w - ww };
            pennant(f.sheet, Rect::new(x, f.y + 3.0, 9.0, 13.0), b);
            f.sheet.text(x + 15.0, f.y, words, Face::Body, ink(banner_colours(b).0), Align::Left);
            if t.laurel == b {
                let lx = if i == 0 { x + ww + 6.0 } else { x - 6.0 - chip_w(v, &w.laurel) };
                chip(f.sheet, v, lx, f.y + 1.0, &w.laurel, "#d9f0a8");
            }
        }
        f.y += 24.0;
        let bar = Rect::new(f.x, f.y, f.w, 14.0);
        f.sheet.fill(bar, c("#3768b8"));
        f.sheet.fill(Rect::new(bar.x, bar.y, (bar.w * t.red_share.clamp(0.0, 1.0)).round(), bar.h), c("#c23a2b"));
        f.sheet.fill(Rect::new(bar.x + bar.w / 2.0 - 1.0, bar.y - 2.0, 2.0, bar.h + 4.0), c(BRASS_HI));
        f.y = bar.bottom();
        for l in &t.lines {
            f.y += 6.0;
            f.para(l, Face::Small, ink(LINE), 19.0, 0.0);
        }
        if let Some(l) = &t.laurel_you {
            f.y += 6.0;
            f.para(l, Face::Small, ink(BRASS_HI), 19.0, 0.0);
        }
    });
    f.y += 12.0;
    if let Some(j) = t.joined.and_then(|j| t.banners.get(j)) {
        banner_card(f, j, true, w);
        f.y += 12.0;
        let stats = [(w.your_points.clone(), t.given.to_string()), (w.your_wins.clone(), t.bouts_for.to_string())];
        stat_tiles(f, &stats);
        f.y += 12.0;
        card(f, |f| {
            f.line(&w.roster_head(&j.name), Face::Body, ink(TITLE), 22.0);
            f.y += 4.0;
            table(f, w, None, &j.cols, &j.rows, j.pinned.as_ref());
        });
    } else {
        let cols = if f.w >= 612.0 { 2 } else { 1 };
        let cw = ((f.w - 12.0 * (cols - 1) as f64) / cols as f64).floor();
        let (x0, w0, top) = (f.x, f.w, f.y);
        let mut bottom = top;
        for (i, b) in t.banners.iter().enumerate() {
            f.x = x0 + (i % cols) as f64 * (cw + 12.0);
            f.w = cw;
            if i % cols == 0 && i > 0 {
                f.y = bottom + 12.0;
            } else if i > 0 {
                f.y = top;
            }
            banner_card(f, b, false, w);
            bottom = bottom.max(f.y);
        }
        f.x = x0;
        f.w = w0;
        f.y = bottom;
    }
}

fn banner_card(f: &mut Flow<'_, '_, Hit>, b: &BannerCard, mine: bool, w: &ArenaWords) {
    let v = f.v;
    card(f, |f| {
        let top = f.y;
        pennant(f.sheet, Rect::new(f.x, top, 26.0, 38.0), b.banner);
        f.sheet.text(f.x + 38.0, top, b.name.clone(), Face::Body, ink(TITLE), Align::Left);
        f.sheet.text(f.x + 38.0, top + 20.0, b.motto.clone(), Face::Small, ink(MUTE), Align::Left);
        if b.laurel {
            chip(f.sheet, v, f.x + f.w - chip_w(v, &w.laurel), top + 1.0, &w.laurel, "#d9f0a8");
        }
        f.y = top + 42.0 + 6.0;
        f.para(&b.lore, Face::Small, ink(LINE), 19.0, 0.0);
        if !mine {
            f.y += 6.0;
            for (i, (name, pts)) in b.best.iter().take(3).enumerate() {
                f.sheet.text(f.x, f.y, format!("{}. {name}", i + 1), Face::Small, ink(BONE), Align::Left);
                f.sheet.text(f.x + f.w, f.y, pts.to_string(), Face::Small, ink(BRASS_HI), Align::Right);
                f.y += 17.0;
            }
        }
    });
}

fn stat_tiles(f: &mut Flow<'_, '_, Hit>, stats: &[(String, String)]) {
    let v = f.v;
    let cols = ((f.w + 8.0) / 138.0).floor().max(1.0);
    let cw = ((f.w - 8.0 * (cols - 1.0)) / cols).floor();
    let sizes = vec![(cw, 8.0 + 15.0 + 2.0 + 22.0 + 8.0); stats.len()];
    f.wrap_row(&sizes, (8.0, 8.0), |sh, r, i| {
        sh.fill(r, c("#3a352a"));
        sh.fill(r.inset(1.0), c("rgba(5,6,8,0.45)"));
        let (k, val) = &stats[i];
        sh.text(
            r.x + 10.0,
            r.y + 8.0,
            ellipsis(v, Face::Small, &k.to_uppercase(), r.w - 20.0),
            Face::Small,
            ink(MUTE),
            Align::Left,
        );
        sh.text(r.x + 10.0, r.y + 25.0, val.clone(), Face::Title, ink(BONE), Align::Left);
    });
}

/// `.aw-table`: the lead columns (rank and name, or the board's), the board's columns, the rows, and the pinned row
/// under a gap. A column past the second after the name is `opt` (dropped on a narrow screen).
fn table(
    f: &mut Flow<'_, '_, Hit>,
    w: &ArenaWords,
    heads: Option<&[String]>,
    cols: &[String],
    rows: &[Row],
    pinned: Option<&Row>,
) {
    let v = f.v;
    let ranked = heads.is_none();
    let lead: Vec<String> = heads.map_or_else(|| vec![w.rank.clone(), w.name.clone()], |h| h.to_vec());
    let n_lead = lead.len();
    let name_w = (f.w * 0.46).round();
    let rank_w = if ranked { 56.0 } else { 0.0 };
    let rest = cols.len().max(1) as f64;
    let other_w = ((f.w - name_w - rank_w) / rest).floor();
    let col_x = |i: usize| -> f64 {
        if ranked {
            if i == 0 {
                0.0
            } else if i == 1 {
                rank_w
            } else {
                rank_w + name_w + (i - 2) as f64 * other_w
            }
        } else if i < n_lead {
            i as f64 * name_w / n_lead as f64
        } else {
            name_w + (i - n_lead) as f64 * other_w
        }
    };
    let all: Vec<&String> = lead.iter().chain(cols.iter()).collect();
    for (i, h) in all.iter().enumerate() {
        f.sheet.text(f.x + col_x(i) + 8.0, f.y + 4.0, h.to_uppercase(), Face::Small, ink(MUTE), Align::Left);
    }
    f.y += 24.0;
    f.sheet.fill(Rect::new(f.x, f.y - 2.0, f.w, 2.0), c("#5a5446"));
    let row = |f: &mut Flow<'_, '_, Hit>, r: &Row| {
        let top = f.y;
        if r.you {
            f.sheet.fill(Rect::new(f.x, top, f.w, 27.0), c("rgba(243,207,134,0.1)"));
        }
        let mut i = 0;
        if ranked {
            f.sheet.text(f.x + 8.0, top + 6.0, r.rank.to_string(), Face::Small, ink(MUTE), Align::Left);
            i = 1;
        }
        let nx = f.x + col_x(i) + 8.0;
        pennant(f.sheet, Rect::new(nx, top + 7.0, 9.0, 13.0), r.banner);
        let col = if r.you { BRASS_HI } else { BONE };
        let name = ellipsis(v, Face::Small, &r.name, name_w - 40.0);
        f.sheet.text(nx + 15.0, top + 6.0, name.clone(), Face::Small, ink(col), Align::Left);
        if let Some(h) = &r.home {
            let hx = nx + 15.0 + v.measure.width(Face::Small, &name) + 6.0;
            f.sheet.text(hx, top + 6.0, h.clone(), Face::Small, ink(MUTE), Align::Left);
        }
        for (k, cell) in r.cells.iter().enumerate() {
            let x = f.x + col_x(i + 1 + k) + 8.0;
            f.sheet.text(x, top + 6.0, cell.clone(), Face::Small, ink(col), Align::Left);
        }
        f.sheet.fill(Rect::new(f.x, top + 26.0, f.w, 1.0), c("rgba(5,6,8,0.6)"));
        f.y = top + 27.0;
    };
    for r in rows {
        row(f, r);
    }
    if let Some(p) = pinned {
        f.sheet.text(f.x + 8.0, f.y + 6.0, "...", Face::Small, ink(MUTE), Align::Left);
        f.y += 27.0;
        row(f, p);
    }
}

fn records(f: &mut Flow<'_, '_, Hit>, m: &ArenaModel, w: &ArenaWords) {
    let v = f.v;
    let r = &m.records;
    if let Some(o) = &r.online {
        f.para(o, Face::Small, ink(BRASS_HI), 19.0, 0.0);
        f.y += 12.0;
    }
    stat_tiles(f, &r.stats);
    if !r.titles.is_empty() {
        f.y += 12.0;
        chips(f, &r.titles, BRASS_HI);
    }
    f.y += 12.0;
    card(f, |f| {
        f.line(&w.last_bouts, Face::Body, ink(TITLE), 22.0);
        if r.bouts.is_empty() {
            f.para(&r.empty, Face::Small, ink(MUTE), 19.0, 0.0);
        }
        for b in &r.bouts {
            f.y += 6.0;
            let top = f.y;
            let row = Rect::new(f.x, top, f.w, 40.0);
            f.sheet.fill(row, c("rgba(5,6,8,0.35)"));
            let col = match b.outcome {
                1 => BRASS_HI,
                0 => MUTE,
                _ => "#e59a8e",
            };
            let cw = chip(f.sheet, v, row.x + 8.0, top + 11.0, &b.result, col);
            let wx = row.x + 8.0 + cw + 10.0;
            f.sheet.text(wx, top + 4.0, b.opp.clone(), Face::Body, ink(BONE), Align::Left);
            f.sheet.text(wx, top + 22.0, b.what.clone(), Face::Small, ink(MUTE), Align::Left);
            let mut tail: Vec<(String, &str)> = Vec::new();
            if let Some(when) = &b.when {
                tail.push((when.clone(), MUTE));
            }
            if b.purse > 0 {
                tail.push((w.gold(b.purse), BRASS_HI));
            }
            if b.points > 0 {
                tail.push((w.points_word(b.points), BONE));
            }
            let mut tx = row.right() - 8.0;
            if let Some(a) = &b.replay {
                let bw = button_w(v, Face::Small, &a.label, 14.0).max(96.0);
                tx -= bw;
                let br = Rect::new(tx, top + 6.0, bw, PRESS_H);
                f.sheet.button(
                    v,
                    br,
                    &a.label,
                    Role::Button,
                    Look::disabled(a.why.is_some()),
                    Hit::Req(ArenaRequest::Act("replay".into(), a.data.clone())),
                );
                tx -= 10.0;
            }
            for (t, col) in tail.iter().rev() {
                f.sheet.text(tx, top + 13.0, t.clone(), Face::Small, ink(col), Align::Right);
                tx -= v.measure.width(Face::Small, t) + 10.0;
            }
            f.y = row.bottom();
        }
    });
    f.y += 12.0;
    card(f, |f| {
        f.line(&w.wagers_head, Face::Body, ink(TITLE), 22.0);
        if r.wagers.is_empty() {
            f.para(&w.no_wagers, Face::Small, ink(MUTE), 19.0, 0.0);
        }
        for t in &r.wagers {
            f.y += 4.0;
            f.para(t, Face::Small, ink(LINE), 19.0, 0.0);
        }
    });
}

fn rules(f: &mut Flow<'_, '_, Hit>, m: &ArenaModel) {
    for (i, (head, lines)) in m.rules.iter().enumerate() {
        if i > 0 {
            f.y += 12.0;
        }
        card(f, |f| {
            f.line(head, Face::Body, ink(TITLE), 22.0);
            f.y += 8.0;
            for l in lines {
                let top = f.y;
                f.sheet.fill(Rect::new(f.x + 4.0, top + 8.0, 4.0, 4.0), c(BRASS));
                f.para(l, Face::Small, ink(LINE), 19.0, 16.0);
                f.y += 5.0;
            }
            f.y -= 5.0;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn model() -> ArenaModel {
        ArenaModel {
            header: Header {
                season: "Season of 3E 405".into(),
                name: "Rhea".into(),
                record: "3 won".into(),
                ..Header::default()
            },
            bouts: vec![BoutCard {
                kind: "exhibition".into(),
                title: "Exhibition at 14:00".into(),
                state: "Betting open".into(),
                hour: 14,
                fighters: vec![
                    Fighter { name: "Ulfgar".into(), banner: Banner::Red, odds: "2:1".into(), ..Fighter::default() },
                    Fighter { name: "Sela".into(), banner: Banner::Blue, odds: "1:2".into(), ..Fighter::default() },
                ],
                stakes: vec![10, 50],
                acts: vec![Act { act: "wager".into(), label: "Bet".into(), ..Act::default() }],
                ..BoutCard::default()
            }],
            ..ArenaModel::default()
        }
    }

    #[test]
    fn tabs_keys_and_the_bet_panel() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let (m, w) = (model(), ArenaWords::default());
        let mut win = ArenaWindow::default();
        let s = win.sheet(&v, &m, &w);
        let hits = s.hits();
        assert!(hits.iter().any(|(_, h)| *h == Hit::Page(5)));
        assert!(hits.iter().any(|(_, h)| *h == Hit::WagerToggle));
        assert_eq!(win.press(Hit::WagerToggle), None);
        let s = win.sheet(&v, &m, &w);
        assert!(s.hits().iter().any(|(_, h)| *h == Hit::Side(1)), "the open panel offers both sides");
        assert_eq!(win.press(Hit::Place(14)), None, "no side and stake yet");
        win.press(Hit::Side(1));
        win.press(Hit::Stake(50));
        assert_eq!(
            win.press(Hit::Place(14)),
            Some(ArenaRequest::Act("wager".into(), vec!["14".into(), "1".into(), "50".into()]))
        );
        assert!(!win.wager_open);
        assert_eq!(win.key("Digit6"), None);
        assert_eq!(win.page, 5);
        win.key("ArrowRight");
        assert_eq!(win.page, 0);
        assert_eq!(win.key("Escape"), Some(ArenaRequest::Exit));
        assert_eq!(ArenaWindow::frame(&v), Rect::new(19.0, 24.0, 960.0 * 0.96, 552.0));
    }
}
