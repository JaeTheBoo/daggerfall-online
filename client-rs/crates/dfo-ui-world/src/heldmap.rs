//! The held map, ported from `src/ui/heldMap.js`: the parchment held up in two gloved hands, where the world,
//! town and dungeon sheets are inked ([`crate::ink`], [`crate::tamriel`] and the town and automap modules ink them).
//! This module keeps the window's laws: the stage and its rise and fall; pan, zoom and glide; the Find box over
//! every place, past the Bay too (world pixels, ranked by DFU's weighted edit distance); Find me; the pick and its
//! card; the art's pixel laws (keyed thumbs, extended cuffs).
//! Every outcome is the caller's: journeys, teleports and info come back as [`HeldRequest`]s, and the trip's words
//! are the state's. Departures: no Morrowind-arm lane, gamepad stick, zone map, waypoints, party list or legend.

use dfo_ui::finder::{cutoff_threshold, DaggerfallDistance};
use dfo_ui::hud::Art;
use dfo_ui::native::{draw_backdrop, draw_rect, Metrics};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::canvas::Pt;
use crate::ink::{clamp_view, scale_min_of, to_map, view_centred_on, zoom_at, Limits, PanBox, View, SCALE_MAX};
use crate::kit::{draw_art, in_rect};
use crate::mapui::{map_ui_scale, MapScale};

/// The painting's size (art/held-map.png).
pub const SPRITE_W: f64 = 1648.0;
pub const SPRITE_H: f64 = 1086.0;
/// The paper inside the painting, fractions of the sprite.
pub const PAPER: [f64; 4] = [0.226, 0.775, 0.196, 0.704];
/// The thumbs' zones on the painting (`x0, x1, y0, y1`), left then right.
pub const THUMB_ZONES: [[f64; 4]; 2] = [[0.190, 0.300, 0.400, 0.725], [0.700, 0.810, 0.400, 0.725]];
pub const HAND_CHROMA: i32 = 75;
pub const THUMB_GROW: usize = 4;
pub const HELD_MAP_HEIGHT: f64 = 0.92;
pub const HELD_MAP_BITE: f64 = 0.11;
pub const SPRITE_ART_FOOT: f64 = 0.872;
pub const CUFF_BAND: f64 = 0.827;
/// HELD_MAP_CLOSE: the close lane's paper share and its head and foot room.
pub const CLOSE_PAPER_W: f64 = 0.9;
pub const CLOSE_PAPER_H: f64 = 0.84;
pub const CLOSE_TOP: f64 = 0.1;
pub const CLOSE_TOP_PX: f64 = 78.0;
pub const CLOSE_FOOT: f64 = 0.06;
pub const CLOSE_FOOT_PX: f64 = 52.0;
pub const OPEN_S: f64 = 0.42;
pub const CLOSE_S: f64 = 0.36;
pub const FOCUS_SCALE: f64 = 6.0;
pub const ZOOM_SETTLE_MS: f64 = 150.0;
pub const HANDS_FIT_MARGIN: f64 = 0.06;
pub const MAP_HINT: &str = "drag to pan · scroll to zoom · Esc to close";
/// A key's zoom step (`Equal` and `Minus`).
pub const KEY_ZOOM: f64 = 1.35;
/// The Find box shows this many rows.
pub const FIND_ROWS: usize = 12;
/// A pick reaches this far from the pointer, paper pixels (src/ui/tamrielInk.js CITY_HIT_PX).
pub const PICK_PX: f64 = 9.0;
/// src/ui/eventBoard.js PIXEL_M: metres across a map pixel.
pub const PIXEL_M: f64 = 819.2;

/// A rect in window pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Stage {
    /// The paper's rect inside the sprite's.
    pub fn paper(self) -> Stage {
        Stage {
            x: self.x + self.w * PAPER[0],
            y: self.y + self.h * PAPER[2],
            w: self.w * (PAPER[1] - PAPER[0]),
            h: self.h * (PAPER[3] - PAPER[2]),
        }
    }
}

/// `heldStageRectArm`: the sprite as the arm holds it, its foot bitten by the screen's bottom edge.
pub fn held_stage_rect_arm(vw: f64, vh: f64) -> Stage {
    let mut sh = vh * HELD_MAP_HEIGHT / SPRITE_ART_FOOT;
    let mut sw = sh * SPRITE_W / SPRITE_H;
    if sw > vw {
        sw = vw;
        sh = sw * SPRITE_H / SPRITE_W;
    }
    Stage { x: (vw - sw) / 2.0, y: vh - (SPRITE_ART_FOOT - HELD_MAP_BITE) * sh, w: sw, h: sh }
}

/// `heldStageRect`: the sprite held close, its paper as wide as the screen allows between the head and foot rows.
pub fn held_stage_rect(vw: f64, vh: f64) -> Stage {
    let (pw, ph) = (PAPER[1] - PAPER[0], PAPER[3] - PAPER[2]);
    let head = (vh * CLOSE_TOP).max(CLOSE_TOP_PX);
    let foot = vh - (vh * CLOSE_FOOT).max(CLOSE_FOOT_PX);
    let mut sw = vw * CLOSE_PAPER_W / pw;
    let mut sh = sw * SPRITE_H / SPRITE_W;
    let room = (vh * CLOSE_PAPER_H).min(foot - head);
    if sh * ph > room {
        sh = room / ph;
        sw = sh * SPRITE_W / SPRITE_H;
    }
    let sx = (vw - sw) / 2.0;
    let mut sy = (head - sh * PAPER[2]).max(vh - (SPRITE_ART_FOOT - HELD_MAP_BITE) * sh);
    sy -= (sy + sh * PAPER[3] - foot).max(0.0);
    Stage { x: sx, y: sy, w: sw, h: sh }
}

/// `sheetFits`: four screen corners all within the viewport grown by `margin`.
pub fn sheet_fits(corners: &[Pt; 4], vw: f64, vh: f64, margin: f64) -> bool {
    let (mx, my) = (vw * margin, vh * margin);
    corners.iter().all(|p| p.0 >= -mx && p.0 <= vw + mx && p.1 >= -my && p.1 <= vh + my)
}

/// `wheelPixels`: a wheel's travel in pixels by its delta mode (0 pixels, 1 lines of 16, 2 pages).
pub fn wheel_pixels(delta_y: f64, delta_mode: u32, page_height: f64) -> f64 {
    match delta_mode {
        1 => delta_y * 16.0,
        2 => delta_y * if page_height > 0.0 { page_height } else { 800.0 },
        _ => delta_y,
    }
}

/// `createZoomSettle`: is the scale still moving? The first scale asked settles none; a change settles for `ms`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoomSettle {
    ms: f64,
    at: Option<f64>,
    since: f64,
}

impl ZoomSettle {
    pub fn new(ms: f64) -> ZoomSettle {
        ZoomSettle { ms, at: None, since: f64::NEG_INFINITY }
    }

    pub fn settling(&mut self, scale: f64, now_ms: f64) -> bool {
        match self.at {
            None => self.at = Some(scale),
            Some(a) if a != scale => {
                self.at = Some(scale);
                self.since = now_ms;
            }
            _ => {}
        }
        now_ms - self.since < self.ms
    }
}

/// `extendCuffs`: where the frame cut a glove's cuff above the sprite's foot, the column's last colour is carried to
/// the bottom so the wrist runs off the screen.
pub fn extend_cuffs(data: &mut [u8], w: usize, h: usize, foot: f64, alpha_min: u8) {
    let band = foot * h as f64;
    for x in 0..w {
        let Some(last) = (0..h).rev().find(|&y| data[(y * w + x) * 4 + 3] > alpha_min) else { continue };
        if (last as f64) < band || last >= h - 1 {
            continue;
        }
        let i = (last * w + x) * 4;
        let px = [data[i], data[i + 1], data[i + 2], 255];
        for y in last + 1..h {
            let j = (y * w + x) * 4;
            data[j..j + 4].copy_from_slice(&px);
        }
    }
}

/// `keyThumbPixels`: one thumb zone's RGBA keyed to the glove alone. Seed on steel (opaque and red minus blue under
/// `chroma`) flooded in from the zone's outer column, closed by `grow`, holes filled; the rest goes clear.
pub fn key_thumb_pixels(data: &mut [u8], w: usize, h: usize, right: bool, chroma: i32, grow: usize) {
    let n = w * h;
    if n == 0 || data.len() < 4 * n {
        return;
    }
    let steel = |d: &[u8], i: usize| d[i * 4 + 3] > 128 && (d[i * 4] as i32 - d[i * 4 + 2] as i32) < chroma;
    let mut keep = vec![false; n];
    let mut stack = Vec::new();
    let col = if right { w - 1 } else { 0 };
    for y in 0..h {
        let i = y * w + col;
        if steel(data, i) {
            keep[i] = true;
            stack.push(i);
        }
    }
    let nbrs = |i: usize| {
        let (x, y) = (i % w, i / w);
        [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)]
    };
    while let Some(i) = stack.pop() {
        for j in nbrs(i).into_iter().flatten() {
            if !keep[j] && steel(data, j) {
                keep[j] = true;
                stack.push(j);
            }
        }
    }
    for want in [false, true] {
        // grow (claim cleared pixels by a kept one), then shrink back (clear kept pixels by a cleared one)
        for _ in 0..grow {
            let ring: Vec<usize> =
                (0..n).filter(|&i| keep[i] == want && nbrs(i).into_iter().flatten().any(|j| keep[j] != want)).collect();
            for i in ring {
                keep[i] = !want;
            }
        }
    }
    let mut open = vec![false; n];
    for i in (0..n).filter(|&i| {
        let (x, y) = (i % w, i / w);
        x == 0 || x == w - 1 || y == 0 || y == h - 1
    }) {
        if !keep[i] && !open[i] {
            open[i] = true;
            stack.push(i);
        }
    }
    while let Some(i) = stack.pop() {
        for j in nbrs(i).into_iter().flatten() {
            if !keep[j] && !open[j] {
                open[j] = true;
                stack.push(j);
            }
        }
    }
    for i in (0..n).filter(|&i| open[i]) {
        data[i * 4 + 3] = 0;
    }
}

/// `thumbBox`: the box round a keyed zone's kept pixels, as fractions of the sprite (`x0, x1, y0, y1`).
pub fn thumb_box(data: &[u8], zw: usize, zh: usize, x0: usize, y0: usize, sw: usize, sh: usize) -> Option<[f64; 4]> {
    let (mut bx0, mut by0, mut bx1, mut by1) = (usize::MAX, usize::MAX, 0, 0);
    let mut any = false;
    for y in 0..zh {
        for x in 0..zw {
            if data[(y * zw + x) * 4 + 3] == 0 {
                continue;
            }
            any = true;
            bx0 = bx0.min(x);
            bx1 = bx1.max(x);
            by0 = by0.min(y);
            by1 = by1.max(y);
        }
    }
    if !any || sw == 0 || sh == 0 {
        return None;
    }
    let (sw, sh) = (sw as f64, sh as f64);
    Some([(x0 + bx0) as f64 / sw, (x0 + bx1 + 1) as f64 / sw, (y0 + by0) as f64 / sh, (y0 + by1 + 1) as f64 / sh])
}

/// `eventWay`: from the player's pixel to a place's, in words ("12.5 km NE", "Nearby").
pub fn way_words(from: (f64, f64), to: (i32, i32)) -> String {
    let (dx, dy) = ((to.0 as f64 - from.0) * PIXEL_M, (to.1 as f64 - from.1) * PIXEL_M);
    let m = dx.hypot(dy);
    if m < 1.0 {
        return "Nearby".into();
    }
    let deg = (dx.atan2(-dy).to_degrees() + 360.0) % 360.0;
    let dir = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][(deg / 45.0).round() as usize % 8];
    let tenths = (m / 100.0).round() / 10.0;
    let km = if tenths < 10.0 { tenths } else { (m / 1000.0).round() };
    format!("{} km {dir}", number_words(km))
}

/// ICU's `{km, number}`: grouped thousands, up to three decimals.
fn number_words(v: f64) -> String {
    let whole = v.trunc() as i64;
    let mut s = whole.to_string();
    let mut i = s.len() as i64 - 3;
    while i > 0 {
        s.insert(i as usize, ',');
        i -= 3;
    }
    let frac = ((v - whole as f64) * 1000.0).round() as i64;
    if frac > 0 {
        s.push_str(format!(".{frac:03}").trim_end_matches('0'));
    }
    s
}

/// One name the Find box can find: a Bay place (`summary` the caller's) or one past the Bay, on its world pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct FindEntry {
    pub name: String,
    pub region_name: String,
    /// The world pixel (TAMRIEL-WIDE: any sign).
    pub pixel: (i32, i32),
    pub past_bay: bool,
    pub port: bool,
    /// The Bay's own discovery gate; places past the Bay are listed once known, so always true there.
    pub discovered: bool,
}

/// A found row as the box shows it: the entry and, for a name that also stands past the Bay, its way.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundRow {
    pub entry: FindEntry,
    pub way: String,
}

/// The Find box's index: every name, its entries, and the distance over the names.
#[derive(Debug, Clone, Default)]
pub struct FindIndex {
    by_name: Vec<(String, Vec<FindEntry>)>,
    distance: DaggerfallDistance,
}

impl FindIndex {
    pub fn new(rows: Vec<FindEntry>) -> FindIndex {
        let mut by_name: Vec<(String, Vec<FindEntry>)> = Vec::new();
        for r in rows {
            match by_name.iter_mut().find(|(n, _)| *n == r.name) {
                Some((_, l)) => l.push(r),
                None => by_name.push((r.name.clone(), vec![r])),
            }
        }
        let names: Vec<&str> = by_name.iter().map(|(n, _)| n.as_str()).collect();
        let distance = DaggerfallDistance::new(&names);
        FindIndex { by_name, distance }
    }

    /// `_findLocations`: ranked by edit distance, cut at the classic's threshold, the Bay's undiscovered left out and
    /// (with the Ports filter) a place past the Bay with no port; a name that also stands past the Bay lists its
    /// places nearest the player first, each with its way.
    pub fn find(&self, name: &str, max: usize, me: Option<(f64, f64)>, ports_only: bool) -> Vec<FoundRow> {
        if name.is_empty() {
            return vec![];
        }
        let mut out = Vec::new();
        let mut cut: Option<f64> = None;
        for m in self.distance.find_best_matches(name, 200) {
            let Some((_, all)) = self.by_name.iter().find(|(n, _)| *n == m.text) else { continue };
            let mut entries: Vec<FoundRow> =
                all.iter().map(|e| FoundRow { entry: e.clone(), way: String::new() }).collect();
            if all.len() > 1 && all.iter().any(|e| e.past_bay) {
                let away = |e: &FindEntry| me.map_or(0.0, |(x, y)| (e.pixel.0 as f64 - x).hypot(e.pixel.1 as f64 - y));
                dfo_js::sort_by(&mut entries, |a, b| away(&a.entry) - away(&b.entry));
                if let Some(me) = me {
                    entries.iter_mut().for_each(|r| r.way = way_words(me, r.entry.pixel));
                }
            }
            for r in entries {
                let shown = if r.entry.past_bay { !ports_only || r.entry.port } else { r.entry.discovered };
                if !shown {
                    continue;
                }
                match cut {
                    None => cut = Some(cutoff_threshold(m.relevance)),
                    Some(t) if m.relevance < t => return out,
                    _ => {}
                }
                out.push(r);
                if out.len() >= max {
                    return out;
                }
            }
        }
        out
    }
}

/// What a press on the paper selected.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldPick {
    pub name: String,
    pub region_name: String,
    /// The world pixel.
    pub pixel: (i32, i32),
    /// A bare pixel (no place there): the card names its coordinates.
    pub coords: bool,
    pub past_bay: bool,
}

/// TO_TEXT.MsgTargetCoords.
pub fn target_coords_words(x: i32, y: i32) -> String {
    format!("Map coordinates: {x}, {y}.")
}

/// The travel popup's three switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TravelOpts {
    pub speed_cautious: bool,
    pub travel_ship: bool,
    pub sleep_mode_inn: bool,
}

/// What the held map reads from the game.
pub trait HeldMapState {
    /// The sheet's frame in map pixels (`x0, y0, w, h`): the Bay's `0, 0, 1000, 500`, or the continent's.
    fn frame(&self) -> [f64; 4];
    /// The player's map pixel (fractional) and heading (radians, 0 north, clockwise).
    fn player(&self) -> Option<(f64, f64, f64)>;
    /// What stands at a map point within `reach` map pixels (a place's mark, a quest's place, a bare pixel the
    /// sheet allows coordinates on); `None` is nothing to pick.
    fn pick_at(&self, x: f64, y: f64, reach: f64) -> Option<HeldPick>;
    /// The hover's words at a map point (a place, a province, a sea).
    fn hover_at(&self, x: f64, y: f64, reach: f64) -> Option<String>;
    /// Every name the Find box can find.
    fn find_rows(&self) -> Vec<FindEntry>;
    /// The travel card's trip lines for a pick and its switches (the time and the cost), the game's to say.
    fn trip_words(&self, pick: &HeldPick, opts: TravelOpts) -> Vec<String>;
    /// The map was opened to teleport (the Mages Guild's service, a portal).
    fn teleporting(&self) -> bool;
    /// The Ports filter is on.
    fn ports_only(&self) -> bool {
        false
    }
}

/// What the held map asks of the game.
#[derive(Debug, Clone, PartialEq)]
pub enum HeldRequest {
    /// The sheet has lowered: the window is gone.
    Closed,
    /// Begin the journey to a pick with these switches.
    Travel { pixel: (i32, i32), opts: TravelOpts },
    /// Teleport to a pick.
    Teleport { pixel: (i32, i32) },
    /// The location's info box (DFU's I key).
    LocationInfo { pixel: (i32, i32) },
    /// The help box (H).
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Opening,
    Map,
    Closing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Travel,
    Teleport,
}

/// The card's buttons, window pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
enum CardHit {
    Travel,
    Info,
    Begin,
    Cancel,
    Opt(usize),
}

#[derive(Debug, Clone, Copy)]
struct Drag {
    from: (f64, f64),
    last: (f64, f64),
    panned: bool,
}

/// How far a press may travel and still be a pick, window pixels.
const PAN_SLOP_PX: f64 = 6.0;

/// The held map window.
#[derive(Debug, Clone)]
pub struct HeldMap {
    phase: Phase,
    t: f64,
    /// The window's size, window pixels.
    vw: f64,
    vh: f64,
    pub scale_pref: MapScale,
    pub view: View,
    goal: View,
    pub selected: Option<HeldPick>,
    pub panel: Option<Panel>,
    pub opts: TravelOpts,
    pub query: String,
    pub find_focus: bool,
    pub found: Vec<FoundRow>,
    index: Option<FindIndex>,
    /// A held press: where it went down, the last pointer point, and whether it has travelled far enough to be a pan.
    drag: Option<Drag>,
    hover: Option<(f64, f64)>,
    laid: bool,
    /// Seconds left on Find me's red cross over the player.
    find_me_t: f64,
}

impl HeldMap {
    pub fn new(vw: f64, vh: f64, scale_pref: MapScale) -> HeldMap {
        let v = View { ox: 0.0, oy: 0.0, scale: 1.0 };
        HeldMap {
            phase: Phase::Opening,
            t: 0.0,
            vw,
            vh,
            scale_pref,
            view: v,
            goal: v,
            selected: None,
            panel: None,
            opts: TravelOpts::default(),
            query: String::new(),
            find_focus: false,
            found: vec![],
            index: None,
            drag: None,
            hover: None,
            laid: false,
            find_me_t: 0.0,
        }
    }

    /// The interface scale (`mapUiScale`): the paper's pixels per view pixel.
    pub fn ui_scale(&self) -> f64 {
        map_ui_scale(self.vh, self.scale_pref)
    }

    /// The sprite's rect, risen by the open or close animation.
    pub fn stage(&self) -> Stage {
        let s = held_stage_rect(self.vw, self.vh);
        let raise = match self.phase {
            Phase::Opening => (self.t / OPEN_S).clamp(0.0, 1.0),
            Phase::Map => 1.0,
            Phase::Closing => (1.0 - self.t / CLOSE_S).clamp(0.0, 1.0),
        };
        // the sheet rises from below the screen's foot, eased out
        let e = 1.0 - (1.0 - raise).powi(3);
        Stage { y: s.y + (self.vh - s.y) * (1.0 - e), ..s }
    }

    /// The paper in view pixels (window pixels over the UI scale).
    pub fn paper_size(&self) -> (f64, f64) {
        let p = held_stage_rect(self.vw, self.vh).paper();
        let k = self.ui_scale();
        (p.w / k, p.h / k)
    }

    fn limits(&self, s: &dyn HeldMapState) -> Limits {
        let [x0, y0, w, h] = s.frame();
        let (pw, ph) = self.paper_size();
        Limits { map_w: w, map_h: h, paper_w: pw, paper_h: ph, map_x0: x0, map_y0: y0 }
    }

    /// Stand the view at `v`, clamped to the sheet.
    pub fn set_view(&mut self, v: View, s: &dyn HeldMapState) {
        self.view = clamp_view(v, &self.limits(s), None::<PanBox>, None);
        self.goal = self.view;
    }

    /// `_zoomBy`: the scale clamped first, then anchored at paper point `(px, py)`.
    pub fn zoom_by(&mut self, factor: f64, px: f64, py: f64, s: &dyn HeldMapState) {
        let lim = self.limits(s);
        let target = (self.view.scale * factor).clamp(scale_min_of(&lim), SCALE_MAX);
        self.set_view(zoom_at(self.view, target / self.view.scale, px, py), s);
    }

    /// `_focusOn`: glide to a map point at least this close.
    pub fn focus_on(&mut self, x: f64, y: f64, scale: f64, s: &dyn HeldMapState) {
        let lim = self.limits(s);
        self.goal = clamp_view(view_centred_on(x, y, self.view.scale.max(scale), &lim), &lim, None, None);
    }

    /// The window was resized.
    pub fn resize(&mut self, vw: f64, vh: f64, s: &dyn HeldMapState) {
        let was = self.paper_size();
        (self.vw, self.vh) = (vw, vh);
        let now = self.paper_size();
        let keep = |v: View| View {
            ox: v.ox + (was.0 - now.0) / (2.0 * v.scale),
            oy: v.oy + (was.1 - now.1) / (2.0 * v.scale),
            ..v
        };
        let lim = self.limits(s);
        self.view = clamp_view(keep(self.view), &lim, None, None);
        self.goal = clamp_view(keep(self.goal), &lim, None, None);
    }

    /// One frame: the rise or fall, the first layout (the whole sheet, or centred on the player), the glide.
    pub fn tick(&mut self, dt: f64, s: &dyn HeldMapState) -> Option<HeldRequest> {
        if !self.laid {
            self.laid = true;
            let lim = self.limits(s);
            self.view = clamp_view(View { ox: 0.0, oy: 0.0, scale: scale_min_of(&lim) }, &lim, None, None);
            self.goal = self.view;
            if let Some((x, y, _)) = s.player() {
                self.focus_on(x, y, self.view.scale, s);
            }
        }
        self.t += dt;
        self.find_me_t = (self.find_me_t - dt).max(0.0);
        match self.phase {
            Phase::Opening if self.t >= OPEN_S => {
                self.phase = Phase::Map;
                self.t = 0.0;
            }
            Phase::Closing if self.t >= CLOSE_S => return Some(HeldRequest::Closed),
            _ => {}
        }
        let (v, g) = (&mut self.view, self.goal);
        let k = (dt * 9.0).min(1.0);
        if (v.ox - g.ox).abs() > 1e-3 || (v.oy - g.oy).abs() > 1e-3 || (v.scale - g.scale).abs() > 1e-4 {
            v.ox += (g.ox - v.ox) * k;
            v.oy += (g.oy - v.oy) * k;
            v.scale += (g.scale - v.scale) * k;
            if (v.ox - g.ox).abs() < 1e-3 && (v.oy - g.oy).abs() < 1e-3 && (v.scale - g.scale).abs() < 1e-4 {
                *v = g;
            }
        }
        None
    }

    fn begin_close(&mut self) {
        if self.phase != Phase::Closing {
            self.phase = Phase::Closing;
            self.t = 0.0;
        }
    }

    fn select(&mut self, pick: Option<HeldPick>, s: &dyn HeldMapState) {
        self.panel = None;
        self.selected = pick;
        if self.selected.is_some() && s.teleporting() {
            self.panel = Some(Panel::Teleport);
        }
    }

    /// A key, by its DOM code. `map_key` is true for the TravelMap and AutoMap bindings, which close as Escape does.
    pub fn key(&mut self, code: &str, map_key: bool, s: &dyn HeldMapState) -> Option<HeldRequest> {
        if self.find_focus {
            match code {
                "Escape" => self.find_focus = false,
                "Backspace" => {
                    self.query.pop();
                    self.refind(s);
                }
                "Enter" | "NumpadEnter" => {
                    if let Some(r) = self.found.first().cloned() {
                        self.find_pick(r.entry, s);
                    }
                }
                _ => {}
            }
            return None;
        }
        if code == "Escape" || map_key {
            if self.phase != Phase::Map {
                return None;
            }
            if self.panel.is_some() {
                self.panel = None;
            } else if self.selected.is_some() {
                self.selected = None;
            } else {
                self.begin_close();
            }
            return None;
        }
        if self.phase != Phase::Map {
            return None;
        }
        if self.panel == Some(Panel::Teleport) {
            match code {
                "KeyY" | "Enter" | "NumpadEnter" => {
                    let pixel = self.selected.as_ref()?.pixel;
                    self.begin_close();
                    return Some(HeldRequest::Teleport { pixel });
                }
                "KeyN" | "KeyE" => self.panel = None,
                _ => {}
            }
            return None;
        }
        if self.panel == Some(Panel::Travel) {
            match code {
                "KeyS" => self.opts.speed_cautious = !self.opts.speed_cautious,
                "KeyT" => self.opts.travel_ship = !self.opts.travel_ship,
                "KeyN" => self.opts.sleep_mode_inn = !self.opts.sleep_mode_inn,
                "KeyB" => return self.begin_travel(),
                _ => {}
            }
            return None;
        }
        match code {
            "KeyI" => {
                if let Some(p) = self.selected.as_ref().filter(|p| !p.coords) {
                    return Some(HeldRequest::LocationInfo { pixel: p.pixel });
                }
            }
            "KeyH" => return Some(HeldRequest::Help),
            _ => {}
        }
        let step = 40.0 / self.view.scale;
        let (pw, ph) = self.paper_size();
        let v = self.view;
        match code {
            "ArrowLeft" => self.set_view(View { ox: v.ox - step, ..v }, s),
            "ArrowRight" => self.set_view(View { ox: v.ox + step, ..v }, s),
            "ArrowUp" => self.set_view(View { oy: v.oy - step, ..v }, s),
            "ArrowDown" => self.set_view(View { oy: v.oy + step, ..v }, s),
            "Equal" | "NumpadAdd" => self.zoom_by(KEY_ZOOM, pw / 2.0, ph / 2.0, s),
            "Minus" | "NumpadSubtract" => self.zoom_by(1.0 / KEY_ZOOM, pw / 2.0, ph / 2.0, s),
            _ => {}
        }
        None
    }

    /// A character typed while the Find box has the focus.
    pub fn text(&mut self, ch: char, s: &dyn HeldMapState) {
        if self.find_focus && !ch.is_control() && self.query.chars().count() < 32 {
            self.query.push(ch);
            self.refind(s);
        }
    }

    fn refind(&mut self, s: &dyn HeldMapState) {
        let index = self.index.get_or_insert_with(|| FindIndex::new(s.find_rows()));
        let me = s.player().map(|(x, y, _)| (x, y));
        self.found = index.find(&self.query, FIND_ROWS, me, s.ports_only());
    }

    /// `_searchPick`: glide to a found place and select it.
    fn find_pick(&mut self, e: FindEntry, s: &dyn HeldMapState) {
        let (x, y) = (e.pixel.0 as f64 + 0.5, e.pixel.1 as f64 + 0.5);
        self.focus_on(x, y, FOCUS_SCALE, s);
        let pick =
            HeldPick { name: e.name, region_name: e.region_name, pixel: e.pixel, coords: false, past_bay: e.past_bay };
        self.select(Some(pick), s);
        self.query.clear();
        self.found.clear();
        self.find_focus = false;
    }

    fn begin_travel(&mut self) -> Option<HeldRequest> {
        let pixel = self.selected.as_ref()?.pixel;
        self.begin_close();
        Some(HeldRequest::Travel { pixel, opts: self.opts })
    }

    /// Window pixels to paper (view) pixels, `None` off the paper.
    pub fn paper_point(&self, wx: f64, wy: f64) -> Option<Pt> {
        let p = self.stage().paper();
        let k = self.ui_scale();
        in_rect([p.x, p.y, p.w, p.h], wx, wy).then(|| ((wx - p.x) / k, (wy - p.y) / k))
    }

    /// The pointer went down at window `(wx, wy)`.
    pub fn press(&mut self, wx: f64, wy: f64, s: &dyn HeldMapState) -> Option<HeldRequest> {
        if self.phase != Phase::Map {
            return None;
        }
        if let Some(i) = self.find_row_at(wx, wy) {
            let e = self.found[i].entry.clone();
            self.find_pick(e, s);
            return None;
        }
        self.find_focus = in_rect(self.find_rect(), wx, wy);
        if self.find_focus {
            return None;
        }
        let [me, close] = self.top_buttons();
        if in_rect(close, wx, wy) {
            self.begin_close();
            return None;
        }
        if in_rect(me, wx, wy) {
            self.find_me(s);
            return None;
        }
        if let Some(hit) = self.card_hit(wx, wy, s) {
            return match hit {
                CardHit::Travel => {
                    self.panel = Some(if s.teleporting() { Panel::Teleport } else { Panel::Travel });
                    None
                }
                CardHit::Info => self.selected.as_ref().map(|p| HeldRequest::LocationInfo { pixel: p.pixel }),
                CardHit::Begin if self.panel == Some(Panel::Teleport) => {
                    let pixel = self.selected.as_ref()?.pixel;
                    self.begin_close();
                    Some(HeldRequest::Teleport { pixel })
                }
                CardHit::Begin => self.begin_travel(),
                CardHit::Cancel => {
                    self.panel = None;
                    None
                }
                CardHit::Opt(0) => {
                    self.opts.speed_cautious = !self.opts.speed_cautious;
                    None
                }
                CardHit::Opt(1) => {
                    self.opts.travel_ship = !self.opts.travel_ship;
                    None
                }
                CardHit::Opt(_) => {
                    self.opts.sleep_mode_inn = !self.opts.sleep_mode_inn;
                    None
                }
            };
        }
        if self.paper_point(wx, wy).is_some() {
            self.drag = Some(Drag { from: (wx, wy), last: (wx, wy), panned: false });
        }
        None
    }

    /// The pointer moved: a held press pans the sheet, else the hover follows.
    pub fn moved(&mut self, wx: f64, wy: f64, s: &dyn HeldMapState) {
        self.hover = Some((wx, wy));
        let Some(mut d) = self.drag else { return };
        let k = self.ui_scale() * self.view.scale;
        let v = self.view;
        self.set_view(View { ox: v.ox - (wx - d.last.0) / k, oy: v.oy - (wy - d.last.1) / k, ..v }, s);
        d.last = (wx, wy);
        d.panned |= (wx - d.from.0).hypot(wy - d.from.1) > PAN_SLOP_PX;
        self.drag = Some(d);
    }

    /// The pointer came up; a press that did not travel is a pick.
    pub fn release(&mut self, wx: f64, wy: f64, s: &dyn HeldMapState) {
        let Some(d) = self.drag.take() else { return };
        if d.panned || (wx - d.from.0).hypot(wy - d.from.1) > PAN_SLOP_PX {
            return;
        }
        let Some((px, py)) = self.paper_point(wx, wy) else { return };
        let (mx, my) = to_map(self.view, px, py);
        let pick = s.pick_at(mx, my, PICK_PX / self.view.scale);
        let travel = pick.as_ref().is_some_and(|p| p.coords || p.past_bay);
        self.select(pick, s);
        if travel && self.panel.is_none() {
            self.panel = Some(Panel::Travel);
        }
    }

    /// The press ended without a release (the pointer left the window or lost its capture): drop the pan, no pick.
    pub fn cancel(&mut self) {
        self.drag = None;
    }

    /// The wheel over the paper, `pixels` from [`wheel_pixels`]: zoom about the pointer; a panel up holds the view.
    pub fn wheel(&mut self, wx: f64, wy: f64, pixels: f64, s: &dyn HeldMapState) {
        if self.panel.is_some() {
            return;
        }
        if let Some((px, py)) = self.paper_point(wx, wy) {
            self.zoom_by((-pixels * 0.0012).exp(), px, py, s);
        }
    }

    /// The hover's words at the pointer.
    pub fn hover_words(&self, s: &dyn HeldMapState) -> Option<String> {
        let (wx, wy) = self.hover?;
        let (px, py) = self.paper_point(wx, wy)?;
        let (mx, my) = to_map(self.view, px, py);
        s.hover_at(mx, my, PICK_PX / self.view.scale)
    }

    /// The scale the paper's names are lettered at, paper pixels per font pixel (for their measure).
    pub fn name_scale(&self) -> f64 {
        self.text_scale() / self.ui_scale()
    }

    fn text_scale(&self) -> f64 {
        (self.vh / 300.0).floor().max(1.0) * self.ui_scale().max(1.0).round()
    }

    /// The Find box, window pixels (over the paper's top-right).
    pub fn find_rect(&self) -> [f64; 4] {
        let k = self.text_scale();
        let p = held_stage_rect(self.vw, self.vh).paper();
        let w = 180.0 * k;
        [p.x + p.w - w, (p.y - 14.0 * k).max(2.0), w, 11.0 * k]
    }

    /// `_findMe`: the view glides to the player and a red cross blinks over them for three seconds.
    pub fn find_me(&mut self, s: &dyn HeldMapState) {
        if let Some((x, y, _)) = s.player() {
            self.focus_on(x, y, self.goal.scale, s);
            self.find_me_t = 3.0;
        }
    }

    /// The Find me and Close buttons, window pixels, left of the Find box.
    pub fn top_buttons(&self) -> [[f64; 4]; 2] {
        let k = self.text_scale();
        let [x, y, _, h] = self.find_rect();
        [[x - 92.0 * k, y, 44.0 * k, h], [x - 46.0 * k, y, 44.0 * k, h]]
    }

    fn find_row_at(&self, wx: f64, wy: f64) -> Option<usize> {
        let [x, y, w, h] = self.find_rect();
        (0..self.found.len()).find(|&i| in_rect([x, y + h * (i + 1) as f64, w, h], wx, wy))
    }

    /// The selection's card, window pixels (over the paper's bottom-right).
    pub fn card_rect(&self) -> [f64; 4] {
        let k = self.text_scale();
        let p = held_stage_rect(self.vw, self.vh).paper();
        [p.x + p.w - 156.0 * k, p.y + p.h - 64.0 * k, 150.0 * k, 58.0 * k]
    }

    fn card_buttons(&self, s: &dyn HeldMapState) -> Vec<(CardHit, [f64; 4], String)> {
        let k = self.text_scale();
        let [x, y, w, h] = self.card_rect();
        let b = |i: f64, label: &str, hit| {
            (hit, [x + 4.0 * k + i * 48.0 * k, y + h - 13.0 * k, 44.0 * k, 10.0 * k], label.to_string())
        };
        if self.selected.is_none() {
            return vec![];
        }
        match self.panel {
            None => {
                let mut v = vec![b(0.0, if s.teleporting() { "Teleport" } else { "Travel" }, CardHit::Travel)];
                if !self.selected.as_ref().is_some_and(|p| p.coords) {
                    v.push(b(1.0, "Info", CardHit::Info));
                }
                v
            }
            Some(panel) => {
                let mut v = vec![
                    b(0.0, if panel == Panel::Teleport { "Yes" } else { "Begin" }, CardHit::Begin),
                    b(1.0, if panel == Panel::Teleport { "No" } else { "Cancel" }, CardHit::Cancel),
                ];
                if panel == Panel::Travel {
                    for i in 0..3 {
                        v.push((
                            CardHit::Opt(i),
                            [x + w - 14.0 * k, y + (14.0 + 10.0 * i as f64) * k, 9.0 * k, 9.0 * k],
                            String::new(),
                        ));
                    }
                }
                v
            }
        }
    }

    fn card_hit(&self, wx: f64, wy: f64, s: &dyn HeldMapState) -> Option<CardHit> {
        self.card_buttons(s).into_iter().find(|(_, r, _)| in_rect(*r, wx, wy)).map(|(h, _, _)| h)
    }

    /// Draws the window: the dimmed world, the sprite (`sprite`, the painting; `None` draws the paper alone), the
    /// paper's picture (`paper`, the sheet's ink painted at [`HeldMap::paper_size`] times the UI scale), the thumbs
    /// over it (`thumbs`, the painting's [`THUMB_ZONES`] keyed by [`key_thumb_pixels`]), the paper's text (`names`,
    /// paper pixels), the Find box and its rows, the card, the hover and the hint line.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        out: &mut Quads,
        sprite: Option<Art>,
        paper: Art,
        thumbs: &[Art],
        names: &[(String, Pt)],
        font: &Font,
        s: &dyn HeldMapState,
    ) {
        draw_backdrop(out, self.vw, self.vh, [0.0, 0.0, 0.0, 0.45]);
        let st = self.stage();
        let one = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
        if let Some(a) = sprite {
            draw_art(out, a, one, [st.x, st.y, st.w, st.h]);
        }
        let p = st.paper();
        draw_art(out, paper, one, [p.x, p.y, p.w, p.h]);
        for (t, z) in thumbs.iter().zip(THUMB_ZONES) {
            draw_art(
                out,
                *t,
                one,
                [st.x + st.w * z[0], st.y + st.h * z[2], st.w * (z[1] - z[0]), st.h * (z[3] - z[2])],
            );
        }
        let k = self.text_scale();
        let ink = Label { color: crate::ink::pen::NAME, shadow_offset: 0.0, scale: k, ..Label::default() };
        let pm = Metrics { s: self.ui_scale(), ox: p.x, oy: p.y };
        let (pw, ph) = self.paper_size();
        for (n, (x, y)) in names {
            let w = measure_text(&font.fnt, n) * k / pm.s;
            if *x >= 0.0 && *y >= 0.0 && x + w <= pw && *y <= ph {
                shadow_text(out, font, n, pm, *x, *y, Label { scale: k / pm.s, ..ink });
            }
        }
        if self.phase != Phase::Map {
            return;
        }
        let px = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
        let plain = Label { scale: k, shadow_offset: k, ..Label::default() };
        let [fx, fy, fw, fh] = self.find_rect();
        for ([bx, by, bw, bh], label) in self.top_buttons().into_iter().zip(["Find me", "Close"]) {
            draw_rect(out, px, bx, by, bw, bh, dfo_ui::page::CELL_BG);
            shadow_text(out, font, label, px, bx, by + 2.0 * k, Label { center_in: Some(bw / k), ..plain });
        }
        // the cross blinks twice a second while it lasts
        if let Some((x, y, _)) = s.player().filter(|_| self.find_me_t > 0.0 && (self.find_me_t * 4.0) as i64 % 2 == 0) {
            let (sx, sy) = crate::ink::to_paper(self.view, x, y);
            let (cx, cy) = (p.x + sx * pm.s, p.y + sy * pm.s);
            let r = 6.0 * k;
            draw_rect(out, px, cx - r, cy - k, 2.0 * r, 2.0 * k, [0.85, 0.1, 0.1, 1.0]);
            draw_rect(out, px, cx - k, cy - r, 2.0 * k, 2.0 * r, [0.85, 0.1, 0.1, 1.0]);
        }
        draw_rect(out, px, fx, fy, fw, fh, [0.08, 0.06, 0.04, 0.85]);
        let q = if self.query.is_empty() && !self.find_focus { "Find a place..." } else { self.query.as_str() };
        let caret = if self.find_focus { "_" } else { "" };
        shadow_text(out, font, &format!("{q}{caret}"), px, fx + 2.0 * k, fy + 2.0 * k, plain);
        for (i, r) in self.found.iter().enumerate() {
            let y = fy + fh * (i + 1) as f64;
            draw_rect(out, px, fx, y, fw, fh, [0.08, 0.06, 0.04, 0.85]);
            let words = if r.way.is_empty() {
                format!("{} ({})", r.entry.name, r.entry.region_name)
            } else {
                format!("{} ({}) {}", r.entry.name, r.entry.region_name, r.way)
            };
            shadow_text(
                out,
                font,
                &crate::kit::fit_scaled(font, &words, fw - 4.0 * k, k),
                px,
                fx + 2.0 * k,
                y + 2.0 * k,
                plain,
            );
        }
        if let Some(sel) = &self.selected {
            let [cx, cy, cw, ch] = self.card_rect();
            draw_rect(out, px, cx, cy, cw, ch, [0.08, 0.06, 0.04, 0.9]);
            let title = if sel.name.is_empty() { "Unknown place".to_string() } else { sel.name.clone() };
            let head = Label { color: dfo_ui::page::TITLE_COLOR, ..plain };
            shadow_text(
                out,
                font,
                &crate::kit::fit_scaled(font, &title, cw - 8.0 * k, k),
                px,
                cx + 4.0 * k,
                cy + 3.0 * k,
                head,
            );
            let meta = if sel.coords { target_coords_words(sel.pixel.0, sel.pixel.1) } else { sel.region_name.clone() };
            shadow_text(
                out,
                font,
                &crate::kit::fit_scaled(font, &meta, cw - 8.0 * k, k),
                px,
                cx + 4.0 * k,
                cy + 13.0 * k,
                plain,
            );
            match self.panel {
                Some(Panel::Travel) => {
                    let lines = s.trip_words(sel, self.opts);
                    for (i, l) in lines.iter().take(2).enumerate() {
                        let y = cy + (23.0 + 9.0 * i as f64) * k;
                        shadow_text(
                            out,
                            font,
                            &crate::kit::fit_scaled(font, l, cw - 30.0 * k, k),
                            px,
                            cx + 4.0 * k,
                            y,
                            plain,
                        );
                    }
                }
                Some(Panel::Teleport) => {
                    shadow_text(out, font, "Teleport here?", px, cx + 4.0 * k, cy + 23.0 * k, plain);
                }
                None => {}
            }
            let on = [self.opts.speed_cautious, self.opts.travel_ship, self.opts.sleep_mode_inn];
            for (hit, [bx, by, bw, bh], label) in self.card_buttons(s) {
                let lit = matches!(hit, CardHit::Opt(i) if on[i]);
                draw_rect(out, px, bx, by, bw, bh, if lit { dfo_ui::page::GOOD_COLOR } else { dfo_ui::page::CELL_BG });
                if !label.is_empty() {
                    shadow_text(out, font, &label, px, bx, by + 1.0 * k, Label { center_in: Some(bw / k), ..plain });
                }
            }
        }
        if let (Some(words), Some((hx, hy))) = (self.hover_words(s), self.hover) {
            let w = measure_text(&font.fnt, &words) * k;
            draw_rect(out, px, hx + 12.0, hy + 12.0, w + 4.0 * k, 10.0 * k, [0.08, 0.06, 0.04, 0.85]);
            shadow_text(out, font, &words, px, hx + 12.0 + 2.0 * k, hy + 12.0 + 2.0 * k, plain);
        }
        // the classic font has no middle dot
        let hint = MAP_HINT.replace('·', "-");
        let hint_w = measure_text(&font.fnt, &hint) * k;
        shadow_text(out, font, &hint, px, (self.vw - hint_w) / 2.0, self.vh - 18.0 * k, plain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_close_stage_keeps_the_paper_between_head_and_foot() {
        let s = held_stage_rect(1920.0, 1080.0);
        let p = s.paper();
        assert!(p.y >= 108.0 - 1e-9);
        assert!(p.y + p.h <= 1080.0 - 64.8 + 1e-9);
        assert!((s.x + s.w / 2.0 - 960.0).abs() < 1e-9);
    }

    #[test]
    fn the_settle_answers_a_change_for_its_ms() {
        let mut z = ZoomSettle::new(150.0);
        assert!(!z.settling(1.0, 0.0));
        assert!(z.settling(2.0, 10.0));
        assert!(z.settling(2.0, 159.0));
        assert!(!z.settling(2.0, 160.0));
    }

    #[test]
    fn a_way_names_its_distance_and_heading() {
        assert_eq!(way_words((0.0, 0.0), (0, 0)), "Nearby");
        assert_eq!(way_words((0.0, 0.0), (10, -10)), "12 km NE");
        assert_eq!(way_words((0.0, 0.0), (0, 1)), "0.8 km S");
        assert_eq!(way_words((0.0, 0.0), (-2000, 0)), "1,638 km W");
    }

    #[test]
    fn find_lists_a_homonym_past_the_bay_nearest_first_with_its_way() {
        let e = |n: &str, px: (i32, i32), past: bool, disc: bool| FindEntry {
            name: n.into(),
            region_name: "R".into(),
            pixel: px,
            past_bay: past,
            port: false,
            discovered: disc,
        };
        let idx = FindIndex::new(vec![
            e("Hollow", (100, 100), false, true),
            e("Hollow", (-300, 900), true, true),
            e("Hidden", (10, 10), false, false),
        ]);
        let rows = idx.find("hollow", 12, Some((-290.0, 900.0)), false);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].entry.pixel, (-300, 900));
        assert!(!rows[0].way.is_empty());
        assert!(idx.find("hidden", 12, None, false).iter().all(|r| r.entry.name != "Hidden"));
    }

    struct Sheet;
    impl HeldMapState for Sheet {
        fn frame(&self) -> [f64; 4] {
            [-500.0, 0.0, 1500.0, 1000.0]
        }
        fn player(&self) -> Option<(f64, f64, f64)> {
            Some((-400.0, 800.0, 0.0))
        }
        fn pick_at(&self, _: f64, _: f64, _: f64) -> Option<HeldPick> {
            None
        }
        fn hover_at(&self, _: f64, _: f64, _: f64) -> Option<String> {
            None
        }
        fn find_rows(&self) -> Vec<FindEntry> {
            vec![]
        }
        fn trip_words(&self, _: &HeldPick, _: TravelOpts) -> Vec<String> {
            vec![]
        }
        fn teleporting(&self) -> bool {
            false
        }
    }

    #[test]
    fn find_me_glides_to_a_player_past_the_bay_and_close_lowers_the_sheet() {
        let s = Sheet;
        let mut m = HeldMap::new(960.0, 600.0, MapScale::Auto);
        for _ in 0..40 {
            m.tick(0.05, &s);
        }
        m.focus_on(0.0, 0.0, 4.0, &s);
        let [me, close] = m.top_buttons();
        assert_eq!(m.press(me[0] + 2.0, me[1] + 2.0, &s), None);
        assert!(m.find_me_t > 0.0);
        let (pw, ph) = m.paper_size();
        let mid = |v: View| (v.ox + pw / (2.0 * v.scale), v.oy + ph / (2.0 * v.scale));
        let (gx, gy) = mid(m.goal);
        assert!(gx < 0.0 && gy > 500.0, "goal centre {gx},{gy}");
        assert_eq!(m.press(close[0] + 2.0, close[1] + 2.0, &s), None);
        let closed = (0..40).filter_map(|_| m.tick(0.05, &s)).next();
        assert_eq!(closed, Some(HeldRequest::Closed));
    }

    #[test]
    fn a_pan_that_comes_back_is_not_a_pick() {
        let s = Sheet;
        let mut m = HeldMap::new(960.0, 600.0, MapScale::Auto);
        for _ in 0..40 {
            m.tick(0.05, &s);
        }
        let p = m.stage().paper();
        let (x, y) = (p.x + p.w / 3.0, p.y + p.h / 2.0);
        m.selected = Some(HeldPick {
            name: "Hollow".into(),
            region_name: "R".into(),
            pixel: (-300, 900),
            coords: false,
            past_bay: true,
        });
        m.press(x, y, &s);
        m.moved(x + 40.0, y, &s);
        m.moved(x + 1.0, y, &s);
        assert!(m.drag.is_some_and(|d| d.panned));
        m.release(x + 1.0, y, &s);
        assert!(m.drag.is_none());
        assert!(m.selected.is_some(), "a pan must keep the selection");
    }

    #[test]
    fn keying_clears_the_sheet_and_keeps_the_steel() {
        // a 6x1 strip: steel (grey) from the left edge, then parchment (warm)
        let mut d = Vec::new();
        for x in 0..6 {
            d.extend_from_slice(if x < 3 { &[100, 100, 100, 255] } else { &[230, 200, 120, 255] });
        }
        key_thumb_pixels(&mut d, 6, 1, false, HAND_CHROMA, 0);
        assert_eq!([d[3], d[15], d[23]], [255, 0, 0]);
        assert_eq!(thumb_box(&d, 6, 1, 0, 0, 12, 2), Some([0.0, 0.25, 0.0, 0.5]));
    }
}
