//! One still label over a head (src/ui/namePlate.js): the plate the world's name layer moves over every head, built
//! once for a stage that hangs a player's own over their figure (the character slots). It is the name layer's own
//! draw for a single head at full strength: the title above in its paint, the Renown, the name and the glyphs.
//!
//! Departure: the DOM face's Pixelify text and the title's flame are not drawn; the bitmap font is.

use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_social::names::{NameLayer, NamePoint};

/// A peer's words as a token carries them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Peer {
    pub name: String,
    pub renown: Option<u32>,
    pub title: Option<String>,
    pub title_words: Option<String>,
    pub glyphs: Vec<String>,
}

/// `namePlateNode`: the plate for `peer` with its foot centred on window point `(x, y)`, at `scale` (window pixels a
/// font pixel).
pub fn draw_name_plate(out: &mut Quads, font: &Font, peer: &Peer, x: f64, y: f64, scale: f64) {
    let point = NamePoint {
        id: "plate".into(),
        name: peer.name.clone(),
        x,
        y,
        scale: 1.0,
        renown: peer.renown,
        title: peer.title.clone(),
        title_words: peer.title_words.clone(),
        glyphs: peer.glyphs.clone(),
        near: true,
        ..NamePoint::default()
    };
    NameLayer::default().draw(out, font, &[point], 0.0, scale, &|_| None);
}
