//! Port of src/render/gambitTableDraw.js: King's Gambit's pieces drawn on the cloth - the atlases and the mat painted
//! ([`paint`]), the models built ([`models`]), the poses laid as matrices ([`poses`]) and a frame's meshes, uploads and
//! draws as data the dfo-render seam takes ([`frame`]).
//!
//! Left to the host: the atlas's card pictures (render/iliacCardFaces.js `paintIliacCard` and render/cardFaces.js
//! `paintFace`, not ported) come in as one picture a cell ([`paint::gambit_atlas`]); the GPU calls (createMesh,
//! uploadTexture, drawMesh) are the host's, read off [`frame::GambitFrame`]. The pictures here are painted through a
//! recorded canvas ([`canvas`]): its calls match the JS's call for call, its pixels are tiny-skia's.

pub mod canvas;
pub mod frame;
pub mod models;
pub mod paint;
pub mod poses;
pub mod text;

use dfo_arena::gambit::law::kg_roster;
use std::sync::OnceLock;

/// GAMBIT_ARCHIVE: the JS's 'kings-gambit' archive, as the number the seam keys textures by.
pub const GAMBIT_ARCHIVE: u32 = 38371;
/// The archive's records (the JS's names: 'atlas', 'atlas-hurt', 'atlas-glow', 'mat', 'fx').
pub const GAMBIT_ATLAS: u32 = 0;
pub const GAMBIT_ATLAS_HURT: u32 = 1;
pub const GAMBIT_ATLAS_GLOW: u32 = 2;
pub const GAMBIT_MAT: u32 = 3;
pub const GAMBIT_FX: u32 = 4;

/// A record's JS name.
pub fn gambit_record_name(record: u32) -> &'static str {
    ["atlas", "atlas-hurt", "atlas-glow", "mat", "fx"].get(record as usize).copied().unwrap_or("")
}

/// The atlas: the roster's pictures in its order, the four Kings, then the back - each a cell of the card's shape.
pub const GAMBIT_CELL_W: u32 = 64;
pub const GAMBIT_CELL_H: u32 = 90;
pub const GAMBIT_ATLAS_COLS: u32 = 10;
pub const GAMBIT_MAT_CELL_PX: u32 = 32;

/// GAMBIT_ATLAS_KEYS: `u<id>` a roster unit, `k0`..`k3` the Kings, `back`.
pub fn gambit_atlas_keys() -> &'static [String] {
    static KEYS: OnceLock<Vec<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut k: Vec<String> = kg_roster().iter().map(|u| format!("u{}", u.id)).collect();
        k.extend(["k0", "k1", "k2", "k3", "back"].map(String::from));
        k
    })
}
pub const GAMBIT_ATLAS_W: u32 = GAMBIT_CELL_W * GAMBIT_ATLAS_COLS;
/// GAMBIT_ATLAS_H: as many rows as the keys fill.
pub fn gambit_atlas_h() -> u32 {
    GAMBIT_CELL_H * (gambit_atlas_keys().len() as u32).div_ceil(GAMBIT_ATLAS_COLS)
}

/// GAMBIT_INKS: the kit's outline, bone, dark stone, brass and blood.
pub mod inks {
    pub const OUTLINE: &str = "#050608";
    pub const BONE: &str = "#e9e4d9";
    pub const STONE: &str = "#2b2a2e";
    pub const BRASS: &str = "#f3cf86";
    pub const BRASS_LO: &str = "#c9a24a";
    pub const BLOOD: &str = "#b83a2e";
}

/// A piece's health bar: its gap over the card's top (m) and its height (a share of the cell).
pub const GAMBIT_BAR_GAP: f64 = 0.006;
pub const GAMBIT_BAR_H: f64 = 0.08;
/// The hit's red flash and the potion's green glow: the tint and its share.
pub const GAMBIT_HURT_TINT: (&str, f64) = ("#d0281e", 0.5);
pub const GAMBIT_GLOW_TINT: (&str, f64) = ("#46d25a", 0.45);

/// The atlas a piece's card is drawn from this frame (GAMBIT_REMAP_HURT / GAMBIT_REMAP_GLOW: the atlas's record
/// swapped for its tint's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remap {
    Hurt,
    Glow,
}
impl Remap {
    /// The record drawn in the atlas's place.
    pub fn record(self) -> u32 {
        match self {
            Remap::Hurt => GAMBIT_ATLAS_HURT,
            Remap::Glow => GAMBIT_ATLAS_GLOW,
        }
    }
}

/// gambitAtlasCell: a key's [col, row] (an unknown key the first cell's).
pub fn gambit_atlas_cell(key: &str) -> [u32; 2] {
    let i = gambit_atlas_keys().iter().position(|k| k == key).unwrap_or(0) as u32;
    [i % GAMBIT_ATLAS_COLS, i / GAMBIT_ATLAS_COLS]
}

pub fn gambit_cell_picture(key: &str) -> Option<crate::makers::paint::Picture> {
    let mut ctx = canvas::Ctx::new();
    paint_gambit_cell(&mut ctx, key).then(|| crate::makers::paint::Picture {
        width: GAMBIT_CELL_W,
        height: GAMBIT_CELL_H,
        rgba: ctx.raster(GAMBIT_CELL_W, GAMBIT_CELL_H),
    })
}

/// [`gambit_cell_picture`]'s calls at the canvas's origin; false (nothing painted) for a key with no picture.
pub fn paint_gambit_cell(ctx: &mut canvas::Ctx, key: &str) -> bool {
    use crate::card_faces::{house, iliac};
    let (w, h) = (GAMBIT_CELL_W as f64, GAMBIT_CELL_H as f64);
    if key == "back" {
        iliac::paint_iliac_back(ctx, w, h);
        return true;
    }
    if let Some(k) = key.strip_prefix('k').and_then(|k| k.parse::<i64>().ok()).filter(|k| (0..4).contains(k)) {
        house::paint_face(ctx, k * 13 + house::RANK_KING, w, h);
        return true;
    }
    let Some(id) = key.strip_prefix('u').and_then(|k| k.parse::<i64>().ok()) else { return false };
    let card = dfo_arena::card::sources::FOE_CARDS.iter().find(|f| f.0 == id).map(|f| f.1);
    // cardById of no card is undefined: the JS paints the unit's kind's emblem in the picture frame
    let card = card.and_then(dfo_realm::iliac::cards::card_by_id).map(iliac::IliacCard::from).unwrap_or_default();
    iliac::paint_iliac_card(ctx, &card, w, h, ("", ""), true);
    true
}

/// gambitCellUv: a cell's `[u0, v0, u1, v1]`, inset half a texel, v up.
pub fn gambit_cell_uv([col, row]: [u32; 2]) -> [f64; 4] {
    let (w, h) = (GAMBIT_ATLAS_W as f64, gambit_atlas_h() as f64);
    let (cw, ch) = (GAMBIT_CELL_W as f64, GAMBIT_CELL_H as f64);
    let (col, row) = (col as f64, row as f64);
    let u0 = (col * cw + 0.5) / w;
    let u1 = ((col + 1.0) * cw - 0.5) / w;
    let v1 = 1.0 - (row * ch + 0.5) / h;
    let v0 = 1.0 - ((row + 1.0) * ch - 0.5) / h;
    [u0, v0, u1, v1]
}

/// A piece as the draw reads it: its side, whether it is a king, and its unit's mobile type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieceKind {
    pub side: u32,
    pub king: bool,
    pub unit: i64,
}

/// pieceAtlasKey: a king's crown (`crowns` the sides' crown indices), a unit's kind.
pub fn piece_atlas_key(p: PieceKind, crowns: [u32; 2]) -> String {
    if p.king {
        format!("k{}", crowns[p.side.min(1) as usize])
    } else {
        format!("u{}", p.unit)
    }
}

/// The effects' atlas: GAMBIT_FX_COLS by GAMBIT_FX_ROWS cells of GAMBIT_FX_PX.
pub const GAMBIT_FX_PX: u32 = 32;
pub const GAMBIT_FX_COLS: u32 = 8;
pub const GAMBIT_FX_ROWS: u32 = 4;
pub const GAMBIT_FX_KEYS: [&str; 32] = [
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "+",
    "-",
    "flame",
    "bubble",
    "bang",
    "shot",
    "ripple",
    "steel",
    "ring",
    "well",
    "fill",
    "stone-top",
    "stone-side",
    "brass",
    "stand-0",
    "stand-1",
    "stand-k0",
    "stand-k1",
    "stand-0-on",
    "stand-1-on",
    "stand-k0-on",
    "stand-k1-on",
];

/// standKey: the stand a piece stands in - its side's, a king's, and the chosen one's brass rim.
pub fn stand_key(side: u32, king: bool, on: bool) -> String {
    format!("stand-{}{}{}", if king { "k" } else { "" }, side, if on { "-on" } else { "" })
}

/// GAMBIT_GLYPHS: each glyph three pixels wide and five tall, in Object.entries' order (the digits, then + and -).
pub const GAMBIT_GLYPHS: [(char, [&str; 5]); 12] = [
    ('0', ["111", "101", "101", "101", "111"]),
    ('1', ["010", "110", "010", "010", "111"]),
    ('2', ["111", "001", "111", "100", "111"]),
    ('3', ["111", "001", "111", "001", "111"]),
    ('4', ["101", "101", "111", "001", "001"]),
    ('5', ["111", "100", "111", "001", "111"]),
    ('6', ["111", "100", "111", "101", "111"]),
    ('7', ["111", "001", "010", "010", "010"]),
    ('8', ["111", "101", "111", "101", "111"]),
    ('9', ["111", "101", "111", "001", "111"]),
    ('+', ["000", "010", "111", "010", "000"]),
    ('-', ["000", "000", "111", "000", "000"]),
];

/// gambitFxCell: a key's [col, row] (an unknown key the first cell's).
pub fn gambit_fx_cell(key: &str) -> [u32; 2] {
    let i = GAMBIT_FX_KEYS.iter().position(|k| *k == key).unwrap_or(0) as u32;
    [i % GAMBIT_FX_COLS, i / GAMBIT_FX_COLS]
}

/// gambitFxUv: an effects' cell's `[u0, v0, u1, v1]`, inset half a texel and `inset` of the cell more, v up.
pub fn gambit_fx_uv(key: &str, inset: f64) -> [f64; 4] {
    let [col, row] = gambit_fx_cell(key);
    let p = GAMBIT_FX_PX as f64;
    let (w, h) = (p * GAMBIT_FX_COLS as f64, p * GAMBIT_FX_ROWS as f64);
    let d = inset * p;
    let (col, row) = (col as f64, row as f64);
    [
        (col * p + 0.5 + d) / w,
        1.0 - ((row + 1.0) * p - 0.5 - d) / h,
        ((col + 1.0) * p - 0.5 - d) / w,
        1.0 - (row * p + 0.5 + d) / h,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_cells() {
        let keys = gambit_atlas_keys();
        assert_eq!(keys.last().map(String::as_str), Some("back"));
        assert_eq!(gambit_atlas_cell("nope"), [0, 0]);
        let n = keys.len() as u32 - 1;
        assert_eq!(gambit_atlas_cell("back"), [n % 10, n / 10]);
        assert_eq!(gambit_fx_cell("stand-k1-on"), [7, 3]);
        assert_eq!(stand_key(1, true, true), "stand-k1-on");
        assert_eq!(stand_key(0, false, false), "stand-0");
        let k = PieceKind { side: 1, king: true, unit: 9 };
        assert_eq!(piece_atlas_key(k, [2, 3]), "k3");
        assert_eq!(piece_atlas_key(PieceKind { king: false, ..k }, [2, 3]), "u9");
        let uv = gambit_fx_uv("0", 0.0);
        assert_eq!(uv[0], 0.5 / 256.0);
        assert_eq!(uv[3], 1.0 - 0.5 / 128.0);
    }
}
