//! The Growth tab of the pause window (`src/ui/growth`): one rail for how a character grows - Level, Specializations,
//! Firmament and Captain's Stars (`src/ui/growth/growthTab.js`, `src/ui/growth/growthPages.js`) - and the specialization guide (`src/ui/growth/specGuide.js`).
//!
//! The Level, Firmament and Captain's Stars pages embed other windows in the JS (the Ascension, the Firmament tree,
//! the captain's sky, `src/ui/growth/growthStage.js`); here each page says what it is and offers Open, answered as a
//! [`GrowthRequest`] the app turns into that window. The guide's model (`specGuideModel`: each family's paths, their
//! states, the skills' standing, the reset and swap rules) is the specialization rules': it comes in through
//! [`GrowthState::spec_model`]. The guide's words (`stateTag`, `stateLine`, `skillStandText`, `familyLine`,
//! `pathSteps`, `useLine`) are ported here. Choose, Reset and Swap are asked Yes/No by the caller first.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::questlines::{act_row, fold_view, para, TEXT_W_FULL};

/// The rail's pages, in order (`GROWTH_PAGE_SECTIONS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Level,
    Specs,
    Firmament,
    Captain,
}

pub const SECTIONS: [Section; 4] = [Section::Level, Section::Specs, Section::Firmament, Section::Captain];

impl Section {
    pub fn id(self) -> &'static str {
        match self {
            Section::Level => "level",
            Section::Specs => "specs",
            Section::Firmament => "firmament",
            Section::Captain => "captain",
        }
    }
    /// `LABEL`.
    pub fn label(self) -> &'static str {
        match self {
            Section::Level => "Level",
            Section::Specs => "Specializations",
            Section::Firmament => "Firmament",
            Section::Captain => "Captain's Stars",
        }
    }
    /// `SUB`: the line under the page's name.
    pub fn sub(self) -> &'static str {
        match self {
            Section::Level => "Attributes and skills",
            Section::Specs => "Mastery paths",
            Section::Firmament => "Online star tree",
            Section::Captain => "Ship and crew",
        }
    }
}

/// `growthPageAt`: whether a door's landing is the tab or one of its pages ('specs:arcane' and 'specs:martial' land
/// on a family's guide).
pub fn growth_page_at(at: &str) -> bool {
    at == "growth" || SECTIONS.iter().any(|s| s.id() == at) || at == "specs:arcane" || at == "specs:martial"
}

/// A landing's page and family (`resetGrowthTab`).
pub fn landing(at: &str) -> (Section, Option<Family>) {
    match at {
        "specs:arcane" => (Section::Specs, Some(Family::Arcane)),
        "specs:martial" => (Section::Specs, Some(Family::Martial)),
        _ => (SECTIONS.into_iter().find(|s| s.id() == at).unwrap_or(Section::Level), None),
    }
}

/// `{gold, number}`: digits grouped by commas.
pub fn number(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// ---- the guide's words (src/ui/growth/specGuide.js) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Family {
    #[default]
    Arcane,
    Martial,
}

impl Family {
    fn word(self) -> &'static str {
        match self {
            Family::Arcane => "arcane",
            Family::Martial => "martial",
        }
    }
}

/// A skill's standing: mastered, at 100 with a slot left, climbing, its group full, or not a class skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillState {
    Mastered,
    Ready,
    #[default]
    Climb,
    Full,
    Misc,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkillStand {
    pub name: String,
    pub value: i32,
    /// "primary", "major" or "minor".
    pub group: Option<String>,
    pub mastered: bool,
    pub state: SkillState,
}

fn group_word(g: Option<&str>) -> &'static str {
    match g {
        Some("primary") => "primary",
        Some("major") => "major",
        _ => "minor",
    }
}

/// `skillStandText`.
pub fn skill_stand_text(s: &SkillStand) -> String {
    let (n, v) = (&s.name, s.value);
    match s.state {
        SkillState::Mastered => format!("{n}: mastered ({v})"),
        SkillState::Ready => format!("{n}: {v} - ready to master in Master Skills"),
        SkillState::Climb => format!("{n}: {v} of 100, then master it"),
        SkillState::Full => format!("{n}: no {} mastery slots left", group_word(s.group.as_deref())),
        SkillState::Misc => format!("{n}: not one of your class skills, so it can't be mastered"),
    }
}

/// `skillWord`: the short state under the skill's value.
pub fn skill_word(s: &SkillStand) -> String {
    match s.state {
        SkillState::Mastered => "Mastered".into(),
        SkillState::Ready => "Ready to master".into(),
        SkillState::Climb => format!("{} to 100", 100 - s.value),
        SkillState::Full => format!("No {} slots left", group_word(s.group.as_deref())),
        SkillState::Misc => "Cannot be mastered".into(),
    }
}

/// A path's state (`SPEC_STATES`, in the list's order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum PathState {
    Chosen,
    Open,
    Ready,
    #[default]
    Reach,
    Closed,
    Slots,
    Never,
}

/// `stateTag`.
pub fn state_tag(s: PathState) -> &'static str {
    match s {
        PathState::Chosen => "Chosen",
        PathState::Open => "Available",
        PathState::Ready => "Needs mastering",
        PathState::Reach => "Not yet",
        PathState::Closed => "Closed",
        PathState::Slots => "No slots left",
        PathState::Never => "Not for your class",
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Signature {
    pub spell: bool,
    pub name: String,
    pub text: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpecPath {
    pub id: String,
    pub name: String,
    pub pair_text: String,
    pub pair: Vec<SkillStand>,
    pub state: PathState,
    pub passive: (String, String),
    pub signature: Signature,
}

/// Why a held path does nothing now (`pathAsleep`).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Asleep {
    #[default]
    Awake,
    Off,
    /// Mentoring: the line `pathMentoringText(share)` says.
    Mentor(String),
    Duel,
    Beast,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FamilyModel {
    pub id: Family,
    pub held: Option<(String, String)>,
    pub asleep: Asleep,
    pub possible: bool,
    pub class_possible: bool,
    pub skills: Vec<SkillStand>,
    pub open: u32,
    pub swap_opens: bool,
    pub paths: Vec<SpecPath>,
    /// The held path's Reset: its refusal (the button stands disabled and says why), if any.
    pub reset_refusal: Option<String>,
}

/// One swap's pick: why it is refused, the warnings, and the Yes/No rows the caller asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SwapPick {
    pub refusal: Option<String>,
    pub warns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpecModel {
    pub master_on: bool,
    pub switchable: bool,
    pub families: Vec<FamilyModel>,
    /// The skill swap's class skills to give up and to take, `(id, name)`; empty with no swap.
    pub swap_out: Vec<(u32, String)>,
    pub swap_in: Vec<(u32, String)>,
}

fn chosen_line(a: &Asleep) -> String {
    match a {
        Asleep::Off => "Your specialization. Its powers are off while Master Skills is off.".into(),
        Asleep::Mentor(s) => s.clone(),
        Asleep::Duel => "Your specialization. Its powers are off during a duel.".into(),
        Asleep::Beast => "Your specialization. Its powers are off in beast form.".into(),
        Asleep::Awake => "Your specialization.".into(),
    }
}

/// `stateLine`.
pub fn state_line(fam: &FamilyModel, p: &SpecPath, on: bool) -> String {
    let need: Vec<&SkillStand> = p.pair.iter().filter(|s| !s.mastered).collect();
    let climb: Vec<&&SkillStand> = need.iter().filter(|s| s.state == SkillState::Climb).collect();
    match p.state {
        PathState::Chosen => chosen_line(&fam.asleep),
        PathState::Open => "Both skills are mastered. You can choose it now.".into(),
        PathState::Ready if need.len() == 1 => {
            format!("Master {} on the Master Skills page to unlock this path.", need[0].name)
        }
        PathState::Ready => "Both skills are at 100. Master them on the Master Skills page to unlock this path.".into(),
        PathState::Reach if !on && climb.is_empty() => "Turn Master Skills on to unlock this path.".into(),
        PathState::Reach if climb.len() < need.len() => {
            format!("Raise {} to 100, then master both skills to unlock this path.", climb[0].name)
        }
        PathState::Reach if need.len() == 1 => {
            format!("Raise {} to 100 and master it to unlock this path.", need[0].name)
        }
        PathState::Reach => "Raise both skills to 100 and master them to unlock this path.".into(),
        PathState::Closed => {
            let n = fam.held.as_ref().map_or("", |h| h.1.as_str());
            format!("You already chose {n}. You can have only one path of each kind; reset {n} to choose another.")
        }
        PathState::Slots => "You don't have enough mastery slots left to master both of these skills.".into(),
        PathState::Never => "Your class can't master both of these skills.".into(),
    }
}

/// `firstFamily`: one with a choice waiting, then the one held, then one this class can reach.
pub fn first_family(m: &SpecModel) -> Family {
    let f = |p: &dyn Fn(&FamilyModel) -> bool| m.families.iter().find(|f| p(f)).map(|f| f.id);
    f(&|f| f.open > 0).or_else(|| f(&|f| f.held.is_some())).or_else(|| f(&|f| f.possible)).unwrap_or(Family::Arcane)
}

/// `familyLine`.
pub fn family_line(fam: &FamilyModel) -> String {
    let arc = fam.id == Family::Arcane;
    if let Some((_, name)) = &fam.held {
        return format!("Your {} specialization: {name}.", fam.id.word());
    }
    if fam.open == 1 {
        return "1 path is available. Choose it below.".into();
    }
    if fam.open > 1 {
        return format!("{} paths are available. Choose one below.", fam.open);
    }
    match (fam.possible, fam.class_possible, arc) {
        (false, false, true) => "Your class can't master two schools of magic, so no arcane path is available.",
        (false, false, false) => "Your class can't master two weapon skills, so no martial path is available.",
        (false, true, true) => {
            "Your mastery slots left can't hold two schools of magic, so no arcane path is available."
        }
        (false, true, false) => {
            "Your mastery slots left can't hold two weapon skills, so no martial path is available."
        }
        (true, _, true) => "Master any two schools of magic to unlock the path for that pair.",
        (true, _, false) => "Master any two weapon skills to unlock the path for that pair.",
    }
    .into()
}

/// `pathSteps`: each skill of the pair in its words, and the shared-slot line when two of one group need the one slot.
pub fn path_steps(p: &SpecPath) -> Vec<(SkillState, String)> {
    let mut out: Vec<(SkillState, String)> = p.pair.iter().map(|s| (s.state, skill_stand_text(s))).collect();
    if p.state == PathState::Slots && !p.pair.iter().any(|s| s.state == SkillState::Full) && p.pair.len() >= 2 {
        let (a, b) = (&p.pair[0], &p.pair[1]);
        let g = group_word(a.group.as_deref());
        out.push((
            SkillState::Full,
            format!("{} and {} are both {g} skills, and you can master only one more {g} skill.", a.name, b.name),
        ));
    }
    out
}

/// `useLine`: how a chosen signature is used (`loot_on`: the loot ladder is on).
pub fn use_line(spell: bool, loot_on: bool) -> &'static str {
    if spell {
        "Once chosen, buy it wherever spells are sold and cast it like any other spell."
    } else if loot_on {
        "Once chosen, press your Weapon Technique key while fighting with one of its two skills. A weapon with a technique of its own uses that instead, and your Martial Technique key uses this one."
    } else {
        "Once chosen, press your Weapon Technique key while fighting with one of its two skills."
    }
}

// ---- the tab ----

/// The Level page's facts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LevelFacts {
    /// No character here: the page says so.
    pub none: bool,
    pub level: u32,
    pub owed: bool,
    pub at_cap: bool,
    pub level_cap: u32,
    /// PVP-30: the level that opens PvP is asked first - `(owed line, the ask's first row, the Go button)`.
    pub pvp30: Option<(String, String, String)>,
}

pub trait GrowthState {
    /// The pages this host draws (`growthSections`: Captain's Stars only where a captain's sky is handed over).
    fn sections(&self) -> Vec<Section>;
    /// `growthDue`: what waits on each page (a level owed is shown as "!").
    fn due(&self, s: Section) -> u32;
    fn level(&self) -> LevelFacts;
    /// The Firmament is online only; offline its page says what it is.
    fn firmament_online(&self) -> bool;
    fn spec_model(&self) -> SpecModel;
    fn spec_reset_gold(&self) -> u64 {
        200_000
    }
    fn swap_gold(&self) -> u64 {
        100_000
    }
    fn swap_pick(&self, _out: u32, _inn: u32) -> SwapPick {
        SwapPick::default()
    }
    /// The swap's take-in choices for a give-up (the outsiders, then another group's class skills).
    fn swap_ins(&self, _out: u32) -> Vec<(u32, String)> {
        Vec::new()
    }
    fn loot_on(&self) -> bool {
        true
    }
    /// An act is with the realm: every act button stands down (`actWaiting`).
    fn act_waiting(&self) -> bool {
        false
    }
    fn can_open_master(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrowthRequest {
    None,
    Section(Section),
    /// Open the Ascension (a level owed is spent there; else its view).
    OpenLevel,
    /// PVP-30's ask: the caller asks Yes/No.
    AskPvp30,
    OpenFirmament,
    OpenCaptain,
    OpenMaster,
    /// Ask, then choose this path (`p.ask()` rows, then the realm act).
    Choose {
        family: Family,
        path: String,
    },
    Reset(Family),
    Swap {
        out: u32,
        inn: u32,
    },
    Close,
}

/// A row of buttons; each press keyed `row * 8 + cell`. A lone press is a whole lit row instead (keyed `row * 8 + 99`),
/// so its words never cut.
fn btn(rows: &mut Vec<Row>, presses: &mut Vec<(usize, Press)>, mut cells: Vec<(String, bool, Press)>) {
    let row = rows.len();
    if cells.len() == 1 {
        let (label, on, p) = cells.remove(0);
        presses.push((row * 8 + 99, p));
        rows.push(act_row(label, on));
        return;
    }
    for (i, (_, _, p)) in cells.iter().enumerate() {
        presses.push((row * 8 + i, p.clone()));
    }
    rows.push(Row::plain("", cells.into_iter().map(|(label, on, _)| Cell::Button { label, enabled: on }).collect()));
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Press {
    Sec(Section),
    Open,
    Pvp30,
    Fam(Family),
    Master,
    Path(String),
    Choose(String),
    Reset,
    All,
    SwapOut(i32),
    SwapIn(i32),
    Swap,
}

#[derive(Debug, Default)]
pub struct GrowthTab {
    pub section: Option<Section>,
    fam: Option<Family>,
    open: Option<String>,
    all: bool,
    note: Option<String>,
    swap_out: Option<u32>,
    swap_in: Option<u32>,
    page: Page,
}

impl GrowthTab {
    /// A new visit, landing on `at` ("growth", a page's id, or "specs:arcane"/"specs:martial").
    pub fn new(at: &str) -> GrowthTab {
        let (s, fam) = landing(at);
        GrowthTab { section: Some(s), fam, ..GrowthTab::default() }
    }

    /// An act's answer (`askAct`): the page's note.
    pub fn say(&mut self, text: String) {
        self.note = Some(text);
    }

    fn current(&mut self, s: &dyn GrowthState) -> (Vec<Section>, Section) {
        let secs = s.sections();
        let cur = self.section.filter(|c| secs.contains(c)).or(secs.first().copied()).unwrap_or(Section::Level);
        self.section = Some(cur);
        (secs, cur)
    }

    fn view(&mut self, s: &dyn GrowthState, font: &Font) -> (PageView, Vec<(usize, Press)>) {
        let (secs, cur) = self.current(s);
        let mut presses = Vec::new();
        let w = TEXT_W_FULL;
        // The sections come first as rows, "Label - sub", the due count after; the open one lit.
        let mut rows: Vec<Row> = secs
            .iter()
            .enumerate()
            .map(|(i, &sec)| {
                presses.push((i * 8 + 99, Press::Sec(sec)));
                let due = match s.due(sec) {
                    0 => vec![],
                    _ if sec == Section::Level => vec![Cell::Text("!".into())],
                    n => vec![Cell::Text(n.to_string())],
                };
                Row {
                    label: format!("{} - {}", sec.label(), sec.sub()),
                    cells: due,
                    selected: sec == cur,
                    ..Row::default()
                }
            })
            .collect();
        let button = |rows: &mut Vec<Row>, presses: &mut Vec<(usize, Press)>, label: String, on: bool, p: Press| {
            btn(rows, presses, vec![(label, on, p)]);
        };
        match cur {
            Section::Level => {
                let l = s.level();
                rows.push(Row::title("Level"));
                if l.none {
                    rows.extend(para(font, "Your level isn't available here.", Tone::Note, w));
                } else if let (true, Some((owed, first, go))) = (l.owed, &l.pvp30) {
                    rows.push(Row::plain(owed, vec![]));
                    rows.extend(para(font, first, Tone::Plain, w));
                    button(&mut rows, &mut presses, go.clone(), true, Press::Pvp30);
                } else {
                    let head = if l.owed { "A level up is waiting".to_string() } else { format!("Level {}", l.level) };
                    rows.push(Row { label: head, tone: Tone::Good, ..Row::default() });
                    let lead = if l.owed {
                        "You have a level up waiting. Place your points, then press Ascend. If you leave first, the points stay unspent.".to_string()
                    } else if l.at_cap {
                        format!("The highest level is {}: no more levels are gained.", number(l.level_cap as u64))
                    } else {
                        "Your attributes, skills and progress to the next level. When you level up, you spend your points here.".into()
                    };
                    rows.extend(para(font, &lead, Tone::Plain, w));
                    button(&mut rows, &mut presses, "Open".into(), true, Press::Open);
                }
            }
            Section::Firmament => {
                rows.push(Row::title("Firmament"));
                if s.firmament_online() {
                    let lead = "Passive bonuses for online play, bought with the stars you earn. Press Accept to keep your changes.";
                    rows.extend(para(font, lead, Tone::Plain, w));
                    button(&mut rows, &mut presses, "Open".into(), true, Press::Open);
                } else {
                    let lead = "The Firmament is a tree of passive bonuses, online only. Choose a birthsign, then spend the stars you earn from Renown.";
                    rows.extend(para(font, lead, Tone::Plain, w));
                }
            }
            Section::Captain => {
                rows.push(Row::title("Captain's Stars"));
                let lead = "Master stars improve sailing, cargo and trade. Commander stars improve guns and boarding.";
                rows.extend(para(font, lead, Tone::Plain, w));
                button(&mut rows, &mut presses, "Open".into(), true, Press::Open);
            }
            Section::Specs => self.specs_rows(s, font, &mut rows, &mut presses),
        }
        (PageView { title: "Growth".into(), rows, ..PageView::default() }, presses)
    }

    fn specs_rows(&mut self, s: &dyn GrowthState, font: &Font, rows: &mut Vec<Row>, presses: &mut Vec<(usize, Press)>) {
        let w = TEXT_W_FULL;
        let m = s.spec_model();
        let waiting = s.act_waiting();
        let gold = number(s.spec_reset_gold());
        rows.push(Row::title("Specializations"));
        let lead = format!("Master two schools of magic or two weapon skills to unlock a specialization: a passive bonus plus a signature spell or technique. You can have one arcane and one martial specialization. Resetting one costs {gold} gold.");
        rows.extend(para(font, &lead, Tone::Note, w));
        if !m.master_on {
            let off = if m.switchable {
                "Master Skills is turned off, so no specialization can be unlocked. Turn it on in Master Skills."
            } else {
                "Master Skills is off."
            };
            rows.extend(para(font, off, Tone::Bad, w));
        }
        if let Some(n) = &self.note {
            rows.extend(para(font, n, Tone::Good, w));
        }
        let fam_id = *self.fam.get_or_insert_with(|| first_family(&m));
        let fams: Vec<(String, bool, Press)> = m
            .families
            .iter()
            .map(|f| {
                let name = if f.id == Family::Arcane { "Arcane" } else { "Martial" };
                let count = if f.open > 0 { format!(" {}", f.open) } else { String::new() };
                let label = if f.id == fam_id { format!("[{name}{count}]") } else { format!("{name}{count}") };
                (label, true, Press::Fam(f.id))
            })
            .collect();
        btn(rows, presses, fams);
        let Some(fam) = m.families.iter().find(|f| f.id == fam_id).or(m.families.first()) else { return };
        rows.extend(para(font, &family_line(fam), Tone::Title, w));
        if fam.swap_opens {
            let hint = if fam.id == Family::Arcane {
                "You can change one of your class skills for a school of magic below."
            } else {
                "You can change one of your class skills for a weapon skill below."
            };
            rows.extend(para(font, hint, Tone::Note, w));
        }
        for sk in &fam.skills {
            let mark = if sk.mastered { "* " } else { "" };
            rows.push(Row::plain(
                format!("{mark}{}", sk.name),
                vec![Cell::Text(sk.value.to_string()), Cell::Text(skill_word(sk))],
            ));
        }
        if s.can_open_master() {
            btn(rows, presses, vec![("Master Skills".into(), true, Press::Master)]);
        }
        let reachable = fam.paths.iter().filter(|p| !matches!(p.state, PathState::Never | PathState::Slots)).count();
        for p in fam.paths.iter().filter(|p| self.all || !matches!(p.state, PathState::Never | PathState::Slots)) {
            let open = self.open.as_deref() == Some(p.id.as_str());
            let mark = if p.state == PathState::Chosen { "* " } else { "" };
            presses.push((rows.len() * 8 + 99, Press::Path(p.id.clone())));
            rows.push(Row {
                label: format!("{mark}{} - {}", p.name, p.pair_text),
                tone: if p.state == PathState::Chosen { Tone::Good } else { Tone::Plain },
                cells: vec![Cell::Text(state_tag(p.state).into())],
                selected: open,
            });
            if !open {
                continue;
            }
            let tone = match p.state {
                PathState::Chosen | PathState::Open => Tone::Good,
                PathState::Closed | PathState::Slots | PathState::Never => Tone::Bad,
                _ => Tone::Plain,
            };
            rows.extend(para(font, &state_line(fam, p, m.master_on), tone, w));
            if !matches!(p.state, PathState::Chosen | PathState::Closed) {
                rows.push(Row::title("Requirements"));
                for (st, text) in path_steps(p) {
                    let t = match st {
                        SkillState::Mastered => Tone::Good,
                        SkillState::Full | SkillState::Misc => Tone::Bad,
                        _ => Tone::Plain,
                    };
                    rows.extend(para(font, &text, t, w));
                }
            }
            rows.push(Row::title(format!("Passive: {}", p.passive.0)));
            rows.extend(para(font, &p.passive.1, Tone::Plain, w));
            let sig = &p.signature;
            let head = if sig.spell { "Signature spell" } else { "Signature technique" };
            rows.push(Row::title(format!("{head}: {}", sig.name)));
            rows.extend(para(font, &sig.text, Tone::Plain, w));
            for l in &sig.lines {
                rows.extend(para(font, l, Tone::Note, w));
            }
            rows.extend(para(font, use_line(sig.spell, s.loot_on()), Tone::Note, w));
            if p.state == PathState::Open {
                btn(rows, presses, vec![(format!("Choose {}", p.name), !waiting, Press::Choose(p.id.clone()))]);
            }
            if p.state == PathState::Chosen && fam.held.is_some() {
                let ok = fam.reset_refusal.is_none() && !waiting;
                btn(rows, presses, vec![(format!("Reset \u{b7} {gold} gold"), ok, Press::Reset)]);
                if let Some(why) = &fam.reset_refusal {
                    rows.extend(para(font, why, Tone::Bad, w));
                }
            }
        }
        if reachable < fam.paths.len() {
            let label = if self.all {
                "Show only paths you can get".to_string()
            } else {
                format!("Show all {} paths", fam.paths.len())
            };
            btn(rows, presses, vec![(label, true, Press::All)]);
        }
        if !m.swap_out.is_empty() && !m.swap_in.is_empty() {
            let out = self.swap_out.filter(|o| m.swap_out.iter().any(|x| x.0 == *o)).unwrap_or(m.swap_out[0].0);
            self.swap_out = Some(out);
            let mut ins = m.swap_in.clone();
            ins.extend(s.swap_ins(out));
            let inn = self.swap_in.filter(|i| ins.iter().any(|x| x.0 == *i)).unwrap_or(ins[0].0);
            self.swap_in = Some(inn);
            let name = |list: &[(u32, String)], id: u32| {
                list.iter().find(|x| x.0 == id).map_or(String::new(), |x| x.1.clone())
            };
            let swap_gold = number(s.swap_gold());
            rows.push(Row::title("Change a class skill"));
            let lead = format!("Give up a class skill you have not mastered, and take a skill from outside your class in its place, in the same group. It costs {swap_gold} gold. Your level and your skills' values do not change.");
            rows.extend(para(font, &lead, Tone::Note, w));
            rows.extend(para(
                font,
                "You can also take an unmastered class skill from another group. The two skills change groups.",
                Tone::Note,
                w,
            ));
            presses.push((rows.len() * 8, Press::SwapOut(0)));
            rows.push(Row::plain("Give up", vec![Cell::Step(name(&m.swap_out, out))]));
            presses.push((rows.len() * 8, Press::SwapIn(0)));
            rows.push(Row::plain("Take instead", vec![Cell::Step(name(&ins, inn))]));
            let pick = s.swap_pick(out, inn);
            for warn in &pick.warns {
                rows.extend(para(font, warn, Tone::Bad, w));
            }
            btn(
                rows,
                presses,
                vec![(format!("Swap \u{b7} {swap_gold} gold"), pick.refusal.is_none() && !waiting, Press::Swap)],
            );
            if let Some(r) = &pick.refusal {
                rows.extend(para(font, r, Tone::Bad, w));
            }
        }
    }

    fn press(&mut self, s: &dyn GrowthState, p: Press, dir: i32) -> GrowthRequest {
        let cur = self.section.unwrap_or(Section::Level);
        match p {
            Press::Sec(to) => {
                self.section = Some(to);
                self.page = Page::default();
                GrowthRequest::Section(to)
            }
            Press::Open => match cur {
                Section::Firmament => GrowthRequest::OpenFirmament,
                Section::Captain => GrowthRequest::OpenCaptain,
                _ => GrowthRequest::OpenLevel,
            },
            Press::Pvp30 => GrowthRequest::AskPvp30,
            Press::Fam(f) => {
                self.fam = Some(f);
                self.open = None;
                GrowthRequest::None
            }
            Press::Master => GrowthRequest::OpenMaster,
            Press::Path(id) => {
                self.open = if self.open.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                GrowthRequest::None
            }
            Press::Choose(path) => GrowthRequest::Choose { family: self.fam.unwrap_or_default(), path },
            Press::Reset => GrowthRequest::Reset(self.fam.unwrap_or_default()),
            Press::All => {
                self.all = !self.all;
                GrowthRequest::None
            }
            Press::SwapOut(_) | Press::SwapIn(_) => {
                let m = s.spec_model();
                let step = |list: &[(u32, String)], at: Option<u32>| {
                    let i = list.iter().position(|x| Some(x.0) == at).unwrap_or(0) as i32;
                    list.get((i + dir).rem_euclid(list.len().max(1) as i32) as usize).map(|x| x.0)
                };
                if matches!(p, Press::SwapOut(_)) {
                    self.swap_out = step(&m.swap_out, self.swap_out);
                } else {
                    let mut ins = m.swap_in.clone();
                    ins.extend(s.swap_ins(self.swap_out.unwrap_or(0)));
                    self.swap_in = step(&ins, self.swap_in);
                }
                GrowthRequest::None
            }
            Press::Swap => match (self.swap_out, self.swap_in) {
                (Some(out), Some(inn)) => GrowthRequest::Swap { out, inn },
                _ => GrowthRequest::None,
            },
        }
    }

    pub fn click(&mut self, s: &dyn GrowthState, font: &Font, vx: f64, vy: f64) -> GrowthRequest {
        let (v, presses) = self.view(s, font);
        let find = |key: usize| presses.iter().find(|(k, _)| *k == key).map(|(_, p)| p.clone());
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) => GrowthRequest::Close,
            Some(PageHit::Cell { row, cell, dir }) => match find(row * 8 + cell) {
                Some(p) => self.press(s, p, dir),
                None => GrowthRequest::None,
            },
            Some(PageHit::Row(row)) => match find(row * 8 + 99) {
                Some(p) => self.press(s, p, 0),
                None => GrowthRequest::None,
            },
            _ => GrowthRequest::None,
        }
    }

    /// Up and Down walk the rail; Escape closes; the page keys scroll.
    pub fn key_down(&mut self, s: &dyn GrowthState, font: &Font, code: &str) -> GrowthRequest {
        let (secs, cur) = self.current(s);
        let i = secs.iter().position(|x| *x == cur).unwrap_or(0);
        let n = secs.len().max(1);
        match code {
            "ArrowUp" | "ArrowDown" => {
                let j = if code == "ArrowUp" { (i + n - 1) % n } else { (i + 1) % n };
                self.section = secs.get(j).copied();
                self.page = Page::default();
                GrowthRequest::Section(self.section.unwrap_or(Section::Level))
            }
            "Escape" => GrowthRequest::Close,
            _ => {
                let (v, _) = self.view(s, font);
                self.page.key(&v, code);
                GrowthRequest::None
            }
        }
    }

    pub fn wheel(&mut self, s: &dyn GrowthState, font: &Font, dir: i32) {
        let (v, _) = self.view(s, font);
        self.page.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn GrowthState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand(name: &str, value: i32, state: SkillState) -> SkillStand {
        SkillStand {
            name: name.into(),
            value,
            state,
            mastered: state == SkillState::Mastered,
            group: Some("major".into()),
        }
    }

    #[test]
    fn guide_words() {
        assert_eq!(number(200000), "200,000");
        assert_eq!(number(45), "45");
        assert!(growth_page_at("specs:martial") && !growth_page_at("x"));
        let fam = FamilyModel { open: 2, ..Default::default() };
        assert_eq!(family_line(&fam), "2 paths are available. Choose one below.");
        let p = SpecPath {
            state: PathState::Reach,
            pair: vec![stand("Destruction", 100, SkillState::Ready), stand("Alteration", 70, SkillState::Climb)],
            ..Default::default()
        };
        assert_eq!(state_line(&fam, &p, true), "Raise Alteration to 100, then master both skills to unlock this path.");
        assert_eq!(skill_word(&p.pair[1]), "30 to 100");
        let slots = SpecPath { state: PathState::Slots, ..p };
        assert_eq!(path_steps(&slots).len(), 3);
        assert_eq!(skill_stand_text(&slots.pair[0]), "Destruction: 100 - ready to master in Master Skills");
    }
}
