//! The online chat panel (`src/ui/chatPanel.js`), drawn with quads in window pixels over the world, top-left.
//!
//! Closed, the active tab's last few lines stand over the world (the log's peek, each with its fade) with the
//! "Enter to chat" hint, the status line and the Social button. Open, the box shows the tab bar (World, Region, Lang,
//! Trade, LFG, Party, Guild, Local as the log shows them, an unread dot on each), the channel menu behind `+`, the
//! tab's lines (time, name, `#tag`, words, coloured by kind), the "N new. Jump to newest" bar, the field with Send,
//! Hide and the close box, and the column of who is online with its search. [`help_lines`] is what `/help` writes.
//!
//! The panel decides nothing: the lines, the tabs, the roster, who is in the party and every row's actions are the
//! state's ([`ChatState`]); a press comes back as a [`ChatRequest`]. A moderation result is a line the server sent.
//!
//! Departures: the classic bitmap font stands in for the pixel face (non-ASCII is folded by [`plain`]), so the emoji
//! picker, the item links' hover cards, the staff voice switch, the line menus' tooltips and the resize grip are
//! not drawn; the time of a line comes from the state as words (the JS formats the local clock). A speaker's name
//! opens the line's own menu ([`ChatState::line_actions`]) under the line.
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

/// `CHAT_WIDTH_BASE`..: the box's own width is the text's scale 1.
pub const CHAT_WIDTH_BASE: f64 = 440.0;
pub const CHAT_SCALE_MIN: f64 = 0.8;
pub const CHAT_SCALE_MAX: f64 = 1.8;
pub const CHAT_LIST_MIN: f64 = 80.0;
pub const CHAT_LIST_MAX_VH: f64 = 75.0;
/// The friends panel's width, which the chat measures itself against ([`chat_fit`]).
pub const SOCIAL_PANEL_WIDTH: f64 = 360.0;
/// `src/net/wire.js CHAT_MAX`: the field's bound, in characters.
pub const CHAT_MAX: usize = 240;
/// `src/net/chat.js CHAT_FIND_MAX`.
pub const CHAT_FIND_MAX: usize = 32;
/// The box's place on the screen (`.dfchat` left and top).
pub const CHAT_LEFT: f64 = 14.0;
pub const CHAT_TOP: f64 = 44.0;
/// The roster column's width at scale 1, and the screen width under which it is not drawn.
pub const WHO_W: f64 = 148.0;
pub const WHO_MIN_SCREEN: f64 = 560.0;
/// The bitmap font's scale at chat scale 1: FONT0003 at one and a half its size holds the line the 13px face does.
pub const TEXT_SCALE: f64 = 1.5;
const TAB_H: f64 = 26.0;
const FIND_H: f64 = 24.0;
const FORM_H: f64 = 34.0;
const JUMP_H: f64 = 20.0;
const PAD: f64 = 8.0;

/// `chatScaleFor`.
pub fn chat_scale_for(width: f64) -> f64 {
    (width / CHAT_WIDTH_BASE).clamp(CHAT_SCALE_MIN, CHAT_SCALE_MAX)
}

/// `chatFit`: whether the friends panel fits beside the chat box on this screen.
pub fn chat_fit(viewport_width: f64, width: Option<f64>) -> &'static str {
    let vw = if viewport_width.is_finite() { viewport_width } else { 0.0 };
    let bx = width.unwrap_or(CHAT_WIDTH_BASE).min(vw - 28.0);
    if vw >= 14.0 + bx + 12.0 + SOCIAL_PANEL_WIDTH + 14.0 {
        "beside"
    } else {
        "below"
    }
}

/// `tagOf`: the four base-36 characters beside a name, an FNV-1a hash of the account id's code points.
pub fn tag_of(id: &str) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for ch in id.chars() {
        h ^= ch as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    let mut n = h % 36u32.pow(4);
    let mut s = Vec::new();
    for _ in 0..4 {
        s.push(std::char::from_digit(n % 36, 36).unwrap_or('0'));
        n /= 36;
    }
    s.iter().rev().collect()
}

/// `findQuery`: the search as it reads: trimmed, lower case, at most [`CHAT_FIND_MAX`] characters.
pub fn find_query(q: &str) -> String {
    q.trim().to_lowercase().chars().take(CHAT_FIND_MAX).collect()
}

/// `playerFound`: a piece of the name, or `#` and the start of the tag.
pub fn player_found(name: &str, id: &str, query: &str) -> bool {
    let q = find_query(query);
    if q.is_empty() {
        return false;
    }
    if let Some(t) = q.strip_prefix('#') {
        return !t.is_empty() && tag_of(id).starts_with(t);
    }
    name.to_lowercase().contains(&q)
}

/// `lineFound`: said by a player the search finds, or (a plain query) words that name them; a system line is nobody's.
pub fn line_found(line: &ChatLine, query: &str) -> bool {
    let q = find_query(query);
    if q.is_empty() || line.system {
        return false;
    }
    player_found(&line.name, &line.id, &q) || (!q.starts_with('#') && line.text.to_lowercase().contains(&q))
}

/// `rosterTitle`.
pub fn roster_title(total: usize, label: &str) -> String {
    format!("{label} \u{2014} {total}")
}

/// One row of `src/net/chat.js CHAT_TABS`: id, label and the hint a hover gives.
pub const CHAT_TABS: [(&str, &str, &str); 8] = [
    ("world", "World", "Everyone online"),
    ("region", "Region", "Everyone in your region"),
    ("lang", "Lang", "Everyone in your language channel. /lang picks one."),
    ("trade", "Trade", "Everyone in the Trade channel: buying, selling and swapping"),
    ("lfg", "LFG", "Everyone in the LFG channel: looking for a group or more players"),
    ("party", "Party", "Only your party"),
    ("guild", "Guild", "Only your guild"),
    (
        "local",
        "Local",
        "Players near enough to hear you. Speak in character here, and put out-of-character remarks in (( )).",
    ),
];

/// `CHAT_GREETING_TEXT`.
pub const CHAT_GREETING_TEXT: &str = "Welcome! Type /help for chat commands.";

/// `helpLines()`: what `/help` lists, in English.
pub fn help_lines() -> Vec<&'static str> {
    vec![
        "Chat commands:",
        "/world or /g <text> - to everyone online",
        "/region or /r <text> - to everyone in your region",
        "/lc <text> - to your language channel",
        "/party or /p <text> - to your party",
        "/guild or /gu <text> - to your guild",
        "/local, /l, /say or /s <text> - to players nearby, in character",
        "/ooc <text> - to players nearby, out of character (( ))",
        "/trade or /tr <text> - to the Trade channel: buying, selling, swapping",
        "/lfg <text> - to the LFG channel: looking for a group or more players",
        "/lang de, /lang en ... - join a language channel (/lang off leaves it, /lang lists them)",
        "/roll or /dice [NdM+K] - roll dice on this tab: /roll 2d6+3, /roll d20, /roll 100",
        "/join trade, /join lfg - add a channel tab (/leave trade, /leave lfg removes it)",
        "/me <action> - an action on this tab: /me looks around",
        "/rp <text> - a roleplay line on this tab, in green italics: /rp draws her blade",
        "/wave, /bow, /nod ... [name] - a gesture to players nearby (/emotes lists them all)",
        ":smile: :sword: :heart: ... - shortcodes become emoji",
        "/ready - how party resting works online (resting at a fire rests the whole party)",
        "/leader - travel to your party leader",
        "/travel - get ready for the leader's journey (as leader, call it off)",
        "/unstuck - leave by the door you came in, or outdoors go to the nearest town (/unstuck cancel stops it)",
        "/mentor - shows whether you are mentoring your party (it turns on when they are well below your level)",
        "/mail - your mailbox: messages from the developers and items to claim",
        "/bug - tell the developers privately about an exploit, a bug or a security hole",
        "/season - this season, your standings and the time left",
        "/find or /who <name> - find who is online by that name",
        "/search <name> - show a player's lines on every tab and who is online by that name (/search on its own \
         clears it)",
        "/block <name>, /unblock <name>, /blocked - hide a player's lines, invites and requests, or show them again",
        "/report <name> [harassment|hate|sexual|threat|spam][: note] - send their recent lines and your note to the \
         moderators, or click a name in the chat",
        "/rules - the Code of Conduct every player agreed to",
        "/breach - the Elite Breach: answer your company's call or open the start window (/breach help lists its \
         commands)",
        "//text - a line that starts with a slash",
    ]
}

/// A line's kind (the JS line's `kind`): each draws its words in its own colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineKind {
    #[default]
    Say,
    Ooc,
    Roll,
    Me,
    Rp,
}

/// One chat line as the log keeps it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChatLine {
    /// The log's order; a line on several tabs keeps one number.
    pub seq: u64,
    /// The tab it was said on.
    pub tab: String,
    /// The local clock's `HH:MM`, as the state formats it.
    pub time: String,
    /// The speaker's account id (its tag is [`tag_of`]).
    pub id: String,
    pub name: String,
    pub text: String,
    pub mine: bool,
    /// A notice: no name, no tag, its own colour.
    pub system: bool,
    /// The server's red line.
    pub red: bool,
    /// The Dungeon Master's line.
    pub dm: bool,
    pub kind: LineKind,
    /// The line names me.
    pub ping: bool,
}

/// One tab as the log shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChatTab {
    pub id: String,
    pub label: String,
    pub hint: String,
    /// The channel's place (the Region tab's region), if it moves.
    pub place: Option<String>,
    pub unread: u32,
    pub pings: u32,
    /// On the bar (the Party tab outside a party is not).
    pub shown: bool,
}

/// A channel the `+` menu joins or leaves.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub hint: String,
    pub joined: bool,
}

/// One row of the roster column.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RosterRow {
    pub id: String,
    pub name: String,
    pub me: bool,
    /// The guild's tag beside the name, already in its brackets.
    pub guild: String,
}

/// Who is online (`src/net/roster.js rosterRows`): the drawn rows, every player the search may read, the count and its word.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Roster {
    pub rows: Vec<RosterRow>,
    pub all: Vec<RosterRow>,
    pub total: usize,
    pub label: String,
}

/// An action a roster row offers for a peer (`src/net/social.js actionsFor`), with the reason a refused one gives.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RowAction {
    pub label: String,
    pub enabled: bool,
    pub why: String,
}

/// What a spoken line's menu row asks for (src/scenes/chatSafetyHost.js `lineActions`). `sub` is the line's account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinePress {
    Report {
        sub: String,
        reason: String,
    },
    Block {
        sub: String,
    },
    Unblock {
        sub: String,
    },
    /// A staff member's row (chat_safety's `staff_rows`).
    Staff(crate::chat_safety::StaffPress),
}

/// One row of a spoken line's menu: a press, or a level of rows that opens in its place (a mute's lengths).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LineAct {
    pub label: String,
    /// The row's tooltip (whether the player sees a staff act); not drawn, the bitmap chat has no hover.
    pub title: String,
    pub press: Option<LinePress>,
    pub menu: Vec<LineAct>,
}

/// What the chat reads.
pub trait ChatState {
    fn tabs(&self) -> Vec<ChatTab>;
    /// The front tab's id.
    fn active(&self) -> String;
    /// A tab's lines, oldest first.
    fn lines(&self, tab: &str) -> Vec<ChatLine>;
    /// The closed panel's lines, each with its fade (1 is solid).
    fn peek(&self) -> Vec<(ChatLine, f64)> {
        Vec::new()
    }
    /// The connection's word under the peek ("Connecting..."), or nothing.
    fn status(&self) -> String {
        String::new()
    }
    /// "Play online here" while this tab is out, or `None`.
    fn here(&self) -> Option<String> {
        None
    }
    /// Who is online; `None` draws no column.
    fn roster(&self) -> Option<Roster> {
        None
    }
    fn row_actions(&self, _peer: &str) -> Vec<RowAction> {
        Vec::new()
    }
    /// A spoken line's own menu (Report with its reasons or a staff member's rows, then Block or Unblock); empty
    /// opens none. Never asked for my own line or a notice.
    fn line_actions(&self, _line: &ChatLine) -> Vec<LineAct> {
        Vec::new()
    }
    /// The joinable channels; `None` draws no `+`.
    fn channels(&self) -> Option<Vec<Channel>> {
        None
    }
    /// What waits on the player (requests and invites); `None` draws no Social button.
    fn social_pending(&self) -> Option<u32> {
        None
    }
    /// A name's colour (party green, friend blue), or the line's own.
    fn name_color(&self, _id: &str) -> Option<[f64; 4]> {
        None
    }
    /// A touch device: the Chat button in place of the hint.
    fn touch(&self) -> bool {
        false
    }
}

/// What a press asks of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatRequest {
    None,
    Open,
    Close,
    /// A line typed into the field, for the given tab (the app parses `/commands`).
    Send {
        tab: String,
        text: String,
    },
    Tab(String),
    Hide,
    Show,
    /// The Social button: open or close the friends panel.
    Social,
    PlayHere,
    Channel {
        id: String,
        join: bool,
    },
    /// Roster row `peer`'s action `index`.
    RowAction {
        peer: String,
        index: usize,
    },
    /// A spoken line's menu row.
    Line(LinePress),
}

/// Which field holds the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    #[default]
    Field,
    Search,
}

/// The panel's own state: open or not, the field's words, the search, the scroll and the open menus.
#[derive(Debug, Default)]
pub struct ChatPanel {
    pub open: bool,
    pub hidden: bool,
    pub input: String,
    pub search: String,
    pub focus: Focus,
    /// Wrapped rows scrolled up from the newest.
    pub scroll: usize,
    /// Lines that arrived under a reader who scrolled up.
    pub unseen: usize,
    pub channels_open: bool,
    /// The roster row whose action menu is open.
    pub menu_for: Option<String>,
    /// The spoken line (by `seq`) whose menu is open, and the levels opened inside it (row indexes).
    pub line_menu: Option<(u64, Vec<usize>)>,
    /// The player's own size (`chatWidth`, `chatListHeight`), or the sheet's.
    pub width: Option<f64>,
    pub list_height: Option<f64>,
    seen: (String, u64),
}

/// The open box's regions, window pixels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChatLayout {
    pub scale: f64,
    pub bx: [f64; 4],
    pub tabs: Vec<(String, [f64; 4])>,
    pub chan_btn: Option<[f64; 4]>,
    pub social_btn: Option<[f64; 4]>,
    pub find: [f64; 4],
    pub list: [f64; 4],
    pub jump: Option<[f64; 4]>,
    pub field: [f64; 4],
    pub send: [f64; 4],
    pub hide: [f64; 4],
    pub close: [f64; 4],
    pub who: Option<[f64; 4]>,
    pub chans: Vec<(String, bool, [f64; 4])>,
}

/// Folds the punctuation the JS draws in its own face into the bitmap font's ASCII.
pub fn plain(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{2014}' | '\u{2013}' | '\u{00b7}' | '\u{2212}' => '-',
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{203a}' => '>',
            '\u{2715}' => 'X',
            '\u{2605}' => '*',
            '\u{2713}' => '+',
            '\u{2026}' => '.',
            '\u{2190}' => '<',
            c => c,
        })
        .collect()
}

/// `#rrggbb` as a colour.
pub fn hex(rgb: u32) -> [f64; 4] {
    [((rgb >> 16) & 255) as f64 / 255.0, ((rgb >> 8) & 255) as f64 / 255.0, (rgb & 255) as f64 / 255.0, 1.0]
}

/// A colour at alpha `a`.
pub fn alpha(c: [f64; 4], a: f64) -> [f64; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

pub fn in_box(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// A solid rect in window pixels.
pub fn fill(out: &mut Quads, r: [f64; 4], color: [f64; 4]) {
    out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color });
}

/// A one-pixel frame inside `r`.
pub fn frame(out: &mut Quads, r: [f64; 4], color: [f64; 4]) {
    let [x, y, w, h] = r;
    fill(out, [x, y, w, 1.0], color);
    fill(out, [x, y + h - 1.0, w, 1.0], color);
    fill(out, [x, y, 1.0, h], color);
    fill(out, [x + w - 1.0, y, 1.0, h], color);
}

/// Text at window `(x, y)` with the HUD's hard shadow under it; answers its width.
pub fn say(out: &mut Quads, font: &Font, s: &str, x: f64, y: f64, scale: f64, color: [f64; 4]) -> f64 {
    let s = plain(s);
    let so = (scale / 2.0).max(1.0);
    // a glyph quad is cut out or opaque (the classic art law), so a fade darkens the ink instead
    let a = color[3];
    let ink = [color[0] * a, color[1] * a, color[2] * a, 1.0];
    draw_text(out, font, &s, x + so, y + so, scale, [0.0, 0.0, 0.0, 1.0]);
    draw_text(out, font, &s, x, y, scale, ink)
}

/// The text's width at `scale`.
pub fn width_of(font: &Font, s: &str, scale: f64) -> f64 {
    measure_text(&font.fnt, &plain(s)) * scale
}

/// The text cut to `w` window pixels with "..." where it does not fit.
pub fn cut(font: &Font, s: &str, w: f64, scale: f64) -> String {
    let s = plain(s);
    if width_of(font, &s, scale) <= w {
        return s;
    }
    let mut t: String = s;
    while !t.is_empty() && width_of(font, &format!("{t}..."), scale) > w {
        t.pop();
    }
    format!("{}...", t.trim_end())
}

/// A button: the iron plate and its centred word.
pub fn button(out: &mut Quads, font: &Font, r: [f64; 4], label: &str, scale: f64, on: bool) {
    fill(out, r, if on { IRON } else { alpha(IRON, 0.5) });
    let tw = width_of(font, label, scale);
    let th = font.fnt.fixed_height as f64 * scale;
    say(out, font, label, r[0] + (r[2] - tw) / 2.0, r[1] + (r[3] - th) / 2.0, scale, if on { BONE } else { DIM });
}

/// The enhanced skin's tokens.
pub const IRON: [f64; 4] = [0x2b as f64 / 255.0, 0x32 as f64 / 255.0, 0x3b as f64 / 255.0, 1.0];
pub const BONE: [f64; 4] = [0xe9 as f64 / 255.0, 0xe4 as f64 / 255.0, 0xd9 as f64 / 255.0, 1.0];
pub const DIM: [f64; 4] = [0x9a as f64 / 255.0, 0x94 as f64 / 255.0, 0x86 as f64 / 255.0, 1.0];
pub const BRASS: [f64; 4] = [0xc0 as f64 / 255.0, 0x8a as f64 / 255.0, 0x3e as f64 / 255.0, 1.0];
pub const BOX_BG: [f64; 4] = [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.84];
pub const INK: [f64; 4] = [0x0e as f64 / 255.0, 0x10 as f64 / 255.0, 0x13 as f64 / 255.0, 1.0];
/// The badge on the Social button.
pub const BADGE_RED: [f64; 4] = [0xc8 as f64 / 255.0, 0x50 as f64 / 255.0, 0x3c as f64 / 255.0, 1.0];

/// `src/ui/chatColours.js`: a name's ink, a channel's colour and the kinds that keep their own.
fn name_ink(line: &ChatLine) -> [f64; 4] {
    hex(if line.mine { 0xe8cf86 } else { 0xf4b86c })
}

/// The channel's light colour (`CHANNEL_COLOURS`).
pub fn channel_colour(tab: &str) -> [f64; 4] {
    hex(match tab {
        "region" => 0x8fe28f,
        "lang" => 0xffaad4,
        "party" => 0x6fe6d4,
        "guild" => 0xd2b6ff,
        "local" => 0xc4beb2,
        "trade" => 0xf0dc5a,
        "lfg" => 0x98c4ff,
        _ => 0xf6f2ea,
    })
}

fn words_ink(line: &ChatLine) -> [f64; 4] {
    if line.system {
        hex(0x8fb8d8)
    } else if line.red {
        hex(0xe2453a)
    } else if line.dm {
        [1.0, 0.549, 0.102, 1.0]
    } else {
        match line.kind {
            LineKind::Ooc => hex(0xb3ab9c),
            LineKind::Me => hex(0xdccfae),
            LineKind::Rp => hex(0xa8e66e),
            LineKind::Roll => hex(0xe7c46a),
            LineKind::Say => channel_colour(&line.tab),
        }
    }
}

/// A line's pieces, coloured: the time (when drawn), the name and tag (a notice has neither), the words.
fn pieces(s: &dyn ChatState, line: &ChatLine, with_time: bool) -> Vec<(String, [f64; 4])> {
    let mut p = Vec::new();
    if with_time && !line.time.is_empty() {
        p.push((line.time.clone(), DIM));
    }
    if !line.system {
        let name = if line.name.is_empty() { "?".to_string() } else { line.name.clone() };
        p.push((name, s.name_color(&line.id).unwrap_or_else(|| name_ink(line))));
        p.push((format!("#{}", tag_of(&line.id)), DIM));
    }
    let ink = words_ink(line);
    p.extend(line.text.split(' ').filter(|w| !w.is_empty()).map(|w| (w.to_string(), ink)));
    p
}

/// Lays pieces word by word into rows of at most `w` pixels; a word wider than a row stands alone.
fn flow(font: &Font, scale: f64, pieces: &[(String, [f64; 4])], w: f64) -> Vec<Vec<(f64, String, [f64; 4])>> {
    let space = width_of(font, " ", scale);
    let mut rows: Vec<Vec<(f64, String, [f64; 4])>> = vec![Vec::new()];
    let mut x = 0.0;
    for (text, color) in pieces {
        let tw = width_of(font, text, scale);
        if x > 0.0 && x + tw > w {
            rows.push(Vec::new());
            x = 0.0;
        }
        rows.last_mut().unwrap().push((x, text.clone(), *color));
        x += tw + space;
    }
    rows
}

/// One drawn row of the open list: a wrapped row of a line (`name`: the line's seq and its name's x span, on the row
/// that holds the name of a line with a menu), or a row of its open menu's buttons (row index, x, width, label).
enum ListRow {
    Words { row: Vec<(f64, String, [f64; 4])>, ping: bool, name: Option<(u64, f64, f64)> },
    Menu(Vec<(usize, f64, f64, String)>),
}

/// The level of a line's menu that `path` has opened.
fn menu_level<'a>(acts: &'a [LineAct], path: &[usize]) -> &'a [LineAct] {
    path.iter().fold(acts, |level, &i| level.get(i).map_or(&[], |a| a.menu.as_slice()))
}

impl ChatPanel {
    /// The open list's rows: each line wrapped, its open menu's buttons wrapped under it.
    fn list_rows(&self, s: &dyn ChatState, font: &Font, l: &ChatLayout) -> Vec<ListRow> {
        let ts = self.text_scale();
        let q = find_query(&self.search);
        let (active, tabs) = (s.active(), s.tabs());
        let w = l.list[2] - 2.0 * PAD;
        let mut rows = Vec::new();
        for line in &self.shown_lines(s) {
            let mut p = pieces(s, line, true);
            let mut name_at = usize::from(!line.time.is_empty());
            if !q.is_empty() && line.tab != active {
                let label = tabs.iter().find(|t| t.id == line.tab).map_or(line.tab.clone(), |t| t.label.clone());
                p.insert(0, (format!("[{label}]"), channel_colour(&line.tab)));
                name_at += 1;
            }
            let acts = if line.mine || line.system { Vec::new() } else { s.line_actions(line) };
            let mut at = 0;
            for row in flow(font, ts, &p, w) {
                let name = (!acts.is_empty() && (at..at + row.len()).contains(&name_at)).then(|| {
                    let (x, t, _) = &row[name_at - at];
                    (line.seq, *x, x + width_of(font, t, ts))
                });
                at += row.len();
                rows.push(ListRow::Words { row, ping: line.ping, name });
            }
            let Some((_, path)) = self.line_menu.as_ref().filter(|(seq, _)| *seq == line.seq) else { continue };
            let mut buttons: Vec<(usize, f64, f64, String)> = Vec::new();
            let mut x = 0.0;
            for (i, a) in menu_level(&acts, path).iter().enumerate() {
                let bw = width_of(font, &a.label, ts * 0.85) + 12.0;
                if x > 0.0 && x + bw > w {
                    rows.push(ListRow::Menu(std::mem::take(&mut buttons)));
                    x = 0.0;
                }
                buttons.push((i, x, bw, a.label.clone()));
                x += bw + 3.0;
            }
            if !buttons.is_empty() {
                rows.push(ListRow::Menu(buttons));
            }
        }
        if rows.is_empty() && !q.is_empty() {
            let none = format!("No lines from or about \"{}\" on any tab.", self.search.trim());
            for row in flow(font, ts, &[(none, DIM)], w) {
                rows.push(ListRow::Words { row, ping: false, name: None });
            }
        }
        rows
    }

    /// How many rows the list holds.
    fn list_fit(&self, font: &Font, l: &ChatLayout) -> usize {
        ((l.list[3] - 2.0 * 6.0) / (self.row_h(font) + 2.0)).floor().max(1.0) as usize
    }

    /// The rows drawn, `start..end`, of `n` at the scroll.
    fn list_window(&self, n: usize, fit: usize) -> (usize, usize) {
        let end = n - self.scroll.min(n.saturating_sub(fit));
        (end.saturating_sub(fit), end)
    }

    /// A press on the list: a speaker's name opens or closes its line's menu, a menu row opens its level or answers.
    fn click_list(&mut self, s: &dyn ChatState, font: &Font, l: &ChatLayout, x: f64, y: f64) -> ChatRequest {
        let rows = self.list_rows(s, font, l);
        let (start, end) = self.list_window(rows.len(), self.list_fit(font, l));
        let rh = self.row_h(font);
        let i = ((y - l.list[1] - 6.0) / (rh + 2.0)).floor();
        let Some(row) = (i >= 0.0).then(|| start + i as usize).filter(|r| *r < end).map(|r| &rows[r]) else {
            return ChatRequest::None;
        };
        let x = x - l.list[0] - PAD;
        match row {
            ListRow::Words { name: Some((seq, x0, x1)), .. } if x >= *x0 && x < *x1 => {
                let was = self.line_menu.take();
                if was.is_none_or(|(w, _)| w != *seq) {
                    self.line_menu = Some((*seq, Vec::new()));
                }
                ChatRequest::None
            }
            ListRow::Menu(buttons) => {
                let Some((i, ..)) = buttons.iter().find(|(_, bx, bw, _)| x >= *bx && x < bx + bw) else {
                    return ChatRequest::None;
                };
                let Some((seq, mut path)) = self.line_menu.take() else { return ChatRequest::None };
                let Some(line) = self.shown_lines(s).into_iter().find(|l| l.seq == seq) else {
                    return ChatRequest::None;
                };
                let acts = s.line_actions(&line);
                let Some(a) = menu_level(&acts, &path).get(*i) else { return ChatRequest::None };
                if !a.menu.is_empty() {
                    path.push(*i);
                    self.line_menu = Some((seq, path));
                    return ChatRequest::None;
                }
                a.press.clone().map_or(ChatRequest::None, ChatRequest::Line)
            }
            _ => ChatRequest::None,
        }
    }

    fn scale(&self) -> f64 {
        chat_scale_for(self.width.unwrap_or(CHAT_WIDTH_BASE))
    }

    fn text_scale(&self) -> f64 {
        TEXT_SCALE * self.scale()
    }

    fn row_h(&self, font: &Font) -> f64 {
        (font.fnt.fixed_height as f64 * self.text_scale() * 1.35).round()
    }

    /// The open box laid out on a `width` x `height` screen.
    pub fn layout(&self, s: &dyn ChatState, font: &Font, width: f64, height: f64) -> ChatLayout {
        let scale = self.scale();
        let ts = self.text_scale();
        let w = self.width.unwrap_or(CHAT_WIDTH_BASE).min(width - 28.0);
        let list_h = match self.list_height {
            Some(h) => h.clamp(CHAT_LIST_MIN, height * CHAT_LIST_MAX_VH / 100.0),
            None => 220.0f64.min(height * 0.34),
        };
        let (x, y) = (CHAT_LEFT, CHAT_TOP);
        let who_on = s.roster().is_some() && width > WHO_MIN_SCREEN;
        let who_w = if who_on { WHO_W * scale } else { 0.0 };
        let main_w = w - who_w;
        // tabs from the left; the Social button and the channel `+` from the right
        let mut right = x + w - 4.0;
        let social_btn = s.social_pending().map(|_| {
            let bw = width_of(font, "Social", 1.5) + 28.0;
            right -= bw;
            [right, y + 3.0, bw, TAB_H - 5.0]
        });
        let chan_btn = s.channels().map(|_| {
            right -= 24.0;
            [right, y + 3.0, 22.0, TAB_H - 5.0]
        });
        let mut tabs = Vec::new();
        let mut tx = x + 4.0;
        for t in s.tabs().into_iter().filter(|t| t.shown) {
            let tw = width_of(font, &t.label, 1.5) + 14.0 + if t.unread > 0 { 9.0 } else { 0.0 };
            tabs.push((t.id, [tx, y + 4.0, tw, TAB_H - 4.0]));
            tx += tw + 2.0;
        }
        let jump_on = self.unseen > 0 && find_query(&self.search).is_empty();
        let top = y + TAB_H;
        let find_in_who = who_on;
        let find = if find_in_who { [x + main_w, top, who_w, FIND_H] } else { [x, top, main_w, FIND_H] };
        let list_y = if find_in_who { top } else { top + FIND_H };
        let list = [x, list_y, main_w, list_h];
        let jump = jump_on.then_some([x, list_y + list_h, main_w, JUMP_H]);
        let form_y = list_y + list_h + if jump_on { JUMP_H } else { 0.0 };
        let bh = FORM_H - 12.0;
        let close = [x + main_w - 16.0 - 26.0, form_y + 6.0, 26.0, bh];
        let hide = [
            close[0] - 4.0 - (width_of(font, "Hide", 1.5) + 20.0),
            form_y + 6.0,
            width_of(font, "Hide", 1.5) + 20.0,
            bh,
        ];
        let send_w = width_of(font, "Send", 1.5) + 20.0;
        let send = [hide[0] - 4.0 - send_w, form_y + 6.0, send_w, bh];
        let field = [x + 6.0, form_y + 6.0, send[0] - 4.0 - (x + 6.0), bh];
        let bx_h = form_y + FORM_H - y;
        let who = who_on.then_some([x + main_w, top + FIND_H, who_w, bx_h - TAB_H - FIND_H]);
        let mut chans = Vec::new();
        if self.channels_open {
            if let (Some(list), Some(b)) = (s.channels(), chan_btn) {
                let rw = 260.0 * scale;
                let rh = font.fnt.fixed_height as f64 * ts * 2.0 + 10.0;
                for (i, c) in list.into_iter().enumerate() {
                    chans.push((c.id, c.joined, [b[0] + b[2] - rw, top + 2.0 + i as f64 * (rh + 1.0), rw, rh]));
                }
            }
        }
        ChatLayout {
            scale,
            bx: [x, y, w, bx_h],
            tabs,
            chan_btn,
            social_btn,
            find,
            list,
            jump,
            field,
            send,
            hide,
            close,
            who,
            chans,
        }
    }

    /// The list's lines: the tab's, or the search's results from every tab (oldest first, each once).
    fn shown_lines(&self, s: &dyn ChatState) -> Vec<ChatLine> {
        let q = find_query(&self.search);
        if q.is_empty() {
            return s.lines(&s.active());
        }
        let mut out: Vec<ChatLine> = Vec::new();
        for t in s.tabs() {
            for l in s.lines(&t.id) {
                if line_found(&l, &q) && !out.iter().any(|o| o.seq == l.seq) {
                    out.push(l);
                }
            }
        }
        out.sort_by_key(|l| l.seq);
        out
    }

    /// The roster rows the column draws: the room's, or the search's finds among everyone.
    pub fn who_rows(&self, s: &dyn ChatState) -> Vec<RosterRow> {
        let Some(r) = s.roster() else { return Vec::new() };
        let q = find_query(&self.search);
        if q.is_empty() {
            r.rows
        } else {
            let all = if r.all.is_empty() { r.rows } else { r.all };
            all.into_iter().filter(|w| player_found(&w.name, &w.id, &q)).collect()
        }
    }

    /// Counts lines that came in under a reader who scrolled up; call once a frame before drawing.
    pub fn follow(&mut self, s: &dyn ChatState) {
        let tab = s.active();
        let last = s.lines(&tab).last().map_or(0, |l| l.seq);
        if self.seen.0 != tab {
            self.seen = (tab, last);
            self.scroll = 0;
            self.unseen = 0;
            return;
        }
        if last > self.seen.1 {
            if self.scroll > 0 {
                self.unseen += s.lines(&self.seen.0).iter().filter(|l| l.seq > self.seen.1).count();
            }
            self.seen.1 = last;
        }
    }

    fn set_open(&mut self, on: bool) -> ChatRequest {
        self.open = on;
        self.channels_open = false;
        self.menu_for = None;
        self.line_menu = None;
        self.focus = Focus::Field;
        self.scroll = 0;
        self.unseen = 0;
        if on {
            ChatRequest::Open
        } else {
            ChatRequest::Close
        }
    }

    /// A key: Enter opens, sends or (empty) closes; Escape closes; Backspace edits the field in focus.
    pub fn key_down(&mut self, s: &dyn ChatState, code: &str) -> ChatRequest {
        if !self.open {
            return if code == "Enter" && !self.hidden { self.set_open(true) } else { ChatRequest::None };
        }
        match code {
            "Escape" => {
                if self.channels_open {
                    self.channels_open = false;
                    return ChatRequest::None;
                }
                self.set_open(false)
            }
            "Enter" if self.focus == Focus::Search => {
                self.focus = Focus::Field;
                ChatRequest::None
            }
            "Enter" => {
                let text = std::mem::take(&mut self.input).trim().to_string();
                let req = if text.is_empty() { ChatRequest::None } else { ChatRequest::Send { tab: s.active(), text } };
                self.set_open(false);
                if req == ChatRequest::None {
                    ChatRequest::Close
                } else {
                    req
                }
            }
            "Backspace" => {
                match self.focus {
                    Focus::Field => self.input.pop(),
                    Focus::Search => self.search.pop(),
                };
                ChatRequest::None
            }
            "Tab" => ChatRequest::None,
            "PageUp" => {
                self.scroll += 5;
                ChatRequest::None
            }
            "PageDown" => {
                self.scroll = self.scroll.saturating_sub(5);
                if self.scroll == 0 {
                    self.unseen = 0;
                }
                ChatRequest::None
            }
            _ => ChatRequest::None,
        }
    }

    /// Typed text into the field in focus, each field held to its bound.
    pub fn type_text(&mut self, text: &str) {
        let (f, max) = match self.focus {
            Focus::Field => (&mut self.input, CHAT_MAX),
            Focus::Search => (&mut self.search, CHAT_FIND_MAX),
        };
        for c in text.chars().filter(|c| !c.is_control()) {
            if f.chars().count() >= max {
                break;
            }
            f.push(c);
        }
    }

    /// The wheel over the list: up is older.
    pub fn wheel(&mut self, dir: i32) {
        if dir < 0 {
            self.scroll += 3;
        } else {
            self.scroll = self.scroll.saturating_sub(3);
            if self.scroll == 0 {
                self.unseen = 0;
            }
        }
    }

    /// A press at window `(x, y)`.
    pub fn click(&mut self, s: &dyn ChatState, font: &Font, width: f64, height: f64, x: f64, y: f64) -> ChatRequest {
        if !self.open {
            return self.click_closed(s, font, x, y);
        }
        let l = self.layout(s, font, width, height);
        for (id, joined, r) in &l.chans {
            if in_box(*r, x, y) {
                return ChatRequest::Channel { id: id.clone(), join: !joined };
            }
        }
        if !in_box(l.bx, x, y) {
            return ChatRequest::None;
        }
        if l.chan_btn.is_some_and(|r| in_box(r, x, y)) {
            self.channels_open = !self.channels_open;
            return ChatRequest::None;
        }
        self.channels_open = false;
        if l.social_btn.is_some_and(|r| in_box(r, x, y)) {
            return ChatRequest::Social;
        }
        for (id, r) in &l.tabs {
            if in_box(*r, x, y) {
                self.search.clear();
                return ChatRequest::Tab(id.clone());
            }
        }
        if l.jump.is_some_and(|r| in_box(r, x, y)) {
            self.scroll = 0;
            self.unseen = 0;
            return ChatRequest::None;
        }
        if in_box(l.find, x, y) {
            let clear = [l.find[0] + l.find[2] - 22.0, l.find[1], 22.0, l.find[3]];
            if !self.search.is_empty() && in_box(clear, x, y) {
                self.search.clear();
            }
            self.focus = Focus::Search;
            return ChatRequest::None;
        }
        if in_box(l.field, x, y) {
            self.focus = Focus::Field;
            return ChatRequest::None;
        }
        if in_box(l.send, x, y) {
            let text = std::mem::take(&mut self.input).trim().to_string();
            // the touch layer's Send keeps the panel open: the next line is likely
            return if text.is_empty() { ChatRequest::None } else { ChatRequest::Send { tab: s.active(), text } };
        }
        if in_box(l.hide, x, y) {
            self.hidden = true;
            self.set_open(false);
            return ChatRequest::Hide;
        }
        if in_box(l.close, x, y) {
            return self.set_open(false);
        }
        if let Some(who) = l.who {
            if in_box(who, x, y) {
                return self.click_who(s, font, who, x, y);
            }
        }
        if in_box(l.list, x, y) {
            return self.click_list(s, font, &l, x, y);
        }
        ChatRequest::None
    }

    fn who_row_h(&self, font: &Font) -> f64 {
        (font.fnt.fixed_height as f64 * self.text_scale() * 0.9 * 1.4).round()
    }

    fn click_who(&mut self, s: &dyn ChatState, font: &Font, who: [f64; 4], x: f64, y: f64) -> ChatRequest {
        let rh = self.who_row_h(font);
        let mut ry = who[1] + rh + 4.0;
        let bottom = who[1] + who[3] - rh;
        for r in self.who_rows(s) {
            // the draw stops here too: a row it never drew answers nothing
            if ry > bottom {
                break;
            }
            let acts = if r.me { Vec::new() } else { s.row_actions(&r.id) };
            if y >= ry && y < ry + rh {
                if !acts.is_empty() {
                    self.menu_for = if self.menu_for.as_deref() == Some(&r.id) { None } else { Some(r.id.clone()) };
                }
                return ChatRequest::None;
            }
            ry += rh;
            if self.menu_for.as_deref() == Some(&r.id) {
                for (i, a) in acts.iter().enumerate() {
                    let bh = if a.enabled || a.why.is_empty() { rh } else { rh * 2.0 };
                    if y >= ry && y < ry + bh && x >= who[0] + 6.0 {
                        if !a.enabled {
                            return ChatRequest::None;
                        }
                        self.menu_for = None;
                        return ChatRequest::RowAction { peer: r.id.clone(), index: i };
                    }
                    ry += bh + 2.0;
                }
            }
        }
        ChatRequest::None
    }

    fn closed_buttons(&self, s: &dyn ChatState, font: &Font) -> Vec<(ChatRequest, [f64; 4])> {
        let mut y = CHAT_TOP + self.peek_height(s, font);
        let mut out = Vec::new();
        if let Some(_label) = s.here() {
            out.push((ChatRequest::PlayHere, [CHAT_LEFT, y, 150.0, 28.0]));
            y += 32.0;
        }
        let mut x = CHAT_LEFT;
        if self.hidden {
            let w = width_of(font, "Chat", 1.5) + 20.0;
            out.push((ChatRequest::Show, [x, y, w, 28.0]));
            x += w + 6.0;
        } else if s.touch() {
            let w = width_of(font, "Chat", 1.5) + 20.0;
            out.push((ChatRequest::Open, [x, y, w, 28.0]));
            x += w + 6.0;
        }
        if s.social_pending().is_some() {
            out.push((ChatRequest::Social, [x, y, width_of(font, "Social", 1.5) + 28.0, 28.0]));
        }
        out
    }

    fn peek_height(&self, s: &dyn ChatState, font: &Font) -> f64 {
        if self.hidden {
            return 0.0;
        }
        let rh = self.row_h(font);
        let w = self.width.unwrap_or(CHAT_WIDTH_BASE);
        let rows: usize =
            s.peek().iter().map(|(l, _)| flow(font, self.text_scale(), &pieces(s, l, false), w).len()).sum();
        let hint = if s.touch() { 0.0 } else { rh + 4.0 };
        let status = if s.status().is_empty() { 0.0 } else { rh };
        rows as f64 * (rh + 3.0) + hint + status
    }

    fn click_closed(&mut self, s: &dyn ChatState, font: &Font, x: f64, y: f64) -> ChatRequest {
        for (req, r) in self.closed_buttons(s, font) {
            if in_box(r, x, y) {
                return match req {
                    ChatRequest::Show => {
                        self.hidden = false;
                        ChatRequest::Show
                    }
                    ChatRequest::Open => self.set_open(true),
                    r => r,
                };
            }
        }
        ChatRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn ChatState, font: &Font, width: f64, height: f64) {
        self.follow(s);
        if self.open {
            self.draw_open(out, s, font, width, height);
        } else {
            self.draw_closed(out, s, font);
        }
    }

    fn draw_closed(&self, out: &mut Quads, s: &dyn ChatState, font: &Font) {
        let ts = self.text_scale();
        let rh = self.row_h(font);
        let w = self.width.unwrap_or(CHAT_WIDTH_BASE);
        let mut y = CHAT_TOP;
        if !self.hidden {
            for (line, a) in s.peek() {
                for row in flow(font, ts, &pieces(s, &line, false), w) {
                    for (x, t, c) in row {
                        say(out, font, &t, CHAT_LEFT + x, y, ts, alpha(c, a));
                    }
                    y += rh + 3.0;
                }
            }
            if !s.touch() {
                say(out, font, "Enter to chat", CHAT_LEFT, y + 4.0, ts * 0.85, alpha(DIM, 0.75));
                y += rh + 4.0;
            }
            let st = s.status();
            if !st.is_empty() {
                say(out, font, &st, CHAT_LEFT, y, ts * 0.85, DIM);
            }
        }
        for (req, r) in self.closed_buttons(s, font) {
            match req {
                ChatRequest::PlayHere => button(out, font, r, &s.here().unwrap_or_default(), 1.5, true),
                ChatRequest::Show | ChatRequest::Open => button(out, font, r, "Chat", 1.5, true),
                ChatRequest::Social => self.social_button(out, s, font, r),
                _ => {}
            }
        }
    }

    fn social_button(&self, out: &mut Quads, s: &dyn ChatState, font: &Font, r: [f64; 4]) {
        fill(out, r, IRON);
        let th = font.fnt.fixed_height as f64 * 1.5;
        say(out, font, "Social", r[0] + 8.0, r[1] + (r[3] - th) / 2.0, 1.5, BONE);
        let n = s.social_pending().unwrap_or(0);
        if n > 0 {
            let t = n.to_string();
            let bw = width_of(font, &t, 1.5) + 6.0;
            let b = [r[0] + r[2] - bw - 3.0, r[1] + 3.0, bw, r[3] - 6.0];
            fill(out, b, BADGE_RED);
            say(out, font, &t, b[0] + 3.0, b[1] + (b[3] - th) / 2.0, 1.5, hex(0xf6efe2));
        }
    }

    fn draw_open(&mut self, out: &mut Quads, s: &dyn ChatState, font: &Font, width: f64, height: f64) {
        let l = self.layout(s, font, width, height);
        let ts = self.text_scale();
        let rh = self.row_h(font);
        let fh = font.fnt.fixed_height as f64;
        fill(out, l.bx, BOX_BG);
        frame(out, l.bx, IRON);
        // the tab bar
        let active = s.active();
        let tabs = s.tabs();
        fill(out, [l.bx[0], l.bx[1] + TAB_H - 1.0, l.bx[2], 1.0], IRON);
        for (id, r) in &l.tabs {
            let Some(t) = tabs.iter().find(|t| &t.id == id) else { continue };
            let on = *id == active;
            say(out, font, &t.label, r[0] + 7.0, r[1] + (r[3] - fh * 1.5) / 2.0, 1.5, if on { BONE } else { DIM });
            if on {
                fill(out, [r[0], r[1] + r[3] - 3.0, r[2], 2.0], BRASS);
            }
            if t.unread > 0 {
                let dot = if t.pings > 0 { hex(0xffc845) } else { BRASS };
                fill(out, [r[0] + r[2] - 13.0, r[1] + r[3] / 2.0 - 4.0, 7.0, 7.0], dot);
            }
        }
        if let Some(r) = l.chan_btn {
            button(out, font, r, "+", 1.5, true);
        }
        if let Some(r) = l.social_btn {
            self.social_button(out, s, font, r);
        }
        // the search strip
        let q = find_query(&self.search);
        let fr = l.find;
        fill(out, [fr[0], fr[1] + fr[3] - 1.0, fr[2], 1.0], IRON);
        let field = [fr[0] + 6.0, fr[1] + 3.0, fr[2] - 12.0 - if q.is_empty() { 0.0 } else { 22.0 }, fr[3] - 6.0];
        fill(out, field, INK);
        frame(out, field, if self.focus == Focus::Search { BRASS } else { IRON });
        let st = ts * 0.85;
        let fy = field[1] + (field[3] - fh * st) / 2.0;
        if self.search.is_empty() {
            say(out, font, "Find a player", field[0] + 5.0, fy, st, DIM);
        } else {
            say(out, font, &cut(font, &self.search, field[2] - 10.0, st), field[0] + 5.0, fy, st, BONE);
            say(out, font, "X", fr[0] + fr[2] - 18.0, fy, st, BONE);
        }
        // the conversation, or the search's results, and how many the search found
        let lines = self.shown_lines(s);
        if !q.is_empty() {
            let said = if lines.len() == 1 { "1 line".to_string() } else { format!("{} lines", lines.len()) };
            let sw = width_of(font, &said, st);
            if sw < field[2] / 2.0 {
                fill(out, [field[0] + field[2] - sw - 8.0, field[1] + 1.0, sw + 7.0, field[3] - 2.0], INK);
                say(out, font, &said, field[0] + field[2] - sw - 5.0, fy, st, DIM);
            }
        }
        let rows = self.list_rows(s, font, &l);
        let fit = self.list_fit(font, &l);
        self.scroll = self.scroll.min(rows.len().saturating_sub(fit));
        let (start, end) = self.list_window(rows.len(), fit);
        let mut y = l.list[1] + 6.0;
        for row in &rows[start..end] {
            match row {
                ListRow::Words { row, ping, .. } => {
                    if *ping {
                        fill(
                            out,
                            [l.list[0] + 2.0, y - 1.0, l.list[2] - 4.0, rh + 2.0],
                            [1.0, 200.0 / 255.0, 70.0 / 255.0, 0.16],
                        );
                        fill(out, [l.list[0] + 2.0, y - 1.0, 3.0, rh + 2.0], hex(0xffc845));
                    }
                    for (x, t, c) in row {
                        draw_text(out, font, &plain(t), l.list[0] + PAD + x, y + (rh - fh * ts) / 2.0, ts, *c);
                    }
                }
                // `.dfchat-linemenu`: the menu's buttons in a wrapping row under the line
                ListRow::Menu(buttons) => {
                    for (_, x, w, label) in buttons {
                        button(out, font, [l.list[0] + PAD + x, y, *w, rh], label, ts * 0.85, true);
                    }
                }
            }
            y += rh + 2.0;
        }
        if rows.len() > fit {
            let bar_h = (l.list[3] * fit as f64 / rows.len() as f64).max(8.0);
            let top = l.list[1] + (l.list[3] - bar_h) * start as f64 / (rows.len() - fit) as f64;
            fill(out, [l.list[0] + l.list[2] - 4.0, top, 2.0, bar_h], alpha(BONE, 0.4));
        }
        if let Some(j) = l.jump {
            fill(out, j, IRON);
            let t = format!("{} new. Jump to newest", self.unseen);
            say(out, font, &t, j[0] + PAD, j[1] + (j[3] - fh * st) / 2.0, st, BONE);
        }
        // the field and its buttons
        fill(out, [l.list[0], l.field[1] - 6.0, l.list[2], 1.0], IRON);
        fill(out, l.field, INK);
        frame(out, l.field, if self.focus == Focus::Field { BRASS } else { IRON });
        let fy = l.field[1] + (l.field[3] - fh * ts) / 2.0;
        if self.input.is_empty() {
            let on = tabs.iter().find(|t| t.id == active);
            let ph = on.map_or("Say something".to_string(), |t| {
                format!("Say something - {}", t.place.clone().unwrap_or_else(|| t.label.clone()))
            });
            say(out, font, &cut(font, &ph, l.field[2] - 12.0, ts), l.field[0] + 6.0, fy, ts, DIM);
        } else {
            // the caret stays in view: the field shows the end of a long line
            let mut shown: String = plain(&self.input);
            while !shown.is_empty() && width_of(font, &shown, ts) > l.field[2] - 16.0 {
                shown.remove(0);
            }
            let tw = say(out, font, &shown, l.field[0] + 6.0, fy, ts, BONE);
            if self.focus == Focus::Field {
                fill(out, [l.field[0] + 7.0 + tw, fy, 2.0, fh * ts], BONE);
            }
        }
        button(out, font, l.send, "Send", 1.5, true);
        button(out, font, l.hide, "Hide", 1.5, true);
        button(out, font, l.close, "X", 1.5, true);
        if let Some(who) = l.who {
            self.draw_who(out, s, font, who);
        }
        // the channel menu stands over everything
        if let Some(list) = s.channels() {
            for ((_, joined, r), c) in l.chans.iter().zip(list) {
                fill(out, *r, hex(0x1a1e24));
                frame(out, *r, IRON);
                say(out, font, if *joined { "+" } else { " " }, r[0] + 6.0, r[1] + 5.0, ts * 0.85, BRASS);
                say(out, font, &c.name, r[0] + 22.0, r[1] + 5.0, ts * 0.85, BONE);
                let hint = cut(font, &c.hint, r[2] - 28.0, ts * 0.7);
                say(out, font, &hint, r[0] + 22.0, r[1] + 7.0 + fh * ts * 0.85, ts * 0.7, DIM);
            }
        }
    }

    fn draw_who(&self, out: &mut Quads, s: &dyn ChatState, font: &Font, who: [f64; 4]) {
        let Some(r) = s.roster() else { return };
        fill(out, [who[0], who[1] - FIND_H, 1.0, who[3] + FIND_H], IRON);
        let ts = self.text_scale() * 0.9;
        let rh = self.who_row_h(font);
        let fh = font.fnt.fixed_height as f64;
        let q = find_query(&self.search);
        let rows = self.who_rows(s);
        let head = if q.is_empty() {
            roster_title(r.total, &r.label)
        } else {
            format!("{} \u{2014} {} of {}", r.label, rows.len(), r.total)
        };
        let x = who[0] + 6.0;
        let w = who[2] - 10.0;
        say(out, font, &cut(font, &head, w, ts * 0.85), x, who[1] + 4.0, ts * 0.85, DIM);
        let mut y = who[1] + rh + 4.0;
        let bottom = who[1] + who[3] - rh;
        // a tag is drawn only beside a name another row shares
        let lower: Vec<String> = rows.iter().map(|r| r.name.to_lowercase()).collect();
        for (i, row) in rows.iter().enumerate() {
            if y > bottom {
                break;
            }
            let dup = lower.iter().filter(|n| **n == lower[i]).count() > 1;
            let mut tail = String::new();
            if !row.guild.is_empty() {
                tail.push(' ');
                tail.push_str(&row.guild);
            }
            if dup {
                tail.push_str(&format!(" #{}", tag_of(&row.id)));
            }
            let tw = width_of(font, &tail, ts);
            let ink = s.name_color(&row.id).unwrap_or(if row.me { hex(0xe8cf86) } else { BONE });
            let ty = y + (rh - fh * ts) / 2.0;
            let nw = say(out, font, &cut(font, &row.name, w - tw, ts), x, ty, ts, ink);
            if !tail.is_empty() {
                say(out, font, &tail, x + nw, ty, ts, DIM);
            }
            y += rh;
            if self.menu_for.as_deref() == Some(&row.id) {
                for a in s.row_actions(&row.id) {
                    let bh = if a.enabled || a.why.is_empty() { rh } else { rh * 2.0 };
                    let b = [x, y, w, bh];
                    fill(out, b, if a.enabled { IRON } else { alpha(IRON, 0.5) });
                    say(
                        out,
                        font,
                        &cut(font, &a.label, w - 8.0, ts * 0.85),
                        x + 4.0,
                        y + 3.0,
                        ts * 0.85,
                        if a.enabled { BONE } else { DIM },
                    );
                    if !a.enabled && !a.why.is_empty() {
                        say(out, font, &cut(font, &a.why, w - 8.0, ts * 0.75), x + 4.0, y + rh + 1.0, ts * 0.75, DIM);
                    }
                    y += bh + 2.0;
                }
            }
        }
        let shown = rows.len();
        let more = if !q.is_empty() {
            if rows.is_empty() {
                "No one here by that name".to_string()
            } else {
                String::new()
            }
        } else if r.total > shown {
            format!("+{} more", r.total - shown)
        } else {
            String::new()
        };
        if !more.is_empty() {
            say(out, font, &cut(font, &more, w, ts * 0.85), x, (y + 2.0).min(who[1] + who[3] - rh), ts * 0.85, DIM);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dfo_assets::fnt::{FntFile, FntGlyph};
    use dfo_ui::TexId;

    pub(crate) fn font() -> Font {
        let glyphs = (0..240).map(|_| FntGlyph { width: 4, data: vec![0; 32] }).collect();
        Font { fnt: FntFile { fixed_width: 5, fixed_height: 7, glyphs }, tex: TexId(0) }
    }

    struct Log;
    impl ChatState for Log {
        fn tabs(&self) -> Vec<ChatTab> {
            CHAT_TABS
                .iter()
                .map(|(id, label, hint)| ChatTab {
                    id: id.to_string(),
                    label: label.to_string(),
                    hint: hint.to_string(),
                    shown: matches!(*id, "world" | "region" | "trade" | "local"),
                    unread: u32::from(*id == "trade"),
                    ..ChatTab::default()
                })
                .collect()
        }
        fn active(&self) -> String {
            "world".into()
        }
        fn lines(&self, tab: &str) -> Vec<ChatLine> {
            let mk = |seq, name: &str, text: &str| ChatLine {
                seq,
                tab: tab.into(),
                id: format!("acct-{name}"),
                name: name.into(),
                text: text.into(),
                ..ChatLine::default()
            };
            if tab == "world" {
                vec![mk(1, "Ada", "hello there"), mk(2, "Bo", "hi Ada")]
            } else if tab == "trade" {
                vec![mk(3, "Cy", "selling a sword")]
            } else {
                vec![]
            }
        }
        fn roster(&self) -> Option<Roster> {
            let row = |n: &str| RosterRow { id: format!("acct-{n}"), name: n.into(), ..RosterRow::default() };
            Some(Roster { rows: vec![row("Ada"), row("Bo")], all: vec![], total: 2, label: "Online".into() })
        }
        fn row_actions(&self, _peer: &str) -> Vec<RowAction> {
            vec![
                RowAction { label: "Add friend".into(), enabled: true, why: String::new() },
                RowAction { label: "Invite".into(), enabled: false, why: "the party is full".into() },
            ]
        }
        fn channels(&self) -> Option<Vec<Channel>> {
            Some(vec![Channel { id: "trade".into(), name: "Trade".into(), hint: "Buy".into(), joined: true }])
        }
        fn social_pending(&self) -> Option<u32> {
            Some(2)
        }
    }

    fn mid(r: [f64; 4]) -> (f64, f64) {
        (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    }

    #[test]
    fn tags_and_search() {
        assert_eq!(tag_of("").len(), 4);
        assert_eq!(tag_of(""), tag_of(""));
        assert_ne!(tag_of("a"), tag_of("b"));
        assert_eq!(find_query("  AdA  "), "ada");
        assert!(player_found("Adamant", "x", "ada"));
        assert!(player_found("Zed", "acct", &format!("#{}", &tag_of("acct")[..2])));
        assert!(!player_found("Zed", "acct", "#"));
        let l = ChatLine { name: "Bo".into(), text: "hi Ada".into(), ..ChatLine::default() };
        assert!(line_found(&l, "ada"));
        assert!(!line_found(&ChatLine { system: true, ..l }, "ada"));
        assert_eq!(roster_title(3, "Online"), "Online \u{2014} 3");
        assert_eq!(chat_fit(1280.0, None), "beside");
        assert_eq!(chat_fit(839.0, None), "below");
        assert_eq!(chat_fit(840.0, None), "beside");
        assert_eq!(chat_scale_for(1000.0), CHAT_SCALE_MAX);
        assert!(help_lines().len() > 20 && help_lines()[0] == "Chat commands:");
    }

    #[test]
    fn keys_open_send_and_close() {
        let mut p = ChatPanel::default();
        assert_eq!(p.key_down(&Log, "Enter"), ChatRequest::Open);
        p.type_text("hello\u{7}");
        assert_eq!(p.input, "hello");
        assert_eq!(p.key_down(&Log, "Enter"), ChatRequest::Send { tab: "world".into(), text: "hello".into() });
        assert!(!p.open);
        p.key_down(&Log, "Enter");
        assert_eq!(p.key_down(&Log, "Enter"), ChatRequest::Close);
        p.open = true;
        p.type_text(&"x".repeat(300));
        assert_eq!(p.input.len(), CHAT_MAX);
        assert_eq!(p.key_down(&Log, "Escape"), ChatRequest::Close);
    }

    #[test]
    fn presses_answer_their_requests() {
        let f = font();
        let (w, h) = (1280.0, 800.0);
        let mut p = ChatPanel { open: true, ..ChatPanel::default() };
        let l = p.layout(&Log, &f, w, h);
        assert_eq!(l.tabs.len(), 4);
        let (x, y) = mid(l.tabs[2].1);
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Tab("trade".into()));
        let (x, y) = mid(l.social_btn.unwrap());
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Social);
        let (x, y) = mid(l.chan_btn.unwrap());
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::None);
        let l2 = p.layout(&Log, &f, w, h);
        let (x, y) = mid(l2.chans[0].2);
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Channel { id: "trade".into(), join: false });
        p.input = "hi".into();
        let (x, y) = mid(l.send);
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Send { tab: "world".into(), text: "hi".into() });
        assert!(p.open);
        // a roster row opens its menu; the enabled action answers, the refused one does not
        let who = l.who.unwrap();
        let rh = p.who_row_h(&f);
        let row_y = who[1] + rh + 4.0 + rh / 2.0;
        assert_eq!(p.click(&Log, &f, w, h, who[0] + 20.0, row_y), ChatRequest::None);
        assert_eq!(p.menu_for.as_deref(), Some("acct-Ada"));
        assert_eq!(
            p.click(&Log, &f, w, h, who[0] + 20.0, row_y + rh),
            ChatRequest::RowAction { peer: "acct-Ada".into(), index: 0 }
        );
        p.menu_for = Some("acct-Ada".into());
        assert_eq!(p.click(&Log, &f, w, h, who[0] + 20.0, row_y + 2.0 * rh + 2.0), ChatRequest::None);
        let (x, y) = mid(l.hide);
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Hide);
        assert!(p.hidden && !p.open);
        // closed and hidden: the Chat button shows it again
        let b = p.closed_buttons(&Log, &f);
        let (x, y) = mid(b[0].1);
        assert_eq!(p.click(&Log, &f, w, h, x, y), ChatRequest::Show);
        assert!(!p.hidden);
    }

    #[test]
    fn a_speakers_name_opens_the_lines_menu_and_its_levels() {
        struct Menu;
        impl ChatState for Menu {
            fn tabs(&self) -> Vec<ChatTab> {
                Log.tabs()
            }
            fn active(&self) -> String {
                Log.active()
            }
            fn lines(&self, tab: &str) -> Vec<ChatLine> {
                Log.lines(tab)
            }
            fn line_actions(&self, line: &ChatLine) -> Vec<LineAct> {
                let rows = crate::chat_safety::staff_rows(&["mute"], &line.id, true, "", &line.name, false, false);
                crate::chat_safety::line_acts(&line.id, Some(rows), &[], false)
            }
        }
        let f = font();
        let (w, h) = (1280.0, 800.0);
        let mut p = ChatPanel { open: true, ..ChatPanel::default() };
        let l = p.layout(&Menu, &f, w, h);
        let rows = p.list_rows(&Menu, &f, &l);
        let name_of = |rows: &[ListRow], seq: u64| {
            rows.iter().enumerate().find_map(|(i, r)| match r {
                ListRow::Words { name: Some((s, x0, _)), .. } if *s == seq => Some((i, *x0)),
                _ => None,
            })
        };
        let (start, _) = p.list_window(rows.len(), p.list_fit(&f, &l));
        let rh = p.row_h(&f);
        let row_y = |i: usize| l.list[1] + 6.0 + (i - start) as f64 * (rh + 2.0) + 2.0;
        let (i, x0) = name_of(&rows, 2).expect("Bo's line has a name to press");
        assert_eq!(p.click(&Menu, &f, w, h, l.list[0] + PAD + x0 + 1.0, row_y(i)), ChatRequest::None);
        assert_eq!(p.line_menu, Some((2, vec![])));
        // the menu's row under the line: Mute... opens its lengths in place
        let rows = p.list_rows(&Menu, &f, &l);
        let at = |rows: &[ListRow]| rows.iter().position(|r| matches!(r, ListRow::Menu(_))).unwrap();
        let m = at(&rows);
        assert_eq!(p.click(&Menu, &f, w, h, l.list[0] + PAD + 2.0, row_y(m)), ChatRequest::None);
        assert_eq!(p.line_menu, Some((2, vec![0])));
        let rows = p.list_rows(&Menu, &f, &l);
        let m = at(&rows);
        let want = LinePress::Staff(crate::chat_safety::StaffPress::Mute { sub: "acct-Bo".into(), minutes: 30 });
        assert_eq!(p.click(&Menu, &f, w, h, l.list[0] + PAD + 2.0, row_y(m)), ChatRequest::Line(want));
        assert_eq!(p.line_menu, None);
        // the same name pressed twice closes the menu
        p.click(&Menu, &f, w, h, l.list[0] + PAD + x0 + 1.0, row_y(i));
        p.click(&Menu, &f, w, h, l.list[0] + PAD + x0 + 1.0, row_y(i));
        assert_eq!(p.line_menu, None);
    }

    #[test]
    fn search_reads_every_tab_and_the_roster() {
        let mut p = ChatPanel { open: true, search: "cy".into(), ..ChatPanel::default() };
        let lines = p.shown_lines(&Log);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].tab, "trade");
        p.search = "bo".into();
        assert_eq!(p.who_rows(&Log).len(), 1);
        let mut q = Quads::new();
        p.draw(&mut q, &Log, &font(), 1280.0, 800.0);
        assert!(!q.is_empty());
    }

    #[test]
    fn unseen_counts_only_under_a_scrolled_reader() {
        struct Grow(u64);
        impl ChatState for Grow {
            fn tabs(&self) -> Vec<ChatTab> {
                vec![]
            }
            fn active(&self) -> String {
                "world".into()
            }
            fn lines(&self, _tab: &str) -> Vec<ChatLine> {
                (1..=self.0).map(|seq| ChatLine { seq, ..ChatLine::default() }).collect()
            }
        }
        let mut p = ChatPanel::default();
        p.follow(&Grow(3));
        p.follow(&Grow(5));
        assert_eq!(p.unseen, 0);
        p.scroll = 2;
        p.follow(&Grow(7));
        assert_eq!(p.unseen, 2);
    }
}
