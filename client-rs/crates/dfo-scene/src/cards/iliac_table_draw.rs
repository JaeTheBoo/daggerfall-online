//! src/render/iliacTableDraw.js: Iliac Hand's cards as bodies on the tavern table - the Hold'em deck's own plate
//! ([`plate_model`]) on an atlas of every card of the set and every holding in its tile (crate::card_faces::iliac), the
//! back the Bay's compass rose. The atlas is made when the game opens and freed when it closes; a card's plate is made
//! the first time it is drawn.
//!
//! Departure: the JS keys the atlas by the string archive `iliac-cards`; the Rust texture store keys by number, so the
//! atlas is [`ILIAC_ARCHIVE`].

use std::collections::HashSet;

use super::motion::V3;
use super::table_draw::{card_matrix, plate_model};
use crate::card_faces::iliac::{paint_iliac_back, paint_iliac_card, IliacCard};
use crate::gambit_draw::canvas::Ctx;
use crate::makers::paint::Picture;
use crate::mat::Mat4;
use crate::mesh::{ModelMesh, SubMeshDraw};
use dfo_realm::iliac::cards::{card_by_id, iliac_cards, iliac_locations};

/// The atlas's archive (the JS's string archive `iliac-cards`) and record.
pub const ILIAC_ARCHIVE: u32 = 38701;
pub const ILIAC_RECORD: u32 = 0;
/// A cell: the grid's tile (no rules box: the panel carries the words), the card's own shape.
pub const ILIAC_CELL_W: u32 = 100;
pub const ILIAC_CELL_H: u32 = 140;
pub const ILIAC_ATLAS_COLS: u32 = 10;

/// ILIAC_CLOTH_CARDS: every card the cloth may show, in the atlas's order: the set's cards, then its holdings.
pub fn iliac_cloth_cards() -> impl Iterator<Item = &'static str> {
    iliac_cards().iter().chain(iliac_locations()).map(|c| c.id.as_str())
}

/// The rows: the cards', then one for the back and the stock.
pub fn iliac_atlas_rows() -> u32 {
    (iliac_cloth_cards().count() as u32).div_ceil(ILIAC_ATLAS_COLS) + 1
}
pub const ILIAC_ATLAS_W: u32 = ILIAC_CELL_W * ILIAC_ATLAS_COLS;
pub fn iliac_atlas_h() -> u32 {
    ILIAC_CELL_H * iliac_atlas_rows()
}
pub fn iliac_cell_back() -> [u32; 2] {
    [0, iliac_atlas_rows() - 1]
}
pub fn iliac_cell_stock() -> [u32; 2] {
    [1, iliac_atlas_rows() - 1]
}

fn index_of(id: &str) -> Option<u32> {
    iliac_cloth_cards().position(|c| c == id).map(|i| i as u32)
}

/// iliacAtlasCell: a card's cell `[col, row]`; the back for a card nobody may see (None, unknown).
pub fn iliac_atlas_cell(id: Option<&str>) -> [u32; 2] {
    match id.and_then(index_of) {
        Some(i) => [i % ILIAC_ATLAS_COLS, i / ILIAC_ATLAS_COLS],
        None => iliac_cell_back(),
    }
}

/// iliacCellUv: a cell's `[u0, v0, u1, v1]`, inset half a texel, v up (row 0 at the atlas's top).
pub fn iliac_cell_uv([col, row]: [u32; 2]) -> [f64; 4] {
    let (w, h) = (f64::from(ILIAC_ATLAS_W), f64::from(iliac_atlas_h()));
    let (cw, ch) = (f64::from(ILIAC_CELL_W), f64::from(ILIAC_CELL_H));
    let (col, row) = (f64::from(col), f64::from(row));
    let u0 = (col * cw + 0.5) / w;
    let u1 = ((col + 1.0) * cw - 0.5) / w;
    let v1 = 1.0 - (row * ch + 0.5) / h;
    let v0 = 1.0 - ((row + 1.0) * ch - 0.5) / h;
    [u0, v0, u1, v1]
}

/// iliacCardModel: a card's plate on the Iliac atlas: its face's cell, the back's, the stock's.
pub fn iliac_card_model(cell: [u32; 2]) -> ModelMesh {
    plate_model(iliac_cell_uv(cell), iliac_cell_uv(iliac_cell_back()), iliac_cell_uv(iliac_cell_stock()), |ix| {
        vec![SubMeshDraw { archive: ILIAC_ARCHIVE, record: ILIAC_RECORD, start_index: 0, index_count: ix.len() as u32 }]
    })
}

/// paintIliacAtlas: every card's tile, the back, the stock, on one ILIAC_ATLAS_W x iliac_atlas_h() canvas.
pub fn paint_iliac_atlas(ctx: &mut Ctx) {
    let (cw, ch) = (f64::from(ILIAC_CELL_W), f64::from(ILIAC_CELL_H));
    ctx.clear_rect(0.0, 0.0, f64::from(ILIAC_ATLAS_W), f64::from(iliac_atlas_h()));
    let cell = |ctx: &mut Ctx, [col, row]: [u32; 2], paint: &dyn Fn(&mut Ctx)| {
        ctx.save();
        ctx.translate(f64::from(col) * cw, f64::from(row) * ch);
        paint(ctx);
        ctx.restore();
    };
    for id in iliac_cloth_cards() {
        let card = card_by_id(id).map(IliacCard::from).unwrap_or_default();
        cell(ctx, iliac_atlas_cell(Some(id)), &|ctx| paint_iliac_card(ctx, &card, cw, ch, ("", ""), false));
    }
    cell(ctx, iliac_cell_back(), &|ctx| paint_iliac_back(ctx, cw, ch));
    cell(ctx, iliac_cell_stock(), &|ctx| {
        ctx.fill_style("#efe6cf");
        ctx.fill_rect(0.0, 0.0, cw, ch);
    });
}

/// The atlas as the renderer takes it: [`paint_iliac_atlas`] replayed into RGBA.
pub fn iliac_atlas_picture() -> Picture {
    let (w, h) = (ILIAC_ATLAS_W, iliac_atlas_h());
    let mut ctx = Ctx::new();
    paint_iliac_atlas(&mut ctx);
    Picture { width: w, height: h, rgba: ctx.raster(w, h) }
}

/// One card on the cloth as iliacCloth hands it: a catalog id (None: a back), its place and turns.
#[derive(Clone, Debug, PartialEq)]
pub struct IliacPose {
    pub card: Option<String>,
    pub pos: V3,
    pub yaw: f64,
    pub roll: f64,
}

/// What the draw asks of the renderer. A plate is named by its card id (None: the back).
#[derive(Clone, Debug, PartialEq)]
pub enum IliacCmd {
    /// uploadTexture(ILIAC_ARCHIVE, ILIAC_RECORD, the atlas).
    Upload(Picture),
    /// createMesh: the plate for a card id (None: the back).
    Make(Option<String>, ModelMesh),
    /// drawMesh(plate, matrix), no shadow.
    Draw(Option<String>, Mat4),
    /// destroyMesh.
    Destroy(Option<String>),
    /// releaseTexture(ILIAC_ARCHIVE, ILIAC_RECORD).
    Release,
}

/// createIliacTableDraw: the game's cards on the renderer, made on the first draw and freed once by destroy.
#[derive(Debug, Default)]
pub struct IliacTableDraw {
    ready: bool,
    dead: bool,
    made: HashSet<String>,
    order: Vec<String>,
}

impl IliacTableDraw {
    pub fn new() -> Self {
        Self::default()
    }
    /// draw: each card on its plate (the back's for a card nobody may see).
    pub fn draw(&mut self, cards: &[IliacPose]) -> Vec<IliacCmd> {
        let mut out = Vec::new();
        if self.dead {
            return out;
        }
        if !self.ready {
            out.push(IliacCmd::Upload(iliac_atlas_picture()));
            out.push(IliacCmd::Make(None, iliac_card_model(iliac_cell_back())));
            self.ready = true;
        }
        for c in cards {
            let key = c.card.as_deref().filter(|id| index_of(id).is_some()).map(str::to_string);
            if let Some(id) = &key {
                if !self.made.contains(id) {
                    out.push(IliacCmd::Make(key.clone(), iliac_card_model(iliac_atlas_cell(Some(id)))));
                    self.made.insert(id.clone());
                    self.order.push(id.clone());
                }
            }
            out.push(IliacCmd::Draw(key, card_matrix(c.pos, c.yaw, c.roll)));
        }
        out
    }
    /// meshCount: the plates it holds, the back's among them.
    pub fn mesh_count(&self) -> usize {
        self.made.len() + usize::from(self.ready)
    }
    /// destroy: every plate and the atlas, once.
    pub fn destroy(&mut self) -> Vec<IliacCmd> {
        let mut out = Vec::new();
        if self.dead {
            return out;
        }
        self.dead = true;
        if !self.ready {
            return out;
        }
        out.extend(self.order.drain(..).map(|id| IliacCmd::Destroy(Some(id))));
        out.push(IliacCmd::Destroy(None));
        out.push(IliacCmd::Release);
        self.made.clear();
        self.ready = false;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_is_made_once_and_everything_freed_once() {
        let mut d = IliacTableDraw::new();
        let id = iliac_cloth_cards().next().unwrap().to_string();
        let pose =
            |card: Option<&str>| IliacPose { card: card.map(str::to_string), pos: [0.0; 3], yaw: 0.0, roll: 0.0 };
        let first = d.draw(&[pose(Some(&id)), pose(None), pose(Some("nope"))]);
        assert!(matches!(first[0], IliacCmd::Upload(_)));
        assert_eq!(first.iter().filter(|c| matches!(c, IliacCmd::Make(..))).count(), 2);
        assert!(matches!(first.last(), Some(IliacCmd::Draw(None, _))));
        let again = d.draw(&[pose(Some(&id))]);
        assert_eq!(again.len(), 1);
        assert_eq!(d.mesh_count(), 2);
        assert_eq!(d.destroy().len(), 3);
        assert!(d.destroy().is_empty() && d.draw(&[pose(None)]).is_empty());
        assert_eq!(iliac_atlas_cell(Some("nope")), iliac_cell_back());
    }
}
