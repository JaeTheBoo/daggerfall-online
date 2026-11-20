//! `cargo run -p dfo-ui-world --example places -- <out-dir> <version>`: the places' windows drawn offscreen as
//! `<out-dir>/worldui-<screen>-<version>.png`. The town sheet is Daggerfall's real RMB automaps (BLOCKS.BSA via
//! MAPS.BSA); the popup draws on TRAV0I04.IMG with SPOP.RCI's boxes. The wild zone, the junction map's paths, the
//! travel view's marks, the Imperial City's plan and the POI windows' contents are sample state.
mod common;

use common::{Shots, H, W};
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

const PX: Metrics = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };

fn put_canvas(q: &mut Quads, c: &Canvas, x: f64, y: f64, up: &mut dyn FnMut(&UiImage) -> TexId) {
    let img = c.image();
    let art = Art { tex: up(&img), w: img.width as f64, h: img.height as f64 };
    draw_art(q, art, PX, [x, y, art.w, art.h]);
}

fn page(q: &mut Quads, v: &PageView, font: &Font) {
    Page::default().draw(q, v, W as f64, H as f64, font);
}

// ── the town ─────────────────────────────────────────────────────────

struct Town {
    buildings: Vec<Building>,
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

fn town_buildings() -> Vec<Building> {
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

fn blob_mask() -> WildMask {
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

fn contours(m: &WildMask, ring: u8) -> Vec<Chain> {
    let inside = |x: i32, y: i32| m.ring_of_cell(x as i64, y as i64) >= ring;
    link_segments(&boundary_segments(&inside, m.width as i32, m.height as i32))
        .into_iter()
        .map(|c| c.into_iter().map(|(x, y)| (m.ox + x * m.cell, m.oy + y * m.cell)).collect())
        .collect()
}

struct Words;
impl ZoneWords for Words {
    fn ring_name(&self, r: u8) -> String {
        ["The Borderlands", "The Wilds", "The Heartlands", "The Heart"][(r.clamp(1, 4) - 1) as usize].into()
    }
    fn ring_bonus(&self, r: u8) -> String {
        format!("+{}% loot", 25 * r.clamp(1, 4) as u32)
    }
}

// ── travel ───────────────────────────────────────────────────────────

struct Trip;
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

struct Pace;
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

struct Roads;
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

struct Ed(Selection);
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

struct Shelf(Vec<ShelfItem>);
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

struct Queue(Vec<Submission>);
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

struct Hist(Vec<Revision>);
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

struct Uv(Vec<UvFace>);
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: places <out-dir> <version>")?;
    let ver = args.next().unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let font = shots.font("FONT0003.FNT")?;
    let arena2 = shots.arena2.clone();
    let read = move |name: &str| -> Option<Vec<u8>> {
        let hit = std::fs::read_dir(&arena2)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
        std::fs::read(hit.path()).ok()
    };
    let (w, h) = (W as f64, H as f64);
    let m = native_metrics(w, h);
    let mut out: Vec<(&str, Quads)> = Vec::new();

    // the town sheet: Daggerfall's blocks
    let (mb, cb, pb) = (
        read("MAPS.BSA").ok_or("MAPS.BSA")?,
        read("CLIMATE.PAK").ok_or("CLIMATE")?,
        read("POLITIC.PAK").ok_or("POLITIC")?,
    );
    let maps = MapsFile::new(&mb, &cb, &pb)?;
    let bay = maps.region(17)?;
    let city = bay.location_by_name("Daggerfall").ok_or("no Daggerfall")?;
    let loc = maps.location(17, city)?;
    let ext = &loc.exterior.exterior_data;
    let bsa = read("BLOCKS.BSA").ok_or("BLOCKS.BSA")?;
    let bf = BlocksFile::new(&bsa)?;
    let (gw, gh) = (ext.width as i32, ext.height as i32);
    let blocks: Vec<TownBlock> = ext
        .block_names
        .iter()
        .enumerate()
        .map(|(i, n)| TownBlock {
            x: i as i32 % gw,
            y: i as i32 / gw,
            auto_map: bf.block_by_name(n).ok().and_then(|b| block_auto_map(&b, false)).unwrap_or_default(),
            landmarks: vec![],
        })
        .collect();
    let town = Town { buildings: town_buildings() };
    let mut sheet = TownSheet::new(gw, gh, blocks.clone());
    let (sw, sh) = sheet.size();
    let paper = (w - 40.0, h - 40.0);
    let scale = (paper.0 / sw).min(paper.1 / sh);
    let view = SheetView::centred_on(sw / 2.0, sh / 2.0, scale, paper);
    let mut c = Canvas::new(paper.0 as u32, paper.1 as u32);
    sheet.plates(&view, paper, None, 0.0, &town);
    sheet.paint(&mut c, &view, 0.5, &town);
    let mut q = Quads::new();
    let mut up = |p: &UiImage| shots.ui.upload(&shots.gpu, p.width, p.height, &p.rgba);
    put_canvas(&mut q, &c, 20.0, 20.0, &mut up);
    sheet.draw_labels(&mut q, &font, 20.0, 20.0, 1.0, &town);
    draw_text(&mut q, &font, &town.title(), 28.0, 26.0, 2.0, [0.2, 0.13, 0.07, 1.0]);
    out.push(("townsheet", q));

    // the Imperial City: a slice over the city's plan
    let ring = |r: f64, n: usize| {
        (0..n)
            .map(|i| {
                let a = i as f64 / n as f64 * std::f64::consts::TAU;
                (r * IC_HALF_M * a.cos(), r * IC_HALF_M * a.sin())
            })
            .collect::<Vec<_>>()
    };
    let plan = ImperialPlan {
        fills: vec![
            (Ink::Water, ring(0.95, 96)),
            (Ink::Outer, ring(0.8, 96)),
            (Ink::DistrictA, ring(0.6, 96)),
            (Ink::Palace, ring(0.15, 48)),
        ],
        lines: vec![
            (Ink::Road, 40.0, 1.0, vec![(-0.8 * IC_HALF_M, 0.0), (0.8 * IC_HALF_M, 0.0)], 0.0),
            (Ink::Road, 40.0, 1.0, vec![(0.0, -0.8 * IC_HALF_M), (0.0, 0.8 * IC_HALF_M)], 0.0),
            (Ink::Gate, 30.0, 1.0, ring(0.8, 96), 0.0),
        ],
        labels: vec![
            PlanLabel {
                district: Some("Palace District".into()),
                landmark: None,
                at: (0.0, 0.0),
                size: 14.0,
                zoom: 0.0,
            },
            PlanLabel {
                district: Some("Market District".into()),
                landmark: None,
                at: (0.35 * IC_HALF_M, -0.3 * IC_HALF_M),
                size: 12.0,
                zoom: 0.0,
            },
            PlanLabel {
                district: Some("Temple District".into()),
                landmark: None,
                at: (-0.35 * IC_HALF_M, 0.3 * IC_HALF_M),
                size: 12.0,
                zoom: 0.0,
            },
        ],
    };
    let mid = IMPERIAL_SPAN * IMPERIAL_SPAN / 2;
    let mut ic = ImperialSheet::new(mid, TownSheet::new(gw, gh, blocks), plan);
    let (iw, ih) = ic.size();
    // zoomed on the city's heart, so the slice's own streets show inside the plan
    let iscale = 6.0 * (paper.0 / iw).min(paper.1 / ih);
    let iview = SheetView::centred_on(iw / 2.0, ih / 2.0, iscale, paper);
    let mut c = Canvas::new(paper.0 as u32, paper.1 as u32);
    ic.paint(&mut c, &iview, 0.0, &town);
    let mut q = Quads::new();
    put_canvas(&mut q, &c, 20.0, 20.0, &mut up);
    ic.draw_labels(&mut q, &font, &iview, 20.0, 20.0, 1.0);
    out.push(("imperial", q));

    // the wild zone map, its legend beside it
    let mask = blob_mask();
    let rings = [contours(&mask, 2), contours(&mask, 3), contours(&mask, 4)];
    let edge = contours(&mask, 1);
    let ink = ZoneInk::new(&mask, rings, edge.clone(), false, vec![Anchor { x: -1700.0, y: -280.0, ring: 2 }]);
    let zpaper = (w, h);
    let zview = zone_map_view(&mask, zpaper.0, zpaper.1, ZONE_LEGEND_W).ok_or("no zone")?;
    let places = vec![
        ZonePlace { x: -1675.0, y: -272.0, name: "Imperial City".into(), kind: "city".into() },
        ZonePlace { x: -1712.0, y: -300.0, name: "Chorrol".into(), kind: "city".into() },
        ZonePlace { x: -1640.0, y: -250.0, name: "Fort Ash".into(), kind: "dungeon".into() },
    ];
    let measure = |t: &str, size: f64| measure_text(&font.fnt, t) * size / 11.0;
    let mut c = Canvas::new(w as u32, h as u32);
    c.clear(dfo_ui_world::town::sheet::PAPER);
    let labels = paint_zone_map(&mut c, &zview, &mask, &ink, &places, 2.5, &measure);
    let mut q = Quads::new();
    put_canvas(&mut q, &c, 0.0, 0.0, &mut up);
    for (p, (x, y), size) in labels {
        let k = size / 11.0;
        draw_text(&mut q, &font, &p.name, x, y, k, [0.15, 0.1, 0.05, 1.0]);
    }
    let legend = zone_legend(Legend { ring: 3, laws: true, names: true, can_begin: true }, &Words);
    // the legend stands in the room the view leaves on the right, as the JS's side panel
    let mut lq = Quads::new();
    Page::default().draw(&mut lq, &legend, ZONE_LEGEND_W, h, &font);
    q.extend(lq.into_iter().map(|mut quad| {
        quad.x += w - ZONE_LEGEND_W;
        quad
    }));
    out.push(("wildzone", q));

    // the wild ink over the held map's paper: fog, the line, remains, crows, a giant
    let wink = WildInk::new(&mask, edge).ok_or("no fog")?;
    let mut c = Canvas::new(w as u32, h as u32);
    c.clear(hex(0xd8c49a, 1.0));
    let wview = SheetView { scale: zview.scale * 0.8, ..zview };
    paint_wild_zone(&mut c, &wview, &wink, false, 1.0);
    let rem = paint_wild_remains(&mut c, &wview, &[Remains { x: -1690.0, y: -290.0, minutes: Some(42) }], 0.3);
    paint_wild_crows(&mut c, &wview, &[Hall { x: -1650.0, y: -260.0 }], 1.2);
    paint_wild_giants(&mut c, &wview, &[Giant { x: -1700.0, y: -250.0, dead: false, here: true, g: 0.5 }], 0.7);
    let mut q = Quads::new();
    put_canvas(&mut q, &c, 0.0, 0.0, &mut up);
    for (t, (x, y)) in rem {
        let tw = measure_text(&font.fnt, &t);
        draw_text(&mut q, &font, &t, x - tw / 2.0, y, 1.0, [0.95, 0.9, 0.8, 1.0]);
    }
    draw_wild_marks(
        &mut q,
        &font,
        &[AlertPoint { x: 300.0, y: 200.0, distance: 30.0 }, AlertPoint { x: 700.0, y: 320.0, distance: 120.0 }],
        false,
        m.s,
    );
    out.push(("wildink", q));

    // travel: the control strip, the pace box, the junction map
    let mut q = Quads::new();
    draw_rect(&mut q, PX, 0.0, 0.0, w, h, [0.18, 0.22, 0.16, 1.0]);
    let mut ctl = TravelControl { destination: "Daggerfall".into(), ..TravelControl::default() };
    ctl.show();
    ctl.set_rate(4.0, true);
    ctl.show_message("Consult Map");
    ctl.draw(&mut q, m, &font, None);
    draw_pace(&mut q, m, &font, &Pace);
    let js = JunctionSettings::default();
    let mut jm = JunctionMap { enabled: true, ..JunctionMap::default() };
    jm.draw((-1205, -340), 0b0000_0001, &js, 7, &Roads);
    let ji = jm.image();
    let art = Art { tex: up(&ji), w: ji.width as f64, h: ji.height as f64 };
    draw_art(&mut q, art, m, [js.x, js.y, js.size, js.size]);
    out.push(("travelcontrol", q));

    // travel: the popup on TRAV0I04 with its boxes
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let boxes = MsgBoxArt {
        slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut up)?,
        buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut up)?,
    };
    let pop_art = load_img_art(&read, &pal, "TRAV0I04.IMG", &mut up).ok();
    let mut q = Quads::new();
    draw_rect(&mut q, PX, 0.0, 0.0, w, h, [0.1, 0.1, 0.12, 1.0]);
    let mut pop = TravelPopup::new(true, false);
    pop.draw(&mut q, m, &font, pop_art, Some(&boxes), &Trip);
    out.push(("travelpopup", q));

    // travel: the overworld view's HUD over a dark field
    let mut q = Quads::new();
    draw_rect(&mut q, PX, 0.0, 0.0, w, h, [0.22, 0.27, 0.2, 1.0]);
    let mk = |key: &str, label: &str, kind: &str, x, y| Mark {
        key: key.into(),
        label: label.into(),
        kind: kind.into(),
        x,
        y,
        front: true,
        pick: true,
        badge: false,
    };
    let p = |x, y| Some(Projected { x, y, front: true });
    let frame = ViewFrame {
        feet: Some(Projected { x: 480.0, y: 380.0, front: true }),
        heading: Some(35.0),
        where_: "Wrothgarian Mountains".into(),
        hint: travel_view_mouse_hint("WASD", "Esc"),
        trip: "To Daggerfall: 3 days".into(),
        sky: "Morning, clear".into(),
        route: vec![p(480.0, 380.0), p(560.0, 300.0), p(700.0, 260.0), p(1100.0, 120.0)],
        marks: vec![
            mk("d", "Daggerfall", "town", 700.0, 260.0),
            mk("t1", "Jae", "traveller", 400.0, 300.0),
            mk("t2", "Latty", "traveller", 410.0, 310.0),
            mk("s", "The Sea Wolf", "traveller ship", 1200.0, 450.0),
            mk("q", "Fort Ash", "quest", -100.0, 200.0),
        ],
    };
    TravelViewHud::default().draw(&mut q, &frame, w, h, m, &font);
    out.push(("travelview", q));

    // the POI editor's tabs
    let mut ed = PoiEditor::default();
    let ground = |q: &mut Quads| draw_rect(q, PX, 0.0, 0.0, w, h, [0.16, 0.18, 0.2, 1.0]);
    for (tab, name, sel) in [
        (0, "poieditor-tools", Selection::None),
        (1, "poieditor-editing", Selection::Poi("p1".into())),
        (3, "poieditor-inspector", Selection::Poi("p1".into())),
    ] {
        ed.tab = tab;
        let mut q = Quads::new();
        ground(&mut q);
        page(&mut q, &ed.build(&Ed(sel)).view, &font);
        out.push((name, q));
    }

    // the library and the keep dialog
    let it = |id: &str, name: &str, by: &str, tags: &[&str]| ShelfItem {
        id: id.into(),
        name: name.into(),
        tags: tags.iter().map(|t| t.to_string()).collect(),
        by: by.into(),
        parts: 3,
        triangles: 412,
    };
    let shelf = Shelf(vec![
        it("a", "Old well", "mob", &["ruin", "stone"]),
        it("b", "Broken tower", "Jae", &["tower"]),
        it("c", "Shrine", "Latty", &[]),
        it("d", "Cart", "Jae", &[]),
    ]);
    let mut q = Quads::new();
    ground(&mut q);
    page(&mut q, &library_page(&shelf).view, &font);
    out.push(("poilibrary", q));
    let mut q = Quads::new();
    ground(&mut q);
    page(&mut q, &keep_page(&Keep { name: "Old well".into(), parts: 3, lights: 1, ..Keep::default() }).view, &font);
    out.push(("poikeep", q));

    // the approvals queue and a history
    let sub = Submission {
        id: "w1".into(),
        rev: 2,
        name: "Old well".into(),
        kind: SubmissionKind::Change,
        author: "Jae".into(),
        submitted_at: 10_000.0 - 3700.0,
        stale: true,
        changes: vec!["Moved: the well's roof".into(), "New part: Bucket".into()],
        law: Some(Law::default()),
        note: String::new(),
        deciding: false,
    };
    let mut q = Quads::new();
    ground(&mut q);
    page(&mut q, &review_page(&Queue(vec![sub])).view, &font);
    out.push(("poireview", q));
    let rev = |rev, kind, state: &str, reviewer: Option<&str>| Revision {
        rev,
        kind,
        name: "Old well".into(),
        state: state.into(),
        author: "Jae".into(),
        at: 200_000.0 - rev as f64 * 40_000.0,
        reviewer: reviewer.map(Into::into),
        note: if rev == 1 { "Too tall.".into() } else { String::new() },
        has_doc: !matches!(kind, RevKind::Retire),
    };
    let hist = Hist(vec![
        rev(3, RevKind::Doc, "approved", Some("mob")),
        rev(2, RevKind::Doc, "approved", Some("mob")),
        rev(1, RevKind::Doc, "rejected", Some("mob")),
    ]);
    let mut q = Quads::new();
    ground(&mut q);
    page(&mut q, &history_page(&hist).view, &font);
    out.push(("poihistory", q));

    // the UV editor: its bars, its square beside
    let f = |uv: [(f64, f64); 3], lit: bool| UvFace { uv, seam: [false, true, false], lit_edge: [false; 3], lit };
    let uv = Uv(vec![
        f([(0.1, 0.1), (0.45, 0.1), (0.1, 0.45)], true),
        f([(0.45, 0.1), (0.45, 0.45), (0.1, 0.45)], true),
        f([(0.55, 0.55), (0.9, 0.6), (0.6, 0.9)], false),
        f([(0.9, 0.6), (0.95, 0.95), (0.6, 0.9)], false),
    ]);
    let mut q = Quads::new();
    ground(&mut q);
    // the bars on the left two thirds, the square beside them, as the JS dialog lays its canvas next to its rows
    let side = 300u32;
    Page::default().draw(&mut q, &uv_page(&uv).view, w - side as f64 - 20.0, h, &font);
    let mut c = Canvas::new(side, side);
    paint_uv(&mut c, &UvView::new(side as f64, side as f64), &uv, false);
    put_canvas(&mut q, &c, w - side as f64 - 10.0, (h - side as f64) / 2.0, &mut up);
    out.push(("poiuv", q));

    for (name, quads) in out {
        shots.save(&format!("{dir}/worldui-{name}-{ver}.png"), &quads)?;
    }
    Ok(())
}
