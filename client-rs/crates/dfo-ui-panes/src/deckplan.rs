//! The plan of a ship's deck (src/ui/deckPlanWindow.js): her open deck from above, her fittings on it, the fittings to
//! set there, and the presses that set, move, turn and take them away. Opened from the Fleet page's Deck.
//!
//! Where a fitting may stand is the host's rule (`placeRefusal` over her walkable cells and the fittings' boxes): every
//! place or turn is put to the host's `check`, and a refusal's words are said in the status line. Save layout hands the
//! list to the host ([`DeckRequest::Save`]); the ledger keeps it.

use dfo_intent::UiAsk;
use dfo_scene::naval::deck_fittings::{fitting_kind, Fitting, DECK_FITTINGS, DECK_FITTINGS_MAX, YAW_STEPS};
use dfo_ui::TexId;
use dfo_ui_enhanced::kit::{Ink, Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;
use dfo_ui_world::canvas::{hex, Canvas, Pt};

use crate::flow::button_w;

/// Her deck's cells (src/systems/naval/navalDeck.js): `nx` by `nz` cells of `cell` metres from (`min_x`, `min_z`), each
/// its height, NaN where there is no open deck.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeckGrid {
    pub nx: usize,
    pub nz: usize,
    pub cell: f64,
    pub min_x: f64,
    pub min_z: f64,
    pub y: Vec<f64>,
}

/// The plan's frame: her deck to the canvas, bow up, or laid bow to the right where that draws her larger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanView {
    pub s: f64,
    pub ox: f64,
    pub oy: f64,
    pub laid: bool,
}

impl PlanView {
    /// `layout`: the scale and the origin for a canvas `w` by `h` (each at least 220).
    pub fn new(deck: &DeckGrid, w: f64, h: f64) -> PlanView {
        let (w, h) = (w.max(220.0).round(), h.max(220.0).round());
        let (wm, hm) = (deck.nx as f64 * deck.cell, deck.nz as f64 * deck.cell);
        let up = ((w - 20.0) / wm).min((h - 28.0) / hm);
        let laid_s = ((w - 28.0) / hm).min((h - 20.0) / wm);
        let laid = laid_s > up * 1.1;
        let s = if laid { laid_s } else { up };
        if laid {
            // bow (+z) to the right, starboard (+x) down
            PlanView { s, ox: (w - hm * s) / 2.0 - deck.min_z * s, oy: (h - wm * s) / 2.0 - deck.min_x * s, laid }
        } else {
            // bow (+z) up, starboard (+x) right
            PlanView { s, ox: (w - wm * s) / 2.0 - deck.min_x * s, oy: (h + hm * s) / 2.0 + deck.min_z * s, laid }
        }
    }

    pub fn to_screen(&self, x: f64, z: f64) -> Pt {
        if self.laid {
            (self.ox + z * self.s, self.oy + x * self.s)
        } else {
            (self.ox + x * self.s, self.oy - z * self.s)
        }
    }

    pub fn to_deck(&self, sx: f64, sy: f64) -> (f64, f64) {
        if self.laid {
            ((sy - self.oy) / self.s, (sx - self.ox) / self.s)
        } else {
            ((sx - self.ox) / self.s, (self.oy - sy) / self.s)
        }
    }
}

/// A fitting's box `[width, depth]` (metres), none while its model loads (then 0.8 by 0.8 is drawn).
pub type Footprint<'a> = &'a dyn Fn(u32) -> Option<[f64; 2]>;
/// The host's `placeRefusal`: why `me` cannot stand where it is among `others`, none where it can.
pub type Check<'a> = &'a dyn Fn(&Fitting, &[Fitting]) -> Option<String>;

/// The window's words (`naval.deck.*`).
#[derive(Debug, Clone, PartialEq)]
pub struct DeckWords {
    pub title: String,
    pub turn_left: String,
    pub turn_right: String,
    pub remove: String,
    pub clear_all: String,
    pub cleared: String,
    pub close: String,
    pub save: String,
    pub bow: String,
    pub hint: String,
    pub removed: String,
    pub bad: String,
}

impl Default for DeckWords {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        DeckWords {
            title: s("Deck - {name}"),
            turn_left: s("Turn left (Q)"),
            turn_right: s("Turn right (E)"),
            remove: s("Remove (Del)"),
            clear_all: s("Clear deck"),
            cleared: s("All fittings removed. Click Save layout to keep this."),
            close: s("Close"),
            save: s("Save layout"),
            bow: s("bow"),
            hint: s("Pick a fitting, then click the deck to place it. Click a placed fitting to select and drag it."),
            removed: s("Fitting removed."),
            bad: s("Those fittings can't be placed on this ship."),
        }
    }
}

impl DeckWords {
    /// `fittingName`: its kind's word and its number among its kind, in the table's order.
    pub fn fitting_name(&self, m: u32) -> String {
        let kind = fitting_kind(m).unwrap_or("crate");
        let n = DECK_FITTINGS.iter().filter(|(_, k)| *k == kind).position(|(id, _)| *id == m).map_or(0, |i| i + 1);
        if kind == "chest" {
            format!("Chest {n}")
        } else {
            format!("Crate {n}")
        }
    }
    pub fn count(&self, n: usize) -> String {
        format!("{n} of {DECK_FITTINGS_MAX} fittings")
    }
    pub fn choose(&self, what: &str) -> String {
        format!("Click the deck to place {what}.")
    }
    pub fn taken(&self, what: &str) -> String {
        format!("{what} selected. Drag to move, Q/E to turn, Del to remove.")
    }
    pub fn full(&self) -> String {
        format!("A deck holds at most {DECK_FITTINGS_MAX} fittings.")
    }
    pub fn set(&self, what: &str) -> String {
        format!("{what} placed.")
    }
}

/// What the window asks of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum DeckRequest {
    /// Save layout: the fittings as they stand; the host answers [`DeckPlanWindow::saved`].
    Save(Vec<Fitting>),
    /// Close: she is left as she was.
    Close,
}

impl DeckRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            DeckRequest::Save(list) => {
                ("save", list.iter().map(|f| format!("{} {} {} {}", f.m, f.x, f.z, f.yaw)).collect())
            }
            DeckRequest::Close => ("close", Vec::new()),
        };
        UiAsk { screen: "deckPlan".into(), verb: verb.into(), args }
    }
}

/// A press in the window.
#[derive(Debug, Clone, PartialEq)]
pub enum DeckHit {
    /// Her deck: the press's place is the host's pointer, given to [`DeckPlanWindow::press`].
    Plan,
    Choose(u32),
    TurnLeft,
    TurnRight,
    Remove,
    Clear,
    Close,
    Save,
}

/// The window's own state: the fittings as they stand here, the one a click sets, the one taken up.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckPlanWindow {
    pub list: Vec<Fitting>,
    pub chosen: u32,
    pub picked: Option<usize>,
    pub dragging: bool,
    /// The status line and whether it is a refusal.
    pub say: (String, bool),
    pub list_scroll: f64,
}

const PLAN_BG: &str = "#0b1622";
const SIDE_W: f64 = 230.0;
const PRESS_H: f64 = 46.0;
const ROW_H: f64 = 26.0;

fn snap(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

impl DeckPlanWindow {
    pub fn new(list: Vec<Fitting>, w: &DeckWords) -> Self {
        DeckPlanWindow {
            list,
            chosen: DECK_FITTINGS[0].0,
            picked: None,
            dragging: false,
            say: (w.hint.clone(), false),
            list_scroll: 0.0,
        }
    }

    fn tell(&mut self, text: String, no: bool) {
        self.say = (text, no);
    }

    /// The box: min(1040, 100vw - 32) by min(760, 100vh - 32), centred.
    pub fn frame(v: &View) -> Rect {
        let (w, h) = (1040f64.min(v.w - 32.0), 760f64.min(v.h - 32.0));
        Rect::new(((v.w - w) / 2.0).round(), ((v.h - h) / 2.0).round(), w, h)
    }

    /// The plan's box (border included) and the side column's x and width: the two shrink together (`flex-shrink`)
    /// where the plan's 100% width and the side's 230 do not fit.
    fn columns(v: &View) -> (Rect, f64, f64) {
        let f = Self::frame(v);
        let (x, w) = (f.x + 16.0, f.w - 32.0);
        let (top, h) = (f.y + 14.0 + 26.0 + 8.0, f.h - 28.0 - 26.0 - 8.0 - 18.0 - 8.0 - PRESS_H - 8.0);
        let room = w - 12.0;
        let over = (w + SIDE_W - room).max(0.0);
        let plan_w = w - over * w / (w + SIDE_W);
        let side_w = room - plan_w;
        (Rect::new(x, top, plan_w, h), x + plan_w + 12.0, side_w)
    }

    /// The canvas the host paints with [`paint`]: inside the plan's 1px border.
    pub fn plan_rect(v: &View) -> Rect {
        Self::columns(v).0.inset(1.0)
    }

    /// A press on her deck at a canvas point: a fitting there taken up, else the chosen one set there.
    pub fn press(&mut self, view: &PlanView, sx: f64, sy: f64, foot: Footprint, check: Check, w: &DeckWords) {
        if let Some(i) = self.under(view, sx, sy, foot) {
            self.picked = Some(i);
            self.dragging = true;
            self.tell(w.taken(&w.fitting_name(self.list[i].m)), false);
            return;
        }
        let (x, z) = view.to_deck(sx, sy);
        let (x, z) = (snap(x), snap(z));
        if self.list.len() >= DECK_FITTINGS_MAX {
            self.tell(w.full(), true);
            return;
        }
        let me = Fitting { m: self.chosen, x, z, yaw: 0 };
        if let Some(why) = check(&me, &self.list) {
            self.tell(why, true);
            return;
        }
        self.list.push(me);
        self.picked = Some(self.list.len() - 1);
        self.tell(w.set(&w.fitting_name(self.chosen)), false);
    }

    /// A drag on the plan: the fitting taken up follows where it may stand.
    pub fn drag(&mut self, view: &PlanView, sx: f64, sy: f64, check: Check) {
        let Some(i) = self.picked.filter(|_| self.dragging) else { return };
        let (x, z) = view.to_deck(sx, sy);
        let me = Fitting { x: snap(x), z: snap(z), ..self.list[i] };
        if check(&me, &self.others(i)).is_none() {
            self.list[i] = me;
        }
    }

    /// The fittings' list rect (it scrolls inside).
    fn list_rect(v: &View) -> Rect {
        let (pr, sx, sw) = Self::columns(v);
        let y = pr.y + 18.0 + 6.0;
        Rect::new(sx, y, sw, pr.bottom() - (3.0 * PRESS_H + 2.0 * 8.0) - 6.0 - y)
    }

    /// The wheel over the list.
    pub fn wheel(&mut self, v: &View, dy: f64) {
        let most = (DECK_FITTINGS.len() as f64 * (ROW_H + 2.0) - 2.0 - Self::list_rect(v).h).max(0.0);
        self.list_scroll = (self.list_scroll + dy).clamp(0.0, most);
    }

    pub fn drop_drag(&mut self) {
        self.dragging = false;
    }

    fn others(&self, i: usize) -> Vec<Fitting> {
        self.list.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, f)| *f).collect()
    }

    /// The fitting under a canvas point.
    fn under(&self, view: &PlanView, sx: f64, sy: f64, foot: Footprint) -> Option<usize> {
        let (x, z) = view.to_deck(sx, sy);
        let mut best = None;
        let mut best_d = f64::INFINITY;
        for (i, f) in self.list.iter().enumerate() {
            let fp = foot(f.m).unwrap_or([0.8, 0.8]);
            let r = fp[0].max(fp[1]) / 2.0 + 0.1;
            let d = (f.x - x).hypot(f.z - z);
            if d < r && d < best_d {
                best = Some(i);
                best_d = d;
            }
        }
        best
    }

    /// Q and E: the fitting taken up turned a sixteenth, where it may stand so.
    pub fn turn(&mut self, d: i64, check: Check) {
        let Some(i) = self.picked else { return };
        let f = self.list[i];
        let me = Fitting { yaw: (f.yaw + d + YAW_STEPS) % YAW_STEPS, ..f };
        match check(&me, &self.others(i)) {
            Some(why) => self.tell(why, true),
            None => self.list[i] = me,
        }
    }

    pub fn take_away(&mut self, w: &DeckWords) {
        let Some(i) = self.picked else { return };
        self.list.remove(i);
        self.picked = None;
        self.tell(w.removed.clone(), false);
    }

    /// A key: Escape closes, Q and E turn, Delete and Backspace take away.
    pub fn key(&mut self, key: &str, check: Check, w: &DeckWords) -> Option<DeckRequest> {
        match key {
            "Escape" => return Some(DeckRequest::Close),
            "q" | "Q" => self.turn(-1, check),
            "e" | "E" => self.turn(1, check),
            "Delete" | "Backspace" => self.take_away(w),
            _ => {}
        }
        None
    }

    /// A press from the sheet; [`DeckHit::Plan`] goes to [`press`](Self::press) with the pointer instead.
    pub fn hit(&mut self, h: &DeckHit, check: Check, w: &DeckWords) -> Option<DeckRequest> {
        match h {
            DeckHit::Choose(m) => {
                self.chosen = *m;
                self.picked = None;
                self.tell(w.choose(&w.fitting_name(*m)), false);
            }
            DeckHit::TurnLeft => self.turn(-1, check),
            DeckHit::TurnRight => self.turn(1, check),
            DeckHit::Remove => self.take_away(w),
            DeckHit::Clear => {
                self.list.clear();
                self.picked = None;
                self.tell(w.cleared.clone(), false);
            }
            DeckHit::Close => return Some(DeckRequest::Close),
            DeckHit::Save => return Some(DeckRequest::Save(self.list.clone())),
            DeckHit::Plan => {}
        }
        None
    }

    /// The host's answer to Save: kept closes the window (the host's), refused says why.
    pub fn saved(&mut self, refused: Option<String>, w: &DeckWords) {
        if let Some(why) = refused {
            self.tell(if why.is_empty() { w.bad.clone() } else { why }, true);
        }
    }

    pub fn sheet(&self, v: &View, plan: Option<TexId>, view: &PlanView, name: &str, w: &DeckWords) -> Sheet<DeckHit> {
        let mut s = Sheet::new();
        s.fill(v.screen(), c("rgba(4,6,10,0.72)"));
        let f = Self::frame(v);
        let (x, cw) = (f.x + 16.0, f.w - 32.0);
        let ink = |x: &str| Ink { color: c(x), shadow: None, outline: false };
        s.text(x, f.y + 14.0, w.title.replace("{name}", name), Face::Title, ink("#f3cf86"), Align::Left);
        // the plan
        let (pr, sx, sw) = Self::columns(v);
        s.fill(pr, c("rgba(201,176,120,0.35)"));
        let canvas = pr.inset(1.0);
        s.fill(canvas, c(PLAN_BG));
        if let Some(tex) = plan {
            s.image(canvas, tex);
        }
        let bow_y = if view.laid { canvas.y + canvas.h / 2.0 + 4.0 - 12.0 } else { canvas.y + 14.0 - 12.0 };
        let (bow_x, al) =
            if view.laid { (canvas.right() - 4.0, Align::Right) } else { (canvas.x + canvas.w / 2.0, Align::Centre) };
        s.text(bow_x, bow_y, w.bow.clone(), Face::Small, ink("#c9b078"), al);
        s.hit(canvas, DeckHit::Plan);
        // the side: the count, the list, the tools
        s.text(sx, pr.y + 2.0, w.count(self.list.len()), Face::Small, ink("#c2b79a"), Align::Left);
        let none = self.picked.is_none();
        let tools =
            [(&w.turn_left, DeckHit::TurnLeft), (&w.turn_right, DeckHit::TurnRight), (&w.remove, DeckHit::Remove)];
        let tools_h = 3.0 * PRESS_H + 2.0 * 8.0;
        let list = Self::list_rect(v);
        s.clip(list);
        let mut ry = list.y - self.list_scroll;
        for (m, _) in DECK_FITTINGS {
            let r = Rect::new(sx, ry, sw, ROW_H);
            let on = m == self.chosen;
            s.fill(r, c("rgba(255,255,255,0.04)"));
            if on {
                let brass = c("#f3cf86");
                s.fill(Rect::new(r.x, r.y, r.w, 1.0), brass);
                s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), brass);
                s.fill(Rect::new(r.x, r.y, 1.0, r.h), brass);
                s.fill(Rect::new(r.right() - 1.0, r.y, 1.0, r.h), brass);
            }
            s.text(
                r.x + 9.0,
                r.y + 5.0,
                w.fitting_name(m),
                Face::Small,
                ink(if on { "#f3cf86" } else { "#e9e4d9" }),
                Align::Left,
            );
            s.hit(r, DeckHit::Choose(m));
            ry += ROW_H + 2.0;
        }
        s.unclip();
        let mut ty = pr.bottom() - tools_h;
        for (label, h) in tools {
            let bw = button_w(v, Face::Small, label, 12.0);
            let r = Rect::new(sx + sw - bw, ty, bw, PRESS_H);
            s.button(v, r, label, Role::Button, Look { disabled: none, ..Look::REST }, h);
            ty += PRESS_H + 8.0;
        }
        // the status line, the acts
        let say_y = pr.bottom() + 8.0;
        s.text(
            x,
            say_y + 1.0,
            self.say.0.clone(),
            Face::Small,
            ink(if self.say.1 { "#ffb4a6" } else { "#c2b79a" }),
            Align::Left,
        );
        let acts = [
            (&w.clear_all, DeckHit::Clear, Role::Button),
            (&w.close, DeckHit::Close, Role::Button),
            (&w.save, DeckHit::Save, Role::Primary),
        ];
        let widths: Vec<f64> = acts.iter().map(|(l, _, _)| button_w(v, Face::Small, l, 12.0)).collect();
        let mut ax = x + cw - dfo_js::sum(widths.iter().copied()) - 8.0 * (acts.len() - 1) as f64;
        let ay = say_y + 18.0 + 8.0;
        for ((label, h, role), bw) in acts.into_iter().zip(widths) {
            s.button(v, Rect::new(ax, ay, bw, PRESS_H), label, role, Look::REST, h);
            ax += bw + 8.0;
        }
        s
    }
}

/// The plan's picture: her cells by height (lighter the higher) and her fittings' boxes turned, the one taken up
/// ringed. `w` by `h` is [`DeckPlanWindow::plan_rect`]'s size; the bow's word is the sheet's.
pub fn paint(deck: &DeckGrid, view: &PlanView, win: &DeckPlanWindow, foot: Footprint, w: u32, h: u32) -> Canvas {
    let mut cv = Canvas::new(w, h);
    cv.clear(hex(0x0b1622, 1.0));
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for y in deck.y.iter().filter(|y| !y.is_nan()) {
        lo = lo.min(*y);
        hi = hi.max(*y);
    }
    let side = (deck.cell * view.s).ceil();
    for k in 0..deck.nz {
        for i in 0..deck.nx {
            let y = deck.y[k * deck.nx + i];
            if y.is_nan() {
                continue;
            }
            let u = if hi > lo { (y - lo) / (hi - lo) } else { 0.5 };
            let rgb = |a: f64, b: f64| (a + b * u).round() / 255.0;
            let col = [rgb(96.0, 60.0), rgb(70.0, 44.0), rgb(44.0, 26.0), 1.0];
            let kk = if view.laid { k } else { k + 1 } as f64;
            let (sx, sy) = view.to_screen(deck.min_x + i as f64 * deck.cell, deck.min_z + kk * deck.cell);
            cv.fill_rect(sx, sy, side, side, col);
        }
    }
    for (i, f) in win.list.iter().enumerate() {
        let fp = foot(f.m).unwrap_or([0.8, 0.8]);
        let at = view.to_screen(f.x, f.z);
        let turn = (f.yaw as f64 / YAW_STEPS as f64) * std::f64::consts::TAU
            + if view.laid { std::f64::consts::FRAC_PI_2 } else { 0.0 };
        let (cs, sn) = (turn.cos(), turn.sin());
        // the canvas's rotate: (x, y) to (x cos - y sin, x sin + y cos), y down
        let to = |lx: f64, ly: f64| (at.0 + lx * cs - ly * sn, at.1 + lx * sn + ly * cs);
        let (hw, hd) = (fp[0] / 2.0 * view.s, fp[1] / 2.0 * view.s);
        let ring = [to(-hw, -hd), to(hw, -hd), to(hw, hd), to(-hw, hd)];
        let fill = if fitting_kind(f.m) == Some("chest") { 0x7a4a2a } else { 0xa07a46 };
        cv.fill_poly(&ring, hex(fill, 1.0));
        let on = win.picked == Some(i);
        let (pen, stroke) = if on { (3.0, hex(0xf3cf86, 1.0)) } else { (1.5, hex(0x2a1a10, 1.0)) };
        cv.stroke_ring(&ring, pen, stroke);
        cv.stroke(&[to(0.0, 0.0), to(0.0, -hd)], pen, stroke); // its front
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn deck() -> DeckGrid {
        DeckGrid { nx: 4, nz: 8, cell: 0.5, min_x: -1.0, min_z: -2.0, y: vec![1.0; 32] }
    }

    #[test]
    fn set_take_turn_and_save() {
        let d = deck();
        let words = DeckWords::default();
        let view = PlanView::new(&d, 400.0, 300.0);
        assert!(view.laid, "a long hull in a wide plan is laid bow right");
        let (sx, sy) = view.to_screen(0.0, 0.0);
        assert_eq!(view.to_deck(sx, sy), (0.0, 0.0));
        let foot: Footprint = &|_| Some([0.8, 0.8]);
        let ok: Check = &|_, _| None;
        let mut w = DeckPlanWindow::new(Vec::new(), &words);
        w.press(&view, sx, sy, foot, ok, &words);
        assert_eq!(w.list.len(), 1);
        assert_eq!(w.say.0, "Crate 1 placed.");
        w.key("e", ok, &words);
        assert_eq!(w.list[0].yaw, 1);
        w.key("q", ok, &words);
        w.key("q", ok, &words);
        assert_eq!(w.list[0].yaw, 15);
        let no: Check = &|_, _| Some("Too close to another fitting.".into());
        w.turn(1, no);
        assert_eq!((w.list[0].yaw, w.say.1), (15, true), "a refused turn stays and says why");
        let save = w.hit(&DeckHit::Save, ok, &words);
        assert_eq!(save.as_ref().map(|r| r.ask().verb), Some("save".into()));
        w.key("Delete", ok, &words);
        assert!(w.list.is_empty() && w.picked.is_none());
        assert_eq!(w.key("Escape", ok, &words), Some(DeckRequest::Close));
    }

    #[test]
    fn the_sheet_offers_every_fitting_and_shuts_the_tools() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let words = DeckWords::default();
        let w = DeckPlanWindow::new(Vec::new(), &words);
        let view = PlanView::new(&deck(), 700.0, 400.0);
        let s = w.sheet(&v, None, &view, "Sea Wren", &words);
        let hits = s.hits();
        assert!(hits.iter().any(|(_, h)| *h == DeckHit::Choose(41815)));
        assert!(!hits.iter().any(|(_, h)| *h == DeckHit::Choose(41813)), "the chests are below the list's fold");
        let mut w = w;
        w.wheel(&v, 1e9);
        let s = w.sheet(&v, None, &view, "Sea Wren", &words);
        assert!(s.hits().iter().any(|(_, h)| *h == DeckHit::Choose(41813)), "scrolled to the end");
        assert!(!hits.iter().any(|(_, h)| *h == DeckHit::Remove), "nothing taken up: the tools are shut");
        assert_eq!(words.fitting_name(41812), "Chest 2");
        assert_eq!(DeckPlanWindow::frame(&v), Rect::new(16.0, 16.0, 928.0, 568.0));
    }
}
