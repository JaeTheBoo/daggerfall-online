//! The talk panel, ported from `src/ui/enhanced/enhancedTalk.js` (layout from ENHANCED_CSS's `.talk-*` rules and the
//! Plus sheet's `.talk-*` colours). Named `talk_panel` so the module is not `talk::talk`.
//!
//! A framed rectangle across the bottom of the view with the world behind it: the head (portrait, name, the
//! resident's regard, the three tones, Goodbye), the conversation on the left and the topics on the right, the foot
//! (the player-says line, Note, Ask). The panel owns no conversation law: every press goes out as a request named
//! after the classic window's own button (`model.press(name)`), and the panel is read again from the model.
//!
//! Departures: the log shows the newest entries that fit, less `log_back` entries; the topic list is a scroll window
//! at `topics_scroll` (both the app's, from the wheel: `ScrollTopics`). The topic mark (`◆`) is a brass diamond and
//! the group arrow a `>` (the FNT faces have neither glyph). A tap outside the panel
//! is Goodbye (`OutsideTap`), as the JS's closeOnOutsideTap.

use dfo_ui::TexId;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{diamond, ink_of, scroll_window, GOLD, QUESTION, QUIET};
use crate::tones::c;

/// `TONE_LABELS`, in TalkToneToIndex order.
pub const TONE_LABELS: [&str; 3] = ["Polite", "Normal", "Blunt"];
/// The tone buttons each tone presses.
pub const TONE_BUTTONS: [&str; 3] = ["tonePolite", "toneNormal", "toneBlunt"];
/// `CATEGORY_BUTTONS`: id, the button pressed, label.
pub const CATEGORY_BUTTONS: [(&str, &str, &str); 4] = [
    ("location", "categoryLocation", "Location"),
    ("people", "categoryPeople", "People"),
    ("things", "categoryThings", "Things"),
    ("work", "categoryWork", "Work"),
];
/// The two topic modes: the button pressed and its label.
pub const MODES: [(&str, &str); 2] = [("tellMeAbout", "Tell me about"), ("whereIs", "Where is")];

/// A living resident's regard (`regardBadge`), as the host words it.
#[derive(Debug, Clone, PartialEq)]
pub struct Regard {
    /// friend, neutral, enemy or hostile.
    pub standing: String,
    pub label: String,
    pub value: String,
    /// Where the mark stands on the -100..100 bar, 0..1.
    pub share: f64,
    pub words: String,
}

/// One conversation line as the classic model holds it: the greeting is a bare string (an answer).
#[derive(Debug, Clone, PartialEq)]
pub struct TalkLine {
    pub text: String,
    pub question: bool,
}

/// What the classic NativeTalkWindow exposes, through the grammar where DFU's window runs it.
pub trait TalkState {
    fn conversation(&self) -> Vec<TalkLine>;
    /// The selected conversation entry, or -1.
    fn conversation_selected(&self) -> i32;
    fn copied(&self, i: usize) -> bool;
    /// `_talkOption`: "tellMeAbout", "whereIs" or "".
    fn talk_option(&self) -> String;
    /// `_lastCategory`.
    fn last_category(&self) -> String;
    /// `topicMode`: none, categories, buildings, work, or a list's own mode.
    fn topic_mode(&self) -> String;
    fn npc_name(&self) -> String;
    fn regard(&self) -> Option<Regard>;
    /// 0 polite, 1 normal, 2 blunt.
    fn tone(&self) -> usize;
    /// The player-says line.
    fn question(&self) -> String;
    fn topics(&self) -> Vec<String>;
    /// The selected topic, or -1.
    fn selected(&self) -> i32;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub i: usize,
    pub text: String,
    pub question: bool,
    pub selected: bool,
    pub copied: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Topic {
    pub i: usize,
    pub label: String,
    pub selected: bool,
    pub group: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: &'static str,
    pub button: &'static str,
    pub label: &'static str,
    pub on: bool,
    pub enabled: bool,
}

/// `talkPanelModel`: the panel as data.
#[derive(Debug, Clone, PartialEq)]
pub struct TalkPanel {
    pub npc_name: String,
    pub regard: Option<Regard>,
    pub tone: usize,
    pub option: String,
    pub category: String,
    pub mode: String,
    pub question: String,
    pub entries: Vec<Entry>,
    pub topics: Vec<Topic>,
    pub back: bool,
    pub categories: Vec<Category>,
    pub can_ask: bool,
}

/// `talkPanelModel`.
pub fn talk_panel_model(m: &impl TalkState) -> TalkPanel {
    let sel = m.conversation_selected();
    let entries = m
        .conversation()
        .into_iter()
        .enumerate()
        .map(|(i, l)| Entry { i, text: l.text, question: l.question, selected: sel == i as i32, copied: m.copied(i) })
        .collect();
    let mode = m.topic_mode();
    let option = m.talk_option();
    let category = m.last_category();
    let where_is = option == "whereIs";
    let tsel = m.selected();
    TalkPanel {
        npc_name: m.npc_name(),
        regard: m.regard(),
        tone: m.tone(),
        topics: m
            .topics()
            .into_iter()
            .enumerate()
            .map(|(i, label)| Topic { i, label, selected: tsel == i as i32, group: mode == "categories" })
            .collect(),
        back: mode == "buildings",
        categories: CATEGORY_BUTTONS
            .iter()
            .map(|&(id, button, label)| Category {
                id,
                button,
                label,
                on: where_is && category == id,
                enabled: where_is,
            })
            .collect(),
        can_ask: mode == "work" || tsel >= 0,
        question: m.question(),
        entries,
        option,
        category,
        mode,
    }
}

/// Every press and key the panel takes, named as the classic window's own handlers.
#[derive(Debug, Clone, PartialEq)]
pub enum TalkRequest {
    /// `model.press(name)`: a tone, goodbye, a mode, a category, logbook, okay.
    Press(&'static str),
    /// `model.press('logbook', true)`: the right-click, the whole conversation to the logbook.
    LogbookAll,
    SelectConversation(usize),
    SelectTopic(usize),
    /// A press on the already-selected row uses it.
    UseTopic(usize),
    /// The regard badge's words shown or hidden (the panel's own).
    ToggleRegard,
    /// A tap on the world beside the panel: Goodbye, through the model.
    OutsideTap,
    /// A press on the panel that lands on no control (nothing happens; it does not reach the world).
    Inside,
    /// Any other routed key: the classic window's `input(code)`.
    Input(String),
    /// The wheel over the topic list, which scrolls up to this many pixels.
    ScrollTopics(f64),
}

/// What the panel keeps that the model does not.
#[derive(Debug, Clone, Copy, Default)]
pub struct TalkUi {
    pub regard_open: bool,
    pub portrait: Option<TexId>,
    /// How many of the newest entries are scrolled past.
    pub log_back: usize,
    /// The topic list's scroll, in pixels.
    pub topics_scroll: f64,
}

/// `talkKey`: Enter asks, up/down move the topic selection, left/right step the tone; anything else is the
/// classic's own key.
pub fn talk_key(code: &str, p: &TalkPanel) -> Option<TalkRequest> {
    match code {
        "Enter" => Some(TalkRequest::Press("okay")),
        "ArrowDown" | "ArrowUp" => {
            let n = p.topics.len() as i64;
            if n == 0 {
                return None;
            }
            let cur = p.topics.iter().position(|t| t.selected).map_or(-1, |i| i as i64);
            let next = if code == "ArrowDown" { (cur + 1).min(n - 1) } else { (cur - 1).max(0) };
            Some(TalkRequest::SelectTopic(next as usize))
        }
        "ArrowLeft" | "ArrowRight" => {
            let step = if code == "ArrowRight" { 1 } else { 2 };
            Some(TalkRequest::Press(TONE_BUTTONS[(p.tone + step) % 3]))
        }
        _ => Some(TalkRequest::Input(code.to_string())),
    }
}

/// The panel's box in the view (`.talk-panel`, with the phone and the short-screen rules).
pub fn panel_rect(v: &View) -> Rect {
    if v.h <= 500.0 {
        let w = (v.w * 0.96).min(1080.0).floor();
        return Rect::new(((v.w - w) / 2.0).floor(), 6.0, w, v.h - 12.0);
    }
    if v.w <= 720.0 {
        let h = 600f64.min(v.h * 0.7).floor();
        return Rect::new(0.0, v.h - h, v.w, h);
    }
    let w = (v.w * 0.96).min(1080.0).floor();
    let h = (v.h * 0.52).min(440.0).floor();
    let bottom = 16f64.max(v.h * 0.03);
    Rect::new(((v.w - w) / 2.0).floor(), (v.h - bottom - h).floor(), w, h)
}

/// A flat word press (`.talk-tone button`, `.talk-mode`, `.talk-cat`): quiet at rest, lit when on or under the
/// pointer.
#[allow(clippy::too_many_arguments)]
fn word_press(
    v: &View,
    s: &mut Sheet<TalkRequest>,
    r: Rect,
    text: &str,
    face: Face,
    on: bool,
    enabled: bool,
    rest_lit: &str,
    req: TalkRequest,
) {
    let over = enabled && r.contains(v.pointer.x, v.pointer.y);
    let ink = if !enabled {
        ink_of(v, "rgba(156,147,125,0.35)")
    } else if on || over {
        v.kit().gold()
    } else {
        ink_of(v, rest_lit)
    };
    s.label(v, r, &text.to_uppercase(), face, ink);
    if enabled {
        s.hit(r, req);
    }
}

/// The talk panel over the world.
pub fn sheet(v: &View, p: &TalkPanel, ui: &TalkUi) -> Sheet<TalkRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let panel = panel_rect(v);
    // the whole view first: a press beside the panel is Goodbye
    s.hit(v.screen(), TalkRequest::OutsideTap);
    s.boxed(panel, Role::Window, Look::REST);
    s.hit(panel, TalkRequest::Inside);
    let stacked = v.w <= 720.0 && v.h > 500.0;

    // ── head
    let head_h = if stacked { 64.0 + 46.0 } else { 64.0 };
    let words_h = match (&p.regard, ui.regard_open) {
        (Some(r), true) => {
            v.measure.wrap(Face::Body, &r.words, panel.w - 28.0).len() as f64 * v.measure.line_h(Face::Body) + 6.0
        }
        _ => 0.0,
    };
    let (head, rest) = panel.cut_top(head_h + words_h);
    s.boxed(head, Role::Header, Look::REST);
    let row = Rect::new(head.x + 14.0, head.y + 8.0, head.w - 28.0, 48.0);
    let bye_w = 32.0 + v.measure.width(Face::Body, "GOODBYE");
    let (bye, row) = row.cut_right(bye_w);
    s.button(v, bye.centre(bye_w, 40.0), "GOODBYE", Role::Button, Look::REST, TalkRequest::Press("goodbye"));
    let tone_ws: Vec<f64> = TONE_LABELS.iter().map(|t| 24.0 + v.measure.width(Face::Body, &t.to_uppercase())).collect();
    let tones_w = dfo_js::sum(tone_ws.iter().copied()) + 4.0;
    let (tones_r, who) = if stacked {
        (Rect::new(head.x + (head.w - tones_w) / 2.0, head.y + 64.0, tones_w, 40.0), row)
    } else {
        let (t, w) = row.cut_right(tones_w + 14.0);
        (Rect::new(t.x, t.y + 4.0, tones_w, 40.0), w)
    };
    let mut x = tones_r.x;
    for (i, label) in TONE_LABELS.iter().enumerate() {
        let r = Rect::new(x, tones_r.y, tone_ws[i], 40.0);
        word_press(v, &mut s, r, label, Face::Body, p.tone == i, true, QUIET, TalkRequest::Press(TONE_BUTTONS[i]));
        x += tone_ws[i] + 2.0;
    }
    let face = Rect::new(who.x, who.y, 48.0, 48.0);
    if let Some(tex) = ui.portrait {
        s.fill(face, c("#0a0c11"));
        s.image(face.inset(2.0), tex);
        s.boxed(face, Role::Well, Look::REST);
    }
    let nx = if ui.portrait.is_some() { face.right() + 12.0 } else { who.x };
    let name_w = (who.right() - nx - 14.0).max(0.0);
    let name = fit(v, Face::Body, &p.npc_name.to_uppercase(), name_w);
    if let Some(r) = &p.regard {
        s.text(nx, who.y + 2.0, name, Face::Body, k.body(), Align::Left);
        let tint = match r.standing.as_str() {
            "friend" => "#8fd6a0",
            "enemy" => "#e9a06a",
            "hostile" => "#ef7b6b",
            _ => "#c9bfa3",
        };
        let y = who.y + 4.0 + v.measure.line_h(Face::Body);
        let lw = v.measure.width(Face::Body, &r.label.to_uppercase());
        s.text(nx, y, r.label.to_uppercase(), Face::Body, ink_of(v, tint), Align::Left);
        let bar = Rect::new(nx + lw + 8.0, (y + (v.measure.line_h(Face::Body) - 6.0) / 2.0 - 2.0).floor(), 96.0, 6.0);
        s.fill(bar, c("rgba(0,0,0,0.55)"));
        s.fill(Rect::new(bar.x + 48.0, bar.y - 2.0, 1.0, 10.0), c("rgba(216,207,174,0.45)"));
        s.fill(Rect::new(bar.x + r.share.clamp(0.0, 1.0) * 96.0 - 2.0, bar.y - 3.0, 4.0, 12.0), c(tint));
        let vx = bar.right() + 8.0;
        s.text(vx, y, format!("{} ?", r.value), Face::Body, ink_of(v, "#d8cfae"), Align::Left);
        let badge = Rect::new(nx, y - 2.0, vx + v.measure.width(Face::Body, &r.value) + 24.0 - nx, 24.0);
        s.hit(badge, TalkRequest::ToggleRegard);
        if ui.regard_open {
            let wr = Rect::new(head.x + 14.0, head.y + head_h, head.w - 28.0, words_h);
            s.para(v, wr, &r.words, Face::Body, ink_of(v, "#c9bfa3"));
        }
    } else {
        let y = who.y + (48.0 - v.measure.line_h(Face::Body)) / 2.0;
        s.text(nx, y.floor(), name, Face::Body, k.body(), Align::Left);
    }

    // ── foot
    let foot_h = if stacked { 56.0 + v.measure.line_h(Face::Body) + 8.0 } else { 56.0 };
    let (foot, main) = rest.cut_bottom(foot_h);
    s.boxed(foot, Role::Footer, Look::REST);
    let ask_w = 32.0 + v.measure.width(Face::Body, "ASK");
    let note_w = 32.0 + v.measure.width(Face::Body, "NOTE");
    let brow = Rect::new(foot.x + 14.0, foot.bottom() - 48.0, foot.w - 28.0, 40.0);
    let (ask_r, brow) = brow.cut_right(ask_w);
    let (_, brow) = brow.cut_right(10.0);
    let (note_r, qrow) = brow.cut_right(note_w);
    s.button(v, ask_r, "ASK", Role::Primary, Look::disabled(!p.can_ask), TalkRequest::Press("okay"));
    s.button(v, note_r, "NOTE", Role::Button, Look::REST, TalkRequest::Press("logbook"));
    let (q, q_ink) = if !p.question.is_empty() {
        (p.question.as_str(), ink_of(v, QUESTION))
    } else if p.mode == "none" {
        ("", ink_of(v, QUIET))
    } else {
        ("Pick a topic.", ink_of(v, QUIET))
    };
    let qr = if stacked { Rect::new(foot.x + 14.0, foot.y + 8.0, foot.w - 28.0, 20.0) } else { qrow };
    let qy = if stacked { qr.y } else { qr.y + (40.0 - v.measure.line_h(Face::Body)) / 2.0 + 2.0 };
    s.text(qr.x, qy.floor(), fit(v, Face::Body, q, qr.w - 10.0), Face::Body, q_ink, Align::Left);

    // ── main: the log and the topics
    let (log, topics) = if stacked {
        let rows = main.rows(2, 0.0);
        (rows[0], rows[1])
    } else {
        let share = if v.h <= 500.0 { 0.40 } else { 0.34 };
        let min = if v.h <= 500.0 { 200.0 } else { 240.0 };
        let (t, l) = main.cut_right((main.w * share).max(min).floor());
        (l, t)
    };
    if stacked {
        s.fill(Rect::new(topics.x, topics.y, topics.w, 2.0), c("rgba(125,116,96,0.45)"));
    } else {
        s.fill(Rect::new(topics.x, topics.y, 2.0, topics.h), c("rgba(125,116,96,0.45)"));
    }
    draw_log(v, &mut s, log.inset(0.0), p, ui);
    draw_topics(v, &mut s, topics, p, ui);
    s
}

/// `text` cut to `w` with an ellipsis (`text-overflow: ellipsis`).
fn fit(v: &View, face: Face, text: &str, w: f64) -> String {
    if v.measure.width(face, text) <= w {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() && v.measure.width(face, &format!("{out}\u{2026}")) > w {
        out.pop();
    }
    format!("{out}\u{2026}")
}

fn draw_log(v: &View, s: &mut Sheet<TalkRequest>, r: Rect, p: &TalkPanel, ui: &TalkUi) {
    let inner = Rect::new(r.x + 18.0, r.y + 12.0, r.w - 36.0, r.h - 24.0);
    let lh = v.measure.line_h(Face::Body) * 1.1;
    let max_w = (inner.w * 0.88).floor();
    // newest at the foot, laid upward until the column is full
    let mut y = inner.bottom();
    let shown = p.entries.len().saturating_sub(ui.log_back);
    for e in p.entries[..shown].iter().rev() {
        let note = if e.copied { "  (noted)" } else { "" };
        let lines = v.measure.wrap(Face::Body, &e.text, max_w - 20.0);
        let w = lines.iter().map(|l| v.measure.width(Face::Body, l)).fold(0.0, f64::max).max(0.0) + 20.0;
        let w = (w + v.measure.width(Face::Small, note)).min(max_w);
        let h = lines.len() as f64 * lh + 12.0;
        if y - h < inner.y {
            break;
        }
        y -= h;
        let x = if e.question { inner.right() - w } else { inner.x };
        let row = Rect::new(x, y, w, h);
        if e.selected {
            s.fill(row, c("rgba(125,116,96,0.12)"));
            let bx = if e.question { row.right() - 2.0 } else { row.x };
            s.fill(Rect::new(bx, row.y, 2.0, row.h), c(crate::tones::tokens::BRASS));
        }
        let ink = ink_of(v, if e.question { QUESTION } else { "#d8cfae" });
        for (i, l) in lines.iter().enumerate() {
            let ly = row.y + 6.0 + i as f64 * lh;
            if e.question {
                s.text(row.right() - 10.0, ly, l.clone(), Face::Body, ink, Align::Right);
            } else {
                s.text(row.x + 10.0, ly, l.clone(), Face::Body, ink, Align::Left);
            }
        }
        if e.copied {
            let ly = row.y + 6.0 + (lines.len() as f64 - 1.0) * lh + 3.0;
            let nx = if e.question { row.x + 4.0 } else { row.right() - 4.0 };
            let align = if e.question { Align::Left } else { Align::Right };
            s.text(nx, ly, "noted", Face::Small, ink_of(v, "#7aa0ff"), align);
        }
        s.hit(row, TalkRequest::SelectConversation(e.i));
        y -= 8.0;
    }
}

fn draw_topics(v: &View, s: &mut Sheet<TalkRequest>, r: Rect, p: &TalkPanel, ui: &TalkUi) {
    let r = Rect::new(r.x + 2.0, r.y, r.w - 2.0, r.h);
    let (modes, rest) = r.cut_top(40.0);
    for (cell, &(button, label)) in modes.columns(2, 0.0).iter().zip(MODES.iter()) {
        word_press(v, s, *cell, label, Face::Body, p.option == button, true, "#b3aa92", TalkRequest::Press(button));
    }
    s.fill(Rect::new(modes.x, modes.bottom() - 2.0, modes.w, 2.0), c("rgba(125,116,96,0.35)"));
    let (cats, list) = rest.cut_top(36.0);
    for (cell, cat) in cats.columns(4, 0.0).iter().zip(&p.categories) {
        word_press(v, s, *cell, cat.label, Face::Small, cat.on, cat.enabled, QUIET, TalkRequest::Press(cat.button));
    }
    s.fill(Rect::new(cats.x, cats.bottom() - 2.0, cats.w, 2.0), c("rgba(125,116,96,0.35)"));
    let hint = match p.mode.as_str() {
        "none" => Some("Choose Tell me about, or Where is."),
        "work" => Some("Ask about work."),
        _ if p.topics.is_empty() => Some("Nothing to ask here."),
        _ => None,
    };
    let hint_h = hint.map_or(0.0, |h| {
        v.measure.wrap(Face::Body, h, list.w - 28.0).len() as f64 * v.measure.line_h(Face::Body) + 28.0
    });
    let content_h = 12.0 + if p.back { 32.0 } else { 0.0 } + hint_h + p.topics.len() as f64 * 36.0;
    let off = scroll_window(s, list, content_h, ui.topics_scroll, TalkRequest::ScrollTopics);
    let mut y = list.y + 6.0 - off;
    if p.back {
        let b = Rect::new(list.x, y, list.w, 32.0);
        let ink = ink_of(v, if b.contains(v.pointer.x, v.pointer.y) { "#d8cfae" } else { QUIET });
        let ty = (b.y + (32.0 - v.measure.line_h(Face::Small)) / 2.0).floor();
        s.text(b.x + 14.0, ty, "\u{2039} CATEGORIES", Face::Small, ink, Align::Left);
        s.hit(b, TalkRequest::Press("categoryLocation"));
        y += 32.0;
    }
    if let Some(h) = hint {
        y += s.para(v, Rect::new(list.x + 14.0, y + 14.0, list.w - 28.0, 0.0), h, Face::Body, ink_of(v, QUIET)) + 28.0;
    }
    for t in &p.topics {
        let row = Rect::new(list.x, y, list.w, 36.0);
        y += 36.0;
        if row.bottom() < list.y || row.y > list.bottom() {
            continue;
        }
        let over = row.contains(v.pointer.x, v.pointer.y) && list.contains(v.pointer.x, v.pointer.y);
        let lit = t.selected || over;
        if lit {
            diamond(s, row.x + 18.0, row.y + 18.0, 8.0, c(GOLD));
        }
        let ink = if lit { v.kit().gold() } else { ink_of(v, "#d8cfae") };
        let ty = (row.y + (36.0 - v.measure.line_h(Face::Body)) / 2.0 + 2.0).floor();
        let tw = row.w - 50.0;
        s.text(row.x + 30.0, ty, fit(v, Face::Body, &t.label, tw), Face::Body, ink, Align::Left);
        if t.group {
            s.text(row.right() - 14.0, ty, ">", Face::Body, ink_of(v, QUIET), Align::Right);
        }
        let req = if t.selected { TalkRequest::UseTopic(t.i) } else { TalkRequest::SelectTopic(t.i) };
        s.hit(row, req);
    }
    s.unclip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub struct Fake {
        pub mode: &'static str,
        pub option: &'static str,
        pub selected: i32,
    }

    impl TalkState for Fake {
        fn conversation(&self) -> Vec<TalkLine> {
            vec![
                TalkLine { text: "Good day.".into(), question: false },
                TalkLine { text: "Where is the Fighters Guild?".into(), question: true },
            ]
        }
        fn conversation_selected(&self) -> i32 {
            1
        }
        fn copied(&self, i: usize) -> bool {
            i == 0
        }
        fn talk_option(&self) -> String {
            self.option.into()
        }
        fn last_category(&self) -> String {
            "location".into()
        }
        fn topic_mode(&self) -> String {
            self.mode.into()
        }
        fn npc_name(&self) -> String {
            "Lady Brisienna".into()
        }
        fn regard(&self) -> Option<Regard> {
            None
        }
        fn tone(&self) -> usize {
            1
        }
        fn question(&self) -> String {
            String::new()
        }
        fn topics(&self) -> Vec<String> {
            vec!["Banks".into(), "Taverns".into()]
        }
        fn selected(&self) -> i32 {
            self.selected
        }
    }

    #[test]
    fn model_reads_the_classic_window() {
        let p = talk_panel_model(&Fake { mode: "buildings", option: "whereIs", selected: 0 });
        assert!(p.back && p.can_ask && p.categories[0].on && p.categories[1].enabled);
        assert!(p.entries[1].selected && p.entries[0].copied);
        let p = talk_panel_model(&Fake { mode: "categories", option: "tellMeAbout", selected: -1 });
        assert!(!p.can_ask && !p.categories[0].enabled && p.topics[0].group);
    }

    #[test]
    fn presses_and_keys() {
        let p = talk_panel_model(&Fake { mode: "buildings", option: "whereIs", selected: 0 });
        for v in views() {
            let s = sheet(&v, &p, &TalkUi::default());
            assert!(inside(&v, &s));
            let hits = s.hits();
            let row0 = hits.iter().find(|(_, r)| *r == TalkRequest::UseTopic(0)).expect("the selected row").0;
            assert_eq!(s.hit_at(row0.x + 40.0, row0.y + 5.0), Some(TalkRequest::UseTopic(0)));
            assert!(hits.iter().any(|(_, r)| *r == TalkRequest::Press("okay")));
            assert_eq!(s.hit_at(1.0, 1.0), Some(TalkRequest::OutsideTap));
        }
        let none = talk_panel_model(&Fake { mode: "categories", option: "tellMeAbout", selected: -1 });
        let s = sheet(&views()[1], &none, &TalkUi::default());
        assert!(!s.hits().iter().any(|(_, r)| *r == TalkRequest::Press("okay")), "Ask is disabled");
        assert!(!s.hits().iter().any(|(_, r)| *r == TalkRequest::Press("categoryPeople")), "categories are greyed");
        assert_eq!(talk_key("ArrowDown", &p), Some(TalkRequest::SelectTopic(1)));
        assert_eq!(talk_key("ArrowLeft", &p), Some(TalkRequest::Press("tonePolite")));
        assert_eq!(talk_key("KeyG", &p), Some(TalkRequest::Input("KeyG".into())));
    }

    #[test]
    fn topics_scroll() {
        let mut p = talk_panel_model(&Fake { mode: "buildings", option: "whereIs", selected: 0 });
        let row = p.topics[1].clone();
        p.topics = (0..30).map(|i| Topic { i, label: format!("Place {i}"), selected: false, ..row.clone() }).collect();
        for v in views() {
            let s = sheet(&v, &p, &TalkUi::default());
            assert!(inside(&v, &s));
            let max =
                s.hits().iter().find_map(|(_, r)| if let TalkRequest::ScrollTopics(m) = r { Some(*m) } else { None });
            assert!(max.is_some_and(|m| m > 0.0), "thirty topics overflow");
            let at_end = sheet(&v, &p, &TalkUi { topics_scroll: 1e6, ..TalkUi::default() });
            assert!(at_end.hits().iter().any(|(_, r)| *r == TalkRequest::SelectTopic(29)), "scrolled to the end");
            assert!(!at_end.hits().iter().any(|(_, r)| *r == TalkRequest::SelectTopic(0)));
        }
    }
}
