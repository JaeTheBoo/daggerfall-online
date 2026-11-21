//! A sky of stars (`src/ui/skyWindow.js`): the one window every sky past the Firmament is drawn in (the captain's
//! stars, the sworn revenant's). The Firmament's own look over the whole screen: hover a star to read it and see the
//! way to it lit, press it to set that way, right-press a held star to take it back, accept to hand the sky to its
//! keeper. Drag pans, the wheel zooms, H finds the start.
//!
//! Nothing here decides what may be set: the law is the sky's ([`SkyState::held`], [`SkyState::way_to`],
//! [`SkyState::takes_back`], [`SkyState::refusal`]), and its keeper is asked again on [`SkyRequest::Commit`]. The
//! window only keeps the pending sky between presses. The Grimoire dress, the glow and the bursts are left out.

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::Metrics;
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::{Quads, TexId};
use dfo_ui_world::canvas::{circle, hex, Canvas, Pt, Rgba};
use dfo_ui_world::firmament::{seeded, sky as plus, NodeKind, StatLine};
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::{draw_art, in_rect, upload_image};

use crate::plus as role;

pub const Z_CEIL: f64 = 2.5;
/// PLUS_SKY.figure and .halo.
const FIGURE: Rgba = [0x26 as f64 / 255.0, 0x30 as f64 / 255.0, 0x45 as f64 / 255.0, 1.0];
const HALO: Rgba = [6.0 / 255.0, 8.0 / 255.0, 12.0 / 255.0, 0.92];

/// A star's colours: its line dim and lit, its way's fill, its rim dim and lit, its fill lit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyTone {
    pub edge: Rgba,
    pub edge_lit: Rgba,
    pub path: Rgba,
    pub rim: Rgba,
    pub lit: Rgba,
    pub lit_rim: Rgba,
}

/// The Firmament's battle-ring brass (`baseTones(PLUS_SKY).main`).
pub fn tone_main() -> SkyTone {
    SkyTone {
        edge: plus::edge(),
        edge_lit: plus::edge_lit(),
        path: plus::edge_path(),
        rim: plus::rim(),
        lit: plus::lit(),
        lit_rim: plus::lit_rim(),
    }
}

/// ...and its life-ring verdigris (`.life`).
pub fn tone_life() -> SkyTone {
    SkyTone {
        edge: plus::edge_life(),
        edge_lit: plus::edge_lit(),
        path: plus::edge_lit(),
        rim: plus::rim_life(),
        lit: plus::lit_life(),
        lit_rim: plus::lit_rim_life(),
    }
}

/// ...and the Grave's grave-light violet, its ways filled in the lit red (revenantStarsWindow.js:GRAVE_TONE, plus).
pub fn tone_grave() -> SkyTone {
    SkyTone {
        edge: [132.0 / 255.0, 104.0 / 255.0, 176.0 / 255.0, 0.45],
        edge_lit: hex(0xd8432f, 1.0),
        path: [216.0 / 255.0, 67.0 / 255.0, 47.0 / 255.0, 0.5],
        rim: hex(0x7a62a8, 1.0),
        lit: hex(0xd4bcff, 1.0),
        lit_rim: hex(0x6b4fa0, 1.0),
    }
}

/// A star of the sky.
#[derive(Debug, Clone, PartialEq)]
pub struct SkyStar {
    pub id: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
}

/// The sky's fixed words (the JS descriptor's `words`); the counted ones are [`SkyState`] methods.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkyWords {
    pub forget: String,
    pub forgot: String,
    pub accept: String,
    pub summary: String,
    pub home: String,
    pub close: String,
    pub hint: String,
    pub unaccepted: String,
    pub set: String,
    pub start_tip: String,
    pub back: String,
    pub no_points: Option<String>,
}

/// The side panel's lore (the descriptor's `side`): its head, each aspect's name and what its stars give, and a
/// closing notes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkyLore {
    pub head: Option<String>,
    pub parts: Vec<(String, String)>,
    pub notes: Vec<String>,
}

/// A sky, as the window draws it (the JS's `SkyDesc`).
pub trait SkyState {
    fn label(&self) -> String;
    fn stars(&self) -> &[SkyStar];
    /// Every line, `(a, b)` once each.
    fn edges(&self) -> &[(String, String)];
    /// The sky's reach from its middle.
    fn edge(&self) -> f64;
    /// The dust's dice.
    fn seed(&self) -> u32;
    fn start(&self) -> String;
    /// The law's door: `ids` made whole within `points`.
    fn held(&self, ids: &[String], points: i64) -> Vec<String>;
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>>;
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String>;
    fn points(&self) -> i64;
    /// The keeper's sky.
    fn committed(&self) -> Vec<String>;
    fn name(&self, id: &str) -> String;
    fn kind_words(&self, id: &str) -> String;
    fn stat_lines(&self, id: &str) -> Vec<StatLine>;
    /// The summary panel's lines for the pending sky.
    fn summary(&self, held: &[String]) -> Vec<StatLine>;
    fn refusal(&self, held: &[String], id: &str, points: i64) -> Option<String>;
    /// The star's tones (the Firmament's `main` and `life`, or the sky's own).
    fn tone(&self, id: &str) -> SkyTone;
    /// The bar's purses for the pending sky.
    fn chips(&self, pending: &[String]) -> Vec<String>;
    /// The aspects' names, faint over their stars.
    fn figures(&self) -> Vec<(String, f64, f64)>;
    fn words(&self) -> SkyWords;
    fn accept_n(&self, n: usize) -> String;
    fn back_many(&self, n: usize) -> String;
    fn take(&self, n: usize) -> String;
    /// The side panel's lore; a sky with none shows the summary alone.
    fn lore(&self) -> SkyLore {
        SkyLore::default()
    }
    /// The start star's picture (the descriptor's `drawStart`).
    fn start_picture(&self) -> StartPicture {
        StartPicture::Star
    }
}

/// What the start star wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartPicture {
    /// The Firmament's eight-point star.
    Star,
    /// A ship's wheel: eight spokes through its rim, a hub in the middle (the captain's Helm).
    Helm,
}

/// What the window asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkyRequest {
    /// Hand the keeper the pending sky; answer with [`SkyWindow::committed`].
    Commit(Vec<String>),
    Close,
    /// A press that plays ButtonClick.
    Click,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bar {
    Home,
    Summary,
    Forget,
    Accept,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Dust {
    x: f64,
    y: f64,
    r: f64,
    a: f64,
}

/// The bar's framed box across the top (window pixels).
pub fn bar_rect(w: f64) -> [f64; 4] {
    [13.0, 6.0, w - 25.0, 53.0]
}

/// The side panel's framed box, standing in the right 320 px under the bar.
pub fn side_rect(w: f64, h: f64) -> [f64; 4] {
    [w - SIDE_W + 4.0, 94.0, SIDE_W - 11.0, h - 143.0]
}

/// The window: its pending sky, view and hover. `w`, `h` are its size in pixels.
#[derive(Debug, Clone)]
pub struct SkyWindow {
    pub committed: Vec<String>,
    pub pending: Vec<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub h: f64,
    pub side_open: bool,
    pub hover: Option<String>,
    /// The line under the bar, and whether it refuses.
    pub said: Option<(String, bool)>,
    /// GROWTH3: drawn in the pause window's Growth tab (no Close of its own).
    pub embed: bool,
    edge: f64,
    way: Vec<String>,
    backs: Vec<String>,
    armed: Option<String>,
    drag: Option<(f64, f64, f64, f64, bool, bool)>,
    dust: Vec<Dust>,
    bar: Vec<([f64; 4], Bar)>,
}

const BAR_H: f64 = 44.0;
const SIDE_W: f64 = 320.0;

impl SkyWindow {
    pub fn new(s: &dyn SkyState, w: f64, h: f64, embed: bool) -> SkyWindow {
        let mut rnd = seeded(s.seed());
        let dust = (0..520)
            .map(|_| {
                let x = (rnd() - 0.5) * 2200.0;
                let y = (rnd() - 0.5) * 2200.0;
                let r = 0.6 + rnd() * 1.6;
                let a = 0.15 + rnd() * 0.5;
                let _phase = rnd();
                Dust { x, y, r, a }
            })
            .collect();
        let mut mine = s.committed();
        if mine.is_empty() {
            mine.push(s.start());
        }
        let committed = s.held(&mine, s.points());
        let mut win = SkyWindow {
            pending: committed.clone(),
            committed,
            x: 0.0,
            y: 0.0,
            z: 0.5,
            w,
            h,
            side_open: w >= 760.0,
            hover: None,
            said: None,
            embed,
            edge: s.edge(),
            way: Vec::new(),
            backs: Vec::new(),
            armed: None,
            drag: None,
            dust,
            bar: Vec::new(),
        };
        win.fit();
        if s.points() == 0 {
            win.said = s.words().no_points.map(|t| (t, false));
        }
        win
    }

    fn room(&self) -> f64 {
        if self.side_open {
            (self.w - SIDE_W).max(320.0)
        } else {
            self.w
        }
    }

    pub fn z_floor(&self) -> f64 {
        (self.room().min(self.h - 200.0) / (self.edge * 2.0 + 60.0)).max(0.2)
    }

    pub fn hold(&mut self) {
        self.z = self.z.clamp(self.z_floor(), Z_CEIL);
        let reach = (200.0 * self.z)
            .max((self.w - self.room()) / 2.0 + 40.0)
            .max(self.edge * self.z - 0.35 * self.w.min(self.h));
        self.x = self.x.clamp(-reach, reach);
        self.y = self.y.clamp(-reach, reach);
    }

    pub fn fit(&mut self) {
        self.z = self.z_floor();
        self.x = (self.room() - self.w) / 2.0;
        self.y = (BAR_H / 2.0).max(20.0);
    }

    pub fn to_sky(&self, sx: f64, sy: f64) -> Pt {
        ((sx - self.w / 2.0 - self.x) / self.z, (sy - self.h / 2.0 - self.y) / self.z)
    }

    pub fn to_screen(&self, x: f64, y: f64) -> Pt {
        (self.w / 2.0 + self.x + x * self.z, self.h / 2.0 + self.y + y * self.z)
    }

    pub fn zoom_at(&mut self, sx: f64, sy: f64, factor: f64) {
        let before = self.to_sky(sx, sy);
        self.z = (self.z * factor).clamp(self.z_floor(), Z_CEIL);
        let after = self.to_screen(before.0, before.1);
        self.x += sx - after.0;
        self.y += sy - after.1;
        self.hold();
    }

    pub fn wheel(&mut self, sx: f64, sy: f64, delta_y: f64) {
        self.zoom_at(sx, sy, (-delta_y * 0.0015).exp());
    }

    /// The pending changes: `(added, removed)`.
    pub fn changes(&self) -> (usize, usize) {
        let added = self.pending.iter().filter(|id| !self.committed.contains(id)).count();
        let removed = self.committed.iter().filter(|id| !self.pending.contains(id)).count();
        (added, removed)
    }

    fn unaccepted(&self) -> bool {
        self.changes() != (0, 0)
    }

    pub fn pick(&self, s: &dyn SkyState, sx: f64, sy: f64) -> Option<String> {
        let at = self.to_sky(sx, sy);
        let mut best: Option<(&SkyStar, f64)> = None;
        for st in s.stars() {
            let d = (st.x - at.0).hypot(st.y - at.1);
            if d < st.kind.radius() + 6.0 / self.z && best.is_none_or(|b| d < b.1) {
                best = Some((st, d));
            }
        }
        best.map(|b| b.0.id.clone())
    }

    fn set_hover(&mut self, s: &dyn SkyState, id: Option<String>) {
        if id == self.hover {
            return;
        }
        self.way.clear();
        self.backs.clear();
        if let Some(k) = &id {
            if self.pending.contains(k) {
                self.backs = s.takes_back(&self.pending, k);
            } else {
                self.way = s.way_to(&self.pending, k).unwrap_or_default();
            }
        }
        self.hover = id;
    }

    /// `take`: set the way to `id`, while the sky's points pay for it.
    pub fn take(&mut self, s: &dyn SkyState, id: &str) {
        if !s.stars().iter().any(|st| st.id == id) || self.pending.iter().any(|p| p == id) {
            return;
        }
        if let Some(why) = s.refusal(&self.pending, id, s.points()) {
            self.said = Some((why, true));
            return;
        }
        let mut all = self.pending.clone();
        all.extend(s.way_to(&self.pending, id).unwrap_or_default());
        self.pending = s.held(&all, s.points());
    }

    /// `giveBack`: take back `id` and every star joined to the start only through it.
    pub fn give_back(&mut self, s: &dyn SkyState, id: &str) {
        let gone = s.takes_back(&self.pending, id);
        self.pending.retain(|k| !gone.contains(k));
    }

    fn forget(&mut self, s: &dyn SkyState) {
        self.pending = self.committed.clone();
        self.said = Some((s.words().forgot, false));
    }

    fn accept(&self) -> Option<SkyRequest> {
        self.unaccepted().then(|| SkyRequest::Commit(self.pending.clone()))
    }

    /// The keeper's answer to [`SkyRequest::Commit`]: the sky it holds, or why it refused.
    pub fn committed(&mut self, s: &dyn SkyState, got: Result<Vec<String>, String>) {
        match got {
            Err(why) => self.said = Some((why, true)),
            Ok(sky) => {
                self.committed = s.held(&sky, s.points());
                self.pending = self.committed.clone();
                self.said = Some((s.words().set, false));
            }
        }
        self.hover = None;
    }

    /// Closing with a change not accepted asks once; the second close lets it go.
    fn try_close(&mut self, s: &dyn SkyState) -> Option<SkyRequest> {
        if self.armed.as_ref().is_some_and(|a| *a != self.pending.join(",")) {
            self.armed = None;
        }
        if self.unaccepted() && self.armed.is_none() {
            self.armed = Some(self.pending.join(","));
            self.said = Some((s.words().unaccepted, true));
            return None;
        }
        Some(SkyRequest::Close)
    }

    pub fn pointer_down(&mut self, s: &dyn SkyState, sx: f64, sy: f64, right: bool) -> Option<SkyRequest> {
        if let Some((_, act)) = self.bar.iter().find(|(r, _)| in_rect(*r, sx, sy)).copied() {
            return match act {
                Bar::Home => {
                    self.fit();
                    None
                }
                Bar::Summary => {
                    self.side_open = !self.side_open;
                    None
                }
                Bar::Forget => {
                    self.forget(s);
                    None
                }
                Bar::Accept => self.accept(),
                Bar::Close => self.try_close(s),
            };
        }
        self.drag = Some((sx, sy, self.x, self.y, false, right));
        None
    }

    pub fn pointer_move(&mut self, s: &dyn SkyState, sx: f64, sy: f64) {
        if let Some(d) = &mut self.drag {
            let (dx, dy) = (sx - d.0, sy - d.1);
            if !d.4 && dx.hypot(dy) > 5.0 {
                d.4 = true;
            }
            if d.4 {
                let (vx, vy) = (d.2, d.3);
                self.x = vx + dx;
                self.y = vy + dy;
                self.hold();
                self.set_hover(s, None);
                return;
            }
        }
        let id = self.pick(s, sx, sy);
        self.set_hover(s, id);
    }

    pub fn pointer_up(&mut self, s: &dyn SkyState, sx: f64, sy: f64) -> Option<SkyRequest> {
        let d = self.drag.take()?;
        if d.4 {
            return None;
        }
        let id = self.pick(s, sx, sy)?;
        if d.5 {
            self.give_back(s, &id);
        } else {
            self.take(s, &id);
        }
        self.hover = None;
        self.set_hover(s, Some(id));
        Some(SkyRequest::Click)
    }

    pub fn cancel(&mut self) {
        self.drag = None;
    }

    /// The keys: Escape closes (not in the tab), Enter accepts, H finds the start, + and - zoom, the arrows pan.
    pub fn key(&mut self, s: &dyn SkyState, code: &str) -> Option<SkyRequest> {
        let out = match code {
            "Escape" if !self.embed => return self.try_close(s),
            "Enter" => self.accept(),
            "KeyH" => {
                self.fit();
                Some(SkyRequest::Click)
            }
            "Equal" | "NumpadAdd" => {
                self.zoom_at(self.w / 2.0, self.h / 2.0, 1.25);
                None
            }
            "Minus" | "NumpadSubtract" => {
                self.zoom_at(self.w / 2.0, self.h / 2.0, 0.8);
                None
            }
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => {
                match code {
                    "ArrowLeft" => self.x += 60.0,
                    "ArrowRight" => self.x -= 60.0,
                    "ArrowUp" => self.y += 60.0,
                    _ => self.y -= 60.0,
                }
                self.hold();
                None
            }
            _ => return None,
        };
        self.armed = None;
        out
    }

    /// GROWTH3: the Growth tab's back press. `true`: the window took it (asked about unaccepted stars).
    pub fn back(&mut self, s: &dyn SkyState) -> bool {
        if self.armed.as_ref().is_some_and(|a| *a != self.pending.join(",")) {
            self.armed = None;
        }
        if !self.unaccepted() || self.armed.is_some() {
            return false;
        }
        self.armed = Some(self.pending.join(","));
        self.said = Some((s.words().unaccepted, true));
        true
    }

    /// A line's tone: a start's line wears its other end's.
    fn line_tone(&self, s: &dyn SkyState, a: &SkyStar, b: &SkyStar) -> SkyTone {
        s.tone(if a.kind == NodeKind::Start { &b.id } else { &a.id })
    }

    /// Paints the sky (ground, dust, lines, stars) at the window's size.
    pub fn paint_sky(&self, s: &dyn SkyState) -> UiImage {
        let mut c = Canvas::new(self.w as u32, self.h as u32);
        // the ground: a radial gradient from ground0 at the middle to ground1 at 0.8 of the longer side
        let (g0, g1, reach) = (hex(0x111827, 1.0), hex(0x04060a, 1.0), self.w.max(self.h) * 0.8);
        let (gx, gy) = (self.w / 2.0 + self.x * 0.15, self.h / 2.0 + self.y * 0.15);
        for y in 0..self.h as usize {
            for x in 0..self.w as usize {
                let t = (((x as f64 + 0.5 - gx).hypot(y as f64 + 0.5 - gy) - 10.0) / (reach - 10.0)).clamp(0.0, 1.0);
                c.blend_px(x, y, std::array::from_fn(|i| if i == 3 { 1.0 } else { g0[i] + (g1[i] - g0[i]) * t }));
            }
        }
        let (px, py, z) = (self.x * 0.35, self.y * 0.35, 0.35 + self.z * 0.25);
        for d in &self.dust {
            let (x, y) = (self.w / 2.0 + px + d.x * z, self.h / 2.0 + py + d.y * z);
            if x < -4.0 || y < -4.0 || x > self.w + 4.0 || y > self.h + 4.0 {
                continue;
            }
            let st = plus::star();
            c.fill_circle((x, y), (d.r * 0.6).max(0.5), [st[0], st[1], st[2], d.a * 0.8]);
        }
        let stars = s.stars();
        let at = |k: &str| stars.iter().find(|st| st.id == k);
        let held = |k: &str| self.pending.iter().any(|p| p == k);
        let way = |k: &str| self.way.iter().any(|p| p == k);
        let back = |k: &str| self.backs.iter().any(|p| p == k);
        let line = |w: f64| (w * self.z).max(1.2);
        let mut layers: [Vec<(Pt, Pt, Rgba, f64)>; 4] = Default::default();
        for (a, b) in s.edges() {
            let (Some(sa), Some(sb)) = (at(a), at(b)) else { continue };
            let t = self.line_tone(s, sa, sb);
            let (p, q) = (self.to_screen(sa.x, sa.y), self.to_screen(sb.x, sb.y));
            let (ha, hb) = (held(a), held(b));
            if ha && hb {
                if back(a) || back(b) {
                    layers[3].push((p, q, plus::edge(), line(2.2)));
                } else {
                    layers[1].push((p, q, t.edge_lit, line(4.2)));
                }
            } else if (ha || way(a)) && (hb || way(b)) && (way(a) || way(b)) {
                layers[2].push((p, q, plus::edge_path(), line(3.4)));
            } else {
                layers[0].push((p, q, t.edge, line(2.2)));
            }
        }
        for layer in &layers {
            for (p, q, col, w) in layer {
                c.stroke(&[*p, *q], *w, *col);
            }
        }
        let start = s.start();
        for st in stars {
            let (sx, sy) = self.to_screen(st.x, st.y);
            let r = st.kind.radius() * self.z;
            if sx < -r * 2.0 || sy < -r * 2.0 || sx > self.w + r * 2.0 || sy > self.h + r * 2.0 {
                continue;
            }
            let t = s.tone(&st.id);
            let is_held = held(&st.id);
            let is_back = back(&st.id) && st.id != start;
            let rim = if is_held { t.lit_rim } else { t.rim };
            let shape: Vec<Pt> = if st.kind == NodeKind::Keystone {
                // a cog: eight square teeth
                (0..32)
                    .map(|i| {
                        let a = (i as f64 + 0.5) / 32.0 * std::f64::consts::TAU;
                        let rr = if (i / 2) % 2 == 1 { r * 0.8 } else { r * 1.18 };
                        (sx + rr * a.cos(), sy + rr * a.sin())
                    })
                    .collect()
            } else {
                circle((sx, sy), r)
            };
            let fill = if way(&st.id) {
                [t.path[0], t.path[1], t.path[2], t.path[3] * 0.55]
            } else if is_held {
                t.lit
            } else {
                plus::node()
            };
            c.fill_poly(&shape, fill);
            let small = matches!(st.kind, NodeKind::Small | NodeKind::Road);
            c.stroke_ring(&shape, line(if small { 1.6 } else { 2.6 }), if is_back { plus::refuse() } else { rim });
            if st.kind == NodeKind::Notable {
                c.stroke_circle((sx, sy), r + 5.0 * self.z, line(1.4), rim);
            }
            if st.kind == NodeKind::Start && s.start_picture() == StartPicture::Helm {
                let spokes: Vec<(Pt, Pt)> = (0..8)
                    .map(|i| {
                        let a = i as f64 / 8.0 * std::f64::consts::TAU;
                        let (inner, outer) = (r * 0.25, r + 9.0 * self.z);
                        ((sx + a.cos() * inner, sy + a.sin() * inner), (sx + a.cos() * outer, sy + a.sin() * outer))
                    })
                    .collect();
                for (p, q) in spokes {
                    c.stroke(&[p, q], line(3.0), rim);
                }
                c.stroke_circle((sx, sy), r * 0.62, line(2.0), rim);
                c.fill_circle((sx, sy), r * 0.2, rim);
            } else if st.kind == NodeKind::Start {
                let star: Vec<Pt> = (0..8)
                    .map(|i| {
                        let a = i as f64 / 8.0 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
                        let rr = if i % 2 == 1 { r * 0.25 } else { r * 0.7 };
                        (sx + rr * a.cos(), sy + rr * a.sin())
                    })
                    .collect();
                c.fill_poly(&star, if is_held { hex(0xfff7e0, 1.0) } else { rim });
            }
            if self.hover.as_deref() == Some(st.id.as_str()) {
                c.stroke_circle((sx, sy), r + 8.0 * self.z, line(2.0), plus::text_lit());
            }
        }
        c.image()
    }

    /// `labelLayout`: each keystone's and notable's name where it covers no star and no name placed, keystones
    /// first; a crowded notable stays unnamed. Answers `(id, text, cx, cy, scale)` in screen pixels.
    fn labels(&self, s: &dyn SkyState, font: &Font, hud: Hud) -> Vec<(String, String, f64, f64, f64)> {
        let mut want: Vec<&SkyStar> =
            s.stars().iter().filter(|st| matches!(st.kind, NodeKind::Keystone | NodeKind::Notable)).collect();
        want.sort_by_key(|st| st.kind != NodeKind::Keystone);
        let mut placed: Vec<[f64; 4]> = Vec::new();
        let mut out = Vec::new();
        for st in want {
            let scale = if st.kind == NodeKind::Keystone { role::px(9.0) } else { role::px(8.0) };
            let text = s.name(&st.id);
            let (w, h) = (hud.text_w(font, &text, scale), hud.line_h(font, scale));
            let gap = st.kind.radius() * self.z + 6.0;
            let (x, y) = self.to_screen(st.x, st.y);
            let len = st.x.hypot(st.y).max(1.0);
            let (ux, uy) = (st.x / len, st.y / len);
            let reach = ux.abs() * w / 2.0 + uy.abs() * h / 2.0;
            let spots = [
                (ux * (gap + reach), uy * (gap + reach)),
                (0.0, gap + h / 2.0),
                (0.0, -gap - h / 2.0),
                (gap + w / 2.0, 0.0),
                (-gap - w / 2.0, 0.0),
                (gap + w / 2.0, gap + h / 2.0),
                (-gap - w / 2.0, gap + h / 2.0),
                (gap + w / 2.0, -gap - h / 2.0),
                (-gap - w / 2.0, -gap - h / 2.0),
                (0.0, gap * 2.0 + h / 2.0),
                (0.0, -gap * 2.0 - h / 2.0),
                (ux * (gap * 2.0 + reach), uy * (gap * 2.0 + reach)),
            ];
            let hits_star = |r: [f64; 4]| {
                s.stars().iter().fold(0, |n, m| {
                    let (mx, my) = self.to_screen(m.x, m.y);
                    let (cx, cy) = (mx.clamp(r[0], r[2]), my.clamp(r[1], r[3]));
                    let hit = (mx - cx).hypot(my - cy) < m.kind.radius() * self.z + 4.0;
                    n.max(if !hit {
                        0
                    } else if m.kind == NodeKind::Small {
                        4
                    } else {
                        10
                    })
                })
            };
            // a line of the sky through the box: its quarters and its middle tried
            let hits_line = |r: [f64; 4]| {
                s.edges().iter().any(|(a, b)| {
                    let (Some(p), Some(q)) =
                        (s.stars().iter().find(|m| &m.id == a), s.stars().iter().find(|m| &m.id == b))
                    else {
                        return false;
                    };
                    let (p, q) = (self.to_screen(p.x, p.y), self.to_screen(q.x, q.y));
                    [0.25, 0.5, 0.75].iter().any(|u| {
                        let (x, y) = (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
                        x > r[0] && x < r[2] && y > r[1] && y < r[3]
                    })
                })
            };
            let mut best: Option<(f64, f64, [f64; 4], i32)> = None;
            for (dx, dy) in spots {
                let (lx, ly) = (x + dx, y + dy);
                let r = [lx - w / 2.0 - 3.0, ly - h / 2.0 - 3.0, lx + w / 2.0 + 3.0, ly + h / 2.0 + 3.0];
                let named = placed.iter().any(|q| r[0] < q[2] && r[2] > q[0] && r[1] < q[3] && r[3] > q[1]);
                let cost = hits_star(r) + if named { 10 } else { 0 } + if hits_line(r) { 3 } else { 0 };
                if best.is_none_or(|b| cost < b.3) {
                    best = Some((lx, ly, r, cost));
                }
                if cost == 0 {
                    break;
                }
            }
            let Some((lx, ly, r, cost)) = best else { continue };
            if cost >= 10 && st.kind != NodeKind::Keystone {
                continue;
            }
            placed.push(r);
            out.push((st.id.clone(), text, lx, ly - h / 2.0, scale));
        }
        out
    }

    /// Draws the window: the sky (painted and uploaded through `upload`), the figures and names, the bar, the
    /// summary, the hovered star's card, the said line and the hint.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, s: &dyn SkyState, upload: &mut dyn FnMut(&UiImage) -> TexId) {
        let hud = Hud::new(self.w, self.h);
        let sky_art: Art = upload_image(&self.paint_sky(s), upload);
        draw_art(out, sky_art, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, [0.0, 0.0, self.w, self.h]);
        for (text, x, y) in s.figures() {
            let (sx, sy) = self.to_screen(x, y);
            hud.text_c(out, font, &text, sx, sy, role::px(11.0), FIGURE);
        }
        for (id, text, cx, y, scale) in self.labels(s, font, hud) {
            let w = hud.text_w(font, &text, scale);
            hud.rect(out, cx - w / 2.0 - 3.0, y - 2.0, w + 6.0, hud.line_h(font, scale) + 4.0, HALO);
            let col = if self.pending.contains(&id) {
                plus::text_lit()
            } else if scale < role::px(9.0) {
                plus::text_dim()
            } else {
                hex(0xe9e4d9, 1.0)
            };
            hud.text_c(out, font, &text, cx, y, scale, col);
        }
        let words = s.words();
        let (a, r) = self.changes();
        let n = a + r;
        self.bar.clear();
        let accept = if n > 0 { s.accept_n(n) } else { words.accept.clone() };
        let mut buttons = vec![
            (words.home.clone(), Bar::Home, true),
            (words.summary.clone(), Bar::Summary, true),
            (words.forget.clone(), Bar::Forget, n > 0),
            (accept, Bar::Accept, n > 0),
        ];
        if !self.embed {
            buttons.push((words.close.clone(), Bar::Close, true));
        }
        // the bar's items flow as the JS's flex row: the title, the chips, the presses, each row centred, wrapping
        // onto a second row (the bar growing) where they do not fit
        enum Item {
            Title(String),
            Chip(String),
            Press(String, Bar, bool),
        }
        let (title_s, chip_s, press_s) = (role::px(17.0), role::px(12.0), role::px(12.0));
        let mut items = vec![(hud.text_w(font, &s.label(), title_s), Item::Title(s.label()))];
        for chip in s.chips(&self.pending) {
            items.push((hud.text_w(font, &chip, chip_s) + 24.0, Item::Chip(chip)));
        }
        for (label, act, enabled) in buttons {
            let label = label.to_uppercase();
            items.push((hud.text_w(font, &label, press_s) + 36.0, Item::Press(label, act, enabled)));
        }
        let mut bar = bar_rect(self.w);
        let room = bar[2] - 40.0;
        let mut rows: Vec<Vec<(f64, Item)>> = vec![Vec::new()];
        let mut used = 0.0;
        for (w, it) in items {
            let need = if used > 0.0 { used + 10.0 + w } else { w };
            if used > 0.0 && need > room {
                rows.push(Vec::new());
                used = w;
            } else {
                used = need;
            }
            rows.last_mut().expect("a row").push((w.min(room), it));
        }
        let (bh, pitch) = (31.0, 38.0);
        bar[3] += pitch * (rows.len() - 1) as f64;
        // the said line stands under a grown bar
        let grown = bar[3] - bar_rect(self.w)[3];
        role::window_frame(&hud, out, bar);
        hud.rect(out, bar[0] + 5.0, bar[1] + 5.0, bar[2] - 10.0, bar[3] - 10.0, hex(0x0e1015, 1.0));
        for (k, row) in rows.into_iter().enumerate() {
            let by = bar[1] + 11.0 + pitch * k as f64;
            let row_w: f64 = dfo_js::sum(row.iter().map(|(w, _)| *w)) + 10.0 * (row.len().max(1) - 1) as f64;
            let mut x = bar[0] + (bar[2] - row_w) / 2.0;
            for (w, it) in row {
                let rr = [x, by, w, bh];
                match it {
                    Item::Title(t) => {
                        let ty = role::line_top(&hud, font, by, bh, title_s);
                        let t = hud.fit(font, &t, title_s, w);
                        hud.text(out, font, &t, x, ty, title_s, plus::text_lit());
                    }
                    Item::Chip(t) => {
                        // cut only where the row clamped it: the chip is its text's width otherwise
                        let t = if w < hud.text_w(font, &t, chip_s) + 24.0 {
                            hud.fit(font, &t, chip_s, w - 24.0)
                        } else {
                            t
                        };
                        hud.frame(out, [rr[0] - 1.0, rr[1] - 1.0, rr[2] + 2.0, rr[3] + 2.0], 1.0, hex(role::RING, 1.0));
                        hud.rect(out, rr[0], rr[1], rr[2], rr[3], hex(0x0c0f12, 1.0));
                        let cy = role::line_top(&hud, font, by, bh, chip_s);
                        hud.text(out, font, &t, x + 12.0, cy, chip_s, hex(0xe9e4d9, 1.0));
                    }
                    Item::Press(label, act, enabled) => {
                        match act {
                            // the sky's home: the naval kit's white-edged press, lit
                            Bar::Home => {
                                hud.frame(out, rr, 1.0, hex(0xffffff, 1.0));
                                hud.frame(
                                    out,
                                    [rr[0] + 1.0, rr[1] + 1.0, rr[2] - 2.0, rr[3] - 2.0],
                                    2.0,
                                    hex(0x101010, 1.0),
                                );
                                hud.rect(out, rr[0] + 3.0, rr[1] + 3.0, rr[2] - 6.0, rr[3] - 6.0, hex(0x262a33, 1.0));
                            }
                            Bar::Close => {
                                let ring = [rr[0] - 1.0, rr[1] - 1.0, rr[2] + 2.0, rr[3] + 2.0];
                                hud.frame(out, ring, 1.0, hex(role::RING, 1.0));
                                hud.rect(out, rr[0], rr[1], rr[2], rr[3], hex(0x241514, 1.0));
                            }
                            _ if enabled => role::bevel(&hud, out, rr, role::BUTTON),
                            _ => {
                                hud.rect(out, rr[0], rr[1], rr[2], rr[3], hex(0x0d0f14, 1.0));
                                hud.frame(out, rr, 1.0, hex(0x090b0f, 1.0));
                            }
                        }
                        let col = match act {
                            Bar::Close => hex(0xf4dfd8, 1.0),
                            _ if enabled => hex(0xe9e4d9, 1.0),
                            _ => hex(0x6f6e6c, 1.0),
                        };
                        let ty = role::line_top(&hud, font, by, bh, press_s);
                        hud.text_c(out, font, &label, x + w / 2.0, ty, press_s, col);
                        if enabled {
                            self.bar.push((rr, act));
                        }
                    }
                }
                x += w + 10.0;
            }
        }
        if self.side_open {
            let side = side_rect(self.w, self.h);
            role::window_frame(&hud, out, side);
            hud.rect(out, side[0] + 5.0, side[1] + 5.0, side[2] - 10.0, side[3] - 10.0, hex(0x0e1015, 1.0));
            let (sx, sw) = (side[0] + 18.0, side[2] - 36.0);
            let bottom = side[1] + side[3] - 8.0;
            let mut y = side[1] + 18.0;
            let put = |out: &mut Quads, y: &mut f64, t: &str, size: f64, c: Rgba, pitch: f64| {
                for l in wrap_text(&font.fnt, t, sw / hud.u / role::px(size)) {
                    if *y + pitch <= bottom {
                        hud.text(out, font, &l, sx, *y, role::px(size), c);
                    }
                    *y += pitch;
                }
            };
            let lore = s.lore();
            if let Some(head) = &lore.head {
                put(out, &mut y, head, 16.0, hex(0xf3cf86, 1.0), 26.0);
            }
            for l in s.summary(&self.pending) {
                let col = if l.neg { plus::refuse() } else { hex(0xe9e4d9, 1.0) };
                put(out, &mut y, &l.text, 12.0, col, 18.0);
            }
            for (name, line) in &lore.parts {
                y += 8.0;
                put(out, &mut y, name, 15.0, hex(0xf3cf86, 1.0), 23.0);
                put(out, &mut y, line, 13.0, hex(0xc2b79a, 1.0), 18.0);
            }
            for note in &lore.notes {
                y += 6.0;
                put(out, &mut y, note, 11.0, hex(0xb9b2a1, 1.0), 16.5);
            }
        }
        if let Some(id) = self.hover.clone() {
            if let Some(st) = s.stars().iter().find(|st| st.id == id) {
                let (px, py) = self.to_screen(st.x, st.y);
                self.draw_tip(out, font, hud, s, &id, px, py);
            }
        }
        if let Some((text, refused)) = &self.said {
            let t = hud.fit(font, text, 0.9, self.room() - 40.0);
            let w = hud.text_w(font, &t, 0.9) + 20.0;
            let cx = self.room() / 2.0;
            hud.rect(out, cx - w / 2.0, BAR_H + 10.0 + grown, w, hud.line_h(font, 0.9) + 10.0, [0.05, 0.05, 0.06, 0.9]);
            let col = if *refused { plus::refuse() } else { plus::text_lit() };
            hud.text_c(out, font, &t, cx, BAR_H + 15.0 + grown, 0.9, col);
        }
        // the whole hint on one line: the classic face is wider, so it shrinks to the JS's line when it must
        let hs = role::px(11.0).min((self.w - 160.0) / hud.text_w(font, &words.hint, 1.0).max(1.0));
        let hint = words.hint.clone();
        let hw = (hud.text_w(font, &hint, hs) + 32.0).min(self.w - 32.0);
        let hr = [(self.w - hw) / 2.0, self.h - 36.0, hw, 26.0];
        hud.frame(out, [hr[0] - 1.0, hr[1] - 1.0, hr[2] + 2.0, hr[3] + 2.0], 1.0, hex(role::RING, 1.0));
        hud.rect(out, hr[0], hr[1], hr[2], hr[3], hex(0x0e1116, 1.0));
        hud.rect(out, hr[0], hr[1] + 1.0, hr[2], 1.0, hex(0x181a1f, 1.0));
        let ty = role::line_top(&hud, font, hr[1], 26.0, hs);
        hud.text_c(out, font, &hint, self.w / 2.0, ty, hs, hex(0xc2b79a, 1.0));
    }

    /// `showTip`: the star's name, kind and lines, and what a press would do (or why not).
    #[allow(clippy::too_many_arguments)]
    fn draw_tip(&self, out: &mut Quads, font: &Font, hud: Hud, s: &dyn SkyState, id: &str, sx: f64, sy: f64) {
        let w = 260.0;
        let mut lines: Vec<(String, f64, Rgba)> =
            vec![(s.name(id), 1.0, s.tone(id).lit), (s.kind_words(id), 0.8, plus::text_dim())];
        for l in s.stat_lines(id) {
            lines.push((l.text, 0.85, if l.neg { plus::refuse() } else { plus::text() }));
        }
        let (foot, no) = if id == s.start() {
            (s.words().start_tip, false)
        } else if self.pending.iter().any(|p| p == id) {
            let n = s.takes_back(&self.pending, id).len();
            (if n > 1 { s.back_many(n - 1) } else { s.words().back }, false)
        } else if let Some(why) = s.refusal(&self.pending, id, s.points()) {
            (why, true)
        } else {
            (s.take(s.way_to(&self.pending, id).map_or(0, |w| w.len())), false)
        };
        for l in wrap_text(&font.fnt, &foot, (w - 20.0) / hud.u / 0.85) {
            lines.push((l, 0.85, if no { plus::refuse() } else { plus::text_lit() }));
        }
        let h = dfo_js::sum(lines.iter().map(|l| hud.line_h(font, l.1) + 3.0)) + 16.0;
        let mut x = sx + 18.0;
        let mut y = sy + 18.0;
        if x + w > self.w - 8.0 {
            x = sx - w - 18.0;
        }
        if y + h > self.h - 8.0 {
            y = (self.h - h - 8.0).max(8.0);
        }
        let (x, mut y) = (x.max(8.0), y.max(8.0));
        hud.rect(out, x, y, w, h, [0.05, 0.05, 0.06, 0.95]);
        hud.frame(out, [x, y, w, h], 1.0, hex(0xc08a3e, 0.8));
        y += 8.0;
        for (t, sc, c) in lines {
            hud.text(out, font, &hud.fit(font, &t, sc, w - 20.0), x + 10.0, y, sc, c);
            y += hud.line_h(font, sc) + 3.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of three stars from the start: a - b - c, one point each.
    struct Line {
        stars: Vec<SkyStar>,
        edges: Vec<(String, String)>,
    }

    impl Line {
        fn new() -> Line {
            let st = |id: &str, x: f64, kind| SkyStar { id: id.into(), kind, x, y: 0.0 };
            Line {
                stars: vec![
                    st("s", 0.0, NodeKind::Start),
                    st("a", 100.0, NodeKind::Small),
                    st("b", 200.0, NodeKind::Small),
                    st("c", 300.0, NodeKind::Keystone),
                ],
                edges: vec![("s".into(), "a".into()), ("a".into(), "b".into()), ("b".into(), "c".into())],
            }
        }
    }

    const ORDER: [&str; 4] = ["s", "a", "b", "c"];
    fn rank(id: &str) -> usize {
        ORDER.iter().position(|o| *o == id).unwrap()
    }

    impl SkyState for Line {
        fn label(&self) -> String {
            "Test sky".into()
        }
        fn stars(&self) -> &[SkyStar] {
            &self.stars
        }
        fn edges(&self) -> &[(String, String)] {
            &self.edges
        }
        fn edge(&self) -> f64 {
            320.0
        }
        fn seed(&self) -> u32 {
            7
        }
        fn start(&self) -> String {
            "s".into()
        }
        fn held(&self, ids: &[String], _: i64) -> Vec<String> {
            let mut v: Vec<String> = ids.to_vec();
            v.sort_by_key(|k| rank(k));
            v.dedup();
            v
        }
        fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
            let top = held.iter().map(|h| rank(h)).max().unwrap_or(0);
            Some((top + 1..=rank(id)).map(|i| ORDER[i].to_string()).collect())
        }
        fn takes_back(&self, held: &[String], id: &str) -> Vec<String> {
            held.iter().filter(|h| rank(h) >= rank(id) && rank(id) > 0).cloned().collect()
        }
        fn points(&self) -> i64 {
            2
        }
        fn committed(&self) -> Vec<String> {
            Vec::new()
        }
        fn name(&self, id: &str) -> String {
            id.to_uppercase()
        }
        fn kind_words(&self, _: &str) -> String {
            "Star".into()
        }
        fn stat_lines(&self, _: &str) -> Vec<StatLine> {
            Vec::new()
        }
        fn summary(&self, _: &[String]) -> Vec<StatLine> {
            Vec::new()
        }
        fn refusal(&self, held: &[String], id: &str, points: i64) -> Option<String> {
            let need = self.way_to(held, id).map_or(0, |w| w.len()) as i64;
            (need > points).then(|| "Not enough points.".into())
        }
        fn tone(&self, _: &str) -> SkyTone {
            tone_main()
        }
        fn chips(&self, p: &[String]) -> Vec<String> {
            vec![format!("Points {}", 2 - (p.len() as i64 - 1))]
        }
        fn figures(&self) -> Vec<(String, f64, f64)> {
            Vec::new()
        }
        fn words(&self) -> SkyWords {
            SkyWords { unaccepted: "Unaccepted.".into(), set: "Set.".into(), ..SkyWords::default() }
        }
        fn accept_n(&self, n: usize) -> String {
            format!("Accept ({n})")
        }
        fn back_many(&self, n: usize) -> String {
            format!("Back, and {n} more")
        }
        fn take(&self, n: usize) -> String {
            format!("Take {n}")
        }
    }

    #[test]
    fn the_bar_and_the_side_keep_the_js_boxes() {
        assert_eq!(bar_rect(960.0), [13.0, 6.0, 935.0, 53.0]);
        assert_eq!(side_rect(960.0, 600.0), [644.0, 94.0, 309.0, 457.0]);
    }

    #[test]
    fn a_press_sets_the_way_and_a_refusal_is_said() {
        let s = Line::new();
        let mut w = SkyWindow::new(&s, 1280.0, 720.0, false);
        assert_eq!(w.pending, vec!["s"]);
        w.take(&s, "c");
        assert_eq!(w.said, Some(("Not enough points.".into(), true)));
        w.take(&s, "b");
        assert_eq!(w.pending, vec!["s", "a", "b"]);
        assert_eq!(w.changes(), (2, 0));
        w.give_back(&s, "a");
        assert_eq!(w.pending, vec!["s"]);
    }

    #[test]
    fn closing_with_changes_asks_once() {
        let s = Line::new();
        let mut w = SkyWindow::new(&s, 1280.0, 720.0, false);
        w.take(&s, "a");
        assert_eq!(w.key(&s, "Escape"), None);
        assert_eq!(w.said.as_ref().unwrap().0, "Unaccepted.");
        assert_eq!(w.key(&s, "Escape"), Some(SkyRequest::Close));
    }

    #[test]
    fn accept_hands_the_keeper_the_pending_sky() {
        let s = Line::new();
        let mut w = SkyWindow::new(&s, 1280.0, 720.0, false);
        assert_eq!(w.key(&s, "Enter"), None, "nothing to accept");
        w.take(&s, "a");
        let Some(SkyRequest::Commit(sky)) = w.key(&s, "Enter") else { panic!("no commit") };
        w.committed(&s, Ok(sky));
        assert_eq!(w.changes(), (0, 0));
        assert_eq!(w.committed, vec!["s", "a"]);
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer() {
        let s = Line::new();
        let mut w = SkyWindow::new(&s, 1280.0, 720.0, false);
        (w.side_open, w.x, w.y) = (false, 0.0, 0.0);
        let before = w.to_sky(660.0, 380.0);
        w.zoom_at(660.0, 380.0, 1.5);
        let after = w.to_screen(before.0, before.1);
        assert!((after.0 - 660.0).abs() < 1e-6 && (after.1 - 380.0).abs() < 1e-6);
    }
}
