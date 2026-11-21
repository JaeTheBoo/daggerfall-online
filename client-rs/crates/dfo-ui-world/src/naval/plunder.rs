//! A taken ship's window, ported from `src/ui/naval/navalPlunderWindow.js` onto the page kit: her hold (the first
//! HOLD_ROWS by name, Take all, Open hold), the one thing taken from her for your own ship, and her fate (scuttle,
//! cast adrift, claim; a raid's prize only sails on). The press's answer comes back from the app through
//! [`PlunderWindow::say`] as the JS's note under the title.

use dfo_ui::page::Page;
use dfo_ui::text::Font;

use super::{plural, ActPage, WIDE_LABEL_W};
use crate::kit::{Cell, PageHit, Row, Tone};

pub const HOLD_ROWS: usize = 8;

/// One thing to take from her (`offers()`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offer {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub useful: bool,
}

/// The host's prize model (src/scenes/naval/navalHost.js openPrize / leaveShipGate).
pub trait PlunderState {
    fn name(&self) -> String;
    fn class_line(&self) -> Option<String>;
    fn captain(&self) -> Option<String>;
    /// A Warm Ashes raid's prize: a hold and no choice.
    fn raid(&self) -> bool;
    /// Her live hold, each thing's name.
    fn items(&self) -> Vec<String>;
    /// The player's ship alongside, by name.
    fn mine(&self) -> Option<String>;
    fn offers(&self) -> Vec<Offer>;
    fn chosen(&self) -> Option<String>;
    /// SHIP-CLAIM: what she becomes when claimed, while the host offers it.
    fn claim_offer(&self) -> Option<String>;
}

/// Her fate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Scuttle,
    Adrift,
    Claim,
    Sail,
}

/// What the window asks of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlunderRequest {
    TakeAll,
    /// Lay her hold in the pack's loot window (this window comes back when that one shuts).
    OpenHold,
    Choose(String),
    Fate(Fate),
    /// Leave through the door for `reason`: `close` (the back key, the scrim) or `leave` (Leave her).
    Exit(String),
}

/// `thingsText`.
pub fn things_text(n: i64) -> String {
    plural(n, "thing", "things")
}

/// What Take all did: `taken`, `left`, and whether it went into her hold (`to_hold`) or the pack.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Taken {
    pub taken: i64,
    pub left: i64,
    pub to_hold: bool,
}

/// `takenText`: Take all's answer in a line.
pub fn taken_text(r: Option<&Taken>, ship_name: Option<&str>) -> String {
    let Some(r) = r.filter(|r| r.taken > 0) else {
        return match r {
            Some(r) if r.left > 0 => {
                format!("You cannot carry any of it. {} stay in the hold.", things_text(r.left))
            }
            _ => "The hold is empty.".into(),
        };
    };
    let to =
        if r.to_hold { format!("to your {}'s hold", ship_name.unwrap_or("ship")) } else { "into your pack".into() };
    if r.left > 0 {
        format!("{} moved {to}. {} will not fit and stay in the hold.", things_text(r.taken), things_text(r.left))
    } else {
        format!("{} moved {to}.", things_text(r.taken))
    }
}

/// `plunderText`: the window's standing words.
#[derive(Debug, Clone, PartialEq)]
pub struct PlunderText {
    pub title: String,
    pub sub: String,
    pub lede: String,
    pub count: String,
    pub rows: Vec<String>,
    pub more: bool,
    pub take: String,
    pub claim: Option<String>,
}

pub fn plunder_text(s: &dyn PlunderState) -> PlunderText {
    let items = s.items();
    let mine = s.mine();
    let mut rows: Vec<String> = items.iter().take(HOLD_ROWS).cloned().collect();
    if items.len() > HOLD_ROWS {
        rows.push(format!("and {} more", items.len() - HOLD_ROWS));
    }
    PlunderText {
        title: s.name(),
        sub: [s.class_line(), s.captain().map(|c| format!("Captain {c}"))]
            .into_iter()
            .flatten()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" - "),
        lede: if s.raid() {
            "The raiders are beaten. Their ship is alongside and its hold is open to you.".into()
        } else {
            format!(
                "The ship is yours.{}",
                if mine.is_some() { "" } else { " None of your ships is alongside to load anything onto." }
            )
        },
        count: if items.is_empty() { "empty".into() } else { things_text(items.len() as i64) },
        more: items.len() > HOLD_ROWS,
        rows,
        take: match (&mine, s.raid()) {
            (Some(m), false) => format!("Take all to your {m}"),
            _ => "Take all into your pack".into(),
        },
        claim: if s.raid() { None } else { s.claim_offer() },
    }
}

/// The plunder window: its page's scroll and the last press's note.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlunderWindow {
    pub page: Page,
    /// The last press's words, and whether they warn.
    pub note: Option<(String, bool)>,
}

impl PlunderWindow {
    /// The app's answer to a press, said under the title.
    pub fn say(&mut self, text: impl Into<String>, warn: bool) {
        self.note = Some((text.into(), warn));
    }

    /// Fate's refusal (`fate` answered false): the JS's words for it.
    pub fn refused(&mut self, fate: Fate) {
        let text = if fate == Fate::Claim {
            "This ship can't be claimed."
        } else {
            "No safe return deck is available. Stay here or claim the ship first."
        };
        self.say(text, true);
    }

    pub fn build(&self, s: &dyn PlunderState, font: &Font) -> ActPage<PlunderRequest> {
        let t = plunder_text(s);
        let mut p = ActPage::default();
        p.view.title = t.title.clone();
        if !t.sub.is_empty() {
            p.row(Row::note(t.sub.clone()));
        }
        if let Some((note, warn)) = &self.note {
            p.text(font, note, if *warn { Tone::Bad } else { Tone::Good }, WIDE_LABEL_W);
        }
        p.text(font, &t.lede, Tone::Plain, WIDE_LABEL_W);
        p.row(Row { cells: vec![Cell::Text(t.count.clone())], ..Row::title("Hold") });
        if t.rows.is_empty() {
            p.row(Row { label: "Nothing left in the hold.".into(), tone: Tone::Dim, ..Row::default() });
        }
        for (i, r) in t.rows.iter().enumerate() {
            let tone = if t.more && i == t.rows.len() - 1 { Tone::Dim } else { Tone::Plain };
            p.row(Row { label: r.clone(), tone, ..Row::default() });
        }
        let any = !s.items().is_empty();
        p.button(t.take.clone(), "Take all", any, PlunderRequest::TakeAll);
        p.button("Open hold", "Open hold", any, PlunderRequest::OpenHold);
        let offers = s.offers();
        if !s.raid() && !offers.is_empty() {
            p.row(Row { cells: vec![Cell::Text("one, for your own ship".into())], ..Row::title("Take") });
            let chosen = s.chosen();
            for o in offers {
                let on = chosen.as_deref() == Some(o.id.as_str());
                let can = chosen.is_none() && o.useful;
                let row = Row {
                    label: o.title.clone(),
                    selected: on,
                    cells: vec![Cell::Button { label: if on { "Taken" } else { "Take" }.into(), enabled: can }],
                    ..Row::default()
                };
                p.push(row, vec![can.then(|| PlunderRequest::Choose(o.id.clone()))]);
                if !on {
                    p.text(font, &o.detail, Tone::Dim, WIDE_LABEL_W);
                }
            }
        }
        p.row(Row::title(if s.raid() { "The voyage" } else { "The ship" }));
        if s.raid() {
            p.button("Sail on", "Sail on", true, PlunderRequest::Fate(Fate::Sail));
        } else {
            p.button("Scuttle", "Scuttle", true, PlunderRequest::Fate(Fate::Scuttle));
            p.button("Cast adrift", "Cast adrift", true, PlunderRequest::Fate(Fate::Adrift));
            if let Some(c) = &t.claim {
                p.button("Claim", "Claim", true, PlunderRequest::Fate(Fate::Claim));
                p.text(font, c, Tone::Dim, WIDE_LABEL_W);
            }
        }
        p.view.foot = if s.raid() { "Close" } else { "Leave" }.into();
        p
    }

    /// A press on the page: the request it makes, if any. The title's X is Leave (Close on a raid's).
    pub fn press(&mut self, built: &ActPage<PlunderRequest>, hit: PageHit, raid: bool) -> Option<PlunderRequest> {
        match hit {
            PageHit::Close => Some(PlunderRequest::Exit(if raid { "close" } else { "leave" }.into())),
            _ => built.request(hit),
        }
    }

    /// A key: the back key leaves through the door's close; the kit's keys scroll.
    pub fn key(&mut self, built: &ActPage<PlunderRequest>, code: &str) -> Option<PlunderRequest> {
        if code == "Escape" {
            return Some(PlunderRequest::Exit("close".into()));
        }
        self.page.key(&built.view, code);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taken_words() {
        assert_eq!(taken_text(None, None), "The hold is empty.");
        let r = Taken { taken: 0, left: 3, to_hold: false };
        assert_eq!(taken_text(Some(&r), None), "You cannot carry any of it. 3 things stay in the hold.");
        let r = Taken { taken: 1, left: 2, to_hold: true };
        assert_eq!(
            taken_text(Some(&r), Some("Wren")),
            "1 thing moved to your Wren's hold. 2 things will not fit and stay in the hold."
        );
    }
}
