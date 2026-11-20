//! src/net/journalPage.js's pure half: a page's words, a page as a letter, and the pages held out to me.
//! pageOfNote (src/net/wire.js pageLaw, in dfo-wire) and the kept tokens (src/systems/notebook.js breakableNote) are not here.
//!
//! Full paths of the JS this module ports: `src/net/journalPage.js`.

use serde_json::{json, Value};

/// src/net/wire.js `PAGE_LINES_MAX`: the most lines a page holds.
pub const PAGE_LINES_MAX: usize = 60;
/// src/net/journalPage.js `PAGE_LETTER_SUBJECT`.
pub const PAGE_LETTER_SUBJECT: &str = "A page from my journal";
/// src/net/journalPage.js `PAGE_HOLD_MS`: how long a page held out waits for its reader.
pub const PAGE_HOLD_MS: f64 = 5.0 * 60.0 * 1000.0;
/// src/net/journalPage.js `PAGE_NOTICE_MS`: a writer's pages are said once in this long.
pub const PAGE_NOTICE_MS: f64 = 30.0 * 1000.0;
/// src/net/journalPage.js `PAGE_OFFERS_MAX`: the most writers whose pages wait at once.
pub const PAGE_OFFERS_MAX: usize = 8;
/// src/net/journalPage.js `PAGE_UNSUPPORTED_TEXT`.
pub const PAGE_UNSUPPORTED_TEXT: &str = "This server cannot share journal pages yet.";
/// src/net/journalPage.js `PAGE_NO_READERS_TEXT`.
pub const PAGE_NO_READERS_TEXT: &str = "No one is near enough to show it to.";
/// src/net/journalPage.js `PAGE_GONE_TEXT`.
pub const PAGE_GONE_TEXT: &str = "That page is no longer held out to you.";

/// src/net/journalPage.js `pageRefusalText`: why a page cannot be shown.
pub fn page_refusal_text(error: &str) -> String {
    match error {
        "no-words" => "There is nothing written on this page.".into(),
        "page-long" => format!("This page is too long to show. A page holds at most {PAGE_LINES_MAX} lines."),
        "line-long" => "A line on this page is too long to show.".into(),
        "head-long" => "The date on this page is too long to show.".into(),
        _ => "This page cannot be shown.".into(),
    }
}

/// src/net/journalPage.js `letterOfPage`: the draft a page opens as a letter - its head, a blank line, its lines.
pub fn letter_of_page(head: &str, lines: &[String]) -> Value {
    let body = if head.is_empty() {
        lines.join("\n")
    } else {
        [head.to_string(), String::new()].iter().chain(lines).cloned().collect::<Vec<_>>().join("\n")
    };
    json!({"subject": PAGE_LETTER_SUBJECT, "body": body})
}

/// src/net/journalPage.js `pageOfferText`: whose page is held out, and how to read it.
pub fn page_offer_text(name: &str, how: &str) -> String {
    let name = if name.is_empty() { "Someone" } else { name };
    let how = if how.is_empty() { "turn to them" } else { how };
    format!("{name} holds out a page of their journal: {how} to read it.")
}

/// src/net/journalPage.js `pageShownText`.
pub fn page_shown_text(name: &str) -> String {
    format!("You hold out the page to {}.", if name.is_empty() { "them" } else { name })
}

/// src/net/journalPage.js `pageTooFarText`.
pub fn page_too_far_text(name: &str) -> String {
    if name.is_empty() {
        "They are not near enough any more.".into()
    } else {
        format!("{name} is not near enough any more.")
    }
}

#[derive(Clone, Debug)]
struct Offer {
    page: Value,
    /// stands in for the JS page object's identity: markKept keeps only the page it was given
    serial: u64,
    name: Option<String>,
    at: f64,
    said_at: f64,
    kept: bool,
}

/// A page held out to me, as `PageOffers.get` returns it, with the serial `mark_kept` takes.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldPage {
    /// The page.
    pub page: Value,
    /// Its holding's serial (the JS object's identity).
    pub serial: u64,
    /// The writer's name as the room knew it.
    pub name: Option<String>,
    /// Whether it is in my journal already.
    pub kept: bool,
}

/// src/net/journalPage.js `PageOffers`: the pages held out to me, one per writer, in the order they were last held out.
/// `now` is a monotonic clock, passed per call.
#[derive(Clone, Debug, Default)]
pub struct PageOffers {
    held: Vec<(String, Offer)>,
    next: u64,
}

impl PageOffers {
    /// None held.
    pub fn new() -> Self {
        Self::default()
    }

    /// `PageOffers.offer`: a page held out to me by `id`; true when it is to be said.
    pub fn offer(&mut self, id: &str, page: Value, name: Option<&str>, now: f64) -> bool {
        let was = self.held.iter().position(|(k, _)| k == id).map(|i| self.held.remove(i).1);
        let say = was.as_ref().is_none_or(|w| now - w.said_at >= PAGE_NOTICE_MS);
        let said_at = if say { now } else { was.map_or(now, |w| w.said_at) };
        self.next += 1;
        let name = name.filter(|n| !n.is_empty()).map(str::to_string);
        self.held.push((id.to_string(), Offer { page, serial: self.next, name, at: now, said_at, kept: false }));
        while self.held.len() > PAGE_OFFERS_MAX {
            self.held.remove(0);
        }
        say
    }

    /// `PageOffers.get`: the page `id` holds out now, or None; one that waited PAGE_HOLD_MS is gone.
    pub fn get(&mut self, id: &str, now: f64) -> Option<HeldPage> {
        let i = self.held.iter().position(|(k, _)| k == id)?;
        let o = &self.held[i].1;
        if now - o.at > PAGE_HOLD_MS {
            self.held.remove(i);
            return None;
        }
        Some(HeldPage { page: o.page.clone(), serial: o.serial, name: o.name.clone(), kept: o.kept })
    }

    /// `PageOffers.markKept`: the page of that holding is in my journal now; a newer one is not.
    pub fn mark_kept(&mut self, id: &str, serial: u64) {
        if let Some((_, o)) = self.held.iter_mut().find(|(k, o)| k == id && o.serial == serial) {
            o.kept = true;
        }
    }

    /// `PageOffers.keepOnly`: writers no longer in the room take their pages with them.
    pub fn keep_only(&mut self, has: impl Fn(&str) -> bool) {
        self.held.retain(|(k, _)| has(k));
    }

    /// `PageOffers.clear`.
    pub fn clear(&mut self) {
        self.held.clear();
    }

    /// The writers whose pages wait, oldest first.
    pub fn ids(&self) -> Vec<&str> {
        self.held.iter().map(|(k, _)| k.as_str()).collect()
    }
}
