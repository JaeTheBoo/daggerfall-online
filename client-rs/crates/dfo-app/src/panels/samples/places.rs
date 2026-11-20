//! Offline sample state for the DFO windows, from the crate's own example (examples/places.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use super::{H, W};
use dfo_assets::blocks::{block_auto_map, BlocksFile};
use dfo_assets::maps::MapsFile;
use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_rect, native_metrics, Metrics};
use dfo_ui::page::{Page, PageView};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quads, TexId};
use dfo_ui_world::canvas::{hex, Canvas};
use dfo_ui_world::ink::{boundary_segments, link_segments};
use dfo_ui_world::kit::draw_art;
use dfo_ui_world::poi::editor::{
    Bar, LightFields, OpenPoi, PartFields, PoiEditor, PoiEditorState, PoiFields, PoiStatus, Selection, StorePoi, Tool,
};
use dfo_ui_world::poi::library::{keep_page, library_page, Keep, LibraryState, ShelfItem};
use dfo_ui_world::poi::review::{
    history_page, review_page, HistoryState, Law, RevKind, ReviewState, Revision, Showing, Submission, SubmissionKind,
};
use dfo_ui_world::poi::uv::{paint_uv, uv_page, UvFace, UvMode, UvState, UvTool, UvView};
use dfo_ui_world::town::imperial::{ImperialPlan, ImperialSheet, Ink, PlanLabel, IC_HALF_M, IMPERIAL_SPAN};
use dfo_ui_world::town::sheet::{Body, Building, Found, HomeRow, TownBlock, TownSheet, TownState};
use dfo_ui_world::town::SheetView;
use dfo_ui_world::travel::control::TravelControl;
use dfo_ui_world::travel::pace::{draw_pace, Dial, PaceState};
use dfo_ui_world::travel::paths::{DotPlace, JunctionMap, JunctionSettings, SectionSource};
use dfo_ui_world::travel::popup::{Choice, PopupState, Quote, ShipRefusal, TravelPopup};
use dfo_ui_world::travel::view::{travel_view_mouse_hint, Mark, Projected, TravelViewHud, ViewFrame};
use dfo_ui_world::wild::ink::{
    paint_wild_crows, paint_wild_giants, paint_wild_remains, paint_wild_zone, Giant, Hall, Remains, WildInk,
};
use dfo_ui_world::wild::marks::{draw_wild_marks, AlertPoint};
use dfo_ui_world::wild::zone::{
    paint_zone_map, zone_legend, zone_map_view, Anchor, Chain, Legend, WildMask, ZoneInk, ZonePlace, ZoneWords,
    ZONE_LEGEND_W,
};

pub const PX: Metrics = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };

pub fn put_canvas(q: &mut Quads, c: &Canvas, x: f64, y: f64, up: &mut dyn FnMut(&UiImage) -> TexId) {
    let img = c.image();
    let art = Art { tex: up(&img), w: img.width as f64, h: img.height as f64 };
    draw_art(q, art, PX, [x, y, art.w, art.h]);
}

pub fn page(q: &mut Quads, v: &PageView, font: &Font) {
    Page::default().draw(q, v, W as f64, H as f64, font);
}

// ── the town ─────────────────────────────────────────────────────────

pub struct Town {
    pub buildings: Vec<Building>,
}

impl TownState for Town {
    fn buildings(&self) -> Vec<Building> {
        self.buildings.clone()
    }
    fn discovered(&self) -> Vec<Found> {
        self.buildings
            .iter()
            .map(|b| Found { key: b.key, display_name: b.name.clone(), custom_name: None, override_name: false })
            .collect()
    }
    fn player(&self) -> Option<Body> {
        Some(Body { x: 250.0, y: 230.0, yaw: 0.8, name: String::new() })
    }
    fn party(&self) -> Vec<Body> {
        vec![Body { x: 268.0, y: 214.0, yaw: 0.0, name: "Jae".into() }]
    }
    fn homes(&self) -> Vec<HomeRow> {
        vec![HomeRow { key: 3, own: true, vendor: false, label: "Your house".into() }]
    }
    fn quest_buildings(&self) -> Vec<i64> {
        vec![2]
    }
    fn title(&self) -> String {
        "Daggerfall".into()
    }
}

pub fn town_buildings() -> Vec<Building> {
    let b = |key, bx, by, x, z, t: i32, name: &str| Building {
        key,
        block_x: bx,
        block_y: by,
        position: [x / 40.0, 0.0, z / 40.0],
        building_type: Some(t),
        name: name.into(),
        ..Building::default()
    };
    vec![
        b(1, 3, 3, 1500.0, 2000.0, 15, "The Odd Blades"),
        b(2, 4, 4, 1200.0, 800.0, 21, "The Temple of Arkay"),
        b(3, 2, 5, 2400.0, 2400.0, 17, "Your house"),
        b(4, 5, 2, 600.0, 3000.0, 11, "The Mages Guild"),
        b(5, 1, 1, 2000.0, 1400.0, 13, "The Bed of Roses"),
        b(6, 6, 6, 900.0, 900.0, 0, "The Silver Merchant"),
    ]
}

// ── the wild zone ────────────────────────────────────────────────────

pub fn blob_mask() -> WildMask {
    // a ragged province-sized blob past the Bay's west edge, a lake cut into its south
    let (w, h) = (150usize, 96usize);
    let land = |x: f64, y: f64| {
        let r = ((x - 75.0) / 64.0).powi(2) + ((y - 48.0) / 40.0).powi(2);
        let wob = 0.08 * (x * 0.21).sin() + 0.06 * (y * 0.33).cos();
        r < 1.0 + wob && ((x - 95.0).hypot(y - 78.0) > 9.0)
    };
    let mut inside = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            inside[y * w + x] = land(x as f64, y as f64) as u8;
        }
    }
    // chessboard depth from the outside
    let mut depth = vec![0.0f64; w * h];
    let mut changed = true;
    for i in 0..w * h {
        depth[i] = if inside[i] == 1 { f64::INFINITY } else { 0.0 };
    }
    while changed {
        changed = false;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if inside[i] == 0 {
                    continue;
                }
                let mut best = if x == 0 || y == 0 || x == w - 1 || y == h - 1 { 1.0 } else { f64::INFINITY };
                for (dx, dy) in [(-1i64, -1i64), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        best = best.min(depth[ny as usize * w + nx as usize] + 1.0);
                    }
                }
                if best < depth[i] {
                    depth[i] = best;
                    changed = true;
                }
            }
        }
    }
    let max_depth = depth.iter().cloned().fold(0.0, f64::max);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if inside[y * w + x] == 1 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    WildMask {
        ox: -1750.0,
        oy: -320.0,
        cell: 1.0,
        width: w,
        height: h,
        bounds: Some((x0, y0, x1, y1)),
        inside,
        depth,
        max_depth,
    }
}

pub fn contours(m: &WildMask, ring: u8) -> Vec<Chain> {
    let inside = |x: i32, y: i32| m.ring_of_cell(x as i64, y as i64) >= ring;
    link_segments(&boundary_segments(&inside, m.width as i32, m.height as i32))
        .into_iter()
        .map(|c| c.into_iter().map(|(x, y)| (m.ox + x * m.cell, m.oy + y * m.cell)).collect())
        .collect()
}

pub struct Words;
impl ZoneWords for Words {
    fn ring_name(&self, r: u8) -> String {
        ["The Borderlands", "The Wilds", "The Heartlands", "The Heart"][(r.clamp(1, 4) - 1) as usize].into()
    }
    fn ring_bonus(&self, r: u8) -> String {
        format!("+{}% loot", 25 * r.clamp(1, 4) as u32)
    }
}

// ── travel ───────────────────────────────────────────────────────────

pub struct Trip;
impl PopupState for Trip {
    fn quote(&self, c: Choice) -> Quote {
        Quote {
            total_cost: if c.sleep_mode_inn { 84 } else { 12 },
            days: if c.speed_cautious { 9 } else { 6 },
            minutes: 0,
            walked: false,
        }
    }
    fn gold_pieces(&self) -> i64 {
        1250
    }
    fn affordable(&self, q: &Quote) -> bool {
        q.total_cost <= 1250
    }
    fn diseased(&self) -> bool {
        false
    }
    fn ship_refusal(&self, _: Choice) -> Option<ShipRefusal> {
        None
    }
    fn no_world_time(&self) -> bool {
        true
    }
}

pub struct Pace;
impl PaceState for Pace {
    fn pace_now(&self, d: Dial) -> i64 {
        if d == Dial::Speed {
            35
        } else {
            20
        }
    }
    fn can_rise(&self, _: Dial) -> bool {
        true
    }
    fn on_road(&self) -> bool {
        true
    }
}

pub struct Roads;
impl SectionSource for Roads {
    fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8 {
        // a road east-west through the junction and a track bending north; the bits are DFU's eight directions
        match kind {
            0 if y == -340 => 0b0001_0001,
            0 if x == -1205 && y < -340 => 0b0100_0100,
            1 if x - y == -865 && x > -1205 => 0b1000_1000,
            _ => 0,
        }
    }
    fn location_at(&self, x: i64, y: i64) -> Option<DotPlace> {
        (x == -1199 && y == -336).then_some(DotPlace { discovered: true, map_id: 7, location_type: 0 })
    }
    fn color_of(&self, _: u32) -> Option<u32> {
        Some(0xff3a5ad0)
    }
}

// ── the POI windows ──────────────────────────────────────────────────

pub struct Ed(pub Selection);
impl PoiEditorState for Ed {
    fn bar(&self) -> Bar {
        Bar {
            tool: Tool::Move,
            world_space: true,
            snap: true,
            snap_steps: [0.5, 15.0, 0.1],
            undo: Some("move".into()),
            redo: None,
            speed: 12.0,
        }
    }
    fn open(&self) -> Vec<OpenPoi> {
        vec![OpenPoi {
            id: "p1".into(),
            name: "Old tower".into(),
            state: PoiStatus::Live,
            dirty: true,
            parts: vec![("k1".into(), "Tower".into()), ("k2".into(), "Roof".into())],
            lights: 1,
        }]
    }
    fn store(&self) -> Vec<StorePoi> {
        vec![StorePoi { id: "p2".into(), name: "Shrine".into(), live: false }]
    }
    fn search(&self) -> String {
        String::new()
    }
    fn selection(&self) -> Selection {
        self.0.clone()
    }
    fn poi_fields(&self, _: &str) -> Option<PoiFields> {
        Some(PoiFields {
            name: "Old tower".into(),
            about: "A ruin.".into(),
            tags: "ruin".into(),
            map_pixel: (-2400, 310),
            spot: [10.0, 0.0, 20.0],
            on_ground: true,
            lift: 0.0,
            turn: [0.0, 90.0, 0.0],
            size: 1.0,
            mark_show: true,
            mark_label: String::new(),
        })
    }
    fn part_fields(&self, _: &str, _: &str) -> Option<PartFields> {
        None
    }
    fn light_fields(&self, _: &str, _: usize) -> Option<LightFields> {
        None
    }
    fn problems(&self, _: &str) -> Option<Vec<String>> {
        Some(vec!["The tower has no name.".into()])
    }
    fn message(&self) -> String {
        "Saved: draft 3.".into()
    }
}

pub struct Shelf(pub Vec<ShelfItem>);
impl LibraryState for Shelf {
    fn items(&self) -> Option<&[ShelfItem]> {
        Some(&self.0)
    }
    fn query(&self) -> &str {
        ""
    }
    fn mine_only(&self) -> bool {
        false
    }
    fn shown(&self) -> usize {
        3
    }
    fn handle(&self) -> Option<&str> {
        Some("mob")
    }
    fn approver(&self) -> bool {
        false
    }
    fn can_export(&self) -> bool {
        true
    }
    fn dropping(&self) -> Option<&str> {
        None
    }
    fn said(&self) -> &str {
        "Kept in the library: Old well."
    }
}

pub struct Queue(pub Vec<Submission>);
impl ReviewState for Queue {
    fn queue(&self) -> Option<&[Submission]> {
        Some(&self.0)
    }
    fn more(&self) -> bool {
        false
    }
    fn looking(&self) -> Option<(&str, u32, Showing)> {
        Some(("w1", 2, Showing::Submission))
    }
    fn now(&self) -> f64 {
        10_000.0
    }
}

pub struct Hist(pub Vec<Revision>);
impl HistoryState for Hist {
    fn name(&self) -> &str {
        "Old well"
    }
    fn revisions(&self) -> Option<&[Revision]> {
        Some(&self.0)
    }
    fn live_rev(&self) -> Option<u32> {
        Some(3)
    }
    fn approver(&self) -> bool {
        true
    }
    fn putting_back(&self) -> Option<u32> {
        None
    }
    fn rolling(&self) -> bool {
        false
    }
    fn now(&self) -> f64 {
        200_000.0
    }
}

pub struct Uv(pub Vec<UvFace>);
impl UvState for Uv {
    fn title(&self) -> &str {
        "UVs: Roof"
    }
    fn mode(&self) -> UvMode {
        UvMode::Face
    }
    fn tool(&self) -> UvTool {
        UvTool::Move
    }
    fn materials(&self) -> usize {
        2
    }
    fn material(&self) -> usize {
        0
    }
    fn can_undo(&self) -> bool {
        true
    }
    fn can_redo(&self) -> bool {
        false
    }
    fn busy(&self) -> bool {
        false
    }
    fn margin(&self) -> f64 {
        0.01
    }
    fn turn_islands(&self) -> bool {
        true
    }
    fn density(&self) -> Option<f64> {
        Some(255.6)
    }
    fn density_goal(&self) -> u32 {
        256
    }
    fn said(&self) -> &str {
        "Unwrapped 2 islands."
    }
    fn faces(&self) -> &[UvFace] {
        &self.0
    }
    fn lit_corners(&self) -> &[(f64, f64)] {
        &[]
    }
}
