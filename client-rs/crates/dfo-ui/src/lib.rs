//! The 2D layer drawn over the 3D frame, ported from `src/ui` (the JS stays the source of truth).
//!
//! Everything a screen draws goes into a [`Quads`] list first, as the JS hands each rectangle to
//! `renderer.drawScreenQuad`: [`text`] lays out classic bitmap-font strings, [`native`] maps DFU's 320x200 screen onto
//! the window, [`hud`] builds the classic HUD from a [`hud::HudState`], and [`hit`] tests clicks against buttons.
//! The classic screens ([`menu`], [`charsheet`], [`inventory`], [`talk`], with [`msgbox`]) read their state through
//! traits and answer presses as intents for the caller.
//! [`gpu::UiRenderer`] then draws the list with wgpu over whatever the 3D renderer left in the target. It displays
//! what it is handed and decides nothing.

pub mod charsheet;
pub mod gpu;
pub mod hit;
pub mod hud;
pub mod image;
pub mod inventory;
pub mod menu;
pub mod msgbox;
pub mod native;
pub mod talk;
pub mod text;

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

/// The quads of one frame, drawn in order.
pub type Quads = Vec<Quad>;

pub const WHITE: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
pub const FULL_UV: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
