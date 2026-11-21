//! The Reforge (`src/ui/reforgeWindow.js`): the guild's pages over the player's own pack (Reforge, Imbue, Salvage,
//! Imprint, Codex, Scry, Sockets) and the temple's one (Lift Curse). A row a piece (or a kin, or a codex entry); the
//! piece picked shows its card beneath, each line with its own press; a press that destroys asks first (Break it /
//! Keep). The purse and the last word of a press stand over the list.
//!
//! Drawn with the [`page`](dfo_ui::page) kit, the pages as the rail. Every price, refusal and outcome is the server's
//! and the rules' ([`ReforgeState`] hands the rows with their refusal word); the window says it with the JS's words
//! and answers [`ReforgeRequest`]s. Nothing here rolls or prices a line.

use dfo_ui::page::{Cell, Page, PageHit, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::collections::{press_cell, wrap_rows, Built};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReforgePage {
    Reforge,
    Imbue,
    Salvage,
    Imprint,
    Codex,
    Scry,
    Sockets,
    Lift,
}

impl ReforgePage {
    /// `REFORGE_PAGES`.
    pub fn name(self) -> &'static str {
        ["Reforge", "Imbue", "Salvage", "Imprint", "Codex", "Scry", "Sockets", "Lift Curse"][self as usize]
    }
    /// `REFORGE_PAGE_ICONS`: each page's picture (`src/ui/menu/menuGlyphs.js`).
    pub fn icon(self) -> &'static str {
        ["anvil", "flask", "chisel", "rune", "books", "eye", "gem", "light"][self as usize]
    }
}

/// `REFORGE_GUILD_PAGES`: the guild's pages when its host names none (never the temple's).
pub const REFORGE_GUILD_PAGES: [ReforgePage; 7] = [
    ReforgePage::Reforge,
    ReforgePage::Imbue,
    ReforgePage::Salvage,
    ReforgePage::Imprint,
    ReforgePage::Codex,
    ReforgePage::Scry,
    ReforgePage::Sockets,
];

pub const REFORGE_TITLE: &str = "The Reforge";
pub const REFORGE_SUB: &str =
    "Spend Welkynd Shards and gold to remake or improve one line · Salvage breaks a piece into shards";
pub const SOCKETS_NONE: &str =
    "Nothing in your pack has a socket. Weapons, Rares and Legendaries found as loot can have one.";
pub const GEMS_NONE: &str = "You have no gems to set. Any grade of Ruby, Emerald, Sapphire, Diamond, Jade, Turquoise, Malachite or Amber will do.";
pub const SOCKETS_NOTE: &str = "Setting a gem is free. Unsetting a gem destroys it, or the guild can extract it intact for gold, based on its grade.";
pub const SCRY_FOR_KIN: &str = "Scry for who carries it";
pub const LIFT_TITLE: &str = "Lift a Curse";
pub const LIFT_SUB: &str = "The temple lifts a curse for gold. Its drawback is removed and the bonus line stays";
pub const LIFT_NONE: &str = "You have no known cursed items. A curse shows once the item is identified.";
pub const CODEX_TITLE: &str = "The Codex";
pub const CODEX_SUB: &str =
    "Every Gilded, Legendary and Aetheric piece you have found, and where the rest are said to be";
pub const IMPRINT_NONE: &str = "Your codex has no Legendary of this kind yet. Find one to unlock its power here.";
pub const IMPRINT_ONCE: &str = "A Rare can take only one power.";
pub const IMBUE_SUB: &str = "Raise a plain piece to Magic, or a Magic piece to Rare. Its lines are rolled fresh. Shops still pay only what the piece was worth before.";
pub const IMBUE_NONE: &str = "Nothing in your pack can be imbued. Imbue takes plain weapons, armour, jewellery and clothing, and Magic pieces you found.";

/// `shardsText`.
pub fn shards_text(n: i64) -> String {
    format!("{n} Welkynd Shard{}", if n == 1 { "" } else { "s" })
}

/// A price the server named: shards and gold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Price {
    pub shards: i64,
    pub gold: i64,
}

/// `reforgePurseText`.
pub fn reforge_purse_text(shards: i64, gold: i64) -> String {
    format!("{} · {} gold", shards_text(shards), gold.max(0))
}

/// `reforgePriceText`.
pub fn reforge_price_text(p: Option<Price>) -> String {
    p.map_or(String::new(), |p| format!("{} and {} gold", shards_text(p.shards), p.gold))
}

/// `REFORGE_REFUSALS`: the whole reason a press is refused.
pub fn reforge_refusal(why: &str) -> &'static str {
    match why {
        "off" => "Loot rarity is off",
        "not" => "Nothing the Reforge can roll",
        "unknown" => "Not identified yet. Have the guild identify it first",
        "worn" => "Take it off first",
        "shards" => "Not enough Welkynd Shards",
        "gold" => "Not enough gold",
        "line" => "No other kind of line can take its place",
        "top" => "Already at its highest value",
        "imprinted" => "It already has a power",
        "unfound" => "Your codex has no such power for it",
        "none" => "Nothing left to find in this region",
        "nowhere" => "No map to scry here",
        "family" => "No such kin",
        "set" => "Unset its gem first",
        "nogem" => "None of that gem in your pack",
        "empty" => "No gem in it",
        "gone" => "No longer in your pack",
        "aetheric" => "Only the Broker can dismantle Aetheric pieces",
        "gilded" => "Gilded pieces can't be salvaged",
        "artifact" => "Artifacts can't be salvaged",
        "quest" => "Quest items can't be salvaged",
        "bound" => "Bound items can't be salvaged",
        "locked" => "Locked. Unlock it first",
        "gems" => "Extract or unset its gem first",
        "classic" => "Classic magic items can't be salvaged. Only pieces with a rarity give shards",
        "cursed" => "Have the temple lift its curse first",
        _ => "",
    }
}

/// `LIFT_REFUSALS`.
pub fn lift_refusal(why: &str) -> &'static str {
    match why {
        "off" => "Loot rarity is off",
        "not" => "No curse on it",
        "unknown" => "Not identified yet. Have the guild identify it first",
        "worn" => "Take it off first",
        "gold" => "Not enough gold",
        "gone" => "No longer in your pack",
        "damned" => "Damned: no temple can lift this curse",
        _ => "",
    }
}

/// `reforgeLabel`: a press's word, or why not in a word or two that fits the button.
pub fn reforge_label(why: Option<&str>, price: Option<Price>, have: Price, verb: &str) -> String {
    let p = price.unwrap_or_default();
    match why {
        None => verb.into(),
        Some("shards") => format!("Need {} more shards", p.shards - have.shards),
        Some("gold") => format!("Need {} more gold", p.gold - have.gold),
        Some("unknown") => "Not identified".into(),
        Some("worn") => "Worn".into(),
        Some("imprinted") => "Imprinted".into(),
        Some("none") => "None hidden".into(),
        Some("nowhere") => "No map here".into(),
        Some("damned") => "Damned".into(),
        Some(_) => "Cannot".into(),
    }
}

/// The Salvage page's refused word.
fn salvage_label(why: &str) -> &'static str {
    match why {
        "worn" => "Worn",
        "locked" => "Locked",
        "gems" => "Gem set",
        "classic" => "Classic magic",
        _ => "Cannot",
    }
}

/// The Imbue's `gateLabel`.
fn imbue_label(why: &str, price: Option<Price>, have: Price) -> String {
    match why {
        "cursed" => "Cursed".into(),
        "set" => "Gem set".into(),
        "locked" => "Locked".into(),
        _ => reforge_label(Some(why), price, have, "Imbue"),
    }
}

/// The words a press says after it is done (`REFORGED`, `SALVAGED`, ...), for the caller's [`ReforgeWindow::said`].
pub mod done {
    use super::shards_text;
    pub fn reforged(name: &str, line: &str) -> String {
        format!("Reforged: {name} - {line}.")
    }
    pub fn honed(name: &str, line: &str) -> String {
        format!("Honed: {name} - {line}.")
    }
    pub fn salvaged(name: &str, n: i64) -> String {
        format!("Salvaged: {name}, for {}.", shards_text(n))
    }
    pub fn salvaged_every(n: i64, shards: i64) -> String {
        format!("Salvaged {n} Magic piece{}, for {}.", if n == 1 { "" } else { "s" }, shards_text(shards))
    }
    pub fn imprinted(name: &str, rec: &str, power: &str) -> String {
        format!("Imprinted: {name} - {power} (of {rec}).")
    }
    pub fn imbued(name: &str, tier: &str) -> String {
        format!("Imbued: {name}, now {tier}.")
    }
    pub fn lifted(name: &str) -> String {
        format!("Curse lifted from {name}. Its bonus line stays.")
    }
    pub fn gem_set(name: &str, gem: &str) -> String {
        format!("Set: the {gem} in {name}.")
    }
    pub fn gem_shattered(name: &str, gem: &str) -> String {
        format!("The {gem} in {name} shatters. The socket is empty.")
    }
    pub fn gem_extracted(name: &str, gem: &str, price: i64) -> String {
        format!("Extracted: the {gem} from {name}, for {price} gold.")
    }
    pub fn scried(name: &str, family: &str) -> String {
        format!("Scried: {name}, a haunt of {}. It is on your map now.", family.to_lowercase())
    }
}

/// The questions a press asks first.
pub mod ask {
    use super::shards_text;
    pub fn break_it(name: &str, n: i64) -> String {
        format!("Break {name} for {}? It is gone for good.", shards_text(n))
    }
    pub fn every_magic(n: i64, shards: i64) -> String {
        format!("Break all {n} Magic pieces for {}? They are gone for good.", shards_text(shards))
    }
    pub fn unset(gem: &str) -> String {
        format!("Unset the {gem}? It shatters.")
    }
    pub fn imbue(name: &str, tier: &str) -> String {
        format!("Imbue {name} to {tier}? Its lines are rolled fresh.")
    }
}

/// `REFORGE_NOTE`.
pub fn reforge_note(price: Price) -> String {
    format!(
        "A reforge costs {}. It always replaces the line with a different kind, and the price doubles with each reforge on this piece.",
        reforge_price_text(Some(price))
    )
}

/// `HONE_NOTE`.
pub fn hone_note(price: Price) -> String {
    format!(
        "A hone costs {}. The price doubles with each hone, and a line at its highest value can't be honed.",
        reforge_price_text(Some(price))
    )
}

/// A press as the rules answer it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Press {
    /// Its word when it may be pressed: "Reforge", "Hone", "Salvage", "Imprint", "Set", "Unset", "Extract", "Scry", ...
    pub verb: String,
    /// The law's refusal word, None when it may be pressed.
    pub why: Option<String>,
    pub price: Option<Price>,
    /// Asked first (a break, an unsetting, an imbue): the question and the confirming word ("Break it", "Imbue it").
    pub ask: Option<(String, String)>,
}

/// A row of a page: a piece, a kin, a codex entry.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offer {
    pub name: String,
    /// Under the name: the tier, the drawback, where it is said to be.
    pub sub: String,
    /// The price said ("4 Welkynd Shards and 400 gold", "No shards").
    pub price: String,
    /// The row's own press (Salvage, Imbue, Lift, Scry); None where the card holds the presses.
    pub press: Option<Press>,
}

/// The piece picked: its lines, each with its press, and the notes under them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReforgeCard {
    pub title: String,
    pub lines: Vec<(String, Option<Press>)>,
    pub notes: Vec<String>,
}

pub trait ReforgeState {
    /// The pages the host names (`deps.pages`), else [`REFORGE_GUILD_PAGES`].
    fn pages(&self) -> Vec<ReforgePage> {
        REFORGE_GUILD_PAGES.to_vec()
    }
    /// The shards a press may spend, and the gold.
    fn purse(&self) -> Price;
    fn offers(&self, page: ReforgePage) -> Vec<Offer>;
    /// The card of offer `i` (Reforge, Imprint, Codex, Sockets); None where the page has none.
    fn card(&self, page: ReforgePage, i: usize) -> Option<ReforgeCard>;
    /// Salvage: the Magic pieces that would break, and their shards (`EVERY_MAGIC`).
    fn every_magic(&self) -> Option<(i64, i64)> {
        None
    }
    /// The last press's answer as the host heard it: a count that moves with each answer, done or refused, and its
    /// words. The window says each once ([`ReforgeWindow::hear`]).
    fn told(&self) -> Option<(u64, bool, String)> {
        None
    }
    /// The Scry page's row for Codex row `i`'s [`SCRY_FOR_KIN`] (its family), where it has one.
    fn scry_kin(&self, _codex_row: usize) -> Option<usize> {
        None
    }
}

/// Where a press stands: a row's own, a card line's, or Salvage every Magic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressAt {
    Row(usize),
    Line { row: usize, line: usize },
    EveryMagic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReforgeRequest {
    None,
    /// The page changed.
    Page(ReforgePage),
    /// A row picked: the caller may show its picture.
    Pick {
        page: ReforgePage,
        row: usize,
    },
    /// A press, asked first where it asks; the caller runs it and answers with [`ReforgeWindow::said`].
    Press {
        page: ReforgePage,
        at: PressAt,
    },
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Pick(usize),
    Press(PressAt),
    Keep,
}

#[derive(Debug, Default)]
pub struct ReforgeWindow {
    pub tab: usize,
    picked: Option<usize>,
    asking: Option<PressAt>,
    note: Option<(bool, String)>,
    page: Page,
    heard: u64,
}

impl ReforgeWindow {
    /// The last press's word (done, or a refusal).
    pub fn said(&mut self, ok: bool, text: impl Into<String>) {
        self.note = Some((ok, text.into()));
    }

    /// The host's answer `n` said once (a later count is a new answer).
    pub fn hear(&mut self, n: u64, ok: bool, text: &str) {
        if n != self.heard {
            self.heard = n;
            self.said(ok, text);
        }
    }

    fn cur(&self, s: &dyn ReforgeState) -> ReforgePage {
        let pages = s.pages();
        pages.get(self.tab).or(pages.first()).copied().unwrap_or(ReforgePage::Reforge)
    }

    fn label(&self, page: ReforgePage, at: PressAt, p: &Press, have: Price) -> String {
        match p.why.as_deref() {
            Some(why) => match page {
                ReforgePage::Salvage => salvage_label(why).into(),
                ReforgePage::Imbue => imbue_label(why, p.price, have),
                _ => reforge_label(Some(why), p.price, have, &p.verb),
            },
            None => match &p.ask {
                Some((_, confirm)) if self.asking == Some(at) => confirm.clone(),
                _ => p.verb.clone(),
            },
        }
    }

    fn build(&mut self, s: &dyn ReforgeState) -> Built<Target> {
        let pages = s.pages();
        let page = self.cur(s);
        let (only_codex, only_lift) =
            (pages.len() == 1 && pages[0] == ReforgePage::Codex, pages.len() == 1 && pages[0] == ReforgePage::Lift);
        let title = if only_codex {
            CODEX_TITLE
        } else if only_lift {
            LIFT_TITLE
        } else {
            REFORGE_TITLE
        };
        let tabs = if pages.len() < 2 { vec![] } else { pages.iter().map(|p| p.name().to_string()).collect() };
        let mut b = Built::new(title, tabs, self.tab);
        let have = s.purse();
        // the purse heads the list and the last word stands in the foot, so a word never moves the rows under a press
        b.push(Row { label: reforge_purse_text(have.shards, have.gold), tone: Tone::Title, ..Row::default() }, None);
        b.foot(self.note.as_ref().map_or("", |(_, t)| t.as_str()));
        let sub = match page {
            ReforgePage::Codex => CODEX_SUB,
            ReforgePage::Lift => LIFT_SUB,
            ReforgePage::Imbue => IMBUE_SUB,
            _ => REFORGE_SUB,
        };
        b.extend(wrap_rows(sub, Tone::Note));
        let offers = s.offers(page);
        if offers.is_empty() {
            let none = match page {
                ReforgePage::Lift => LIFT_NONE,
                ReforgePage::Sockets => SOCKETS_NONE,
                ReforgePage::Imbue => IMBUE_NONE,
                ReforgePage::Imprint => IMPRINT_NONE,
                _ => "",
            };
            b.extend(wrap_rows(none, Tone::Note));
        }
        // the Reforge page opens on its first piece
        if self.picked.is_none_or(|p| p >= offers.len()) {
            self.picked = (page == ReforgePage::Reforge && !offers.is_empty()).then_some(0);
        }
        if page == ReforgePage::Salvage {
            if let Some((n, shards)) = s.every_magic().filter(|(n, _)| *n > 0) {
                let at = PressAt::EveryMagic;
                let label = if self.asking == Some(at) {
                    "Break them all".to_string()
                } else {
                    format!("Salvage every Magic ({n})")
                };
                // the whole row is the press: its word is longer than a cell
                b.push(Row::plain(label, vec![]), Some(Target::Press(at)));
                b.push(Row::note(shards_text(shards)), Some(Target::Press(at)));
                if self.asking == Some(at) {
                    b.push(
                        Row::plain("", vec![Cell::Button { label: "Keep".into(), enabled: true }]),
                        Some(Target::Keep),
                    );
                }
            }
        }
        for (i, o) in offers.iter().enumerate() {
            let (mut cells, mut whole) = (vec![], None);
            if let Some(p) = &o.press {
                let (cell, w) = press_cell(self.label(page, PressAt::Row(i), p, have), &p.verb, true);
                cells.push(cell);
                whole = w;
            }
            let picked = self.picked == Some(i);
            b.push(Row { label: o.name.clone(), cells, selected: picked, ..Row::default() }, Some(Target::Pick(i)));
            b.extend(whole.into_iter().collect());
            for line in [&o.sub, &o.price].into_iter().filter(|l| !l.is_empty()) {
                b.push(Row::note(line.clone()), Some(Target::Pick(i)));
            }
            if o.press.is_some() && self.asking == Some(PressAt::Row(i)) {
                b.push(Row::plain("", vec![Cell::Button { label: "Keep".into(), enabled: true }]), Some(Target::Keep));
            }
            if !picked {
                continue;
            }
            let Some(card) = s.card(page, i) else { continue };
            b.push(Row::title(card.title.clone()), None);
            for (l, (text, press)) in card.lines.iter().enumerate() {
                let at = PressAt::Line { row: i, line: l };
                let (cells, whole) = match press {
                    Some(p) => {
                        let (cell, w) = press_cell(self.label(page, at, p, have), &p.verb, true);
                        (vec![cell], w)
                    }
                    None => (vec![], None),
                };
                b.push(Row::plain(text.clone(), cells), press.as_ref().map(|_| Target::Press(at)));
                b.extend(whole.into_iter().collect());
                if press.is_some() && self.asking == Some(at) {
                    b.push(
                        Row::plain("", vec![Cell::Button { label: "Keep".into(), enabled: true }]),
                        Some(Target::Keep),
                    );
                }
            }
            for n in &card.notes {
                b.extend(wrap_rows(n, Tone::Note));
            }
        }
        b
    }

    fn press_of(s: &dyn ReforgeState, page: ReforgePage, at: PressAt) -> Option<Press> {
        match at {
            PressAt::Row(i) => s.offers(page).get(i)?.press.clone(),
            PressAt::Line { row, line } => s.card(page, row)?.lines.get(line)?.1.clone(),
            PressAt::EveryMagic => s.every_magic().map(|(n, shards)| Press {
                verb: String::new(),
                why: None,
                price: None,
                ask: Some((ask::every_magic(n, shards), "Break them all".into())),
            }),
        }
    }

    fn press(&mut self, s: &dyn ReforgeState, page: ReforgePage, at: PressAt) -> ReforgeRequest {
        let Some(p) = Self::press_of(s, page, at) else { return ReforgeRequest::None };
        if let Some(why) = &p.why {
            // a refused press says why, and lets a pending ask go
            self.asking = None;
            let text = if page == ReforgePage::Lift { lift_refusal(why) } else { reforge_refusal(why) };
            self.note = Some((false, text.into()));
            return ReforgeRequest::None;
        }
        // the Codex's SCRY_FOR_KIN: to the scryers' page, on the record's family (renderCodex's `scry-kin`)
        if p.verb == SCRY_FOR_KIN {
            let tab = s.pages().iter().position(|g| *g == ReforgePage::Scry);
            let PressAt::Line { row, .. } = at else { return ReforgeRequest::None };
            let Some(tab) = tab else { return ReforgeRequest::None };
            self.tab = tab;
            self.asking = None;
            self.picked = s.scry_kin(row);
            return ReforgeRequest::Page(ReforgePage::Scry);
        }
        if let Some((question, _)) = &p.ask {
            if self.asking != Some(at) {
                self.asking = Some(at);
                self.note = Some((false, question.clone()));
                return ReforgeRequest::None;
            }
        }
        self.asking = None;
        ReforgeRequest::Press { page, at }
    }

    pub fn click(&mut self, s: &dyn ReforgeState, vx: f64, vy: f64) -> ReforgeRequest {
        let b = self.build(s);
        let page = self.cur(s);
        match self.page.hit(&b.view, vx, vy) {
            Some(PageHit::Close) => ReforgeRequest::Close,
            Some(PageHit::Tab(i)) => {
                self.tab = i;
                self.picked = None;
                self.drop_ask();
                self.page.scroll = 0;
                ReforgeRequest::Page(self.cur(s))
            }
            Some(PageHit::Row(r)) => match b.target(r) {
                Some(Target::Press(at @ PressAt::EveryMagic)) => self.press(s, page, at),
                Some(Target::Pick(i)) => {
                    self.picked = Some(i);
                    ReforgeRequest::Pick { page, row: i }
                }
                _ => ReforgeRequest::None,
            },
            Some(PageHit::Cell { row, .. }) => match b.target(row) {
                Some(Target::Press(at)) => self.press(s, page, at),
                Some(Target::Pick(i)) => self.press(s, page, PressAt::Row(i)),
                Some(Target::Keep) => {
                    self.drop_ask();
                    ReforgeRequest::None
                }
                None => ReforgeRequest::None,
            },
            _ => ReforgeRequest::None,
        }
    }

    /// `dropAsk`: a pending ask let go takes its question with it.
    fn drop_ask(&mut self) {
        if self.asking.take().is_some() {
            self.note = None;
        }
    }

    /// Escape lets a pending ask go first, then leaves; the arrows scroll.
    pub fn key_down(&mut self, s: &dyn ReforgeState, code: &str) -> ReforgeRequest {
        if code == "Escape" {
            if self.asking.is_some() {
                self.drop_ask();
                return ReforgeRequest::None;
            }
            return ReforgeRequest::Close;
        }
        let b = self.build(s);
        self.page.key(&b.view, code);
        ReforgeRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn ReforgeState, width: f64, height: f64, font: &Font) {
        if let Some((n, ok, text)) = s.told() {
            self.hear(n, ok, &text);
        }
        let b = self.build(s);
        self.page.draw(out, &b.view, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct S;
    impl ReforgeState for S {
        fn purse(&self) -> Price {
            Price { shards: 3, gold: 100 }
        }
        fn offers(&self, page: ReforgePage) -> Vec<Offer> {
            let press = (page == ReforgePage::Salvage).then(|| Press {
                verb: "Salvage".into(),
                ask: Some((ask::break_it("Ring", 2), "Break it".into())),
                ..Press::default()
            });
            vec![Offer { name: "Ring".into(), sub: "Magic".into(), price: shards_text(2), press }]
        }
        fn card(&self, _p: ReforgePage, _i: usize) -> Option<ReforgeCard> {
            let short = Press {
                verb: "Reforge".into(),
                why: Some("shards".into()),
                price: Some(Price { shards: 5, gold: 10 }),
                ask: None,
            };
            Some(ReforgeCard {
                title: "Ring".into(),
                lines: vec![
                    ("+5 Strength".into(), Some(short)),
                    ("+3 Luck".into(), Some(Press { verb: "Reforge".into(), ..Press::default() })),
                ],
                notes: vec![reforge_note(Price { shards: 5, gold: 10 })],
            })
        }
    }

    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;
    fn y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }

    #[test]
    fn the_card_says_why_and_presses() {
        let mut w = ReforgeWindow::default();
        let b = w.build(&S);
        // sub (2 rows), Ring, Magic, card title, two lines
        let line0 = b.view.rows.iter().position(|r| r.label == "+5 Strength").unwrap();
        assert_eq!(b.view.rows[line0].cells[0], Cell::Button { label: "Reforge".into(), enabled: true });
        assert_eq!(b.view.rows[line0 + 1].label, "Need 2 more shards"); // too long for the cell: beneath it
        assert_eq!(w.click(&S, RIGHT, y(line0)), ReforgeRequest::None);
        assert_eq!(w.note, Some((false, "Not enough Welkynd Shards".into())));
        assert_eq!(
            w.click(&S, RIGHT, y(line0 + 2)),
            ReforgeRequest::Press { page: ReforgePage::Reforge, at: PressAt::Line { row: 0, line: 1 } }
        );
    }

    #[test]
    fn salvage_asks_first() {
        let mut w = ReforgeWindow { tab: 2, ..ReforgeWindow::default() };
        let b = w.build(&S);
        let ring = b.view.rows.iter().position(|r| r.label == "Ring").unwrap();
        assert_eq!(w.click(&S, RIGHT, y(ring)), ReforgeRequest::None);
        assert_eq!(w.note, Some((false, "Break Ring for 2 Welkynd Shards? It is gone for good.".into())));
        let b = w.build(&S);
        assert!(matches!(&b.view.rows[ring].cells[0], Cell::Button { label, .. } if label == "Break it"));
        assert_eq!(
            w.click(&S, RIGHT, y(ring)),
            ReforgeRequest::Press { page: ReforgePage::Salvage, at: PressAt::Row(0) }
        );
        assert_eq!(
            reforge_label(Some("gold"), Some(Price { shards: 0, gold: 150 }), S.purse(), "Imprint"),
            "Need 50 more gold"
        );
    }
}
