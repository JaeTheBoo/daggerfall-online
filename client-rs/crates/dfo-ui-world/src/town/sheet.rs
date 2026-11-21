//! The held map's town sheet, ported from `src/ui/town/townSheet.js` and the ink it paints with
//! (`src/ui/ink/inkTown.js`): the town's blocks laid into one field of automap bytes, each quarter washed in its
//! classic colour, the built-up pixels outlined in the pen, and over them the quest rings, the player's houses, the
//! buildings' name plates, the party and the player's caret.
//!
//! The sheet paints on a [`Canvas`] in paper pixels through a [`SheetView`]; the names are classic-font quads the
//! caller lays over it with [`TownSheet::draw_labels`]. Departures: the outline runs along the pixels' edges without
//! the JS's rounded corners, and the names use the classic font, scaled, not Cormorant.

use dfo_ui::automap::{quarter_of, Quarter};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

use super::nameplates::{nameplate_anchor, resolve_nameplates, PlateBox, BLOCK_PX, STAR_PLATE, WORLD_PER_PX};
use super::SheetView;
use crate::canvas::{Canvas, Pt, Rgba};

const INK: [f64; 3] = [58.0, 40.0, 22.0];

fn rgba(rgb: [f64; 3], a: f64) -> Rgba {
    [rgb[0].round() / 255.0, rgb[1].round() / 255.0, rgb[2].round() / 255.0, a]
}

/// The inks (`TOWN_PEN`, src/ui/ink/inkMap.js PEN).
pub const PEN_LINE: Rgba = [58.0 / 255.0, 40.0 / 255.0, 22.0 / 255.0, 0.92];
pub const PEN_SOFT: Rgba = [58.0 / 255.0, 40.0 / 255.0, 22.0 / 255.0, 0.42];
pub const PEN_NAME: Rgba = [46.0 / 255.0, 32.0 / 255.0, 18.0 / 255.0, 0.95];
pub const PEN_SELECT: Rgba = [168.0 / 255.0, 112.0 / 255.0, 24.0 / 255.0, 0.95];
pub const PEN_PLAYER: Rgba = [120.0 / 255.0, 28.0 / 255.0, 20.0 / 255.0, 0.95];
pub const PEN_HALO: Rgba = [238.0 / 255.0, 222.0 / 255.0, 190.0 / 255.0, 0.8];
pub const PEN_VENDOR: Rgba = [24.0 / 255.0, 85.0 / 255.0, 190.0 / 255.0, 0.95];
/// The party's caret green (src/ui/partyMapMarks.js PARTY_MARK_CSS).
pub const PARTY_FILL: Rgba = [111.0 / 255.0, 184.0 / 255.0, 106.0 / 255.0, 1.0];
/// The parchment the sheet is painted on.
pub const PAPER: Rgba = [238.0 / 255.0, 222.0 / 255.0, 190.0 / 255.0, 1.0];

/// The quarters' wash alpha, the ink's walk toward the pen and its alpha (src/ui/ink/inkMap.js).
pub const QUARTER_WASH_A: f64 = 0.36;
pub const QUARTER_INK_MIX: f64 = 0.55;
pub const QUARTER_INK_A: f64 = 0.95;

pub const TOWN_WALL_PEN: f64 = 1.3;
pub const TOWN_WALL_PEN_MIN: f64 = 0.8;
pub const CARET_R: f64 = 8.0;
pub const HALO_PEN: f64 = 1.6;
pub const QUEST_R: f64 = 7.0;
pub const ANCHOR_R: f64 = 1.8;
pub const LEAD_AT: f64 = 0.9;
pub const TOWN_MARK_HALF: f64 = 6.0;
/// src/ui/town/townMapMarks.js: a home's hover reach, paper pixels.
pub const TOWN_MARK_REACH: f64 = 12.0;
pub const TOWN_HOUSE_LABEL: &str = "Your house";

pub const NAME_SIZE: f64 = 13.0;
pub const NAME_SIZE_MIN: f64 = 9.0;
pub const NAME_SIZE_MAX: f64 = 20.0;
pub const QUEST_WEIGHT: f64 = 1.2;
pub const NAME_ZOOM_MIN: f64 = 0.55;
pub const FIND_ME_BLOCKS: f64 = 2.0;
/// src/ui/ink/inkMap.js SCALE_MAX: the closest a sheet zooms, paper pixels a map pixel.
pub const SCALE_MAX: f64 = 14.0;
const PARTY_REACH: f64 = 12.0;

/// `QUARTERS`, in classic's ladder order, with DFU's four colours (`CLASSIC_ARGB`).
pub const QUARTERS: [(Quarter, [f64; 3]); 4] = [
    (Quarter::Temple, [0xc3 as f64, 0x7d as f64, 0x45 as f64]),
    (Quarter::Shop, [0x18 as f64, 0x55 as f64, 0xbe as f64]),
    (Quarter::Tavern, [0x30 as f64, 0x75 as f64, 0x55 as f64]),
    (Quarter::House, [0x28 as f64, 0x3c as f64, 0x45 as f64]),
];

fn classic(q: Quarter) -> [f64; 3] {
    QUARTERS.iter().find(|c| c.0 == q).map_or(INK, |c| c.1)
}

/// `quarterWash`: the quarter's classic colour, thinned.
pub fn quarter_wash(q: Quarter) -> Rgba {
    rgba(classic(q), QUARTER_WASH_A)
}

/// `quarterInk`: the classic colour walked toward the pen, for its names.
pub fn quarter_ink(q: Quarter) -> Rgba {
    let c = classic(q);
    rgba([0, 1, 2].map(|i| c[i] + (INK[i] - c[i]) * QUARTER_INK_MIX), QUARTER_INK_A)
}

/// `NAME_WEIGHT`: temples and taverns read a little larger.
pub fn name_weight(q: Option<Quarter>) -> f64 {
    match q {
        Some(Quarter::Temple) | Some(Quarter::Tavern) => 1.12,
        _ => 1.0,
    }
}

/// `quarterOfType`: a building summary's type is the automap byte minus one.
pub fn quarter_of_type(building_type: Option<i32>) -> Option<Quarter> {
    building_type.and_then(|t| u8::try_from(t + 1).ok()).and_then(quarter_of)
}

/// A town block: its grid place (y counted up from the south) and its 64x64 automap bytes, with any landmark
/// names the block carries.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TownBlock {
    pub x: i32,
    pub y: i32,
    pub auto_map: Vec<u8>,
    pub landmarks: Vec<Landmark>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Landmark {
    pub name: String,
    pub position: [f64; 3],
    pub building_type: Option<i32>,
}

/// A building of the town, as the location's summary lists it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Building {
    pub key: i64,
    pub block_x: i32,
    pub block_y: i32,
    pub position: [f64; 3],
    pub building_type: Option<i32>,
    pub name: String,
    pub is_residence: bool,
    /// The name a quest gave a residence.
    pub quest_name: Option<String>,
    pub quest_marked: bool,
}

/// A building the player has found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Found {
    pub key: i64,
    pub display_name: String,
    pub custom_name: Option<String>,
    pub override_name: bool,
}

/// A body on the sheet: layout pixels with y up from the town's south edge (feet / [`WORLD_PER_PX`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub name: String,
}

/// A home row (`readTownHomes`): a building the player owns, or another player's trader.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeRow {
    pub key: i64,
    pub own: bool,
    pub vendor: bool,
    pub label: String,
}

/// What the sheet reads of the game.
pub trait TownState {
    fn buildings(&self) -> Vec<Building>;
    fn discovered(&self) -> Vec<Found>;
    fn reveal_all(&self) -> bool {
        false
    }
    fn player(&self) -> Option<Body>;
    /// The party's feet in the location's frame, metres (x, z).
    fn party(&self) -> Vec<Body> {
        Vec::new()
    }
    fn homes(&self) -> Vec<HomeRow> {
        Vec::new()
    }
    /// The building keys a quest's journal names here.
    fn quest_buildings(&self) -> Vec<i64> {
        Vec::new()
    }
    fn title(&self) -> String;
}

/// `readTownHomes`: only rows with a positive key and a label.
pub fn read_town_homes(rows: Vec<HomeRow>) -> Vec<HomeRow> {
    rows.into_iter().filter(|r| r.key > 0).collect()
}

/// A name to plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub text: String,
    pub quest: bool,
    pub x: f64,
    pub y: f64,
    pub key: Option<i64>,
    pub quarter: Option<Quarter>,
}

/// A plate laid on the paper.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    pub text: String,
    pub name: String,
    pub quest: bool,
    pub quarter: Option<Quarter>,
    pub size: f64,
    pub x: f64,
    pub y: f64,
    pub anchor_y: f64,
    pub marked: bool,
}

/// A mark on the sheet, sheet pixels (y down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetMark {
    pub x: f64,
    pub y: f64,
}

/// A home on the sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeMark {
    pub x: f64,
    pub y: f64,
    pub own: bool,
    pub vendor: bool,
    pub label: String,
}

/// `townBytes`: the blocks' automap bytes in one field, row 0 the town's north edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub bytes: Vec<u8>,
}

/// A name's width at a size, paper pixels.
pub type Measure<'a> = &'a dyn Fn(&str, f64) -> f64;

/// `townBytes`.
pub fn town_bytes(grid_w: i32, grid_h: i32, blocks: &[TownBlock]) -> Field {
    let bp = BLOCK_PX as i64;
    let (gw, gh) = (grid_w.max(1) as i64, grid_h.max(1) as i64);
    let (w, h) = (gw * bp, gh * bp);
    let mut bytes = vec![0u8; (w * h) as usize];
    for b in blocks {
        if b.auto_map.len() < (bp * bp) as usize {
            continue;
        }
        let (bx, by) = (b.x as i64 * bp, (gh - 1 - b.y as i64) * bp);
        if bx < 0 || by < 0 || bx + bp > w || by + bp > h {
            continue;
        }
        for y in 0..bp {
            let dst = ((by + y) * w + bx) as usize;
            let src = (y * bp) as usize;
            bytes[dst..dst + bp as usize].copy_from_slice(&b.auto_map[src..src + bp as usize]);
        }
    }
    Field { w: w as usize, h: h as usize, bytes }
}

/// `sheetY`: a layout row counted up from the south as a sheet row counted down.
pub fn sheet_y(field_h: usize, anchor_y: f64) -> f64 {
    field_h as f64 - 1.0 - anchor_y
}

/// `isBuilt`.
pub fn is_built(byte: u8) -> bool {
    quarter_of(byte).is_some()
}

/// `isEnterable`: built, and not a house.
pub fn is_enterable(byte: u8) -> bool {
    matches!(quarter_of(byte), Some(q) if q != Quarter::House)
}

/// `boundarySegments` over the built pixels, joined into straight runs: `(x0, y0, x1, y1)` in sheet pixels.
pub fn outline_runs(field: &Field) -> Vec<(f64, f64, f64, f64)> {
    let inside = |x: usize, y: usize| is_built(field.bytes[y * field.w + x]);
    let mut runs = Vec::new();
    // vertical edges between x and x + 1, joined down each column
    for x in 0..field.w.saturating_sub(1) {
        let mut start: Option<usize> = None;
        for y in 0..=field.h {
            let edge = y < field.h && inside(x, y) != inside(x + 1, y);
            match (edge, start) {
                (true, None) => start = Some(y),
                (false, Some(s)) => {
                    runs.push(((x + 1) as f64, s as f64, (x + 1) as f64, y as f64));
                    start = None;
                }
                _ => {}
            }
        }
    }
    for y in 0..field.h.saturating_sub(1) {
        let mut start: Option<usize> = None;
        for x in 0..=field.w {
            let edge = x < field.w && inside(x, y) != inside(x, y + 1);
            match (edge, start) {
                (true, None) => start = Some(x),
                (false, Some(s)) => {
                    runs.push((s as f64, (y + 1) as f64, x as f64, (y + 1) as f64));
                    start = None;
                }
                _ => {}
            }
        }
    }
    runs
}

/// `createTownSheet` for an ordinary town (the Imperial City has [`super::imperial`]).
#[derive(Debug, Clone, PartialEq)]
pub struct TownSheet {
    pub field: Field,
    outline: Vec<(f64, f64, f64, f64)>,
    pub blocks: Vec<TownBlock>,
    plates: Option<(String, Vec<Plate>)>,
    last_view: Option<SheetView>,
}

impl TownSheet {
    pub fn new(grid_w: i32, grid_h: i32, blocks: Vec<TownBlock>) -> TownSheet {
        let field = town_bytes(grid_w, grid_h, &blocks);
        let outline = outline_runs(&field);
        TownSheet { field, outline, blocks, plates: None, last_view: None }
    }

    /// The sheet's size in map pixels (1x1 when it has none).
    pub fn size(&self) -> (f64, f64) {
        if self.field.w <= 1 {
            (1.0, 1.0)
        } else {
            (self.field.w as f64, self.field.h as f64)
        }
    }

    fn anchor(&self, bx: i32, by: i32, pos: [f64; 3]) -> (f64, f64) {
        let (ax, ay) = nameplate_anchor(bx, by, pos);
        (ax, sheet_y(self.field.h, ay))
    }

    /// `named`: each building the player found (or every one, revealed), and the blocks' landmarks.
    pub fn names(&self, s: &dyn TownState) -> Vec<Named> {
        let found = s.discovered();
        let reveal = s.reveal_all();
        let mut out = Vec::new();
        for b in s.buildings() {
            let rec = found.iter().find(|f| f.key == b.key);
            let (text, quest) = match rec {
                Some(r) if !b.is_residence || r.override_name => {
                    let t = r.custom_name.clone().filter(|c| !c.is_empty());
                    let t =
                        t.or_else(|| Some(r.display_name.clone()).filter(|d| !d.is_empty())).unwrap_or(b.name.clone());
                    (t, b.quest_marked)
                }
                Some(_) => match &b.quest_name {
                    Some(q) => (q.clone(), true),
                    None => continue,
                },
                None if reveal => (b.name.clone(), false),
                None => continue,
            };
            if text.is_empty() {
                continue;
            }
            let (x, y) = self.anchor(b.block_x, b.block_y, b.position);
            out.push(Named { text, quest, x, y, key: Some(b.key), quarter: quarter_of_type(b.building_type) });
        }
        for bl in &self.blocks {
            for lm in bl.landmarks.iter().filter(|l| !l.name.is_empty()) {
                let (x, y) = self.anchor(bl.x, bl.y, lm.position);
                out.push(Named {
                    text: lm.name.clone(),
                    quest: false,
                    x,
                    y,
                    key: None,
                    quarter: quarter_of_type(lm.building_type),
                });
            }
        }
        out
    }

    /// The player on the sheet (y flipped).
    pub fn me(&self, s: &dyn TownState) -> Option<Body> {
        s.player().map(|p| Body { y: sheet_y(self.field.h, p.y), ..p })
    }

    /// The party's bodies on the sheet.
    pub fn party(&self, s: &dyn TownState) -> Vec<Body> {
        s.party()
            .into_iter()
            .map(|m| Body { x: m.x / WORLD_PER_PX, y: sheet_y(self.field.h, m.y / WORLD_PER_PX), ..m })
            .collect()
    }

    /// `homesOnSheet`.
    pub fn homes(&self, s: &dyn TownState) -> Vec<HomeMark> {
        let rows = read_town_homes(s.homes());
        let buildings = s.buildings();
        rows.into_iter()
            .filter_map(|r| {
                let b = buildings.iter().find(|b| b.key == r.key)?;
                let (x, y) = self.anchor(b.block_x, b.block_y, b.position);
                Some(HomeMark { x, y, own: r.own, vendor: r.vendor, label: r.label })
            })
            .collect()
    }

    /// `questMarks`: the buildings a quest names here, or a found building a quest marked.
    pub fn quests(&self, s: &dyn TownState) -> Vec<SheetMark> {
        let found = s.discovered();
        let named: Vec<i64> = s.quest_buildings().into_iter().filter(|&k| k > 0).collect();
        s.buildings()
            .into_iter()
            .filter(|b| {
                named.contains(&b.key)
                    || ((b.quest_name.is_some() || b.quest_marked) && found.iter().any(|f| f.key == b.key))
            })
            .map(|b| {
                let (x, y) = self.anchor(b.block_x, b.block_y, b.position);
                SheetMark { x, y }
            })
            .collect()
    }

    /// `nameSize`.
    pub fn name_size(view: &SheetView, quest: bool, quarter: Option<Quarter>) -> f64 {
        let weight = if quest { QUEST_WEIGHT } else { name_weight(quarter) };
        (NAME_SIZE * view.scale.sqrt()).clamp(NAME_SIZE_MIN, NAME_SIZE_MAX) * weight
    }

    /// `ensurePlates`: the names in paper pixels, those off the paper or under the reserved top left out, overlaps
    /// resolved. `measure(text, size)` is a name's width; `None` takes the JS's estimate.
    pub fn plates(
        &mut self,
        view: &SheetView,
        paper: (f64, f64),
        measure: Option<Measure>,
        reserve_top: f64,
        s: &dyn TownState,
    ) -> Vec<Plate> {
        let marked: Vec<i64> = read_town_homes(s.homes()).iter().map(|r| r.key).collect();
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{:?}",
            view.ox.round(),
            view.oy.round(),
            (view.scale * 100.0).round(),
            paper.0.round(),
            paper.1.round(),
            reserve_top.round(),
            marked
        );
        if let Some((k, rows)) = &self.plates {
            if *k == key {
                return rows.clone();
            }
        }
        let mut rows = Vec::new();
        if view.scale >= NAME_ZOOM_MIN {
            struct Raw {
                n: Named,
                size: f64,
                px: f64,
                py: f64,
                foot: f64,
                marked: bool,
                w: f64,
                h: f64,
            }
            let raw: Vec<Raw> = self
                .names(s)
                .into_iter()
                .map(|n| {
                    let (x, y) = view.to_paper(n.x, n.y);
                    let size = Self::name_size(view, n.quest, n.quarter);
                    let w = measure.map_or(n.text.chars().count() as f64 * size * 0.52, |m| m(&n.text, size));
                    let h = size * 1.15;
                    let is_marked = n.key.is_some_and(|k| marked.contains(&k));
                    let (py, foot) =
                        if is_marked { (y + TOWN_MARK_HALF + 1.0 + h / 2.0, y + TOWN_MARK_HALF) } else { (y, y) };
                    Raw { n, size, px: x, py, foot, marked: is_marked, w, h }
                })
                .filter(|r| {
                    r.px > -r.w && r.px < paper.0 + r.w && r.py - r.h / 2.0 > reserve_top && r.py < paper.1 + r.h
                })
                .collect();
            let boxes: Vec<PlateBox> =
                raw.iter().map(|r| PlateBox { x: r.px - r.w / 2.0, y: r.py - r.h / 2.0, w: r.w, h: r.h }).collect();
            for (r, sv) in raw.iter().zip(resolve_nameplates(&boxes)) {
                rows.push(Plate {
                    text: if sv.replaced { STAR_PLATE.into() } else { r.n.text.clone() },
                    name: r.n.text.clone(),
                    quest: r.n.quest,
                    quarter: r.n.quarter,
                    size: r.size,
                    x: r.px,
                    y: r.py + sv.off_y,
                    anchor_y: if r.marked { r.foot } else { r.py },
                    marked: r.marked,
                });
            }
        }
        self.plates = Some((key, rows.clone()));
        rows
    }

    /// `paintTownStatic` and `paintTownOverlay`: parchment, the quarters' washes, the outline, then the quest rings,
    /// the homes, the plates' anchors and leads, the party and the player. `pulse` (0..1) breathes the quest rings.
    pub fn paint(&mut self, c: &mut Canvas, view: &SheetView, pulse: f64, s: &dyn TownState) {
        self.last_view = Some(*view);
        c.clear(PAPER);
        let f = &self.field;
        paint_cells(c, view, f.w, f.h, &|x, y| quarter_of(f.bytes[y * f.w + x]).map(quarter_wash));
        let pen = TOWN_WALL_PEN_MIN.max((TOWN_WALL_PEN * 1.6).min(view.scale * 0.6));
        for &(x0, y0, x1, y1) in &self.outline {
            c.stroke(&[view.to_paper(x0, y0), view.to_paper(x1, y1)], pen, PEN_LINE);
        }
        for q in self.quests(s) {
            c.stroke_circle(view.to_paper(q.x, q.y), QUEST_R + pulse * 2.0, 1.8, PEN_SELECT);
        }
        for h in self.homes(s) {
            let (x, y) = view.to_paper(h.x, h.y);
            paint_home_mark(c, x, y, h.own, h.vendor);
        }
        let paper = (c.width as f64, c.height as f64);
        for p in self.plates(view, paper, None, 0.0, s) {
            if (p.y - p.anchor_y).abs() > p.size * LEAD_AT {
                let end = p.y + if p.anchor_y > p.y { p.size * 0.6 } else { -p.size * 0.6 };
                c.stroke(&[(p.x, p.anchor_y), (p.x, end)], 1.0, PEN_SOFT);
            }
            if !p.marked {
                c.fill_circle((p.x, p.anchor_y), ANCHOR_R, plate_ink(&p));
            }
        }
        for m in self.party(s) {
            let (x, y) = view.to_paper(m.x, m.y);
            paint_caret(c, x, y, m.yaw, PARTY_FILL);
        }
        if let Some(me) = self.me(s) {
            let (x, y) = view.to_paper(me.x, me.y);
            paint_caret(c, x, y, me.yaw, PEN_PLAYER);
        }
    }

    /// The plates' words as classic-font quads: the canvas stands at window `(ox, oy)`, `k` window pixels a paper
    /// pixel. A halo is drawn under each word, as the JS strokes it.
    pub fn draw_labels(&mut self, out: &mut Quads, font: &Font, ox: f64, oy: f64, k: f64, s: &dyn TownState) {
        let Some(view) = self.last_view else { return };
        let paper = (f64::INFINITY, f64::INFINITY);
        let rows = self.plates.as_ref().map(|p| p.1.clone()).unwrap_or_else(|| self.plates(&view, paper, None, 0.0, s));
        for p in rows {
            let scale = k * p.size / 11.0;
            let tw = measure_text(&font.fnt, &p.text) * scale;
            let (x, y) = (ox + p.x * k - tw / 2.0, oy + p.y * k - 4.0 * scale);
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                draw_text(out, font, &p.text, x + dx * k, y + dy * k, scale, PEN_HALO);
            }
            draw_text(out, font, &p.text, x, y, scale, plate_ink(&p));
        }
    }

    /// `hoverLabel`: a party member's name, a home's label or a plate's name under paper `(px, py)`, else the
    /// town's title.
    pub fn hover_label(&self, px: f64, py: f64, s: &dyn TownState) -> String {
        if let Some(view) = self.last_view {
            let near = |x: f64, y: f64, r: f64| {
                let (a, b) = view.to_paper(x, y);
                (a - px).powi(2) + (b - py).powi(2) <= r * r
            };
            if let Some(m) = self.party(s).into_iter().find(|m| near(m.x, m.y, PARTY_REACH)) {
                return m.name;
            }
            if let Some(h) = self.homes(s).into_iter().find(|h| near(h.x, h.y, TOWN_MARK_REACH)) {
                return h.label;
            }
            for p in self.plates.as_ref().map(|p| p.1.as_slice()).unwrap_or_default() {
                if (p.x - px).abs() <= p.size * p.text.chars().count() as f64 * 0.3 && (p.y - py).abs() <= p.size {
                    return p.name.clone();
                }
            }
        }
        s.title()
    }

    /// `findMe`: centred on the player, at least [`FIND_ME_BLOCKS`] blocks across the paper.
    pub fn find_me(&self, paper: (f64, f64), view: Option<&SheetView>, s: &dyn TownState) -> Option<SheetView> {
        let me = self.me(s)?;
        let street = paper.0.min(paper.1) / (FIND_ME_BLOCKS * BLOCK_PX);
        let scale = SCALE_MAX.min(street.max(view.map_or(0.0, |v| v.scale)));
        Some(SheetView::centred_on(me.x, me.y, scale, paper))
    }
}

fn plate_ink(p: &Plate) -> Rgba {
    if p.quest {
        PEN_SELECT
    } else {
        p.quarter.map_or(PEN_NAME, quarter_ink)
    }
}

/// Washes each map pixel `pick` colours, sampled 4x4 a paper pixel so the cells' edges come out smooth and a
/// quarter is one coat.
pub fn paint_cells(c: &mut Canvas, view: &SheetView, w: usize, h: usize, pick: &dyn Fn(usize, usize) -> Option<Rgba>) {
    const SS: usize = 4;
    for y in 0..c.height as usize {
        for x in 0..c.width as usize {
            let (mut acc, mut n) = ([0.0f64; 4], 0.0f64);
            for sy in 0..SS {
                for sx in 0..SS {
                    let fx = x as f64 + (sx as f64 + 0.5) / SS as f64;
                    let (mx, my) = view.to_map(fx, y as f64 + (sy as f64 + 0.5) / SS as f64);
                    if mx < 0.0 || my < 0.0 || mx >= w as f64 || my >= h as f64 {
                        continue;
                    }
                    if let Some(col) = pick(mx as usize, my as usize) {
                        for i in 0..4 {
                            acc[i] += col[i];
                        }
                        n += 1.0;
                    }
                }
            }
            if n > 0.0 {
                let cover = n / (SS * SS) as f64;
                let a = acc[3] / n * cover;
                c.blend_px(x, y, [acc[0] / n, acc[1] / n, acc[2] / n, a]);
            }
        }
    }
}

/// `paintCaret`: the arrowhead pointing where `yaw` looks (+Z up the paper), haloed then filled.
pub fn paint_caret(c: &mut Canvas, x: f64, y: f64, yaw: f64, fill: Rgba) {
    let (hx, hy) = (yaw.sin(), -yaw.cos());
    let (px, py) = (-hy, hx);
    let r = CARET_R;
    let ring: [Pt; 4] = [
        (x + hx * r, y + hy * r),
        (x + px * r * 0.55 - hx * r * 0.6, y + py * r * 0.55 - hy * r * 0.6),
        (x - hx * r * 0.25, y - hy * r * 0.25),
        (x - px * r * 0.55 - hx * r * 0.6, y - py * r * 0.55 - hy * r * 0.6),
    ];
    c.stroke_ring(&ring, 2.0 * HALO_PEN, PEN_HALO);
    c.fill_poly(&ring, fill);
}

/// `paintHomeMark`: a little house, the player's own in the player's red, a trader's in the shop blue.
pub fn paint_home_mark(c: &mut Canvas, x: f64, y: f64, own: bool, vendor: bool) {
    let t = TOWN_MARK_HALF;
    let pts: [Pt; 7] =
        [(x - 5.0, y + t), (x - 5.0, y), (x - 7.0, y), (x, y - t), (x + 7.0, y), (x + 5.0, y), (x + 5.0, y + t)];
    let fill = if own {
        PEN_PLAYER
    } else if vendor {
        PEN_VENDOR
    } else {
        PEN_HALO
    };
    c.stroke_ring(&pts, 3.5, PEN_HALO);
    c.fill_poly(&pts, fill);
    c.stroke_ring(&pts, 1.2, PEN_LINE);
    let door = [(x - 1.4, y + t), (x - 1.4, y + 2.0), (x + 1.4, y + 2.0), (x + 1.4, y + t)];
    c.fill_poly(&door, if own || vendor { PEN_HALO } else { PEN_LINE });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Town;
    impl TownState for Town {
        fn buildings(&self) -> Vec<Building> {
            vec![
                Building {
                    key: 5,
                    block_x: 0,
                    block_y: 0,
                    position: [51.2, 0.0, 51.2],
                    building_type: Some(15),
                    name: "The Rusty Relic".into(),
                    ..Default::default()
                },
                Building {
                    key: 6,
                    block_x: 0,
                    block_y: 0,
                    position: [20.0, 0.0, 20.0],
                    building_type: Some(17),
                    name: "House".into(),
                    is_residence: true,
                    ..Default::default()
                },
            ]
        }
        fn discovered(&self) -> Vec<Found> {
            vec![Found { key: 5, display_name: "The Rusty Relic".into(), ..Default::default() }]
        }
        fn player(&self) -> Option<Body> {
            Some(Body { x: 32.0, y: 10.0, yaw: 0.0, name: String::new() })
        }
        fn homes(&self) -> Vec<HomeRow> {
            vec![HomeRow { key: 6, own: true, vendor: false, label: TOWN_HOUSE_LABEL.into() }]
        }
        fn title(&self) -> String {
            "Daggerfall".into()
        }
    }

    fn block() -> TownBlock {
        let mut auto_map = vec![0u8; 64 * 64];
        for y in 10..20 {
            for x in 10..30 {
                auto_map[y * 64 + x] = 16;
            }
        }
        TownBlock { x: 0, y: 0, auto_map, landmarks: vec![] }
    }

    #[test]
    fn the_field_flips_the_blocks_north_up() {
        let f = town_bytes(1, 2, &[TownBlock { y: 1, ..block() }]);
        assert_eq!((f.w, f.h), (64, 128));
        assert_eq!(f.bytes[10 * 64 + 10], 16);
        assert_eq!(f.bytes[(64 + 10) * 64 + 10], 0);
    }

    #[test]
    fn found_buildings_are_named_and_unfound_houses_are_not() {
        let sheet = TownSheet::new(1, 1, vec![block()]);
        let names = sheet.names(&Town);
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].text, "The Rusty Relic");
        assert_eq!(names[0].quarter, Some(Quarter::Tavern));
        assert_eq!((names[0].x, names[0].y), (32.0, 31.0));
    }

    #[test]
    fn the_sheet_paints_the_tavern_green_and_a_home() {
        let mut sheet = TownSheet::new(1, 1, vec![block()]);
        let view = SheetView { ox: 0.0, oy: 0.0, scale: 2.0 };
        let mut c = Canvas::new(128, 128);
        sheet.paint(&mut c, &view, 0.0, &Town);
        let inside = c.get(40, 30);
        assert!(inside[1] < PAPER[1], "the wash darkens the paper: {inside:?}");
        assert_eq!(c.get(120, 120), PAPER);
        assert_eq!(sheet.hover_label(500.0, 500.0, &Town), "Daggerfall");
        assert!(sheet.outline.len() >= 4);
        let me = sheet.find_me((640.0, 480.0), None, &Town).unwrap();
        assert!((me.scale - 3.75).abs() < 1e-9);
    }
}
