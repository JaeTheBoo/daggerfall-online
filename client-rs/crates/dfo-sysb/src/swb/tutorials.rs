//! The tutorials' law and words: src/systems/tutorials.js and src/systems/tutorialCatalogue.js.
//!
//! The catalogue is fixed text, so it is kept as data written from the JS by conformance/sysb/swb_tutorials.mjs
//! (data/swb-tutorials.json): the pages as the enhanced skin reads them, and the few pages the classic skin reads
//! differently. The law is plain: which pages a player has read and whether the popups are on (`TutorialShelf`, the
//! two prefs the JS keeps on src/systems/uiPrefs.js), the first-use trigger's early queue (`TutorialTrigger`), and how a page
//! becomes the rows a box shows (`fill_keys`, `wrap_tutorial_text`, `tutorial_rows`).

use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

use crate::js::{is_js_space, number_to_string, utf16_len};

/// `TUTORIAL_POPUPS_PREF` / `TUTORIALS_SEEN_PREF`: the shelf's two keys.
pub const TUTORIAL_POPUPS_PREF: &str = "tutorialPopups";
pub const TUTORIALS_SEEN_PREF: &str = "tutorialsSeen";
/// `TUTORIAL_WRAP`: the width a page's lines are wrapped to.
pub const TUTORIAL_WRAP: usize = 54;
/// `MENU_ONLY`: said for a page no seam pops.
pub const MENU_ONLY: &str = "Menu only.";
/// `keyName(action)`: the key bound to an action now, or None when unbound.
pub type KeyName<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The trigger queue's bound before a handler registers (src/systems/tutorials.js EARLY_MAX).
const EARLY_MAX: usize = 16;

/// A page of the catalogue (src/systems/tutorialCatalogue.js `Tutorial`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tutorial {
    pub id: String,
    pub group: String,
    pub title: String,
    pub trigger: String,
    pub body: Vec<String>,
    pub points: Vec<String>,
}

#[derive(Deserialize, Default)]
struct Catalogue {
    groups: Vec<(String, String)>,
    tour: Vec<String>,
    pages: Vec<Tutorial>,
    classic: Vec<Tutorial>,
}

fn catalogue() -> &'static (Catalogue, Vec<Tutorial>) {
    static C: OnceLock<(Catalogue, Vec<Tutorial>)> = OnceLock::new();
    C.get_or_init(|| {
        let c: Catalogue = serde_json::from_str(include_str!("../../data/swb-tutorials.json")).unwrap_or_default();
        let classic = c.pages.iter().map(|p| c.classic.iter().find(|q| q.id == p.id).unwrap_or(p).clone()).collect();
        (c, classic)
    })
}

/// `TUTORIALS`: every page, in the menu's order. `enhanced` is the skin (src/systems/uiSkin.js isEnhanced): one page's line
/// points at the enhanced skin's Stats page.
pub fn tutorials(enhanced: bool) -> &'static [Tutorial] {
    let (c, classic) = catalogue();
    if enhanced {
        &c.pages
    } else {
        classic
    }
}

/// `TUTORIAL_GROUPS`: the menu's sections, in order, as (id, title).
pub fn tutorial_groups() -> &'static [(String, String)] {
    &catalogue().0.groups
}

/// `TUTORIAL_TOUR`: the pages that pop together as the welcome tour.
pub fn tutorial_tour() -> &'static [String] {
    &catalogue().0.tour
}

/// `tutorialById`: a page by its id.
pub fn tutorial_by_id(id: &str, enhanced: bool) -> Option<&'static Tutorial> {
    tutorials(enhanced).iter().find(|t| t.id == id)
}

/// `tutorialsIn`: a group's pages, in the catalogue's order.
pub fn tutorials_in(group: &str, enhanced: bool) -> Vec<&'static Tutorial> {
    tutorials(enhanced).iter().filter(|t| t.group == group).collect()
}

fn known(id: &str) -> bool {
    tutorials(true).iter().any(|t| t.id == id)
}

/// The two prefs the JS keeps on the prefs shelf (src/systems/uiPrefs.js): the popups' switch and the read list, as the shelf
/// holds them (`Value::Null` reads as the default: popups on, nothing read).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TutorialShelf {
    pub popups: Value,
    pub seen: Value,
}

impl TutorialShelf {
    /// `tutorialPopupsOn`: on unless the player turned it off.
    pub fn popups_on(&self) -> bool {
        self.popups != Value::Bool(false)
    }

    /// `setTutorialPopups`: the store's word comes back (the in-memory shelf always takes it).
    pub fn set_popups(&mut self, on: bool) -> bool {
        self.popups = Value::Bool(on);
        true
    }

    /// `seenTutorials`: the ids read, in the shelf's order, only ids the catalogue knows.
    pub fn seen_tutorials(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for v in self.seen.as_array().into_iter().flatten() {
            if let Some(id) = v.as_str().filter(|id| known(id)) {
                if !out.iter().any(|o| o == id) {
                    out.push(id.to_string());
                }
            }
        }
        out
    }

    /// `isTutorialSeen`.
    pub fn is_seen(&self, id: &str) -> bool {
        self.seen_tutorials().iter().any(|s| s == id)
    }

    /// `markTutorialsSeen`: unknown ids are dropped; the list is written (in catalogue order) only when it grew.
    pub fn mark_seen<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) -> bool {
        let mut seen = self.seen_tutorials();
        let before = seen.len();
        for id in ids {
            if known(id) && !seen.iter().any(|s| s == id) {
                seen.push(id.to_string());
            }
        }
        if seen.len() == before {
            return false;
        }
        self.seen = Value::Array(
            tutorials(true).iter().filter(|t| seen.contains(&t.id)).map(|t| Value::from(t.id.clone())).collect(),
        );
        true
    }

    /// `forgetTutorialsSeen`: every popup will show again.
    pub fn forget_seen(&mut self) {
        self.seen = Value::Null;
    }

    /// `tutorialDue`: the popups are on, the page exists and has not been read.
    pub fn due(&self, id: &str) -> bool {
        known(id) && self.popups_on() && !self.is_seen(id)
    }
}

/// The first-use trigger's queue (src/systems/tutorials.js `noteFirstUse` / `setTutorialHandler`): the ids that fired before any
/// box registered, a few at most.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TutorialTrigger {
    pub early: Vec<String>,
}

/// The box's handler: `(id, after)` queues a page; `after` is None for the early ids handed over at registration.
pub type TutorialHandler<'a> = &'a mut dyn FnMut(&str, Option<f64>) -> bool;

impl TutorialTrigger {
    /// `setTutorialHandler`: the early ids are handed to the new handler at once.
    pub fn set_handler(&mut self, handler: TutorialHandler<'_>) {
        for id in self.early.drain(..) {
            handler(&id, None);
        }
    }

    /// `noteFirstUse`: the player has just reached system `id`. Answers whether a page was queued.
    pub fn note_first_use(
        &mut self,
        shelf: &TutorialShelf,
        id: &str,
        after: f64,
        handler: Option<TutorialHandler<'_>>,
    ) -> bool {
        if !shelf.due(id) {
            return false;
        }
        if let Some(h) = handler {
            return h(id, Some(after));
        }
        if self.early.len() < EARLY_MAX && !self.early.iter().any(|e| e == id) {
            self.early.push(id.to_string());
        }
        false
    }
}

/// `fillKeys`: `{Action}` becomes the key bound to it now; an unbound action reads `[unbound]`, and a bracket key
/// is quoted.
pub fn fill_keys(text: &str, key_name: Option<KeyName<'_>>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let name_len = tail.bytes().take_while(u8::is_ascii_alphanumeric).count();
        if name_len > 0 && tail.as_bytes().get(name_len) == Some(&b'}') {
            let k = key_name.and_then(|f| f(&tail[..name_len])).unwrap_or_default();
            out.push_str(&match k.as_str() {
                "" => "[unbound]".to_string(),
                "[" | "]" => format!("\"{k}\""),
                _ => format!("[{k}]"),
            });
            rest = &tail[name_len + 1..];
        } else {
            out.push('{');
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// `wrapTutorialText`: greedy word wrap to `width` UTF-16 units; the last line is never one word when the line
/// above can spare one.
pub fn wrap_tutorial_text(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(is_js_space).filter(|w| !w.is_empty()) {
        if line.is_empty() {
            line = word.to_string();
        } else if utf16_len(&line) + 1 + utf16_len(word) <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            out.push(std::mem::replace(&mut line, word.to_string()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    let n = out.len();
    if n > 1 && !out[n - 1].contains(' ') {
        if let Some(cut) = out[n - 2].rfind(' ') {
            let moved = format!("{} {}", &out[n - 2][cut + 1..], out[n - 1]);
            if utf16_len(&moved) <= width {
                out[n - 2].truncate(cut);
                out[n - 1] = moved;
            }
        }
    }
    out
}

/// `tutorialText`: the menu's article, the page's paragraphs and points with their keys filled.
pub fn tutorial_text(t: &Tutorial, key_name: Option<KeyName<'_>>) -> Tutorial {
    Tutorial {
        body: t.body.iter().map(|p| fill_keys(p, key_name)).collect(),
        points: t.points.iter().map(|p| fill_keys(p, key_name)).collect(),
        ..t.clone()
    }
}

/// A popup row (src/systems/notify.js's row records): the centred title, or a plain line.
#[derive(Debug, Clone, PartialEq)]
pub enum TutorialRow {
    /// `{ text, center: true, cls: 'tut-title' }`.
    Title(String),
    Line(String),
}

/// `tutorialRows`: the title (numbered `page of pages` on a tour), then the paragraphs and the points wrapped.
pub fn tutorial_rows(
    t: &Tutorial,
    key_name: Option<KeyName<'_>>,
    page: f64,
    pages: f64,
    width: usize,
) -> Vec<TutorialRow> {
    let tx = tutorial_text(t, key_name);
    let title = if pages > 1.0 {
        format!("{}  ({} of {})", tx.title, number_to_string(page), number_to_string(pages))
    } else {
        tx.title
    };
    let mut rows = vec![TutorialRow::Title(title), TutorialRow::Line(String::new())];
    for (i, p) in tx.body.iter().enumerate() {
        if i > 0 {
            rows.push(TutorialRow::Line(String::new()));
        }
        rows.extend(wrap_tutorial_text(p, width).into_iter().map(TutorialRow::Line));
    }
    if !tx.points.is_empty() {
        rows.push(TutorialRow::Line(String::new()));
        for p in &tx.points {
            for (i, l) in wrap_tutorial_text(p, width.saturating_sub(2)).into_iter().enumerate() {
                rows.push(TutorialRow::Line(format!("{}{l}", if i > 0 { "  " } else { "- " })));
            }
        }
    }
    rows
}
