//! The Captain page (src/ui/captainPage.js) on the pause menu's Holdings rail, after the Fleet: the captain's level and
//! stars, the standing with each of the Bay's three crowns (the rank, how far the next lies, the favours in its
//! harbours or that none are kept), the letter of marque, the contracts, the treasure charts and the log.
//!
//! Drawn with the classic [`page`](dfo_ui::page) kit, as the Holdings tab's Stable page is (dfo-ui-social), in place
//! of the pause window's DOM pane: each card is a title row with its state, its meter as `now / max`, and its lines.
//! The model is the host's (the ledger's ranks and levels already read); the one press, Open the stars, goes out as
//! [`CaptainRequest::OpenStars`].

use dfo_intent::UiAsk;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// A rank's favours (`RANK_PERKS`' row).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Perks {
    pub yard: f64,
    pub pay: f64,
    pub offers: u32,
    pub marque: bool,
    pub admiralty: bool,
    pub seasoned: bool,
    pub relief: bool,
}

fn pc(x: f64) -> String {
    format!("{}%", (x * 100.0).round())
}

/// `perkWords`: a rank's favours in words, " - " between them; empty for none.
pub fn perk_words(p: Option<&Perks>) -> String {
    let Some(p) = p else { return String::new() };
    let mut out = Vec::new();
    if p.yard != 0.0 {
        out.push(format!("the shipwright's repairs and powder {} off", pc(p.yard)));
    }
    if p.pay != 0.0 || p.offers > 0 {
        let more = match p.offers {
            0 => String::new(),
            1 => ", 1 more offer a day".into(),
            n => format!(", {n} more offers a day"),
        };
        out.push(format!("the harbor board pays {} more{more}", pc(p.pay)));
    }
    if p.marque {
        out.push("a letter of marque".into());
    }
    if p.admiralty {
        out.push("the Admiralty's Carrack".into());
    }
    if p.seasoned {
        out.push("seasoned hands hired".into());
    }
    if p.relief {
        out.push("its navy always answers you".into());
    }
    out.join(" - ")
}

/// A meter as the page shows it: how far along, of how much, and its words.
#[derive(Debug, Clone, PartialEq)]
pub struct Meter {
    pub now: f64,
    pub max: f64,
    pub label: String,
}

/// `standingMeter`: from the rank's floor (`floor`, none for an Unsworn captain: the standing itself below 0) to the
/// next rank's (`next`: its standing and title), or full at the top.
pub fn standing_meter(standing: f64, floor: Option<f64>, next: Option<(f64, &str)>) -> Meter {
    let floor = floor.unwrap_or(standing.min(0.0));
    match next {
        Some((at, title)) => Meter {
            now: (standing - floor).max(0.0),
            max: at - floor,
            label: format!("{} to {title}", (at - standing).max(0.0)),
        },
        None => Meter { now: 1.0, max: 1.0, label: "The highest rank".into() },
    }
}

/// The captain's level and stars (`m.stars`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stars {
    pub level: u32,
    pub xp: f64,
    /// The next level's experience, none at the top.
    pub next: Option<f64>,
    /// This level's floor (`xpForLevel(level)`).
    pub floor: f64,
    pub points: u32,
    pub set: u32,
}

/// `levelMeter`: from this level's floor to the next's, full at the top.
pub fn level_meter(s: &Stars) -> Meter {
    match s.next {
        None => Meter { now: 1.0, max: 1.0, label: "Maximum level".into() },
        Some(next) => Meter {
            now: (s.xp - s.floor).max(0.0),
            max: (next - s.floor).max(1.0),
            label: format!("{} XP to level {}", group((next - s.xp).max(0.0)), s.level + 1),
        },
    }
}

/// `toLocaleString('en-US')` for a whole number.
fn group(n: f64) -> String {
    let d = (n.round() as i64).to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// One crown's standing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Crown {
    pub crown: String,
    pub ruler: String,
    pub standing: f64,
    /// The rank's number (0 Unsworn) and its title.
    pub rank: u32,
    pub title: String,
    /// The rank's own floor; none for Unsworn.
    pub floor: Option<f64>,
    /// The next rank's standing and title; none at the top.
    pub next: Option<(f64, String)>,
    /// Its harbours keep no favours (notoriety at `PERKS_REFUSED_AT` and over).
    pub refused: bool,
    pub perks: Option<Perks>,
}

/// A contract or a treasure chart: its title, its state (a contract's), its line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub title: String,
    pub state: Option<String>,
    pub line: Option<String>,
}

/// The page's model (the Holdings provider's `captain.model()`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaptainModel {
    pub stars: Option<Stars>,
    /// The stars may be opened (the Growth tab, or over the world).
    pub can_open: bool,
    pub crowns: Vec<Crown>,
    /// The letter of marque: whose and the days left.
    pub marque: Option<(String, u32)>,
    pub contracts: Vec<Entry>,
    pub charts: Vec<Entry>,
    pub log: Vec<(String, String)>,
}

/// The page's one press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptainRequest {
    OpenStars,
    Close,
}

impl CaptainRequest {
    pub fn ask(self) -> UiAsk {
        let verb = match self {
            CaptainRequest::OpenStars => "openStars",
            CaptainRequest::Close => "close",
        };
        UiAsk { screen: "captain".into(), verb: verb.into(), args: vec![] }
    }
}

const INTRO: &str = "The Bay's three crowns rank you by your deeds at sea. Defeating pirates in their waters and \
finishing their harbor contracts raises your rank. Piracy against their ships lowers it. Each rank brings favors in that \
crown's harbors.";
const WHAT: &str = "Master stars improve your ships' speed, steering, cargo, hull and trade prices. Commander stars \
improve guns, shot and boarding. Your captain's level also opens metal refits, from Steel at level 3 up to Daedric.";

fn meter_row(label: &str, m: &Meter) -> Row {
    Row::plain(label, vec![Cell::Text(format!("{} / {}", m.now.round(), m.max.round()))])
}

fn card(rows: &mut Vec<Row>, name: &str, state: Option<&str>, tone: Tone) {
    let mut r = Row::plain(name, state.map(|s| vec![Cell::Text(s.into())]).unwrap_or_default());
    r.tone = tone;
    rows.push(r);
}

/// `drawCaptainPage`'s rows, and the row Open the stars stands on.
pub fn captain_rows(m: Option<&CaptainModel>) -> (Vec<Row>, Option<usize>) {
    let mut rows = Vec::new();
    let Some(m) = m else {
        rows.push(Row::note("Your standing at sea is shown once you are in the game."));
        return (rows, None);
    };
    let mut open = None;
    if let Some(s) = &m.stars {
        card(&mut rows, "The Captain's Stars", Some(&format!("Level {}", s.level)), Tone::Title);
        let mtr = level_meter(s);
        rows.push(meter_row("XP", &mtr));
        rows.push(Row::note(mtr.label));
        let left = s.points.saturating_sub(s.set);
        rows.push(Row::note(if left > 0 {
            format!("{} of {} stars set - {left} to spend.", s.set, s.points)
        } else {
            format!("{} of {} stars set.", s.set, s.points)
        }));
        rows.push(Row::note(WHAT));
        if m.can_open {
            open = Some(rows.len());
            rows.push(Row::plain("", vec![Cell::Button { label: "Open the stars".into(), enabled: true }]));
        }
    }
    rows.push(Row::note(INTRO));
    for c in &m.crowns {
        card(&mut rows, &c.crown, Some(&c.title), if c.refused { Tone::Bad } else { Tone::Title });
        rows.push(Row::note(format!("{}'s waters - standing {}", c.ruler, c.standing)));
        let mtr = standing_meter(c.standing, c.floor, c.next.as_ref().map(|(a, t)| (*a, t.as_str())));
        rows.push(meter_row("Rank", &mtr));
        rows.push(Row::note(mtr.label));
        let words = perk_words(c.perks.as_ref());
        if c.refused {
            rows.push(Row::note("Your notoriety in these waters is too high for any favors in its harbors."));
        } else if !words.is_empty() {
            rows.push(Row::note(format!("In its harbors: {words}.")));
        }
    }
    if let Some((crown, days)) = &m.marque {
        let d = if *days == 1 { "day" } else { "days" };
        rows.push(Row::note(format!(
            "Sailing under {crown}'s letter of marque ({days} {d} left). {crown} counts its rivals' ships as lawful \
             prizes, though their own crowns still call it piracy. {crown}'s own ships are not prizes."
        )));
    }
    let entries = |rows: &mut Vec<Row>, head: String, list: &[Entry]| {
        if list.is_empty() {
            return;
        }
        rows.push(Row::title(head));
        for k in list {
            card(rows, &k.title, k.state.as_deref(), Tone::Plain);
            if let Some(l) = &k.line {
                rows.push(Row::note(l.clone()));
            }
        }
    };
    entries(&mut rows, format!("Contracts ({})", m.contracts.len()), &m.contracts);
    entries(&mut rows, format!("Treasure charts ({})", m.charts.len()), &m.charts);
    rows.push(Row::title("The log"));
    for (label, value) in &m.log {
        rows.push(Row::plain(label.clone(), vec![Cell::Text(value.clone())]));
    }
    (rows, open)
}

/// The page: its scroll kept between frames.
#[derive(Debug, Default)]
pub struct CaptainPage {
    kit: Page,
}

impl CaptainPage {
    fn view(m: Option<&CaptainModel>) -> (PageView, Option<usize>) {
        let (rows, open) = captain_rows(m);
        (PageView { title: "Captain".into(), tabs: vec![], tab: 0, rows, foot: String::new() }, open)
    }

    pub fn click(&mut self, m: Option<&CaptainModel>, vx: f64, vy: f64) -> Option<CaptainRequest> {
        let (v, open) = Self::view(m);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => Some(CaptainRequest::Close),
            Some(PageHit::Cell { row, .. }) if Some(row) == open => Some(CaptainRequest::OpenStars),
            _ => None,
        }
    }

    pub fn key(&mut self, m: Option<&CaptainModel>, code: &str) -> Option<CaptainRequest> {
        let (v, _) = Self::view(m);
        matches!(self.kit.key(&v, code), Some(PageHit::Close)).then_some(CaptainRequest::Close)
    }

    pub fn wheel(&mut self, m: Option<&CaptainModel>, dir: i32) {
        let (v, _) = Self::view(m);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, m: Option<&CaptainModel>, width: f64, height: f64, font: &Font) {
        let (v, _) = Self::view(m);
        self.kit.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_meters() {
        let p = Perks { yard: 0.1, pay: 0.15, offers: 1, marque: true, ..Perks::default() };
        assert_eq!(
            perk_words(Some(&p)),
            "the shipwright's repairs and powder 10% off - the harbor board pays 15% more, 1 more offer a day - a \
             letter of marque"
        );
        let m = standing_meter(-99.0, None, Some((15.0, "Sworn Captain")));
        assert_eq!((m.now, m.max, m.label.as_str()), (0.0, 114.0, "114 to Sworn Captain"));
        assert_eq!(standing_meter(300.0, Some(250.0), None).label, "The highest rank");
        let s = Stars { level: 4, xp: 2500.0, next: Some(4000.0), floor: 2000.0, points: 3, set: 1 };
        assert_eq!(level_meter(&s).label, "1,500 XP to level 5");
        let model = CaptainModel { stars: Some(s), can_open: true, ..CaptainModel::default() };
        let (rows, open) = captain_rows(Some(&model));
        assert!(rows.iter().any(|r| r.label == "1 of 3 stars set - 2 to spend."));
        assert_eq!(rows[open.unwrap()].cells, vec![Cell::Button { label: "Open the stars".into(), enabled: true }]);
        assert_eq!(captain_rows(None).0.len(), 1);
    }
}
