//! The Family tab's pages (`src/ui/familyPages.js`): the Family Tree (every generation a row, couples side by side,
//! children hung beneath; drag to pan, the wheel zooms about the pointer, the + and - and centre tools), the card of
//! the person pressed with Play as and Pass the mantle (each armed by a first press), The House (its facts, the seat
//! and Make it the family seat, the homes, the fallen), the Hall of Ancestors and How it works. The tree is drawn in
//! the page's content; the other pages are rows of the classic [`page`](dfo_ui::page) kit.
//!
//! The family comes through [`FamilyState`] with the tree already laid out (`src/systems/legacy/tree.js layoutTree` is
//! the legacy system's); a press answers a [`FamilyIntent`]. Ported here: the pan and zoom (`zoomAbout`, `centreOn`),
//! the tree's geometry, the pages' fixed words, `modelWord`, `modelLine`, `noFamilyLine` and the Hall's line.
//! Departures: the faces are not drawn (a plate shows its name and its mark); the card's lines and the guide's steps
//! are the state's words; the plates are scaled to the 320x200 screen ([`TREE_SCALE`]).

use crate::chat::plain as classic;
use crate::holdings::option_path;
use crate::market::Lines;
use dfo_ui::native::{draw_rect, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{Page, PageHit, PageView, Row, CONTENT, DIM_COLOR, SELECTED_BG, TITLE_COLOR};
use dfo_ui::text::{shadow_text, wrap_text, Font, Label};
use dfo_ui::{clip_quad, Quads};

pub const TREE_NODE_W: f64 = 78.0;
pub const TREE_NODE_H: f64 = 96.0;
pub const TREE_SLOT_W: f64 = 100.0;
pub const TREE_ROW_H: f64 = 136.0;
pub const TREE_ZOOM_MIN: f64 = 0.4;
pub const TREE_ZOOM_MAX: f64 = 1.6;
pub const TREE_ZOOM_STEP: f64 = 1.12;
/// Virtual pixels a tree pixel takes at zoom 1: three plates across the page's 150-pixel pane.
pub const TREE_SCALE: f64 = 0.4;

/// `FAMILY_PAGE_SECTIONS`.
pub const FAMILY_PAGES: [&str; 4] = ["Family Tree", "The House", "Hall of Ancestors", "How it works"];
pub const FAMILY_HOWTO_WORDS: &str = "New to the family? How it works";
pub const SEAT_HINT: &str = "To move the family seat, stand anywhere in another town, or at a home your family owns.";

/// The tree's pane in the content, the tools under it, and the card beside it (virtual pixels).
pub const TREE_PANE: [f64; 4] = [CONTENT[0], CONTENT[1], 150.0, 156.0];
pub const TOOLS_Y: f64 = CONTENT[1] + 158.0;
pub const TOOL_W: f64 = 16.0;
pub const CARD: [f64; 4] = [CONTENT[0] + 154.0, CONTENT[1], 86.0, 170.0];
/// The press that opens How it works, beside the tools.
pub const HOWTO: [f64; 4] = [CONTENT[0] + 56.0, TOOLS_Y, 94.0, 10.0];
/// The card's two presses, at its foot.
pub const CARD_ACTS: [[f64; 4]; 2] =
    [[CARD[0], CARD[1] + CARD[3] - 22.0, CARD[2], 10.0], [CARD[0], CARD[1] + CARD[3] - 11.0, CARD[2], 10.0]];

/// The tree's view: zoom, and the pan in virtual pixels from the pane's corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeView {
    pub zoom: f64,
    pub x: f64,
    pub y: f64,
}

/// `zoomAbout`: zoom by `factor` about the pane point `(px, py)`; the point under it stays under it.
pub fn zoom_about(v: TreeView, factor: f64, px: f64, py: f64) -> TreeView {
    let z = (v.zoom * factor).clamp(TREE_ZOOM_MIN, TREE_ZOOM_MAX);
    let k = z / v.zoom;
    TreeView { zoom: z, x: px - (px - v.x) * k, y: py - (py - v.y) * k }
}

/// `centreOn`: the pan that centres slot `(nx, ny)` in a view `w` x `h` at `zoom` (tree pixels times `zoom`).
pub fn centre_on(nx: f64, ny: f64, w: f64, h: f64, zoom: f64) -> (f64, f64) {
    let cx = (nx * TREE_SLOT_W + TREE_NODE_W / 2.0) * zoom;
    let cy = (ny * TREE_ROW_H + TREE_NODE_H / 2.0) * zoom;
    (w / 2.0 - cx, h / 2.0 - cy)
}

/// `MODELS`: the two kinds of house.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Model {
    #[default]
    Bloodline,
    Enduring,
}

/// `modelWord`.
pub fn model_word(m: Model) -> &'static str {
    match m {
        Model::Bloodline => "Bloodline",
        Model::Enduring => "Enduring",
    }
}

/// `modelLine`.
pub fn model_line(m: Model) -> &'static str {
    match m {
        Model::Bloodline => {
            "A Bloodline: every death is final. When one of the house falls, another of the blood carries on, or the \
             line ends."
        }
        Model::Enduring => {
            "An Enduring line: a death is not the end, but it costs years. When a life\u{2019}s span is spent, the \
             mantle passes on."
        }
    }
}

/// Why there is no family to show (`noFamilyLine`'s cases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoFamily {
    /// Opened with no game behind it.
    NoGame,
    /// Project Legacy is off.
    LegacyOff,
    /// The character plays Casual.
    Casual,
    Online,
    NotYet,
}

/// `noFamilyLine`.
pub fn no_family_line(why: NoFamily) -> String {
    match why {
        NoFamily::NoGame => "Open this from a game to see your family.".into(),
        NoFamily::LegacyOff => format!(
            "Turn on Project Legacy ({}) to found a family and carry your line on.",
            option_path("feat:mod-project-legacy")
        ),
        NoFamily::Casual => {
            "This character plays Casual, with no family line. Make a new character to found one.".into()
        }
        NoFamily::Online => "This character has no house. Online, a house is founded only when a character is \
                             made. Make a new character to found one."
            .into(),
        NoFamily::NotYet => "Your family is founded when your character is made, or the first time an older \
                             character is loaded."
            .into(),
    }
}

/// The Hall's middle line: "Enduring - 3 generations, 9 remembered, 2 fallen".
pub fn hall_line(model: Model, gens: u32, remembered: u32, fallen: u32) -> String {
    let g = if gens == 1 { "generation" } else { "generations" };
    format!("{} - {gens} {g}, {remembered} remembered, {fallen} fallen", model_word(model))
}

/// A plate of the laid-out tree: `x` the slot's left edge in slots, `y` the generation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plate {
    pub id: i64,
    pub x: f64,
    pub y: f64,
    pub given: String,
    pub dead: bool,
    pub played: bool,
}

/// The tree as `layoutTree` lays it, with each plate's words.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tree {
    pub plates: Vec<Plate>,
    /// Married pairs, by id.
    pub couples: Vec<(i64, i64)>,
    /// Parents and their children, by id.
    pub families: Vec<(Vec<i64>, Vec<i64>)>,
    /// The one played.
    pub current: i64,
}

/// A card's press: its word (unarmed), the word it says once armed, and why it cannot (`None`: it can).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardAct {
    pub label: String,
    pub armed_label: String,
    /// What the first press says.
    pub arm_text: String,
    pub why: Option<String>,
}

/// The House's page as the state words it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HouseView {
    /// `houseTitle`.
    pub title: String,
    pub model: Model,
    /// `[name, value]`: Model, Seat, Generations, Living, Fallen, Head of the house, Founded.
    pub facts: Vec<(String, String)>,
    /// The town the seat may move to, where offered.
    pub seat_here: Option<String>,
    /// Say where the move is offered ([`SEAT_HINT`]).
    pub seat_hint: bool,
    /// The seat's town, if any.
    pub seat: Option<String>,
    /// Each house the line holds: its place, its deed line, and whether Make this the family home is offered.
    pub homes: Vec<(String, String, bool)>,
    /// How the family stands in the world.
    pub world_note: String,
    /// The fallen: who, and how.
    pub fallen: Vec<(String, String)>,
}

/// A family of the Hall: its title, its line, how it ended or who carries it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HallRow {
    pub title: String,
    pub line: String,
    pub end: String,
}

/// The legacy provider's reads.
pub trait FamilyState {
    /// The family, or why there is none.
    fn tree(&self) -> Result<Tree, NoFamily>;
    /// The card of person `id`: name, identity, chips, facts, kin, in the card's order.
    fn card(&self, id: i64) -> Vec<String>;
    /// Play as this person, where offered.
    fn play(&self, id: i64) -> Option<CardAct>;
    /// Pass the mantle, where the one played is an Enduring elder.
    fn mantle(&self, id: i64) -> Option<CardAct>;
    fn house(&self) -> Option<HouseView>;
    fn hall(&self) -> Vec<HallRow>;
    /// `familyGuide`'s steps for the house played.
    fn guide(&self) -> Vec<(String, String)>;
    /// The last act's word.
    fn said(&self) -> Option<String> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyIntent {
    None,
    Close,
    /// Play as this person (the second press).
    PlayAs(i64),
    PassMantle,
    /// Make the town stood in the family seat.
    MoveSeat,
    /// Make home `i` the family home.
    MakeHome(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Seat,
    Home(usize),
}

/// What a first press armed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Armed {
    Play(i64),
    Mantle,
    Seat,
}

#[derive(Debug, Default)]
pub struct FamilyWindow {
    pub tab: usize,
    /// The plate pressed.
    pub selected: Option<i64>,
    pub view: Option<TreeView>,
    pub armed: Option<Armed>,
    /// The first press's words.
    pub note: Option<String>,
    drag: Option<(f64, f64, f64, f64, bool)>,
    kit: Page,
}

impl FamilyWindow {
    fn rows(&self, s: &dyn FamilyState) -> (PageView, Vec<Act>) {
        let mut l = Lines::new();
        match self.tab {
            0 => {
                if let Err(why) = s.tree() {
                    l.note(&no_family_line(why), Act::None);
                }
            }
            1 => match s.house() {
                None => {
                    let why = s.tree().err().unwrap_or(NoFamily::NotYet);
                    l.note(&no_family_line(why), Act::None);
                }
                Some(h) => {
                    l.title(&h.title, Act::None);
                    for (k, v) in &h.facts {
                        l.note(&format!("{k}: {v}"), Act::None);
                    }
                    l.note(model_line(h.model), Act::None);
                    if let Some(here) = &h.seat_here {
                        let armed = self.armed == Some(Armed::Seat);
                        let word = if armed {
                            format!("Yes - make {here} the family seat")
                        } else {
                            format!("Make {here} the family seat")
                        };
                        l.button(&word, if armed { "Yes" } else { "Make" }, true, Act::Seat);
                    } else if h.seat_hint {
                        l.note(SEAT_HINT, Act::None);
                    }
                    l.title("The homes", Act::None);
                    if h.homes.is_empty() {
                        let empty = match &h.seat {
                            Some(at) => format!(
                                "Your family owns no house, so its members live among the townsfolk of {at}. Buy a \
                                 house at a bank and they will move in."
                            ),
                            None => "Your family owns no house and has no seat yet.".into(),
                        };
                        l.note(&empty, Act::None);
                    }
                    for (i, (place, deed, can)) in h.homes.iter().enumerate() {
                        if *can {
                            l.button(place, "Make home", true, Act::Home(i));
                        } else {
                            l.push(Row::plain(place.clone(), vec![]), Act::None);
                        }
                        l.note(deed, Act::None);
                    }
                    l.note(&h.world_note, Act::None);
                    if !h.fallen.is_empty() {
                        l.title("The fallen", Act::None);
                        for (who, how) in &h.fallen {
                            l.push(Row::plain(who.clone(), vec![]), Act::None);
                            l.note(how, Act::None);
                        }
                    }
                }
            },
            2 => {
                let hall = s.hall();
                if hall.is_empty() {
                    l.note("No house has been founded here yet.", Act::None);
                }
                for f in hall {
                    l.push(Row::plain(f.title, vec![]), Act::None);
                    l.note(&f.line, Act::None);
                    if !f.end.is_empty() {
                        l.note(&f.end, Act::None);
                    }
                }
            }
            _ => {
                if let Err(why) = s.tree() {
                    l.note(&no_family_line(why), Act::None);
                }
                for (i, (name, words)) in s.guide().into_iter().enumerate() {
                    l.note(&format!("{}. {name}. {words}", i + 1), Act::None);
                }
            }
        }
        let foot = self.note.clone().or_else(|| s.said()).unwrap_or_default();
        let tabs = FAMILY_PAGES.iter().map(|t| t.to_string()).collect();
        (PageView { title: FAMILY_PAGES[self.tab.min(3)].into(), tabs, tab: self.tab, rows: l.rows, foot }, l.acts)
    }

    /// The tree's view, centred on the pick (or the one played) the first time it is asked.
    fn tree_view(&mut self, t: &Tree) -> TreeView {
        if let Some(v) = self.view {
            return v;
        }
        let at = self.selected.unwrap_or(t.current);
        let k = TREE_SCALE;
        let (x, y) = t
            .plates
            .iter()
            .find(|p| p.id == at)
            .or(t.plates.first())
            .map_or((4.0, 4.0), |p| centre_on(p.x, p.y, TREE_PANE[2], TREE_PANE[3], k));
        let v = TreeView { zoom: 1.0, x, y };
        self.view = Some(v);
        v
    }

    /// A plate's rect in virtual pixels.
    fn plate_rect(v: TreeView, p: &Plate) -> [f64; 4] {
        let k = v.zoom * TREE_SCALE;
        [
            TREE_PANE[0] + v.x + p.x * TREE_SLOT_W * k,
            TREE_PANE[1] + v.y + p.y * TREE_ROW_H * k,
            TREE_NODE_W * k,
            TREE_NODE_H * k,
        ]
    }

    pub fn click(&mut self, s: &dyn FamilyState, vx: f64, vy: f64) -> FamilyIntent {
        let (v, acts) = self.rows(s);
        let tree = if self.tab == 0 { s.tree().ok() } else { None };
        if let Some(t) = &tree {
            if let Some(i) = self.tree_click(s, t, vx, vy) {
                return i;
            }
        }
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => FamilyIntent::Close,
            Some(PageHit::Tab(i)) => {
                (self.tab, self.kit, self.armed, self.note) = (i, Page::default(), None, None);
                FamilyIntent::None
            }
            Some(PageHit::Cell { row, .. }) => match acts[row] {
                Act::Seat if self.armed == Some(Armed::Seat) => {
                    (self.armed, self.note) = (None, None);
                    FamilyIntent::MoveSeat
                }
                Act::Seat => {
                    let at = s.house().and_then(|h| h.seat_here).unwrap_or_default();
                    self.armed = Some(Armed::Seat);
                    self.note = Some(format!(
                        "The house's heirs will be born in {at}, and its fallen laid to rest there. Press again to \
                         move the seat."
                    ));
                    FamilyIntent::None
                }
                Act::Home(i) => FamilyIntent::MakeHome(i),
                Act::None => FamilyIntent::None,
            },
            _ => FamilyIntent::None,
        }
    }

    /// A press on the tree page: a tool, a card press, or a plate. `None` when it fell elsewhere.
    fn tree_click(&mut self, s: &dyn FamilyState, t: &Tree, vx: f64, vy: f64) -> Option<FamilyIntent> {
        let inside = |r: [f64; 4]| vx >= r[0] && vy >= r[1] && vx < r[0] + r[2] && vy < r[1] + r[3];
        let v = self.tree_view(t);
        let (cx, cy) = (TREE_PANE[2] / 2.0, TREE_PANE[3] / 2.0);
        for (i, f) in [TREE_ZOOM_STEP, 1.0 / TREE_ZOOM_STEP, 0.0].into_iter().enumerate() {
            if inside([TREE_PANE[0] + i as f64 * (TOOL_W + 2.0), TOOLS_Y, TOOL_W, 10.0]) {
                if f == 0.0 {
                    (self.selected, self.view) = (Some(t.current), None);
                } else {
                    self.view = Some(zoom_about(v, f, cx, cy));
                }
                return Some(FamilyIntent::None);
            }
        }
        if inside(HOWTO) {
            (self.tab, self.kit, self.armed, self.note) = (3, Page::default(), None, None);
            return Some(FamilyIntent::None);
        }
        let pick = self.selected.unwrap_or(t.current);
        for (i, r) in CARD_ACTS.iter().enumerate() {
            if !inside(*r) {
                continue;
            }
            let (act, armed, intent) = match self.card_acts(s, pick).get(i) {
                Some(a) => a.clone(),
                None => return Some(FamilyIntent::None),
            };
            if let Some(why) = &act.why {
                self.note = Some(why.clone());
                return Some(FamilyIntent::None);
            }
            if self.armed == Some(armed) {
                (self.armed, self.note) = (None, None);
                return Some(intent);
            }
            (self.armed, self.note) = (Some(armed), Some(act.arm_text));
            return Some(FamilyIntent::None);
        }
        if inside(TREE_PANE) {
            if let Some(p) = t.plates.iter().find(|p| inside(Self::plate_rect(v, p))) {
                (self.selected, self.armed, self.note) = (Some(p.id), None, None);
            }
            return Some(FamilyIntent::None);
        }
        None
    }

    fn card_acts(&self, s: &dyn FamilyState, id: i64) -> Vec<(CardAct, Armed, FamilyIntent)> {
        let mut out = Vec::new();
        if let Some(a) = s.play(id) {
            out.push((a, Armed::Play(id), FamilyIntent::PlayAs(id)));
        }
        if let Some(a) = s.mantle(id) {
            out.push((a, Armed::Mantle, FamilyIntent::PassMantle));
        }
        out
    }

    /// A drag on the tree pans it once past four pixels (`onpointerdown` and `onpointermove`).
    pub fn pointer_down(&mut self, s: &dyn FamilyState, vx: f64, vy: f64) {
        let inside = vx >= TREE_PANE[0]
            && vy >= TREE_PANE[1]
            && vx < TREE_PANE[0] + TREE_PANE[2]
            && vy < TREE_PANE[1] + TREE_PANE[3];
        if let (0, true, Ok(t)) = (self.tab, inside, s.tree()) {
            let v = self.tree_view(&t);
            self.drag = Some((vx, vy, v.x, v.y, false));
        }
    }

    pub fn pointer_move(&mut self, vx: f64, vy: f64) {
        let (Some((x0, y0, px, py, moved)), Some(v)) = (self.drag, self.view) else { return };
        let (dx, dy) = (vx - x0, vy - y0);
        // four screen pixels in the JS; about one virtual pixel here
        if !moved && dx.abs() + dy.abs() <= 1.0 {
            return;
        }
        self.drag = Some((x0, y0, px, py, true));
        self.view = Some(TreeView { x: px + dx, y: py + dy, ..v });
    }

    /// The drag let go; `true` when it moved (the press is then no click).
    pub fn pointer_up(&mut self) -> bool {
        self.drag.take().is_some_and(|d| d.4)
    }

    /// The wheel: on the tree it zooms about the pointer (`dir` < 0 zooms in), elsewhere the rows scroll.
    pub fn wheel(&mut self, s: &dyn FamilyState, dir: i32, vx: f64, vy: f64) {
        if let (0, Ok(t)) = (self.tab, s.tree()) {
            let v = self.tree_view(&t);
            let f = if dir < 0 { TREE_ZOOM_STEP } else { 1.0 / TREE_ZOOM_STEP };
            self.view = Some(zoom_about(v, f, vx - TREE_PANE[0], vy - TREE_PANE[1]));
            return;
        }
        let (v, _) = self.rows(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn key_down(&mut self, s: &dyn FamilyState, code: &str) -> FamilyIntent {
        if code == "Escape" {
            return FamilyIntent::Close;
        }
        let (v, _) = self.rows(s);
        self.kit.key(&v, code);
        FamilyIntent::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn FamilyState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.rows(s);
        let m = self.kit.draw(out, &v, width, height, font);
        if self.tab != 0 {
            return;
        }
        if let Ok(t) = s.tree() {
            self.draw_tree(out, s, &t, m, font);
        }
    }

    fn draw_tree(&mut self, out: &mut Quads, s: &dyn FamilyState, t: &Tree, m: Metrics, font: &Font) {
        let v = self.tree_view(t);
        let k = v.zoom * TREE_SCALE;
        let [px, py, pw, ph] = TREE_PANE;
        draw_rect(out, m, px, py, pw, ph, [0.05, 0.04, 0.03, 1.0]);
        let clip = [m.ox + px * m.s, m.oy + py * m.s, pw * m.s, ph * m.s];
        let mut q = Quads::new();
        let at = |id: i64| t.plates.iter().find(|p| p.id == id);
        let cx = |p: &Plate| px + v.x + (p.x * TREE_SLOT_W + TREE_NODE_W / 2.0) * k;
        let top = |p: &Plate| py + v.y + p.y * TREE_ROW_H * k;
        let line = DIM_COLOR;
        let hline =
            |q: &mut Quads, x0: f64, x1: f64, y: f64| draw_rect(q, m, x0.min(x1), y, (x1 - x0).abs(), 1.0, line);
        let vline =
            |q: &mut Quads, x: f64, y0: f64, y1: f64| draw_rect(q, m, x, y0.min(y1), 1.0, (y1 - y0).abs(), line);
        for (a, b) in &t.couples {
            if let (Some(a), Some(b)) = (at(*a), at(*b)) {
                let (l, r) = if cx(a) <= cx(b) { (a, b) } else { (b, a) };
                let y = top(l) + TREE_NODE_H * k / 2.0;
                // a dotted line joins a married couple
                let (x0, x1) = (cx(l) + TREE_NODE_W * k / 2.0, cx(r) - TREE_NODE_W * k / 2.0);
                let mut x = x0;
                while x < x1 {
                    hline(&mut q, x, (x + 1.0).min(x1), y);
                    x += 2.0;
                }
            }
        }
        for (parents, children) in &t.families {
            let ps: Vec<_> = parents.iter().filter_map(|id| at(*id)).collect();
            let cs: Vec<_> = children.iter().filter_map(|id| at(*id)).collect();
            let (Some(p0), Some(c0)) = (ps.first(), cs.first()) else { continue };
            let mx = dfo_js::sum(ps.iter().map(|p| cx(p))) / ps.len() as f64;
            let bar = top(c0) - (TREE_ROW_H - TREE_NODE_H) / 2.0 * k;
            vline(&mut q, mx, top(p0) + TREE_NODE_H * k, bar);
            let xs: Vec<f64> = cs.iter().map(|c| cx(c)).collect();
            let lo = xs.iter().copied().fold(mx, f64::min);
            let hi = xs.iter().copied().fold(mx, f64::max);
            hline(&mut q, lo, hi, bar);
            for c in &cs {
                vline(&mut q, cx(c), bar, top(c));
            }
        }
        let pick = self.selected.unwrap_or(t.current);
        for p in &t.plates {
            let [x, y, w, h] = Self::plate_rect(v, p);
            let bg = if p.id == pick { SELECTED_BG } else { [0.16, 0.11, 0.06, 1.0] };
            draw_rect(&mut q, m, x, y, w, h, bg);
            let color = if p.dead { DIM_COLOR } else { DEFAULT_TEXT_COLOR };
            let name = dfo_ui::page::fit(font, &if p.given.is_empty() { "?".into() } else { classic(&p.given) }, w);
            let l = Label { center_in: Some(w), color, ..Label::default() };
            shadow_text(&mut q, font, &name, m, x, y + h - 9.0, l);
            let mark = if p.dead {
                "+"
            } else if p.played {
                "*"
            } else {
                ""
            };
            if !mark.is_empty() {
                shadow_text(&mut q, font, mark, m, x + 2.0, y + 1.0, Label { color: TITLE_COLOR, ..Label::default() });
            }
        }
        out.extend(q.into_iter().filter_map(|q| clip_quad(q, clip)));
        for (i, t) in ["+", "-", "o"].iter().enumerate() {
            let x = px + i as f64 * (TOOL_W + 2.0);
            draw_rect(out, m, x, TOOLS_Y, TOOL_W, 10.0, dfo_ui::page::CELL_BG);
            shadow_text(out, font, t, m, x, TOOLS_Y + 1.0, Label { center_in: Some(TOOL_W), ..Label::default() });
        }
        // the card
        let [kx, ky, kw, _] = CARD;
        let mut y = ky + 1.0;
        let bottom = CARD_ACTS[0][1] - 2.0;
        for (i, text) in s.card(pick).iter().enumerate() {
            let color = if i == 0 { TITLE_COLOR } else { DEFAULT_TEXT_COLOR };
            for line in wrap_text(&font.fnt, &classic(text), kw - 2.0) {
                if y + 8.0 > bottom {
                    break;
                }
                shadow_text(out, font, &line, m, kx + 1.0, y, Label { color, ..Label::default() });
                y += 8.0;
            }
        }
        for ((a, armed, _), r) in self.card_acts(s, pick).iter().zip(CARD_ACTS) {
            let on = a.why.is_none();
            draw_rect(
                out,
                m,
                r[0],
                r[1],
                r[2],
                r[3],
                if on { dfo_ui::page::CELL_BG } else { dfo_ui::page::CELL_OFF_BG },
            );
            let word = if self.armed == Some(*armed) { &a.armed_label } else { &a.label };
            let l = Label {
                center_in: Some(r[2]),
                color: if on { DEFAULT_TEXT_COLOR } else { DIM_COLOR },
                ..Label::default()
            };
            shadow_text(out, font, &dfo_ui::page::fit(font, &classic(word), r[2] - 2.0), m, r[0], r[1] + 1.0, l);
        }
        let [hx, hy, hw, hh] = HOWTO;
        draw_rect(out, m, hx, hy, hw, hh, dfo_ui::page::CELL_BG);
        let l = Label { center_in: Some(hw), ..Label::default() };
        shadow_text(out, font, &dfo_ui::page::fit(font, FAMILY_HOWTO_WORDS, hw - 2.0), m, hx, hy + 1.0, l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct House;
    impl FamilyState for House {
        fn tree(&self) -> Result<Tree, NoFamily> {
            let plate = |id, x, given: &str| Plate { id, x, y: 0.0, given: given.into(), ..Plate::default() };
            Ok(Tree {
                plates: vec![plate(1, 0.0, "Ysolde"), plate(2, 1.0, "Bran")],
                couples: vec![(1, 2)],
                families: vec![],
                current: 1,
            })
        }
        fn card(&self, _id: i64) -> Vec<String> {
            vec!["Ysolde".into()]
        }
        fn play(&self, id: i64) -> Option<CardAct> {
            (id == 2).then(|| CardAct {
                label: "Play as Bran".into(),
                armed_label: "Yes, play as Bran".into(),
                arm_text: "Bran sets out.".into(),
                why: None,
            })
        }
        fn mantle(&self, _id: i64) -> Option<CardAct> {
            None
        }
        fn house(&self) -> Option<HouseView> {
            Some(HouseView { seat_here: Some("Wayrest".into()), ..HouseView::default() })
        }
        fn hall(&self) -> Vec<HallRow> {
            vec![]
        }
        fn guide(&self) -> Vec<(String, String)> {
            vec![]
        }
    }

    #[test]
    fn zoom_keeps_the_point_and_clamps() {
        let v = zoom_about(TreeView { zoom: 1.0, x: 10.0, y: 20.0 }, 2.0, 50.0, 50.0);
        assert_eq!(v, TreeView { zoom: 1.6, x: 50.0 - 40.0 * 1.6, y: 50.0 - 30.0 * 1.6 });
        assert_eq!(centre_on(1.0, 1.0, 520.0, 340.0, 1.0), (260.0 - 139.0, 170.0 - 184.0));
        assert_eq!(hall_line(Model::Enduring, 1, 3, 0), "Enduring - 1 generation, 3 remembered, 0 fallen");
    }

    #[test]
    fn plates_pick_and_play_arms() {
        let mut w = FamilyWindow::default();
        let t = House.tree().unwrap();
        let v = w.tree_view(&t);
        let r = FamilyWindow::plate_rect(v, &t.plates[1]);
        assert_eq!(w.click(&House, r[0] + 1.0, r[1] + 1.0), FamilyIntent::None);
        assert_eq!(w.selected, Some(2));
        let a = CARD_ACTS[0];
        assert_eq!(w.click(&House, a[0] + 2.0, a[1] + 2.0), FamilyIntent::None);
        assert_eq!(w.note.as_deref(), Some("Bran sets out."));
        assert_eq!(w.click(&House, a[0] + 2.0, a[1] + 2.0), FamilyIntent::PlayAs(2));
        // the zoom-in tool, then a drag
        w.click(&House, TREE_PANE[0] + 2.0, TOOLS_Y + 2.0);
        assert!((w.view.unwrap().zoom - TREE_ZOOM_STEP).abs() < 1e-9);
        let before = w.view.unwrap();
        w.pointer_down(&House, 100.0, 50.0);
        w.pointer_move(110.0, 55.0);
        assert!(w.pointer_up());
        assert_eq!((w.view.unwrap().x, w.view.unwrap().y), (before.x + 10.0, before.y + 5.0));
    }

    #[test]
    fn the_seat_moves_on_a_second_press() {
        let mut w = FamilyWindow { tab: 1, ..FamilyWindow::default() };
        let (v, acts) = w.rows(&House);
        let row = acts.iter().position(|a| *a == Act::Seat).unwrap();
        let y = CONTENT[1] + row as f64 * dfo_ui::page::ROW_H + 2.0;
        let x = CONTENT[0] + CONTENT[2] - 4.0;
        assert!(!v.rows.is_empty());
        assert_eq!(w.click(&House, x, y), FamilyIntent::None);
        assert!(w.note.as_deref().unwrap().contains("Wayrest"));
        assert_eq!(w.click(&House, x, y), FamilyIntent::MoveSeat);
    }
}
