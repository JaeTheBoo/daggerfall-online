//! The King's Gambit's panel at the tavern table, ported from the drawing half of `src/ui/gambitTableHud.js`
//! (`createGambitTableHud`) and the card tables' chrome (`src/ui/card/cardPanelKit.js`): the header band and its fold,
//! the battle's chips with the action pips, the setup (the regulars with their tier steps, the stakes, the crowns),
//! the army (the unit shown large, the roster grid, the army's rows), the battle's information box and the armies'
//! fold, the result, the season board, the guide and the words, the line, the presses and the log.
//!
//! The panel paints a [`GambitModel`] and answers presses as [`GambitPress`]. The model's builder (`gambitHudModel`,
//! with `infoBox`, `rangeCells`, `stakePicks` and `gridOrder`) reads the King's Gambit law and the words book: that
//! half is the rules crate's. Card and King pictures come from the host's painter ([`Faces`]); without one a card
//! stands as a plain plate, as the JS's does when it cannot paint.

use dfo_intent::UiAsk;
use dfo_ui::TexId;
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Item, Sheet, View};
use dfo_ui_enhanced::tones::c;

use crate::flow::{button_w, ellipsis, shift, Flow};

/// `KG_COLS`, `KG_ROWS` (src/net/kingsGambit.js): the board's size.
pub const KG_COLS: i32 = 15;
pub const KG_ROWS: i32 = 13;
/// MEASURE: a grid tile's picture, the unit shown large, a crown's King, CSS px tall.
pub const GAMBIT_TILE_H: f64 = 64.0;
pub const GAMBIT_UNIT_H: f64 = 132.0;
pub const GAMBIT_CROWN_H: f64 = 84.0;
/// `ILIAC_CARD_ASPECT`: a card's width over its height.
pub const CARD_ASPECT: f64 = 0.7;

fn card_w(h: f64) -> f64 {
    (h * CARD_ASPECT).round()
}

/// `tierStep`: a tier's place on its four-step mark.
pub fn tier_step(key: &str) -> u32 {
    ["amateur", "seasoned", "veteran", "grandmaster"].iter().position(|k| *k == key).map_or(1, |i| i as u32 + 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Setup,
    Army,
    Battle,
    Over,
}

/// The line's tone (`msg warn | wait | turn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Plain,
    Warn,
    Wait,
    Turn,
}

/// A press's kind (`data-kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Plain,
    Primary,
    Quiet,
    Warn,
}

/// One of the presses' row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Act {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub kind: Kind,
    /// Said on a press while it is refused.
    pub why: Option<String>,
    /// The second press's ring.
    pub armed: bool,
    /// Shown on the phone's battle strip.
    pub strip: bool,
    /// The phone's alone (hidden on a desktop).
    pub phone: bool,
}

/// A fold's head, open state and its paragraphs (`{head, body}` or `{term, meaning}`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fold {
    pub open: bool,
    pub head: String,
    pub paras: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Regular {
    pub i: usize,
    pub name: String,
    /// The tier's four-step mark (1..=4) and its word.
    pub step: u32,
    pub tier: String,
    pub chosen: bool,
    pub fields: String,
    pub least: String,
    pub blurb: String,
    pub night: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stake {
    /// The pick (a multiple, or the online stake's number).
    pub m: u32,
    pub label: String,
    pub enabled: bool,
    pub chosen: bool,
    pub why: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Crown {
    pub key: String,
    pub i: usize,
    pub name: String,
    pub chosen: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Setup {
    pub head_regulars: String,
    pub head_stake: String,
    pub head_crown: String,
    /// Online: the section's head and the seats' lines (`mine` lit).
    pub online: Option<(String, Vec<(String, bool)>)>,
    pub regulars: Vec<Regular>,
    pub stakes: Option<Vec<Stake>>,
    pub stake_line: Option<String>,
    pub crowns: Vec<Crown>,
    pub king_line: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitShown {
    pub card: Option<String>,
    pub name: String,
    pub line: String,
    pub cost: String,
    pub said: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitTile {
    pub id: u32,
    pub card: Option<String>,
    pub name: String,
    /// The last chip is the cost.
    pub chips: Vec<String>,
    pub dim: bool,
    pub chosen: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArmyRow {
    pub at: usize,
    pub name: String,
    pub cost: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Army {
    pub head_unit: String,
    pub head_grid: String,
    pub head_army: String,
    /// Online on the red table: the stakes' head, picks and line.
    pub stakes: Option<(String, Vec<Stake>, Option<String>)>,
    pub chips: Vec<String>,
    pub unit: Option<UnitShown>,
    pub grid: Vec<UnitTile>,
    pub rows: Vec<ArmyRow>,
    pub king_line: String,
    pub remove: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chip {
    pub text: String,
    /// The actions' pips: lit of all.
    pub pips: Option<(u32, u32)>,
    /// More's sheet's, not the phone's strip.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Info {
    pub card: Option<String>,
    pub crown: Option<String>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PieceRow {
    pub id: u32,
    pub name: String,
    pub hp: i64,
    pub max: i64,
    pub health: String,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Battle {
    pub chips: Vec<Chip>,
    pub info: Option<Info>,
    pub armies: Fold,
    /// Both sides' pieces, the player's first.
    pub sides: [Vec<PieceRow>; 2],
    /// For the board scene (not drawn by the panel): the lit cells, the foes in reach, the range outline.
    pub lit: Vec<(i32, i32)>,
    pub targets: Vec<u32>,
    pub range: Vec<(i32, i32)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResultBox {
    pub head: String,
    /// `won`, `lost` or neither.
    pub won: Option<bool>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    pub head: String,
    pub rows: Vec<(String, bool)>,
    pub lines: Vec<String>,
}

/// `gambitHudModel`'s answer, as the panel reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GambitModel {
    pub phase: Phase,
    pub what: String,
    pub title: String,
    pub message: String,
    pub tone: Tone,
    pub guide: Fold,
    pub words: Fold,
    pub setup: Option<Setup>,
    pub army: Option<Army>,
    pub battle: Option<Battle>,
    pub result: Option<ResultBox>,
    pub board: Option<Board>,
    pub actions: Vec<Act>,
    pub log: Vec<String>,
    pub more: bool,
}

/// `onPress(id, value)`.
#[derive(Debug, Clone, PartialEq)]
pub enum GambitPress {
    /// A press of the row by its id (next, start, end, forfeit, stand ...).
    Act(String),
    Regular(usize),
    Stake(u32),
    Crown(usize),
    Unit(u32),
    Remove(usize),
    Piece(u32),
    /// The guide, words or armies fold, to open (true) or close.
    Fold(String, bool),
    /// A refused press: its reason, for the line.
    Say(String),
    /// The header's fold (the panel's own state).
    Collapse,
}

impl GambitPress {
    /// The press as the table's session reads it; `None` for the panel's own (the header fold and a refusal said).
    pub fn ask(&self) -> Option<UiAsk> {
        let (verb, arg) = match self {
            GambitPress::Act(id) => (id.clone(), None),
            GambitPress::Regular(i) => ("regular".into(), Some(i.to_string())),
            GambitPress::Stake(m) => ("stake".into(), Some(m.to_string())),
            GambitPress::Crown(i) => ("crown".into(), Some(i.to_string())),
            GambitPress::Unit(id) => ("unit".into(), Some(id.to_string())),
            GambitPress::Remove(at) => ("remove".into(), Some(at.to_string())),
            GambitPress::Piece(id) => ("piece".into(), Some(id.to_string())),
            GambitPress::Fold(id, open) => (id.clone(), Some(open.to_string())),
            GambitPress::Say(_) | GambitPress::Collapse => return None,
        };
        Some(UiAsk { screen: "gambit".into(), verb, args: arg.into_iter().collect() })
    }
}

/// A card's or a King's picture at a CSS height, from the host's painter.
pub trait Faces {
    fn card(&self, card: &str, h: f64) -> Option<TexId>;
    fn king(&self, crown: &str, h: f64) -> Option<TexId>;
}

/// No painter: every picture is a plate.
pub struct NoFaces;
impl Faces for NoFaces {
    fn card(&self, _: &str, _: f64) -> Option<TexId> {
        None
    }
    fn king(&self, _: &str, _: f64) -> Option<TexId> {
        None
    }
}

/// The board's own keys (`gambitBoardKey`): an arrow (the cursor's step), press, or cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardKey {
    Left,
    Right,
    Up,
    Down,
    Press,
    Cancel,
}

/// `gambitBoardKey`: the arrows and the d-pad step, Enter, Space and the pad's A press, Escape and the pad's B cancel.
pub fn gambit_board_key(code: &str) -> Option<BoardKey> {
    Some(match code {
        "ArrowLeft" | "JoystickAxis6Button1" => BoardKey::Left,
        "ArrowRight" | "JoystickAxis6Button0" => BoardKey::Right,
        "ArrowUp" | "JoystickAxis7Button0" => BoardKey::Up,
        "ArrowDown" | "JoystickAxis7Button1" => BoardKey::Down,
        "Enter" | "NumpadEnter" | "Space" | "JoystickButton0" => BoardKey::Press,
        "Escape" | "JoystickButton1" => BoardKey::Cancel,
        _ => return None,
    })
}

/// `boardCursorStep`: the cell an arrow moves the cursor to; the board's edges hold it.
pub fn board_cursor_step((c, r): (i32, i32), key: BoardKey) -> (i32, i32) {
    let (dc, dr) = match key {
        BoardKey::Left => (-1, 0),
        BoardKey::Right => (1, 0),
        BoardKey::Up => (0, -1),
        BoardKey::Down => (0, 1),
        _ => return (c, r),
    };
    ((c + dc).clamp(0, KG_COLS - 1), (r + dr).clamp(0, KG_ROWS - 1))
}

// The chrome's colours (src/ui/card/cardPanelKit.js CHROME_CSS and the panel's sheet).
const WORD: &str = "#e9e4d9";
const DIM: &str = "#b9ab93";
const CP_WORD: &str = "#d8cfae";
const TITLE: &str = "#efe0b8";
const BRASS_HI: &str = "#f3cf86";
const RED: &str = "#ff9a8a";

fn ink(css: &str) -> dfo_ui_enhanced::kit::Ink {
    dfo_ui_enhanced::kit::Ink { color: c(css), shadow: None, outline: false }
}

/// The panel and its own state: the header's fold and the body's scroll.
#[derive(Debug, Clone, Default)]
pub struct GambitPanel {
    pub collapsed: bool,
    /// The body's scroll when the panel stands taller than the window allows (`max-height: calc(100vh - 36px)`).
    pub scroll: f64,
}

/// The phone's layout (`max-width: 480px` or `max-height: 480px`).
fn phone(v: &View) -> bool {
    v.w <= 480.0 || v.h <= 480.0
}

impl GambitPanel {
    /// The panel's box on a window: a column at the right on a wide screen (560px, 16px in), else centred 18px above
    /// the foot, at most 760px wide; the phone's sheet fills the width at the foot.
    pub fn frame(&self, v: &View) -> (f64, f64) {
        if phone(v) {
            (0.0, v.w)
        } else if v.w >= 1100.0 {
            (v.w - 16.0 - 560.0, 560.0)
        } else {
            let w = 760f64.min(v.w - 32.0);
            (((v.w - w) / 2.0).round(), w)
        }
    }

    /// Builds the panel for `m`.
    pub fn sheet(&self, v: &View, m: &GambitModel, faces: &dyn Faces) -> Sheet<GambitPress> {
        let (x, w) = self.frame(v);
        let strip = phone(v) && m.phase == Phase::Battle && !m.more;
        let mut s = Sheet::new();
        let h = self.lay(&mut s, v, m, faces, w, strip);
        let max_h = if phone(v) { (v.h * if strip { 0.25 } else { 0.7 }).min(v.h - 36.0) } else { v.h - 36.0 };
        let shown = h.min(max_h);
        let bottom = if phone(v) { 0.0 } else { 18.0 };
        let y = v.h - bottom - shown;
        let mut out = Sheet::new();
        out.boxed(Rect::new(x, y, w, shown), Role::Window, Look::REST);
        out.clip(Rect::new(x, y, w, shown));
        let scroll = self.scroll.clamp(0.0, (h - shown).max(0.0));
        out.extend(shift(s, x, y - scroll));
        out.unclip();
        out
    }

    /// Lays the panel out from (0, 0) at width `w`; answers its height.
    fn lay(
        &self,
        s: &mut Sheet<GambitPress>,
        v: &View,
        m: &GambitModel,
        faces: &dyn Faces,
        w: f64,
        strip: bool,
    ) -> f64 {
        let pad = if phone(v) { 16.0 } else { 12.0 };
        let mut f = Flow::new(s, v, pad + 2.0, w - 2.0 * pad - 4.0, 2.0);
        // the header band: the title, and the fold (hidden on the phone's strip)
        if !strip {
            let band = Rect::new(2.0, 2.0, w - 4.0, 7.0 + 24.0 + 6.0 + 2.0);
            f.sheet.boxed(band, Role::Header, Look::REST);
            let title = ellipsis(v, Face::Body, &m.title.to_uppercase(), f.w - 32.0);
            f.sheet.text(f.x, 2.0 + 7.0 + 4.0, title, Face::Body, ink(TITLE), Align::Left);
            let fold = Rect::new(f.x + f.w - 24.0, 9.0, 24.0, 24.0);
            f.sheet.button(
                v,
                fold,
                if self.collapsed { "+" } else { "-" },
                Role::Button,
                Look::REST,
                GambitPress::Collapse,
            );
            f.y = band.bottom() + 8.0;
        } else {
            f.y += 8.0;
        }
        if let Some(b) = &m.battle {
            let chips: Vec<&Chip> = b.chips.iter().filter(|c| !(strip && c.more)).collect();
            let sizes: Vec<(f64, f64)> = chips
                .iter()
                .map(|c| {
                    let pips = c.pips.map_or(0.0, |(_, of)| of as f64 * 12.0 + 4.0);
                    (v.measure.width(Face::Small, &c.text) + pips + 14.0, 18.0)
                })
                .collect();
            f.wrap_row(&sizes, (6.0, 4.0), |sh, r, i| {
                sh.boxed(r, Role::Chip, Look::REST);
                let mut tx = r.x + 7.0;
                if let Some((lit, of)) = chips[i].pips {
                    for k in 0..of {
                        let p = Rect::new(tx + 1.0, r.y + 5.0, 8.0, 8.0);
                        sh.fill(p.grow(1.0), c("#050608"));
                        sh.fill(p, if k < lit { c(BRASS_HI) } else { c("rgba(4,5,7,0.8)") });
                        tx += 12.0;
                    }
                    tx += 4.0;
                }
                sh.text(tx, r.y + 2.0, chips[i].text.clone(), Face::Small, ink(WORD), Align::Left);
            });
            f.gap(6.0);
        }
        if !strip && !self.collapsed {
            self.body(&mut f, v, m, faces);
        }
        // the line
        f.gap(6.0);
        let (bar, word, ground) = match m.tone {
            Tone::Warn => (Some("#b83a2e"), "#ffc4bb", Some("rgba(120,30,20,0.3)")),
            Tone::Wait => (Some("#7a5424"), CP_WORD, None),
            Tone::Turn => (Some(BRASS_HI), BRASS_HI, Some("rgba(243,207,134,0.13)")),
            Tone::Plain => (None, "#efe8d6", None),
        };
        let top = f.y;
        let lines = v.measure.wrap(Face::Body, &m.message, f.w - 11.0);
        let lh = (14.0f64 * 1.35).round();
        let msg_h = lines.len() as f64 * lh + 6.0;
        if let Some(g) = ground {
            f.sheet.fill(Rect::new(f.x, top, f.w, msg_h), c(g));
        }
        if let Some(b) = bar {
            f.sheet.fill(Rect::new(f.x, top, 3.0, msg_h), c(b));
        }
        for (i, l) in lines.iter().enumerate() {
            f.sheet.text(f.x + 11.0, top + 3.0 + i as f64 * lh, l.clone(), Face::Body, ink(word), Align::Left);
        }
        f.y = top + msg_h;
        // the presses: quiet and warn stand apart at the row's end (`margin-left: auto`)
        f.gap(8.0);
        let acts: Vec<&Act> = m.actions.iter().filter(|a| (phone(v) || !a.phone) && (!strip || a.strip)).collect();
        let sizes: Vec<(f64, f64)> = acts
            .iter()
            .map(|a| (button_w(v, Face::Small, &a.label, 10.0), if phone(v) { 44.0 } else { 26.0 }))
            .collect();
        let (x0, wrow) = (f.x, f.w);
        let mut rects = Vec::new();
        f.wrap_row(&sizes, (6.0, 6.0), |_, r, _| rects.push(r));
        // push the first quiet or warn press, and those after it on its line, to the line's right end
        if let Some(k) = acts.iter().position(|a| matches!(a.kind, Kind::Quiet | Kind::Warn)) {
            let line_y = rects[k].y;
            let last = (k..rects.len()).take_while(|&j| rects[j].y == line_y).last().unwrap_or(k);
            let dx = x0 + wrow - rects[last].right();
            for r in rects.iter_mut().take(last + 1).skip(k) {
                *r = r.shift(dx.max(0.0), 0.0);
            }
        }
        for (a, r) in acts.iter().zip(&rects) {
            let role = match a.kind {
                Kind::Primary => Role::Primary,
                Kind::Warn => Role::Warn,
                _ => Role::Button,
            };
            let look = Look { disabled: !a.enabled, ..v.look_at(*r) };
            f.sheet.boxed(*r, role, look);
            if a.armed {
                f.sheet.boxed(r.grow(3.0), Role::Rule, Look::REST);
                for e in [
                    Rect::new(r.x - 3.0, r.y - 3.0, r.w + 6.0, 2.0),
                    Rect::new(r.x - 3.0, r.bottom() + 1.0, r.w + 6.0, 2.0),
                    Rect::new(r.x - 3.0, r.y - 3.0, 2.0, r.h + 6.0),
                    Rect::new(r.right() + 1.0, r.y - 3.0, 2.0, r.h + 6.0),
                ] {
                    f.sheet.fill(e, c("#e0584a"));
                }
            }
            let word = if !a.enabled {
                DIM
            } else if a.kind == Kind::Primary {
                "#fff2cc"
            } else {
                "#efe8d6"
            };
            f.sheet.label(v, *r, &a.label, Face::Small, ink(word));
            let press =
                if a.enabled { Some(GambitPress::Act(a.id.clone())) } else { a.why.clone().map(GambitPress::Say) };
            if let Some(p) = press {
                f.sheet.hit(*r, p);
            }
        }
        // the log: four 16px lines under its rule, scrolled to the newest
        if !m.log.is_empty() && !strip && !self.collapsed {
            f.gap(8.0);
            f.sheet.fill(Rect::new(f.x, f.y, f.w, 2.0), c("rgba(125,116,96,0.55)"));
            f.y += 2.0 + 4.0;
            let shown = m.log.len().min(4);
            for l in &m.log[m.log.len() - shown..] {
                f.line(l, Face::Small, ink(DIM), 16.0);
            }
        }
        f.y + 10.0 + 2.0
    }

    fn body(&self, f: &mut Flow<'_, '_, GambitPress>, v: &View, m: &GambitModel, faces: &dyn Faces) {
        f.para(&m.what, Face::Body, ink(CP_WORD), 23.0, 0.0);
        f.gap(8.0);
        let sec_pad = [6.0, 8.0, 8.0];
        let head = |f: &mut Flow<'_, '_, GambitPress>, text: &str| {
            f.line(&text.to_uppercase(), Face::Body, ink(TITLE), 19.0);
            f.sheet.fill(Rect::new(f.x, f.y + 4.0, f.w, 2.0), c("rgba(125,116,96,0.55)"));
            f.y += 4.0 + 2.0 + 6.0;
        };
        if let Some(st) = &m.setup {
            let h = st.online.as_ref().map_or(st.head_regulars.as_str(), |o| o.0.as_str()).to_string();
            f.section(Role::Panel, sec_pad, |f| {
                head(f, &h);
                if let Some((_, seats)) = &st.online {
                    for (line, mine) in seats {
                        let top = f.y;
                        f.sheet.fill(Rect::new(f.x, top, 2.0, 27.0), c(if *mine { BRASS_HI } else { DIM }));
                        let (x0, w0) = (f.x, f.w);
                        f.x += 10.0;
                        f.w -= 10.0;
                        f.gap(4.0);
                        f.para(line, Face::Body, ink(if *mine { TITLE } else { WORD }), 19.0, 0.0);
                        f.gap(4.0);
                        f.x = x0;
                        f.w = w0;
                        f.gap(6.0);
                    }
                }
                for (n, r) in st.regulars.iter().enumerate() {
                    if n > 0 {
                        f.gap(6.0);
                    }
                    let top = f.y;
                    let at = f.sheet.items.len();
                    let chip_w = 7.0 + 4.0 * 8.0 + 4.0 + v.measure.width(Face::Small, &r.tier) + 7.0;
                    let (x0, w0) = (f.x, f.w);
                    f.x = x0 + 10.0 + chip_w + 10.0;
                    f.w = w0 - 20.0 - chip_w - 10.0;
                    f.y = top + 8.0;
                    f.line(&r.name, Face::Body, ink(TITLE), 23.0);
                    f.para(&r.fields, Face::Body, ink(WORD), 23.0, 0.0);
                    f.para(&r.least, Face::Body, ink(WORD), 23.0, 0.0);
                    f.para(&r.blurb, Face::Body, ink(DIM), 23.0, 0.0);
                    f.para(&r.night, Face::Body, ink(WORD), 23.0, 0.0);
                    f.x = x0;
                    f.w = w0;
                    let row = Rect::new(f.x, top, f.w, (f.y + 8.0 - top).max(44.0));
                    // `.dfgambit-regular`: a 2px box, its chosen one lit in bone with the list row's brass mark
                    f.sheet.items.insert(at, Item::Box { r: row, role: Role::Panel, look: Look::REST });
                    if r.chosen {
                        f.sheet.items.insert(at + 1, Item::Box { r: row, role: Role::ListRow, look: Look::on(true) });
                        for e in [
                            Rect::new(row.x, row.y, row.w, 2.0),
                            Rect::new(row.x, row.bottom() - 2.0, row.w, 2.0),
                            Rect::new(row.right() - 2.0, row.y, 2.0, row.h),
                        ] {
                            f.sheet.items.insert(at + 2, Item::Fill { r: e, color: c(WORD) });
                        }
                    }
                    let chip = Rect::new(f.x + 10.0, top + 8.0, chip_w, 18.0);
                    f.sheet.boxed(chip, Role::Chip, Look::REST);
                    for k in 1..=4u32 {
                        let p = Rect::new(chip.x + 7.0 + (k - 1) as f64 * 8.0, chip.y + 4.0, 6.0, 10.0);
                        f.sheet.fill(p.grow(1.0), c("#050608"));
                        if k <= r.step {
                            f.sheet.fill(p, c("#c9a24a"));
                        } else {
                            // `inset 0 0 0 1px #7a5424` over the dark ground
                            f.sheet.fill(p, c("#7a5424"));
                            f.sheet.fill(p.inset(1.0), c("rgba(4,5,7,0.8)"));
                        }
                    }
                    f.sheet.text(
                        chip.x + 7.0 + 36.0,
                        chip.y + 2.0,
                        r.tier.clone(),
                        Face::Small,
                        ink(WORD),
                        Align::Left,
                    );
                    f.sheet.hit(row, GambitPress::Regular(r.i));
                    f.y = row.bottom();
                }
            });
            if let Some(stakes) = &st.stakes {
                f.gap(8.0);
                f.section(Role::Panel, sec_pad, |f| {
                    head(f, &st.head_stake);
                    stake_tiles(f, v, stakes);
                    if let Some(l) = &st.stake_line {
                        p_lines(f, std::slice::from_ref(l));
                    }
                });
            }
            f.gap(8.0);
            f.section(Role::Panel, sec_pad, |f| {
                head(f, &st.head_crown);
                let sizes: Vec<(f64, f64)> = st
                    .crowns
                    .iter()
                    .map(|k| ((v.measure.width(Face::Body, &k.name) + 24.0).max(96.0), GAMBIT_CROWN_H + 32.0))
                    .collect();
                f.wrap_row(&sizes, (8.0, 8.0), |sh, r, i| {
                    let k = &st.crowns[i];
                    sh.boxed(r, Role::Tile, Look { on: k.chosen, ..v.look_at(r) });
                    let cr = Rect::new(
                        r.x + (r.w - card_w(GAMBIT_CROWN_H)) / 2.0,
                        r.y + 6.0,
                        card_w(GAMBIT_CROWN_H),
                        GAMBIT_CROWN_H,
                    );
                    picture(sh, cr, faces.king(&k.key, GAMBIT_CROWN_H));
                    sh.text(r.x + r.w / 2.0, cr.bottom() + 4.0, k.name.clone(), Face::Body, ink(WORD), Align::Centre);
                    sh.hit(r, GambitPress::Crown(k.i));
                });
                p_lines(f, std::slice::from_ref(&st.king_line));
            });
        }
        if let Some(a) = &m.army {
            if let Some((h, picks, line)) = &a.stakes {
                f.section(Role::Panel, sec_pad, |f| {
                    head(f, h);
                    stake_tiles(f, v, picks);
                    if let Some(l) = line {
                        p_lines(f, std::slice::from_ref(l));
                    }
                });
                f.gap(8.0);
            }
            chip_row(f, v, &a.chips);
            if let Some(u) = &a.unit {
                f.section(Role::Panel, sec_pad, |f| {
                    head(f, &a.head_unit);
                    let top = f.y;
                    let cw = card_w(GAMBIT_UNIT_H);
                    let pic = Rect::new(f.x + 8.0, top + 8.0, cw, GAMBIT_UNIT_H);
                    picture(f.sheet, pic, u.card.as_deref().and_then(|k| faces.card(k, GAMBIT_UNIT_H)));
                    let (x0, w0) = (f.x, f.w);
                    f.x = pic.right() + 12.0;
                    f.w = w0 - cw - 12.0 - 16.0;
                    f.y = top + 8.0;
                    f.line(&u.name, Face::Body, ink(TITLE), 23.0);
                    f.para(&u.line, Face::Body, ink(WORD), 23.0, 0.0);
                    f.para(&u.cost, Face::Body, ink(WORD), 23.0, 0.0);
                    if let Some(said) = &u.said {
                        f.para(said, Face::Body, ink(WORD), 23.0, 0.0);
                    }
                    f.x = x0;
                    f.w = w0;
                    let bottom = f.y.max(pic.bottom()) + 8.0;
                    f.sheet.boxed(Rect::new(f.x, top, f.w, bottom - top), Role::Well, Look::REST);
                    f.y = bottom;
                });
                f.gap(8.0);
            }
            f.section(Role::Panel, sec_pad, |f| {
                head(f, &a.head_grid);
                // repeat(auto-fill, minmax(104px, 1fr)); the phone's three columns
                let cols = if phone(v) { 3.0 } else { ((f.w + 8.0) / (104.0 + 8.0)).floor().max(1.0) };
                let cw = ((f.w - (cols - 1.0) * 8.0) / cols).floor();
                let tile_h = 6.0 + GAMBIT_TILE_H + 3.0 + 34.0 + 3.0 + 18.0 + 6.0;
                let sizes = vec![(cw, tile_h); a.grid.len()];
                f.wrap_row(&sizes, (8.0, 8.0), |sh, r, i| {
                    let u = &a.grid[i];
                    sh.boxed(r, Role::Tile, Look { on: u.chosen, ..v.look_at(r) });
                    let pic = Rect::new(
                        r.x + (r.w - card_w(GAMBIT_TILE_H)) / 2.0,
                        r.y + 6.0,
                        card_w(GAMBIT_TILE_H),
                        GAMBIT_TILE_H,
                    );
                    picture(sh, pic, u.card.as_deref().and_then(|k| faces.card(k, GAMBIT_TILE_H)));
                    let mut ty = pic.bottom() + 3.0;
                    for l in v.measure.wrap(Face::Small, &u.name, r.w - 8.0).iter().take(2) {
                        sh.text(
                            r.x + r.w / 2.0,
                            ty,
                            l.clone(),
                            Face::Small,
                            ink(if u.dim { DIM } else { WORD }),
                            Align::Centre,
                        );
                        ty += 17.0;
                    }
                    let cy = r.bottom() - 6.0 - 18.0;
                    let ws: Vec<f64> = u.chips.iter().map(|w| v.measure.width(Face::Small, w) + 14.0).collect();
                    let mut cx =
                        r.x + (r.w - dfo_js::sum(ws.iter().copied()) - 6.0 * ws.len().saturating_sub(1) as f64) / 2.0;
                    for (k, (w, cwid)) in u.chips.iter().zip(&ws).enumerate() {
                        let cr = Rect::new(cx, cy, *cwid, 18.0);
                        sh.boxed(cr, Role::Chip, Look::REST);
                        let dim = u.dim && k + 1 == u.chips.len();
                        sh.text(
                            cr.x + 7.0,
                            cy + 2.0,
                            w.clone(),
                            Face::Small,
                            ink(if dim { DIM } else { WORD }),
                            Align::Left,
                        );
                        cx += cwid + 6.0;
                    }
                    sh.hit(r, GambitPress::Unit(u.id));
                });
            });
            f.gap(8.0);
            f.section(Role::Panel, sec_pad, |f| {
                head(f, &a.head_army);
                for r in &a.rows {
                    let row = Rect::new(f.x, f.y, f.w, 44.0);
                    f.sheet.boxed(row, Role::ListRow, Look::REST);
                    let bw = button_w(v, Face::Small, &a.remove, 10.0);
                    let b = Rect::new(row.right() - 8.0 - bw, row.y + 9.0, bw, 26.0);
                    let cost_w = v.measure.width(Face::Body, &r.cost);
                    let name = ellipsis(v, Face::Body, &r.name, row.w - 16.0 - bw - cost_w - 16.0);
                    f.sheet.text(row.x + 8.0, row.y + 13.0, name, Face::Body, ink(WORD), Align::Left);
                    f.sheet.text(b.x - 8.0, row.y + 13.0, r.cost.clone(), Face::Body, ink(DIM), Align::Right);
                    f.sheet.button(v, b, &a.remove, Role::Button, Look::REST, GambitPress::Remove(r.at));
                    f.y = row.bottom() + 6.0;
                }
                p_lines(f, std::slice::from_ref(&a.king_line));
            });
        }
        if let Some(b) = &m.battle {
            if let Some(info) = &b.info {
                f.section(Role::Panel, [6.0, 8.0, 6.0], |f| {
                    let top = f.y;
                    let pic = info
                        .card
                        .as_deref()
                        .map(|k| faces.card(k, GAMBIT_TILE_H))
                        .or_else(|| info.crown.as_deref().map(|k| faces.king(k, GAMBIT_TILE_H)));
                    let (x0, w0) = (f.x, f.w);
                    if let Some(tex) = pic {
                        let r = Rect::new(f.x + 8.0, top + 8.0, card_w(GAMBIT_TILE_H), GAMBIT_TILE_H);
                        picture(f.sheet, r, tex);
                        f.x = r.right() + 12.0;
                        f.w = w0 - (r.right() + 12.0 - x0) - 8.0;
                    } else {
                        f.x += 8.0;
                        f.w -= 16.0;
                    }
                    f.y = top + 8.0;
                    for l in &info.lines {
                        f.para(l, Face::Body, ink(WORD), 23.0, 0.0);
                    }
                    let bottom = f.y.max(if pic.is_some() { top + 8.0 + GAMBIT_TILE_H } else { 0.0 }) + 8.0;
                    f.x = x0;
                    f.w = w0;
                    f.sheet.boxed(Rect::new(f.x, top, f.w, bottom - top), Role::Well, Look::REST);
                    f.y = bottom;
                });
                f.gap(8.0);
            }
            fold(f, "armies", &b.armies, |f| {
                for pc in b.sides.iter().flatten() {
                    let row = Rect::new(f.x, f.y, f.w, 44.0);
                    f.sheet.boxed(row, Role::ListRow, Look { on: pc.selected, ..v.look_at(row) });
                    let hw = v.measure.width(Face::Body, &pc.health);
                    let meter = Rect::new(row.right() - 8.0 - hw - 8.0 - 96.0, row.y + 17.0, 96.0, 10.0);
                    let name = ellipsis(v, Face::Body, &pc.name, meter.x - row.x - 24.0);
                    f.sheet.text(row.x + 8.0, row.y + 13.0, name, Face::Body, ink(WORD), Align::Left);
                    f.sheet.boxed(meter, Role::Well, Look::REST);
                    f.sheet.meter(meter.inset(1.0), pc.hp.max(0) as f64 / pc.max.max(1) as f64, c("#8c3a32"));
                    f.sheet.text(
                        row.right() - 8.0,
                        row.y + 13.0,
                        pc.health.clone(),
                        Face::Body,
                        ink(DIM),
                        Align::Right,
                    );
                    f.sheet.hit(row, GambitPress::Piece(pc.id));
                    f.y = row.bottom() + 6.0;
                }
            });
        }
        if let Some(r) = &m.result {
            f.section(Role::Panel, [8.0, 8.0, 8.0], |f| {
                let color = match r.won {
                    Some(true) => BRASS_HI,
                    Some(false) => RED,
                    None => TITLE,
                };
                f.para(&r.head, Face::Title, ink(color), 23.0, 0.0);
                f.gap(6.0);
                p_lines(f, &r.lines);
            });
        }
        if let Some(b) = &m.board {
            f.gap(8.0);
            f.section(Role::Panel, sec_pad, |f| {
                head(f, &b.head);
                for (line, you) in &b.rows {
                    let top = f.y;
                    f.x += 10.0;
                    f.w -= 10.0;
                    f.gap(4.0);
                    f.para(line, Face::Body, ink(if *you { TITLE } else { WORD }), 19.0, 0.0);
                    f.gap(4.0);
                    f.x -= 10.0;
                    f.w += 10.0;
                    f.sheet.fill(Rect::new(f.x, top, 2.0, f.y - top), c(if *you { BRASS_HI } else { DIM }));
                    f.gap(6.0);
                }
                p_lines(f, &b.lines);
            });
        }
        let paras = |f: &mut Flow<'_, '_, GambitPress>, items: &[(String, String)]| {
            for (term, body) in items {
                f.para(term, Face::Body, ink(BRASS_HI), 23.0, 0.0);
                f.para(body, Face::Body, ink(WORD), 23.0, 0.0);
                f.gap(6.0);
            }
        };
        f.gap(8.0);
        fold(f, "guide", &m.guide, |f| paras(f, &m.guide.paras));
        f.gap(8.0);
        fold(f, "words", &m.words, |f| paras(f, &m.words.paras));
    }
}

/// A picture, or a plate where there is none (the card painter's own fallback).
fn picture(sh: &mut Sheet<GambitPress>, r: Rect, tex: Option<TexId>) {
    match tex {
        Some(t) => sh.image(r, t),
        None => {
            sh.fill(r, c("#16384a"));
            sh.fill(Rect::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, 1.0), c("#c9a24a"));
            sh.fill(Rect::new(r.x + 3.0, r.bottom() - 4.0, r.w - 6.0, 1.0), c("#c9a24a"));
            sh.fill(Rect::new(r.x + 3.0, r.y + 3.0, 1.0, r.h - 6.0), c("#c9a24a"));
            sh.fill(Rect::new(r.right() - 4.0, r.y + 3.0, 1.0, r.h - 6.0), c("#c9a24a"));
        }
    }
}

fn stake_tiles(f: &mut Flow<'_, '_, GambitPress>, v: &View, stakes: &[Stake]) {
    let sizes: Vec<(f64, f64)> =
        stakes.iter().map(|k| ((v.measure.width(Face::Body, &k.label) + 24.0).max(96.0), 44.0)).collect();
    f.wrap_row(&sizes, (8.0, 8.0), |sh, r, i| {
        let k = &stakes[i];
        sh.boxed(r, Role::Tile, Look { on: k.chosen, disabled: !k.enabled, ..v.look_at(r) });
        sh.label(v, r, &k.label, Face::Body, ink(if k.enabled { WORD } else { DIM }));
        let press = if k.enabled { Some(GambitPress::Stake(k.m)) } else { k.why.clone().map(GambitPress::Say) };
        if let Some(p) = press {
            sh.hit(r, p);
        }
    });
    f.gap(6.0);
}

fn chip_row(f: &mut Flow<'_, '_, GambitPress>, v: &View, chips: &[String]) {
    let sizes: Vec<(f64, f64)> = chips.iter().map(|w| (v.measure.width(Face::Small, w) + 14.0, 18.0)).collect();
    f.wrap_row(&sizes, (6.0, 4.0), |sh, r, i| {
        sh.boxed(r, Role::Chip, Look::REST);
        sh.text(r.x + 7.0, r.y + 2.0, chips[i].clone(), Face::Small, ink(WORD), Align::Left);
    });
    f.gap(6.0);
}

/// `<p class="dfgambit-line">`s: the page's own 15px margins (one between two, collapsed) round 23px lines.
fn p_lines(f: &mut Flow<'_, '_, GambitPress>, lines: &[String]) {
    for l in lines {
        f.gap(15.0);
        f.para(l, Face::Body, ink(WORD), 23.0, 0.0);
    }
    if !lines.is_empty() {
        f.gap(15.0);
    }
}

/// A `<details>` section: its summary presses the fold, its body shows while open.
fn fold(f: &mut Flow<'_, '_, GambitPress>, id: &str, d: &Fold, body: impl FnOnce(&mut Flow<'_, '_, GambitPress>)) {
    f.section(Role::Panel, [6.0, 8.0, 8.0], |f| {
        let top = f.y;
        let mark = if d.open { "v " } else { "> " };
        f.line(&format!("{mark}{}", d.head.to_uppercase()), Face::Body, ink(TITLE), 19.0);
        f.y = top + 32.0;
        f.sheet.hit(Rect::new(f.x, top, f.w, 32.0), GambitPress::Fold(id.into(), !d.open));
        // the summary's rule (`padding-bottom: 4px; border-bottom: 2px`) and its 6px margin
        f.sheet.fill(Rect::new(f.x, f.y + 4.0, f.w, 2.0), c("rgba(125,116,96,0.55)"));
        f.y += 4.0 + 2.0 + 6.0;
        if d.open {
            body(f);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn act(id: &str, kind: Kind, enabled: bool) -> Act {
        Act { id: id.into(), label: id.into(), enabled, kind, why: Some(format!("not {id}")), ..Act::default() }
    }

    #[test]
    fn keys_and_cursor() {
        assert_eq!(gambit_board_key("JoystickAxis6Button1"), Some(BoardKey::Left));
        assert_eq!(gambit_board_key("Space"), Some(BoardKey::Press));
        assert_eq!(gambit_board_key("JoystickButton1"), Some(BoardKey::Cancel));
        assert_eq!(gambit_board_key("KeyQ"), None);
        assert_eq!(board_cursor_step((0, 0), BoardKey::Left), (0, 0));
        assert_eq!(board_cursor_step((14, 12), BoardKey::Down), (14, 12));
        assert_eq!(board_cursor_step((3, 4), BoardKey::Up), (3, 3));
        assert_eq!(tier_step("veteran"), 3);
        assert_eq!(tier_step("nobody"), 1);
    }

    #[test]
    fn the_panel_sits_at_the_foot_and_answers_its_presses() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let m = GambitModel {
            phase: Phase::Setup,
            title: "King's Gambit".into(),
            what: "A war of pieces.".into(),
            message: "Choose a regular.".into(),
            setup: Some(Setup {
                head_regulars: "Regulars".into(),
                head_stake: "Stake".into(),
                head_crown: "Crown".into(),
                regulars: vec![Regular {
                    i: 0,
                    name: "Bram".into(),
                    step: 2,
                    tier: "Seasoned".into(),
                    ..Regular::default()
                }],
                crowns: vec![Crown { key: "wayrest".into(), i: 0, name: "Wayrest".into(), chosen: true }],
                ..Setup::default()
            }),
            actions: vec![act("next", Kind::Primary, false), act("stand", Kind::Quiet, true)],
            ..GambitModel::default()
        };
        let p = GambitPanel::default();
        let s = p.sheet(&v, &m, &NoFaces);
        let hits = s.hits();
        let (x, w) = p.frame(&v);
        assert_eq!((x, w), (100.0, 760.0));
        let all: Vec<&GambitPress> = hits.iter().map(|(_, q)| q).collect();
        assert!(all.contains(&&GambitPress::Regular(0)));
        assert!(all.contains(&&GambitPress::Crown(0)));
        // scrolled to the foot, the presses show
        let p = GambitPanel { scroll: 1e9, ..GambitPanel::default() };
        let hits = p.sheet(&v, &m, &NoFaces).hits();
        let all: Vec<&GambitPress> = hits.iter().map(|(_, q)| q).collect();
        assert!(all.contains(&&GambitPress::Say("not next".into())), "a refused press says why");
        let stand = hits.iter().find(|(_, q)| *q == GambitPress::Act("stand".into())).unwrap().0;
        assert!((stand.right() - (x + w - 14.0)).abs() < 1e-9, "a quiet press stands at the row's end");
        let bottom = hits.iter().map(|(r, _)| r.bottom()).fold(0.0, f64::max);
        assert!(bottom <= 600.0 - 18.0 && bottom > 500.0, "anchored 18px above the foot: {bottom}");
        assert_eq!(GambitPress::Stake(3).ask().unwrap().args, vec!["3"]);
        assert!(GambitPress::Collapse.ask().is_none());
    }
}
