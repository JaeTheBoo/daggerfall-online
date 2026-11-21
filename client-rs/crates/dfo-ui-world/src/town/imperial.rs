//! The Imperial City's town sheet, ported from `src/ui/town/imperialSheet.js`: the whole city drawn under the slice
//! of streets the player stands in, its districts and landmarks named.
//!
//! The city's geometry is the world's (`src/world/imperialCity.js`, `src/world/imperialFabric.js`): the caller hands it in as
//! an [`ImperialPlan`] in metres from the city's centre (x east, z south on the paper), each shape tagged with the
//! ink the JS gives it. The sheet places the plan, the slice and the labels, and paints.

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

use super::nameplates::{BLOCK_PX, WORLD_PER_PX};
use super::sheet::{
    paint_caret, Body, TownSheet, TownState, PAPER, PEN_HALO, PEN_LINE, PEN_NAME, PEN_PLAYER, PEN_SELECT,
};
use super::SheetView;
use crate::canvas::{Canvas, Pt, Rgba};

/// IMPERIAL_SPAN: slices a side; IMPERIAL_CELLS: blocks a side.
pub const IMPERIAL_SPAN: i32 = 25;
pub const IMPERIAL_CELLS: i32 = 8 * IMPERIAL_SPAN;
const IC_CELL_M: f64 = BLOCK_PX * WORLD_PER_PX;
pub const IC_HALF_M: f64 = (IMPERIAL_CELLS / 2) as f64 * IC_CELL_M;
pub const IC_SHEET_PX: f64 = IMPERIAL_CELLS as f64 * BLOCK_PX;
const IC_SLICE_PX: f64 = 8.0 * BLOCK_PX;
/// Under this scale the street fabric is not drawn.
pub const IC_FABRIC_ZOOM: f64 = 0.3;
pub const IC_FABRIC_REACH: i32 = 5;
const IC_FIND_ME_BLOCKS: f64 = 2.0;

/// `IC_INK`: what each shape of the plan is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Water,
    Palace,
    DistrictA,
    DistrictB,
    Outer,
    Road,
    Street,
    Stone,
    Building,
    Square,
    Park,
    Plinth,
    Tower,
    Gate,
    Wall,
    Gilt,
}

const fn ink(r: f64, g: f64, b: f64, a: f64) -> Rgba {
    [r / 255.0, g / 255.0, b / 255.0, a]
}

impl Ink {
    pub fn rgba(self) -> Rgba {
        let pen = |a| ink(58.0, 40.0, 22.0, a);
        match self {
            Ink::Water => ink(86.0, 122.0, 146.0, 0.30),
            Ink::Palace => ink(196.0, 160.0, 72.0, 0.16),
            Ink::DistrictA => pen(0.05),
            Ink::DistrictB => pen(0.1),
            Ink::Outer => pen(0.07),
            Ink::Road => pen(0.3),
            Ink::Street => pen(0.12),
            Ink::Stone => pen(0.22),
            Ink::Building => pen(0.4),
            Ink::Square => pen(0.08),
            Ink::Park => ink(92.0, 128.0, 64.0, 0.20),
            Ink::Plinth => ink(250.0, 244.0, 222.0, 0.55),
            Ink::Tower => ink(250.0, 244.0, 222.0, 1.0),
            Ink::Gate => ink(238.0, 222.0, 190.0, 1.0),
            Ink::Wall => PEN_LINE,
            Ink::Gilt => PEN_SELECT,
        }
    }
}

/// `imperialDistrictName`: a district's shown name. The world names districts in the player's words already
/// (`IC_DISTRICT_TEXT` maps each to itself in English), so the name passes through.
pub fn imperial_district_name(d: &str) -> String {
    d.to_string()
}

/// `IC_LANDMARK_TEXT`.
pub fn landmark_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "tower" => "White-Gold Tower",
        "way" => "Green Emperor Way",
        "arena" => "Arena",
        "temple" => "Temple of the One",
        "prison" => "Imperial Prison",
        "university" => "Arcane University",
        "quay" => "Waterfront Quay",
        "bridge" => "Talos Bridge",
        "lake" => "Lake Rumare",
        "isle" => "City Isle",
        _ => return None,
    })
}

/// A label of the plan: a district or a landmark key, where (metres), its size and the zoom it shows from.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanLabel {
    pub district: Option<String>,
    pub landmark: Option<String>,
    pub at: Pt,
    pub size: f64,
    pub zoom: f64,
}

/// The city as display data, metres from its centre.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImperialPlan {
    /// Filled shapes, drawn first, in order.
    pub fills: Vec<(Ink, Vec<Pt>)>,
    /// Lines: ink, width in metres, least width in paper pixels, the points; and the scale they show from.
    pub lines: Vec<(Ink, f64, f64, Vec<Pt>, f64)>,
    pub labels: Vec<PlanLabel>,
}

/// `icSheetAt`: metres from the centre to sheet pixels.
pub fn ic_sheet_at(x: f64, z: f64) -> (f64, f64) {
    ((x + IC_HALF_M) / WORLD_PER_PX, (z + IC_HALF_M) / WORLD_PER_PX)
}

/// `createImperialSheet`: the city, with slice `slice` (row-major over [`IMPERIAL_SPAN`]) drawn as a town sheet.
pub struct ImperialSheet {
    pub slice: TownSheet,
    pub off: (f64, f64),
    field_h: f64,
    pub plan: ImperialPlan,
}

/// The slice's state with the player taken out: the city draws the player itself.
struct NoPlayer<'a>(&'a dyn TownState);
impl TownState for NoPlayer<'_> {
    fn buildings(&self) -> Vec<super::sheet::Building> {
        self.0.buildings()
    }
    fn discovered(&self) -> Vec<super::sheet::Found> {
        self.0.discovered()
    }
    fn reveal_all(&self) -> bool {
        self.0.reveal_all()
    }
    fn player(&self) -> Option<Body> {
        None
    }
    fn homes(&self) -> Vec<super::sheet::HomeRow> {
        self.0.homes()
    }
    fn quest_buildings(&self) -> Vec<i64> {
        self.0.quest_buildings()
    }
    fn title(&self) -> String {
        String::new()
    }
}

impl ImperialSheet {
    pub fn new(slice_index: i32, slice: TownSheet, plan: ImperialPlan) -> ImperialSheet {
        let (sx, sy) = (slice_index % IMPERIAL_SPAN, slice_index / IMPERIAL_SPAN);
        let field_h = slice.field.h.max(1) as f64;
        ImperialSheet { slice, off: (sx as f64 * IC_SLICE_PX, sy as f64 * IC_SLICE_PX), field_h, plan }
    }

    pub fn size(&self) -> (f64, f64) {
        (IC_SHEET_PX, IC_SHEET_PX)
    }

    /// The player on the whole city's sheet.
    pub fn me(&self, s: &dyn TownState) -> Option<Body> {
        s.player().map(|p| Body { x: self.off.0 + p.x, y: self.off.1 + (self.field_h - 1.0) - p.y, ..p })
    }

    /// The city, then the slice's streets over it, then the player.
    pub fn paint(&mut self, c: &mut Canvas, view: &SheetView, pulse: f64, s: &dyn TownState) {
        c.clear(PAPER);
        let k = view.scale / WORLD_PER_PX;
        let p = |q: &Pt| {
            let (x, y) = ic_sheet_at(q.0, q.1);
            view.to_paper(x, y)
        };
        for (inkk, ring) in &self.plan.fills {
            let pts: Vec<Pt> = ring.iter().map(p).collect();
            c.fill_poly(&pts, inkk.rgba());
        }
        for (inkk, w, min, pts, from) in &self.plan.lines {
            if view.scale < *from {
                continue;
            }
            let pts: Vec<Pt> = pts.iter().map(p).collect();
            c.stroke(&pts, min.max(w * k), inkk.rgba());
        }
        let sub = SheetView { ox: view.ox - self.off.0, oy: view.oy - self.off.1, scale: view.scale };
        let mut slice = Canvas::new(c.width, c.height);
        self.slice.paint(&mut slice, &sub, pulse, &NoPlayer(s));
        // the slice's own paper is laid only where the slice is
        let (x0, y0) = view.to_paper(self.off.0, self.off.1);
        let side = 8.0 * BLOCK_PX * view.scale;
        let (cx0, cy0) = (x0.max(0.0) as u32, y0.max(0.0) as u32);
        let (cx1, cy1) =
            (((x0 + side).min(c.width as f64)).max(0.0) as u32, ((y0 + side).min(c.height as f64)).max(0.0) as u32);
        for y in cy0..cy1 {
            for x in cx0..cx1 {
                let px = slice.get(x, y);
                c.blend_px(x as usize, y as usize, px);
            }
        }
        if let Some(me) = self.me(s) {
            let (x, y) = view.to_paper(me.x, me.y);
            paint_caret(c, x, y, me.yaw, PEN_PLAYER);
        }
    }

    /// `paintImperialLabels`: districts and landmarks, haloed, as classic-font quads (canvas at window `(ox, oy)`,
    /// `k` window pixels a paper pixel).
    pub fn draw_labels(&self, out: &mut Quads, font: &Font, view: &SheetView, ox: f64, oy: f64, k: f64) {
        for l in &self.plan.labels {
            if view.scale < l.zoom {
                continue;
            }
            let text = match (&l.district, &l.landmark) {
                (Some(d), _) => imperial_district_name(d),
                (None, Some(m)) => landmark_text(m).unwrap_or_default().to_string(),
                _ => continue,
            };
            let (sx, sy) = ic_sheet_at(l.at.0, l.at.1);
            let (x, y) = view.to_paper(sx, sy);
            let scale = k * l.size / 11.0;
            let tw = measure_text(&font.fnt, &text) * scale;
            let (wx, wy) = (ox + x * k - tw / 2.0, oy + y * k - 4.0 * scale);
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                draw_text(out, font, &text, wx + dx * k, wy + dy * k, scale, PEN_HALO);
            }
            draw_text(out, font, &text, wx, wy, scale, PEN_NAME);
        }
    }

    /// `findMe` on the city.
    pub fn find_me(&self, paper: (f64, f64), view: Option<&SheetView>, s: &dyn TownState) -> Option<SheetView> {
        let me = self.me(s)?;
        let street = paper.0.min(paper.1) / (IC_FIND_ME_BLOCKS * BLOCK_PX);
        let scale = super::sheet::SCALE_MAX.min(street.max(view.map_or(0.0, |v| v.scale)));
        Some(SheetView::centred_on(me.x, me.y, scale, paper))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centre_is_the_sheets_middle() {
        let (x, y) = ic_sheet_at(0.0, 0.0);
        assert!((x - IC_SHEET_PX / 2.0).abs() < 1e-9 && (y - IC_SHEET_PX / 2.0).abs() < 1e-9);
        assert_eq!(landmark_text("lake"), Some("Lake Rumare"));
        assert_eq!(imperial_district_name("Palace District"), "Palace District");
    }
}
