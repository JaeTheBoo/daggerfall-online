//! Port of src/render/cardTableDraw.js: the tavern cards' and chips' bodies on the table. A card is a thin plate (a
//! face, a back and four edges on one atlas), a chip a short drum on its value's cell. The layout and the meshes are
//! here ([`atlas_cell`], [`cell_uv`], [`card_model`], [`plate_model`], [`chip_model`], [`card_matrix`]); the draw list
//! for a frame's poses is [`card_table_draws`].
//!
//! Departure: the JS keys the atlas by the string archive `cards`; the Rust texture store keys by number, so the atlas
//! is [`CARD_ARCHIVE`]. The atlas is painted by [`paint_atlas`] (the Bay deck's faces, crate::card_faces::house) and
//! handed over as [`atlas_picture`].

use super::motion::{CARD_L, CARD_T, CARD_W, CHIP_R, CHIP_T, CHIP_VALUES, V3};
use crate::card_faces::house;
use crate::gambit_draw::canvas::Ctx;
use crate::makers::js::{cos, sin, PI};
use crate::makers::paint::Picture;
use crate::mat::{trs, Mat4};
use crate::mesh::{ModelMesh, SubMeshDraw};

/// The atlas's archive (the JS's string archive `cards`) and record.
pub const CARD_ARCHIVE: u32 = 38700;
pub const CARD_RECORD: u32 = 0;
/// The atlas: 13 columns (the ranks) by 5 rows (the four suits, then the back, the stock and the chips).
pub const CARD_CELL_W: f64 = 128.0;
pub const CARD_CELL_H: f64 = 180.0;
pub const CARD_ATLAS_COLS: f64 = 13.0;
pub const CARD_ATLAS_ROWS: f64 = 5.0;
pub const ATLAS_W: f64 = CARD_CELL_W * CARD_ATLAS_COLS;
pub const ATLAS_H: f64 = CARD_CELL_H * CARD_ATLAS_ROWS;
/// The fifth row's cells: the back, the stock (an edge's plain card), then one per chip value.
pub const CELL_BACK: [u32; 2] = [0, 4];
pub const CELL_STOCK: [u32; 2] = [1, 4];
/// The chips' colours by value, CHIP_VALUES' order (500, 100, 25, 5, 1).
pub const CHIP_COLOURS: [&str; 5] = ["#6a2c8a", "#1a1a1a", "#1d6b2a", "#a51c1c", "#e8e2d0"];
/// A chip's sides.
pub const CHIP_SIDES: usize = 16;

/// A chip value's cell.
pub fn chip_cell(i: u32) -> [u32; 2] {
    [2 + i, 4]
}

fn is_card(c: i64) -> bool {
    (0..52).contains(&c)
}

/// A card's atlas cell `[col, row]`: its rank's column and its suit's row; the back for a card nobody may see.
pub fn atlas_cell(c: i64) -> [u32; 2] {
    if is_card(c) {
        [(c % 13) as u32, (c / 13) as u32]
    } else {
        CELL_BACK
    }
}

/// A cell's UV rectangle `[u0, v0, u1, v1]`, inset half a texel against bleeding, v up (row 0 at the atlas's top).
pub fn cell_uv(cell: [u32; 2]) -> [f64; 4] {
    let (col, row) = (f64::from(cell[0]), f64::from(cell[1]));
    let u0 = (col * CARD_CELL_W + 0.5) / ATLAS_W;
    let u1 = ((col + 1.0) * CARD_CELL_W - 0.5) / ATLAS_W;
    let v1 = 1.0 - (row * CARD_CELL_H + 0.5) / ATLAS_H;
    let v0 = 1.0 - ((row + 1.0) * CARD_CELL_H - 0.5) / ATLAS_H;
    [u0, v0, u1, v1]
}

/// paintAtlas: the 52 faces, the back, the stock and the chips, each in its cell of one ATLAS_W x ATLAS_H canvas.
pub fn paint_atlas(ctx: &mut Ctx) {
    let (cw, ch) = (CARD_CELL_W, CARD_CELL_H);
    ctx.clear_rect(0.0, 0.0, ATLAS_W, ATLAS_H);
    let cell = |ctx: &mut Ctx, [col, row]: [u32; 2], paint: &dyn Fn(&mut Ctx)| {
        ctx.save();
        ctx.translate(f64::from(col) * cw, f64::from(row) * ch);
        paint(ctx);
        ctx.restore();
    };
    for c in 0..52 {
        cell(ctx, atlas_cell(c), &|ctx| house::paint_face(ctx, c, cw, ch));
    }
    cell(ctx, CELL_BACK, &|ctx| house::paint_back(ctx, cw, ch));
    cell(ctx, CELL_STOCK, &|ctx| {
        ctx.fill_style(house::STOCK);
        ctx.fill_rect(0.0, 0.0, cw, ch);
    });
    for (i, colour) in CHIP_COLOURS.iter().enumerate().take(CHIP_VALUES.len()) {
        cell(ctx, chip_cell(i as u32), &|ctx| {
            ctx.fill_style(colour);
            ctx.fill_rect(0.0, 0.0, cw, ch);
            ctx.fill_style("#f2ead6");
            ctx.fill_rect(0.0, 0.0, cw, ch * 0.2); // the edge's band (the top of the cell, v high)
            for k in 0..4 {
                ctx.fill_rect((k as f64 * cw) / 4.0 + cw / 16.0, 0.0, cw / 10.0, ch * 0.2 + 2.0);
            }
        });
    }
}

/// The atlas as the renderer takes it ([`CARD_ARCHIVE`], [`CARD_RECORD`]): [`paint_atlas`] replayed into RGBA.
pub fn atlas_picture() -> Picture {
    let (w, h) = (ATLAS_W as u32, ATLAS_H as u32);
    let mut ctx = Ctx::new();
    paint_atlas(&mut ctx);
    Picture { width: w, height: h, rgba: ctx.raster(w, h) }
}

fn on_atlas(indices: &[u32]) -> Vec<SubMeshDraw> {
    vec![SubMeshDraw { archive: CARD_ARCHIVE, record: CARD_RECORD, start_index: 0, index_count: indices.len() as u32 }]
}

#[derive(Default)]
struct Build {
    positions: Vec<f32>,
    normals: Vec<f32>,
    uvs: Vec<f32>,
    indices: Vec<u32>,
}

impl Build {
    fn base(&self) -> u32 {
        (self.positions.len() / 3) as u32
    }
    fn vert(&mut self, p: V3, n: V3, uv: [f64; 2]) {
        self.positions.extend(p.map(|v| v as f32));
        self.normals.extend(n.map(|v| v as f32));
        self.uvs.extend(uv.map(|v| v as f32));
    }
    /// A quad counter-clockwise about its normal, the renderer's front.
    fn quad(&mut self, corners: [V3; 4], n: V3, uv: [[f64; 2]; 4]) {
        let b = self.base();
        for (c, t) in corners.iter().zip(uv) {
            self.vert(*c, n, t);
        }
        self.indices.extend([b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    fn done(self, subs: impl FnOnce(&[u32]) -> Vec<SubMeshDraw>) -> ModelMesh {
        let draws = subs(&self.indices);
        ModelMesh { positions: self.positions, normals: self.normals, uvs: self.uvs, indices: self.indices, draws }
    }
}

/// A card's plate: its face (+Y) on `face`'s cell, its back (-Y) on the back's, its edges on the stock; width along X,
/// length along Z, centred on its middle.
pub fn card_model(face: [u32; 2]) -> ModelMesh {
    plate_model(cell_uv(face), cell_uv(CELL_BACK), cell_uv(CELL_STOCK), on_atlas)
}

/// A plate on any atlas: the card's body with its three UV rectangles (`[u0, v0, u1, v1]`, v up) and sub-meshes handed
/// in.
pub fn plate_model(
    face_uv: [f64; 4],
    back_uv: [f64; 4],
    edge_uv: [f64; 4],
    subs: impl FnOnce(&[u32]) -> Vec<SubMeshDraw>,
) -> ModelMesh {
    let (w, l, t) = (CARD_W / 2.0, CARD_L / 2.0, CARD_T / 2.0);
    let [fu0, fv0, fu1, fv1] = face_uv;
    let [bu0, bv0, bu1, bv1] = back_uv;
    let [su0, sv0, su1, sv1] = edge_uv;
    let mut m = Build::default();
    // the face, +Y: the cell's top edge (v1) at +Z and its left edge (u0) at -X (the world's left-handed axes)
    m.quad(
        [[-w, t, -l], [w, t, -l], [w, t, l], [-w, t, l]],
        [0.0, 1.0, 0.0],
        [[fu0, fv0], [fu1, fv0], [fu1, fv1], [fu0, fv1]],
    );
    m.quad(
        [[-w, -t, l], [w, -t, l], [w, -t, -l], [-w, -t, -l]],
        [0.0, -1.0, 0.0],
        [[bu0, bv1], [bu1, bv1], [bu1, bv0], [bu0, bv0]],
    );
    let s = [[su0, sv0], [su1, sv0], [su1, sv1], [su0, sv1]];
    m.quad([[w, -t, -l], [w, -t, l], [w, t, l], [w, t, -l]], [1.0, 0.0, 0.0], s);
    m.quad([[-w, -t, l], [-w, -t, -l], [-w, t, -l], [-w, t, l]], [-1.0, 0.0, 0.0], s);
    m.quad([[-w, -t, l], [-w, t, l], [w, t, l], [w, -t, l]], [0.0, 0.0, 1.0], s);
    m.quad([[w, -t, -l], [w, t, -l], [-w, t, -l], [-w, -t, -l]], [0.0, 0.0, -1.0], s);
    m.done(subs)
}

/// A chip: a drum CHIP_R round and CHIP_T tall, centred on its middle, every face on its value's cell (the cell's top
/// band the edge's stock-white, its body the colour).
pub fn chip_model(value_index: u32) -> ModelMesh {
    let [u0, v0, u1, v1] = cell_uv(chip_cell(value_index));
    let um = (u0 + u1) / 2.0;
    let v_body = v0 + (v1 - v0) * 0.35;
    let v_band = v0 + (v1 - v0) * 0.9;
    let h = CHIP_T / 2.0;
    let n = CHIP_SIDES as u32;
    let ring = |k: usize| {
        let a = (k as f64 / CHIP_SIDES as f64) * 2.0 * PI;
        [cos(a), sin(a)]
    };
    let mut m = Build::default();
    for (y, ny) in [(h, 1.0), (-h, -1.0)] {
        // the caps: a fan about the middle
        let c = m.base();
        m.vert([0.0, y, 0.0], [0.0, ny, 0.0], [um, v_body]);
        for k in 0..CHIP_SIDES {
            let [x, z] = ring(k);
            m.vert([x * CHIP_R, y, z * CHIP_R], [0.0, ny, 0.0], [um + (u1 - um) * 0.6 * x, v_body]);
        }
        for k in 0..n {
            let (a, b) = (c + 1 + k, c + 1 + (k + 1) % n);
            m.indices.extend(if ny > 0.0 { [c, b, a] } else { [c, a, b] });
        }
    }
    for k in 0..CHIP_SIDES {
        // the side: the stock-white band
        let ([x0, z0], [x1, z1]) = (ring(k), ring(k + 1));
        let b = m.base();
        m.vert([x0 * CHIP_R, -h, z0 * CHIP_R], [x0, 0.0, z0], [u0, v_band]);
        m.vert([x1 * CHIP_R, -h, z1 * CHIP_R], [x1, 0.0, z1], [u1, v_band]);
        m.vert([x1 * CHIP_R, h, z1 * CHIP_R], [x1, 0.0, z1], [u1, v1]);
        m.vert([x0 * CHIP_R, h, z0 * CHIP_R], [x0, 0.0, z0], [u0, v1]);
        m.indices.extend([b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    m.done(on_atlas)
}

/// A card's (or a chip's) matrix: at `pos`, turned `yaw` about the vertical and `roll` about its own length.
pub fn card_matrix(pos: V3, yaw: f64, roll: f64) -> Mat4 {
    trs(pos, 0.0, (yaw * 180.0) / PI, (roll * 180.0) / PI, [1.0; 3])
}

/// One card's pose as cardScene hands it: a card number (none or out of the deck: its back), and its own matrix (a
/// held card) or its place and turns.
#[derive(Clone, Debug, PartialEq)]
pub struct CardPose {
    pub card: Option<i64>,
    pub matrix: Option<Mat4>,
    pub pos: V3,
    pub yaw: f64,
    pub roll: f64,
}

/// One chip's pose: its value and place.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipPose {
    pub value: u32,
    pub pos: V3,
}

/// Which body a draw uses: a card's face mesh (0..52), the back, or a chip value's (CHIP_VALUES' index).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Face(u8),
    Back,
    Chip(u8),
}

/// The table's meshes, made once when the table opens (createCardTableDraw's build): the 52 faces, the back, the
/// chips.
pub struct CardTableMeshes {
    pub faces: Vec<ModelMesh>,
    pub back: ModelMesh,
    pub chips: Vec<ModelMesh>,
}

impl CardTableMeshes {
    pub fn new() -> Self {
        CardTableMeshes {
            faces: (0..52).map(|c| card_model(atlas_cell(c))).collect(),
            back: card_model(CELL_BACK),
            chips: (0..CHIP_VALUES.len() as u32).map(chip_model).collect(),
        }
    }
    pub fn body(&self, b: Body) -> &ModelMesh {
        match b {
            Body::Face(c) => &self.faces[c as usize],
            Body::Back => &self.back,
            Body::Chip(i) => &self.chips[i as usize],
        }
    }
}

impl Default for CardTableMeshes {
    fn default() -> Self {
        Self::new()
    }
}

/// The draw's list for a frame's poses (createCardTableDraw's draw): each card on its face or its back at its matrix,
/// each chip of a known value at its place; a chip of another value draws nothing. No shadow is cast by any.
pub fn card_table_draws(cards: &[CardPose], chips: &[ChipPose]) -> Vec<(Body, Mat4)> {
    let mut out = Vec::with_capacity(cards.len() + chips.len());
    for c in cards {
        let body = match c.card {
            Some(n) if is_card(n) => Body::Face(n as u8),
            _ => Body::Back,
        };
        out.push((body, c.matrix.unwrap_or_else(|| card_matrix(c.pos, c.yaw, c.roll))));
    }
    for d in chips {
        if let Some(i) = CHIP_VALUES.iter().position(|&v| v == d.value) {
            out.push((Body::Chip(i as u8), card_matrix(d.pos, 0.0, 0.0)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(xs: impl IntoIterator<Item = u32>) -> u32 {
        xs.into_iter().fold(0x811c9dc5u32, |h, x| (h ^ x).wrapping_mul(0x01000193))
    }

    #[test]
    fn cells_and_uvs_match_js() {
        // node: atlasCell(51), atlasCell(-1), cellUv([12, 3]), cellUv(chipCell(4))
        assert_eq!(atlas_cell(51), [12, 3]);
        assert_eq!(atlas_cell(-1), [0, 4]);
        assert_eq!(cell_uv([12, 3]), [0.9233774038461539, 0.2005555555555556, 0.9996995192307693, 0.3994444444444445]);
        assert_eq!(chip_cell(4), [6, 4]);
    }

    #[test]
    fn meshes_match_js() {
        // node: [cardModel(atlasCell(17)), chipModel(2)].map(m => [lengths, fnv over the f32 bits and the indices])
        let card = card_model(atlas_cell(17));
        let chip = chip_model(2);
        let sig = |m: &ModelMesh| {
            [
                m.positions.len() as u32,
                m.indices.len() as u32,
                fnv(m
                    .positions
                    .iter()
                    .chain(&m.normals)
                    .chain(&m.uvs)
                    .map(|v| v.to_bits())
                    .chain(m.indices.iter().copied())),
            ]
        };
        assert_eq!(sig(&card), [72, 36, 3125685649]);
        assert_eq!(sig(&chip), [294, 192, 3436072335]);
        assert_eq!(chip.draws[0].index_count, 192);
    }

    #[test]
    #[allow(clippy::excessive_precision)] // node's f32 digits, pinned as printed
    fn matrix_matches_js() {
        // node: Array.from(cardMatrix([0.5, 1, -0.25], 0.7, 0.2))
        let m = card_matrix([0.5, 1.0, -0.25], 0.7, 0.2);
        let want: [f32; 16] = [
            0.7495962381362915,
            0.19866932928562164,
            -0.6313762068748474,
            0.0,
            -0.1519506871700287,
            0.9800665974617004,
            0.12798629701137543,
            0.0,
            0.6442176699638367,
            0.0,
            0.7648422122001648,
            0.0,
            0.5,
            1.0,
            -0.25,
            1.0,
        ];
        assert_eq!(m, want);
    }

    #[test]
    fn draws_pick_bodies() {
        let held = [1.0f32; 16];
        let cards = [
            CardPose { card: Some(5), matrix: None, pos: [0.0; 3], yaw: 0.0, roll: 0.0 },
            CardPose { card: None, matrix: Some(held), pos: [0.0; 3], yaw: 0.0, roll: 0.0 },
        ];
        let chips = [ChipPose { value: 25, pos: [1.0, 0.0, 0.0] }, ChipPose { value: 7, pos: [0.0; 3] }];
        let d = card_table_draws(&cards, &chips);
        assert_eq!(d.iter().map(|x| x.0).collect::<Vec<_>>(), [Body::Face(5), Body::Back, Body::Chip(2)]);
        assert_eq!(d[1].1, held);
    }
}
