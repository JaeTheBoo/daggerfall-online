//! The decorator's surfaces (`src/ui/decorPanel.js`): the Decorate button at the screen's right edge, the panel (the
//! catalogue, the pieces in this room, your things, the room's own furniture, the rooms to rent, the painter), the bar
//! while a piece is being placed, and the hotbar's ten sockets.
//!
//! The panel is drawn with the [`page`](dfo_ui::page) kit, its views as the rail; the button, the bar and the hotbar
//! are small strips drawn here. The surfaces decide nothing: what may be placed, what it costs and where it goes are
//! the host's (`src/scenes/decor/decorTool.js`), handed in through [`DecorState`]; every press is a [`DecorRequest`].

use dfo_ui::hit::{hit, Button};
use dfo_ui::native::{draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{fit, Cell, Page, PageHit, Row, Tone, BAR_BG, CELL_BG, SELECTED_BG, TITLE_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::card::CARD_BG;
use crate::collections::{wrap_rows, Built};

/// `DECOR_SORTS`, in order.
pub const DECOR_SORTS: [(&str, &str); 3] = [("common", "Most common"), ("price", "Cheapest"), ("name", "By name")];
/// `RENT_PRICE_STEPS` (`src/systems/homeRent.js`).
pub const RENT_PRICE_STEPS: [i32; 4] = [-100, -10, 10, 100];
pub const DECOR_HOLDS_LINE: &str = "It holds things. Empty it first.";
pub const DECOR_BASE_EMPTY: &str = "This room has no furniture of its own to take out.";
pub const DECOR_OWN_LINE: &str = "yours, free to set down, and back to your pack when taken down";
pub const DECOR_MOUNT_LINE: &str = "yours, free to hang on a wall, and back to your pack when taken down";
pub const DECOR_LOOK_BUTTON: &str = "Choose its look";
pub const DECOR_LOOK_LINE: &str = "Choose how it looks. Any of these costs nothing.";
pub const DECOR_RENT_ONE_ROOM: &str =
    "A one-room house has no room to rent out. Hang a door in a doorway to split it into two.";
pub const DECOR_RENT_FINDING: &str = "Finding the rooms of your house...";
pub const DECOR_KEYS_WORD: &str = "Keys";
pub const DECOR_FILTERS_WORD: &str = "Filters";

/// `decorPriceText`: a piece whose size is still being read has no price yet.
pub fn decor_price_text(price: Option<i64>) -> String {
    price.map_or("...".into(), |p| format!("{p} gold"))
}

/// `decorFiltersText`: "Filters", with how many are chosen.
pub fn decor_filters_text(chosen: usize) -> String {
    if chosen > 0 {
        format!("{DECOR_FILTERS_WORD} ({chosen})")
    } else {
        DECOR_FILTERS_WORD.into()
    }
}

/// `decorWhyNot`: why a piece cannot be placed, or None. The figures are the host's.
pub fn decor_why_not(
    price: Option<i64>,
    ready: bool,
    gold: i64,
    count: i64,
    cap: i64,
    yard: bool,
    hall: bool,
) -> Option<String> {
    let Some(price) = price else {
        return Some(
            if ready { "Its size cannot be read, so it has no price." } else { "Its size is still being read." }.into(),
        );
    };
    if count >= cap {
        let whose = if yard {
            if hall {
                "The hall's yard"
            } else {
                "Your yard"
            }
        } else {
            "This room"
        };
        return Some(format!("{whose} already holds {cap} pieces."));
    }
    (price > gold).then(|| format!("You need {} more gold.", price - gold))
}

/// `decorBaseSub`.
pub fn decor_base_sub(hidden: bool, dist: Option<f64>) -> String {
    let at = dist.filter(|d| d.is_finite()).map_or(String::new(), |d| format!(" - {} m away", d.round().max(0.0)));
    format!("{}{at}", if hidden { "Taken out" } else { "In the room" })
}

/// `decorDoorLine`: a door and the doorways free (None: still being found).
pub fn decor_door_line(n: Option<i64>) -> String {
    match n {
        None => "hangs in a doorway. Finding the doorways...".into(),
        Some(0) => "hangs in a doorway. This house has none free".into(),
        Some(n) => format!("hangs in a doorway - {n} free here, marked while you place it"),
    }
}

/// `decorRentDueText`.
pub fn decor_rent_due_text(due: i64) -> String {
    if due > 0 {
        format!("Collect rent: {due} gold")
    } else {
        "No rent to collect".into()
    }
}

/// `decorStationWords`: the station chooser's word and the act on it. `name` is `DECOR_STATION_NAMES[kind]`, `fee` its
/// licence (`DECOR_STATION_FEES`, the law's); `current` the station the piece is now (its name), `armed` an unmaking
/// asked once.
pub fn decor_station_words(name: &str, fee: i64, is_current: bool, has_other: bool, armed: bool) -> (String, String) {
    let pick = format!("Station: {} >", name.strip_suffix(" station").unwrap_or(name));
    let gold = format!("{} gold", crate::collections::num(fee));
    let act = if is_current {
        if armed {
            "Press again to destroy it. Nothing is returned".into()
        } else {
            "Unmake station (nothing back)".into()
        }
    } else if has_other {
        format!("Change station - {gold} (no refund)")
    } else {
        format!("Make station - {gold}")
    };
    (pick, act)
}

/// The panel's views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorMode {
    Catalogue,
    Room,
    Own,
    Look,
    Base,
    Rent,
    Paint,
}

/// What the room offers beside the catalogue (the tabs' counts).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DecorTabs {
    pub placed: usize,
    pub own: usize,
    pub base: usize,
    /// Rooms offered for rent, where the house has the rooms door.
    pub rent: Option<usize>,
    /// The painter: Some(true) a caravan's inside ("Paint"), Some(false) a house's outside ("Exterior").
    pub paint: Option<bool>,
    /// A yard (only the catalogue, the yard's pieces and the outside).
    pub yard: bool,
}

/// One row of a view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DecorRow {
    pub name: String,
    /// Under the name (`decorRowSub`, `decorPlacedSub`, `decorBaseSub`, `rentRowSub`, `decorLookText`).
    pub sub: String,
    /// The price said, where the view says one.
    pub price: Option<String>,
    pub fav: bool,
    pub hot: bool,
}

/// The chosen row's side, as the host answers it.
#[derive(Debug, Clone, PartialEq)]
pub enum DecorSide {
    /// Catalogue, Look or Own: why it cannot be placed (None: it can), and whether it chooses its look first.
    Place { why: Option<String>, looks: bool },
    /// A placed piece.
    Placed {
        light: bool,
        storage: bool,
        /// One's own: Take down (back to the pack), else Remove.
        own_item: bool,
        /// It holds things: Remove and Holds things are refused.
        holds: bool,
        /// `useLabel(piece)`: "Who may use: Me".
        use_label: String,
        /// `decorStationWords`: the chooser and the act.
        station: (String, String),
    },
    /// The room's own furniture.
    Base { hidden: bool },
    /// A room to rent: the price chosen now, whether offered (listed or not), the rent held.
    Rent { price: i64, offered: Option<(i64, bool)>, due: i64 },
    /// A part to paint: its look said; changed from what stands.
    Paint { look: String, changed: bool },
}

pub trait DecorState {
    fn tabs(&self) -> DecorTabs;
    fn rows(&self, mode: DecorMode) -> Vec<DecorRow>;
    fn side(&self, mode: DecorMode, row: usize) -> Option<DecorSide>;
    /// The catalogue's size filter said ("Any size", or the size's name).
    fn size_word(&self) -> String {
        "Any size".into()
    }
    /// The filters chosen (a kind each, a size, holding, light, favourites).
    fn filters_chosen(&self) -> usize {
        0
    }
    /// What the empty view says while its rooms or catalogue are read.
    fn empty_line(&self, mode: DecorMode) -> String {
        match mode {
            DecorMode::Catalogue | DecorMode::Look => "Nothing matches.",
            DecorMode::Room => "Nothing placed in this room yet.",
            DecorMode::Own => "Nothing in your pack can stand in a room.",
            DecorMode::Base => DECOR_BASE_EMPTY,
            DecorMode::Rent => DECOR_RENT_ONE_ROOM,
            DecorMode::Paint => "",
        }
        .into()
    }
}

/// A press on the panel's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorAct {
    Place,
    Fav,
    Hot,
    Move,
    Duplicate,
    TurnLeft,
    TurnRight,
    Rename,
    Light,
    Storage,
    Access,
    StationPick,
    Station,
    Remove,
    Base,
    AllOut,
    AllBack,
    RentStep(i32),
    Offer,
    Withdraw,
    Collect,
    PaintStep(i32),
    PaintOwn,
    PaintCommit,
    PaintBack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorRequest {
    None,
    /// The Decorate button: start decorating (the panel opens).
    Start,
    Mode(DecorMode),
    Select(usize),
    /// The catalogue's sort, by `DECOR_SORTS` id index.
    Sort(usize),
    /// The size filter stepped.
    Size(i32),
    Act {
        mode: DecorMode,
        row: usize,
        act: DecorAct,
    },
    /// A bar press (`on.place`, `on.turnLeft` ... ).
    Bar(BarPress),
    /// A hotbar socket.
    Slot(usize),
    Close,
}

/// The tabs as `src/ui/decorPanel.js` lays them.
pub fn decor_tab_list(t: &DecorTabs) -> Vec<(DecorMode, String)> {
    if t.yard {
        let mut v =
            vec![(DecorMode::Catalogue, "Catalog".into()), (DecorMode::Room, format!("In this yard ({})", t.placed))];
        if t.paint.is_some() {
            v.push((DecorMode::Paint, "Exterior".into()));
        }
        return v;
    }
    let mut v = vec![
        (DecorMode::Catalogue, "Catalog".to_string()),
        (DecorMode::Room, format!("In this room ({})", t.placed)),
        (DecorMode::Own, format!("Your things ({})", t.own)),
        (DecorMode::Base, format!("Built in ({})", t.base)),
    ];
    if let Some(n) = t.rent {
        v.push((DecorMode::Rent, format!("Rooms to rent ({n})")));
    }
    if t.paint == Some(true) {
        v.push((DecorMode::Paint, "Paint".into()));
    }
    v
}

#[derive(Debug, Default)]
pub struct DecorPanel {
    pub mode_tab: usize,
    /// The Look view (Your things' furniture choosing its look) stands in for the Own tab.
    pub look: bool,
    pub selected: Option<usize>,
    pub sort: usize,
    page: Page,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Row(usize),
    Act(DecorAct),
    Sort,
    Size,
}

fn act_row(b: &mut Built<Target>, group: &str, acts: Vec<(String, bool, DecorAct)>) {
    if !group.is_empty() {
        b.push(Row::title(group), None);
    }
    // the whole row is the press, its word at the label's width (a cell cuts "Who may use: Me"); refused, it is dim
    for (label, enabled, act) in acts {
        let tone = if enabled { Tone::Plain } else { Tone::Dim };
        b.push(Row { label: format!("> {label}"), tone, ..Row::default() }, enabled.then_some(Target::Act(act)));
    }
}

impl DecorPanel {
    pub fn mode(&self, s: &dyn DecorState) -> DecorMode {
        let tabs = decor_tab_list(&s.tabs());
        let m = tabs.get(self.mode_tab).or(tabs.first()).map_or(DecorMode::Catalogue, |(m, _)| *m);
        if m == DecorMode::Own && self.look {
            DecorMode::Look
        } else {
            m
        }
    }

    fn build(&mut self, s: &dyn DecorState) -> Built<Target> {
        let tabs = decor_tab_list(&s.tabs());
        let mode = self.mode(s);
        // the rail says each view's name (its count would be cut at the rail's width); the content heads with it whole
        let names = tabs.iter().map(|(_, l)| l.split(" (").next().unwrap_or(l).to_string()).collect();
        let head = tabs.get(self.mode_tab).or(tabs.first()).map_or(String::new(), |(_, l)| l.clone());
        let mut b = Built::new("Decorations", names, self.mode_tab);
        b.push(Row::title(head), None);
        let rows = s.rows(mode);
        if self.selected.is_some_and(|i| i >= rows.len()) {
            self.selected = None;
        }
        match mode {
            DecorMode::Catalogue => {
                // the choice is said in the label: a stepper's cell cuts "Most common"
                let sort = DECOR_SORTS[self.sort % DECOR_SORTS.len()].1;
                b.push(Row::plain(format!("Sort: {sort}"), vec![Cell::Step(String::new())]), Some(Target::Sort));
                let size = format!("Size: {}", s.size_word());
                b.push(Row::plain(size, vec![Cell::Step(String::new())]), Some(Target::Size));
                b.push(Row::note(decor_filters_text(s.filters_chosen())), None);
            }
            DecorMode::Look => b.extend(wrap_rows(DECOR_LOOK_LINE, Tone::Note)),
            _ => {}
        }
        if rows.is_empty() {
            b.extend(wrap_rows(&s.empty_line(mode), Tone::Note));
        }
        for (i, r) in rows.iter().enumerate() {
            let selected = self.selected == Some(i);
            let mut label = r.name.clone();
            if r.fav {
                label.insert_str(0, "* ");
            }
            let cells = r.price.iter().map(|p| Cell::Text(p.clone())).collect();
            b.push(Row { label, cells, selected, ..Row::default() }, Some(Target::Row(i)));
            if !r.sub.is_empty() {
                b.push(Row::note(r.sub.clone()), Some(Target::Row(i)));
            }
            if selected {
                if let Some(side) = s.side(mode, i) {
                    self.side(&mut b, mode, r, &side, s.tabs().yard);
                }
            }
        }
        if mode == DecorMode::Base && !rows.is_empty() {
            act_row(
                &mut b,
                "The whole room",
                vec![("Take all out".into(), true, DecorAct::AllOut), ("Put all back".into(), true, DecorAct::AllBack)],
            );
        }
        b
    }

    fn side(&self, b: &mut Built<Target>, mode: DecorMode, r: &DecorRow, side: &DecorSide, yard: bool) {
        match side {
            DecorSide::Place { why, looks } => {
                if let Some(w) = why {
                    b.extend(wrap_rows(w, Tone::Bad));
                }
                let fav = if r.fav { "Remove favourite" } else { "Favourite" };
                let mut acts = vec![(fav.to_string(), true, DecorAct::Fav)];
                if mode == DecorMode::Catalogue {
                    let hot = if r.hot { "Remove from hotbar" } else { "Add to hotbar" };
                    acts.push((hot.into(), true, DecorAct::Hot));
                }
                let place = if mode == DecorMode::Own && *looks { DECOR_LOOK_BUTTON } else { "Place" };
                acts.push((place.into(), why.is_none(), DecorAct::Place));
                act_row(b, "", acts);
            }
            DecorSide::Placed { light, storage, own_item, holds, use_label, station } => {
                let turn = |l: &str, a| (l.to_string(), true, a);
                act_row(
                    b,
                    "Arrange",
                    vec![
                        turn("Move", DecorAct::Move),
                        turn("Duplicate", DecorAct::Duplicate),
                        turn("Turn left", DecorAct::TurnLeft),
                        turn("Turn right", DecorAct::TurnRight),
                        turn("Rename", DecorAct::Rename),
                    ],
                );
                if !yard {
                    let l = if *light { "Light: on" } else { "Light: off" };
                    let st = if *storage { "Holds things: yes" } else { "Holds things: no" };
                    act_row(
                        b,
                        "Light and storage",
                        vec![
                            (l.into(), true, DecorAct::Light),
                            (st.into(), !holds, DecorAct::Storage),
                            (use_label.clone(), true, DecorAct::Access),
                        ],
                    );
                    act_row(
                        b,
                        "Crafting station",
                        vec![
                            (station.0.clone(), true, DecorAct::StationPick),
                            (station.1.clone(), true, DecorAct::Station),
                        ],
                    );
                }
                if *holds {
                    b.extend(wrap_rows(DECOR_HOLDS_LINE, Tone::Bad));
                }
                let rm = if *own_item { "Take down" } else { "Remove" };
                act_row(b, "", vec![(rm.into(), !holds, DecorAct::Remove)]);
            }
            DecorSide::Base { hidden } => {
                let l = if *hidden { "Put back" } else { "Take out" };
                act_row(b, "This piece", vec![(l.into(), true, DecorAct::Base)]);
            }
            DecorSide::Rent { price, offered, due } => {
                b.push(Row::title("Price a day"), None);
                let cells = RENT_PRICE_STEPS
                    .iter()
                    .map(|s| Cell::Button { label: format!("{}{s}", if *s > 0 { "+" } else { "" }), enabled: true })
                    .collect();
                b.push(Row::plain(format!("{price} gold"), cells), None);
                let steps = RENT_PRICE_STEPS.iter().map(|s| Target::Act(DecorAct::RentStep(*s))).collect();
                b.choices = Some((b.view.rows.len() - 1, steps));
                let offer = match offered {
                    Some((p, true)) if p == price => "Offered".to_string(),
                    Some(_) => format!("Offer at {price} gold a day"),
                    None => "Offer to rent".into(),
                };
                let stop = if matches!(offered, Some((_, false))) { "Clear it" } else { "Stop offering" };
                act_row(
                    b,
                    "Offer this room",
                    vec![(offer, true, DecorAct::Offer), (stop.into(), offered.is_some(), DecorAct::Withdraw)],
                );
                act_row(b, "Rent held", vec![(decor_rent_due_text(*due), *due > 0, DecorAct::Collect)]);
            }
            DecorSide::Paint { look, changed } => {
                b.push(
                    Row::plain(look.clone(), vec![Cell::Step("Style".into())]),
                    Some(Target::Act(DecorAct::PaintStep(0))),
                );
                act_row(
                    b,
                    "",
                    vec![
                        ("The town's own".into(), true, DecorAct::PaintOwn),
                        ("Paint it".into(), *changed, DecorAct::PaintCommit),
                        ("Put back".into(), *changed, DecorAct::PaintBack),
                    ],
                );
            }
        }
    }

    pub fn click(&mut self, s: &dyn DecorState, vx: f64, vy: f64) -> DecorRequest {
        let b = self.build(s);
        let mode = self.mode(s);
        let row = self.selected.unwrap_or(0);
        let act = |act| DecorRequest::Act { mode, row, act };
        let (r, cell, dir) = match self.page.hit(&b.view, vx, vy) {
            Some(PageHit::Close) => return DecorRequest::Close,
            Some(PageHit::Tab(i)) => {
                self.mode_tab = i;
                self.look = false;
                self.selected = None;
                self.page.scroll = 0;
                return DecorRequest::Mode(self.mode(s));
            }
            Some(PageHit::Row(r)) => (r, None, 0),
            Some(PageHit::Cell { row, cell, dir }) => (row, Some(cell), dir),
            _ => return DecorRequest::None,
        };
        let target = match (&b.choices, cell) {
            (Some((c, targets)), Some(cell)) if *c == r => targets.get(cell).copied(),
            _ => b.target(r),
        };
        match target {
            Some(Target::Row(i)) => {
                self.selected = Some(i);
                DecorRequest::Select(i)
            }
            Some(Target::Sort) if cell.is_some() => {
                self.sort = (self.sort as i32 + dir).rem_euclid(DECOR_SORTS.len() as i32) as usize;
                DecorRequest::Sort(self.sort)
            }
            Some(Target::Size) if cell.is_some() => DecorRequest::Size(dir),
            Some(Target::Act(DecorAct::PaintStep(_))) if cell.is_some() => act(DecorAct::PaintStep(dir)),
            Some(Target::Act(DecorAct::Place))
                if mode == DecorMode::Own
                    && matches!(s.side(mode, row), Some(DecorSide::Place { looks: true, .. })) =>
            {
                self.look = true;
                act(DecorAct::Place)
            }
            Some(Target::Act(a)) => act(a),
            _ => DecorRequest::None,
        }
    }

    /// Escape leaves the Look view first, then the panel; the arrows scroll.
    pub fn key_down(&mut self, s: &dyn DecorState, code: &str) -> DecorRequest {
        if code == "Escape" {
            if self.look {
                self.look = false;
                return DecorRequest::Mode(DecorMode::Own);
            }
            return DecorRequest::Close;
        }
        let b = self.build(s);
        self.page.key(&b.view, code);
        DecorRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn DecorState, width: f64, height: f64, font: &Font) {
        let b = self.build(s);
        self.page.draw(out, &b.view, width, height, font);
    }
}

// ---- the button, the bar and the hotbar -----------------------------------------------------------------------------

/// The Decorate button at the screen's right edge, virtual pixels.
pub const DECORATE_BUTTON: [f64; 4] = [272.0, 92.0, 46.0, 14.0];

fn strip_button(out: &mut Quads, m: Metrics, font: &Font, r: [f64; 4], label: &str, on: bool) {
    draw_rect(out, m, r[0], r[1], r[2], r[3], if on { SELECTED_BG } else { CELL_BG });
    let l =
        Label { center_in: Some(r[2]), color: if on { TITLE_COLOR } else { DEFAULT_TEXT_COLOR }, ..Label::default() };
    shadow_text(out, font, &fit(font, label, r[2] - 2.0), m, r[0], r[1] + (r[3] - 7.0) / 2.0, l);
}

/// THE BUTTON: drawn only where the player may decorate and no window is up (the host's word).
pub fn draw_decor_button(out: &mut Quads, width: f64, height: f64, font: &Font) {
    let m = native_metrics(width, height);
    strip_button(out, m, font, DECORATE_BUTTON, "Decorate", false);
}

/// A press on the button is its own, never a swing.
pub fn click_decor_button(width: f64, height: f64, px: f64, py: f64) -> DecorRequest {
    let [x, y, w, h] = DECORATE_BUTTON;
    let b = [Button { id: (), x, y, w, h }];
    hit(&b, native_metrics(width, height), px, py).map_or(DecorRequest::None, |_| DecorRequest::Start)
}

/// The bar's presses, the keys' twins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarPress {
    Place,
    TurnLeft,
    TurnRight,
    Raise,
    Lower,
    NudgeLeft,
    NudgeRight,
    NudgeForward,
    NudgeBack,
    Smaller,
    Bigger,
    Grid,
    Preview,
    Catalog,
    Rest,
    Confirm,
    Discard,
    Back,
    Keys,
    /// A finger's Fly up (1) or down (-1), held.
    Fly(i32),
}

/// What the bar shows (`show(info)`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BarInfo {
    pub name: String,
    pub price: Option<i64>,
    /// A move's own price word (free, or what a resize costs or gives back).
    pub price_text: Option<String>,
    pub why: Option<String>,
    pub snap: bool,
    /// False for one of Daggerfall's people: no Smaller, no Bigger.
    pub sized: bool,
    pub preview: bool,
    /// Browsing the hotbar's pieces, nothing in hand.
    pub browse: bool,
    pub draft: bool,
    pub count: Option<(i64, i64)>,
    /// The owner's own home: the rest word ("Sleep").
    pub rest: Option<String>,
}

/// `decorBarKeys`: the legend, a key's name and what presses it.
pub fn decor_bar_keys(touch: bool, sized: bool) -> Vec<(&'static str, &'static str)> {
    if touch {
        return vec![
            ("Fly", "the stick, and hold Fly up or Fly down"),
            ("Look", "drag: the piece stands where you look"),
        ];
    }
    let mut v = vec![
        ("Fly", "walk keys, Jump up, Crouch down, Run faster"),
        ("Look", "mouse"),
        ("Turn", "wheel or Turn Left/Right (Shift for fine turns; turn a picture half round to flip it)"),
        ("Raise/lower", "Float Up/Down"),
        ("Nudge", "Numpad 4, 6, 8 and 2 (Shift or Ctrl for fine steps)"),
    ];
    if sized {
        v.push(("Size", "- and ="));
    }
    v.extend([("Grid", "/"), ("Place", "click or Interact"), ("Back", "right click or Escape")]);
    v
}

/// THE BAR while a piece is being placed: what, its cost, why not, the presses (in the legend's groups) and, asked,
/// the legend. A touch screen's bar stands at the top, clear of the stick.
#[derive(Debug, Default)]
pub struct DecorBar {
    pub touch: bool,
    pub keys_open: bool,
}

const BAR_BTN_W: f64 = 62.0;
const BAR_BTN_H: f64 = 10.0;

impl DecorBar {
    fn presses(&self, i: &BarInfo) -> Vec<(BarPress, String, bool)> {
        use BarPress::*;
        let mut v = Vec::new();
        let p = |b, l: &str, on| (b, l.to_string(), on);
        if !i.browse {
            v.extend([
                p(Place, "Place", false),
                p(TurnLeft, "Turn left", false),
                p(TurnRight, "Turn right", false),
                p(Raise, "Raise", false),
                p(Lower, "Lower", false),
                p(NudgeLeft, "Nudge left", false),
                p(NudgeRight, "Nudge right", false),
                p(NudgeForward, "Nudge away", false),
                p(NudgeBack, "Nudge back", false),
            ]);
            if i.sized {
                v.extend([p(Smaller, "Smaller", false), p(Bigger, "Bigger", false)]);
            }
            v.extend([p(Grid, "Grid", i.snap), p(Preview, "Preview", i.preview)]);
            if self.touch {
                v.extend([p(Fly(1), "Fly up", false), p(Fly(-1), "Fly down", false)]);
            }
        } else {
            v.push(p(Catalog, "Catalogue", false));
            if let Some(r) = &i.rest {
                v.push((Rest, r.clone(), false));
            }
        }
        if i.draft {
            v.extend([p(Confirm, "Confirm", false), p(Discard, "Discard", false)]);
        }
        v.extend([p(Back, "Back", false), p(Keys, DECOR_KEYS_WORD, self.keys_open)]);
        v
    }

    /// The legend's lines, asked: a key's name and what presses it, a long one wrapped.
    fn legend(&self, i: &BarInfo) -> Vec<String> {
        if !self.keys_open {
            return vec![];
        }
        let keys = decor_bar_keys(self.touch, i.sized);
        keys.iter().flat_map(|(n, how)| wrap_rows(&format!("{n}: {how}"), Tone::Plain)).map(|r| r.label).collect()
    }

    fn top(&self, lines: usize, rows: usize) -> f64 {
        let h = 4.0 + lines as f64 * 9.0 + rows as f64 * (BAR_BTN_H + 1.0);
        if self.touch {
            2.0
        } else {
            200.0 - h - 2.0
        }
    }

    fn layout(&self, i: &BarInfo) -> (f64, Vec<Button<BarPress>>, Vec<String>) {
        let tail = i.price_text.clone().unwrap_or_else(|| decor_price_text(i.price));
        let mut lines = vec![if tail.is_empty() { i.name.clone() } else { format!("{} - {tail}", i.name) }];
        if let Some((n, cap)) = i.count {
            lines.push(format!("{n} of {cap}"));
        }
        if let Some(w) = i.why.as_ref().filter(|w| !w.is_empty()) {
            lines.push(w.clone());
        }
        let presses = self.presses(i);
        let per_row = (316.0 / (BAR_BTN_W + 1.0)).floor() as usize; // five a row
        let rows = presses.len().div_ceil(per_row);
        let keys = self.legend(i).len();
        let top = self.top(lines.len() + keys, rows);
        let by = top + 2.0 + lines.len() as f64 * 9.0;
        let buttons = presses
            .iter()
            .enumerate()
            .map(|(k, (id, _, _))| Button {
                id: *id,
                x: 2.0 + (k % per_row) as f64 * (BAR_BTN_W + 1.0),
                y: by + (k / per_row) as f64 * (BAR_BTN_H + 1.0),
                w: BAR_BTN_W,
                h: BAR_BTN_H,
            })
            .collect();
        (top, buttons, lines)
    }

    /// The bar's top on the 320x200 screen, for what stands over it (the hotbar).
    pub fn top_of(&self, i: &BarInfo) -> f64 {
        self.layout(i).0
    }

    pub fn click(&mut self, i: &BarInfo, width: f64, height: f64, px: f64, py: f64) -> DecorRequest {
        let (_, buttons, _) = self.layout(i);
        match hit(&buttons, native_metrics(width, height), px, py) {
            Some(BarPress::Keys) => {
                self.keys_open = !self.keys_open;
                DecorRequest::None
            }
            Some(p) => DecorRequest::Bar(p),
            None => DecorRequest::None,
        }
    }

    pub fn draw(&self, out: &mut Quads, i: &BarInfo, width: f64, height: f64, font: &Font) {
        let m = native_metrics(width, height);
        let (top, buttons, lines) = self.layout(i);
        let presses = self.presses(i);
        let rows_h = buttons.last().map_or(0.0, |b| b.y + b.h) - top;
        let keys = self.legend(i);
        draw_rect(out, m, 0.0, top, 320.0, rows_h + 3.0 + keys.len() as f64 * 9.0, CARD_BG);
        for (k, l) in lines.iter().enumerate() {
            let tone = if k + 1 == lines.len() && i.why.is_some() { Tone::Bad } else { Tone::Plain };
            let lab = Label { color: crate::card::tone_color(tone), ..Label::default() };
            shadow_text(out, font, &fit(font, l, 312.0), m, 4.0, top + 2.0 + k as f64 * 9.0, lab);
        }
        for (b, (_, label, on)) in buttons.iter().zip(&presses) {
            strip_button(out, m, font, [b.x, b.y, b.w, b.h], label, *on);
        }
        let ky = top + rows_h + 2.0;
        for (k, t) in keys.iter().enumerate() {
            shadow_text(out, font, &fit(font, t, 312.0), m, 4.0, ky + k as f64 * 9.0, Label::default());
        }
    }
}

/// One hotbar socket: its picture (the caller's), filled or empty.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HotSlot {
    pub art: Option<dfo_ui::hud::Art>,
    pub filled: bool,
    /// The wheel's slot (`hb-active`).
    pub active: bool,
}

const SLOT: f64 = 18.0;

/// The hotbar's top when nothing stands under it (the screen's foot); over the bar, pass [`DecorBar::top_of`] less
/// [`HOTBAR_H`].
pub const HOTBAR_FOOT: f64 = 200.0 - SLOT - 2.0;
pub const HOTBAR_H: f64 = SLOT + 3.0;

fn slot_rects(count: usize, top: f64) -> Vec<Button<usize>> {
    let x0 = (320.0 - count as f64 * (SLOT + 2.0)) / 2.0;
    (0..count).map(|i| Button { id: i, x: x0 + i as f64 * (SLOT + 2.0), y: top, w: SLOT, h: SLOT }).collect()
}

/// The hotbar's sockets for catalogue pieces, the wheel's one lit; each labelled with its key.
pub fn draw_decor_hotbar(
    out: &mut Quads,
    top: f64,
    cells: &[HotSlot],
    keys: &[&str],
    width: f64,
    height: f64,
    font: &Font,
) {
    let m = native_metrics(width, height);
    for (b, c) in slot_rects(cells.len(), top).iter().zip(cells) {
        draw_rect(out, m, b.x - 1.0, b.y - 1.0, b.w + 2.0, b.h + 2.0, if c.active { TITLE_COLOR } else { BAR_BG });
        draw_rect(out, m, b.x, b.y, b.w, b.h, CARD_BG);
        if let (Some(art), true) = (c.art, c.filled) {
            let k = ((b.w - 2.0) / art.w).min((b.h - 2.0) / art.h);
            let (w, h) = (art.w * k, art.h * k);
            let dst = [b.x + (b.w - w) / 2.0, b.y + (b.h - h) / 2.0, w, h];
            dfo_ui::native::draw_img_crop(out, art, m, [0.0, 0.0, art.w, art.h], dst);
        }
        let key = keys.get(b.id).map_or(((b.id + 1) % 10).to_string(), |k| k.to_string());
        shadow_text(out, font, &key, m, b.x + 1.0, b.y + 1.0, Label::default());
    }
}

pub fn click_decor_hotbar(count: usize, top: f64, width: f64, height: f64, px: f64, py: f64) -> DecorRequest {
    hit(&slot_rects(count, top), native_metrics(width, height), px, py).map_or(DecorRequest::None, DecorRequest::Slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct S;
    impl DecorState for S {
        fn tabs(&self) -> DecorTabs {
            DecorTabs { placed: 1, own: 0, base: 2, ..DecorTabs::default() }
        }
        fn rows(&self, mode: DecorMode) -> Vec<DecorRow> {
            match mode {
                DecorMode::Catalogue => vec![DecorRow {
                    name: "Bed".into(),
                    sub: "Bed - Large".into(),
                    price: Some(decor_price_text(Some(40))),
                    ..DecorRow::default()
                }],
                DecorMode::Room => vec![DecorRow { name: "Chest".into(), ..DecorRow::default() }],
                _ => vec![],
            }
        }
        fn side(&self, mode: DecorMode, _row: usize) -> Option<DecorSide> {
            Some(match mode {
                DecorMode::Room => DecorSide::Placed {
                    light: false,
                    storage: true,
                    own_item: false,
                    holds: true,
                    use_label: "Who may use: Me".into(),
                    station: decor_station_words("Alchemy station", 1500, false, false, false),
                },
                _ => DecorSide::Place { why: decor_why_not(Some(40), true, 10, 0, 50, false, false), looks: false },
            })
        }
    }

    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;
    fn y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }

    #[test]
    fn words() {
        assert_eq!(decor_why_not(Some(40), true, 10, 0, 50, false, false).unwrap(), "You need 30 more gold.");
        assert_eq!(
            decor_why_not(Some(1), true, 10, 50, 50, true, true).unwrap(),
            "The hall's yard already holds 50 pieces."
        );
        assert_eq!(decor_why_not(None, false, 0, 0, 1, false, false).unwrap(), "Its size is still being read.");
        assert_eq!(decor_base_sub(true, Some(3.6)), "Taken out - 4 m away");
        assert_eq!(
            decor_station_words("Alchemy station", 1500, false, true, false).1,
            "Change station - 1,500 gold (no refund)"
        );
        assert_eq!(decor_station_words("Alchemy station", 1500, true, false, true).0, "Station: Alchemy >");
        let tabs = decor_tab_list(&S.tabs());
        assert_eq!(tabs[3].1, "Built in (2)");
    }

    #[test]
    fn select_then_place_refused_then_remove_refused() {
        let mut p = DecorPanel::default();
        let row_of = |b: &Built<Target>, t: Target| b.targets.iter().position(|x| *x == Some(t)).unwrap();
        // the head, Sort, Size, Filters, Bed, its sub
        let b = p.build(&S);
        assert_eq!(b.view.rows[0].label, "Catalog");
        assert_eq!(p.click(&S, CONTENT[0] + 10.0, y(row_of(&b, Target::Row(0)))), DecorRequest::Select(0));
        let b = p.build(&S);
        let place = b.view.rows.iter().position(|r| r.label == "> Place").unwrap();
        assert_eq!((b.view.rows[place].tone, b.target(place)), (Tone::Dim, None)); // 30 gold short: refused
        let fav = row_of(&b, Target::Act(DecorAct::Fav));
        assert_eq!(
            p.click(&S, CONTENT[0] + 10.0, y(fav)),
            DecorRequest::Act { mode: DecorMode::Catalogue, row: 0, act: DecorAct::Fav }
        );
        let sort = row_of(&b, Target::Sort);
        assert_eq!(p.click(&S, CONTENT[0] + 10.0, y(sort)), DecorRequest::None); // the label of Sort answers nothing
        assert_eq!(p.click(&S, RIGHT, y(sort)), DecorRequest::Sort(1));
        // the room view: the chest holds things, so Remove is refused; Light answers
        p.mode_tab = 1;
        p.selected = Some(0);
        let b = p.build(&S);
        assert!(b.view.rows.iter().any(|r| r.label == "> Remove" && r.tone == Tone::Dim));
        let light = row_of(&b, Target::Act(DecorAct::Light));
        assert_eq!(
            p.click(&S, CONTENT[0] + 10.0, y(light)),
            DecorRequest::Act { mode: DecorMode::Room, row: 0, act: DecorAct::Light }
        );
        assert_eq!(b.view.tabs[1], "In this room");
        assert_eq!(b.view.rows[0].label, "In this room (1)");
    }

    #[test]
    fn the_bar_and_the_slots() {
        let mut bar = DecorBar::default();
        let info = BarInfo { name: "Bed".into(), price: Some(40), sized: true, ..BarInfo::default() };
        let (_, buttons, lines) = bar.layout(&info);
        assert_eq!(lines[0], "Bed - 40 gold");
        assert_eq!(buttons.len(), 15);
        // 640x400: scale 2, no letterbox
        let b = buttons[1];
        assert_eq!(
            bar.click(&info, 640.0, 400.0, (b.x + 1.0) * 2.0, (b.y + 1.0) * 2.0),
            DecorRequest::Bar(BarPress::TurnLeft)
        );
        let k = buttons.last().unwrap();
        bar.click(&info, 640.0, 400.0, (k.x + 1.0) * 2.0, (k.y + 1.0) * 2.0);
        assert!(bar.keys_open);
        let s = slot_rects(10, HOTBAR_FOOT)[9];
        assert_eq!(
            click_decor_hotbar(10, HOTBAR_FOOT, 640.0, 400.0, (s.x + 1.0) * 2.0, (s.y + 1.0) * 2.0),
            DecorRequest::Slot(9)
        );
        assert_eq!(click_decor_button(640.0, 400.0, 600.0, 200.0), DecorRequest::Start);
    }
}
