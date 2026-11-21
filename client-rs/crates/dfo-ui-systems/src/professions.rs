//! The professions pages, ported from `src/ui/professions/profPages.js` (with `src/ui/professions/craftHall.js`'s words in [`hall`] and
//! `src/ui/professions/masterBox.js` in [`master`]), drawn with dfo-ui's [`page`](dfo_ui::page) kit: three tabs (Professions, Crafting,
//! Stores) as `PROF_PAGE_SECTIONS` lays them.
//!
//! - **Professions**: the ten professions by group with their rank and bar; the picked one's rank line, XP line,
//!   notes, what raises it, the first-time bonuses, the specialisation cards (a change pressed twice), the unlocks,
//!   the crafter's limit and Gentle work.
//! - **Crafting**: the five crafts' headers, the limit's rule, the station tiles (Here or Away) and each worked
//!   station's box: its works, its families, its recipes, the picked recipe's goods, Craft, Quick craft, Craft x N,
//!   the act's panel while one runs, and the Master's work.
//! - **Stores**: the search, the sort, the families, the held materials and the picked one's Withdraw.
//!
//! Every figure (ranks, XP, counts, the goods held, whether a recipe is open or a card locked) is the professions'
//! rules', handed in through [`ProfState`]; the pages keep only what the JS keeps in module state (the pick, the armed
//! card, the Stores' search and sort, the station picks) and answer every press as a [`ProfRequest`].
//! [`hud`] draws the prompt, toasts, chip and banner; [`reticle`] the act on the crosshair (its tones are
//! `src/ui/professions/profActStyle.js`'s, and `src/ui/professions/profStationStyle.js`'s bar tones are the act panel's below).

pub mod hall;
pub mod hud;
pub mod master;
pub mod reticle;

use std::collections::HashMap;

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone, CONTENT, ROW_H};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;

use hall::{
    craft_head, firsts_line, make_word, number, owed_name, rank_word, stores_rows, stores_split, OwedFirst, Standing,
    StoreEntry, StoresSort, OWED_SHOWN,
};
use master::{MasterPicks, MasterView};
use reticle::{BRASS, BRASS_HI, INK, PARCH};

/// `PROF_RANK_MAX`.
pub const PROF_RANK_MAX: i64 = 100;
/// `CRAFT_TIMES_MAX`.
pub const CRAFT_TIMES_MAX: i64 = 10;
/// src/net/professionLaw.js `WITHDRAW_MAX`: the most one withdrawal takes.
pub const WITHDRAW_MAX: i64 = 200;

/// The three tabs, `PROF_PAGE_SECTIONS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProfTab {
    #[default]
    Professions,
    Crafting,
    Stores,
}

impl ProfTab {
    pub const ALL: [ProfTab; 3] = [ProfTab::Professions, ProfTab::Crafting, ProfTab::Stores];

    pub fn word(self) -> &'static str {
        match self {
            ProfTab::Professions => "Professions",
            ProfTab::Crafting => "Crafting",
            ProfTab::Stores => "Stores",
        }
    }
}

/// `STATION_TILES`: each station's tile name.
pub const STATION_TILES: [(&str, &str); 11] = [
    ("forge", "Forge"),
    ("anvil", "Anvil"),
    ("temper-anvil", "Temper (anvil)"),
    ("workbench", "Workbench"),
    ("loom", "Loom"),
    ("temper-loom", "Temper (loom)"),
    ("mason", "Mason's bench"),
    ("fire", "Fire"),
    ("jeweller", "Jeweler's bench"),
    ("alchemy", "Alchemy"),
    ("enchant", "Enchanting"),
];

/// A profession's row (and a craft's header on the Crafting page).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfRow {
    pub id: String,
    pub name: String,
    pub gathering: bool,
    pub rank: i64,
    /// `rankName(rank)`: Novice, Apprentice ...
    pub rank_name: String,
    /// `trackBar` as a share.
    pub bar: f64,
    /// `xpLine` with `toNextWords` (" · 350 XP to rank 35") when the bar is not full.
    pub xp_line: String,
    /// `firstsLine` of a craft ('' for a gathering).
    pub firsts: String,
}

impl ProfRow {
    /// "Master 100" or "{rankName} {rank}".
    pub fn rank_text(&self) -> String {
        if self.rank >= PROF_RANK_MAX {
            "Master 100".into()
        } else {
            format!("{} {}", self.rank_name, self.rank)
        }
    }
}

/// A specialisation card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpecCard {
    pub id: String,
    pub name: String,
    pub text: String,
    /// A merged craft's discipline (`disciplineName`).
    pub of: Option<String>,
    /// Its slice is to come (`LATER_WORDS`): named, never chosen.
    pub later: Option<String>,
    /// A change to it is on its way: "In effect from {date}".
    pub coming: Option<String>,
}

/// One rank's cards.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpecRank {
    pub rank: i64,
    pub chosen: Option<String>,
    /// The track's rank is under this, or it is not practised: every card locked.
    pub locked: bool,
    /// The merge's free change (`tr.free`).
    pub free: bool,
    /// The choice's day of trial: free until this date.
    pub trial_until: Option<String>,
    /// A paid change gated (a change on its way or the week's lock).
    pub waits: bool,
    /// "Next change from {date}".
    pub lock_until: Option<String>,
    /// `RESPEC.marks`, `RESPEC.days`.
    pub cost: i64,
    pub days: i64,
    pub cards: Vec<SpecCard>,
}

/// The picked profession's pane.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfPane {
    pub row: ProfRow,
    pub crafting: bool,
    /// The day's lines and the how-to notes, in the JS's order.
    pub notes: Vec<String>,
    /// `xpSources`' rows and `gradeNote`.
    pub raises: Vec<(String, String)>,
    pub grade_note: String,
    pub firsts: Option<Standing>,
    pub owed: Vec<OwedFirst>,
    pub specs: Vec<SpecRank>,
    /// What the rank unlocks: the thing, the rank it opens at, open now.
    pub unlocks: Vec<(String, i64, bool)>,
    /// `craftsAboveJourneyman` and `CRAFTS_ABOVE_JOURNEYMAN`.
    pub above_journeyman: (i64, i64),
    /// `limitRuleLine`.
    pub limit_rule: String,
}

/// A no-act work (a smelt, a saw, a burn) with its count.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkRow {
    pub id: String,
    /// Its inputs as the Stores hold them.
    pub line: String,
    /// Its button ("Smelt", "Saw").
    pub verb: String,
    /// How many the held goods make.
    pub most: i64,
    pub enabled: bool,
}

/// A recipe's row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecipeRow {
    pub id: String,
    pub name: String,
    pub family: String,
    pub rank: i64,
    pub open: bool,
    pub can: bool,
    pub raw: bool,
    pub later: Option<String>,
    /// `recipeFirstOwed`.
    pub first: Option<bool>,
}

impl RecipeRow {
    /// The row's word: the later slice's, `makeWord`, or the rank it opens at.
    pub fn word(&self) -> String {
        match &self.later {
            Some(w) => w.clone(),
            None if self.open => make_word(self.can, self.raw).into(),
            None => rank_word(self.rank),
        }
    }
}

/// An act's bar on the station (the heat, the stitch's beat): the band, the marker and the strikes' pips.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActBar {
    /// The band's start and width, `0..1`.
    pub band: [f64; 2],
    pub mark: f64,
    pub in_band: bool,
    /// Each strike: hit, missed, or to come.
    pub strikes: Vec<Option<bool>>,
}

/// The station's act while it runs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActPanel {
    pub how: String,
    pub bar: Option<ActBar>,
    /// A press the act takes ("Strike"); the drawn acts (the plane, the chisel) take the pointer instead.
    pub press: Option<String>,
    pub slips: Option<String>,
    /// "Set the plane down".
    pub set_down: String,
    /// The chisel's lines, each set-and-strike press's word (the marked one's lit in `bar`); none for the other acts.
    pub aims: Vec<String>,
}

/// The picked recipe's box.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecipeDetail {
    pub name: String,
    pub rank: i64,
    /// Its goods (`inputLine`) and whether each is short.
    pub inputs: Vec<(String, bool)>,
    pub notes: Vec<String>,
    /// The station's toggles (Heartwood): id, words, on.
    pub toggles: Vec<(String, String, bool)>,
    pub ready: bool,
    /// The station's word while a craft is in flight ("At the workbench...").
    pub busy: Option<String>,
    pub act: Option<ActPanel>,
    /// `craftsHeld` for Craft x N, and the run under way (`done`, `of`).
    pub most: i64,
    pub repeat: Option<(i64, i64)>,
    pub master: Option<MasterView>,
}

/// One station.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StationView {
    pub id: String,
    /// The character works here now.
    pub here: bool,
    /// Its heading ("The Workbench").
    pub head: String,
    /// Its notes: where it is, the fee, the cold line when away.
    pub notes: Vec<String>,
    pub works: Vec<WorkRow>,
    /// Its families (id, word), and its recipes.
    pub families: Vec<(String, String)>,
    pub recipes: Vec<RecipeRow>,
    pub word: Option<String>,
    /// A work's act while it runs (the mason's chisel on a cut or a mix).
    pub act: Option<ActPanel>,
}

/// The professions' state, from the profession book and its rules.
pub trait ProfState {
    fn professions(&self) -> Vec<ProfRow>;
    fn pane(&self, id: &str) -> ProfPane;
    /// The five crafts' headers.
    fn crafts(&self) -> Vec<ProfRow>;
    fn limit_rule(&self) -> String;
    /// `stationHere()`.
    fn station_here(&self) -> bool;
    /// The Professions key's name.
    fn key_name(&self) -> Option<String> {
        None
    }
    fn stations(&self) -> Vec<StationView>;
    fn recipe(&self, station: &str, recipe: &str) -> Option<RecipeDetail>;
    fn stores(&self) -> Vec<StoreEntry>;
    /// `MATERIAL_FAMILIES`: id and word.
    fn families(&self) -> Vec<(String, String)>;
    fn withdrawable(&self, material: &str) -> bool;
    /// `staysLine` for a material with no pack form.
    fn stays_line(&self, _material: &str) -> String {
        String::new()
    }
    /// `goldGoodsLine`, `looseGoodsLine`.
    fn gold_line(&self, _material: &str) -> String {
        String::new()
    }
    fn loose_line(&self, _material: &str) -> String {
        String::new()
    }
    /// `storesEmptyLine`.
    fn stores_empty(&self) -> String;
    fn withdrawing(&self) -> bool {
        false
    }
    /// The last withdrawal's answer.
    fn stores_word(&self) -> Option<String> {
        None
    }
    /// The last choice's refusal (`_profWord`).
    fn word(&self) -> Option<String> {
        None
    }
    /// `getPref('gentleActs')`.
    fn gentle(&self) -> bool;
    /// `masterChoiceRefusal(r, lines)`.
    fn master_refusal(&self, _recipe: &str, _lines: &[String]) -> Option<String> {
        None
    }
}

/// What a press asks of the app.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProfRequest {
    #[default]
    None,
    Close,
    /// `book.choose(profession, rank, spec, { trial })`.
    Choose {
        profession: String,
        rank: i64,
        spec: String,
        trial: bool,
    },
    SetGentle(bool),
    /// Open a text field for the Stores' search; the answer goes to [`ProfessionsWindow::set_query`].
    EditSearch,
    Withdraw {
        material: String,
        qty: i64,
    },
    /// A no-act work `n` times.
    Work {
        station: String,
        work: String,
        n: i64,
    },
    /// Craft: the station's act starts (a plain craft under Gentle work).
    Craft {
        station: String,
        recipe: String,
    },
    Quick {
        station: String,
        recipe: String,
    },
    CraftTimes {
        station: String,
        recipe: String,
        n: i64,
    },
    Toggle {
        station: String,
        recipe: String,
        toggle: String,
    },
    /// A press on the running act ("Strike").
    ActPress {
        station: String,
    },
    /// The chisel set on a line and struck (chiselKey's digit).
    ActAim {
        station: String,
        line: i64,
    },
    SetDown {
        station: String,
    },
    MasterGo {
        station: String,
        recipe: String,
        lines: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum Hot {
    Select(String),
    Spec { profession: String, rank: i64, spec: String, chosen: bool, trial: bool },
    OwedAll,
    Go(ProfTab),
    Gentle(bool),
    Tile(String),
    Family(String, String),
    Recipe(String, String),
    WorkN(String, String, i64),
    Work(String, String),
    Craft(String, String),
    Quick(String, String),
    TimesN(String, i64),
    Times(String, String),
    Toggle(String, String, String),
    ActPress(String),
    ActAim(String, i64),
    SetDown(String),
    MasterLine(String, usize),
    MasterGo(String, String),
    Search,
    Sort,
    StoresFamily(Option<String>),
    Pick(String),
    Qty(i64),
    Withdraw(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
struct StationPick {
    family: Option<String>,
    recipe: Option<String>,
    times: i64,
    work_n: HashMap<String, i64>,
}

#[derive(Default)]
struct Built {
    view: PageView,
    hot: Vec<(Option<Hot>, Vec<Option<Hot>>)>,
    bars: Vec<(usize, f64)>,
    acts: Vec<(usize, ActBar)>,
}

/// A rank's words over two cells ("Journeyman", "34"), so neither is cut.
fn rank_cells(p: &ProfRow) -> Vec<Cell> {
    let t = p.rank_text();
    let (a, b) = t.rsplit_once(' ').unwrap_or((t.as_str(), ""));
    vec![Cell::Text(a.into()), Cell::Text(b.into())]
}

/// The label width the page leaves a row with `cells` cells.
fn label_w(cells: usize) -> f64 {
    CONTENT[2] - 8.0 - cells as f64 * 58.0
}

impl Built {
    fn row(&mut self, mut row: Row, on: Option<Hot>, cells: Vec<Option<Hot>>) {
        // shortcut: the classic FNT has no middle dot; the JS's " · " separator draws as " - " until dfo-ui folds it
        row.label = row.label.replace('·', "-");
        for c in &mut row.cells {
            if let Cell::Text(t) = c {
                *t = t.replace('·', "-");
            }
        }
        self.view.rows.push(row);
        self.hot.push((on, cells));
    }
    fn title(&mut self, t: &str) {
        self.row(Row::title(t), None, vec![]);
    }
    /// A long line over as many rows as it takes; the cells (and the press) ride its first row.
    fn wrapped(&mut self, font: &Font, text: &str, tone: Tone, on: Option<Hot>, cells: Vec<(Cell, Option<Hot>)>) {
        let first_w = label_w(cells.len());
        let mut lines = wrap_text(&font.fnt, text, first_w);
        if lines.len() > 1 {
            let rest = lines[1..].join(" ");
            lines.truncate(1);
            lines.extend(wrap_text(&font.fnt, &rest, label_w(0)));
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        let (cells, hots): (Vec<_>, Vec<_>) = cells.into_iter().unzip();
        for (i, l) in lines.into_iter().enumerate() {
            let row = Row { label: l, tone, cells: if i == 0 { cells.clone() } else { vec![] }, selected: false };
            self.row(row, on.clone(), if i == 0 { hots.clone() } else { vec![] });
        }
    }
    fn note(&mut self, font: &Font, text: &str) {
        if !text.is_empty() {
            self.wrapped(font, text, Tone::Note, None, vec![]);
        }
    }
    fn bar(&mut self, share: f64) {
        self.bars.push((self.view.rows.len().saturating_sub(1), share));
    }
}

/// The professions window.
#[derive(Debug, Default)]
pub struct ProfessionsWindow {
    pub tab: ProfTab,
    /// The picked profession (`_sel`); the first one when unset.
    pub sel: Option<String>,
    /// The card pressed once (`_armed`) and whether it was armed free (`_armedFree`).
    armed: Option<(i64, String, bool)>,
    owed_all: bool,
    query: String,
    sort: StoresSort,
    family: Option<String>,
    picked: Option<String>,
    qty: i64,
    away_pick: Option<String>,
    stations: HashMap<String, StationPick>,
    master: HashMap<String, MasterPicks>,
    page: Page,
}

impl ProfessionsWindow {
    /// `selectProfession` and the page it opens on.
    pub fn open(tab: ProfTab, profession: Option<&str>) -> ProfessionsWindow {
        ProfessionsWindow { tab, sel: profession.map(Into::into), qty: 1, ..ProfessionsWindow::default() }
    }

    /// The Stores' search, typed in the field [`ProfRequest::EditSearch`] opened.
    pub fn set_query(&mut self, q: &str) {
        self.query = q.into();
    }

    fn sel(&self, s: &dyn ProfState) -> String {
        self.sel.clone().or_else(|| s.professions().first().map(|p| p.id.clone())).unwrap_or_default()
    }

    fn build(&mut self, s: &dyn ProfState, font: &Font) -> Built {
        let mut b = Built::default();
        b.view.title = "Professions".into();
        b.view.tabs = ProfTab::ALL.iter().map(|t| t.word().to_string()).collect();
        b.view.tab = ProfTab::ALL.iter().position(|t| *t == self.tab).unwrap_or(0);
        match self.tab {
            ProfTab::Professions => self.build_professions(&mut b, s, font),
            ProfTab::Crafting => self.build_crafting(&mut b, s, font),
            ProfTab::Stores => self.build_stores(&mut b, s, font),
        }
        b
    }

    fn build_professions(&mut self, b: &mut Built, s: &dyn ProfState, font: &Font) {
        let sel = self.sel(s);
        let all = s.professions();
        for (gathering, word) in [(true, "Gathering"), (false, "Crafting")] {
            b.title(word);
            for p in all.iter().filter(|p| p.gathering == gathering) {
                let row = Row { label: p.name.clone(), tone: Tone::Plain, cells: rank_cells(p), selected: p.id == sel };
                b.row(row, Some(Hot::Select(p.id.clone())), vec![None, None]);
                b.bar(p.bar);
            }
        }
        let pane = s.pane(&sel);
        let tr = &pane.row;
        b.title(&tr.name);
        let rank_line = if tr.rank >= PROF_RANK_MAX {
            "Master 100".to_string()
        } else {
            format!("{}  {} -> {}", tr.rank_name, tr.rank, tr.rank + 1)
        };
        b.row(Row::plain(rank_line, vec![]), None, vec![]);
        b.bar(tr.bar);
        b.note(font, &tr.xp_line);
        for n in &pane.notes {
            b.note(font, n);
        }
        if !pane.raises.is_empty() {
            b.title(&format!("What raises {}", tr.name));
            for (act, xp) in &pane.raises {
                b.row(Row::plain(act.clone(), vec![Cell::Text(xp.clone())]), None, vec![None]);
            }
            b.note(font, &pane.grade_note);
            if pane.crafting {
                if let Some(st) = pane.firsts.filter(|f| f.all > 0) {
                    b.title("First-time bonuses");
                    b.note(font, &firsts_line(Some(st)));
                    b.bar(st.spent as f64 / st.all as f64);
                    let left = st.all - st.spent;
                    if !st.closed {
                        let line = if !pane.owed.is_empty() {
                            format!("Still to earn at your rank: {}.", number(pane.owed.len() as i64))
                        } else if left > 0 {
                            format!("All made at your rank. {} more at higher ranks.", number(left))
                        } else {
                            "All made.".into()
                        };
                        b.note(font, &line);
                    }
                    let shown = if self.owed_all { pane.owed.len() } else { pane.owed.len().min(OWED_SHOWN) };
                    for f in &pane.owed[..shown] {
                        b.row(Row::plain(owed_name(f), vec![]), None, vec![]);
                    }
                    if pane.owed.len() > OWED_SHOWN {
                        let w = if self.owed_all {
                            "Show fewer".to_string()
                        } else {
                            format!("Show all {}", number(pane.owed.len() as i64))
                        };
                        b.row(Row::plain(w, vec![]), Some(Hot::OwedAll), vec![]);
                    }
                }
                b.wrapped(font, "Open the Crafting page", Tone::Good, Some(Hot::Go(ProfTab::Crafting)), vec![]);
            }
        }
        for r in &pane.specs {
            b.title(&format!("At {}", r.rank));
            let trial = r.chosen.is_some() && r.trial_until.is_some();
            for c in &r.cards {
                let chosen_here = r.chosen.as_deref() == Some(c.id.as_str());
                let locked = r.locked || c.later.is_some();
                let waits = r.chosen.is_some() && r.waits && !r.free && !trial;
                let disabled = locked || chosen_here || waits;
                let armed_here =
                    self.armed.as_ref().is_some_and(|(ar, id, free)| *ar == r.rank && *id == c.id && *free == trial);
                let press = (!disabled).then(|| Hot::Spec {
                    profession: sel.clone(),
                    rank: r.rank,
                    spec: c.id.clone(),
                    chosen: r.chosen.is_some(),
                    trial,
                });
                let tone = if disabled && !chosen_here {
                    Tone::Dim
                } else if c.coming.is_some() {
                    Tone::Good
                } else {
                    Tone::Plain
                };
                b.row(Row { label: c.name.clone(), tone, cells: vec![], selected: chosen_here }, press.clone(), vec![]);
                b.wrapped(font, &c.text, Tone::Note, press.clone(), vec![]);
                if let Some(of) = &c.of {
                    b.wrapped(font, of, Tone::Note, press.clone(), vec![]);
                }
                if let Some(l) = &c.later {
                    b.wrapped(font, l, Tone::Note, press.clone(), vec![]);
                }
                if !locked && r.chosen.is_some() && !chosen_here && !waits {
                    let w = if armed_here && (r.free || trial) {
                        "Press again: free, in effect at once".to_string()
                    } else if r.free {
                        "Change: free, once".into()
                    } else if let Some(d) = &r.trial_until {
                        format!("Change: free until {d}")
                    } else if armed_here {
                        let days = if r.days == 1 { "1 day".to_string() } else { format!("{} days", r.days) };
                        format!(
                            "Press again: {} silver, in effect at once. The next change waits {days}",
                            number(r.cost)
                        )
                    } else {
                        format!("Change: {} silver", number(r.cost))
                    };
                    b.wrapped(font, &w, Tone::Title, press.clone(), vec![]);
                }
                if chosen_here && waits {
                    if let Some(d) = &r.lock_until {
                        b.wrapped(font, &format!("Next change from {d}"), Tone::Note, None, vec![]);
                    }
                }
                if let Some(d) = &c.coming {
                    b.wrapped(font, &format!("In effect from {d}"), Tone::Good, None, vec![]);
                }
            }
            if tr.rank < r.rank {
                b.note(font, &format!("Chosen at {}.", r.rank));
            }
        }
        if let Some(w) = s.word() {
            b.wrapped(font, &w, Tone::Bad, None, vec![]);
        }
        if !pane.unlocks.is_empty() {
            b.title("Unlocks");
            for (what, at, open) in &pane.unlocks {
                let row = Row {
                    label: what.clone(),
                    tone: if *open { Tone::Plain } else { Tone::Dim },
                    cells: vec![Cell::Text(rank_word(*at))],
                    selected: false,
                };
                b.row(row, None, vec![None]);
            }
        }
        let (n, max) = pane.above_journeyman;
        b.note(font, &format!("Crafts above Journeyman: {n} of {max}"));
        b.note(font, &pane.limit_rule);
        let on = s.gentle();
        b.wrapped(
            font,
            "Gentle work: crafting and gathering need no timing, with no bruises, no glints to find and no bonus for clean work",
            Tone::Plain,
            Some(Hot::Gentle(!on)),
            vec![(Cell::Toggle(on), Some(Hot::Gentle(!on)))],
        );
    }

    fn build_crafting(&mut self, b: &mut Built, s: &dyn ProfState, font: &Font) {
        b.title("Your crafts");
        for c in s.crafts() {
            b.row(Row::plain(c.name.clone(), rank_cells(&c)), Some(Hot::Select(c.id.clone())), vec![None, None]);
            b.bar(c.bar);
            b.note(font, &c.xp_line);
            b.note(font, &c.firsts);
        }
        b.note(font, &s.limit_rule());
        if !s.station_here() {
            let line = match s.key_name() {
                Some(key) => format!("Stand at a station to craft. Press {key} there to open this page on it."),
                None => "Stand at a station to craft. Your Professions key opens this page on it.".into(),
            };
            b.note(font, &line);
        }
        self.build_stations(b, s, font);
        b.wrapped(font, "Your professions", Tone::Good, Some(Hot::Go(ProfTab::Professions)), vec![]);
        b.wrapped(font, "Your Stores", Tone::Good, Some(Hot::Go(ProfTab::Stores)), vec![]);
    }

    fn build_stores(&mut self, b: &mut Built, s: &dyn ProfState, font: &Font) {
        b.title("The Stores");
        let q = if self.query.is_empty() { "Search".to_string() } else { self.query.clone() };
        b.row(Row::plain(q, vec![]), Some(Hot::Search), vec![]);
        b.row(Row::plain(self.sort.word(), vec![]), Some(Hot::Sort), vec![]);
        let fams = s.families();
        let mut all = vec![(None, "All".to_string())];
        all.extend(fams.iter().map(|(id, w)| (Some(id.clone()), w.clone())));
        for (id, w) in all {
            b.row(Row { label: w, selected: self.family == id, ..Row::default() }, Some(Hot::StoresFamily(id)), vec![]);
        }
        let stores = s.stores();
        let rows = stores_rows(&stores, self.family.as_deref(), &self.query, self.sort);
        if rows.is_empty() {
            let line = if stores.is_empty() { s.stores_empty() } else { "Nothing in the Stores matches.".into() };
            b.note(font, &line);
        }
        for r in &rows {
            let row = Row {
                label: r.name.clone(),
                tone: Tone::Plain,
                cells: vec![Cell::Text(number(r.total()))],
                selected: self.picked.as_deref() == Some(r.material.as_str()),
            };
            b.row(row, Some(Hot::Pick(r.material.clone())), vec![None]);
            let split = stores_split(r, s.withdrawable(&r.material));
            b.wrapped(font, &split, Tone::Note, Some(Hot::Pick(r.material.clone())), vec![]);
        }
        if let Some(p) = rows.iter().find(|r| Some(r.material.as_str()) == self.picked.as_deref()) {
            let line = format!("{} x{}, grade {}, {} silver each", p.name, p.total(), p.tier, p.value);
            let top = WITHDRAW_MAX.min(p.total()).max(1);
            let qty = self.qty.clamp(1, top);
            if s.withdrawable(&p.material) {
                let busy = s.withdrawing();
                let label = if busy { "Sending..." } else { "Withdraw to pack" };
                b.wrapped(font, &line, Tone::Plain, None, vec![]);
                let row = Row {
                    label: label.into(),
                    tone: if busy { Tone::Dim } else { Tone::Good },
                    cells: vec![Cell::Step(qty.to_string())],
                    selected: false,
                };
                b.row(row, (!busy).then(|| Hot::Withdraw(p.material.clone())), vec![Some(Hot::Qty(top))]);
                b.note(font, "A withdrawn material becomes an item in your pack and can't go back into the Stores. Writs are delivered on a Notice Board's Work tab.");
            } else {
                b.wrapped(font, &line, Tone::Plain, None, vec![]);
                b.note(font, &s.stays_line(&p.material));
            }
            if p.gold > 0 {
                b.note(font, &s.gold_line(&p.material));
            }
            if p.loose > 0 {
                b.note(font, &s.loose_line(&p.material));
            }
        }
        if let Some(w) = s.stores_word() {
            b.wrapped(font, &w, Tone::Good, None, vec![]);
        }
        self.build_stations(b, s, font);
    }

    /// `drawStationTiles`: the tiles, an away station's words when its tile is picked, and each worked station's box.
    fn build_stations(&mut self, b: &mut Built, s: &dyn ProfState, font: &Font) {
        let stations = s.stations();
        if stations.is_empty() {
            return;
        }
        for st in &stations {
            let name = STATION_TILES.iter().find(|(id, _)| *id == st.id).map_or(st.id.as_str(), |(_, n)| *n);
            let row = Row {
                label: name.into(),
                tone: if st.here { Tone::Good } else { Tone::Plain },
                cells: vec![Cell::Text(if st.here { "Here" } else { "Away" }.into())],
                selected: !st.here && self.away_pick.as_deref() == Some(st.id.as_str()),
            };
            b.row(row, Some(Hot::Tile(st.id.clone())), vec![None]);
        }
        let away_open = stations.iter().find(|st| !st.here && self.away_pick.as_deref() == Some(st.id.as_str()));
        if let Some(st) = away_open {
            b.title(&st.head);
            for n in &st.notes {
                b.note(font, n);
            }
        } else if !stations.iter().any(|st| st.here) {
            b.note(font, "Click a station to see where to use it.");
        }
        for st in stations.iter().filter(|st| st.here) {
            self.build_station(b, s, font, st);
        }
    }

    fn build_station(&mut self, b: &mut Built, s: &dyn ProfState, font: &Font, st: &StationView) {
        let pick = self.stations.entry(st.id.clone()).or_default().clone();
        let id = st.id.clone();
        b.title(&st.head);
        for n in &st.notes {
            b.note(font, n);
        }
        for w in &st.works {
            let n = pick.work_n.get(&w.id).copied().unwrap_or(1).clamp(1, w.most.max(1));
            let cells = vec![
                (Cell::Step(n.to_string()), Some(Hot::WorkN(id.clone(), w.id.clone(), w.most.max(1)))),
                (
                    Cell::Button { label: w.verb.clone(), enabled: w.enabled && w.most > 0 },
                    Some(Hot::Work(id.clone(), w.id.clone())),
                ),
            ];
            b.wrapped(font, &w.line, Tone::Plain, None, cells);
        }
        if let Some(act) = &st.act {
            b.wrapped(font, &act.how, Tone::Title, None, vec![]);
            let cells = act
                .aims
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    (Cell::Button { label: w.clone(), enabled: true }, Some(Hot::ActAim(id.clone(), i as i64)))
                })
                .collect();
            b.wrapped(font, "", Tone::Plain, None, cells);
            if let Some(bar) = &act.bar {
                b.acts.push((b.view.rows.len() - 1, bar.clone()));
            }
            b.wrapped(font, &act.set_down, Tone::Plain, Some(Hot::SetDown(id.clone())), vec![]);
        }
        let family = pick.family.clone().or_else(|| st.families.first().map(|f| f.0.clone()));
        if st.families.len() > 1 {
            let word =
                st.families.iter().find(|f| Some(&f.0) == family.as_ref()).map_or(String::new(), |f| f.1.clone());
            b.row(Row::plain("", vec![Cell::Step(word)]), None, vec![Some(Hot::Family(id.clone(), String::new()))]);
        }
        let list: Vec<&RecipeRow> =
            st.recipes.iter().filter(|r| family.is_none() || Some(&r.family) == family.as_ref()).collect();
        for r in &list {
            let row = Row {
                label: r.name.clone(),
                tone: if r.open { Tone::Plain } else { Tone::Dim },
                cells: vec![],
                selected: pick.recipe.as_deref() == Some(r.id.as_str()),
            };
            b.row(row, Some(Hot::Recipe(id.clone(), r.id.clone())), vec![]);
            b.wrapped(font, &r.word(), Tone::Note, Some(Hot::Recipe(id.clone(), r.id.clone())), vec![]);
            let badge = hall::first_badge(r.first);
            if !badge.is_empty() && pick.recipe.as_deref() == Some(r.id.as_str()) {
                b.note(font, badge);
            }
        }
        let picked = pick.recipe.as_ref().filter(|p| list.iter().any(|r| &r.id == *p));
        if let Some(d) = picked.and_then(|p| s.recipe(&id, p)) {
            let rid = picked.cloned().unwrap_or_default();
            b.title(&craft_head(&d.name, d.rank));
            for (line, short) in &d.inputs {
                b.wrapped(font, line, if *short { Tone::Bad } else { Tone::Plain }, None, vec![]);
            }
            for n in &d.notes {
                b.note(font, n);
            }
            for (tid, words, on) in &d.toggles {
                let hot = Hot::Toggle(id.clone(), rid.clone(), tid.clone());
                b.wrapped(font, words, Tone::Plain, Some(hot.clone()), vec![(Cell::Toggle(*on), Some(hot))]);
            }
            if let Some(act) = &d.act {
                b.wrapped(font, &act.how, Tone::Title, None, vec![]);
                if let Some(bar) = &act.bar {
                    let cells = act
                        .press
                        .iter()
                        .map(|w| (Cell::Button { label: w.clone(), enabled: true }, Some(Hot::ActPress(id.clone()))))
                        .collect();
                    b.wrapped(font, "", Tone::Plain, None, cells);
                    b.acts.push((b.view.rows.len() - 1, bar.clone()));
                } else if let Some(w) = &act.press {
                    b.wrapped(
                        font,
                        "",
                        Tone::Plain,
                        None,
                        vec![(Cell::Button { label: w.clone(), enabled: true }, Some(Hot::ActPress(id.clone())))],
                    );
                }
                if let Some(sl) = &act.slips {
                    b.wrapped(font, sl, Tone::Bad, None, vec![]);
                }
                b.wrapped(font, &act.set_down, Tone::Plain, Some(Hot::SetDown(id.clone())), vec![]);
            } else {
                let go = d.busy.clone().unwrap_or_else(|| "Craft".into());
                let cells = vec![
                    (Cell::Button { label: go, enabled: d.ready }, Some(Hot::Craft(id.clone(), rid.clone()))),
                    (
                        Cell::Button { label: "Quick craft".into(), enabled: d.ready },
                        Some(Hot::Quick(id.clone(), rid.clone())),
                    ),
                ];
                b.wrapped(font, "", Tone::Plain, None, cells);
                if d.most >= 2 || d.repeat.is_some() {
                    let top = d.most.clamp(2, CRAFT_TIMES_MAX.max(2));
                    let n = pick.times.clamp(2, top);
                    let word = match d.repeat {
                        Some((done, of)) => format!("Crafting {done} of {of}..."),
                        None => format!("Craft x{n}"),
                    };
                    let ok = d.ready && d.most >= 2 && d.repeat.is_none();
                    let cells = vec![
                        (Cell::Step(n.to_string()), Some(Hot::TimesN(id.clone(), top))),
                        (Cell::Button { label: word, enabled: ok }, Some(Hot::Times(id.clone(), rid.clone()))),
                    ];
                    b.wrapped(font, "", Tone::Plain, None, cells);
                }
                if let Some(m) = &d.master {
                    self.build_master(b, s, font, &id, &rid, m, d.busy.is_some());
                }
            }
        }
        if let Some(w) = &st.word {
            b.wrapped(font, w, Tone::Good, None, vec![]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_master(
        &mut self,
        b: &mut Built,
        s: &dyn ProfState,
        font: &Font,
        station: &str,
        recipe: &str,
        m: &MasterView,
        busy: bool,
    ) {
        let lines = self.master.entry(station.into()).or_default().for_recipe(recipe).clone();
        b.title(master::HEAD);
        b.note(font, master::ABOUT);
        for (i, key) in lines.iter().enumerate() {
            let words =
                m.options.iter().find(|o| &o.key == key).map_or(master::CHOOSE.to_string(), |o| o.words.clone());
            let hot = (!busy).then(|| Hot::MasterLine(station.into(), i));
            b.row(Row::plain(master::line_word(i), vec![Cell::Step(words)]), None, vec![hot]);
        }
        b.note(font, master::TAKES);
        for n in m.goods.iter().chain(&m.catalysts) {
            b.wrapped(font, &n.words, if n.short { Tone::Bad } else { Tone::Plain }, None, vec![]);
        }
        let (said, tone) = if m.made_today { (master::MADE_TODAY, Tone::Bad) } else { (master::ONE_A_DAY, Tone::Note) };
        b.wrapped(font, said, tone, None, vec![]);
        let can = m.ready && !m.made_today && !busy && s.master_refusal(recipe, &lines).is_none();
        let said = if busy { master::MAKING } else { master::GO };
        let hot = can.then(|| Hot::MasterGo(station.into(), recipe.into()));
        b.wrapped(font, said, if can { Tone::Good } else { Tone::Dim }, hot, vec![]);
        if let Some((name, got)) = &m.last {
            b.row(Row::plain(name.clone(), vec![Cell::Text(master::LEGENDARY.into())]), None, vec![None]);
            for g in got {
                b.note(font, g);
            }
        }
    }

    /// Picks `recipe` at `station` (a station's door opening the page on its work).
    pub fn focus_recipe(&mut self, station: &str, recipe: &str) {
        self.station(station).recipe = Some(recipe.into());
    }

    fn station(&mut self, id: &str) -> &mut StationPick {
        self.stations.entry(id.into()).or_default()
    }

    fn act(&mut self, hot: Hot, dir: i32, s: &dyn ProfState) -> ProfRequest {
        match hot {
            Hot::Select(id) => {
                self.sel = Some(id);
                self.armed = None;
                self.tab = ProfTab::Professions;
                self.page.scroll = 0;
            }
            Hot::Spec { profession, rank, spec, chosen, trial } => {
                let armed_here =
                    self.armed.as_ref().is_some_and(|(r, id, free)| *r == rank && *id == spec && *free == trial);
                if chosen && !armed_here {
                    self.armed = Some((rank, spec, trial));
                    return ProfRequest::None;
                }
                let free = self.armed.take().is_some_and(|a| a.2);
                return ProfRequest::Choose { profession, rank, spec, trial: chosen && free };
            }
            Hot::OwedAll => self.owed_all = !self.owed_all,
            Hot::Go(t) => {
                self.tab = t;
                self.page.scroll = 0;
            }
            Hot::Gentle(on) => return ProfRequest::SetGentle(on),
            Hot::Tile(id) => {
                let here = s.stations().iter().any(|st| st.id == id && st.here);
                if !here {
                    self.away_pick = if self.away_pick.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                }
            }
            Hot::Family(id, _) => {
                let fams = s.stations().into_iter().find(|st| st.id == id).map(|st| st.families).unwrap_or_default();
                if !fams.is_empty() {
                    let at = self
                        .station(&id)
                        .family
                        .as_ref()
                        .and_then(|f| fams.iter().position(|x| &x.0 == f))
                        .unwrap_or(0) as i32;
                    let n = fams.len() as i32;
                    let p = self.station(&id);
                    p.family = Some(fams[(at + dir).rem_euclid(n) as usize].0.clone());
                    p.recipe = None;
                }
            }
            Hot::Recipe(id, r) => self.station(&id).recipe = Some(r),
            Hot::WorkN(id, w, most) => {
                let e = self.station(&id).work_n.entry(w).or_insert(1);
                *e = (*e + dir as i64).clamp(1, most);
            }
            Hot::Work(id, w) => {
                let n = self.station(&id).work_n.get(&w).copied().unwrap_or(1);
                return ProfRequest::Work { station: id, work: w, n };
            }
            Hot::Craft(st, recipe) => return ProfRequest::Craft { station: st, recipe },
            Hot::Quick(st, recipe) => return ProfRequest::Quick { station: st, recipe },
            Hot::TimesN(id, top) => {
                let p = self.station(&id);
                p.times = (p.times.max(2) + dir as i64).clamp(2, top);
            }
            Hot::Times(st, recipe) => {
                let n = self.station(&st).times.max(2);
                return ProfRequest::CraftTimes { station: st, recipe, n };
            }
            Hot::Toggle(st, recipe, toggle) => return ProfRequest::Toggle { station: st, recipe, toggle },
            Hot::ActPress(st) => return ProfRequest::ActPress { station: st },
            Hot::ActAim(st, line) => return ProfRequest::ActAim { station: st, line },
            Hot::SetDown(st) => return ProfRequest::SetDown { station: st },
            Hot::MasterLine(st, i) => {
                let recipe = self.station(&st).recipe.clone().unwrap_or_default();
                let options = s.recipe(&st, &recipe).and_then(|d| d.master).map(|m| m.options).unwrap_or_default();
                let lines = self.master.entry(st).or_default().for_recipe(&recipe);
                lines[i] = master::step_pick(lines, i, &options, if dir < 0 { -1 } else { 1 });
            }
            Hot::MasterGo(st, recipe) => {
                let lines = self.master.entry(st.clone()).or_default().for_recipe(&recipe).to_vec();
                return ProfRequest::MasterGo { station: st, recipe, lines };
            }
            Hot::Search => return ProfRequest::EditSearch,
            Hot::Sort => {
                let i = StoresSort::ALL.iter().position(|x| *x == self.sort).unwrap_or(0) as i32;
                self.sort = StoresSort::ALL[(i + if dir < 0 { -1 } else { 1 }).rem_euclid(3) as usize];
            }
            Hot::StoresFamily(f) => self.family = f,
            Hot::Pick(m) => {
                let total = s.stores().iter().find(|r| r.material == m).map_or(1, |r| r.total());
                self.qty = self.qty.min(total).max(1);
                self.picked = Some(m);
            }
            Hot::Qty(top) => self.qty = (self.qty + dir as i64).clamp(1, top),
            Hot::Withdraw(m) => {
                let total = s.stores().iter().find(|r| r.material == m).map_or(1, |r| r.total());
                return ProfRequest::Withdraw { material: m, qty: self.qty.clamp(1, total.clamp(1, WITHDRAW_MAX)) };
            }
        }
        ProfRequest::None
    }

    /// A press at virtual `(vx, vy)`.
    pub fn click(&mut self, s: &dyn ProfState, font: &Font, vx: f64, vy: f64) -> ProfRequest {
        let b = self.build(s, font);
        match self.page.hit(&b.view, vx, vy) {
            Some(PageHit::Close) => ProfRequest::Close,
            Some(PageHit::Tab(i)) => {
                self.tab = ProfTab::ALL[i.min(2)];
                self.page.scroll = 0;
                ProfRequest::None
            }
            Some(PageHit::Row(r)) => match b.hot.get(r).and_then(|h| h.0.clone()) {
                Some(h) => self.act(h, 1, s),
                None => ProfRequest::None,
            },
            Some(PageHit::Cell { row, cell, dir }) => {
                match b.hot.get(row).and_then(|h| h.1.get(cell).cloned().flatten()) {
                    Some(h) => self.act(h, if dir == 0 { 1 } else { dir }, s),
                    None => ProfRequest::None,
                }
            }
            _ => ProfRequest::None,
        }
    }

    pub fn wheel(&mut self, s: &dyn ProfState, font: &Font, dir: i32) {
        let b = self.build(s, font);
        self.page.scroll_by(&b.view, dir);
    }

    /// Escape closes; Tab steps the page; the arrows scroll.
    pub fn key_down(&mut self, s: &dyn ProfState, font: &Font, code: &str) -> ProfRequest {
        match code {
            "Escape" => ProfRequest::Close,
            "Tab" => {
                let i = ProfTab::ALL.iter().position(|t| *t == self.tab).unwrap_or(0);
                self.tab = ProfTab::ALL[(i + 1) % 3];
                self.page.scroll = 0;
                ProfRequest::None
            }
            _ => {
                let b = self.build(s, font);
                self.page.key(&b.view, code);
                ProfRequest::None
            }
        }
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn ProfState, width: f64, height: f64, font: &Font) -> Metrics {
        let b = self.build(s, font);
        let m = self.page.draw(out, &b.view, width, height, font);
        let rows = (CONTENT[3] / ROW_H) as usize;
        let at = |i: usize| {
            (i >= self.page.scroll && i < self.page.scroll + rows)
                .then(|| CONTENT[1] + (i - self.page.scroll) as f64 * ROW_H)
        };
        for (i, share) in &b.bars {
            if let Some(y) = at(*i) {
                let (x, w) = (CONTENT[0] + 4.0, 120.0);
                draw_rect(out, m, x, y + ROW_H - 2.0, w, 1.0, INK);
                draw_rect(out, m, x, y + ROW_H - 2.0, w * share.clamp(0.0, 1.0), 1.0, BRASS);
            }
        }
        for (i, bar) in &b.acts {
            if let Some(y) = at(*i) {
                let (x, w, h) = (CONTENT[0] + 4.0, 100.0, 6.0);
                draw_rect(out, m, x - 1.0, y + 1.0, w + 2.0, h + 2.0, INK);
                draw_rect(out, m, x, y + 2.0, w, h, [0.35, 0.33, 0.27, 1.0]);
                let band_c = if bar.in_band { BRASS_HI } else { [0.76, 0.72, 0.60, 1.0] };
                draw_rect(out, m, x + w * bar.band[0], y + 1.0, (w * bar.band[1]).max(1.0), h + 2.0, band_c);
                draw_rect(out, m, x + w * bar.mark.clamp(0.0, 1.0) - 1.0, y, 2.0, h + 4.0, PARCH);
                for (k, st) in bar.strikes.iter().enumerate() {
                    let c = match st {
                        Some(true) => BRASS,
                        Some(false) => [0.35, 0.16, 0.13, 1.0],
                        None => [0.02, 0.02, 0.03, 0.55],
                    };
                    draw_rect(out, m, x + w + 6.0 + k as f64 * 7.0, y + 2.0, 5.0, 5.0, c);
                }
            }
        }
        m
    }
}

#[cfg(test)]
mod tests;
