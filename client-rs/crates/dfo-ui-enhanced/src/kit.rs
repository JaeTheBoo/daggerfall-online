//! The stone-and-brass kit (`src/ui/enhanced/enhancedFrame.js`) and the plain enhanced sheet's frames
//! (`src/ui/enhanced/enhancedStyle.js`), as quads. A surface is given a ROLE and the role says how it is painted and how it answers
//! a press, the same everywhere. Paint only: a role never changes a box's size, so a screen lays out once for both
//! dresses.
//!
//! Departures: CSS gradients are drawn as their bands (a two-stop fade is its mean colour); the window's 4px grain
//! checker (2% white) is left out; Stone's feTurbulence marble and grit are value noise of the same scale, alpha and
//! tone, drawn as solid cells (dfo-ui's textured quads are cut-out, so a soft-alpha picture cannot be laid).

use dfo_ui::{Quad, Quads, TexId, FULL_UV};

use crate::skin::{Dress, Skin};
use crate::tones::{alpha, c, frame as T, plus, tokens, Rgba, GOLD_SHADOW};

/// A box in window pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
    /// Grown by `d` on every side (negative shrinks).
    pub fn grow(&self, d: f64) -> Rect {
        Rect::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }
    pub fn inset(&self, d: f64) -> Rect {
        self.grow(-d)
    }
    pub fn shift(&self, dx: f64, dy: f64) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    /// A `w` x `h` box centred in this one, on whole pixels.
    pub fn centre(&self, w: f64, h: f64) -> Rect {
        Rect::new((self.x + (self.w - w) / 2.0).floor(), (self.y + (self.h - h) / 2.0).floor(), w, h)
    }
    /// The top `h` pixels and the rest.
    pub fn cut_top(&self, h: f64) -> (Rect, Rect) {
        (Rect::new(self.x, self.y, self.w, h), Rect::new(self.x, self.y + h, self.w, (self.h - h).max(0.0)))
    }
    /// The bottom `h` pixels and the rest.
    pub fn cut_bottom(&self, h: f64) -> (Rect, Rect) {
        (Rect::new(self.x, self.bottom() - h, self.w, h), Rect::new(self.x, self.y, self.w, (self.h - h).max(0.0)))
    }
    /// The left `w` pixels and the rest.
    pub fn cut_left(&self, w: f64) -> (Rect, Rect) {
        (Rect::new(self.x, self.y, w, self.h), Rect::new(self.x + w, self.y, (self.w - w).max(0.0), self.h))
    }
    /// The right `w` pixels and the rest.
    pub fn cut_right(&self, w: f64) -> (Rect, Rect) {
        (Rect::new(self.right() - w, self.y, w, self.h), Rect::new(self.x, self.y, (self.w - w).max(0.0), self.h))
    }
    /// `n` equal columns `gap` apart.
    pub fn columns(&self, n: usize, gap: f64) -> Vec<Rect> {
        let w = (self.w - gap * (n.saturating_sub(1)) as f64) / n.max(1) as f64;
        (0..n).map(|i| Rect::new(self.x + i as f64 * (w + gap), self.y, w, self.h)).collect()
    }
    /// `n` equal rows `gap` apart.
    pub fn rows(&self, n: usize, gap: f64) -> Vec<Rect> {
        let h = (self.h - gap * (n.saturating_sub(1)) as f64) / n.max(1) as f64;
        (0..n).map(|i| Rect::new(self.x, self.y + i as f64 * (h + gap), self.w, h)).collect()
    }
}

/// What a surface is (`FRAME_ROLES`). The kit owns how each role is painted in each state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// A whole floating window: carved stone frame, brass corner fittings, a solid ground, a hard drop.
    Window,
    /// A box inside a window (a card, a notice): a stone bevel and an engraved inner line.
    Panel,
    /// Something you press: a raised bevel, a lit top band and a drop.
    Button,
    /// The one press a screen is for: the button, in brass.
    Primary,
    /// A press that costs something: the button's edge in blood.
    Warn,
    /// A pickable cell in a dense grid: the button without the drop.
    Tile,
    /// A small readout that is never pressed.
    Chip,
    /// Something sunk into the surface (portraits, meters).
    Well,
    /// A typed field: a well with a dark ground, brass while focused.
    Input,
    /// The band that names a window: lit ground, groove beneath.
    Header,
    /// The band a window's actions stand on: groove above.
    Footer,
    /// A row's underline, engraved.
    Rule,
    /// A list line: a rule, with a brass mark on the chosen one.
    ListRow,
    /// A tab: a brass underline on the chosen one.
    Tab,
    /// The chosen option: banded green.
    Chosen,
}

/// A surface's state (`:hover`, `:active`, `.on`, `:disabled`, `:focus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    pub hover: bool,
    pub pressed: bool,
    pub on: bool,
    pub disabled: bool,
    pub focus: bool,
}

impl Look {
    pub const REST: Look = Look { hover: false, pressed: false, on: false, disabled: false, focus: false };
    pub fn on(on: bool) -> Look {
        Look { on, ..Look::REST }
    }
    pub fn disabled(disabled: bool) -> Look {
        Look { disabled, ..Look::REST }
    }
    fn lit(&self) -> bool {
        !self.disabled && (self.hover || self.focus)
    }
    fn sunk(&self) -> bool {
        !self.disabled && self.pressed
    }
}

/// The uploaded picture the kit draws with: `frame` is `frame_rgba()`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitArt {
    pub frame: TexId,
}

/// `BAND`: the 9-slice frame's side, in pixels.
pub const BAND: usize = 12;
/// `EDGE`: how many of BAND's pixels are the stone edge.
pub const EDGE: usize = 8;
/// `OUTSET`: how far the frame reaches outside the box.
pub const OUTSET: f64 = (EDGE - 2) as f64;
/// The frame picture's side (`BAND * 2 + 1`).
pub const FRAME_N: usize = BAND * 2 + 1;

/// `frameSvg()`: the window frame's pixels, row by row, `None` where the picture is clear.
pub fn frame_pixels() -> Vec<Option<&'static str>> {
    let lit = [T::OUTLINE, T::STONE_HI, T::STONE_LIT, T::STONE_MID, T::STONE_LO, T::OUTLINE, "#16140f", "#0c0d10"];
    let shade = [T::OUTLINE, T::STONE_DARK, T::STONE_DIM, "#443e31", "#4f4838", T::OUTLINE, T::STONE_LO, "#1c1a15"];
    const F: usize = 11; // the fitting: a square with a clipped inner corner
    let fitting = |i: usize, j: usize| -> Option<&'static str> {
        if i >= F || j >= F || i + j > F + 4 {
            return None;
        }
        if i == 0 || j == 0 || i == F - 1 || j == F - 1 || i + j == F + 4 {
            return Some(T::OUTLINE);
        }
        let r = 4; // the rivet, 3x3 with a lit pixel
        if (r..=r + 2).contains(&i) && (r..=r + 2).contains(&j) {
            if i == r + 1 && j == r + 1 {
                return Some(T::BRASS_HI);
            }
            return Some(if i == r || j == r { T::BRASS_DARK } else { T::BRASS_LO });
        }
        if i == 1 || j == 1 {
            return Some(T::BRASS_HI);
        }
        if i == F - 2 || j == F - 2 || i + j == F + 3 {
            return Some(T::BRASS_LO);
        }
        Some(T::BRASS)
    };
    let n = FRAME_N;
    let mut out = vec![None; n * n];
    for y in 0..n {
        for x in 0..n {
            let (in_l, in_r, in_t, in_b) = (x < BAND, x > BAND, y < BAND, y > BAND);
            let (dt, db, dl, dr) = (y, n - 1 - y, x, n - 1 - x);
            let px = if (in_l || in_r) && (in_t || in_b) {
                let (i, j) = (if in_t { dt } else { db }, if in_l { dl } else { dr });
                if let Some(f) = fitting(i, j) {
                    Some(f)
                } else if i < EDGE && j < EDGE {
                    // a mitre under the fitting's clipped corner
                    Some(if i <= j {
                        if in_t {
                            lit[i]
                        } else {
                            shade[i]
                        }
                    } else if in_l {
                        lit[j]
                    } else {
                        shade[j]
                    })
                } else if i < EDGE {
                    Some(if in_t { lit[i] } else { shade[i] })
                } else if j < EDGE {
                    Some(if in_l { lit[j] } else { shade[j] })
                } else {
                    None
                }
            } else if in_t {
                (dt < EDGE).then(|| lit[dt])
            } else if in_b {
                (db < EDGE).then(|| shade[db])
            } else if in_l {
                (dl < EDGE).then(|| lit[dl])
            } else if in_r {
                (dr < EDGE).then(|| shade[dr])
            } else {
                None
            };
            out[y * n + x] = px;
        }
    }
    out
}

/// The frame as RGBA bytes, `FRAME_N` square, for `UiRenderer::upload`.
pub fn frame_rgba() -> Vec<u8> {
    frame_pixels().into_iter().flat_map(|p| p.map_or([0u8; 4], |s| c(s).map(|v| (v * 255.0).round() as u8))).collect()
}

/// Smooth value noise in `[0, 1]`, tiling every `size` pixels: `octaves` layers from `cells` cells across.
fn value_noise(size: usize, cells: usize, octaves: u32, seed: u32) -> Vec<f64> {
    let hash = |x: usize, y: usize, o: u32| -> f64 {
        let mut h =
            (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed ^ o.wrapping_mul(0x9e37);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        ((h ^ (h >> 16)) & 0xffff) as f64 / 65535.0
    };
    let mut out = vec![0.0; size * size];
    let mut total = 0.0;
    for o in 0..octaves {
        let n = cells << o;
        let amp = 0.5f64.powi(o as i32);
        total += amp;
        for y in 0..size {
            for x in 0..size {
                let (fx, fy) = (x as f64 * n as f64 / size as f64, y as f64 * n as f64 / size as f64);
                let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
                let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
                let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                let g = |a: usize, b: usize| hash(a % n, b % n, o);
                let top = g(x0, y0) + (g(x0 + 1, y0) - g(x0, y0)) * sx;
                let bot = g(x0, y0 + 1) + (g(x0 + 1, y0 + 1) - g(x0, y0 + 1)) * sx;
                out[y * size + x] += amp * (top + (bot - top) * sy);
            }
        }
    }
    out.iter_mut().for_each(|v| *v /= total);
    out
}

/// Stone's marble (`MARBLE(1, 0.2)`, 220px tiles) and grit (`GRIT(0.55)`, 96px tiles) over `r`, as cells keyed on
/// window pixels so neighbouring surfaces share one rock: white veins up to 0.2 alpha in 16px cells, then dark
/// grains up to 0.55 alpha as 2px dots on a 6px grid where the fine noise is high.
/// shortcut: a full-screen Stone backdrop is ~15k solid quads a frame; upgrade to a soft-alpha tiled texture once
/// dfo-ui's pipeline can lay one.
fn stone(out: &mut Quads, r: Rect) {
    thread_local! {
        static NOISE: (Vec<f64>, Vec<f64>) = (value_noise(220, 5, 5, 7), value_noise(96, 48, 2, 3));
    }
    NOISE.with(|(marble, grit)| {
        let cell = 16.0;
        let mut y = (r.y / cell).floor() * cell;
        while y < r.bottom() {
            let mut x = (r.x / cell).floor() * cell;
            while x < r.right() {
                let v = marble[(y.rem_euclid(220.0) as usize) * 220 + x.rem_euclid(220.0) as usize];
                let c = Rect::new(
                    x.max(r.x),
                    y.max(r.y),
                    (x + cell).min(r.right()) - x.max(r.x),
                    (y + cell).min(r.bottom()) - y.max(r.y),
                );
                fill(out, c, [1.0, 1.0, 1.0, (v - 0.35).max(0.0) * 0.2 / 0.65 * 1.6]);
                x += cell;
            }
            y += cell;
        }
        let mut y = (r.y / 6.0).floor() * 6.0;
        while y < r.bottom() - 2.0 {
            let mut x = (r.x / 6.0).floor() * 6.0;
            while x < r.right() - 2.0 {
                let v = grit[(y.rem_euclid(96.0) as usize) * 96 + x.rem_euclid(96.0) as usize];
                if v > 0.62 && x >= r.x && y >= r.y {
                    fill(out, Rect::new(x, y, 2.0, 2.0), [0.0, 0.0, 0.0, v * 0.55]);
                }
                x += 6.0;
            }
            y += 6.0;
        }
    });
}

/// Four border colours, top right bottom left, as the JS writes a bevel.
type Bevel = [&'static str; 4];
const RAISED: Bevel = [T::STONE_LIT, T::STONE_DIM, T::STONE_DARK, T::STONE_MID];
const RAISED_SOFT: Bevel = [T::STONE_MID, "#2e2a21", T::STONE_DARK, T::STONE_LO];
const SUNK: Bevel = [T::STONE_DARK, T::STONE_MID, T::STONE_LIT, T::STONE_DIM];
const BRASS: Bevel = [T::BRASS_HI, T::BRASS_LO, "#5c3f1a", T::BRASS];
const BLOOD: Bevel = ["#e0584a", "#5a130f", "#3d0d0a", "#b83a2e"];
const BLOOD_HI: Bevel = ["#ff8a76", "#7a1d16", "#5a130f", "#e0584a"];
const BLOOD_SUNK: Bevel = ["#3d0d0a", "#b83a2e", "#e0584a", "#5a130f"];
const INPUT_FOCUS: Bevel = [T::BRASS_LO, T::BRASS, T::BRASS_HI, T::BRASS_LO];
const DISABLED_EDGE: &str = "rgba(125,116,96,0.3)";

/// How a word on a surface is coloured: the ink, and either an outline (Plus) or a drop shadow (plain).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub color: Rgba,
    pub shadow: Option<Rgba>,
    pub outline: bool,
}

/// Paints roles for one dress.
#[derive(Debug, Clone, Copy)]
pub struct Kit {
    pub dress: Dress,
    pub art: Option<KitArt>,
}

fn fill(out: &mut Quads, r: Rect, color: Rgba) {
    if r.w > 0.0 && r.h > 0.0 && color[3] > 0.0 {
        out.push(Quad { tex: None, x: r.x, y: r.y, w: r.w, h: r.h, uv: FULL_UV, color });
    }
}

/// A `width`-pixel border inside `r`, one colour a side (top and bottom run the full width).
fn border(out: &mut Quads, r: Rect, width: f64, sides: [Rgba; 4]) {
    fill(out, Rect::new(r.x, r.y, r.w, width), sides[0]);
    fill(out, Rect::new(r.right() - width, r.y + width, width, r.h - 2.0 * width), sides[1]);
    fill(out, Rect::new(r.x, r.bottom() - width, r.w, width), sides[2]);
    fill(out, Rect::new(r.x, r.y + width, width, r.h - 2.0 * width), sides[3]);
}

fn bevel(out: &mut Quads, r: Rect, b: Bevel) {
    border(out, r, 2.0, b.map(c));
}

/// A 1px ring just outside `r` (`0 0 0 1px`).
fn ring(out: &mut Quads, r: Rect, color: Rgba) {
    border(out, r.grow(1.0), 1.0, [color; 4]);
}

/// A drop (`dx dy 0 spread`) under `r`.
fn drop(out: &mut Quads, r: Rect, d: f64, spread: f64, color: Rgba) {
    fill(out, r.grow(spread).shift(d, d), color);
}

impl Kit {
    pub fn new(dress: Dress, art: Option<KitArt>) -> Kit {
        Kit { dress, art }
    }

    fn plus(&self) -> bool {
        self.dress.skin == Skin::EnhancedPlus
    }

    /// A theme colour if this Plus theme writes one, else the kit's own.
    fn th(&self, pick: impl Fn(&crate::skin::PlusTheme) -> Option<&'static str>, kit: &'static str) -> Rgba {
        c(pick(self.dress.theme).unwrap_or(kit))
    }

    /// Stone's grit and marble over a ground.
    fn texture(&self, out: &mut Quads, r: Rect) {
        if self.dress.theme.textured {
            stone(out, r);
        }
    }

    /// Paints `role` over `r` in state `look`, ground first, then edges.
    pub fn paint(&self, out: &mut Quads, role: Role, r: Rect, look: Look) {
        if self.plus() {
            self.paint_plus(out, role, r, look)
        } else {
            self.paint_plain(out, role, r, look)
        }
    }

    /// The 9-slice frame drawn at 1:1 over `outer`.
    fn frame(&self, out: &mut Quads, outer: Rect) {
        let Some(art) = self.art else {
            // no picture uploaded (a test): the lit bevel stands in
            return bevel(out, outer.inset(1.0), RAISED);
        };
        let (b, n) = (BAND as f64, FRAME_N as f64);
        let xs = [(outer.x, b, 0.0, b), (outer.x + b, outer.w - 2.0 * b, b, 1.0), (outer.right() - b, b, b + 1.0, b)];
        let ys = [(outer.y, b, 0.0, b), (outer.y + b, outer.h - 2.0 * b, b, 1.0), (outer.bottom() - b, b, b + 1.0, b)];
        for (i, &(y, h, sy, sh)) in ys.iter().enumerate() {
            for (j, &(x, w, sx, sw)) in xs.iter().enumerate() {
                if i == 1 && j == 1 {
                    continue; // border-image without `fill`: the middle is the ground's
                }
                if w > 0.0 && h > 0.0 {
                    out.push(Quad {
                        tex: Some(art.frame),
                        x,
                        y,
                        w,
                        h,
                        uv: [sx / n, sy / n, (sx + sw) / n, (sy + sh) / n],
                        color: [1.0; 4],
                    });
                }
            }
        }
    }

    fn paint_plus(&self, out: &mut Quads, role: Role, r: Rect, look: Look) {
        let outline = c(T::OUTLINE);
        let lit_band = |out: &mut Quads, r: Rect| {
            fill(out, Rect::new(r.x, r.y, r.w, 2.0), c("rgba(255,255,255,0.08)"));
            fill(out, Rect::new(r.x, r.bottom() - 3.0, r.w, 3.0), c("rgba(0,0,0,0.32)"));
        };
        match role {
            Role::Window => {
                drop(out, r, 4.0, OUTSET, c("rgba(0,0,0,0.42)"));
                fill(out, r, self.th(|t| t.ground, T::GROUND));
                self.texture(out, r);
                self.frame(out, r.grow(OUTSET));
            }
            Role::Panel => {
                drop(out, r, 3.0, 1.0, c("rgba(0,0,0,0.4)"));
                ring(out, r, outline);
                fill(out, r, self.th(|t| t.panel, T::GROUND_PANEL));
                self.texture(out, r);
                fill(out, Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, 2.0), c("rgba(255,255,255,0.04)"));
                border(out, r.inset(2.0), 1.0, [c("rgba(5,6,8,0.75)"); 4]);
                bevel(out, r, RAISED);
            }
            Role::Button | Role::Primary | Role::Warn => {
                if look.disabled {
                    ring(out, r, c("rgba(5,6,8,0.6)"));
                    fill(out, r, c("rgba(12,14,18,0.6)"));
                    return border(out, r, 2.0, [c(DISABLED_EDGE); 4]);
                }
                let r = if look.sunk() { r.shift(1.0, 1.0) } else { r };
                if !look.sunk() {
                    drop(out, r, 2.0, 1.0, c("rgba(0,0,0,0.45)"));
                }
                ring(out, r, outline);
                let lit = look.lit() || (role == Role::Button && look.on);
                let ground = match role {
                    Role::Warn if lit => c("#321b19"),
                    Role::Warn => c("#241514"),
                    Role::Primary if self.dress.theme.button.is_none() && lit => c("#3a2e1c"),
                    Role::Primary if self.dress.theme.button.is_none() => c("#2a2217"),
                    _ if lit => self.th(|t| t.button_hi, T::GROUND_BUTTON_HI),
                    _ => self.th(|t| t.button, T::GROUND_BUTTON),
                };
                fill(out, r, ground);
                self.texture(out, r);
                lit_band(out, r);
                if look.sunk() {
                    fill(out, Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, 2.0), c("rgba(0,0,0,0.5)"));
                    fill(out, Rect::new(r.x + 2.0, r.y + 4.0, 2.0, r.h - 6.0), c("rgba(0,0,0,0.5)"));
                }
                let edge = match role {
                    Role::Warn if look.sunk() => BLOOD_SUNK,
                    Role::Warn if lit => BLOOD_HI,
                    Role::Warn => BLOOD,
                    _ if look.sunk() => SUNK,
                    Role::Primary => BRASS,
                    _ if lit => BRASS,
                    _ => RAISED,
                };
                bevel(out, r, edge);
            }
            Role::Tile => {
                ring(out, r, outline);
                fill(out, r, self.th(|t| t.button, "rgba(12,14,18,0.6)"));
                self.texture(out, r);
                if look.on {
                    fill(out, r, c("rgba(192,138,62,0.08)"));
                    fill(out, Rect::new(r.x, r.y, r.w, 2.0), c("rgba(243,207,134,0.14)"));
                } else {
                    fill(out, Rect::new(r.x, r.y, r.w, 2.0), c("rgba(255,255,255,0.06)"));
                }
                let edge = if look.sunk() {
                    SUNK
                } else if look.on || look.lit() {
                    BRASS
                } else {
                    RAISED_SOFT
                };
                bevel(out, r, edge);
            }
            Role::Chip => {
                drop(out, r, 2.0, 1.0, c("rgba(0,0,0,0.35)"));
                ring(out, r, outline);
                fill(out, r, self.th(|t| t.chip, T::GROUND_CHIP));
                self.texture(out, r);
                bevel(out, r, RAISED_SOFT);
            }
            Role::Well | Role::Input => {
                ring(out, r, outline);
                if role == Role::Input {
                    fill(out, r, self.th(|t| t.input, "rgba(4,5,7,0.7)"));
                }
                fill(out, Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, 2.0), c("rgba(0,0,0,0.5)"));
                fill(out, Rect::new(r.x + 2.0, r.y + 4.0, 2.0, r.h - 6.0), c("rgba(0,0,0,0.5)"));
                bevel(out, r, if role == Role::Input && look.focus { INPUT_FOCUS } else { SUNK });
            }
            Role::Header => {
                fill(out, r, c("rgba(255,255,255,0.035)"));
                fill(out, Rect::new(r.x, r.y, r.w, 1.0), c("rgba(255,255,255,0.05)"));
                fill(out, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), outline);
                fill(out, Rect::new(r.x, r.bottom(), r.w, 1.0), c(T::GROOVE));
            }
            Role::Footer => {
                fill(out, r, c("rgba(0,0,0,0.2)"));
                fill(out, Rect::new(r.x, r.y, r.w, 1.0), outline);
                fill(out, Rect::new(r.x, r.y + 1.0, r.w, 1.0), c(T::GROOVE));
            }
            Role::Rule | Role::ListRow => {
                if role == Role::ListRow && (look.on || look.lit()) {
                    let mark = if look.on { c(T::BRASS) } else { c("rgba(192,138,62,0.45)") };
                    fill(out, Rect::new(r.x, r.y, 2.0, r.h - 1.0), mark);
                }
                fill(out, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c("rgba(5,6,8,0.6)"));
                fill(out, Rect::new(r.x, r.bottom(), r.w, 1.0), c("rgba(163,152,128,0.13)"));
            }
            Role::Tab => {
                if look.on {
                    fill(out, r, c("rgba(192,138,62,0.08)"));
                    fill(out, Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), c(T::BRASS));
                } else if look.lit() {
                    fill(out, Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), c("rgba(192,138,62,0.4)"));
                }
            }
            Role::Chosen => {
                ring(out, r, outline);
                fill(out, r, c("#2f8a4f"));
                fill(out, Rect::new(r.x, r.y, r.w, 1.0), c("#5fc27c"));
                fill(out, Rect::new(r.x, r.y + 1.0, r.w, 2.0), c("#3a9a5a"));
                fill(out, Rect::new(r.x, r.bottom() - 3.0, r.w, 3.0), c("#216b3b"));
            }
        }
    }

    /// `.px-gem`: a brass diamond centred on a corner point.
    fn gem(out: &mut Quads, x: f64, y: f64) {
        let brass = c(tokens::BRASS);
        for (dx, dy) in [
            (0.0, 0.0),
            (0.0, -4.0),
            (0.0, 4.0),
            (-4.0, 0.0),
            (4.0, 0.0),
            (-2.0, -2.0),
            (2.0, -2.0),
            (-2.0, 2.0),
            (2.0, 2.0),
        ] {
            fill(out, Rect::new(x + dx - 1.0, y + dy - 1.0, 2.0, 2.0), brass);
        }
    }

    fn paint_plain(&self, out: &mut Quads, role: Role, r: Rect, look: Look) {
        let iron = c(tokens::IRON);
        let brass = c(tokens::BRASS);
        match role {
            Role::Window => {
                fill(out, r, c(tokens::WIN_GROUND));
                border(out, r, 2.0, [c(tokens::FRAME_EDGE); 4]);
                for (x, y) in [(r.x, r.y), (r.right(), r.y), (r.x, r.bottom()), (r.right(), r.bottom())] {
                    Kit::gem(out, x, y);
                }
            }
            Role::Panel | Role::Chip => {
                fill(out, r, c(tokens::CARD_GROUND));
                border(out, r, 1.0, [iron; 4]);
            }
            Role::Button | Role::Primary | Role::Warn => {
                let edge = if look.disabled {
                    c(DISABLED_EDGE)
                } else if role == Role::Warn {
                    c(tokens::BLOOD)
                } else if role == Role::Primary || look.lit() || look.on || look.sunk() {
                    brass
                } else {
                    c(tokens::ACT_EDGE)
                };
                if look.sunk() {
                    fill(out, r, c("rgba(192,138,62,0.08)"));
                }
                border(out, r, 2.0, [edge; 4]);
            }
            Role::Tile => {
                fill(out, r, c("rgba(14,16,19,0.6)"));
                border(out, r, 1.0, [if look.on || look.lit() { brass } else { iron }; 4]);
            }
            Role::Well | Role::Input => {
                fill(out, r, c("rgba(0,0,0,0.35)"));
                let edge = if look.focus { brass } else { c(tokens::ACT_EDGE) };
                border(out, r, 2.0, [edge; 4]);
            }
            Role::Header => fill(out, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), iron),
            Role::Footer => fill(out, Rect::new(r.x, r.y, r.w, 1.0), iron),
            Role::Rule => fill(out, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), iron),
            Role::ListRow => {
                if look.on {
                    fill(out, r, c(tokens::CARD_GROUND));
                    fill(out, Rect::new(r.x, r.y, 2.0, r.h), brass);
                }
                fill(out, Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), iron);
            }
            Role::Tab => {
                if look.on {
                    fill(out, Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), brass);
                }
            }
            Role::Chosen => {
                fill(out, r, c(tokens::EMERALD));
                border(out, r, 1.0, [c(tokens::VERDIGRIS); 4]);
            }
        }
    }

    /// A meter's fill (`r` is the filled part). Plus bands it like the vitals: lit top, shaded foot, a lit leading
    /// edge.
    pub fn meter(&self, out: &mut Quads, r: Rect, color: Rgba) {
        fill(out, r, color);
        if self.plus() && r.w >= 2.0 {
            fill(out, Rect::new(r.x, r.y, r.w, 2.0), c("rgba(255,255,255,0.28)"));
            fill(out, Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), c("rgba(0,0,0,0.35)"));
            fill(out, Rect::new(r.right() - 2.0, r.y, 2.0, r.h), c("rgba(255,255,255,0.4)"));
        }
    }

    /// The page behind a full screen: the theme's ink under Plus, `--ink` under plain.
    pub fn backdrop(&self, out: &mut Quads, r: Rect) {
        let ink = if self.plus() { self.th(|t| t.ink, tokens::INK) } else { c(tokens::INK) };
        fill(out, r, ink);
        if self.plus() {
            self.texture(out, r);
        }
    }

    /// A flat fill, for a screen's own colours (a swatch, a bar's channel).
    pub fn fill(&self, out: &mut Quads, r: Rect, color: Rgba) {
        fill(out, r, color);
    }

    /// The ink a word on `role` takes in state `look`.
    pub fn ink(&self, role: Role, look: Look) -> Ink {
        let gold = c(T::GOLD);
        let lit = look.lit() || look.on;
        if self.plus() {
            let color = match role {
                _ if look.disabled => c("rgba(226,220,205,0.45)"),
                Role::Warn if lit => c("#fff3ee"),
                Role::Warn => c("#f4dfd8"),
                Role::Primary => c(T::BRASS_HI),
                Role::Chosen => c("#f2fbe8"),
                Role::Tab | Role::ListRow if look.on => c(T::BRASS_HI),
                Role::Button | Role::Tile | Role::Tab | Role::ListRow if lit => gold,
                Role::Header => c(T::BRASS_HI),
                Role::Chip | Role::Well | Role::Rule | Role::Tab => c(plus::STONE_DIM),
                _ => c(plus::STONE_WORD),
            };
            Ink { color, shadow: Some(c("rgba(0,0,0,0.7)")), outline: true }
        } else {
            let (color, shadow) = match role {
                _ if look.disabled => (c("rgba(125,116,96,0.45)"), None),
                Role::Primary | Role::Button | Role::Warn | Role::Tile | Role::ListRow | Role::Tab if lit => {
                    (gold, Some(c(GOLD_SHADOW)))
                }
                Role::Primary => (gold, Some(c(GOLD_SHADOW))),
                Role::Tab | Role::ListRow if look.on => (c(tokens::BRASS), None),
                Role::Button | Role::Warn => (c(tokens::ACT_WORD), Some(c("rgba(0,0,0,0.8)"))),
                Role::Header => (c(tokens::BRASS), None),
                Role::Chip | Role::Tile | Role::Rule | Role::Tab | Role::ListRow => (c(tokens::DIM), None),
                _ => (c(tokens::BONE), None),
            };
            Ink { color, shadow, outline: false }
        }
    }

    /// The body text's ink on a window (`--bone` plain, the stone word under Plus).
    pub fn body(&self) -> Ink {
        self.ink(Role::Window, Look::REST)
    }

    /// The quiet text's ink (`--dim` plain, `STONE_DIM` under Plus).
    pub fn dim(&self) -> Ink {
        Ink { color: c(if self.plus() { plus::STONE_DIM } else { tokens::DIM }), ..self.body() }
    }

    /// A lit word: DFU's yellow, the hover colour of both dresses.
    pub fn gold(&self) -> Ink {
        Ink { color: c(T::GOLD), shadow: Some(c(GOLD_SHADOW)), ..self.body() }
    }

    /// The same ink in another colour (a rarity, a warning).
    pub fn tinted(&self, color: Rgba) -> Ink {
        Ink { color, ..self.body() }
    }

    /// The brass word (a heading).
    pub fn brass(&self) -> Ink {
        self.ink(Role::Header, Look::REST)
    }

    /// Translucent black over the world, under a modal window.
    pub fn veil(&self, out: &mut Quads, r: Rect) {
        fill(out, r, alpha(c(tokens::INK), 0.55));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::Dress;

    #[test]
    fn frame_corners_are_brass_fittings_and_edges_stone() {
        let px = frame_pixels();
        assert_eq!(px.len(), FRAME_N * FRAME_N);
        assert_eq!(px[0], Some(T::OUTLINE));
        assert_eq!(px[FRAME_N + 1], Some(T::BRASS_HI));
        // the top edge's middle column, outside in: the lit bevel, then clear past EDGE
        let col: Vec<_> = (0..BAND).map(|y| px[y * FRAME_N + BAND]).collect();
        assert_eq!(col[1], Some(T::STONE_HI));
        assert_eq!(col[EDGE], None);
    }

    #[test]
    fn a_role_never_paints_outside_its_reach() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            let kit = Kit::new(Dress::new(skin, None), None);
            let r = Rect::new(100.0, 100.0, 80.0, 30.0);
            for role in [Role::Panel, Role::Button, Role::Tile, Role::Chip, Role::Well, Role::Header, Role::Footer] {
                for look in [Look::REST, Look { hover: true, ..Look::REST }, Look { pressed: true, ..Look::REST }] {
                    let mut out = Quads::new();
                    kit.paint(&mut out, role, r, look);
                    for q in &out {
                        assert!(q.x >= r.x - 2.0 && q.y >= r.y - 2.0, "{role:?} {skin:?}");
                        assert!(q.x + q.w <= r.right() + 5.0 && q.y + q.h <= r.bottom() + 5.0, "{role:?} {skin:?}");
                    }
                }
            }
        }
    }
}
