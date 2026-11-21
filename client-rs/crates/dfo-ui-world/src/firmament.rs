//! The Firmament, ported from `src/ui/firmamentWindow.js`: the star tree's sky (seven birthsigns, the combat
//! ring inside, the craft ring outside), its pan and zoom, the button bar, the side summary and a star's card.
//!
//! The tree's law (paths, points left, removals, build codes) is the rules crate's: the window asks through
//! [`FirmamentState`] and answers presses as [`FirmamentRequest`]s, keeping only its view. The refusal words are
//! here ([`Refusal::words`]) so the rules crate answers a kind. The sky is painted on a [`Canvas`] in the Enhanced
//! Plus colours; the glow, twinkle, bursts and the Grimoire dress are left out.

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};

use crate::canvas::{hex, Canvas, Pt, Rgba};
use crate::gate::Hud;
use crate::kit::{draw_art, in_rect, upload_image};

// ── The look ─────────────────────────────────────────────────────────────────────────────────────────────────

/// PLUS_SKY: the sky's colours on Enhanced Plus.
pub mod sky {
    use crate::canvas::{hex, Rgba};
    pub fn ground0() -> Rgba {
        hex(0x111827, 1.0)
    }
    pub fn ground1() -> Rgba {
        hex(0x04060a, 1.0)
    }
    pub fn star() -> Rgba {
        hex(0xd9d2c0, 1.0)
    }
    pub fn edge() -> Rgba {
        [122.0 / 255.0, 114.0 / 255.0, 96.0 / 255.0, 0.42]
    }
    pub fn edge_lit() -> Rgba {
        hex(0xd8432f, 1.0)
    }
    pub fn edge_path() -> Rgba {
        [216.0 / 255.0, 67.0 / 255.0, 47.0 / 255.0, 0.5]
    }
    pub fn edge_life() -> Rgba {
        [78.0 / 255.0, 127.0 / 255.0, 114.0 / 255.0, 0.45]
    }
    /// FRAME_TONES.groundButton.
    pub fn node() -> Rgba {
        hex(0x1c1f26, 1.0)
    }
    /// FRAME_TONES.stoneMid.
    pub fn rim() -> Rgba {
        hex(0x7a7260, 1.0)
    }
    pub fn rim_life() -> Rgba {
        hex(0x4e7f72, 1.0)
    }
    /// FRAME_TONES.brassHi.
    pub fn lit() -> Rgba {
        hex(0xf3cf86, 1.0)
    }
    /// FRAME_TONES.brass.
    pub fn lit_rim() -> Rgba {
        hex(0xc08a3e, 1.0)
    }
    pub fn lit_life() -> Rgba {
        hex(0x9fe8cc, 1.0)
    }
    pub fn lit_rim_life() -> Rgba {
        hex(0x2c7341, 1.0)
    }
    pub fn text() -> Rgba {
        hex(0xe9e4d9, 1.0)
    }
    pub fn text_dim() -> Rgba {
        hex(0x9a9486, 1.0)
    }
    pub fn text_lit() -> Rgba {
        hex(0xf3cf86, 1.0)
    }
    pub fn search() -> Rgba {
        hex(0x72f0d8, 1.0)
    }
    pub fn refuse() -> Rgba {
        hex(0xcf4a3a, 1.0)
    }
}

/// A star's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Small,
    Road,
    Notable,
    Keystone,
    /// A birthsign.
    Start,
}

impl NodeKind {
    /// NODE_R: the star's radius in sky units.
    pub fn radius(self) -> f64 {
        match self {
            NodeKind::Small | NodeKind::Road => 9.0,
            NodeKind::Notable => 16.0,
            NodeKind::Keystone => 25.0,
            NodeKind::Start => 30.0,
        }
    }
}

/// src/net/firmament/firmamentTree.js FIRM_RADII.life and .lifeKeystone: the craft ring and its keystones' radius.
pub const FIRM_RADIUS_LIFE: f64 = 900.0;
pub const FIRM_RADIUS_LIFE_KEYSTONE: f64 = 1290.0;
pub const Z_CEIL: f64 = 2.5;
pub const SKY_EDGE: f64 = FIRM_RADIUS_LIFE_KEYSTONE + 80.0;

/// A star of the sky (`FIRM_NODES`).
#[derive(Debug, Clone, PartialEq)]
pub struct FirmNode {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub kind: NodeKind,
    /// On the craft ring (`ring === 'life'`).
    pub life: bool,
    pub name: String,
}

/// A line between two stars (`FIRM_EDGES`), straight or an arc round `(cx, cy)` of radius `r`.
#[derive(Debug, Clone, PartialEq)]
pub struct FirmEdge {
    pub a: String,
    pub b: String,
    pub arc: Option<(f64, f64, f64)>,
}

/// Why a star cannot be learned (`refusalOf`), for [`Refusal::words`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Unknown,
    SignFirst,
    OtherSign,
    NoPath,
    Stars { need: i64, have: i64 },
    Points { need: i64, have: i64 },
}

impl Refusal {
    /// The window's words for the refusal.
    pub fn words(self) -> String {
        let pl = |n: i64, one: &str, many: &str| if n == 1 { one.to_string() } else { many.to_string() };
        match self {
            Refusal::Unknown => "Unknown star.".into(),
            Refusal::SignFirst => "Choose a birthsign first: one of the seven large stars.".into(),
            Refusal::OtherSign => {
                "You already have a birthsign. To change it, right-click yours to reset all stars.".into()
            }
            Refusal::NoPath => "Your stars have no path to this star.".into(),
            Refusal::Stars { need, have } => format!(
                "You need {need} {} and have {}. Craft points can only be spent on craft stars.",
                pl(need, "Star", "Stars"),
                have.max(0)
            ),
            Refusal::Points { need, have } => {
                format!("You need {need} {} and have {have}.", pl(need, "point", "points"))
            }
        }
    }
}

/// `kindWords`: the star's kind as its card says it.
pub fn kind_words(n: &FirmNode, serpent_centre: bool) -> String {
    let life = n.life;
    match n.kind {
        NodeKind::Start if serpent_centre => "Birthsign, in the center".into(),
        NodeKind::Start => "Birthsign".into(),
        NodeKind::Keystone => if life { "Craft keystone" } else { "Combat keystone" }.into(),
        NodeKind::Notable => if life { "Craft notable" } else { "Combat notable" }.into(),
        NodeKind::Road => format!("{} \u{b7} {}", if life { "Craft" } else { "Combat" }, n.name),
        NodeKind::Small => if life { "Craft star" } else { "Combat star" }.into(),
    }
}

/// A line of the summary or a card: its words, whether it is a cost, whether it is capped.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatLine {
    pub text: String,
    pub neg: bool,
    pub capped: bool,
}

/// A hovered star's card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tip {
    pub name: String,
    pub kind: String,
    pub lines: Vec<StatLine>,
    pub text: String,
    /// What a press would do, or why it cannot.
    pub foot: String,
    pub refused: bool,
}

/// What the window reads of the tree, the purse and the pending changes.
pub trait FirmamentState {
    fn nodes(&self) -> &[FirmNode];
    fn edges(&self) -> &[FirmEdge];
    /// The star is learned in the pending tree.
    fn held(&self, key: &str) -> bool;
    /// No birthsign chosen yet.
    fn choosing_sign(&self) -> bool;
    /// The pending birthsign's star.
    fn sign_key(&self) -> Option<String>;
    /// The stars a press on `key` would learn (pathTo), or would remove (refundTakes) when it is held.
    fn path_to(&self, key: &str) -> Vec<String>;
    fn refund_takes(&self, key: &str) -> Vec<String>;
    /// Stars left and held, craft points left and held.
    fn purse(&self) -> (i64, i64, i64, i64);
    /// The pending changes' count (added, removed and a new birthsign).
    fn changes(&self) -> usize;
    fn can_respec(&self) -> bool;
    /// The side panel: the birthsign's name and lore, then the combat and craft lines.
    fn summary(&self) -> (String, String, Vec<StatLine>, Vec<StatLine>);
    fn tip(&self, key: &str) -> Tip;
    /// The stars whose words hold `query` (two letters at least).
    fn matches(&self, query: &str) -> Vec<String>;
    /// FIRM-STATUS (firmamentWindow.js `statusText(firmamentStatus(..))`): whether the stars act now, and whether they
    /// do ('active'). None for a lab sky.
    fn status(&self) -> Option<(String, bool)> {
        None
    }
    /// Share: the pending tree's build code (firmamentLaw.js `buildCode`), None with no birthsign.
    fn build_code(&self) -> Option<String> {
        None
    }
    /// The last word the window said (firmamentWindow.js `say`: a loaded build, or why a code was refused), and
    /// whether it is good news.
    fn said(&self) -> Option<(String, bool)> {
        None
    }
}

/// What a press on the Firmament asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirmamentRequest {
    /// A left press on a star: learn it and the stars on the way (or choose it as the birthsign).
    Learn(String),
    /// A right press (or a long touch) on a learned star: remove it and what depends on it.
    Remove(String),
    /// Accept the pending stars; the caller shows the confirm box first, as the JS's Enter and Accept do.
    Accept,
    Discard,
    /// Respec; the caller confirms first.
    Respec,
    Share,
    /// openShare's Load: a pasted build code (firmamentWindow.js `loadBuild`).
    Load(String),
    /// Close; the caller asks again when changes are unaccepted (the JS's armed close).
    Close,
}

/// The bar's buttons, left to right after the title and the purse.
const BAR: [&str; 7] = ["Birthsign", "Summary", "Share", "Discard changes", "Respec", "Accept", "Close"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bar {
    Sign,
    Summary,
    Share,
    Discard,
    Respec,
    Accept,
    Close,
}

const BAR_ACTS: [Bar; 7] = [Bar::Sign, Bar::Summary, Bar::Share, Bar::Discard, Bar::Respec, Bar::Accept, Bar::Close];

/// The JS's seeded LCG (Numerical Recipes), for the dust.
pub fn seeded(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}

/// One mote of dust: its place, radius, alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dust {
    x: f64,
    y: f64,
    r: f64,
    a: f64,
}

/// The window: its view and hover. `w`, `h` are the window's size in pixels.
#[derive(Debug, Clone)]
pub struct FirmamentWindow {
    /// The pan (screen pixels from the centre) and the zoom (pixels a sky unit).
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub h: f64,
    pub side_open: bool,
    pub hover: Option<String>,
    pub query: String,
    drag: Option<(f64, f64, f64, f64, bool, bool)>,
    dust: Vec<Dust>,
    bar: Vec<([f64; 4], Bar)>,
    /// openShare's field for a pasted build code, while the box stands.
    pub share: Option<dfo_ui::widgets::TextInput>,
}

/// The most characters a pasted build code takes (CLIENT-DECIDES: well past any code buildCode mints).
pub const BUILD_CODE_MAX: usize = 400;

impl FirmamentWindow {
    /// The window fitted to its room (`fit`), the summary open on a wide screen.
    pub fn new(w: f64, h: f64) -> FirmamentWindow {
        let mut rnd = seeded(41214);
        let dust = (0..900)
            .map(|_| {
                let x = (rnd() - 0.5) * 3600.0;
                let y = (rnd() - 0.5) * 3600.0;
                let r = 0.6 + rnd() * 1.8;
                let a = 0.15 + rnd() * 0.55;
                let _p = rnd();
                Dust { x, y, r, a }
            })
            .collect();
        let mut f = FirmamentWindow {
            x: 0.0,
            y: 0.0,
            z: 0.35,
            w,
            h,
            side_open: w >= 760.0,
            hover: None,
            query: String::new(),
            drag: None,
            dust,
            bar: Vec::new(),
            share: None,
        };
        f.fit();
        f
    }

    fn room(&self) -> f64 {
        if self.side_open {
            (self.w - 320.0).max(320.0)
        } else {
            self.w
        }
    }

    /// The zoom's floor: the whole sky between the bar and the hint.
    pub fn z_floor(&self) -> f64 {
        (self.room().min(self.h - 240.0) / 2900.0).max(0.12)
    }

    fn bar_foot(&self) -> f64 {
        44.0
    }

    /// `fit`: the whole sky in the room left of the summary.
    pub fn fit(&mut self) {
        self.z = self.z_floor();
        self.x = (self.room() - self.w) / 2.0;
        self.y = (self.bar_foot() / 2.0).max(40.0);
    }

    /// `hold`: the zoom within its bounds and the pan within the sky's reach.
    pub fn hold(&mut self) {
        self.z = self.z.clamp(self.z_floor(), Z_CEIL);
        let reach = (FIRM_RADIUS_LIFE * self.z).max(SKY_EDGE * self.z - 0.35 * self.w.min(self.h));
        self.x = self.x.clamp(-reach, reach);
        self.y = self.y.clamp(-reach, reach);
    }

    pub fn to_sky(&self, sx: f64, sy: f64) -> Pt {
        ((sx - self.w / 2.0 - self.x) / self.z, (sy - self.h / 2.0 - self.y) / self.z)
    }

    pub fn to_screen(&self, x: f64, y: f64) -> Pt {
        (self.w / 2.0 + self.x + x * self.z, self.h / 2.0 + self.y + y * self.z)
    }

    /// `zoomAt`: zoom by `factor` keeping the sky under `(sx, sy)` still.
    pub fn zoom_at(&mut self, sx: f64, sy: f64, factor: f64) {
        let before = self.to_sky(sx, sy);
        self.z = (self.z * factor).clamp(self.z_floor(), Z_CEIL);
        let after = self.to_screen(before.0, before.1);
        self.x += sx - after.0;
        self.y += sy - after.1;
        self.hold();
    }

    /// The press ended without a release (the pointer left the window or lost its capture): drop the drag.
    pub fn cancel(&mut self) {
        self.drag = None;
    }

    /// The wheel, `delta_y` in pixels (see `heldmap::wheel_pixels`): `exp(-deltaY * 0.0015)` at the pointer.
    pub fn wheel(&mut self, sx: f64, sy: f64, delta_y: f64) {
        self.zoom_at(sx, sy, (-delta_y * 0.0015).exp());
    }

    /// `pick`: the star under the pointer, the nearest within its radius plus 6 screen pixels.
    pub fn pick(&self, s: &dyn FirmamentState, sx: f64, sy: f64) -> Option<String> {
        let at = self.to_sky(sx, sy);
        let mut best: Option<(&FirmNode, f64)> = None;
        for n in s.nodes() {
            let d = (n.x - at.0).hypot(n.y - at.1);
            if d < n.kind.radius() + 6.0 / self.z && best.is_none_or(|b| d < b.1) {
                best = Some((n, d));
            }
        }
        best.map(|b| b.0.key.clone())
    }

    /// `focusSign`: centre on the birthsign, clear of the summary panel; with no sign, the whole sky.
    pub fn focus_sign(&mut self, s: &dyn FirmamentState) {
        let nodes = s.nodes();
        let Some(n) = s.sign_key().and_then(|key| nodes.iter().find(|n| n.key == key)) else {
            self.fit();
            return;
        };
        self.z = self.z.max(0.75);
        self.x = -n.x * self.z - if self.side_open { 160.0 } else { 0.0 };
        self.y = -n.y * self.z + self.bar_foot() / 2.0;
        self.hold();
    }

    pub fn pointer_down(&mut self, s: &dyn FirmamentState, sx: f64, sy: f64, right: bool) -> Option<FirmamentRequest> {
        if let Some((_, act)) = self.bar.iter().find(|(r, _)| in_rect(*r, sx, sy)).copied() {
            return match act {
                Bar::Summary => {
                    self.side_open = !self.side_open;
                    None
                }
                Bar::Sign => {
                    self.focus_sign(s);
                    None
                }
                Bar::Share => {
                    self.share = Some(dfo_ui::widgets::TextInput::new("", BUILD_CODE_MAX));
                    Some(FirmamentRequest::Share)
                }
                Bar::Discard => Some(FirmamentRequest::Discard),
                Bar::Respec => Some(FirmamentRequest::Respec),
                Bar::Accept => Some(FirmamentRequest::Accept),
                Bar::Close => Some(FirmamentRequest::Close),
            };
        }
        self.drag = Some((sx, sy, self.x, self.y, false, right));
        None
    }

    pub fn pointer_move(&mut self, s: &dyn FirmamentState, sx: f64, sy: f64) {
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
                self.hover = None;
                return;
            }
        }
        self.hover = self.pick(s, sx, sy);
    }

    pub fn pointer_up(&mut self, s: &dyn FirmamentState, sx: f64, sy: f64) -> Option<FirmamentRequest> {
        let d = self.drag.take()?;
        if d.4 {
            return None;
        }
        let key = self.pick(s, sx, sy)?;
        Some(if d.5 { FirmamentRequest::Remove(key) } else { FirmamentRequest::Learn(key) })
    }

    /// A key with the character it typed: openShare's field takes it while it stands (Enter loads, Escape shuts
    /// the box), else [`FirmamentWindow::key`].
    pub fn key_typed(&mut self, s: &dyn FirmamentState, code: &str, ch: Option<char>) -> Option<FirmamentRequest> {
        let Some(field) = self.share.as_mut() else { return self.key(s, code) };
        match field.key(code, ch.filter(|c| !c.is_control())) {
            Some(dfo_ui::widgets::FieldAct::Submit(text)) => {
                self.share = None;
                let text = text.trim().to_string();
                (!text.is_empty()).then_some(FirmamentRequest::Load(text))
            }
            Some(dfo_ui::widgets::FieldAct::Cancel) => {
                self.share = None;
                None
            }
            None => None,
        }
    }

    /// The keys: Escape closes, Enter accepts, F centres the birthsign, + and - zoom, the arrows pan.
    pub fn key(&mut self, s: &dyn FirmamentState, code: &str) -> Option<FirmamentRequest> {
        match code {
            "Escape" => return Some(FirmamentRequest::Close),
            "Enter" => return Some(FirmamentRequest::Accept),
            "KeyF" => self.focus_sign(s),
            "Equal" | "NumpadAdd" => self.zoom_at(self.w / 2.0, self.h / 2.0, 1.25),
            "Minus" | "NumpadSubtract" => self.zoom_at(self.w / 2.0, self.h / 2.0, 0.8),
            "ArrowLeft" => self.x += 60.0,
            "ArrowRight" => self.x -= 60.0,
            "ArrowUp" => self.y += 60.0,
            "ArrowDown" => self.y -= 60.0,
            _ => return None,
        }
        self.hold();
        None
    }

    /// openShare's box under the bar: "Load a build code:" and the field.
    pub fn draw_share(&self, out: &mut Quads, font: &Font) {
        let Some(field) = &self.share else { return };
        let hud = Hud::new(self.w, self.h);
        let (bw, bh) = ((self.w - 32.0).min(520.0), 64.0);
        let (x, y) = (((self.w - bw) / 2.0).round(), self.bar_foot() + 12.0);
        hud.rect(out, x, y, bw, bh, [0.05, 0.05, 0.06, 0.95]);
        hud.frame(out, [x, y, bw, bh], 1.0, sky::rim());
        hud.text(out, font, "Load a build code (Enter loads, Escape closes):", x + 10.0, y + 6.0, 0.85, sky::text());
        field.draw(out, font, [x + 10.0, y + 30.0, bw - 20.0, 24.0], 1.0, true);
    }

    /// Paints the sky (ground, dust, lines, stars) at the window's size.
    pub fn paint_sky(&self, s: &dyn FirmamentState) -> UiImage {
        let mut c = Canvas::new(self.w as u32, self.h as u32);
        c.clear(sky::ground1());
        c.fill_circle((self.w / 2.0, self.h / 2.0), self.w.max(self.h) * 0.45, [0.067, 0.094, 0.153, 0.6]);
        let (px, py, z) = (self.x * 0.35, self.y * 0.35, 0.35 + self.z * 0.25);
        for d in &self.dust {
            let (x, y) = (self.w / 2.0 + px + d.x * z, self.h / 2.0 + py + d.y * z);
            if x < -4.0 || y < -4.0 || x > self.w + 4.0 || y > self.h + 4.0 {
                continue;
            }
            let st = sky::star();
            c.fill_circle((x, y), (d.r * 0.6).max(0.5), [st[0], st[1], st[2], d.a * 0.8]);
        }
        let nodes = s.nodes();
        let at = |k: &str| nodes.iter().find(|n| n.key == k);
        let hover = self.hover.as_deref();
        let preview: Vec<String> = match hover {
            Some(k) if !s.held(k) && !s.choosing_sign() => s.path_to(k),
            _ => Vec::new(),
        };
        let refund: Vec<String> = match hover {
            Some(k) if s.held(k) && at(k).is_some_and(|n| n.kind != NodeKind::Start) => s.refund_takes(k),
            _ => Vec::new(),
        };
        let pv = |k: &str| preview.iter().any(|p| p == k);
        let rf = |k: &str| refund.iter().any(|p| p == k);
        let line = |w: f64| (w * self.z).max(1.2);
        // the lines, dim first, then lit, then the path
        let mut layers: [Vec<(Vec<Pt>, Rgba, f64)>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for e in s.edges() {
            let (Some(a), Some(b)) = (at(&e.a), at(&e.b)) else { continue };
            let life = a.life && b.life;
            let (ha, hb) = (s.held(&e.a), s.held(&e.b));
            let pts = self.edge_points(a, b, e.arc);
            if ha && hb && !(rf(&e.a) || rf(&e.b)) {
                layers[1].push((pts, sky::edge_lit(), line(4.2)));
            } else if (ha || pv(&e.a)) && (hb || pv(&e.b)) && (pv(&e.a) || pv(&e.b)) {
                layers[2].push((pts, sky::edge_path(), line(3.4)));
            } else {
                layers[0].push((pts, if life { sky::edge_life() } else { sky::edge() }, line(2.2)));
            }
        }
        for layer in &layers {
            for (pts, col, w) in layer {
                c.stroke(pts, *w, *col);
            }
        }
        let matches =
            if self.query.trim().len() >= 2 { s.matches(&self.query.trim().to_lowercase()) } else { Vec::new() };
        for n in nodes {
            let (sx, sy) = self.to_screen(n.x, n.y);
            let r = n.kind.radius() * self.z;
            if sx < -r * 2.0 || sy < -r * 2.0 || sx > self.w + r * 2.0 || sy > self.h + r * 2.0 {
                continue;
            }
            let held = s.held(&n.key);
            let (path, refund) = (pv(&n.key), rf(&n.key));
            let fill = match (held, n.life) {
                (true, true) => sky::lit_life(),
                (true, false) => sky::lit(),
                _ => sky::node(),
            };
            let rim = match (held, n.life) {
                (true, true) => sky::lit_rim_life(),
                (true, false) => sky::lit_rim(),
                (false, true) => sky::rim_life(),
                (false, false) => sky::rim(),
            };
            let shape: Vec<Pt> = if n.kind == NodeKind::Keystone {
                (0..16)
                    .map(|i| {
                        let a = i as f64 / 16.0 * std::f64::consts::TAU;
                        let rr = if i % 2 == 1 { r * 0.78 } else { r * 1.12 };
                        (sx + rr * a.cos(), sy + rr * a.sin())
                    })
                    .collect()
            } else {
                crate::canvas::circle((sx, sy), r)
            };
            let fill = if path { [sky::edge_path()[0], sky::edge_path()[1], sky::edge_path()[2], 0.55] } else { fill };
            c.fill_poly(&shape, fill);
            let small = matches!(n.kind, NodeKind::Small | NodeKind::Road);
            c.stroke_ring(&shape, line(if small { 1.6 } else { 2.6 }), if refund { sky::refuse() } else { rim });
            if matches!(n.kind, NodeKind::Notable | NodeKind::Start) {
                c.stroke_circle((sx, sy), r + 5.0 * self.z, line(1.4), rim);
            }
            if n.kind == NodeKind::Start {
                let star: Vec<Pt> = (0..8)
                    .map(|i| {
                        let a = i as f64 / 8.0 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
                        let rr = if i % 2 == 1 { r * 0.25 } else { r * 0.7 };
                        (sx + rr * a.cos(), sy + rr * a.sin())
                    })
                    .collect();
                c.fill_poly(&star, if held { hex(0xfff7e0, 1.0) } else { rim });
            }
            if matches.contains(&n.key) {
                c.stroke_circle((sx, sy), r + 11.0 * self.z, line(2.4), sky::search());
            }
            if hover == Some(n.key.as_str()) {
                c.stroke_circle((sx, sy), r + 8.0 * self.z, line(2.0), sky::text_lit());
            }
        }
        c.image()
    }

    fn edge_points(&self, a: &FirmNode, b: &FirmNode, arc: Option<(f64, f64, f64)>) -> Vec<Pt> {
        let Some((cx, cy, r)) = arc else {
            return vec![self.to_screen(a.x, a.y), self.to_screen(b.x, b.y)];
        };
        let a0 = (a.y - cy).atan2(a.x - cx);
        let a1 = (b.y - cy).atan2(b.x - cx);
        let mut d = a1 - a0;
        while d > std::f64::consts::PI {
            d -= std::f64::consts::TAU;
        }
        while d < -std::f64::consts::PI {
            d += std::f64::consts::TAU;
        }
        let n = ((d.abs() * r * self.z / 6.0).ceil() as usize).clamp(2, 64);
        (0..=n)
            .map(|i| {
                let t = a0 + d * i as f64 / n as f64;
                self.to_screen(cx + r * t.cos(), cy + r * t.sin())
            })
            .collect()
    }

    /// Draws the window: the sky (painted and uploaded through `upload`), the bar, the summary, the card and the
    /// hint.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        s: &dyn FirmamentState,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) {
        let hud = Hud::new(self.w, self.h);
        let sky_art: Art = upload_image(&self.paint_sky(s), upload);
        let m = dfo_ui::native::Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
        draw_art(out, sky_art, m, [0.0, 0.0, self.w, self.h]);
        // the bar
        let bh = self.bar_foot();
        hud.rect(out, 0.0, 0.0, self.w, bh, [0.07, 0.07, 0.08, 0.92]);
        hud.rect(out, 0.0, bh - 1.0, self.w, 1.0, hex(0xc08a3e, 0.7));
        let ty = (bh - hud.line_h(font, 1.0)) / 2.0;
        self.bar.clear();
        let n = s.changes();
        let mut bx = self.w - 8.0;
        for (label, act) in BAR.iter().zip(BAR_ACTS).rev() {
            let label = if act == Bar::Accept && n > 0 { format!("Accept ({n})") } else { label.to_string() };
            let enabled = match act {
                Bar::Accept | Bar::Discard => n > 0,
                Bar::Respec => s.can_respec(),
                _ => true,
            };
            let bw = hud.text_w(font, &label, 0.9) + 14.0;
            bx -= bw;
            let r = [bx, 8.0, bw, bh - 16.0];
            hud.rect(
                out,
                r[0],
                r[1],
                r[2],
                r[3],
                if act == Bar::Accept && enabled { hex(0x5a3a14, 1.0) } else { sky::node() },
            );
            hud.frame(out, r, 1.0, sky::rim());
            let col = if enabled { sky::text() } else { sky::text_dim() };
            hud.text_c(out, font, &label, bx + bw / 2.0, r[1] + (r[3] - hud.line_h(font, 0.9)) / 2.0, 0.9, col);
            if enabled {
                self.bar.push((r, act));
            }
            bx -= 6.0;
        }
        // the title and purse take what the buttons leave, cut short on a narrow screen
        let mut x = 12.0;
        x += hud.text(out, font, "The Firmament", x, ty, 1.2, sky::text_lit()) + 16.0;
        let (sl, st, cl, ct) = s.purse();
        let stars = hud.fit(font, &format!("Stars {} of {st}", sl.max(0)), 1.0, (bx - x).max(0.0));
        x += hud.text(out, font, &stars, x, ty, 1.0, sky::text()) + 12.0;
        let craft = hud.fit(font, &format!("Craft {cl} of {ct}"), 1.0, (bx - x).max(0.0));
        hud.text(out, font, &craft, x, ty, 1.0, sky::lit_life());
        // the summary
        if self.side_open {
            let sw = 320.0;
            let sx = self.w - sw;
            hud.rect(out, sx, bh, sw, self.h - bh, [0.05, 0.05, 0.06, 0.88]);
            hud.rect(out, sx, bh, 1.0, self.h - bh, hex(0xc08a3e, 0.5));
            let (sign, lore, combat, life) = s.summary();
            let wrap = (sw - 24.0) / hud.u / 0.85;
            let mut y = bh + 12.0;
            let sign = if sign.is_empty() { "No birthsign chosen".to_string() } else { sign };
            let lore = if lore.is_empty() {
                "Click one of the seven large stars to choose your birthsign. The Serpent, in the center, can reach every part of the sky.".to_string()
            } else {
                lore
            };
            hud.text(out, font, &sign, sx + 12.0, y, 1.1, sky::text_lit());
            y += hud.line_h(font, 1.1) + 6.0;
            for l in dfo_ui::text::wrap_text(&font.fnt, &lore, wrap) {
                hud.text(out, font, &l, sx + 12.0, y, 0.85, sky::text_dim());
                y += hud.line_h(font, 0.85) + 2.0;
            }
            // FIRM-STATUS, then Share's build code
            let code = s.build_code().map(|c| format!("Build code: {c}"));
            let status = s.status();
            for (text, ok) in status.into_iter().chain(code.map(|c| (c, true))).chain(s.said()) {
                y += 4.0;
                for l in dfo_ui::text::wrap_text(&font.fnt, &text, wrap) {
                    hud.text(out, font, &l, sx + 12.0, y, 0.85, if ok { sky::text() } else { sky::refuse() });
                    y += hud.line_h(font, 0.85) + 2.0;
                }
            }
            for (head, lines, none) in [
                ("Combat", combat, "Nothing learned yet."),
                ("Crafting and trade", life, "Nothing learned yet. Craft stars are on the outer ring."),
            ] {
                y += 8.0;
                hud.text(out, font, head, sx + 12.0, y, 1.0, sky::text_lit());
                y += hud.line_h(font, 1.0) + 4.0;
                if lines.is_empty() {
                    for l in dfo_ui::text::wrap_text(&font.fnt, none, wrap) {
                        hud.text(out, font, &l, sx + 12.0, y, 0.85, sky::text_dim());
                        y += hud.line_h(font, 0.85) + 2.0;
                    }
                }
                for l in lines {
                    let t = if l.capped { format!("{} (capped)", l.text) } else { l.text };
                    hud.text(out, font, &t, sx + 12.0, y, 0.85, if l.neg { sky::refuse() } else { sky::text() });
                    y += hud.line_h(font, 0.85) + 2.0;
                }
            }
        }
        // the hovered star's card
        if let Some(key) = &self.hover {
            if let Some(n) = s.nodes().iter().find(|n| &n.key == key) {
                let tip = s.tip(key);
                let (px, py) = self.to_screen(n.x, n.y);
                draw_tip(out, font, hud, &tip, px, py);
            }
        }
        let hint = "Click a star to learn it and the stars on the way \u{b7} Right-click a learned star to remove it \u{b7} Drag to pan \u{b7} Scroll to zoom \u{b7} F: center on your birthsign";
        let hint = hud.fit(font, hint, 0.8, self.room() - 24.0);
        hud.text_c(out, font, &hint, self.room() / 2.0, self.h - hud.line_h(font, 0.8) - 10.0, 0.8, sky::text_dim());
    }
}

/// The card beside a hovered star, kept on the screen.
fn draw_tip(out: &mut Quads, font: &Font, hud: Hud, t: &Tip, sx: f64, sy: f64) {
    let w = 280.0;
    let wrap = (w - 20.0) / hud.u / 0.85;
    let mut lines: Vec<(String, f64, Rgba)> =
        vec![(t.name.clone(), 1.0, sky::text_lit()), (t.kind.clone(), 0.8, sky::text_dim())];
    for l in &t.lines {
        lines.push((l.text.clone(), 0.85, if l.neg { sky::refuse() } else { sky::text() }));
    }
    for (body, col) in [(&t.text, sky::text_dim()), (&t.foot, if t.refused { sky::refuse() } else { sky::text_lit() })]
    {
        for l in dfo_ui::text::wrap_text(&font.fnt, body, wrap) {
            lines.push((l, 0.85, col));
        }
    }
    let h = dfo_js::sum(lines.iter().map(|l| hud.line_h(font, l.1) + 3.0)) + 16.0;
    let mut x = sx + 18.0;
    let mut y = sy + 18.0;
    if x + w > hud.w - 8.0 {
        x = sx - w - 18.0;
    }
    if y + h > hud.h - 8.0 {
        y = (hud.h - h - 8.0).max(8.0);
    }
    let (x, mut y) = (x.max(8.0), y.max(8.0));
    hud.rect(out, x, y, w, h, [0.05, 0.05, 0.06, 0.95]);
    hud.frame(out, [x, y, w, h], 1.0, hex(0xc08a3e, 0.8));
    y += 8.0;
    for (t, s, c) in lines {
        hud.text(out, font, &hud.fit(font, &t, s, w - 20.0), x + 10.0, y, s, c);
        y += hud.line_h(font, s) + 3.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lcg_matches_the_js() {
        // s = (s * 1664525 + 1013904223) >>> 0 from 41214
        let mut r = seeded(41214);
        let first = r();
        let s = (41214u64 * 1664525 + 1013904223) % 4294967296;
        assert!((first - s as f64 / 4294967296.0).abs() < 1e-15);
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer() {
        let mut f = FirmamentWindow::new(1280.0, 720.0);
        (f.side_open, f.x, f.y) = (false, 0.0, 0.0);
        let before = f.to_sky(660.0, 380.0);
        f.zoom_at(660.0, 380.0, 1.5);
        let after = f.to_screen(before.0, before.1);
        assert!((after.0 - 660.0).abs() < 1e-6 && (after.1 - 380.0).abs() < 1e-6);
    }

    #[test]
    fn refusals_say_their_numbers() {
        assert_eq!(Refusal::Points { need: 1, have: 0 }.words(), "You need 1 point and have 0.");
        assert!(Refusal::Stars { need: 3, have: -1 }.words().starts_with("You need 3 Stars and have 0."));
    }
}
