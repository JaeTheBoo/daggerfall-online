//! The Tutorials pane (`src/ui/tutorialsPane.js`): every tutorial page, to read again. The pages sit on a left rail
//! under their groups (a gem on a page never read), a search over titles and words narrows it, and the chosen page
//! reads on the right: the popups' switch, Show all again and Mark all read over it, then its title between wing
//! rules, its group and trigger, its paragraphs, its diamond-marked points, and Previous / Next.
//!
//! The catalogue, the pages read and the popups' switch are the host's (`src/systems/tutorials.js`, with the bound keys
//! already filled into the words); a press that changes them goes out as a [`TutorialsRequest`].
use std::collections::HashSet;

use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

use super::social::{frame, ink};
use crate::flow::Flow;

const GOLD: &str = "rgb(243,239,44)";
const PALE: &str = "#d8cfae";
const MUTE: &str = "#9c937d";
const WORDS: &str = "#c5bda2";
const RULE: &str = "rgba(125,116,96,0.45)";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    pub id: String,
    pub group: String,
    pub title: String,
    pub trigger: String,
    pub body: Vec<String>,
    pub points: Vec<String>,
}

/// The catalogue in book order, its groups `(id, title)`, the pages read and the popups' switch.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TutorialsView {
    pub pages: Vec<Page>,
    pub groups: Vec<(String, String)>,
    pub seen: HashSet<String>,
    pub popups_on: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TutorialsRequest {
    /// Pages read (a page opened, or Mark all read).
    MarkSeen(Vec<String>),
    SetPopups(bool),
    /// Show all again: every page forgotten, and the popups on.
    ShowAllAgain,
}

impl TutorialsRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            TutorialsRequest::MarkSeen(ids) => ("markSeen", ids.clone()),
            TutorialsRequest::SetPopups(on) => ("setPopups", vec![on.to_string()]),
            TutorialsRequest::ShowAllAgain => ("forgetSeen", vec![]),
        };
        UiAsk { screen: "tutorials".into(), verb: verb.into(), args }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Search,
    Row(usize),
    Prev,
    Next,
    Popups,
    Reset,
    MarkAll,
}

/// The pages a search keeps: every word of the query in the title, trigger, words or points.
pub fn matching<'a>(pages: &'a [Page], query: &str) -> Vec<&'a Page> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    pages
        .iter()
        .filter(|t| {
            let hay = [&[t.title.clone(), t.trigger.clone()][..], &t.body, &t.points].concat().join(" ").to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

/// The pane's own state, kept across repaints within a visit.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TutorialsPane {
    pub sel: usize,
    pub query: String,
    pub typing: bool,
    pub armed_reset: bool,
    pub rail_scroll: f64,
}

const RAIL_W: f64 = 240.0;

impl TutorialsPane {
    pub fn press(&mut self, hit: Hit, v: &TutorialsView) -> Option<TutorialsRequest> {
        self.typing = hit == Hit::Search;
        let n = v.pages.len();
        let select = |p: &mut Self, i: usize| {
            p.sel = i;
            p.armed_reset = false;
            v.pages.get(i).map(|t| TutorialsRequest::MarkSeen(vec![t.id.clone()]))
        };
        match hit {
            Hit::Search => None,
            Hit::Row(i) if i < n => select(self, i),
            Hit::Prev if self.sel > 0 => select(self, self.sel - 1),
            Hit::Next if self.sel + 1 < n => select(self, self.sel + 1),
            Hit::Popups => Some(TutorialsRequest::SetPopups(!v.popups_on)),
            Hit::Reset if !self.armed_reset => {
                self.armed_reset = true;
                None
            }
            Hit::Reset => {
                self.armed_reset = false;
                Some(TutorialsRequest::ShowAllAgain)
            }
            Hit::MarkAll if v.seen.len() < n => {
                self.armed_reset = false;
                Some(TutorialsRequest::MarkSeen(v.pages.iter().map(|t| t.id.clone()).collect()))
            }
            _ => None,
        }
    }

    /// A letter into the search (while it has the caret): the rail narrows and goes back to its top.
    pub fn typed(&mut self, ch: char) {
        if self.typing && !ch.is_control() {
            self.query.push(ch);
            self.rail_scroll = 0.0;
        }
    }

    pub fn key(&mut self, code: &str) {
        if self.typing && code == "Backspace" {
            self.query.pop();
            self.rail_scroll = 0.0;
        } else if code == "Escape" {
            self.typing = false;
        }
    }

    pub fn wheel(&mut self, dy: f64) {
        self.rail_scroll = (self.rail_scroll + dy).max(0.0);
    }

    /// The pane filling `r` (the window's body).
    pub fn draw(&mut self, s: &mut Sheet<Hit>, view: &View, r: Rect, v: &TutorialsView) {
        self.rail(s, view, Rect::new(r.x, r.y, RAIL_W, r.h), v);
        s.fill(Rect::new(r.x + RAIL_W, r.y, 2.0, r.h), c(RULE));
        let dx = r.x + RAIL_W + 2.0 + 20.0;
        let mut d: Sheet<Hit> = Sheet::new();
        let mut f = Flow::new(&mut d, view, dx, r.right() - 35.0 - dx, r.y + 4.0);
        self.page(&mut f, v);
        s.clip(Rect::new(dx - 4.0, r.y, r.right() - dx + 4.0, r.h));
        s.extend(d);
        s.unclip();
    }

    fn rail(&mut self, s: &mut Sheet<Hit>, view: &View, r: Rect, v: &TutorialsView) {
        let w = r.w - 12.0;
        let sr = Rect::new(r.x, r.y + 4.0, w, 37.0);
        s.fill(sr, c("rgba(10,12,17,0.6)"));
        let edge = if self.typing { GOLD } else { "rgba(125,116,96,0.45)" };
        frame(s, sr, edge);
        frame(s, sr.inset(1.0), edge);
        let (text, col) =
            if self.query.is_empty() { ("Search tutorials".to_string(), MUTE) } else { (self.query.clone(), PALE) };
        let shown = if self.typing { format!("{text}_") } else { text };
        s.text(sr.x + 12.0, sr.y + 11.0, shown, Face::Small, ink(col), Align::Left);
        s.hit(sr, Hit::Search);
        let list = Rect::new(r.x, sr.bottom() + 8.0, w, r.bottom() - 4.0 - sr.bottom() - 8.0);
        let kept: HashSet<&str> = matching(&v.pages, &self.query).iter().map(|t| t.id.as_str()).collect();
        let mut l: Sheet<Hit> = Sheet::new();
        let mut y = list.y;
        let mut first = true;
        let row_w = w - 4.0;
        for (gid, gtitle) in &v.groups {
            let pages: Vec<usize> = (0..v.pages.len())
                .filter(|&i| v.pages[i].group == *gid && kept.contains(v.pages[i].id.as_str()))
                .collect();
            if pages.is_empty() {
                continue;
            }
            if first {
                y += 2.0 + 2.0;
            } else {
                y += 14.0;
                l.fill(Rect::new(list.x, y, row_w, 2.0), c("rgba(125,116,96,0.3)"));
                y += 2.0 + 10.0;
            }
            l.text(list.x + row_w / 2.0, y, gtitle.to_uppercase(), Face::Small, shadowed(MUTE), Align::Centre);
            y += 15.0 + 4.0;
            first = false;
            for i in pages {
                let t = &v.pages[i];
                let on = i == self.sel;
                let lines = view.measure.wrap(Face::Body, &t.title.to_uppercase(), row_w - 16.0 - 22.0 - 30.0);
                let h = (lines.len() as f64 * 19.0 + 12.0).max(44.0);
                let rr = Rect::new(list.x, y, row_w, h);
                if on {
                    l.fill(rr, c("rgba(243,207,134,0.06)"));
                    l.fill(Rect::new(rr.x, rr.y, 2.0, rr.h), c("#c08a3e"));
                }
                let col = if on {
                    GOLD
                } else if v.seen.contains(&t.id) {
                    MUTE
                } else {
                    PALE
                };
                let cy = rr.y + (h - lines.len() as f64 * 19.0) / 2.0;
                if on {
                    gem(&mut l, rr.x + 8.0, rr.y + h / 2.0);
                }
                for (k, line) in lines.iter().enumerate() {
                    l.text(
                        rr.x + 8.0 + 18.0,
                        cy + k as f64 * 19.0,
                        line.clone(),
                        Face::Body,
                        shadowed(col),
                        Align::Left,
                    );
                }
                if !v.seen.contains(&t.id) {
                    gem(&mut l, rr.right() - 14.0, rr.y + h / 2.0);
                }
                l.hit(rr, Hit::Row(i));
                y += h;
            }
        }
        if first {
            l.text(list.x, y + 8.0, "Nothing found.", Face::Small, ink(WORDS), Align::Left);
        }
        let room = (y - list.y - list.h).max(0.0);
        self.rail_scroll = self.rail_scroll.min(room);
        s.fill(r, c("rgba(15,17,22,0.4)"));
        s.clip(list);
        s.extend(crate::flow::shift(l, 0.0, -self.rail_scroll));
        s.unclip();
    }

    fn page(&self, f: &mut Flow<'_, '_, Hit>, v: &TutorialsView) {
        let view = f.v;
        let n = v.pages.len();
        // the controls' card
        let read = v.seen.len();
        let state = if v.popups_on { "on" } else { "off" };
        f.section(Role::Panel, [16.0, 20.0, 16.0], |f| {
            f.para(&format!("{read} of {n} read. Popups are {state}."), Face::Small, ink(WORDS), 24.0, 0.0);
            f.gap(4.0);
            let acts: [(&str, bool, bool, Hit); 3] = [
                (if v.popups_on { "Turn popups off" } else { "Turn popups on" }, !v.popups_on, true, Hit::Popups),
                (
                    if self.armed_reset { "Click again to confirm" } else { "Show all again" },
                    self.armed_reset,
                    true,
                    Hit::Reset,
                ),
                ("Mark all read", false, read < n, Hit::MarkAll),
            ];
            row_of_acts(f, &acts, true);
        });
        f.gap(14.0);
        let Some(t) = v.pages.get(self.sel).or(v.pages.first()) else { return };
        // the title between wing rules
        let title = t.title.to_uppercase();
        let tw = view.measure.width(Face::Title, &title);
        let mid = f.x + f.w / 2.0;
        let y = f.y + 6.0;
        f.sheet.text(mid, y, title, Face::Title, shadowed(PALE), Align::Centre);
        let wing = 110.0;
        for (x0, flip) in [(mid - tw / 2.0 - 18.0 - wing, false), (mid + tw / 2.0 + 18.0, true)] {
            for k in 0..8 {
                let a = 0.55 * (k as f64 + 0.5) / 8.0;
                let x = if flip { x0 + wing - (k + 1) as f64 * wing / 8.0 } else { x0 + k as f64 * wing / 8.0 };
                f.sheet.fill(Rect::new(x, y + 11.0, wing / 8.0, 1.0), c(&format!("rgba(125,116,96,{a:.3})")));
            }
        }
        f.y = y + 29.0; // the h3 line, its 6px margin, the meta pulled up 8px
        let group = v.groups.iter().find(|(g, _)| *g == t.group).map_or("", |(_, n)| n.as_str());
        let kind = format!("{group} \u{b7} {}", t.trigger).to_uppercase();
        f.sheet.text(mid, f.y, kind, Face::Small, shadowed(MUTE), Align::Centre);
        f.y += 16.0 + 16.0;
        for p in &t.body {
            f.para(p, Face::Body, shadowed(WORDS), 26.0, 0.0);
            f.gap(4.0);
        }
        if !t.points.is_empty() {
            f.gap(8.0);
            for p in &t.points {
                gem(f.sheet, f.x, f.y + 13.0);
                let (x0, w0) = (f.x, f.w);
                f.x += 22.0;
                f.w -= 22.0;
                f.para(p, Face::Body, shadowed(WORDS), 26.0, 0.0);
                f.x = x0;
                f.w = w0;
            }
        }
        f.gap(18.0 + 10.0 - 8.0);
        let at = self.sel.min(n.saturating_sub(1));
        let prev = act_w(view, "\u{2190} Previous");
        let next = act_w(view, "Next \u{2192}");
        let y = f.y;
        act(f.sheet, view, Rect::new(f.x, y, prev, 44.0), "\u{2190} Previous", false, at > 0, Hit::Prev);
        act(f.sheet, view, Rect::new(f.x + f.w - next, y, next, 44.0), "Next \u{2192}", true, at + 1 < n, Hit::Next);
        f.y = y + 44.0;
    }
}

fn shadowed(css: &str) -> dfo_ui_enhanced::kit::Ink {
    dfo_ui_enhanced::kit::Ink { color: c(css), shadow: Some(c("rgba(0,0,0,0.8)")), outline: false }
}

/// The gold diamond (`.px-c`, `.px-qtimed`, `.px-qmark`) centred on `(x, y)`.
fn gem(s: &mut Sheet<Hit>, x: f64, y: f64) {
    for i in 0..4 {
        let half = if i < 2 { i as f64 + 1.0 } else { (4 - i) as f64 };
        s.fill(Rect::new(x - half, y - 2.0 + i as f64, 2.0 * half, 1.0), c(GOLD));
    }
}

/// `.px-sys .act`: 17px uppercase, padding 8 20, a 2px edge (the window's frame kit dresses it as a button).
fn act_w(v: &View, label: &str) -> f64 {
    (v.measure.width(Face::Body, &label.to_uppercase()) + 44.0).ceil()
}

#[allow(clippy::too_many_arguments)]
fn act(s: &mut Sheet<Hit>, v: &View, r: Rect, label: &str, primary: bool, enabled: bool, hit: Hit) {
    let role = if primary && enabled { Role::Primary } else { Role::Button };
    s.boxed(r, role, Look { disabled: !enabled, ..Look::REST });
    let col = if !enabled {
        "rgba(125,116,96,0.45)"
    } else if primary {
        GOLD
    } else {
        PALE
    };
    s.label(v, r, &label.to_uppercase(), Face::Body, shadowed(col));
    if enabled {
        s.hit(r, hit);
    }
}

/// The card's presses, wrapping and centred (`.acts`, gap 12).
fn row_of_acts(f: &mut Flow<'_, '_, Hit>, acts: &[(&str, bool, bool, Hit)], centre: bool) {
    let v = f.v;
    let sizes: Vec<f64> = acts.iter().map(|(l, ..)| act_w(v, l)).collect();
    // lines as the row wraps them, each centred
    let mut lines: Vec<Vec<usize>> = vec![vec![]];
    let mut used = 0.0;
    for (i, w) in sizes.iter().enumerate() {
        let need = if lines.last().unwrap().is_empty() { *w } else { used + 12.0 + w };
        if need > f.w && !lines.last().unwrap().is_empty() {
            lines.push(vec![i]);
            used = *w;
        } else {
            lines.last_mut().unwrap().push(i);
            used = need;
        }
    }
    for (li, line) in lines.iter().enumerate() {
        if li > 0 {
            f.y += 10.0;
        }
        let total: f64 = dfo_js::sum(line.iter().map(|&i| sizes[i])) + 12.0 * (line.len().saturating_sub(1)) as f64;
        let mut x = if centre { (f.x + (f.w - total) / 2.0).round() } else { f.x };
        for &i in line {
            let (label, primary, enabled, hit) = &acts[i];
            act(f.sheet, v, Rect::new(x, f.y, sizes[i], 44.0), label, *primary, *enabled, hit.clone());
            x += sizes[i] + 12.0;
        }
        f.y += 44.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn book() -> TutorialsView {
        let p = |id: &str, g: &str, title: &str, words: &str| Page {
            id: id.into(),
            group: g.into(),
            title: title.into(),
            trigger: "Part of the welcome tour.".into(),
            body: vec![words.into()],
            points: vec![],
        };
        TutorialsView {
            pages: vec![
                p("welcome", "basics", "Welcome to DFO", "Your story begins."),
                p("moving", "basics", "Moving around", "Walk and run."),
                p("fight", "combat", "Fighting", "Swing a weapon."),
            ],
            groups: vec![("basics".into(), "Getting started".into()), ("combat".into(), "Combat & magic".into())],
            seen: HashSet::new(),
            popups_on: true,
        }
    }

    #[test]
    fn rail_search_reading_and_the_two_press_reset() {
        let v = book();
        assert_eq!(matching(&v.pages, "WEAPON swing").len(), 1);
        assert_eq!(matching(&v.pages, "").len(), 3);
        let mut pane = TutorialsPane::default();
        assert_eq!(pane.press(Hit::Prev, &v), None, "the first page has none before it");
        assert_eq!(pane.press(Hit::Next, &v), Some(TutorialsRequest::MarkSeen(vec!["moving".into()])));
        assert_eq!(pane.press(Hit::Reset, &v), None, "armed");
        assert_eq!(pane.press(Hit::Reset, &v), Some(TutorialsRequest::ShowAllAgain));
        assert_eq!(pane.press(Hit::Popups, &v), Some(TutorialsRequest::SetPopups(false)));
        pane.press(Hit::Search, &v);
        "fight".chars().for_each(|ch| pane.typed(ch));
        let mm = MonoMeasure { glyph: 7.0 };
        let view = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let mut s = Sheet::new();
        pane.draw(&mut s, &view, Rect::new(0.0, 0.0, 900.0, 560.0), &v);
        let rows: Vec<Hit> = s.hits().into_iter().map(|(_, h)| h).filter(|h| matches!(h, Hit::Row(_))).collect();
        assert_eq!(rows, vec![Hit::Row(2)], "the search keeps Fighting alone");
        let all = TutorialsView { seen: v.pages.iter().map(|t| t.id.clone()).collect(), ..v.clone() };
        assert_eq!(pane.press(Hit::MarkAll, &all), None, "all read");
    }
}
