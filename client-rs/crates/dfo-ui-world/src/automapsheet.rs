//! The dungeon automap sheet (src/ui/automap/automapSheet.js, its flat plan): the level's plan on the held map's
//! parchment, a floor at a time. A floor of this map is a SHEET (a run of storeys none of which lies over another);
//! the stairs between storeys are drawn, and a press on a stair onto another sheet turns the page to it.
//!
//! The frame (the level's box, its storeys, sheets and stairs) is derived once over EVERY row, revealed or not, so the
//! map is never renumbered as the player explores; only the ink is what the player has seen. The sheet's own space is
//! plan units from the level's north-west corner: x east, y south ([`AutomapSheet::to_plan`] is the one seam).
//!
//! The solid sheet (automapSheet.js's EM3-3D half, [`AutomapSheet::set_solid`]) inks every sheet in the round through
//! [`crate::inksolid`]; its flat space is the orbit's turned sheet space, so a view over it is [`ink::View`] as well.
//! Departure: the GPU ink (inkDungeonGL) and the kept image are not ported; the CPU cell model draws every frame.
//! The note editor's rule (tryAddOrEditUserNote) stays with dfo-scenerules: a press that
//! would write a note answers [`SheetAct::Note`] for the app to run it. Names go out as [`InkLabel`]s, because the
//! CPU canvas draws no text: the window draws them with its font.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use dfo_society::automap_floors::{
    derive_floors, field_occupancy, floor_at, floor_plan, floor_triangles, group_sheets, level_field, plan_bounds,
    sheet_of_storey, storey_links, Bounds, Floor, FloorRow, Ink, LevelField, Occupancy as WorldOcc, PlanOpts, Seg,
    Sheet, StoreyLink, Wanted, FLOOR_MIN_GAP, LINK_JOIN, PLAN_CELL, SHEET_OVERLAP, STAIR_RISE, STOREY_MIN_AREA,
};

use crate::canvas::{Canvas, Pt, Rgba};
use crate::ink::{
    boundary_segments, fit_view, link_segments, pen, scale_min_of, to_map, to_paper, view_centred_on, Limits, View,
    FIT_MARGIN, HALO_PEN, SCALE_MAX,
};
use crate::inkplan::{
    self, plan_pen, FloorMarks, FloorStrip, BEACON_R, FLOOR_GRAB, FLOOR_MARK_GAP, FLOOR_MARK_R, MARK_R,
};
use crate::inksolid::{self, Orbit, OrbitFrame, SolidModel, SolidOpts};
use crate::mapui::{Measure, STRIP_GRAB};

/// What the window's foot says while this sheet is up.
pub const AUTOMAP_HINT: &str =
    "drag to pan · scroll to zoom · PgUp/PgDn floors · click a stair to take it · Esc to close";
/// The least zoom the map opens at, paper pixels per metre.
pub const READABLE_SCALE: f64 = 4.0;
/// Two marks of one stair onto the same sheet nearer than this (metres) are one.
pub const STAIR_MERGE: f64 = 6.0;
/// How far (m) outside a revealed row's box a teleporter or a campfire may stand and still count as seen with it.
pub const PORTAL_SEEN_TOL: f64 = 1.5;
/// How near a pointer must come to a mark, paper pixels.
pub const MARK_REACH: f64 = 12.0;
/// QUEST_MARK_LIFT: a quest's diamond stands this far (paper px) over its spot.
pub const QUEST_MARK_LIFT: f64 = 9.0;
pub const QUEST_FOLLOWED_TEXT: &str = "the quest you follow";
pub const QUEST_LEGEND_TEXT: &str = "Quest";
/// PARTY_LEGEND_TEXT: a party member with no name.
pub const PARTY_LEGEND_TEXT: &str = "Party member";
/// The party's dot, `#2f6fb0`.
pub const PARTY_FILL: Rgba = [47.0 / 255.0, 111.0 / 255.0, 176.0 / 255.0, 1.0];
/// STAIR_GLYPH.
pub const STAIR_TREAD: f64 = 4.5;
pub const STAIR_STEP: f64 = 3.0;
pub const STAIR_HEAD: f64 = 4.0;
pub const STAIR_LABEL: f64 = 11.0;
/// NOTE_PIN.
pub const NOTE_STEM: f64 = 16.0;
pub const NOTE_HEAD: f64 = 5.5;
pub const NOTE_FOOT: f64 = 2.0;
/// FLOOR_PARTY_DOT.
pub const FLOOR_PARTY_R: f64 = 3.0;
pub const FLOOR_PARTY_GAP: f64 = 5.0;

/// One row of the reveal index: its key, its geometry and its world box.
#[derive(Debug, Clone, Default)]
pub struct SheetRow {
    pub key: String,
    pub geom: FloorRow,
    pub aabb: Option<([f64; 3], [f64; 3])>,
}

/// A note the player wrote, world position.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub position: [f64; 3],
    pub note: String,
}

/// A teleporter pair the player has walked; either end may be unknown.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Portal {
    pub entrance: Option<[f64; 3]>,
    pub exit: Option<[f64; 3]>,
}

/// The automap record: what has been revealed and walked, the notes, the walked teleporters and the trail.
#[derive(Debug, Clone, Default)]
pub struct AutomapRecord {
    pub revealed: HashSet<String>,
    pub visited_this_run: HashSet<String>,
    pub entrance_discovered: bool,
    pub notes: BTreeMap<u32, Note>,
    pub teleporters: BTreeMap<String, Portal>,
    /// automapTrailPoints: where the player has stood (world), decoded by the app.
    pub trail: Vec<[f64; 3]>,
    pub trail_all: bool,
}

/// A party member's body.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyBody {
    pub name: String,
    pub feet: [f64; 3],
    pub yaw: f64,
}

/// A quest resource's place.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestMark {
    pub at: [f64; 3],
    pub name: String,
    pub followed: bool,
}

/// What the host hands the sheet each frame.
#[derive(Debug, Clone, Default)]
pub struct SheetWorld {
    pub record: AutomapRecord,
    pub player: Option<([f64; 3], f64)>,
    pub start_marker: Option<[f64; 3]>,
    pub inside_building: bool,
    pub title: String,
    pub party: Vec<PartyBody>,
    /// The level's portals (key -> ends); one stands on the map once its entrance's spot is seen.
    pub portals: Vec<(String, Portal)>,
    pub fires: Vec<[f64; 3]>,
    pub echoes: Vec<[f64; 3]>,
    pub quests: Vec<QuestMark>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    Note,
    Teleporter,
    Fire,
    Echo,
    Quest,
}

/// A mark on this sheet, plan units.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub kind: MarkKind,
    pub name: String,
    pub id: Option<u32>,
    pub followed: bool,
}

/// A stair this sheet has seen, plan units.
#[derive(Debug, Clone, PartialEq)]
pub struct Stair {
    pub y: f64,
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub up: bool,
    pub to: i16,
    pub cross: bool,
    pub known: bool,
    pub name: String,
}

/// A teleporter pair with both ends on this sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub x0: f64,
    pub z0: f64,
    pub x1: f64,
    pub z1: f64,
}

/// A name the window draws over the canvas with its font: paper pixels, `size` px high, anchored by `align`.
#[derive(Debug, Clone, PartialEq)]
pub struct InkLabel {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub align: (Anchor, Anchor),
    pub color: Rgba,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// The sheet's answer to a press or a key.
#[derive(Debug, Clone, PartialEq)]
pub enum SheetAct {
    /// Nothing changed.
    None,
    /// The page turned (a floor key, a strip row, a stair): repaint.
    Floor(usize),
    /// The orbit turned or tilted: the sheet repaints as it eases.
    Turn,
    /// Home: back on the player's floor; the window resets its view to [`AutomapSheet::home_view`].
    Home,
    /// Write or edit a note: on note `id`, or a new one at `at` (world). The app runs tryAddOrEditUserNote and asks
    /// for the words (`initial`).
    Note { id: Option<u32>, at: [f64; 3], initial: String },
}

/// The hover's words and whether the pointer is a hand.
#[derive(Debug, Clone, PartialEq)]
pub struct Hover {
    pub label: String,
    pub pointer: bool,
}

struct Frame {
    bounds: Option<Bounds>,
    floors: Vec<Floor>,
    field: Option<LevelField>,
    sheets: Vec<Sheet>,
    links: Vec<StoreyLink>,
    sheet_of: Vec<i16>,
    key_index: HashMap<String, usize>,
    full: HashMap<usize, Option<WorldOcc>>,
    pass: HashMap<usize, HashSet<i64>>,
    origin: (f64, f64),
}

/// The cut plan, in plan units.
#[derive(Debug, Clone)]
pub struct Cut {
    key: String,
    pub plan: inkplan::Plan,
    pub stairs: Vec<Stair>,
    pub seen: BTreeSet<i16>,
    /// The revealed floor on the plan's grid (rows north first), for notes and the rest view.
    occ: Option<PlanOcc>,
}

#[derive(Debug, Clone)]
struct PlanOcc {
    x0: f64,
    z0: f64,
    cell: f64,
    w: usize,
    h: usize,
    covered: Vec<bool>,
}

impl PlanOcc {
    /// occToPlan: a world grid (rows with +Z) re-seated in plan space, rows reversed.
    fn of(o: &WorldOcc, b: &Bounds) -> PlanOcc {
        let mut covered = vec![false; o.w * o.h];
        for y in 0..o.h {
            for x in 0..o.w {
                covered[y * o.w + x] = o.covered[(o.h - 1 - y) * o.w + x] == 1;
            }
        }
        PlanOcc { x0: o.x0 - b.x0, z0: (b.z1 - o.z0) - o.h as f64 * o.cell, cell: o.cell, w: o.w, h: o.h, covered }
    }
    fn at(&self, x: i64, y: i64) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.w
            && (y as usize) < self.h
            && self.covered[y as usize * self.w + x as usize]
    }
    fn extent(&self) -> Option<[f64; 4]> {
        let (mut gx0, mut gy0, mut gx1, mut gy1) = (usize::MAX, usize::MAX, 0, 0);
        let mut any = false;
        for gy in 0..self.h {
            for gx in 0..self.w {
                if self.covered[gy * self.w + gx] {
                    any = true;
                    gx0 = gx0.min(gx);
                    gx1 = gx1.max(gx);
                    gy0 = gy0.min(gy);
                    gy1 = gy1.max(gy);
                }
            }
        }
        any.then(|| {
            [
                self.x0 + gx0 as f64 * self.cell,
                self.z0 + gy0 as f64 * self.cell,
                self.x0 + (gx1 + 1) as f64 * self.cell,
                self.z0 + (gy1 + 1) as f64 * self.cell,
            ]
        })
    }
}

/// The dungeon sheet: built once per level (its rows), then handed the live record every frame.
pub struct AutomapSheet {
    rows: Vec<SheetRow>,
    frame: Frame,
    index: usize,
    cut: Option<Cut>,
    strip: Option<FloorStrip>,
    last_view: Option<View>,
    last_paper: f64,
    hover_row: Option<i32>,
    hover_note: Option<u32>,
    note_boxes: Vec<(u32, [f64; 4])>,
    /// The solid map on (mapSkin.js dungeonMap3dOn), its orbit, and each sheet's models per cut bucket.
    solid: bool,
    pub orbit: Orbit,
    last_paper_h: f64,
    /// The gauntlets' spans across the paper ([x0, x1]), where the orbit buttons keep clear of.
    last_hands: Vec<[f64; 2]>,
    hover_button: Option<&'static str>,
    solids: HashMap<usize, Solids>,
    /// The solid drawing kept while nothing it shows has changed (paintSolid's kept image), and what it was for.
    solid_image: Option<Kept>,
    /// Home was asked (the key or the button): the window stands its view at [`AutomapSheet::home_view`] again.
    want_home: bool,
    /// The orbit the view was last laid for (yaw, pitch), the turn's pivot (plan x, y, height) and where on the
    /// paper it stood, and whether Home left the view on the player (ME-PIVOT: a turn then goes about them).
    framed_at: Option<(f64, f64)>,
    pivot: Option<([f64; 3], Pt)>,
    me_lock: bool,
}

/// One sheet's kept solid models (solidOf's `kept`): the reveal they were made for, its classification, and a model
/// per sixteenth of a turn.
struct Solids {
    seen_key: String,
    classified: Option<inksolid::Classified>,
    by_cut: HashMap<i64, Option<SolidModel>>,
}

/// The kept solid drawing: what it was drawn for, and the sheet-space corner of its margin.
struct Kept {
    key: String,
    img: Canvas,
    u0: f64,
    v0: f64,
}

/// automapSheet.js IMAGE_MARGIN: the kept image reaches half a paper past each edge.
pub const IMAGE_MARGIN: f64 = 0.5;

/// automapSheet.js CUT_STEP: the cutaway is remade each sixteenth of a turn.
pub const CUT_STEP: f64 = std::f64::consts::PI / 8.0;
/// automapSheet.js ABOVE_STRENGTH: sheets over the one up are inked lighter.
pub const ABOVE_STRENGTH: f64 = 0.7;
/// automapSheet.js SOLID_PAD_BASE: the margin round the turned level, plus the floors' span.
pub const SOLID_PAD_BASE: f64 = 48.0;

fn adapt_segments(inside: &dyn Fn(i64, i64) -> bool, w: i64, h: i64) -> Vec<Seg> {
    boundary_segments(&|x, y| inside(x as i64, y as i64), w as i32, h as i32)
        .into_iter()
        .map(|s| [s[0] as i64, s[1] as i64, s[2] as i64, s[3] as i64])
        .collect()
}

fn adapt_link(segs: &[Seg]) -> Vec<Vec<(f64, f64)>> {
    let segs: Vec<[i32; 4]> = segs.iter().map(|s| [s[0] as i32, s[1] as i32, s[2] as i32, s[3] as i32]).collect();
    link_segments(&segs)
}

fn aabb_contains(b: &([f64; 3], [f64; 3]), p: [f64; 3], tol: f64) -> bool {
    (0..3).all(|i| p[i] >= b.0[i] - tol && p[i] <= b.1[i] + tol)
}

impl AutomapSheet {
    /// ensureFrame: the level's frame over every row, and the sheet the player stands on (`feet_y`).
    pub fn new(rows: Vec<SheetRow>, feet_y: Option<f64>) -> AutomapSheet {
        let geoms: Vec<&FloorRow> = rows.iter().map(|r| &r.geom).collect();
        let tris = floor_triangles(&geoms);
        let bounds = plan_bounds(&tris, PLAN_CELL);
        let floors = derive_floors(&tris, FLOOR_MIN_GAP, STOREY_MIN_AREA);
        let field =
            if bounds.is_some() && !floors.is_empty() { level_field(&geoms, &floors, PLAN_CELL, bounds) } else { None };
        let sheets = group_sheets(field.as_ref(), &floors, SHEET_OVERLAP, STAIR_RISE);
        let links = storey_links(field.as_ref(), STAIR_RISE, LINK_JOIN);
        let sheet_of = sheet_of_storey(&sheets, floors.len());
        let key_index = rows.iter().enumerate().map(|(i, r)| (r.key.clone(), i)).collect();
        let origin = bounds.map(|b| (b.x0, b.z1)).unwrap_or((0.0, 0.0));
        let frame = Frame {
            bounds,
            floors,
            field,
            sheets,
            links,
            sheet_of,
            key_index,
            full: HashMap::new(),
            pass: HashMap::new(),
            origin,
        };
        let mut s = AutomapSheet {
            rows,
            frame,
            index: 0,
            cut: None,
            strip: None,
            last_view: None,
            last_paper: 0.0,
            hover_row: None,
            hover_note: None,
            note_boxes: Vec::new(),
            solid: false,
            orbit: Orbit::default(),
            last_paper_h: 0.0,
            last_hands: Vec::new(),
            hover_button: None,
            solid_image: None,
            want_home: false,
            framed_at: None,
            pivot: None,
            me_lock: false,
            solids: HashMap::new(),
        };
        if let Some(i) = feet_y.and_then(|y| s.sheet_at(y)) {
            s.index = i;
        }
        s
    }

    /// World (x, z) into plan units: x from the west edge, y south from the north edge.
    pub fn to_plan(&self, x: f64, z: f64) -> Pt {
        (x - self.frame.origin.0, self.frame.origin.1 - z)
    }

    /// Plan units back to world (x, z).
    pub fn from_plan(&self, px: f64, py: f64) -> Pt {
        (px + self.frame.origin.0, self.frame.origin.1 - py)
    }

    /// The sheet a height is on: its nearest storey's sheet.
    pub fn sheet_at(&self, y: f64) -> Option<usize> {
        let s = floor_at(&self.frame.floors, y);
        if s < 0 {
            return None;
        }
        self.frame.sheet_of.get(s as usize).and_then(|&i| usize::try_from(i).ok())
    }

    /// Which sheet is up.
    pub fn floor(&self) -> usize {
        self.index
    }

    /// The level's sheets, bottom first.
    pub fn floors(&self) -> &[Sheet] {
        &self.frame.sheets
    }

    /// The storeys underneath.
    pub fn storeys(&self) -> &[Floor] {
        &self.frame.floors
    }

    /// The plan's own size in plan units: the level's box.
    pub fn size(&self) -> (f64, f64) {
        if self.solid {
            let fr = self.orbit_now();
            return (fr.width, fr.height);
        }
        self.plan_size()
    }

    fn plan_size(&self) -> (f64, f64) {
        match self.frame.bounds {
            Some(b) => ((b.x1 - b.x0).max(1.0), (b.z1 - b.z0).max(1.0)),
            None => (1.0, 1.0),
        }
    }

    /// The solid map on or off (the window's view must be refit: [`AutomapSheet::size`] changes space).
    pub fn set_solid(&mut self, on: bool) {
        self.solid = on;
    }
    pub fn solid(&self) -> bool {
        self.solid
    }

    /// orbitNow: the turned space at the orbit, widened by the margin round the level.
    pub fn orbit_now(&self) -> OrbitFrame {
        let (w, h) = self.plan_size();
        let mut fr = inksolid::orbit_frame(w, h, self.orbit.yaw, self.orbit.pitch);
        let fl = &self.frame.floors;
        let span = match (fl.first(), fl.last()) {
            (Some(a), Some(b)) => (b.y - a.y).max(0.0),
            _ => 0.0,
        };
        let pad = SOLID_PAD_BASE + span;
        fr.umin -= pad;
        fr.vmin -= pad;
        fr.width += 2.0 * pad;
        fr.height += 2.0 * pad;
        fr
    }

    /// groundY: the live sheet's height, the ground the flat space is laid at.
    fn ground_y(&self) -> f64 {
        self.frame.sheets.get(self.index).map_or(0.0, |s| s.y)
    }

    /// paperOf / the flat plan's toPaper: plan point (px, py) at height `y` (else the ground) on the paper.
    pub fn paper_of(&self, view: View, px: f64, py: f64, y: Option<f64>) -> Pt {
        if !self.solid {
            return to_paper(view, px, py);
        }
        let g = self.ground_y();
        let [u, v] = inksolid::to_sheet(&self.orbit_now(), px, py, y.unwrap_or(g), g);
        to_paper(view, u, v)
    }

    /// planOfPaper on the live ground (toMap on the flat plan).
    fn plan_of_paper(&self, view: View, px: f64, py: f64) -> Pt {
        let (u, v) = to_map(view, px, py);
        if !self.solid {
            return (u, v);
        }
        let [x, y] = inksolid::from_sheet(&self.orbit_now(), u, v);
        (x, y)
    }

    /// solidOf: sheet `i` as solid cells for cut bucket `bucket`, kept until the reveal moves.
    fn solid_of(&mut self, w: &SheetWorld, i: usize, bucket: i64) -> Option<&SolidModel> {
        if self.frame.field.is_none() || self.frame.bounds.is_none() || i >= self.frame.sheets.len() {
            return None;
        }
        let use_trail = !w.record.trail.is_empty() && !w.record.trail_all && !w.inside_building;
        let walked = self.walked_keys(w);
        let seen_key = format!(
            "{}|{}|{}",
            w.record.revealed.len(),
            walked.len(),
            if use_trail { w.record.trail.len().to_string() } else { "all".into() }
        );
        let n = self.rows.len();
        let revealed = inksolid::row_mask_of(&self.frame.key_index, n, Some(&w.record.revealed));
        let walked = inksolid::row_mask_of(&self.frame.key_index, n, Some(walked));
        let pass: HashSet<usize> = self.pass_cells(i).into_iter().filter_map(|k| usize::try_from(k).ok()).collect();
        let f = &self.frame;
        let kept = self.solids.entry(i).or_insert_with(|| Solids {
            seen_key: String::new(),
            classified: None,
            by_cut: HashMap::new(),
        });
        if kept.seen_key != seen_key {
            *kept = Solids { seen_key, classified: None, by_cut: HashMap::new() };
        }
        if !kept.by_cut.contains_key(&bucket) {
            let (fl, b) = (f.field.as_ref()?, f.bounds?);
            let storey_y: Vec<f64> = f.floors.iter().map(|s| s.y).collect();
            let opts = SolidOpts {
                revealed: Some(&revealed),
                walked: Some(&walked),
                pass: Some(&pass),
                plan_x0: fl.x0 - b.x0,
                plan_y0: b.z1 - (fl.z0 + fl.h as f64 * fl.cell),
                rise: None,
                storey_y: Some(&storey_y),
                trail: use_trail.then_some(w.record.trail.as_slice()),
                cut_yaw: Some(bucket as f64 * CUT_STEP),
            };
            let model = inksolid::build_solid(Some(fl), &f.sheets[i].storeys, &opts, kept.classified.clone());
            kept.classified = model.as_ref().map(|m| m.classified.clone());
            kept.by_cut.insert(bucket, model);
        }
        kept.by_cut.get(&bucket).and_then(|m| m.as_ref())
    }

    /// paintSolid's CPU half: every sheet at its own height, lowest first, those over the one up lighter; the
    /// quick sketch while the orbit moves.
    fn paint_solid(&mut self, c: &mut Canvas, w: &SheetWorld, view: View) {
        let bucket = (self.orbit.yaw / CUT_STEP).round() as i64;
        let n = self.frame.sheets.len();
        for i in 0..n {
            self.solid_of(w, i, bucket);
        }
        let mut layers = Vec::new();
        for i in 0..n {
            if let Some(model) = self.solids.get(&i).and_then(|k| k.by_cut.get(&bucket)).and_then(|m| m.as_ref()) {
                if model.count > 0 {
                    let strength = if i > self.index { ABOVE_STRENGTH } else { inksolid::GHOST[0] };
                    layers.push(inksolid::Layer { model, strength });
                }
            }
        }
        let seen: Vec<&str> = (0..n).filter_map(|i| self.solids.get(&i)).map(|k| k.seen_key.as_str()).collect();
        let key = format!(
            "{:.5}|{:.5}|{}|{}|{}x{}|{}",
            self.orbit.yaw,
            self.orbit.pitch,
            view.scale,
            self.index,
            c.width,
            c.height,
            seen.join(",")
        );
        let (sc, pw, ph) = (view.scale, c.width as f64, c.height as f64);
        let (vw, vh) = (pw / sc, ph / sc);
        // a pan inside the kept image's margin is one blit of it
        if let Some(k) = &self.solid_image {
            let inside = k.key == key
                && view.ox >= k.u0
                && view.oy >= k.v0
                && view.ox + vw <= k.u0 + k.img.width as f64 / sc
                && view.oy + vh <= k.v0 + k.img.height as f64 / sc;
            if inside {
                c.draw_over_at(&k.img, ((k.u0 - view.ox) * sc).round() as i64, ((k.v0 - view.oy) * sc).round() as i64);
                return;
            }
        }
        let draft = self.orbit.moving();
        // the solid is inked on a clear layer (its cuts erase), then laid over the parchment; at rest the layer
        // takes a margin of half the paper round it (IMAGE_MARGIN), so a pan blits it
        let m = if draft { 0.0 } else { IMAGE_MARGIN };
        let (u0, v0) = (view.ox - vw * m, view.oy - vh * m);
        let (lw, lh) = ((pw * (1.0 + 2.0 * m)).ceil(), (ph * (1.0 + 2.0 * m)).ceil());
        let cam =
            inksolid::Camera::new(self.orbit_now(), inksolid::View { ox: u0, oy: v0, scale: sc }, self.ground_y());
        let opts = inksolid::PaintOpts { paper_w: lw, paper_h: lh, clear: false, draft };
        let mut layer = Canvas::new(lw as u32, lh as u32);
        inksolid::paint_solid_static(&mut layer, &layers, &cam, opts);
        c.draw_over_at(&layer, ((u0 - view.ox) * sc).round() as i64, ((v0 - view.oy) * sc).round() as i64);
        self.solid_image = (!draft).then_some(Kept { key, img: layer, u0, v0 });
    }

    /// headingOnPaper: the caret's heading on the turned sheet (the plan heading on the flat plan).
    fn caret_yaw(&self, view: View, x: f64, z: f64, y: Option<f64>, yaw: f64) -> f64 {
        if !self.solid {
            return yaw;
        }
        inksolid::heading_on_paper(
            |px, py| {
                let (a, b) = self.paper_of(view, px, py, y);
                [a, b]
            },
            x,
            z,
            yaw,
        )
    }

    /// viewMoved: a pan or a zoom lets go of Me's lock and of the turn's pivot.
    pub fn view_moved(&mut self) {
        self.me_lock = false;
        self.pivot = None;
    }

    /// exploredMiddle: the middle of everything revealed (plan units) at the height of the floors between.
    fn explored_middle(&self, w: &SheetWorld) -> Option<[f64; 3]> {
        let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for r in self.rows.iter().filter(|r| w.record.revealed.contains(&r.key)) {
            let Some((a, b)) = r.aabb else { continue };
            let (px0, pz0) = self.to_plan(a[0], b[2]);
            let (px1, pz1) = self.to_plan(b[0], a[2]);
            (x0, z0, x1, z1) = (x0.min(px0), z0.min(pz0), x1.max(px1), z1.max(pz1));
            (lo, hi) = (lo.min(a[1]), hi.max(b[1]));
        }
        (x1 >= x0).then(|| [(x0 + x1) / 2.0, (z0 + z1) / 2.0, (lo + hi) / 2.0])
    }

    /// reframe: the view after the orbit moved, so the pivot (the player while Me's lock holds, else the middle of
    /// what is explored) keeps its paper point through a turn or a tilt. None when the view needs no change.
    pub fn reframe(&mut self, w: &SheetWorld, view: View) -> Option<View> {
        if !self.solid {
            return None;
        }
        let now = (self.orbit.yaw, self.orbit.pitch);
        let Some(at) = self.framed_at else {
            self.framed_at = Some(now);
            return None;
        };
        let settled = !self.orbit.moving();
        if (at.0 - now.0).abs() < 1e-6 && (at.1 - now.1).abs() < 1e-6 {
            if settled {
                self.pivot = None;
            }
            return None;
        }
        let g = self.ground_y();
        let (yaw, pitch) = (self.orbit.yaw, self.orbit.pitch);
        let before = {
            self.orbit.yaw = at.0;
            self.orbit.pitch = at.1;
            let fr = self.orbit_now();
            (self.orbit.yaw, self.orbit.pitch) = (yaw, pitch);
            fr
        };
        if self.pivot.is_none() {
            let me =
                w.player.filter(|_| self.me_lock).and_then(|(f, _)| self.player_here(w).map(|(x, z, _)| [x, z, f[1]]));
            let pw = me.or_else(|| self.explored_middle(w)).unwrap_or_else(|| {
                let (pw, ph) = self.plan_size();
                [pw / 2.0, ph / 2.0, g]
            });
            let [u, v] = inksolid::to_sheet(&before, pw[0], pw[1], pw[2], g);
            self.pivot = Some((pw, ((u - view.ox) * view.scale, (v - view.oy) * view.scale)));
        }
        let (pw, pp) = self.pivot?;
        let [u2, v2] = inksolid::to_sheet(&self.orbit_now(), pw[0], pw[1], pw[2], g);
        self.framed_at = Some(now);
        if settled {
            self.pivot = None;
        }
        Some(View { ox: u2 - pp.0 / view.scale, oy: v2 - pp.1 / view.scale, scale: view.scale })
    }

    /// Was Home asked since the last call? (backToMe: the window re-centres on the player.)
    pub fn take_home(&mut self) -> bool {
        std::mem::take(&mut self.want_home)
    }

    /// The orbit button under a paper point, on the solid sheet.
    fn button_at(&self, px: f64, py: f64) -> Option<inksolid::OrbitButton> {
        if !self.solid {
            return None;
        }
        let layout = inksolid::orbit_buttons_layout(self.last_paper, self.last_paper_h, &self.last_hands);
        inksolid::orbit_button_hit(&layout, px, py).copied()
    }

    /// pressButton: the orbit's turn, tilt and flat, a floor up or down, or back to the player.
    fn press_button(&mut self, w: &SheetWorld, id: &str) -> SheetAct {
        match id {
            "floorUp" => self.key(w, "PageUp"),
            "floorDown" => self.key(w, "PageDown"),
            "home" => self.key(w, "Home"),
            _ if self.orbit.press(id) => SheetAct::Turn,
            _ => SheetAct::None,
        }
    }

    /// The orbit eases toward its goal; answers whether it moved (the sheet repaints).
    pub fn tick(&mut self, dt: f64) -> bool {
        let moving = self.solid && self.orbit.moving();
        if moving {
            self.orbit.ease(dt);
        }
        moving
    }

    fn walked_keys<'a>(&self, w: &'a SheetWorld) -> &'a HashSet<String> {
        if w.inside_building {
            &w.record.revealed
        } else {
            &w.record.visited_this_run
        }
    }

    fn you_sheet(&self, w: &SheetWorld) -> Option<usize> {
        w.player.and_then(|(feet, _)| self.sheet_at(feet[1]))
    }

    fn cut_key(&self, w: &SheetWorld) -> String {
        let r = &w.record;
        format!(
            "{}|{}|{}|{}|{}|{}|{:?}|{}|{}",
            self.index,
            r.revealed.len(),
            self.walked_keys(w).len(),
            r.entrance_discovered as u8,
            r.notes.len(),
            r.teleporters.len(),
            self.you_sheet(w),
            r.trail.len(),
            r.trail_all as u8
        )
    }

    fn rows_in(&self, keys: &HashSet<String>) -> Vec<&FloorRow> {
        self.rows.iter().filter(|r| keys.contains(&r.key)).map(|r| &r.geom).collect()
    }

    fn full_floor(&mut self, i: usize) -> Option<WorldOcc> {
        let f = &mut self.frame;
        let (field, sheet) = (f.field.as_ref()?, f.sheets.get(i)?);
        let storeys: Vec<i64> = sheet.storeys.iter().map(|&s| s as i64).collect();
        f.full.entry(i).or_insert_with(|| field_occupancy(Some(field), &storeys, None)).clone()
    }

    fn pass_cells(&mut self, i: usize) -> HashSet<i64> {
        let f = &mut self.frame;
        let (links, sheet_of) = (&f.links, &f.sheet_of);
        f.pass
            .entry(i)
            .or_insert_with(|| {
                let on = |s: i64| usize::try_from(s).ok().and_then(|s| sheet_of.get(s)).copied().unwrap_or(-1);
                let mut out = HashSet::new();
                for l in links {
                    if on(l.from) == i as i16 && on(l.to) != i as i16 {
                        out.extend(l.far.iter().map(|&k| k as i64));
                    }
                }
                out
            })
            .clone()
    }

    /// ensure: the cut plan for the sheet that is up, rebuilt when the sheet or the reveal moves.
    pub fn ensure(&mut self, w: &SheetWorld) -> Option<&Cut> {
        if self.rows.is_empty() || self.frame.sheets.is_empty() {
            return None;
        }
        let key = self.cut_key(w);
        if self.cut.as_ref().is_some_and(|c| c.key == key) {
            return self.cut.as_ref();
        }
        let storeys: Vec<f64> = self.frame.sheets[self.index].storeys.iter().map(|&s| s as f64).collect();
        let full = self.full_floor(self.index);
        let pass = self.pass_cells(self.index);
        let seen_rows = self.rows_in(&w.record.revealed);
        let ink = || Ink { segments: Some(&adapt_segments), link: Some(&adapt_link) };
        let plan = floor_plan(
            &seen_rows,
            &Wanted::Many(storeys.clone()),
            PlanOpts {
                ink: ink(),
                floors: Some(self.frame.floors.clone()),
                bounds: self.frame.bounds,
                full: full.as_ref(),
                pass: Some(&pass),
                ..PlanOpts::default()
            },
        );
        let walked = self.walked_keys(w);
        let tint = (!walked.is_empty()).then(|| {
            floor_plan(
                &self.rows_in(walked),
                &Wanted::Many(storeys),
                PlanOpts {
                    ink: ink(),
                    floors: Some(self.frame.floors.clone()),
                    bounds: self.frame.bounds,
                    ..PlanOpts::default()
                },
            )
        });
        let stairs = self.stairs_on(plan.occupancy.as_ref(), w);
        let b = self.frame.bounds.unwrap_or(Bounds { x0: 0.0, z0: 0.0, x1: 0.0, z1: 0.0 });
        let seat = |chains: &[Vec<(f64, f64)>]| -> Vec<Vec<Pt>> {
            chains.iter().map(|c| c.iter().map(|&(x, z)| self.to_plan(x, z)).collect()).collect()
        };
        let occ = plan.occupancy.as_ref().map(|o| PlanOcc::of(o, &b));
        let walked_occ = tint.as_ref().and_then(|t| t.occupancy.as_ref()).map(|o| {
            let p = PlanOcc::of(o, &b);
            inkplan::Occupancy { x0: p.x0, z0: p.z0, cell: p.cell, w: p.w, h: p.h, walked: p.covered }
        });
        let ink_plan = inkplan::Plan {
            chains: seat(&plan.chains),
            open_chains: seat(&plan.open_chains),
            marks: Vec::new(),
            entrance: None,
            walked: walked_occ,
        };
        let seen = self.seen_sheets(&w.record.revealed);
        self.cut = Some(Cut { key, plan: ink_plan, stairs, seen, occ });
        self.cut.as_ref()
    }

    /// The sheets the strip lists: the walked ones, the player's own, the one up and a quest's - or, with no trail,
    /// every one. Bottom first.
    pub fn listed_sheets(&self, w: &SheetWorld) -> Vec<usize> {
        let all: Vec<usize> = self.frame.sheets.iter().map(|s| s.index).collect();
        let use_trail = !w.record.trail.is_empty() && !w.record.trail_all && !w.inside_building;
        if !use_trail {
            return all;
        }
        let mut keep: BTreeSet<usize> = w.record.trail.iter().filter_map(|p| self.sheet_at(p[1])).collect();
        keep.extend(self.you_sheet(w));
        keep.insert(self.index);
        keep.extend(w.quests.iter().filter_map(|q| self.sheet_at(q.at[1])));
        all.into_iter().filter(|i| keep.contains(i)).collect()
    }

    fn stairs_on(&self, occ: Option<&WorldOcc>, w: &SheetWorld) -> Vec<Stair> {
        let mut out: Vec<Stair> = Vec::new();
        let Some(occ) = occ else { return out };
        let f = &self.frame;
        let listed = self.listed_sheets(w);
        let on = |s: i64| usize::try_from(s).ok().and_then(|s| f.sheet_of.get(s)).copied().unwrap_or(-1);
        let me = self.index as i16;
        for l in &f.links {
            if on(l.from) != me {
                continue;
            }
            let to = on(l.to);
            let inside = to == me;
            if inside && l.from > l.to {
                continue;
            }
            if !l.cells.iter().any(|&k| occ.covered.get(k as usize) == Some(&1)) {
                continue;
            }
            let (x, z) = self.to_plan(l.x, l.z);
            let up = inside || to > me;
            if out.iter().any(|s| s.to == to && s.up == up && (s.x - x).hypot(s.z - z) < STAIR_MERGE) {
                continue;
            }
            let known = inside || listed.contains(&(to as usize));
            let label = usize::try_from(to).ok().and_then(|t| f.sheets.get(t)).map(|s| s.label.as_str()).unwrap_or("");
            let way = if up { "up" } else { "down" };
            let name = if inside {
                String::new()
            } else if known {
                format!("{way} to {label}")
            } else {
                format!("{way} - not explored yet")
            };
            let y = usize::try_from(l.from)
                .ok()
                .and_then(|i| f.floors.get(i))
                .map(|s| s.y)
                .unwrap_or(f.sheets[self.index].y);
            out.push(Stair { y, x, z, dx: l.dx, dz: -l.dz, up, to, cross: !inside, known, name });
        }
        out
    }

    fn seen_sheets(&self, keys: &HashSet<String>) -> BTreeSet<i16> {
        let mut out = BTreeSet::new();
        let Some(field) = &self.frame.field else { return out };
        if keys.is_empty() {
            return out;
        }
        let mut mask = vec![false; self.rows.len()];
        for k in keys {
            if let Some(&i) = self.frame.key_index.get(k) {
                mask[i] = true;
            }
        }
        for e in 0..field.count {
            if mask.get(field.row[e] as usize) == Some(&true) {
                if let Some(&s) = usize::try_from(field.storey[e]).ok().and_then(|s| self.frame.sheet_of.get(s)) {
                    out.insert(s);
                }
            }
        }
        out
    }

    fn mine(&self, y: f64) -> bool {
        self.sheet_at(y) == Some(self.index)
    }

    /// Where a row-seen thing stands: inside (with the tolerance) some revealed row's box.
    fn seen_spot(&self, w: &SheetWorld, p: [f64; 3]) -> bool {
        self.rows.iter().any(|r| {
            w.record.revealed.contains(&r.key) && r.aabb.as_ref().is_some_and(|b| aabb_contains(b, p, PORTAL_SEEN_TOL))
        })
    }

    /// Every mark this sheet carries, plan units: notes, walked teleporters (an end whose partner is on another
    /// sheet says which), seen unwalked ones, seen campfires, echoes and quest marks.
    pub fn marks_here(&self, w: &SheetWorld) -> Vec<Mark> {
        let mut out = Vec::new();
        if self.frame.sheets.is_empty() {
            return out;
        }
        let mut push = |p: [f64; 3], kind, name: String, id, followed| {
            let (x, z) = self.to_plan(p[0], p[2]);
            out.push(Mark { x, z, y: p[1], kind, name, id, followed });
        };
        for (&id, n) in &w.record.notes {
            if self.mine(n.position[1]) {
                push(n.position, MarkKind::Note, n.note.clone(), Some(id), false);
            }
        }
        for t in w.record.teleporters.values() {
            let ends = [t.entrance, t.exit];
            for (i, p) in ends.iter().enumerate() {
                let Some(p) = *p else { continue };
                if !self.mine(p[1]) {
                    continue;
                }
                let there = ends[1 - i].and_then(|o| self.sheet_at(o[1]));
                let name = match there {
                    Some(s) if s != self.index => format!("to {}", self.frame.sheets[s].label),
                    _ => String::new(),
                };
                push(p, MarkKind::Teleporter, name, None, false);
            }
        }
        for (key, t) in &w.portals {
            if w.record.teleporters.contains_key(key) {
                continue;
            }
            let Some(p) = t.entrance else { continue };
            if self.mine(p[1]) && self.seen_spot(w, p) {
                push(p, MarkKind::Teleporter, "Teleporter".into(), None, false);
            }
        }
        for &p in &w.fires {
            if self.mine(p[1]) && self.seen_spot(w, p) {
                push(p, MarkKind::Fire, "Campfire".into(), None, false);
            }
        }
        for &p in &w.echoes {
            if self.mine(p[1]) {
                push(p, MarkKind::Echo, "Moved".into(), None, false);
            }
        }
        for q in &w.quests {
            if self.mine(q.at[1]) {
                push(q.at, MarkKind::Quest, q.name.clone(), None, q.followed);
            }
        }
        out
    }

    /// The teleporter pairs with both ends on this sheet.
    pub fn links_here(&self, w: &SheetWorld) -> Vec<Link> {
        let mut out = Vec::new();
        for t in w.record.teleporters.values() {
            let (Some(a), Some(b)) = (t.entrance, t.exit) else { continue };
            if !self.mine(a[1]) || !self.mine(b[1]) {
                continue;
            }
            let (x0, z0) = self.to_plan(a[0], a[2]);
            let (x1, z1) = self.to_plan(b[0], b[2]);
            out.push(Link { x0, z0, x1, z1 });
        }
        out
    }

    /// The player in plan units with their yaw, only while they stand on this sheet.
    pub fn player_here(&self, w: &SheetWorld) -> Option<(f64, f64, f64)> {
        let (feet, yaw) = w.player?;
        if self.frame.sheets.is_empty() || !self.mine(feet[1]) {
            return None;
        }
        let (x, z) = self.to_plan(feet[0], feet[2]);
        Some((x, z, yaw))
    }

    /// The party members on this sheet: plan units, yaw, name.
    pub fn party_here(&self, w: &SheetWorld) -> Vec<(f64, f64, f64, String)> {
        w.party
            .iter()
            .filter(|m| m.feet.iter().all(|v| v.is_finite()) && self.mine(m.feet[1]))
            .map(|m| {
                let (x, z) = self.to_plan(m.feet[0], m.feet[2]);
                let name =
                    if m.name.trim().is_empty() { PARTY_LEGEND_TEXT.to_string() } else { m.name.trim().to_string() };
                (x, z, m.yaw, name)
            })
            .collect()
    }

    /// The sheets the party stands on.
    pub fn party_storeys(&self, w: &SheetWorld) -> BTreeSet<usize> {
        w.party
            .iter()
            .filter(|m| m.feet.iter().all(|v| v.is_finite()))
            .filter_map(|m| self.sheet_at(m.feet[1]))
            .collect()
    }

    /// The way in, while found, on its own sheet.
    pub fn entrance_here(&self, w: &SheetWorld) -> Option<Pt> {
        let sm = w.start_marker?;
        if !w.record.entrance_discovered || self.frame.sheets.is_empty() || !self.mine(sm[1]) {
            return None;
        }
        Some(self.to_plan(sm[0], sm[2]))
    }

    fn exit_sheet(&self, w: &SheetWorld) -> Option<usize> {
        let sm = w.start_marker?;
        if !w.record.entrance_discovered {
            return None;
        }
        self.sheet_at(sm[1])
    }

    /// A sheet up (+1) or down (-1): the next one the strip lists that way.
    pub fn step(&mut self, w: &SheetWorld, by: i32) -> bool {
        let list = self.listed_sheets(w);
        let next =
            if by > 0 { list.iter().find(|&&i| i > self.index) } else { list.iter().rev().find(|&&i| i < self.index) };
        match next {
            Some(&n) => self.set_floor(n),
            None => false,
        }
    }

    /// Turns the page to sheet `next` (clamped); false when it is already up.
    pub fn set_floor(&mut self, next: usize) -> bool {
        let want = next.min(self.frame.sheets.len().saturating_sub(1));
        if want == self.index {
            return false;
        }
        self.index = want;
        self.cut = None;
        self.hover_row = None;
        true
    }

    /// The floor keys: PageUp/BracketRight a floor up, PageDown/BracketLeft down, Home back to the player's floor.
    pub fn key(&mut self, w: &SheetWorld, code: &str) -> SheetAct {
        let moved = match code {
            "PageUp" | "BracketRight" => self.step(w, 1),
            "PageDown" | "BracketLeft" => self.step(w, -1),
            "KeyQ" | "KeyE" | "KeyR" | "KeyF" | "KeyP" if self.solid => {
                match code {
                    "KeyQ" => self.orbit.turn(-1.0),
                    "KeyE" => self.orbit.turn(1.0),
                    "KeyR" => self.orbit.tilt(1.0),
                    "KeyF" => self.orbit.tilt(-1.0),
                    _ => self.orbit.toggle_flat(),
                }
                return SheetAct::Turn;
            }
            "Home" => {
                if let Some(s) = self.you_sheet(w) {
                    self.set_floor(s);
                }
                self.want_home = true;
                self.me_lock = self.solid;
                self.framed_at = None;
                self.pivot = None;
                return SheetAct::Home;
            }
            _ => false,
        };
        if moved {
            SheetAct::Floor(self.index)
        } else {
            SheetAct::None
        }
    }

    /// homeView: what has been seen on this sheet, at a readable size, centred on the player (else on what was seen).
    pub fn home_view(&mut self, w: &SheetWorld, limits: &Limits) -> View {
        let p = self.player_here(w);
        if self.solid {
            // the turned sheet: the player (else the level's middle) in sheet space, at a readable size
            let (cx, cz, y) = match p {
                Some((x, z, _)) => (x, z, w.player.map(|(f, _)| f[1])),
                None => (self.plan_size().0 / 2.0, self.plan_size().1 / 2.0, None),
            };
            let g = self.ground_y();
            let [u, v] = inksolid::to_sheet(&self.orbit_now(), cx, cz, y.unwrap_or(g), g);
            return view_centred_on(u, v, READABLE_SCALE.max(scale_min_of(limits)), limits);
        }
        let ext = self.ensure(w).and_then(|c| c.occ.as_ref()).and_then(|o| o.extent());
        if ext.is_none() && p.is_none() {
            return fit_view(limits, None);
        }
        let min = scale_min_of(limits);
        let fit = ext.map_or(min, |e| {
            FIT_MARGIN * (limits.paper_w / (e[2] - e[0]).max(1.0)).min(limits.paper_h / (e[3] - e[1]).max(1.0))
        });
        let want = READABLE_SCALE.max(fit);
        let scale = min.max(if want > SCALE_MAX && min < SCALE_MAX { SCALE_MAX } else { want });
        let (cx, cy) = match (p, ext) {
            (Some((x, z, _)), _) => (x, z),
            (None, Some(e)) => ((e[0] + e[2]) / 2.0, (e[1] + e[3]) / 2.0),
            (None, None) => unreachable!("handled above"),
        };
        view_centred_on(cx, cy, scale, limits)
    }

    fn strip_wide(&self, px: f64, py: f64) -> Option<i32> {
        let st = self.strip.as_ref()?;
        let rows = &st.rows;
        let (first, last) = (rows.first()?, rows.last()?);
        let x0 = rows.iter().map(|r| r.at.x).fold(f64::INFINITY, f64::min) - STRIP_GRAB * 4.0 * st.scale;
        let (y0, y1) = (first.at.y - STRIP_GRAB * st.scale, last.at.y + last.at.h + STRIP_GRAB * st.scale);
        if px < x0 || py < y0 || py > y1 {
            return None;
        }
        rows.iter()
            .filter(|r| r.more == 0)
            .min_by(|a, b| {
                let d = |r: &inkplan::FloorRow| (py - (r.at.y + r.at.h / 2.0)).abs();
                d(a).total_cmp(&d(b))
            })
            .map(|r| r.index)
    }

    fn strip_at(&self, px: f64, py: f64) -> Option<i32> {
        let st = self.strip.as_ref()?;
        inkplan::floor_strip_hit(st, px, py).or_else(|| self.strip_wide(px, py))
    }

    fn mark_paper(&self, x: f64, z: f64) -> Option<Pt> {
        self.last_view.map(|v| self.paper_of(v, x, z, None))
    }

    fn nearest_mark(&self, w: &SheetWorld, px: f64, py: f64) -> Option<Mark> {
        let marks = self.marks_here(w);
        if let Some(&(id, _)) =
            self.note_boxes.iter().rev().find(|(_, b)| px >= b[0] && px <= b[2] && py >= b[1] && py <= b[3])
        {
            if let Some(m) = marks.iter().find(|m| m.kind == MarkKind::Note && m.id == Some(id)) {
                return Some(m.clone());
            }
        }
        let mut best = None;
        let mut best_d = MARK_REACH * MARK_REACH;
        for m in marks {
            let (x, y) = self.mark_paper(m.x, m.z)?;
            let mut d = (x - px).powi(2) + (y - py).powi(2);
            if m.kind == MarkKind::Quest {
                d = d.min((x - px).powi(2) + (y - QUEST_MARK_LIFT - py).powi(2));
            }
            if d < best_d {
                best_d = d;
                best = Some(m);
            }
        }
        best
    }

    fn nearest_stair(&mut self, w: &SheetWorld, px: f64, py: f64) -> Option<Stair> {
        let v = self.last_view?;
        if self.solid {
            return None;
        }
        let stairs = self.ensure(w)?.stairs.clone();
        let mut best = None;
        let mut best_d = MARK_REACH * MARK_REACH;
        for s in stairs {
            let (x, y) = to_paper(v, s.x, s.z);
            let d = (x - px).powi(2) + (y - py).powi(2);
            if d < best_d {
                best_d = d;
                best = Some(s);
            }
        }
        best
    }

    /// Is this paper point one of the sheet's buttons (a strip row or a note's pin)? A press there never starts a pan.
    pub fn control(&self, px: f64, py: f64) -> bool {
        self.button_at(px, py).is_some()
            || self.strip_at(px, py).is_some()
            || self.note_boxes.iter().any(|(_, b)| px >= b[0] && px <= b[2] && py >= b[1] && py <= b[3])
    }

    /// pickAt: a strip row turns the page; a note's pin opens it to rename; a stair onto a known floor turns to it.
    pub fn pick_at(&mut self, w: &SheetWorld, px: f64, py: f64) -> SheetAct {
        if let Some(b) = self.button_at(px, py) {
            return self.press_button(w, b.id);
        }
        if let Some(row) = self.strip_at(px, py) {
            return if self.set_floor(row.max(0) as usize) { SheetAct::Floor(self.index) } else { SheetAct::None };
        }
        if self.note_boxes.iter().any(|(_, b)| px >= b[0] && px <= b[2] && py >= b[1] && py <= b[3]) {
            return self.mark(w, px, py);
        }
        match self.nearest_stair(w, px, py) {
            Some(s) if s.cross && s.known && self.set_floor(s.to.max(0) as usize) => SheetAct::Floor(self.index),
            _ => SheetAct::None,
        }
    }

    /// The middle button (and a click on a pin) writes a note: on a note, that note; on revealed floor, a new one at
    /// the height of this sheet's revealed storey under the pointer.
    pub fn mark(&mut self, w: &SheetWorld, px: f64, py: f64) -> SheetAct {
        let Some(v) = self.last_view else { return SheetAct::None };
        if self.frame.sheets.is_empty() {
            return SheetAct::None;
        }
        if let Some(m) = self.nearest_mark(w, px, py).filter(|m| m.kind == MarkKind::Note) {
            let n = m.id.and_then(|id| w.record.notes.get(&id));
            return SheetAct::Note {
                id: m.id,
                at: n.map_or([0.0; 3], |n| n.position),
                initial: n.map(|n| n.note.clone()).unwrap_or_default(),
            };
        }
        let (mx, my) = self.plan_of_paper(v, px, py);
        let on = self
            .ensure(w)
            .and_then(|c| c.occ.as_ref())
            .is_some_and(|o| o.at(((mx - o.x0) / o.cell).floor() as i64, ((my - o.z0) / o.cell).floor() as i64));
        if !on {
            return SheetAct::None;
        }
        let (wx, wz) = self.from_plan(mx, my);
        SheetAct::Note { id: None, at: [wx, self.note_height(w, wx, wz), wz], initial: String::new() }
    }

    fn note_height(&self, w: &SheetWorld, wx: f64, wz: f64) -> f64 {
        let f = &self.frame;
        let sheet = &f.sheets[self.index];
        if let Some(fl) = &f.field {
            let (gx, gz) = (((wx - fl.x0) / fl.cell).floor(), ((wz - fl.z0) / fl.cell).floor());
            if gx >= 0.0 && gz >= 0.0 && (gx as usize) < fl.w && (gz as usize) < fl.h {
                let k = gz as usize * fl.w + gx as usize;
                for e in fl.start[k] as usize..fl.start[k + 1] as usize {
                    let s = fl.storey[e];
                    let key = self.rows.get(fl.row[e] as usize).map(|r| &r.key);
                    if s >= 0
                        && sheet.storeys.contains(&(s as usize))
                        && key.is_some_and(|k| w.record.revealed.contains(k))
                    {
                        return f.floors[s as usize].y;
                    }
                }
            }
        }
        sheet.y
    }

    /// hoverLabel: a strip row its floor's name; a party member their name; a note how to change it; a quest what
    /// its diamond means; a mark its name; a stair where it goes; else the level's title.
    pub fn hover(&mut self, w: &SheetWorld, px: f64, py: f64) -> Hover {
        self.hover_row = None;
        self.hover_note = None;
        self.hover_button = None;
        if let Some(b) = self.button_at(px, py) {
            self.hover_button = Some(b.id);
            return Hover { label: b.tip.to_string(), pointer: true };
        }
        if let Some(row) = self.strip_at(px, py) {
            self.hover_row = Some(row);
            let label =
                self.frame.sheets.iter().find(|s| s.index as i32 == row).map(|s| s.label.clone()).unwrap_or_default();
            return Hover { label, pointer: true };
        }
        if let Some(v) = self.last_view {
            for (x, z, _, name) in self.party_here(w) {
                let (mx, my) = self.paper_of(v, x, z, None);
                if (mx - px).powi(2) + (my - py).powi(2) <= MARK_REACH * MARK_REACH {
                    return Hover { label: name, pointer: false };
                }
            }
        }
        if let Some(m) = self.nearest_mark(w, px, py) {
            let label = match m.kind {
                MarkKind::Note => {
                    self.hover_note = m.id;
                    let n = if m.name.is_empty() { "Note" } else { &m.name };
                    format!("{n} - click to rename, empty to remove")
                }
                MarkKind::Quest => {
                    let n = if m.name.is_empty() { QUEST_LEGEND_TEXT } else { &m.name };
                    format!("{n} - {}", if m.followed { QUEST_FOLLOWED_TEXT } else { QUEST_LEGEND_TEXT })
                }
                _ if m.name.is_empty() => w.title.clone(),
                _ => m.name,
            };
            return Hover { label, pointer: true };
        }
        if let Some(s) = self.nearest_stair(w, px, py) {
            let label = if s.cross { format!("Stairs {}", s.name) } else { "Stairs up".into() };
            return Hover { label, pointer: s.cross && s.known };
        }
        Hover { label: w.title.clone(), pointer: false }
    }

    /// Does the sheet repaint on the beacon's beat (the way in, a party, a lit row or pin, an echo here)?
    pub fn breathes(&self, w: &SheetWorld) -> bool {
        self.entrance_here(w).is_some()
            || w.echoes.iter().any(|p| self.mine(p[1]))
            || !w.party.is_empty()
            || self.hover_row.is_some()
            || self.hover_note.is_some()
    }

    /// paintStatic: the plan (the walked wash, the walls, the open edges), the stairs, then the floor strip down
    /// the right edge. `hands` are the gauntlets' boxes over the paper. Answers the stair names and the strip.
    pub fn paint_static(
        &mut self,
        c: &mut Canvas,
        w: &SheetWorld,
        view: View,
        reserve_top: f64,
        hands: &[[f64; 4]],
        measure: Option<Measure>,
    ) -> Vec<InkLabel> {
        let paper_w = c.width as f64;
        self.last_view = Some(view);
        self.last_paper = paper_w;
        self.last_paper_h = c.height as f64;
        self.last_hands = hands.iter().map(|h| [h[0], h[2]]).collect();
        self.ensure(w);
        let labels = if self.solid {
            self.paint_solid(c, w, view);
            Vec::new()
        } else {
            let plan = self.cut.as_ref().map(|c| c.plan.clone()).unwrap_or_default();
            inkplan::paint_plan(c, &plan, view, None, true);
            let stairs = self.cut.as_ref().map(|c| c.stairs.clone()).unwrap_or_default();
            paint_stairs(c, view, &stairs, hands)
        };
        let listed: Vec<inkplan::Floor> = self
            .listed_sheets(w)
            .into_iter()
            .map(|i| inkplan::Floor { index: i as i32, label: self.frame.sheets[i].label.clone() })
            .collect();
        let marks = FloorMarks {
            you: self.you_sheet(w).map(|s| s as i32),
            exit: self.exit_sheet(w).map(|s| s as i32),
            quest: w.quests.iter().filter_map(|q| self.sheet_at(q.at[1])).map(|s| s as i32).collect(),
            seen: self.cut.as_ref().map(|c| c.seen.iter().map(|&s| s as i32).collect()),
            reserve_top,
            hands: hands.to_vec(),
        };
        let strip = inkplan::floor_strip_layout(&listed, self.index as i32, paper_w, measure, &marks);
        if let Some(b) = strip_band(&strip, paper_w) {
            c.fill_rect(b[0], b[1], b[2] - b[0], b[3] - b[1], [60.0 / 255.0, 44.0 / 255.0, 24.0 / 255.0, 0.10]);
        }
        paint_strip_marks(c, &strip);
        self.strip = Some(strip);
        labels
    }

    /// The strip's last layout (draw it with [`inkplan::draw_floor_strip`]).
    pub fn strip(&self) -> Option<&FloorStrip> {
        self.strip.as_ref()
    }

    /// paintOverlay: teleporter links, the marks, the way in (breathing with `pulse` 0..1), the party, the player's
    /// caret, the lit strip row and the party's floors on the strip. Answers the marks' names.
    pub fn paint_overlay(&mut self, c: &mut Canvas, w: &SheetWorld, view: View, pulse: f64) -> Vec<InkLabel> {
        self.last_view = Some(view);
        let mut labels = Vec::new();
        for l in self.links_here(w) {
            let (a, b) = (self.paper_of(view, l.x0, l.z0, None), self.paper_of(view, l.x1, l.z1, None));
            c.stroke_dashed(&[a, b], 1.2, 2.0, 3.0, plan_pen::MARK);
        }
        self.note_boxes.clear();
        for m in self.marks_here(w) {
            let (x, y) = self.paper_of(view, m.x, m.z, Some(m.y));
            let name = |text: String, dy: f64, size: f64, color: Rgba| InkLabel {
                text,
                x,
                y: y + dy,
                size,
                align: (Anchor::Middle, Anchor::Start),
                color,
            };
            match m.kind {
                MarkKind::Note => {
                    let lit = m.id.is_some() && m.id == self.hover_note;
                    paint_note_pin(c, x, y, lit);
                    let (hx, hy) = (x, y - NOTE_STEM);
                    let mut x1 = hx + NOTE_HEAD + 2.0;
                    if !m.name.is_empty() {
                        x1 = hx + NOTE_HEAD + 7.0 + m.name.chars().count() as f64 * 6.5;
                        labels.push(InkLabel {
                            text: m.name.clone(),
                            x: hx + NOTE_HEAD + 7.0,
                            y: hy,
                            size: 12.0,
                            align: (Anchor::Start, Anchor::Middle),
                            color: plan_pen::NOTE,
                        });
                    }
                    if let Some(id) = m.id {
                        self.note_boxes.push((id, [hx - NOTE_HEAD - 3.0, hy - NOTE_HEAD - 3.0, x1 + 2.0, y + 3.0]));
                    }
                }
                MarkKind::Echo => {
                    let k = MARK_R * (2.0 + pulse * 0.6);
                    c.stroke_circle((x, y), MARK_R * 0.9, 1.4, plan_pen::BEACON);
                    for (ux, uy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                        c.stroke(
                            &[(x + ux * MARK_R * 1.3, y + uy * MARK_R * 1.3), (x + ux * k, y + uy * k)],
                            1.4,
                            plan_pen::BEACON,
                        );
                    }
                    labels.push(name(m.name, MARK_R * 2.0 + 2.0, 11.0, plan_pen::NOTE));
                }
                MarkKind::Quest => {
                    paint_quest_diamond(c, x, y - QUEST_MARK_LIFT, m.followed);
                    labels.push(name(m.name, MARK_R + 2.0, 11.0, plan_pen::NOTE));
                }
                MarkKind::Fire => {
                    let r = MARK_R;
                    let flame = [
                        (x, y - r * 1.4),
                        (x + r * 0.7, y - r * 0.3),
                        (x, y + r * 0.5),
                        (x - r * 0.7, y - r * 0.3),
                        (x, y - r * 1.4),
                    ];
                    c.stroke(&flame, 1.4, plan_pen::MARK);
                    c.stroke(&[(x - r, y + r), (x + r, y + r)], 1.4, plan_pen::MARK);
                    labels.push(name(m.name, r + 2.0, 11.0, plan_pen::MARK));
                }
                MarkKind::Teleporter => {
                    c.stroke_circle((x, y), MARK_R, 1.4, plan_pen::MARK);
                    c.stroke_circle((x, y), MARK_R * 0.5, 1.4, plan_pen::MARK);
                    if !m.name.is_empty() {
                        labels.push(name(m.name, MARK_R + 2.0, 11.0, plan_pen::MARK));
                    }
                }
            }
        }
        if let Some((ex, ez)) = self.entrance_here(w) {
            let (x, y) = self.paper_of(view, ex, ez, w.start_marker.map(|s| s[1]));
            c.stroke_circle((x, y), BEACON_R + pulse * 2.0, 1.8, plan_pen::BEACON);
            let r = BEACON_R;
            c.stroke(&[(x, y + r * 0.55), (x, y - r * 0.55)], 1.8, plan_pen::BEACON);
            c.stroke(
                &[(x - r * 0.4, y - r * 0.15), (x, y - r * 0.55), (x + r * 0.4, y - r * 0.15)],
                1.8,
                plan_pen::BEACON,
            );
        }
        for (x, z, yaw, _) in self.party_here(w) {
            let (px, py) = self.paper_of(view, x, z, None);
            let yaw = self.caret_yaw(view, x, z, None, yaw);
            crate::ink::paint_caret(c, px, py, yaw, PARTY_FILL);
        }
        if let Some((x, z, yaw)) = self.player_here(w) {
            let feet = w.player.map(|(f, _)| f[1]);
            let (px, py) = self.paper_of(view, x, z, feet);
            let yaw = self.caret_yaw(view, x, z, feet, yaw);
            crate::ink::paint_caret(c, px, py, yaw, plan_pen::CARET);
        }
        if let (Some(st), Some(row)) = (&self.strip, self.hover_row) {
            if let Some(b) = row_band(st, self.last_paper, row) {
                c.fill_rect(b[0], b[1], b[2] - b[0], b[3] - b[1], [60.0 / 255.0, 44.0 / 255.0, 24.0 / 255.0, 0.16]);
            }
        }
        if self.solid {
            let layout = inksolid::orbit_buttons_layout(self.last_paper, self.last_paper_h, &self.last_hands);
            if let Some((x, y, size)) = inksolid::paint_orbit_buttons(c, &layout, self.orbit.flat(), self.hover_button)
            {
                labels.push(InkLabel {
                    text: "3D".into(),
                    x,
                    y,
                    size,
                    align: (Anchor::Middle, Anchor::Middle),
                    color: crate::ink::pen::LINE,
                });
            }
        }
        if let Some(st) = &self.strip {
            let on = self.party_storeys(w);
            for r in st.rows.iter().filter(|r| r.more == 0 && on.contains(&(r.index.max(0) as usize))) {
                let cx = r.at.x - FLOOR_PARTY_GAP * st.scale - FLOOR_PARTY_R * st.scale - FLOOR_GRAB;
                c.fill_circle((cx, r.at.y + r.at.h / 2.0), FLOOR_PARTY_R * st.scale, PARTY_FILL);
            }
        }
        labels
    }

    /// The window's foot words.
    pub fn hint(&self) -> &'static str {
        AUTOMAP_HINT
    }
}

/// The strip's plate box (`x0, y0, x1, y1`): a faint wash so the list reads as a thing to press.
fn strip_band(st: &FloorStrip, paper_w: f64) -> Option<[f64; 4]> {
    let (first, last) = (st.rows.first()?, st.rows.last()?);
    let x0 = st.rows.iter().map(|r| r.at.x).fold(f64::INFINITY, f64::min) - STRIP_GRAB * 4.0 * st.scale;
    let y0 = first.at.y - STRIP_GRAB * st.scale;
    let y1 = last.at.y + last.at.h + STRIP_GRAB * st.scale;
    Some([x0, y0, paper_w - 4.0 * st.scale, y1])
}

/// The band one strip row owns (half-way to its neighbours), for the hover's wash.
fn row_band(st: &FloorStrip, paper_w: f64, row: i32) -> Option<[f64; 4]> {
    let b = strip_band(st, paper_w)?;
    let i = st.rows.iter().position(|r| r.index == row && r.more == 0)?;
    let r = &st.rows[i].at;
    let g = STRIP_GRAB * st.scale;
    let up = if i > 0 { (st.rows[i - 1].at.y + st.rows[i - 1].at.h + r.y) / 2.0 } else { r.y - g };
    let dn = if i + 1 < st.rows.len() { (r.y + r.h + st.rows[i + 1].at.y) / 2.0 } else { r.y + r.h + g };
    Some([b[0], up, b[2], dn])
}

/// paintStairs: three treads across the flight and an arrowhead up it, haloed; a stair onto another sheet carries
/// its name past the head unless a gauntlet or an earlier name is there.
pub fn paint_stairs(c: &mut Canvas, view: View, stairs: &[Stair], hands: &[[f64; 4]]) -> Vec<InkLabel> {
    let mut labels = Vec::new();
    let mut placed: Vec<[f64; 4]> = Vec::new();
    for s in stairs {
        let (x, y) = to_paper(view, s.x, s.z);
        let len = s.dx.hypot(s.dz);
        let (dx, dy) = if len > 1e-6 { (s.dx / len, s.dz / len) } else { (0.0, -1.0) };
        let (nx, ny) = (-dy, dx);
        let ink = if s.cross { plan_pen::STAIR } else { plan_pen::MARK };
        let hx = x + dx * (STAIR_STEP + STAIR_HEAD + 1.5);
        let hy = y + dy * (STAIR_STEP + STAIR_HEAD + 1.5);
        let head = [
            (hx - dx * STAIR_HEAD - nx * STAIR_HEAD * 0.8, hy - dy * STAIR_HEAD - ny * STAIR_HEAD * 0.8),
            (hx, hy),
            (hx - dx * STAIR_HEAD + nx * STAIR_HEAD * 0.8, hy - dy * STAIR_HEAD + ny * STAIR_HEAD * 0.8),
        ];
        for (pen_w, color) in [(2.0 * HALO_PEN + 1.2, pen::HALO), (1.2, ink)] {
            for t in [-STAIR_STEP, 0.0, STAIR_STEP] {
                let (cx, cy) = (x + dx * t, y + dy * t);
                c.stroke(
                    &[(cx - nx * STAIR_TREAD, cy - ny * STAIR_TREAD), (cx + nx * STAIR_TREAD, cy + ny * STAIR_TREAD)],
                    pen_w,
                    color,
                );
            }
            c.stroke(&head, pen_w, color);
        }
        if !(s.cross && !s.name.is_empty()) {
            continue;
        }
        let lx = x + dx * (STAIR_STEP + STAIR_HEAD + 5.0);
        let ly = y + dy * (STAIR_STEP + STAIR_HEAD + 5.0);
        if hands.iter().any(|h| lx >= h[0] && lx <= h[2] && ly >= h[1] && ly <= h[3]) {
            continue;
        }
        let ha = if dx.abs() < 0.35 {
            Anchor::Middle
        } else if dx > 0.0 {
            Anchor::Start
        } else {
            Anchor::End
        };
        let va = if dy.abs() < 0.35 {
            Anchor::Middle
        } else if dy > 0.0 {
            Anchor::Start
        } else {
            Anchor::End
        };
        let tw = s.name.chars().count() as f64 * STAIR_LABEL * 0.5;
        let bx = match ha {
            Anchor::Middle => lx - tw / 2.0,
            Anchor::Start => lx,
            Anchor::End => lx - tw,
        };
        let by = match va {
            Anchor::Middle => ly - STAIR_LABEL / 2.0,
            Anchor::Start => ly,
            Anchor::End => ly - STAIR_LABEL,
        };
        let bx_ = [bx - 2.0, by - 1.0, bx + tw + 2.0, by + STAIR_LABEL + 1.0];
        if placed.iter().any(|b| b[0] < bx_[2] && bx_[0] < b[2] && b[1] < bx_[3] && bx_[1] < b[3]) {
            continue;
        }
        placed.push(bx_);
        labels.push(InkLabel {
            text: s.name.clone(),
            x: lx,
            y: ly,
            size: STAIR_LABEL,
            align: (ha, va),
            color: plan_pen::STAIR,
        });
    }
    labels
}

/// paintNotePin: a stem up from a dot on the floor to a round head in the beacon's pen, haloed; the lit one (under
/// the pointer) a size larger with a ring.
pub fn paint_note_pin(c: &mut Canvas, x: f64, y: f64, lit: bool) {
    let r = NOTE_HEAD * if lit { 1.3 } else { 1.0 };
    let hy = y - NOTE_STEM;
    c.stroke(&[(x, y), (x, hy + r)], 2.0 * HALO_PEN + 1.4, pen::HALO);
    c.stroke_circle((x, hy), r, 2.0 * HALO_PEN + 1.4, pen::HALO);
    c.stroke(&[(x, y), (x, hy + r)], 1.4, plan_pen::NOTE);
    c.fill_circle((x, y), NOTE_FOOT, plan_pen::NOTE);
    c.fill_circle((x, hy), r, plan_pen::BEACON);
    c.stroke_circle((x, hy), r, 1.2, plan_pen::NOTE);
    if lit {
        c.stroke_circle((x, hy), r + 3.0, 1.0, plan_pen::NOTE);
    }
}

/// paintFloorStrip's marks after a floor's word: the player's caret, the way out's ring, a quest's diamond.
fn paint_strip_marks(c: &mut Canvas, st: &FloorStrip) {
    let s = st.scale;
    // a chevron row (more floors that way) is ink, not a glyph
    for r in st.rows.iter().filter(|r| r.more != 0) {
        let (cx, cy, k, d) = (r.at.x + r.at.w / 2.0, r.at.y + r.at.h / 2.0, r.at.h * 0.28, r.more as f64);
        let pts = [(cx - k * 1.4, cy + d * k * 0.6), (cx, cy - d * k * 0.6), (cx + k * 1.4, cy + d * k * 0.6)];
        c.stroke(&pts, 2.0 * HALO_PEN + 1.4 * s, pen::HALO);
        c.stroke(&pts, 1.4 * s, pen::SOFT);
    }
    for r in st.rows.iter().filter(|r| r.more == 0) {
        let mut mx = r.at.x + r.at.w + FLOOR_MARK_GAP * s;
        let my = r.at.y + r.at.h / 2.0;
        let k = FLOOR_MARK_R * s;
        if r.you {
            let tri = [(mx, my), (mx + k * 1.6, my - k), (mx + k * 1.6, my + k), (mx, my)];
            c.stroke(&tri, 2.0 * HALO_PEN, pen::HALO);
            c.fill_poly(&tri[..3], plan_pen::CARET);
            mx += k * 1.6 + FLOOR_MARK_GAP * s;
        }
        if r.exit {
            c.stroke_circle((mx + k, my), k, 1.6 * s, plan_pen::BEACON);
            mx += k * 2.0 + FLOOR_MARK_GAP * s;
        }
        if r.quest {
            paint_quest_diamond(c, mx + k * 1.2, my, false);
        }
    }
}

/// paintQuestMark: a gold diamond edged in ink, filled for the followed quest.
pub fn paint_quest_diamond(c: &mut Canvas, x: f64, y: f64, followed: bool) {
    let r = 5.0;
    let ring = [(x, y - r), (x + r, y), (x, y + r), (x - r, y)];
    if followed {
        c.fill_poly(&ring, pen::SELECT);
    }
    let mut closed = ring.to_vec();
    closed.push(ring[0]);
    c.stroke(&closed, 1.4, pen::LINE);
}

/// A pen's colour laid on the parchment: the UI pipeline draws a glyph opaque (the classic art law), so a pen's
/// alpha is mixed into its colour here.
pub fn on_paper(c: Rgba) -> Rgba {
    let p = crate::ink::PARCHMENT;
    [p[0] + (c[0] - p[0]) * c[3], p[1] + (c[1] - p[1]) * c[3], p[2] + (c[2] - p[2]) * c[3], 1.0]
}

/// Draws the ink's names with `font` at paper-to-window metrics `m`.
pub fn draw_labels(
    out: &mut dfo_ui::Quads,
    font: &dfo_ui::text::Font,
    labels: &[InkLabel],
    m: dfo_ui::native::Metrics,
) {
    use dfo_ui::text::{measure_text, shadow_text, Label};
    for l in labels {
        let scale = crate::mapui::font_scale(font, l.size);
        let w = measure_text(&font.fnt, &l.text) * scale;
        let h = l.size;
        let x = match l.align.0 {
            Anchor::Start => l.x,
            Anchor::Middle => l.x - w / 2.0,
            Anchor::End => l.x - w,
        };
        let y = match l.align.1 {
            Anchor::Start => l.y,
            Anchor::Middle => l.y - h / 2.0,
            Anchor::End => l.y - h,
        };
        let lab = Label { color: on_paper(l.color), shadow_offset: 0.0, scale, ..Label::default() };
        shadow_text(out, font, &l.text, m, x, y, lab);
    }
}

/// paintFloorStrip's words: each floor's label (the live one in the name's pen and ruled under, the rest soft, an
/// unseen one fainter), each pen laid on the parchment ([`on_paper`]). The marks after the words are on the canvas.
pub fn draw_strip_words(
    out: &mut dfo_ui::Quads,
    font: &dfo_ui::text::Font,
    strip: &FloorStrip,
    m: dfo_ui::native::Metrics,
) {
    use dfo_ui::text::{shadow_text, Label};
    let scale = crate::mapui::font_scale(font, strip.font_px);
    for r in strip.rows.iter().filter(|r| r.more == 0) {
        let mut color = if r.live { pen::NAME } else { pen::SOFT };
        if r.faint {
            color[3] *= inkplan::FLOOR_UNSEEN_ALPHA;
        }
        let lab = Label { color: on_paper(color), shadow_offset: 0.0, scale, ..Label::default() };
        shadow_text(out, font, &r.label, m, r.at.x, r.at.y, lab);
        if r.live {
            let rule = inkplan::FLOOR_RULE * strip.scale;
            dfo_ui::native::draw_rect(out, m, r.at.x, r.at.y + r.at.h, r.at.w, rule, on_paper(pen::LINE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat square floor `s` metres on a side at height `y`, centred on (cx, cz).
    fn slab(key: &str, cx: f64, cz: f64, y: f64, s: f64) -> SheetRow {
        let h = s / 2.0;
        let positions = vec![cx - h, y, cz - h, cx + h, y, cz - h, cx + h, y, cz + h, cx - h, y, cz + h];
        let normals = vec![0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0];
        SheetRow {
            key: key.into(),
            geom: FloorRow {
                positions: Some(positions),
                indices: Some(vec![0, 2, 1, 0, 3, 2]),
                normals: Some(normals),
                matrix: None,
            },
            aabb: Some(([cx - h, y - 0.1, cz - h], [cx + h, y + 3.0, cz + h])),
        }
    }

    fn world(revealed: &[&str], feet: [f64; 3]) -> SheetWorld {
        SheetWorld {
            record: AutomapRecord { revealed: revealed.iter().map(|s| s.to_string()).collect(), ..Default::default() },
            player: Some((feet, 0.0)),
            title: "Castle Test".into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_seam_puts_north_up_the_paper() {
        let sheet = AutomapSheet::new(vec![slab("a", 10.0, 10.0, 0.0, 20.0)], Some(0.0));
        let (w, h) = sheet.size();
        assert!(w > 20.0 && h > 20.0);
        // the north edge (largest z) is plan y 0, the south edge is plan y = height
        let north = sheet.to_plan(10.0, 21.0);
        let south = sheet.to_plan(10.0, -1.0);
        assert!(north.1.abs() < 1e-9 && (south.1 - h).abs() < 1e-9);
        assert_eq!(sheet.from_plan(north.0, north.1), (10.0, 21.0));
    }

    #[test]
    fn two_stacked_floors_are_two_sheets_and_the_map_opens_on_the_players() {
        let rows = vec![slab("lo", 0.0, 0.0, 0.0, 20.0), slab("hi", 0.0, 0.0, 8.0, 20.0)];
        let sheet = AutomapSheet::new(rows.clone(), Some(8.0));
        assert_eq!(sheet.floors().len(), 2);
        assert_eq!(sheet.floor(), 1);
        let mut sheet = AutomapSheet::new(rows, Some(0.0));
        assert_eq!(sheet.floor(), 0);
        let w = world(&["lo", "hi"], [0.0, 0.0, 0.0]);
        assert_eq!(sheet.key(&w, "PageUp"), SheetAct::Floor(1));
        assert_eq!(sheet.key(&w, "PageUp"), SheetAct::None);
        assert_eq!(sheet.key(&w, "Home"), SheetAct::Home);
        assert_eq!(sheet.floor(), 0);
    }

    #[test]
    fn only_the_revealed_floor_is_inked_and_the_caret_only_on_its_sheet() {
        let mut sheet =
            AutomapSheet::new(vec![slab("a", 0.0, 0.0, 0.0, 20.0), slab("b", 40.0, 0.0, 0.0, 20.0)], Some(0.0));
        let none = world(&[], [0.0, 0.0, 0.0]);
        assert!(sheet.ensure(&none).unwrap().plan.chains.is_empty());
        let w = world(&["a"], [0.0, 0.0, 0.0]);
        let cut = sheet.ensure(&w).unwrap();
        assert!(!cut.plan.chains.is_empty());
        let e = cut.occ.as_ref().unwrap().extent().unwrap();
        assert!(e[2] - e[0] < 30.0, "only room a is revealed: {e:?}");
        assert!(sheet.player_here(&w).is_some());
        // a player on another sheet has no caret on this one
        let mut two =
            AutomapSheet::new(vec![slab("a", 0.0, 0.0, 0.0, 20.0), slab("b", 0.0, 0.0, 8.0, 20.0)], Some(0.0));
        let up = world(&["a", "b"], [0.0, 8.0, 0.0]);
        assert!(two.player_here(&up).is_none());
        two.set_floor(1);
        assert!(two.player_here(&up).is_some());
    }

    #[test]
    fn home_view_is_readable_and_centred_on_the_player() {
        let mut sheet = AutomapSheet::new(vec![slab("a", 0.0, 0.0, 0.0, 400.0)], Some(0.0));
        let w = world(&["a"], [0.0, 0.0, 0.0]);
        let (mw, mh) = sheet.size();
        let l = Limits { map_w: mw, map_h: mh, paper_w: 520.0, paper_h: 400.0, map_x0: 0.0, map_y0: 0.0 };
        let v = sheet.home_view(&w, &l);
        assert!(v.scale >= READABLE_SCALE);
        let p = sheet.player_here(&w).unwrap();
        let (px, py) = to_paper(v, p.0, p.1);
        assert!((px - 260.0).abs() < 1e-6 && (py - 200.0).abs() < 1e-6);
    }

    #[test]
    fn the_solid_sheet_inks_in_the_round_centres_the_player_and_turns_on_q() {
        let mut sheet = AutomapSheet::new(vec![slab("a", 0.0, 0.0, 0.0, 40.0)], Some(0.0));
        sheet.set_solid(true);
        let w = world(&["a"], [0.0, 0.0, 0.0]);
        let (mw, mh) = sheet.size();
        assert_eq!((mw, mh), (sheet.orbit_now().width, sheet.orbit_now().height));
        let l = Limits { map_w: mw, map_h: mh, paper_w: 400.0, paper_h: 300.0, map_x0: 0.0, map_y0: 0.0 };
        let v = sheet.home_view(&w, &l);
        let p = sheet.player_here(&w).unwrap();
        let (px, py) = sheet.paper_of(v, p.0, p.1, Some(0.0));
        assert!((px - 200.0).abs() < 1e-6 && (py - 150.0).abs() < 1e-6);
        let mut c = Canvas::new(400, 300);
        sheet.paint_static(&mut c, &w, v, 0.0, &[], None);
        assert!((0..300).any(|y| (0..400).any(|x| c.get(x, y)[3] > 0.0)), "the solid inked nothing");
        let yaw = sheet.orbit.goal_yaw;
        assert_eq!(sheet.key(&w, "KeyQ"), SheetAct::Turn);
        assert!(sheet.orbit.goal_yaw < yaw);
        assert!(sheet.tick(0.05));
        while sheet.tick(0.05) {}
        let labels = sheet.paint_overlay(&mut c, &w, v, 0.0);
        assert!(labels.iter().all(|l| l.text != "3D"));
        let b = inksolid::orbit_buttons_layout(400.0, 300.0, &[])[1];
        assert!(sheet.control(b.x, b.y));
        assert_eq!(sheet.hover(&w, b.x, b.y).label, "Turn right (E)");
        let yaw = sheet.orbit.goal_yaw;
        assert_eq!(sheet.pick_at(&w, b.x, b.y), SheetAct::Turn);
        assert!(sheet.orbit.goal_yaw > yaw);
        while sheet.tick(0.05) {}
        sheet.paint_static(&mut c, &w, v, 0.0, &[], None);
        assert!(sheet.solid_image.is_some(), "the drawing at rest is kept");
        let home = inksolid::orbit_buttons_layout(400.0, 300.0, &[])[7];
        sheet.pick_at(&w, home.x, home.y);
        assert!(sheet.take_home() && !sheet.take_home());
        // Me's lock: a turn keeps the player at their paper point
        sheet.key(&w, "Home");
        assert!(sheet.reframe(&w, v).is_none());
        let at = sheet.paper_of(v, p.0, p.1, Some(0.0));
        sheet.key(&w, "KeyE");
        let mut v2 = v;
        while sheet.tick(0.05) {
            if let Some(n) = sheet.reframe(&w, v2) {
                v2 = n;
            }
        }
        let after = sheet.paper_of(v2, p.0, p.1, Some(0.0));
        assert!((after.0 - at.0).abs() < 1e-6 && (after.1 - at.1).abs() < 1e-6, "{at:?} {after:?}");
        // a pan inside the margin blits the kept image
        sheet.paint_static(&mut c, &w, v2, 0.0, &[], None);
        let u0 = sheet.solid_image.as_ref().map(|k| k.u0);
        sheet.paint_static(&mut c, &w, View { ox: v2.ox + 5.0, ..v2 }, 0.0, &[], None);
        assert_eq!(sheet.solid_image.as_ref().map(|k| k.u0), u0);
        sheet.set_solid(false);
        assert_eq!(sheet.key(&w, "KeyQ"), SheetAct::None);
    }

    #[test]
    fn a_note_needs_revealed_floor_and_reads_back_its_words() {
        let mut sheet = AutomapSheet::new(vec![slab("a", 0.0, 0.0, 0.0, 20.0)], Some(0.0));
        let mut w = world(&["a"], [0.0, 0.0, 0.0]);
        let (mw, mh) = sheet.size();
        let l = Limits { map_w: mw, map_h: mh, paper_w: 400.0, paper_h: 300.0, map_x0: 0.0, map_y0: 0.0 };
        let v = sheet.home_view(&w, &l);
        let mut c = Canvas::new(400, 300);
        sheet.paint_static(&mut c, &w, v, 0.0, &[], None);
        let (cx, cy) = to_paper(v, sheet.to_plan(0.0, 0.0).0, sheet.to_plan(0.0, 0.0).1);
        match sheet.mark(&w, cx, cy) {
            SheetAct::Note { id: None, at, .. } => assert!(at[0].abs() < 1.0 && at[2].abs() < 1.0 && at[1] == 0.0),
            other => panic!("{other:?}"),
        }
        assert_eq!(sheet.mark(&w, 1.0, 1.0), SheetAct::None);
        w.record.notes.insert(7, Note { position: [0.0, 0.7, 0.0], note: "loot".into() });
        sheet.paint_overlay(&mut c, &w, v, 0.0);
        assert_eq!(sheet.hover(&w, cx, cy).label, "loot - click to rename, empty to remove");
        assert!(matches!(sheet.pick_at(&w, cx, cy - NOTE_STEM), SheetAct::Note { id: Some(7), .. }));
    }
}
