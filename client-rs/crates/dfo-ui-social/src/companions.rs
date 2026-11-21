//! The Companions page of the pause menu's Holdings rail (`src/ui/companionRoster.js`), drawn with the classic
//! [`page`](dfo_ui::page) kit: the slots (who fills each, or an open one), the line under them, the sworn revenants at
//! my side (Send away, Gear, Mission, Stars, Release) and away or recovering or abroad (Call, Recall), each with its
//! rank, mood, kind, health, loyalty, art and stars, the two-press Release and Recall, and the retinue's bound.
//! The Gear sheet lists its slots (Take back) and the pack's pieces it could wear (Give); the Mission sheet lists the
//! ventures and the provinces (Send).
//!
//! The rules and every number are the companions' own ([`CompanionState`]): who may be called and why not, an
//! errand's days, danger and odds come as words; nothing here computes a chance. A press is a [`CompanionRequest`].
//!
//! Departures: the portraits in the slot wells and rows are not drawn (a slot shows the name or its initial); the page
//! is its own kit page rather than a pane in the pause window.
use crate::social::wrap_chars;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// `src/systems/companionSlots.js COMPANION_SLOTS`.
pub const COMPANION_SLOTS: usize = 3;
/// `REVENANT_RETINUE_MAX`.
pub const REVENANT_RETINUE_MAX: usize = 6;
/// The pack's pieces the Gear sheet lists before "Show N more".
pub const GIFT_ROWS: usize = 12;
pub const NONE_SWORN_TEXT: &str =
    "No revenant is sworn to you. Defeat one of your revenants and it will yield. Spare it, and it is yours.";

/// `restWords`: how long a fallen one rests yet (`until` and `now` in game minutes).
pub fn rest_words(until: f64, now: f64) -> String {
    let h = ((until - now).max(0.0) / 60.0).ceil();
    if h <= 1.0 {
        "Recovering. Back within the hour".into()
    } else {
        format!("Recovering - {h} hours")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Standing {
    #[default]
    With,
    Away,
    Resting,
    Errand,
}

/// One sworn revenant, as the companions' records say it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sworn {
    pub id: String,
    pub name: String,
    /// "III".
    pub rank: String,
    /// Its personality's label.
    pub mood: Option<String>,
    /// Its kind's name.
    pub kind: Option<String>,
    pub standing: Standing,
    /// Health and its most, at my side.
    pub health: Option<(f64, f64)>,
    /// The resting or abroad line ([`rest_words`], or where it went and when it is back).
    pub away_line: String,
    /// Loyalty and its word (Devoted, Loyal, Wavering, Restless).
    pub loyalty: Option<(i32, String)>,
    /// Its art, for me, in a line.
    pub art: Option<String>,
    /// "Level 4 - 2 stars to set".
    pub stars: String,
    pub stars_left: bool,
    /// What it carries and wears (its release gives them back).
    pub carries: usize,
    /// Why Call is refused now, if it is.
    pub call_refusal: Option<String>,
}

/// One of the crew ashore, who takes a slot too.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Crewman {
    pub name: String,
    pub role: String,
}

/// A slot of its kit: what it wears, its note, and whether Take back goes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KitSlot {
    pub key: String,
    pub label: String,
    /// The piece worn, or `None` ("Its own" or "None").
    pub worn: Option<String>,
    pub note: String,
}

/// A piece of my pack it could wear: "Iron Mace - Weapon", and why Give is refused if it is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gift {
    pub id: String,
    pub line: String,
    pub why: Option<String>,
}

/// One province an errand may go to, its words given.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Destination {
    pub key: String,
    /// "Skyrim - 3 days, danger II".
    pub line: String,
    /// "Fair 45%".
    pub odds: String,
}

pub trait CompanionState {
    fn with_you(&self) -> Vec<Sworn>;
    fn away(&self) -> Vec<Sworn>;
    fn crew(&self) -> Vec<Crewman>;
    /// The slots taken at my side.
    fn used(&self) -> usize;
    /// Sworn to me in all.
    fn retinue(&self) -> usize;
    /// The kit sheet: its rule line, its slots, the pack's pieces and the odds line.
    fn kit(&self, _id: &str) -> (String, Vec<KitSlot>, Vec<Gift>, String) {
        Default::default()
    }
    /// The ventures: key, label, blurb.
    fn ventures(&self) -> Vec<(String, String, String)> {
        Vec::new()
    }
    fn destinations(&self, _id: &str) -> Vec<Destination> {
        Vec::new()
    }
    /// Why it cannot go abroad now, if it cannot.
    fn errand_refusal(&self, _id: &str) -> Option<String> {
        None
    }
    /// The Mission sheet's foot lines.
    fn errand_foot(&self) -> Vec<String> {
        Vec::new()
    }
    /// Its sky can be opened over the window.
    fn has_stars(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompanionRequest {
    None,
    Close,
    SendAway(String),
    Call(String),
    Release(String),
    Recall(String),
    Stars(String),
    TakeBack { id: String, slot: String },
    Give { id: String, piece: String },
    Errand { id: String, place: String, venture: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    Gear,
    Errand,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Row(String),
    Confirm(String),
    RecallAsk(String),
    Take(String, String),
    Give(String, String),
    More(String),
    Venture(i32),
    Send(String, String),
}

#[derive(Debug, Default)]
pub struct CompanionsPage {
    /// The one whose Release is being asked.
    pub confirm: Option<String>,
    /// The one abroad whose Recall is being asked.
    pub recall: Option<String>,
    pub sheet: Option<(String, Sheet)>,
    /// The venture the Mission sheet would send it on (an index into the ventures).
    pub venture: usize,
    /// The last refusal, said under its row.
    pub notice: Option<(String, String)>,
    all_pieces: Option<String>,
    kit: Page,
}

/// A long note as several rows (the kit cuts a row).
fn notes(text: &str, push: &mut impl FnMut(Row, Act)) {
    for line in wrap_chars(text, 44) {
        push(Row::note(line), Act::None);
    }
}

fn btn(label: &str, enabled: bool) -> Cell {
    Cell::Button { label: label.into(), enabled }
}

impl CompanionsPage {
    /// Forgets the visit's asks (an armed Release, an open sheet), as each mount of the pause menu does.
    pub fn reset(&mut self) {
        *self = CompanionsPage::default();
    }

    fn view(&self, s: &dyn CompanionState) -> (PageView, Vec<Act>) {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        let (with_you, away, crew, used) = (s.with_you(), s.away(), s.crew(), s.used());
        push(Row::title(format!("Companions ({used} of {COMPANION_SLOTS} at your side)")), Act::None);
        let filled: Vec<String> = with_you
            .iter()
            .map(|r| r.name.clone())
            .chain(crew.iter().map(|c| {
                let role = if c.role.is_empty() { String::new() } else { format!(" ({})", c.role) };
                format!("{}{role}", c.name)
            }))
            .collect();
        let slots: Vec<Cell> =
            (0..COMPANION_SLOTS).map(|i| Cell::Text(filled.get(i).cloned().unwrap_or_else(|| "+".into()))).collect();
        push(Row::plain("Slots", slots), Act::None);
        let line = if !crew.is_empty() {
            let n = if crew.len() == 1 { "a slot".to_string() } else { format!("{} slots", crew.len()) };
            let names: Vec<&str> = crew.iter().map(|c| c.name.as_str()).collect();
            format!("Your crew ashore take {n} too: {}.", names.join(", "))
        } else if used >= COMPANION_SLOTS {
            "Every slot is taken. Send one away to call another.".into()
        } else {
            "Call a sworn companion to fill an open slot.".into()
        };
        notes(&line, &mut push);
        for (title, list) in [("At your side", &with_you), ("Away", &away)] {
            if list.is_empty() {
                continue;
            }
            push(Row::title(title), Act::None);
            for r in list.iter() {
                self.sworn_rows(s, r, &mut push);
            }
        }
        if with_you.is_empty() && away.is_empty() {
            notes(NONE_SWORN_TEXT, &mut push);
        }
        let n = s.retinue();
        if n > 0 {
            let room = if n >= REVENANT_RETINUE_MAX { " Release one to make room for another." } else { "" };
            notes(&format!("Sworn to you: {n} of {REVENANT_RETINUE_MAX}.{room}"), &mut push);
        }
        (PageView { title: "Companions".into(), rows, ..PageView::default() }, acts)
    }

    fn sworn_rows(&self, s: &dyn CompanionState, r: &Sworn, push: &mut impl FnMut(Row, Act)) {
        let state = match r.standing {
            Standing::With => "At your side",
            Standing::Resting => "Recovering",
            Standing::Errand => "Abroad",
            Standing::Away => "Away",
        };
        push(Row::plain(format!("{} - {state}", r.name), vec![]), Act::None);
        let sub: Vec<String> =
            [r.mood.clone(), Some(format!("Rank {}", r.rank)), r.kind.clone()].into_iter().flatten().collect();
        push(Row::note(sub.join(" - ")), Act::None);
        match (r.standing, r.health) {
            (Standing::With, Some((h, hm))) if hm > 0.0 => {
                let hp = format!("{} / {}", h.round().max(0.0), hm.round());
                push(Row::plain("Health", vec![Cell::Text(hp)]), Act::None);
            }
            (Standing::Resting | Standing::Errand, _) => push(Row::note(r.away_line.clone()), Act::None),
            _ => {}
        }
        if let Some((v, word)) = &r.loyalty {
            push(Row::plain(format!("Loyalty {v} of 100"), vec![Cell::Text(word.clone())]), Act::None);
        }
        if let Some(art) = &r.art {
            push(Row::note(art.clone()), Act::None);
        }
        let stars =
            Row { label: r.stars.clone(), tone: if r.stars_left { Tone::Good } else { Tone::Note }, ..Row::default() };
        push(stars, Act::None);
        if let Some((id, text)) = &self.notice {
            if *id == r.id {
                push(Row { label: text.clone(), tone: Tone::Bad, ..Row::default() }, Act::None);
            }
        }
        let id = r.id.clone();
        if self.confirm.as_deref() == Some(&r.id) {
            let n = r.carries;
            let gives = match n {
                0 => String::new(),
                1 => ", giving back what it carries (one item)".into(),
                n => format!(", giving back what it carries ({n} items)"),
            };
            notes(&format!("Release {}? It is freed from its oath and leaves you for good{gives}.", r.name), push);
            push(Row::plain("", vec![btn("Release", true), btn("Keep", true)]), Act::Confirm(id));
            return;
        }
        if r.standing == Standing::Errand {
            if self.recall.as_deref() == Some(&r.id) {
                push(Row::note(format!("Recall {}? It returns now with nothing and must rest.", r.name)), Act::None);
                push(Row::plain("", vec![btn("Recall", true), btn("Let it go on", true)]), Act::RecallAsk(id));
            } else {
                push(Row::plain("", vec![btn("Recall", true)]), Act::Row(id));
            }
            return;
        }
        let mut cells = Vec::new();
        if r.standing == Standing::With {
            cells.push(btn("Send away", true));
        } else {
            cells.push(btn("Call", r.call_refusal.is_none()));
        }
        cells.push(btn("Gear", true));
        cells.push(btn("Mission", true));
        if s.has_stars() {
            cells.push(btn("Stars", true));
        }
        push(Row::plain("", cells), Act::Row(id.clone()));
        // five acts do not fit one row of the kit's cells: Release stands on its own under them
        push(Row::plain("", vec![btn("Release", true)]), Act::Row(id.clone()));
        if let (Standing::Away | Standing::Resting, Some(why)) = (r.standing, &r.call_refusal) {
            push(Row::note(format!("Call: {why}")), Act::None);
        }
        match &self.sheet {
            Some((sid, Sheet::Gear)) if *sid == r.id => self.gear_rows(s, &r.id, push),
            Some((sid, Sheet::Errand)) if *sid == r.id => self.errand_rows(s, &r.id, push),
            _ => {}
        }
    }

    fn gear_rows(&self, s: &dyn CompanionState, id: &str, push: &mut impl FnMut(Row, Act)) {
        let (rule, slots, gifts, odds) = s.kit(id);
        push(Row::title("Its kit"), Act::None);
        if !rule.is_empty() {
            push(Row::note(rule), Act::None);
        }
        for k in slots {
            let worn = k.worn.clone().unwrap_or_else(|| if k.key == "charm" { "None" } else { "Its own" }.into());
            let cells = if k.worn.is_some() { vec![btn("Take back", true)] } else { vec![] };
            push(Row::plain(format!("{}: {worn}", k.label), cells), Act::Take(id.into(), k.key));
            if !k.note.is_empty() {
                push(Row::note(k.note), Act::None);
            }
        }
        if !odds.is_empty() {
            push(Row::note(odds), Act::None);
        }
        if gifts.is_empty() {
            return push(Row::note("Nothing in your pack that it could wear."), Act::None);
        }
        push(Row::title("From your pack"), Act::None);
        let all = self.all_pieces.as_deref() == Some(id);
        let shown = if all { gifts.len() } else { gifts.len().min(GIFT_ROWS) };
        for g in &gifts[..shown] {
            push(Row::plain(g.line.clone(), vec![btn("Give", g.why.is_none())]), Act::Give(id.into(), g.id.clone()));
            if let Some(why) = &g.why {
                push(Row::note(why.clone()), Act::None);
            }
        }
        if shown < gifts.len() {
            let more = format!("Show {} more", gifts.len() - shown);
            push(Row::plain("", vec![btn(&more, true)]), Act::More(id.into()));
        }
    }

    fn errand_rows(&self, s: &dyn CompanionState, id: &str, push: &mut impl FnMut(Row, Act)) {
        push(Row::title("Send it abroad"), Act::None);
        let why = s.errand_refusal(id);
        if let Some(w) = &why {
            push(Row { label: w.clone(), tone: Tone::Bad, ..Row::default() }, Act::None);
        }
        let ventures = s.ventures();
        if let Some((_, label, blurb)) = ventures.get(self.venture.min(ventures.len().saturating_sub(1))) {
            push(Row::plain("Venture", vec![Cell::Step(label.clone())]), Act::Venture(0));
            push(Row::note(format!("{label}: {blurb}.")), Act::None);
        }
        for d in s.destinations(id) {
            let cells = vec![Cell::Text(d.odds), btn("Send", why.is_none())];
            push(Row::plain(d.line, cells), Act::Send(id.into(), d.key));
        }
        for line in s.errand_foot() {
            push(Row::note(line), Act::None);
        }
    }

    pub fn click(&mut self, s: &dyn CompanionState, vx: f64, vy: f64) -> CompanionRequest {
        let (v, acts) = self.view(s);
        let (row, cell, dir) = match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => return CompanionRequest::Close,
            Some(PageHit::Cell { row, cell, dir }) => (row, cell, dir),
            _ => return CompanionRequest::None,
        };
        let label = match &v.rows[row].cells[cell] {
            Cell::Button { label, .. } => label.clone(),
            _ => String::new(),
        };
        match acts[row].clone() {
            Act::Row(id) => self.row_press(s, id, &label),
            Act::Confirm(id) => {
                self.confirm = None;
                self.notice = None;
                if label == "Release" {
                    CompanionRequest::Release(id)
                } else {
                    CompanionRequest::None
                }
            }
            Act::RecallAsk(id) => {
                self.recall = None;
                if label == "Recall" {
                    self.notice = None;
                    CompanionRequest::Recall(id)
                } else {
                    CompanionRequest::None
                }
            }
            Act::Take(id, slot) => CompanionRequest::TakeBack { id, slot },
            Act::Give(id, piece) => CompanionRequest::Give { id, piece },
            Act::More(id) => {
                self.all_pieces = Some(id);
                CompanionRequest::None
            }
            Act::Venture(_) => {
                let n = s.ventures().len().max(1) as i32;
                self.venture = ((self.venture as i32 + dir).rem_euclid(n)) as usize;
                CompanionRequest::None
            }
            Act::Send(id, place) => {
                let ventures = s.ventures();
                let shown = self.venture.min(ventures.len().saturating_sub(1));
                let venture = ventures.get(shown).map(|v| v.0.clone()).unwrap_or_default();
                CompanionRequest::Errand { id, place, venture }
            }
            Act::None => CompanionRequest::None,
        }
    }

    fn row_press(&mut self, s: &dyn CompanionState, id: String, label: &str) -> CompanionRequest {
        match label {
            "Send away" => {
                self.notice = None;
                CompanionRequest::SendAway(id)
            }
            "Call" => CompanionRequest::Call(id),
            "Recall" => {
                self.notice = None;
                self.recall = Some(id);
                CompanionRequest::None
            }
            "Stars" if s.has_stars() => {
                self.notice = None;
                CompanionRequest::Stars(id)
            }
            "Release" => {
                self.confirm = Some(id);
                self.notice = None;
                CompanionRequest::None
            }
            "Gear" | "Mission" => {
                let kind = if label == "Gear" { Sheet::Gear } else { Sheet::Errand };
                let open = self.sheet.as_ref().is_some_and(|(i, k)| *i == id && *k == kind);
                self.sheet = if open { None } else { Some((id, kind)) };
                self.notice = None;
                CompanionRequest::None
            }
            _ => CompanionRequest::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn CompanionState, code: &str) -> CompanionRequest {
        if code == "Escape" {
            return CompanionRequest::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        CompanionRequest::None
    }

    pub fn wheel(&mut self, s: &dyn CompanionState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn CompanionState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct Retinue;
    impl CompanionState for Retinue {
        fn with_you(&self) -> Vec<Sworn> {
            vec![Sworn {
                id: "r1".into(),
                name: "Grub".into(),
                rank: "II".into(),
                health: Some((30.0, 40.0)),
                stars: "Level 3 - no stars to set yet".into(),
                carries: 2,
                ..Sworn::default()
            }]
        }
        fn away(&self) -> Vec<Sworn> {
            vec![]
        }
        fn crew(&self) -> Vec<Crewman> {
            vec![]
        }
        fn used(&self) -> usize {
            1
        }
        fn retinue(&self) -> usize {
            1
        }
        fn ventures(&self) -> Vec<(String, String, String)> {
            vec![("plunder".into(), "Plunder".into(), "gold".into()), ("lore".into(), "Lore".into(), "books".into())]
        }
        fn destinations(&self, _id: &str) -> Vec<Destination> {
            vec![Destination {
                key: "skyrim".into(),
                line: "Skyrim - 3 days, danger II".into(),
                odds: "Fair 45%".into(),
            }]
        }
    }

    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;
    fn y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }

    #[test]
    fn rest_words_match_the_js() {
        assert_eq!(rest_words(100.0, 50.0), "Recovering. Back within the hour");
        assert_eq!(rest_words(300.0, 50.0), "Recovering - 5 hours");
    }

    #[test]
    fn rows_answer() {
        let mut p = CompanionsPage::default();
        // title, slots, line, At your side, Grub, sub, Health, stars, acts, Release, foot
        let cell = |i: usize, n: usize| CONTENT[0] + CONTENT[2] - 2.0 - (n - i) as f64 * 58.0 + 4.0;
        assert_eq!(p.click(&Retinue, cell(0, 3), y(8)), CompanionRequest::SendAway("r1".into()));
        assert_eq!(p.click(&Retinue, RIGHT, y(9)), CompanionRequest::None);
        assert_eq!(p.confirm.as_deref(), Some("r1"));
        // the ask: ..., stars, its three note rows, Release/Keep
        assert_eq!(p.click(&Retinue, cell(0, 2), y(11)), CompanionRequest::Release("r1".into()));
        // the Mission sheet: acts row's third cell
        p.click(&Retinue, cell(2, 3), y(8));
        assert!(matches!(p.sheet, Some((_, Sheet::Errand))));
        // ... acts, Release, Send it abroad, Venture, note, Skyrim
        p.click(&Retinue, cell(0, 1) + 50.0, y(11));
        assert_eq!(p.venture, 1);
        assert_eq!(
            p.click(&Retinue, RIGHT, y(13)),
            CompanionRequest::Errand { id: "r1".into(), place: "skyrim".into(), venture: "lore".into() }
        );
    }
}
