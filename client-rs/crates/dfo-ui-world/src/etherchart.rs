//! The chart of the Eltheric Ocean, ported from `src/ui/etherChartWindow.js`: the charted isles, the bands and
//! the Veil, grid and scale, legends' haunts, Veilhaven's peace, the day's vaults, the storm and the fleet, the ship
//! (or her pointer off the chart) and the named isle's card, with the depth ruler, the key and the tools.
//!
//! [`chart_model`] lays out every mark and name; [`paint_chart`] paints the marks on a [`Canvas`] over the opaque
//! sea, and [`EtherChartWindow::draw`] letters the words in the classic font. The isles, legends and the day's
//! events come in through [`EtherChartState`]. Departures: the classic font, a banded Veil gradient, and the key's
//! marks drawn on the chart's foot in one picture.

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::{draw_backdrop, draw_rect, native_metrics, Metrics};
use dfo_ui::page::{BAR_BG, PANEL_BG, TITLE_COLOR};
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};

use crate::canvas::{hex, Canvas, Pt, Rgba};
use crate::kit::{draw_art, in_rect};
use crate::naval::cap_first;
use crate::naval::hud::{outlined, text_w};

/// src/world/ethericSea.js ETHER_BOX: the sea's box on the Bay's pixel grid.
pub const ETHER_BOX: [f64; 4] = [64.0, -7680.0, 8128.0, -2688.0];
/// A league in map pixels (LEAGUE_M / PIXEL_M).
pub const LEAGUE_PX: f64 = 4828.0 / 819.2;
/// The Veil's west edge: the box's east 16 pixels.
pub const VEIL_X: f64 = 8128.0 - 16.0;
/// src/world/ethericSea.js BANDS: `(id, name, from)` leagues west of the Veil.
pub const BANDS: [(&str, &str, f64); 4] = [
    ("shallows", "the Shallows", 0.0),
    ("reaches", "the Reaches", 12.0),
    ("deep", "the Deep Aether", 45.0),
    ("abyss", "the Abyss", 140.0),
];
/// src/systems/naval/etherShips.js HAUNT_PX: a haunt's half side.
pub const HAUNT_PX: f64 = 36.0;
/// src/systems/wild/etherWild.js ETHER_PEACE_PX.
pub const ETHER_PEACE_PX: f64 = 12.0;

pub const CHART_ZOOMS: [f64; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
pub const CHART_ZOOM_DEFAULT: usize = 2;
pub const LABEL_ZOOM: f64 = 8.0;
pub const PAN_STEP: f64 = 80.0;
pub const LABEL_CHAR_PX: f64 = 6.7;
pub const LABEL_H: f64 = 14.0;
pub const CHART_MARGIN: f64 = 8.0;
pub const ICON_PX: [f64; 5] = [2.5, 3.0, 4.0, 5.0, 6.0];
pub const SCALE_LEAGUES: [f64; 7] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
pub const SCALE_MAX_PX: f64 = 120.0;
pub const RULER_H: f64 = 22.0;
pub const EDGE_INSET: f64 = 26.0;
pub const PEACE_NAME_R: f64 = 40.0;
pub const VAULT_NAME_ZOOM: usize = 2;
pub const STORM_NAME_R: f64 = 36.0;
pub const CHART_WHEEL_STEP: f64 = 100.0;
pub const CHART_TAP_PX: f64 = 8.0;
pub const CHART_PINCH_STEP: f64 = 1.6;

/// An isle's kind's colour (KIND_COLOURS).
pub fn kind_colour(kind: &str) -> u32 {
    match kind {
        "port" => 0xf0c06a,
        "ruin" => 0xe0664c,
        "wild" => 0x6cc48a,
        _ => 0xa9afba,
    }
}

/// src/world/ethericSea.js KIND_WORDS.
pub fn kind_words(kind: &str) -> &'static str {
    match kind {
        "port" => "a port",
        "ruin" => "a ruin",
        "wild" => "a wild isle",
        "rock" => "a bare rock",
        _ => "an isle",
    }
}

/// DEPTH_TONES, and the void past the world's edge.
pub fn depth_tone(id: &str) -> u32 {
    match id {
        "shallows" => 0x173a55,
        "reaches" => 0x112b42,
        "deep" => 0x0b1d31,
        _ => 0x06101d,
    }
}
pub const VOID_TONE: u32 = 0x030508;
const INK: u32 = 0x050608;

/// The depth ruler's words for a water, longest first.
pub fn ruler_words(id: &str) -> &'static [&'static str] {
    match id {
        "shallows" => &["THE SHALLOWS", "SHALLOWS"],
        "reaches" => &["THE REACHES", "REACHES"],
        "deep" => &["THE DEEP AETHER", "DEEP AETHER"],
        "abyss" => &["THE ABYSS", "ABYSS"],
        "veil" => &["THE VEIL: TO THE ILIAC BAY", "THE VEIL", "VEIL"],
        _ => &["THE WORLD'S EDGE", "EDGE"],
    }
}

/// The key under the chart: `(mark, words)`.
pub const CHART_KEY: [(&str, &str); 7] = [
    ("port", "Port"),
    ("ruin", "Ruin"),
    ("wild", "Wild isle"),
    ("rock", "Bare rock"),
    ("ship", "Your ship"),
    ("haunt", "A legend's haunt"),
    ("sunk", "A legend sunk"),
];
pub const CHART_PEACE_KEY: (&str, &str) = ("peace", "Veilhaven's peace - past it, open PvP");
pub const CHART_VAULT_KEY: (&str, &str) = ("vault", "A vault of the deep, open today");
pub const CHART_STORM_KEY: (&str, &str) = ("storm", "The Aether storm, blowing now");
pub const CHART_FLEET_KEY: (&str, &str) = ("fleet", "The treasure fleet, under way");
pub const CHART_HINT: &str = "Drag or use the arrow keys to pan. Scroll, pinch or press + and - to zoom. C finds your ship. Point at or tap an isle to see its name.";
/// src/scenes/travelView.js TRAVEL_VIEW_BUTTON: the Overworld door's words.
pub const OVERWORLD_BUTTON: &str = "Overworld (O)";

/// A charted isle, resolved (src/world/ethericSea.js isleByKey).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Isle {
    pub key: String,
    pub name: String,
    /// `port`, `ruin`, `wild`, `rock`.
    pub kind: String,
    pub px: f64,
    pub py: f64,
    pub r: f64,
    /// ISLE-TRADE: a port's own good of the Bay, by name.
    pub good: Option<String>,
}

/// A legend heard of: her lair's pixel, whether she sails, a night legend.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Legend {
    pub name: String,
    pub sails: bool,
    pub night: bool,
    pub px: f64,
    pub py: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Vault {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub locked: bool,
    pub crows: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Storm {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fleet {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub sunk: bool,
    pub name: String,
    pub from: (f64, f64),
    pub to: (f64, f64),
}

/// The voyage's tallies in the header.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stats {
    pub charted: i64,
    pub deepest: i64,
    pub crossings: i64,
    pub legends: i64,
}

/// What the chart shows (src/scenes/etherHost.js chart's word).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartWord {
    pub px: f64,
    pub py: f64,
    pub yaw: f64,
    pub charted: Vec<Isle>,
    /// Veilhaven, the home port.
    pub home: Isle,
    pub legends: Vec<Legend>,
    pub stats: Stats,
    /// The open sea is an open PvP zone.
    pub pvp: bool,
    pub vaults: Vec<Vault>,
    pub storm: Option<Storm>,
    pub fleet: Option<Fleet>,
}

pub trait EtherChartState {
    fn word(&self) -> ChartWord;
    /// ETHER-OW: the Overworld door stands.
    fn overworld_shown(&self) -> bool;
}

/// The view: its centre in map pixels and its zoom's index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartView {
    pub cx: f64,
    pub cy: f64,
    pub zoom: usize,
}

pub fn to_screen(v: ChartView, px: f64, py: f64, w: f64, h: f64) -> Pt {
    let k = CHART_ZOOMS[v.zoom];
    (w / 2.0 + (px - v.cx) * k, h / 2.0 + (py - v.cy) * k)
}

pub fn to_chart(v: ChartView, sx: f64, sy: f64, w: f64, h: f64) -> Pt {
    let k = CHART_ZOOMS[v.zoom];
    (v.cx + (sx - w / 2.0) / k, v.cy + (sy - h / 2.0) / k)
}

/// `clampChartView`: the centre kept over the sea's box.
pub fn clamp_chart_view(v: ChartView) -> ChartView {
    ChartView { zoom: v.zoom, cx: v.cx.clamp(ETHER_BOX[0], ETHER_BOX[2]), cy: v.cy.clamp(ETHER_BOX[1], ETHER_BOX[3]) }
}

/// `chartZoomAt`: `dir` steps about a canvas point that stays over the same chart point.
pub fn chart_zoom_at(v: ChartView, dir: i32, sx: f64, sy: f64, w: f64, h: f64) -> ChartView {
    let zoom = (v.zoom as i64 + dir.signum() as i64).clamp(0, CHART_ZOOMS.len() as i64 - 1) as usize;
    if zoom == v.zoom {
        return v;
    }
    let (px, py) = to_chart(v, sx, sy, w, h);
    let k = CHART_ZOOMS[zoom];
    clamp_chart_view(ChartView { cx: px - (sx - w / 2.0) / k, cy: py - (sy - h / 2.0) / k, zoom })
}

const POINTS: [&str; 16] = [
    "north",
    "north-north-east",
    "north-east",
    "east-north-east",
    "east",
    "east-south-east",
    "south-east",
    "south-south-east",
    "south",
    "south-south-west",
    "south-west",
    "west-south-west",
    "west",
    "west-north-west",
    "north-west",
    "north-north-west",
];

/// src/world/ethericSea.js compassPoint (map y runs south); `None` for no offset.
pub fn compass_point(dx: f64, dy: f64) -> Option<&'static str> {
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    let a = ((dx.atan2(-dy) * 180.0 / std::f64::consts::PI) + 360.0) % 360.0;
    Some(POINTS[(crate::naval::js_round(a / 22.5) as usize) % 16])
}

/// `wayWords`: "12 leagues west-north-west", or "here".
pub fn way_words(from: Pt, to: Pt) -> String {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let leagues = dx.hypot(dy) / LEAGUE_PX;
    if leagues < 0.5 {
        return "here".into();
    }
    let n = crate::naval::js_round(leagues).max(1.0) as i64;
    format!("{n} {} {}", if n == 1 { "league" } else { "leagues" }, compass_point(dx, dy).unwrap_or(""))
}

/// `isleWords`: "Port Pelleveth - a port - 12 leagues west-north-west".
pub fn isle_words(isle: &Isle, ship: Pt) -> String {
    format!("{} - {} - {}", cap_first(&isle.name), kind_words(&isle.kind), way_words(ship, (isle.px, isle.py)))
}

/// `scaleBar`: `(leagues, px, words)`.
pub fn scale_bar(zoom: usize) -> (f64, f64, String) {
    let per = LEAGUE_PX * CHART_ZOOMS[zoom];
    let mut leagues = SCALE_LEAGUES[0];
    for n in SCALE_LEAGUES {
        if n * per <= SCALE_MAX_PX {
            leagues = n;
        }
    }
    (leagues, leagues * per, format!("{leagues} {}", if leagues == 1.0 { "league" } else { "leagues" }))
}

/// A box `[x0, y0, x1, y1]`.
pub type Box4 = [f64; 4];

/// `labelBoxes`: a name's east side, then its west.
pub fn label_boxes(x: f64, y: f64, r: f64, tw: f64) -> [Box4; 2] {
    [
        [x + r + 4.0, y - LABEL_H / 2.0, x + r + 4.0 + tw, y + LABEL_H / 2.0],
        [x - r - 4.0 - tw, y - LABEL_H / 2.0, x - r - 4.0, y + LABEL_H / 2.0],
    ]
}

fn overlaps(p: &Box4, q: &Box4) -> bool {
    p[0] < q[2] && q[0] < p[2] && p[1] < q[3] && q[1] < p[3]
}

/// The ship's pointer off the canvas: `(x, y, angle)`.
pub fn edge_pointer(x: f64, y: f64, w: f64, h: f64) -> (f64, f64, f64) {
    let (cx, cy, dx, dy) = (w / 2.0, h / 2.0, x - w / 2.0, y - h / 2.0);
    let tx = if dx != 0.0 { (cx - EDGE_INSET) / dx.abs() } else { f64::INFINITY };
    let ty = if dy != 0.0 { (cy - EDGE_INSET) / dy.abs() } else { f64::INFINITY };
    let t = tx.min(ty).max(0.0);
    (cx + dx * t, cy + dy * t, dy.atan2(dx))
}

fn ticks(a: f64, b: f64, step: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut t = (a.min(b) / step).ceil() * step;
    while t <= a.max(b) {
        out.push(t);
        t += step;
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct IsleOn {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub land: f64,
    pub icon: f64,
    pub home: bool,
    pub label: bool,
    pub boxed: Option<Box4>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HauntOn {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub name: String,
    pub sails: bool,
    pub sub: String,
    pub inside: bool,
    pub at: Option<Pt>,
    pub boxed: Option<Box4>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShipOn {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub on: bool,
    pub edge: Option<(f64, f64, f64)>,
    pub way: String,
    /// Her pointer's words: `(x, y, words, box)`.
    pub label: Option<(f64, f64, String, Box4)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RulerSeg {
    pub id: &'static str,
    pub x0: f64,
    pub x1: f64,
    pub words: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PickCard {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub title: String,
    pub words: String,
    pub boxed: Box4,
}

/// The chart laid out: chartModel's.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartModel {
    pub isles: Vec<IsleOn>,
    /// `(x, name, line)`.
    pub bands: Vec<(f64, String, bool)>,
    pub veil: Option<f64>,
    pub ruler: Vec<RulerSeg>,
    pub ship: ShipOn,
    pub haunts: Vec<HauntOn>,
    /// `(id, x0, x1)`.
    pub depths: Vec<(&'static str, f64, f64)>,
    pub edge: Box4,
    pub grid: (Vec<f64>, Vec<f64>),
    pub scale: (f64, f64, String),
    /// Veilhaven's peace: `(x, y, r, vx, named)`.
    pub peace: Option<(f64, f64, f64, f64, bool)>,
    /// `(vault, sx, sy, icon, named)`.
    pub vaults: Vec<(Vault, f64, f64, f64, bool)>,
    /// `(x, y, r, named)`.
    pub storm: Option<(f64, f64, f64, bool)>,
    /// `(fleet's screen x, y, words, from, to, on)`.
    pub fleet: Option<(Fleet, f64, f64, String, Pt, Pt, bool)>,
    pub pick: Option<PickCard>,
    pub title: String,
    pub sub: String,
}

/// A name's width in a face: `small` the chart's small face.
pub type Measure<'a> = &'a dyn Fn(&str, bool) -> f64;

/// `chartModel`: the chart for a canvas of `w` x `h` over the view, every name laid clear of the others it can.
pub fn chart_model(
    word: &ChartWord,
    v: ChartView,
    w: f64,
    h: f64,
    measure: Option<Measure>,
    pick: Option<&str>,
) -> ChartModel {
    let k = CHART_ZOOMS[v.zoom];
    let on = |x: f64, y: f64, pad: f64| x >= -pad && y >= -pad && x <= w + pad && y <= h + pad;
    let width = |t: &str, small: bool| measure.map_or(t.chars().count() as f64 * LABEL_CHAR_PX, |m| m(t, small));
    let mut isles: Vec<IsleOn> = Vec::new();
    for i in &word.charted {
        let (x, y) = to_screen(v, i.px + 0.5, i.py + 0.5, w, h);
        let land = i.r * k;
        let icon = ICON_PX[v.zoom] + if i.kind == "port" { 1.0 } else { 0.0 };
        let r = (icon + 1.0).max(land);
        if !on(x, y, r + 80.0) {
            continue;
        }
        isles.push(IsleOn {
            key: i.key.clone(),
            name: i.name.clone(),
            kind: i.kind.clone(),
            x,
            y,
            r,
            land,
            icon,
            home: i.key == word.home.key,
            label: i.kind == "port" || CHART_ZOOMS[v.zoom] >= LABEL_ZOOM,
            boxed: None,
        });
    }
    let (bx0, by0) = to_screen(v, ETHER_BOX[0], ETHER_BOX[1], w, h);
    let (bx1, by1) = to_screen(v, ETHER_BOX[2], ETHER_BOX[3], w, h);
    let bound_x = |n: usize| {
        if n < BANDS.len() {
            to_screen(v, VEIL_X - BANDS[n].2 * LEAGUE_PX, 0.0, w, h).0
        } else {
            bx0
        }
    };
    let mut depths = Vec::new();
    for (n, b) in BANDS.iter().enumerate() {
        let x0 = 0f64.max(bx0).max(bound_x(n + 1));
        let x1 = w.min(bound_x(n));
        if x1 > x0 {
            depths.push((b.0, x0, x1));
        }
    }
    let mut bands = Vec::new();
    for (n, b) in BANDS.iter().enumerate() {
        let x = bound_x(n);
        if x >= 0.0 && x <= w + 80.0 {
            bands.push((x, b.1.to_string(), b.2 > 0.0));
        }
    }
    let veil = to_screen(v, VEIL_X, 0.0, w, h).0;
    let mut ruler: Vec<RulerSeg> = Vec::new();
    if bx0 > 0.0 {
        ruler.push(RulerSeg { id: "edge", x0: 0.0, x1: w.min(bx0), words: None });
    }
    for d in &depths {
        ruler.push(RulerSeg { id: d.0, x0: d.1, x1: d.2, words: None });
    }
    if veil < w {
        ruler.push(RulerSeg { id: "veil", x0: veil.max(0.0), x1: w, words: None });
    }
    dfo_js::sort_by(&mut ruler, |a, b| a.x0 - b.x0);
    for seg in &mut ruler {
        seg.words = ruler_words(seg.id).iter().copied().find(|t| width(t, true) + 12.0 <= seg.x1 - seg.x0);
    }
    let scale = scale_bar(v.zoom);
    let depth_at = |sx: f64| (VEIL_X - to_chart(v, sx, 0.0, w, h).0) / LEAGUE_PX;
    let row_y = word.home.py + 0.5;
    let row_at = |sy: f64| (to_chart(v, 0.0, sy, w, h).1 - row_y) / LEAGUE_PX;
    let grid = (
        ticks(depth_at(0.0), depth_at(w), scale.0)
            .into_iter()
            .filter(|&d| d > 0.0)
            .map(|d| to_screen(v, VEIL_X - d * LEAGUE_PX, 0.0, w, h).0)
            .filter(|&x| x >= bx0)
            .collect(),
        ticks(row_at(0.0), row_at(h), scale.0)
            .into_iter()
            .map(|n| to_screen(v, 0.0, row_y + n * LEAGUE_PX, w, h).1)
            .filter(|&y| y >= by0 && y <= by1)
            .collect(),
    );
    let ship_at = (word.px + 0.5, word.py + 0.5);
    let (sx, sy) = to_screen(v, ship_at.0, ship_at.1, w, h);
    let ship_on = on(sx, sy, 0.0);
    let mut ship = ShipOn {
        x: sx,
        y: sy,
        yaw: word.yaw,
        on: ship_on,
        edge: (!ship_on).then(|| edge_pointer(sx, sy, w, h)),
        way: if ship_on { String::new() } else { way_words((v.cx, v.cy), ship_at) },
        label: None,
    };
    let mut haunts: Vec<HauntOn> = Vec::new();
    for l in &word.legends {
        let (x, y) = to_screen(v, l.px + 0.5, l.py + 0.5, w, h);
        let r = HAUNT_PX * k;
        if on(x, y, r) {
            haunts.push(HauntOn {
                x,
                y,
                r,
                name: l.name.clone(),
                sails: l.sails,
                sub: if l.sails {
                    if l.night {
                        "Territory by night"
                    } else {
                        "Territory"
                    }
                } else {
                    "Sunk. It will rise again"
                }
                .into(),
                inside: false,
                at: None,
                boxed: None,
            });
        }
    }
    let mut placed: Vec<Box4> = Vec::new();
    let ring: Vec<Box4> = if ship_on { vec![[sx - 16.0, sy - 16.0, sx + 16.0, sy + 16.0]] } else { Vec::new() };
    let mark = |o: &IsleOn| [o.x - o.icon - 1.0, o.y - o.icon - 1.0, o.x + o.icon + 1.0, o.y + o.icon + 1.0];
    let marks: Vec<(usize, Box4)> = isles.iter().enumerate().map(|(i, o)| (i, mark(o))).collect();
    let on_chart = |b: &Box4| b[0] >= 0.0 && b[2] <= w;
    let letter = |i: usize, isles: &mut Vec<IsleOn>, placed: &mut Vec<Box4>| {
        if !isles[i].label {
            return;
        }
        let port = isles[i].kind == "port";
        let sides = label_boxes(isles[i].x, isles[i].y, isles[i].r, width(&cap_first(&isles[i].name), false));
        let free: Vec<Box4> = sides.into_iter().filter(|b| !placed.iter().any(|p| overlaps(b, p))).collect();
        if free.is_empty() {
            isles[i].label = false;
            return;
        }
        let clear = |b: &Box4| {
            on_chart(b)
                && !ring.iter().any(|p| overlaps(b, p))
                && !marks.iter().any(|(j, mb)| *j != i && (!port || isles[*j].kind == "port") && overlaps(b, mb))
        };
        let b = free.iter().find(|b| clear(b)).or_else(|| free.iter().find(|b| on_chart(b))).unwrap_or(&free[0]);
        isles[i].boxed = Some(*b);
        placed.push(*b);
    };
    let marks_under = |b: &Box4, isles: &[IsleOn]| isles.iter().filter(|o| overlaps(b, &mark(o))).count();
    let ports: Vec<usize> = (0..isles.len()).filter(|&i| isles[i].kind == "port").collect();
    let lesser: Vec<usize> = (0..isles.len()).filter(|&i| isles[i].kind != "port").collect();
    for &i in &ports {
        letter(i, &mut isles, &mut placed);
    }
    for t in &mut haunts {
        let tw = width(&t.name, false);
        let pw = tw.max(width(&t.sub, true)) + 12.0;
        let (vx0, vy0, vx1, vy1) = ((t.x - t.r).max(0.0), (t.y - t.r).max(0.0), (t.x + t.r).min(w), (t.y + t.r).min(h));
        let taken = |b: &Box4, placed: &[Box4]| placed.iter().any(|p| overlaps(b, p));
        if vx1 - vx0 >= pw + 16.0 && vy1 - vy0 >= 50.0 {
            let corners: Vec<Box4> = [
                (vx0 + 4.0, vy0 + 4.0),
                (vx1 - 4.0 - pw, vy0 + 4.0),
                (vx0 + 4.0, vy1 - 38.0),
                (vx1 - 4.0 - pw, vy1 - 38.0),
            ]
            .iter()
            .map(|&(x0, y0)| [x0, y0, x0 + pw, y0 + 34.0])
            .filter(|b| !taken(b, &placed))
            .collect();
            if let Some(first) = corners.first() {
                let best = corners.iter().fold(*first, |best, b| {
                    if marks_under(b, &isles) < marks_under(&best, &isles) {
                        *b
                    } else {
                        best
                    }
                });
                t.boxed = Some(best);
                t.inside = true;
                t.at = Some((best[0] + 6.0, best[1] + 4.0));
            }
        }
        if t.boxed.is_none() {
            let cx = (tw / 2.0 + 6.0).max((w - tw / 2.0 - 6.0).min(t.x));
            let cy = (CHART_MARGIN + LABEL_H / 2.0).max(t.y - t.r - 10.0);
            let b = [cx - tw / 2.0 - 3.0, cy - LABEL_H / 2.0, cx + tw / 2.0 + 3.0, cy + LABEL_H / 2.0];
            let hers = b[3] <= t.y + t.r && b[0] < t.x + t.r && t.x - t.r < b[2];
            if hers && !taken(&b, &placed) {
                t.boxed = Some(b);
                t.at = Some((cx, cy));
            }
        }
        if let Some(b) = t.boxed {
            placed.push(b);
        }
    }
    if let Some((ex, ey, ea)) = ship.edge {
        let words = format!("Your ship - {}", ship.way);
        let tw = width(&words, true);
        let at = |lx: f64, ly: f64| {
            let x = CHART_MARGIN.max((w - tw - CHART_MARGIN).min(lx));
            let y = (CHART_MARGIN + 9.0).max((h - CHART_MARGIN - 9.0).min(ly));
            (x, y, [x - 6.0, y - 9.0, x + tw + 6.0, y + 9.0])
        };
        let (ix, iy) = (ex - ea.cos() * 28.0 - tw / 2.0, ey - ea.sin() * 28.0);
        let (ox, oy) = (-ea.cos() * 40.0, -ea.sin() * 40.0);
        let spots = [
            at(ix, iy),
            at(ix, iy - 24.0),
            at(ix, iy + 24.0),
            at(ix + ox, iy + oy),
            at(ix + ox, iy + oy - 24.0),
            at(ix + ox, iy + oy + 24.0),
        ];
        let crossed = |b: &Box4| placed.iter().filter(|p| overlaps(b, p)).count();
        let best = spots.iter().fold(spots[0], |best, sp| if crossed(&sp.2) < crossed(&best.2) { *sp } else { best });
        ship.label = Some((best.0, best.1, words, best.2));
        placed.push(best.2);
        placed.push([ex - 16.0, ey - 16.0, ex + 16.0, ey + 16.0]);
    }
    for &i in &lesser {
        letter(i, &mut isles, &mut placed);
    }
    let named = pick.and_then(|p| isles.iter().find(|i| i.key == p));
    let isle = named.and_then(|n| word.charted.iter().find(|i| i.key == n.key));
    let card = match (named, isle) {
        (Some(n), Some(isle)) => {
            let kind = cap_first(kind_words(&n.kind));
            let way = way_words(ship_at, (isle.px, isle.py));
            let title = cap_first(&n.name);
            let words = match (&isle.good, n.kind == "port") {
                (Some(g), true) => format!("{kind} - makes {} - {way}", g.to_lowercase()),
                _ => format!("{kind} - {way}"),
            };
            let (cw, ch) = (width(&title, false).max(width(&words, true)) + 16.0, 36.0);
            let bx = |x: f64, y: f64| {
                let x0 = 4f64.max((w - cw - 4.0).min(x));
                let y0 = 4f64.max((h - ch - 4.0).min(y));
                [x0, y0, x0 + cw, y0 + ch]
            };
            let o = n.r + 10.0;
            let spots = [
                bx(n.x + o, n.y - o - ch),
                bx(n.x - o - cw, n.y - o - ch),
                bx(n.x + o, n.y + o),
                bx(n.x - o - cw, n.y + o),
            ];
            let me = [n.x - n.r - 6.0, n.y - n.r - 6.0, n.x + n.r + 6.0, n.y + n.r + 6.0];
            let fits: Vec<Box4> = spots.iter().copied().filter(|b| !overlaps(b, &me)).collect();
            let boxed = fits
                .iter()
                .find(|b| !placed.iter().chain(ring.iter()).any(|p| overlaps(b, p)))
                .or(fits.first())
                .copied()
                .unwrap_or(spots[0]);
            Some(PickCard { key: n.key.clone(), x: n.x, y: n.y, r: n.r, title, words, boxed })
        }
        _ => None,
    };
    let st = &word.stats;
    let (hx, hy) = to_screen(v, word.home.px + 0.5, word.home.py + 0.5, w, h);
    let px1 = to_screen(v, VEIL_X + 0.5, 0.0, w, h).0;
    let pr = ETHER_PEACE_PX * k;
    let peace =
        (word.pvp && on((hx + px1) / 2.0, hy, (px1 - hx) / 2.0 + pr)).then_some((hx, hy, pr, px1, pr >= PEACE_NAME_R));
    let vaults = word
        .vaults
        .iter()
        .map(|t| {
            let (x, y) = to_screen(v, t.x + 0.5, t.y + 0.5, w, h);
            (t.clone(), x, y, ICON_PX[v.zoom], v.zoom >= VAULT_NAME_ZOOM)
        })
        .filter(|t| on(t.1, t.2, 24.0))
        .collect();
    let storm = word.storm.as_ref().and_then(|s| {
        let (x, y) = to_screen(v, s.x, s.y, w, h);
        on(x, y, s.r * k).then_some((x, y, s.r * k, s.r * k >= STORM_NAME_R))
    });
    let fleet = word.fleet.as_ref().map(|f| {
        let (x, y) = to_screen(v, f.x, f.y, w, h);
        let name = if f.sunk { "Treasure fleet (scattered)".into() } else { format!("Treasure fleet: {}", f.name) };
        (
            f.clone(),
            x,
            y,
            name,
            to_screen(v, f.from.0, f.from.1, w, h),
            to_screen(v, f.to.0, f.to.1, w, h),
            on(x, y, 24.0),
        )
    });
    let n = |v: i64, one: &str, many: &str| format!("{v} {}", if v == 1 { one } else { many });
    let sub = if st.legends > 0 {
        format!(
            "{} charted · deepest {} leagues past the Veil · {} · {} ended",
            n(st.charted, "isle", "isles"),
            st.deepest,
            n(st.crossings, "crossing", "crossings"),
            n(st.legends, "legend", "legends")
        )
    } else {
        format!(
            "{} charted - deepest {} leagues past the Veil - {}",
            n(st.charted, "isle", "isles"),
            st.deepest,
            n(st.crossings, "crossing", "crossings")
        )
    };
    ChartModel {
        isles,
        bands,
        veil: (veil <= w).then_some(veil),
        ruler,
        ship,
        haunts,
        depths,
        edge: [bx0, by0, bx1, by1],
        grid,
        scale,
        peace,
        vaults,
        storm,
        fleet,
        pick: card,
        title: "A chart of the Eltheric Ocean".into(),
        sub,
    }
}

// ── the painter ─────────────────────────────────────────────────────────────────────────────────────────────────────

fn tint(rgb: u32, a: f64) -> Rgba {
    hex(rgb, a)
}

/// The part of the line a..b inside the box, Liang-Barsky.
fn clip_line(a: Pt, b: Pt, bx: Box4) -> Option<(Pt, Pt)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0 - bx[0]), (dx, bx[2] - a.0), (-dy, a.1 - bx[1]), (dy, bx[3] - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            t0 = t0.max(r);
        } else {
            t1 = t1.min(r);
        }
    }
    (t0 <= t1).then_some(((a.0 + dx * t0, a.1 + dy * t0), (a.0 + dx * t1, a.1 + dy * t1)))
}

/// Diagonal lines across a box, clipped to it.
fn hatch(g: &mut Canvas, b: Box4, colour: Rgba, gap: f64) {
    let span = b[3] - b[1];
    let mut d = b[0] - span;
    while d < b[2] {
        if let Some((p, q)) = clip_line((d, b[3]), (d + span, b[1]), b) {
            g.stroke(&[p, q], 1.0, colour);
        }
        d += gap;
    }
}

fn rect_ring(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Pt> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
}

fn rotated(pts: &[Pt], at: Pt, a: f64, k: f64) -> Vec<Pt> {
    let (s, c) = a.sin_cos();
    pts.iter().map(|&(x, y)| (at.0 + (x * c - y * s) * k, at.1 + (x * s + y * c) * k)).collect()
}

/// `paintMark`: an isle's mark of its kind.
pub fn paint_mark(g: &mut Canvas, kind: &str, x: f64, y: f64, s: f64) {
    if kind == "rock" {
        let cross = [[(x - s, y), (x + s, y)], [(x, y - s), (x, y + s)]];
        for l in &cross {
            g.stroke(l, s * 0.8 + 3.0, hex(INK, 1.0));
        }
        for l in &cross {
            g.stroke(l, s * 0.8, hex(kind_colour("rock"), 1.0));
        }
        return;
    }
    let shape: Vec<Pt> = match kind {
        "port" => crate::canvas::circle((x, y), s),
        "ruin" => {
            let d = s * 1.3;
            vec![(x, y - d), (x + d, y), (x, y + d), (x - d, y)]
        }
        _ => vec![(x, y - s * 1.3), (x + s * 1.25, y + s), (x - s * 1.25, y + s)],
    };
    g.fill_poly(&shape, hex(kind_colour(kind), 1.0));
    g.stroke_ring(&shape, 1.5, hex(INK, 1.0));
    if kind == "port" && s >= 3.5 {
        g.fill_circle((x, y), s * 0.36, hex(INK, 1.0));
    }
}

/// `paintShip`: an arrowhead on her heading in a brass ring.
pub fn paint_ship(g: &mut Canvas, x: f64, y: f64, yaw: f64, k: f64) {
    g.fill_circle((x, y), 14.0 * k, [5.0 / 255.0, 8.0 / 255.0, 14.0 / 255.0, 0.55]);
    g.stroke_circle((x, y), 14.0 * k, 4.0 * k, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.75]);
    g.stroke_circle((x, y), 14.0 * k, 2.0 * k, hex(0xf3cf86, 1.0));
    let arrow = rotated(&[(0.0, -10.0), (7.0, 8.0), (0.0, 3.5), (-7.0, 8.0)], (x, y), yaw, k);
    g.fill_poly(&arrow, hex(0xf8f1de, 1.0));
    g.stroke_ring(&arrow, 1.5, hex(INK, 1.0));
}

/// `paintHaunt`: washed red while she sails, hatched and dashed grey while she lies sunk.
pub fn paint_haunt(g: &mut Canvas, x: f64, y: f64, r: f64, sails: bool) {
    let b = [x - r, y - r, x + r, y + r];
    g.fill_rect(
        b[0],
        b[1],
        2.0 * r,
        2.0 * r,
        if sails {
            [224.0 / 255.0, 83.0 / 255.0, 63.0 / 255.0, 0.16]
        } else {
            [150.0 / 255.0, 150.0 / 255.0, 175.0 / 255.0, 0.06]
        },
    );
    if !sails {
        hatch(g, b, [170.0 / 255.0, 170.0 / 255.0, 190.0 / 255.0, 0.14], 8.0);
    }
    let ring = rect_ring(b[0], b[1], b[2], b[3]);
    if sails {
        g.stroke(&ring, 2.0, [232.0 / 255.0, 96.0 / 255.0, 74.0 / 255.0, 0.9]);
    } else {
        g.stroke_dashed(&ring, 2.0, 5.0, 4.0, [175.0 / 255.0, 175.0 / 255.0, 195.0 / 255.0, 0.6]);
    }
}

fn peace_fill() -> Rgba {
    [110.0 / 255.0, 214.0 / 255.0, 170.0 / 255.0, 0.13]
}
fn peace_line() -> Rgba {
    [140.0 / 255.0, 232.0 / 255.0, 190.0 / 255.0, 0.85]
}
fn storm_line() -> Rgba {
    [190.0 / 255.0, 166.0 / 255.0, 1.0, 0.9]
}

/// `paintPeace`: the ring's west half and the band east to the Veil, one shape.
pub fn paint_peace(g: &mut Canvas, x: f64, y: f64, r: f64, vx: f64) {
    let shape: Vec<Pt> = if vx.is_finite() && vx > x {
        let mut s = vec![(x, y - r), (vx, y - r), (vx, y + r), (x, y + r)];
        let n = 24;
        for i in 1..n {
            let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / n as f64;
            s.push((x + r * a.cos(), y + r * a.sin()));
        }
        s
    } else {
        crate::canvas::circle((x, y), r)
    };
    g.fill_poly(&shape, peace_fill());
    let mut ring = shape.clone();
    ring.push(shape[0]);
    g.stroke_dashed(&ring, 1.5, 4.0, 3.0, peace_line());
}

/// `paintVault`: an arched door in the halls' oxblood, bone-edged.
pub fn paint_vault(g: &mut Canvas, x: f64, y: f64, s: f64) {
    let arch = |hw: f64| {
        let (top, base) = (y - s - 4.0, y + s + 2.0);
        let mut p = vec![(x - hw, base), (x - hw, top + hw)];
        for i in 1..12 {
            let a = std::f64::consts::PI + std::f64::consts::PI * i as f64 / 12.0;
            p.push((x + hw * a.cos(), top + hw + hw * a.sin()));
        }
        p.push((x + hw, top + hw));
        p.push((x + hw, base));
        p
    };
    let outer = arch(s + 2.0);
    // a hall door's oxblood, so a vault reads as one at a glance
    g.fill_poly(&outer, hex(0x7a1f14, 1.0));
    g.stroke_ring(&outer, 1.5, hex(0xf0e2c4, 1.0));
    g.stroke(&arch((s + 2.0) * 0.45), 1.0, hex(0xf0e2c4, 0.7));
}

/// `paintStorm`: the aether's violet wash, a dashed ring, a bolt at its eye.
pub fn paint_storm(g: &mut Canvas, x: f64, y: f64, r: f64) {
    let c = crate::canvas::circle((x, y), r);
    g.fill_poly(&c, [150.0 / 255.0, 118.0 / 255.0, 236.0 / 255.0, 0.15]);
    let mut ring = c.clone();
    ring.push(c[0]);
    g.stroke_dashed(&ring, 1.5, 6.0, 4.0, storm_line());
    let b = (r * 0.2).clamp(4.0, 9.0);
    g.stroke(
        &[(x + b * 0.2, y - b), (x - b * 0.45, y + b * 0.1), (x + b * 0.1, y + b * 0.1), (x - b * 0.2, y + b)],
        2.0,
        storm_line(),
    );
}

/// `paintFleet`: its route dashed gold, its flagship a gold hull in a dark ring; scattered, greyed and crossed.
pub fn paint_fleet(g: &mut Canvas, f: &Fleet, x: f64, y: f64, from: Pt, to: Pt, on: bool) {
    let route = if f.sunk {
        [170.0 / 255.0, 170.0 / 255.0, 185.0 / 255.0, 0.5]
    } else {
        [242.0 / 255.0, 193.0 / 255.0, 78.0 / 255.0, 0.7]
    };
    g.stroke_dashed(&[from, to], 1.5, 4.0, 5.0, route);
    if !on {
        return;
    }
    g.fill_circle((x, y), 10.0, [5.0 / 255.0, 8.0 / 255.0, 14.0 / 255.0, 0.6]);
    let hull = rotated(&[(0.0, -8.0), (4.5, -1.0), (4.5, 7.0), (-4.5, 7.0), (-4.5, -1.0)], (x, y), f.yaw, 1.0);
    g.fill_poly(&hull, hex(if f.sunk { 0x8c8c98 } else { 0xf2c14e }, 1.0));
    g.stroke_ring(&hull, 1.5, hex(INK, 1.0));
    if f.sunk {
        g.stroke(&[(x - 7.0, y - 7.0), (x + 7.0, y + 7.0)], 2.0, hex(0xd06050, 1.0));
        g.stroke(&[(x + 7.0, y - 7.0), (x - 7.0, y + 7.0)], 2.0, hex(0xd06050, 1.0));
    }
}

/// `paintKey`: a key's mark about `(x, y)`.
pub fn paint_key(g: &mut Canvas, what: &str, x: f64, y: f64) {
    match what {
        "vault" => paint_vault(g, x, y, 3.0),
        "storm" => paint_storm(g, x, y, 7.0),
        "fleet" => {
            let f = Fleet { yaw: std::f64::consts::FRAC_PI_2, ..Fleet::default() };
            paint_fleet(g, &f, x, y, (x - 8.0, y), (x + 8.0, y), true)
        }
        "peace" => paint_peace(g, x, y, 7.0, f64::NAN),
        "ship" => paint_ship(g, x, y, std::f64::consts::FRAC_PI_4, 0.55),
        "haunt" | "sunk" => paint_haunt(g, x, y, 6.0, what == "haunt"),
        _ => paint_mark(g, what, x, y, if what == "port" { 4.5 } else { 4.0 }),
    }
}

/// `paintChart`'s marks, back to front: the void, the depths and the grid, the Veil and the bands' bounds, the
/// world's edge, the peace and the storm, the haunts, the isles' lands, the bearing, the marks, the vaults, the
/// fleet, the ship, the ring on the isle named. The words are lettered over it by the window (and the plates under
/// them are painted here, last).
pub fn paint_chart(g: &mut Canvas, m: &ChartModel) {
    let (w, h) = (g.width as f64, g.height as f64);
    let [bx0, by0, _, by1] = m.edge;
    let sea = [bx0.max(0.0), by0.max(0.0), w, h.min(by1)];
    g.clear(hex(VOID_TONE, 1.0));
    let edged = sea[0] > 0.0 || sea[1] > 0.0 || sea[3] < h;
    if edged {
        hatch(g, [0.0, 0.0, w, h], [120.0 / 255.0, 140.0 / 255.0, 170.0 / 255.0, 0.12], 10.0);
    }
    let clip = |x0: f64, x1: f64| (x0.max(sea[0]), x1.min(sea[2]));
    let (sx0, sx1) = clip(0.0, w);
    g.fill_rect(sx0, sea[1], sx1 - sx0, sea[3] - sea[1], hex(depth_tone("shallows"), 1.0));
    for (id, x0, x1) in &m.depths {
        let (a, b) = clip(*x0, *x1);
        if b > a {
            g.fill_rect(a, sea[1], b - a, sea[3] - sea[1], hex(depth_tone(id), 1.0));
        }
    }
    let grid = [160.0 / 255.0, 195.0 / 255.0, 235.0 / 255.0, 0.09];
    for x in &m.grid.0 {
        let x = x.round() + 0.5;
        if x >= sea[0] {
            g.stroke(&[(x, sea[1]), (x, sea[3])], 1.0, grid);
        }
    }
    for y in &m.grid.1 {
        let y = y.round() + 0.5;
        g.stroke(&[(sea[0], y), (sea[2], y)], 1.0, grid);
    }
    if let Some(veil) = m.veil {
        // the JS's gradient from 0.16 to 0.42, in bands
        let steps = 12;
        let span = (w - veil).max(1.0);
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let x = veil + span * t;
            let c = [(170.0 + 35.0 * t) / 255.0, (140.0 + 45.0 * t) / 255.0, 1.0, 0.16 + 0.26 * t];
            g.fill_rect(x.max(sea[0]), sea[1], span / steps as f64, sea[3] - sea[1], c);
        }
        let vx = veil.round();
        g.stroke(&[(vx, sea[1]), (vx, sea[3])], 2.0, [215.0 / 255.0, 200.0 / 255.0, 1.0, 0.75]);
    }
    for (x, _, line) in &m.bands {
        if *line && *x >= sea[0] {
            let x = x.round() + 0.5;
            g.stroke_dashed(
                &[(x, sea[1]), (x, sea[3])],
                1.0,
                6.0,
                5.0,
                [170.0 / 255.0, 205.0 / 255.0, 240.0 / 255.0, 0.4],
            );
        }
    }
    if edged {
        let edge = [170.0 / 255.0, 195.0 / 255.0, 230.0 / 255.0, 0.55];
        if sea[0] > 0.0 {
            g.stroke(&[(sea[0], sea[1]), (sea[0], sea[3])], 1.5, edge);
        }
        if sea[1] > 0.0 {
            g.stroke(&[(sea[0], sea[1]), (w, sea[1])], 1.5, edge);
        }
        if sea[3] < h {
            g.stroke(&[(sea[0], sea[3]), (w, sea[3])], 1.5, edge);
        }
    }
    if let Some((x, y, r, vx, _)) = m.peace {
        paint_peace(g, x, y, r, vx);
    }
    if let Some((x, y, r, _)) = m.storm {
        paint_storm(g, x, y, r);
    }
    for t in &m.haunts {
        paint_haunt(g, t.x, t.y, t.r, t.sails);
    }
    for i in &m.isles {
        if i.land < i.icon * 1.6 {
            continue;
        }
        let c = kind_colour(&i.kind);
        g.fill_circle((i.x, i.y), i.land, tint(c, 0.16));
        g.stroke_circle((i.x, i.y), i.land, 1.0, tint(c, 0.55));
    }
    let s = &m.ship;
    if let Some(p) = &m.pick {
        g.stroke_dashed(&[(s.x, s.y), (p.x, p.y)], 1.5, 3.0, 4.0, [243.0 / 255.0, 207.0 / 255.0, 134.0 / 255.0, 0.8]);
    }
    for i in &m.isles {
        paint_mark(g, &i.kind, i.x, i.y, i.icon);
        if i.home {
            g.stroke_circle((i.x, i.y), i.icon + 3.5, 1.5, hex(kind_colour("port"), 1.0));
        }
    }
    for (_, x, y, icon, _) in &m.vaults {
        paint_vault(g, *x, *y, *icon);
    }
    if let Some((f, x, y, _, from, to, on)) = &m.fleet {
        paint_fleet(g, f, *x, *y, *from, *to, *on);
    }
    if s.on {
        paint_ship(g, s.x, s.y, s.yaw, 1.0);
    }
    if let Some(p) = &m.pick {
        g.stroke_circle((p.x, p.y), p.r + 5.0, 4.0, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.8]);
        g.stroke_circle((p.x, p.y), p.r + 5.0, 2.0, [1.0; 4]);
    }
    // the plates under the words
    for t in &m.haunts {
        if let (true, Some(b)) = (t.inside, t.boxed) {
            plate(
                g,
                b,
                if t.sails {
                    [232.0 / 255.0, 96.0 / 255.0, 74.0 / 255.0, 0.7]
                } else {
                    [175.0 / 255.0, 175.0 / 255.0, 195.0 / 255.0, 0.45]
                },
            );
        }
    }
    if let (false, Some((ex, ey, ea)), Some((_, _, _, b))) = (s.on, s.edge, &s.label) {
        let arrow = rotated(&[(14.0, 0.0), (-6.0, -9.0), (-2.0, 0.0), (-6.0, 9.0)], (ex, ey), ea, 1.0);
        g.fill_poly(&arrow, hex(0xf3cf86, 1.0));
        g.stroke_ring(&arrow, 1.5, hex(INK, 1.0));
        plate(g, *b, [243.0 / 255.0, 207.0 / 255.0, 134.0 / 255.0, 0.75]);
    }
    if let Some(p) = &m.pick {
        plate(g, p.boxed, [243.0 / 255.0, 207.0 / 255.0, 134.0 / 255.0, 0.75]);
    }
}

/// A plate under words: the naval sheet's ground with a hairline edge.
fn plate(g: &mut Canvas, b: Box4, edge: Rgba) {
    g.fill_rect(b[0], b[1], b[2] - b[0], b[3] - b[1], [5.0 / 255.0, 8.0 / 255.0, 14.0 / 255.0, 0.78]);
    let (x0, y0, x1, y1) = (b[0].round() + 0.5, b[1].round() + 0.5, b[2].round() - 0.5, b[3].round() - 0.5);
    g.stroke(&rect_ring(x0, y0, x1, y1), 1.0, edge);
}

/// `paintRuler`: the depth ruler, each water's own tone and its words centred in it.
pub fn paint_ruler(g: &mut Canvas, m: &ChartModel) {
    let (w, h) = (g.width as f64, g.height as f64);
    g.clear(hex(VOID_TONE, 1.0));
    for seg in &m.ruler {
        let tone = match seg.id {
            "edge" => VOID_TONE,
            "veil" => 0x3b3266,
            id => depth_tone(id),
        };
        g.fill_rect(seg.x0, 0.0, seg.x1 - seg.x0, h, hex(tone, 1.0));
        g.stroke(
            &[(seg.x0.round() + 0.5, 0.0), (seg.x0.round() + 0.5, h)],
            1.0,
            [170.0 / 255.0, 205.0 / 255.0, 240.0 / 255.0, 0.4],
        );
    }
    g.stroke(&[(0.0, h - 0.5), (w, h - 0.5)], 1.0, [170.0 / 255.0, 205.0 / 255.0, 240.0 / 255.0, 0.4]);
}

// ── the window ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// What the chart asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartRequest {
    Close,
    /// ETHER-OW: through the Overworld door.
    Overworld,
}

/// The window's regions on DFU's 320x200 screen.
pub const TITLE_BAR: [f64; 4] = [0.0, 0.0, 320.0, 20.0];
pub const RULER: [f64; 4] = [4.0, 21.0, 312.0, 8.0];
pub const CHART: [f64; 4] = [4.0, 30.0, 312.0, 134.0];
pub const FOOT: [f64; 4] = [0.0, 165.0, 320.0, 35.0];
/// The tools at the foot's right: -, +, Ship, Overworld; the title bar's Close.
pub const TOOLS: [[f64; 4]; 4] =
    [[200.0, 188.0, 14.0, 10.0], [216.0, 188.0, 14.0, 10.0], [232.0, 188.0, 26.0, 10.0], [260.0, 188.0, 56.0, 10.0]];
pub const CLOSE: [f64; 4] = [290.0, 3.0, 26.0, 10.0];

/// The chart window: its view, the isle named, the wheel's gathered travel and a drag.
#[derive(Debug, Clone, PartialEq)]
pub struct EtherChartWindow {
    pub view: ChartView,
    pub pick: Option<String>,
    /// The note under the title: the isle pointed at.
    pub note: String,
    wheel: f64,
    drag: Option<(Pt, ChartView, bool)>,
    tex: Option<(TexId, TexId)>,
}

/// The font scale the chart letters at, for metrics `m`.
fn chart_fs(m: Metrics) -> f64 {
    (m.s * 0.67).round().max(1.0)
}

impl EtherChartWindow {
    /// Opens over the ship, at CHART_ZOOM_DEFAULT.
    pub fn new(word: &ChartWord) -> EtherChartWindow {
        EtherChartWindow {
            view: clamp_chart_view(ChartView { cx: word.px + 0.5, cy: word.py + 0.5, zoom: CHART_ZOOM_DEFAULT }),
            pick: None,
            note: String::new(),
            wheel: 0.0,
            drag: None,
            tex: None,
        }
    }

    fn chart_px(m: Metrics) -> (f64, f64, f64, f64) {
        (m.ox + CHART[0] * m.s, m.oy + CHART[1] * m.s, CHART[2] * m.s, CHART[3] * m.s)
    }

    /// The model for the window `width` x `height` (canvas pixels are window pixels).
    pub fn model(&self, word: &ChartWord, font: &Font, width: f64, height: f64) -> ChartModel {
        let m = native_metrics(width, height);
        let (_, _, w, h) = Self::chart_px(m);
        let fs = chart_fs(m);
        let measure = |t: &str, small: bool| text_w(font, t, if small { (fs - 1.0).max(1.0) } else { fs });
        chart_model(word, self.view, w, h, Some(&measure), self.pick.as_deref())
    }

    /// Paints the chart and the ruler, uploads them, and draws the window with its words.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn EtherChartState,
        font: &Font,
        width: f64,
        height: f64,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) -> ChartModel {
        let word = s.word();
        let m = native_metrics(width, height);
        let model = self.model(&word, font, width, height);
        let (cx, cy, cw, ch) = Self::chart_px(m);
        let mut g = Canvas::new(cw.round() as u32, ch.round() as u32);
        paint_chart(&mut g, &model);
        let mut r = Canvas::new(cw.round() as u32, (RULER[3] * m.s).round() as u32);
        paint_ruler(&mut r, &model);
        let (chart, ruler) = (upload(&g.image()), upload(&r.image()));
        self.tex = Some((chart, ruler));
        draw_backdrop(out, width, height, [0.0, 0.0, 0.0, 0.5]);
        draw_rect(out, m, 0.0, 0.0, 320.0, 200.0, PANEL_BG);
        draw_rect(out, m, TITLE_BAR[0], TITLE_BAR[1], TITLE_BAR[2], TITLE_BAR[3], BAR_BG);
        let fs = chart_fs(m);
        let small = (fs - 1.0).max(1.0);
        let bone = hex(0xefe8d6, 1.0);
        let dim = hex(0xb3a684, 1.0);
        outlined(out, font, &model.title.to_uppercase(), m.ox + 4.0 * m.s, m.oy + 2.0 * m.s, fs, bone);
        outlined(out, font, &model.sub, m.ox + 4.0 * m.s, m.oy + 9.0 * m.s, small, dim);
        if !self.note.is_empty() {
            outlined(out, font, &self.note, m.ox + 4.0 * m.s, m.oy + 14.5 * m.s, small, hex(0xf3cf86, 1.0));
        }
        tool(out, font, m, CLOSE, "Close", true);
        draw_art(out, Art { tex: ruler, w: r.width as f64, h: r.height as f64 }, m, RULER);
        for seg in &model.ruler {
            if let Some(words) = seg.words {
                let tw = text_w(font, words, small);
                let x = cx + (seg.x0 + seg.x1) / 2.0 - tw / 2.0;
                outlined(out, font, words, x, m.oy + (RULER[1] + 1.5) * m.s, small, hex(0xc8d8ec, 1.0));
            }
        }
        draw_art(out, Art { tex: chart, w: g.width as f64, h: g.height as f64 }, m, CHART);
        // every word, last: the haunts', the vaults', the peace's, the storm's, the fleet's, the isles', the ship's, the card
        let lh = font.fnt.fixed_height as f64;
        let at = |x: f64, y: f64| (cx + x, cy + y);
        let word_at = |out: &mut Quads, t: &str, x: f64, y: f64, k: f64, c: Rgba, centre: bool| {
            let tw = text_w(font, t, k);
            let (wx, wy) = at(if centre { x - tw / 2.0 } else { x }, y - lh * k / 2.0);
            // the canvas clipped its words; a quad cannot be cut, so a word past the chart's edge is left out
            if wx < cx || wy < cy || wx + tw > cx + g.width as f64 || wy + lh * k > cy + g.height as f64 {
                return;
            }
            outlined(out, font, t, wx, wy, k, c);
        };
        for t in &model.haunts {
            let (Some((x, y)), Some(_)) = (t.at, t.boxed) else { continue };
            let ink = if t.sails { hex(0xffab98, 1.0) } else { hex(0xc4c4d0, 1.0) };
            if !t.inside {
                word_at(out, &t.name, x, y, fs, ink, true);
                continue;
            }
            word_at(out, &t.name, x, y + 6.0, fs, ink, false);
            word_at(
                out,
                &t.sub,
                x,
                y + 20.0,
                small,
                if t.sails { hex(0xe0a194, 1.0) } else { hex(0x9c9cab, 1.0) },
                false,
            );
        }
        for (v, x, y, _, named) in &model.vaults {
            if *named {
                word_at(out, &cap_first(&v.name), *x, y + 16.0, small, hex(0xf0b4a6, 1.0), true);
            }
        }
        if let Some((x, y, r, _, true)) = model.peace {
            word_at(out, "VEILHAVEN'S PEACE", x, y - r + 12.0, small, peace_line(), true);
        }
        if let Some((x, y, r, true)) = model.storm {
            word_at(out, "AETHER STORM", x, y - r + 12.0, small, storm_line(), true);
        }
        if let Some((f, x, y, name, _, _, true)) = &model.fleet {
            word_at(out, name, *x, y + 20.0, small, if f.sunk { hex(0xb8b8c4, 1.0) } else { hex(0xf2c14e, 1.0) }, true);
        }
        for i in &model.isles {
            if let (true, Some(b)) = (i.label, i.boxed) {
                let ink = if i.kind == "port" { hex(0xf6e2b0, 1.0) } else { hex(0xe2dccf, 1.0) };
                word_at(out, &cap_first(&i.name), b[0], (b[1] + b[3]) / 2.0, fs, ink, false);
            }
        }
        if let (false, Some((x, y, words, _))) = (model.ship.on, &model.ship.label) {
            word_at(out, words, *x, *y, small, hex(0xf3cf86, 1.0), false);
        }
        if let Some(p) = &model.pick {
            let [x0, y0, _, _] = p.boxed;
            word_at(out, &p.title, x0 + 8.0, y0 + 11.0, fs, hex(0xf6e2b0, 1.0), false);
            word_at(out, &p.words, x0 + 8.0, y0 + 26.0, small, hex(0xd8cfae, 1.0), false);
        }
        // the foot: the hint, the key and the scale, the tools
        draw_rect(out, m, FOOT[0], FOOT[1], FOOT[2], FOOT[3], BAR_BG);
        let hint_rows = dfo_ui::text::wrap_text(&font.fnt, CHART_HINT, 312.0 * m.s / small);
        for (i, row) in hint_rows.iter().take(2).enumerate() {
            outlined(
                out,
                font,
                row,
                m.ox + 4.0 * m.s,
                m.oy + (FOOT[1] + 2.0) * m.s + i as f64 * (lh * small + 2.0),
                small,
                dim,
            );
        }
        let mut keys: Vec<(&str, &str)> = CHART_KEY.to_vec();
        if word.pvp {
            keys.push(CHART_PEACE_KEY);
        }
        if !word.vaults.is_empty() {
            keys.push(CHART_VAULT_KEY);
        }
        if word.storm.is_some() {
            keys.push(CHART_STORM_KEY);
        }
        if word.fleet.is_some() {
            keys.push(CHART_FLEET_KEY);
        }
        keys.push(("scale", ""));
        let key_y = m.oy + (FOOT[1] + 13.0) * m.s;
        let mut kx = m.ox + 4.0 * m.s;
        let right = m.ox + 196.0 * m.s;
        let mut ky = key_y;
        let mark = (9.0 * m.s).round();
        for (what, words) in keys {
            let (words, bar) = if what == "scale" {
                let (_, px, w) = &model.scale;
                (w.clone(), *px)
            } else {
                (words.to_string(), 0.0)
            };
            let item = if bar > 0.0 { bar } else { mark } + 4.0 + text_w(font, &words, small) + 10.0;
            if kx + item > right {
                kx = m.ox + 4.0 * m.s;
                ky += mark + 2.0;
            }
            if bar > 0.0 {
                dfo_ui::native::draw_rect(
                    out,
                    Metrics { s: 1.0, ox: 0.0, oy: 0.0 },
                    kx,
                    ky + mark / 2.0 - 1.0,
                    bar,
                    3.0,
                    hex(0xf3cf86, 1.0),
                );
                kx += bar + 4.0;
            } else {
                let mut c = Canvas::new(mark as u32, mark as u32);
                c.clear(hex(0x29200f, 1.0));
                let k = mark / 18.0;
                let mut big = Canvas::new(18, 18);
                big.clear(hex(0x29200f, 1.0));
                paint_key(&mut big, what, 9.0, 9.0);
                if k >= 1.0 {
                    c = big;
                }
                let tex = upload(&c.image());
                draw_art(
                    out,
                    Art { tex, w: c.width as f64, h: c.height as f64 },
                    Metrics { s: 1.0, ox: 0.0, oy: 0.0 },
                    [kx, ky, mark, mark],
                );
                kx += mark + 4.0;
            }
            kx += outlined(out, font, &words, kx, ky + (mark - lh * small) / 2.0, small, dim) + 10.0;
        }
        let v = self.view;
        tool(out, font, m, TOOLS[0], "-", v.zoom > 0);
        tool(out, font, m, TOOLS[1], "+", v.zoom < CHART_ZOOMS.len() - 1);
        tool(out, font, m, TOOLS[2], "Ship", true);
        if s.overworld_shown() {
            tool(out, font, m, TOOLS[3], OVERWORLD_BUTTON, true);
        }
        model
    }

    /// The window's centre point of the chart in canvas pixels, and its size.
    fn size(width: f64, height: f64) -> (f64, f64, Metrics) {
        let m = native_metrics(width, height);
        let (_, _, w, h) = Self::chart_px(m);
        (w, h, m)
    }

    fn find_ship(&mut self, word: &ChartWord) {
        self.view = clamp_chart_view(ChartView { cx: word.px + 0.5, cy: word.py + 0.5, zoom: self.view.zoom });
    }

    /// A key, by its code: the back key or the map keys close, O the Overworld, the arrows pan, + and - zoom, C finds
    /// the ship. `map_key` says the code is bound to TravelMap or AutoMap.
    pub fn key(
        &mut self,
        s: &dyn EtherChartState,
        code: &str,
        map_key: bool,
        width: f64,
        height: f64,
    ) -> Option<ChartRequest> {
        if code == "Escape" || map_key {
            return Some(ChartRequest::Close);
        }
        if code == "KeyO" && s.overworld_shown() {
            return Some(ChartRequest::Overworld);
        }
        let (w, h, _) = Self::size(width, height);
        let k = CHART_ZOOMS[self.view.zoom];
        let pan = match code {
            "ArrowLeft" => Some((-1.0, 0.0)),
            "ArrowRight" => Some((1.0, 0.0)),
            "ArrowUp" => Some((0.0, -1.0)),
            "ArrowDown" => Some((0.0, 1.0)),
            _ => None,
        };
        if let Some((dx, dy)) = pan {
            let v = self.view;
            self.view = clamp_chart_view(ChartView { cx: v.cx + dx * PAN_STEP / k, cy: v.cy + dy * PAN_STEP / k, ..v });
        } else if code == "Equal" || code == "NumpadAdd" {
            self.view = chart_zoom_at(self.view, 1, w / 2.0, h / 2.0, w, h);
        } else if code == "Minus" || code == "NumpadSubtract" {
            self.view = chart_zoom_at(self.view, -1, w / 2.0, h / 2.0, w, h);
        } else if code == "KeyC" {
            self.find_ship(&s.word());
        }
        None
    }

    /// The press ended without a release (the pointer left the window or lost its capture): drop the drag.
    pub fn cancel(&mut self) {
        self.drag = None;
    }

    /// The wheel's travel in pixels (the caller makes a line notch 40), gathered a step each CHART_WHEEL_STEP, zooming about
    /// the pointer.
    pub fn wheel(&mut self, delta_y: f64, px: f64, py: f64, width: f64, height: f64) {
        self.wheel += delta_y;
        if self.wheel.abs() < CHART_WHEEL_STEP {
            return;
        }
        let dir = -(self.wheel.signum() as i32);
        self.wheel = 0.0;
        let (w, h, m) = Self::size(width, height);
        let (x, y) = (px - (m.ox + CHART[0] * m.s), py - (m.oy + CHART[1] * m.s));
        self.view = chart_zoom_at(self.view, dir, x, y, w, h);
    }

    /// The isle under a canvas point: the nearest drawn within its reach and a little.
    pub fn isle_under(model: &ChartModel, sx: f64, sy: f64) -> Option<String> {
        let mut best: Option<(&IsleOn, f64)> = None;
        for i in &model.isles {
            let d = (i.x - sx).hypot(i.y - sy);
            if d <= i.r + 6.0 && best.is_none_or(|b| d < b.1) {
                best = Some((i, d));
            }
        }
        best.map(|b| b.0.key.clone())
    }

    fn name_under(&mut self, word: &ChartWord, model: &ChartModel, sx: f64, sy: f64) {
        let key = Self::isle_under(model, sx, sy);
        let isle = key.as_ref().and_then(|k| word.charted.iter().find(|i| i.key == *k));
        self.note = isle.map(|i| isle_words(i, (word.px + 0.5, word.py + 0.5))).unwrap_or_default();
        self.pick = key;
    }

    /// The pointer pressed at window `(px, py)`: the tools, or a drag begun on the chart.
    pub fn press(
        &mut self,
        s: &dyn EtherChartState,
        px: f64,
        py: f64,
        width: f64,
        height: f64,
    ) -> Option<ChartRequest> {
        let (w, h, m) = Self::size(width, height);
        let (vx, vy) = ((px - m.ox) / m.s, (py - m.oy) / m.s);
        if in_rect(CLOSE, vx, vy) {
            return Some(ChartRequest::Close);
        }
        if in_rect(TOOLS[0], vx, vy) {
            self.view = chart_zoom_at(self.view, -1, w / 2.0, h / 2.0, w, h);
        } else if in_rect(TOOLS[1], vx, vy) {
            self.view = chart_zoom_at(self.view, 1, w / 2.0, h / 2.0, w, h);
        } else if in_rect(TOOLS[2], vx, vy) {
            self.find_ship(&s.word());
        } else if in_rect(TOOLS[3], vx, vy) && s.overworld_shown() {
            return Some(ChartRequest::Overworld);
        } else if in_rect(CHART, vx, vy) {
            self.drag = Some(((px, py), self.view, false));
        } else if !in_rect([0.0, 0.0, 320.0, 200.0], vx, vy) {
            // a tap on the scrim
            return Some(ChartRequest::Close);
        }
        None
    }

    /// The pointer moved: a drag pans; without one the isle under it is named.
    pub fn moved(&mut self, s: &dyn EtherChartState, font: &Font, px: f64, py: f64, width: f64, height: f64) {
        let (_, _, m) = Self::size(width, height);
        if let Some((at, view, moved)) = self.drag {
            let moved = moved || (px - at.0).hypot(py - at.1) > CHART_TAP_PX;
            let k = CHART_ZOOMS[view.zoom];
            if moved {
                self.view = clamp_chart_view(ChartView {
                    cx: view.cx - (px - at.0) / k,
                    cy: view.cy - (py - at.1) / k,
                    zoom: view.zoom,
                });
            }
            self.drag = Some((at, view, moved));
            return;
        }
        let word = s.word();
        let model = self.model(&word, font, width, height);
        self.name_under(&word, &model, px - (m.ox + CHART[0] * m.s), py - (m.oy + CHART[1] * m.s));
    }

    /// The pointer let go: a press that never moved is a tap that names the isle under it.
    pub fn release(&mut self, s: &dyn EtherChartState, font: &Font, px: f64, py: f64, width: f64, height: f64) {
        let Some((_, _, moved)) = self.drag.take() else { return };
        if !moved {
            let (_, _, m) = Self::size(width, height);
            let word = s.word();
            let model = self.model(&word, font, width, height);
            self.name_under(&word, &model, px - (m.ox + CHART[0] * m.s), py - (m.oy + CHART[1] * m.s));
        }
    }
}

fn tool(out: &mut Quads, font: &Font, m: Metrics, r: [f64; 4], label: &str, enabled: bool) {
    draw_rect(out, m, r[0], r[1], r[2], r[3], if enabled { [0.22, 0.16, 0.09, 1.0] } else { [0.12, 0.10, 0.08, 1.0] });
    let fs = chart_fs(m);
    let tw = text_w(font, label, fs);
    let lh = font.fnt.fixed_height as f64 * fs;
    let c = if enabled { TITLE_COLOR } else { hex(0x7a705a, 1.0) };
    outlined(
        out,
        font,
        label,
        m.ox + (r[0] + r[2] / 2.0) * m.s - tw / 2.0,
        m.oy + (r[1] + r[3] / 2.0) * m.s - lh / 2.0,
        fs,
        c,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_zoom_about_their_point() {
        let v = ChartView { cx: 4000.0, cy: -5000.0, zoom: 2 };
        let z = chart_zoom_at(v, 1, 100.0, 50.0, 400.0, 300.0);
        let before = to_chart(v, 100.0, 50.0, 400.0, 300.0);
        let after = to_chart(z, 100.0, 50.0, 400.0, 300.0);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
        assert_eq!(chart_zoom_at(ChartView { zoom: 4, ..v }, 1, 0.0, 0.0, 10.0, 10.0).zoom, 4);
        assert_eq!(compass_point(-3.0, -1.0), Some("west-north-west"));
        assert_eq!(compass_point(0.0, 0.0), None);
        assert_eq!(scale_bar(0).2, "20 leagues");
    }
}
