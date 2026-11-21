//! The 2D layer drawn over the 3D frame, ported from `src/ui` (the JS stays the source of truth).
//!
//! Everything a screen draws goes into a [`Quads`] list first, as the JS hands each rectangle to
//! `renderer.drawScreenQuad`: [`text`] lays out classic bitmap-font strings, [`native`] maps DFU's 320x200 screen onto
//! the window, [`hud`] builds the classic HUD from a [`hud::HudState`], and [`hit`] tests clicks against buttons.
//! The classic screens ([`menu`], [`charsheet`], [`inventory`], [`talk`], with [`msgbox`]) read their state through
//! traits and answer presses as intents for the caller. The map and book screens ([`automap`], [`travelmap`] with
//! [`finder`], [`journal`], [`spellbook`], [`book`]) do the same, and [`paperdoll`] composites the inventory's doll.
//! [`automapcam`] moves the automap's cameras and draws its player marker. The shop and setup screens ([`controls`],
//! [`shops`], [`trade`], with [`servicebox`]) keep the classic art; the DOM screens ([`settings`], [`guild`],
//! [`vendor`], [`levelup`]) are drawn with the [`page`] kit, and [`quest`] draws the tracker card and the notices.
//! [`gpu::UiRenderer`] then draws the list with wgpu over whatever the 3D renderer left in the target. It displays
//! what it is handed and decides nothing.

pub mod automap;
pub mod automapcam;
pub mod book;
pub mod charsheet;
pub mod controls;
pub mod finder;
pub mod gpu;
pub mod guild;
pub mod hit;
pub mod hud;
pub mod image;
pub mod inventory;
pub mod itemicon;
pub mod journal;
pub mod levelup;
pub mod locale_data;
pub mod menu;
pub mod msgbox;
pub mod native;
pub mod native_talk;
pub mod page;
pub mod panel_picture;
pub mod paperdoll;
pub mod quest;
pub mod servicebox;
pub mod settings;
pub mod settingsmap;
pub mod shops;
pub mod spellbook;
pub mod talk;
pub mod text;
pub mod trade;
pub mod transition_gate;
pub mod travelmap;
pub mod ui_pack;
pub mod vendor;
pub mod widgets;

/// A texture the [`gpu::UiRenderer`] holds, by upload order. `None` on a [`Quad`] is a solid colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TexId(pub u32);

/// One screen rectangle, as the JS `drawScreenQuad(tex, dst, src, color)` takes it: `x, y, w, h` in window pixels from
/// the top-left, `uv` = `[u0, v0, u1, v1]` with v down (textures are uploaded top row first), `color` the RGBA tint.
/// Textured quads follow the classic art law: a texel under half alpha is cut out and the rest is opaque, tinted by
/// `color`'s RGB. A solid quad blends by `color`'s alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    pub tex: Option<TexId>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub uv: [f64; 4],
    pub color: [f64; 4],
}

impl Quad {
    /// This textured quad on the soft-alpha arm: the texel's alpha blends (times the tint's) instead of the classic
    /// half-alpha cut. Carried as a negative tint alpha, so a solid quad never takes it.
    pub fn soft(mut self) -> Quad {
        self.color[3] = -self.color[3].abs().max(f64::MIN_POSITIVE);
        self
    }
}

/// The quads of one frame, drawn in order.
pub type Quads = Vec<Quad>;

pub const WHITE: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
pub const FULL_UV: [f64; 4] = [0.0, 0.0, 1.0, 1.0];

/// A quad cut to the window rect `clip` (`[x, y, w, h]`), its UVs cut with it; `None` when nothing is left. The
/// stand-in for the JS renderer's `setScreenScissor` over a scrolled panel.
pub fn clip_quad(q: Quad, clip: [f64; 4]) -> Option<Quad> {
    let (x0, y0) = (q.x.max(clip[0]), q.y.max(clip[1]));
    let (x1, y1) = ((q.x + q.w).min(clip[0] + clip[2]), (q.y + q.h).min(clip[1] + clip[3]));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let [u0, v0, u1, v1] = q.uv;
    let u = |x: f64| u0 + (u1 - u0) * (x - q.x) / q.w;
    let v = |y: f64| v0 + (v1 - v0) * (y - q.y) / q.h;
    Some(Quad { x: x0, y: y0, w: x1 - x0, h: y1 - y0, uv: [u(x0), v(y0), u(x1), v(y1)], ..q })
}
