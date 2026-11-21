//! The tavern's card faces, painted in code on a recorded canvas ([`Ctx`]): the Bay deck of the house game
//! ([`house`], src/render/cardFaces.js) and the faces of Iliac Hand ([`iliac`], src/render/iliacCardFaces.js). The art
//! is the port's own: paths and fills, no ARENA2 pixel. Daggerfall Unity has no card games, so the JS is the only
//! reference.

mod glyph;
mod glyphs;
pub mod house;
pub mod iliac;

pub use glyph::Step;

use crate::gambit_draw::canvas::Ctx;
use crate::makers::paint::Picture;

/// A painter's calls on a clear `w` x `h` canvas, replayed into a picture (RGBA, top row first).
pub fn picture(w: u32, h: u32, paint: impl FnOnce(&mut Ctx)) -> Picture {
    let mut ctx = Ctx::new();
    paint(&mut ctx);
    Picture { width: w, height: h, rgba: ctx.raster(w, h) }
}
