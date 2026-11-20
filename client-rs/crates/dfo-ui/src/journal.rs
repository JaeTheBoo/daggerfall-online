//! The quest journal and notebook, ported from `src/ui/quest/questJournal.js` (DaggerfallQuestJournalWindow.cs):
//! LGBK00I0, the four pages (active quests, finished quests, notebook, messages) cycled by the dialog button, the
//! arrows that step one ENTRY, the move and remove confirmation, and the active quest's find-place offer.
//!
//! The entries come from the caller through [`JournalState`]; every change to them (move, remove, add a note, go to
//! a place) is answered as a [`JournalIntent`] for the caller to make. Departures: no hover tooltips (the dialog and
//! title tips); the note field is the caller's input box ([`JournalIntent::EnterNote`]).

use crate::hud::Art;
use crate::msgbox::{
    draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    DEFAULT_HIGHLIGHT_COLOR,
};
use crate::native::{draw_img, Metrics, DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR};
use crate::text::{draw_text, measure_text, shadow_text, Font, Label};
use crate::Quads;

/// `JOURNAL_RECTS` (x, y, w, h).
pub mod rects {
    pub const DIALOG: [f64; 4] = [32.0, 187.0, 68.0, 10.0];
    pub const UP_ARROW: [f64; 4] = [181.0, 188.0, 13.0, 7.0];
    pub const DOWN_ARROW: [f64; 4] = [209.0, 188.0, 13.0, 7.0];
    pub const EXIT: [f64; 4] = [278.0, 187.0, 30.0, 9.0];
    pub const TITLE: [f64; 4] = [30.0, 22.0, 238.0, 16.0];
    pub const LOG: [f64; 4] = [30.0, 38.0, 238.0, 138.0];
}

/// PlayerNotebook's MaxLinesQuests and MaxLinesSmall.
pub const MAX_LINES_QUESTS: usize = 20;
pub const MAX_LINES_SMALL: usize = 28;
const TEXT_SCALE_SMALL: f64 = 0.8;
/// TextLabel.ShadowColor (0, 0.2, 0.5) under the title.
const TITLE_SHADOW: [f64; 4] = [0.0, 0.2, 0.5, 1.0];

fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// `JOURNAL_MODES`, in cycle order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMode {
    ActiveQuests,
    FinishedQuests,
    Notebook,
    Messages,
}

impl JournalMode {
    pub fn title(self) -> &'static str {
        match self {
            JournalMode::ActiveQuests => "Active Quests",
            JournalMode::FinishedQuests => "Finished Quests",
            JournalMode::Notebook => "Notebook",
            JournalMode::Messages => "Messages",
        }
    }

    fn next(self) -> JournalMode {
        match self {
            JournalMode::ActiveQuests => JournalMode::FinishedQuests,
            JournalMode::FinishedQuests => JournalMode::Notebook,
            JournalMode::Notebook => JournalMode::Messages,
            JournalMode::Messages => JournalMode::ActiveQuests,
        }
    }

    fn quests(self) -> bool {
        matches!(self, JournalMode::ActiveQuests | JournalMode::FinishedQuests)
    }

    pub fn max_lines(self) -> usize {
        if self.quests() {
            MAX_LINES_QUESTS
        } else {
            MAX_LINES_SMALL
        }
    }

    pub fn text_scale(self) -> f64 {
        if self.quests() {
            1.0
        } else {
            TEXT_SCALE_SMALL
        }
    }
}

/// A token's formatting, as the quest machine and the notebook store them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Text,
    NewLine,
    Highlight,
    Question,
    Answer,
    /// Anything else: emits no line.
    Other,
}

impl TokenKind {
    /// `JOURNAL_COLORS`: highlight is this window's white override; answer is DaggerfallDefaultInputTextColor.
    pub fn color(self) -> [f64; 4] {
        match self {
            TokenKind::Highlight => [1.0, 1.0, 1.0, 1.0],
            TokenKind::Question => [0.698, 0.812, 1.0, 1.0],
            TokenKind::Answer => [227.0 / 255.0, 223.0 / 255.0, 0.0, 1.0],
            _ => DEFAULT_TEXT_COLOR,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct JournalToken {
    pub kind: TokenKind,
    pub text: String,
}

/// The entries behind each page: active quests' log messages, the notebook's finished quests, notes and messages.
pub trait JournalState {
    fn entries(&self, mode: JournalMode) -> Vec<Vec<JournalToken>>;
}

/// What a press asks of the caller. Sounds are the JS's: OpenBook on a page change, PageTurn on the arrows and on
/// an edit, ButtonClick on Close.
#[derive(Debug, Clone, PartialEq)]
pub enum JournalIntent {
    None,
    /// ButtonClick, and close the journal.
    Close,
    /// OpenBook: the page changed.
    PageChanged,
    /// PageTurn (an arrow, moved or not).
    PageTurn,
    /// An active quest was clicked: the caller runs HandleQuestClicks' gates and, to offer the trip, calls
    /// [`QuestJournal::offer_find`] (the strings are DFU's English Internal_Strings rows).
    QuestClicked(usize),
    /// Move entry `src` to `dst` on the current page's list; PageTurn.
    Move {
        src: usize,
        dst: usize,
    },
    /// Remove entry `i`; PageTurn.
    Remove(usize),
    /// Open the note field ("Enter your note:", 70 characters); add the note at `at` if one is typed.
    EnterNote {
        at: i32,
    },
    /// Close the journal and open the travel map on the offered place.
    GotoPlace,
}

/// One drawn line of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct PageLine {
    pub text: String,
    pub color: [f64; 4],
}

struct Confirm {
    rows: Vec<BoxRow>,
    remove: bool,
}

/// `QuestJournalWindow`.
pub struct QuestJournal {
    pub mode: JournalMode,
    pub current: usize,
    pub selected: Option<i32>,
    confirm: Option<Confirm>,
    find_rows: Option<Vec<BoxRow>>,
    line_height: f64,
    boxed: Option<BoxLayout>,
}

/// `pageLines`: the lines from the current entry on, up to the page's max, each entry followed by a blank line;
/// with the line-to-entry map (between-entry blanks of the notebook pages map to -1, -2, ...).
pub fn page_lines(entries: &[Vec<JournalToken>], mode: JournalMode, current: usize) -> (Vec<PageLine>, Vec<i32>) {
    let max = mode.max_lines();
    let (mut out, mut map, mut boundary) = (Vec::new(), Vec::new(), 0);
    for (i, entry) in entries.iter().enumerate().skip(current) {
        if out.len() >= max {
            break;
        }
        for t in entry {
            if out.len() >= max {
                break;
            }
            if t.kind != TokenKind::Other {
                out.push(PageLine { text: t.text.clone(), color: t.kind.color() });
                map.push(i as i32);
            }
        }
        if out.len() >= max {
            break;
        }
        out.push(PageLine { text: String::new(), color: DEFAULT_TEXT_COLOR });
        boundary -= 1;
        map.push(if mode == JournalMode::ActiveQuests { i as i32 } else { boundary });
    }
    (out, map)
}

impl QuestJournal {
    /// The caller plays OpenBook on open.
    pub fn new(mode: JournalMode) -> QuestJournal {
        QuestJournal { mode, current: 0, selected: None, confirm: None, find_rows: None, line_height: 0.0, boxed: None }
    }

    /// Offer the find-place box (CreateDialogBox "confirmFind") for a quest place the caller found can be shown.
    pub fn offer_find(&mut self, location: &str, region: &str) {
        let r = |t: &str, center: bool| BoxRow { text: t.into(), center, highlight: false };
        let entry = format!("{location} in {region} province");
        self.find_rows = Some(vec![
            r("Travel to location", true),
            r("Do you want to open the world map to travel to:", false),
            r("", false),
            r(&entry, true),
            r("(Note: you can cancel travel from the world map)", false),
        ]);
    }

    fn next_category(&mut self) -> JournalIntent {
        self.mode = self.mode.next();
        self.current = 0;
        self.selected = None;
        JournalIntent::PageChanged
    }

    fn scroll_up(&mut self) {
        self.current = self.current.saturating_sub(1);
    }

    fn scroll_down(&mut self, count: usize) {
        if self.current + 1 < count {
            self.current += 1;
        }
    }

    fn answer_confirm(&mut self, yes: bool) -> JournalIntent {
        let Some(c) = self.confirm.take() else { return JournalIntent::None };
        if c.remove {
            let sel = self.selected.take();
            if let (true, Some(i)) = (yes, sel) {
                if self.current as i32 == i {
                    self.current = 0;
                }
                return JournalIntent::Remove(i.max(0) as usize);
            }
        } else if !yes {
            self.selected = None;
        }
        JournalIntent::None
    }

    fn answer_find(&mut self, yes: bool) -> JournalIntent {
        self.find_rows = None;
        if yes {
            JournalIntent::GotoPlace
        } else {
            JournalIntent::None
        }
    }

    /// `input(code)` with the browser's key codes.
    pub fn key(&mut self, s: &dyn JournalState, code: &str) -> JournalIntent {
        if self.confirm.is_some() {
            return match code {
                "Enter" | "KeyY" => self.answer_confirm(true),
                "Escape" | "KeyN" => self.answer_confirm(false),
                _ => JournalIntent::None,
            };
        }
        if self.find_rows.is_some() {
            return match code {
                "Enter" => self.answer_find(true),
                "Escape" => self.answer_find(false),
                _ => JournalIntent::None,
            };
        }
        match code {
            "Escape" | "Enter" => JournalIntent::Close,
            "ArrowDown" => {
                self.scroll_down(s.entries(self.mode).len());
                JournalIntent::PageTurn
            }
            "ArrowUp" => {
                self.scroll_up();
                JournalIntent::PageTurn
            }
            "Tab" => self.next_category(),
            _ => JournalIntent::None,
        }
    }

    /// `wheel(dy)`: no sound, unlike the arrows.
    pub fn wheel(&mut self, s: &dyn JournalState, dy: f64) {
        if dy > 0.0 {
            self.scroll_down(s.entries(self.mode).len());
        } else {
            self.scroll_up();
        }
    }

    /// `click(vx, vy, right)` in virtual pixels; a right click on a finished quest or a note asks to remove it.
    pub fn click(&mut self, s: &dyn JournalState, vx: f64, vy: f64, right: bool) -> JournalIntent {
        if self.confirm.is_some() || self.find_rows.is_some() {
            let hit = self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy));
            let yes = match (self.boxed.is_some(), hit) {
                (false, _) => Some(false),
                (true, Some(b)) => Some(b == MbButton::Yes),
                (true, None) => None,
            };
            return match (yes, self.confirm.is_some()) {
                (Some(y), true) => self.answer_confirm(y),
                (Some(y), false) => self.answer_find(y),
                (None, _) => JournalIntent::None,
            };
        }
        if in_rect(rects::EXIT, vx, vy) {
            return JournalIntent::Close;
        }
        if in_rect(rects::DIALOG, vx, vy) {
            return self.next_category();
        }
        if in_rect(rects::UP_ARROW, vx, vy) {
            self.scroll_up();
            return JournalIntent::PageTurn;
        }
        if in_rect(rects::DOWN_ARROW, vx, vy) {
            self.scroll_down(s.entries(self.mode).len());
            return JournalIntent::PageTurn;
        }
        if in_rect(rects::LOG, vx, vy) {
            return self.handle_click(s, vy, right);
        }
        if in_rect(rects::TITLE, vx, vy) {
            return self.enter_note(0);
        }
        JournalIntent::None
    }

    fn enter_note(&mut self, index: i32) -> JournalIntent {
        if self.mode != JournalMode::Notebook {
            // a gap click on another page must not arm a move
            self.selected = None;
            return JournalIntent::None;
        }
        let at = -index + self.current as i32;
        self.selected = None;
        JournalIntent::EnterNote { at }
    }

    /// HandleClick: the line under `vy` names an entry; a click past the last line takes the last entry.
    fn handle_click(&mut self, s: &dyn JournalState, vy: f64, remove: bool) -> JournalIntent {
        let entries = s.entries(self.mode);
        let (_, map) = page_lines(&entries, self.mode, self.current);
        if map.is_empty() || self.line_height <= 0.0 {
            return JournalIntent::None;
        }
        let move_src = self.selected;
        let line = ((vy - rects::LOG[1]) / self.line_height).trunc() as usize;
        let sel = *map.get(line).unwrap_or(&map[map.len() - 1]);
        self.selected = Some(sel);
        if self.mode == JournalMode::ActiveQuests {
            return JournalIntent::QuestClicked(sel as usize);
        }
        // getEntry has no list behind the messages page: nothing to move or remove
        if self.mode == JournalMode::Messages {
            self.selected = None;
            return JournalIntent::None;
        }
        let Some(src) = move_src else {
            if sel < 0 {
                return self.enter_note(sel);
            }
            if let Some(first) = entries.get(sel as usize).and_then(|e| e.first()) {
                let r = |t: &str, center: bool| BoxRow { text: t.into(), center, highlight: false };
                let (head, what, what2) = if remove {
                    (
                        "Delete entry",
                        "Are you sure you want to remove this entry?",
                        "(It will be deleted permanently and cannot be restored)",
                    )
                } else {
                    (
                        "Move entry",
                        "Do you want to change the position of this entry?",
                        "(It will be moved to before the next entry clicked)",
                    )
                };
                self.confirm = Some(Confirm {
                    rows: vec![r(head, true), r(what, false), r("", false), r(&first.text, true), r(what2, false)],
                    remove,
                });
            }
            return JournalIntent::None;
        };
        let dst = if sel < 0 { -sel + self.current as i32 } else { sel };
        self.selected = None;
        JournalIntent::Move { src: src.max(0) as usize, dst: dst.max(0) as usize }
    }

    /// LGBK00I0 (`art`), the title in `large` (FONT0000), the page's lines, then any open box.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn JournalState,
        art: Option<Art>,
        font: &Font,
        large: &Font,
        boxes: Option<&MsgBoxArt>,
        m: Metrics,
    ) {
        let scale = self.mode.text_scale();
        self.line_height = (font.fnt.fixed_height as f64 * scale).trunc();
        if let Some(a) = art {
            draw_img(out, a, m, 0.0, 0.0);
        }
        let [tx, ty, tw, _] = rects::TITLE;
        let title = self.mode.title();
        let x = tx + (tw - measure_text(&large.fnt, title)) / 2.0;
        draw_text(out, large, title, m.ox + (x + 1.0) * m.s, m.oy + (ty + 1.0) * m.s, m.s, TITLE_SHADOW);
        draw_text(out, large, title, m.ox + x * m.s, m.oy + ty * m.s, m.s, DEFAULT_TEXT_COLOR);

        let [lx, ly, _, _] = rects::LOG;
        let (lines, _) = page_lines(&s.entries(self.mode), self.mode, self.current);
        let mut y = ly;
        for l in &lines {
            if !l.text.is_empty() {
                let (px, py) = (m.ox + lx * m.s, m.oy + y * m.s);
                draw_text(out, font, &l.text, px + m.s, py + m.s, m.s * scale, DEFAULT_SHADOW_COLOR);
                draw_text(out, font, &l.text, px, py, m.s * scale, l.color);
            }
            y += self.line_height;
        }
        if lines.iter().all(|l| l.text.is_empty()) {
            let empty = if self.mode == JournalMode::ActiveQuests {
                "You have no active quests."
            } else {
                "Nothing is written here yet."
            };
            shadow_text(out, font, empty, m, lx, ly, Label::default());
        }
        let rows = self.confirm.as_ref().map(|c| c.rows.clone()).or_else(|| self.find_rows.clone());
        self.boxed = match (rows, boxes) {
            (Some(rows), Some(art)) => {
                let b = layout_message_box(font, rows, &[MbButton::Yes, MbButton::No]);
                draw_message_box(out, art, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
                Some(b)
            }
            _ => None,
        };
    }
}
