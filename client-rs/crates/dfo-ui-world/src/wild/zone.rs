//! The open PvP zone's own map, ported from `src/ui/wild/wildZoneMap.js`: the zone washed by ring (its four tiers),
//! the rings' dashed lines, the dark wash outside it, the places named by zoom, and the legend with the zone's laws.
//!
//! The zone itself (its cells, depths and contour chains) is the world's (`src/systems/wild/wildZone.js`): the caller
//! hands a [`WildMask`] and the raw chains in. The rings' names and loot words are the caller's too ([`ZoneWords`]).
//! Departure: the tiers are washed cell by cell where the JS fills the smoothed contours; the
//! smoothed contours are still drawn as the rings' lines.

use dfo_ui::page::{Cell, PageHit, PageView, Row, Tone};

use crate::canvas::{Canvas, Rgba};
use crate::town::SheetView;

/// WILD_RINGS: the zone's four rings, the outer quarter (1) to the heart (4).
pub const WILD_RINGS: u8 = 4;
pub const WILD_NAME: &str = "Cyrodiil";
pub const RING_RES: usize = 6;
pub const RING_NUMERALS: [&str; 4] = ["I", "II", "III", "IV"];
pub const ZONE_LEGEND_W: f64 = 300.0;
pub const ZONE_NAMES_TOWNS: f64 = 1.5;
pub const ZONE_NAMES_ALL: f64 = 2.2;

/// `RING_INK`: each ring's fill, its alpha, its line and its tag colour.
pub struct RingInk {
    pub fill: [f64; 3],
    pub alpha: f64,
    pub line: Rgba,
    pub tag: u32,
}

pub const RING_INK: [RingInk; 4] = [
    RingInk {
        fill: [190.0, 164.0, 96.0],
        alpha: 0.3,
        line: [104.0 / 255.0, 80.0 / 255.0, 36.0 / 255.0, 0.9],
        tag: 0x7a5c24,
    },
    RingInk {
        fill: [206.0, 134.0, 64.0],
        alpha: 0.32,
        line: [122.0 / 255.0, 64.0 / 255.0, 28.0 / 255.0, 0.92],
        tag: 0x8a4a1e,
    },
    RingInk {
        fill: [170.0, 74.0, 54.0],
        alpha: 0.36,
        line: [98.0 / 255.0, 34.0 / 255.0, 26.0 / 255.0, 0.95],
        tag: 0x7a2a1e,
    },
    RingInk {
        fill: [96.0, 30.0, 52.0],
        alpha: 0.46,
        line: [48.0 / 255.0, 12.0 / 255.0, 26.0 / 255.0, 0.98],
        tag: 0x4a1426,
    },
];

/// `ZONE_WASH`: the world outside the zone, darkened.
pub const ZONE_WASH: Rgba = [18.0 / 255.0, 13.0 / 255.0, 10.0 / 255.0, 0.4];

/// `TIER_WASH`: each ring's tone on the zone map and its shade.
pub const TIER_WASH: [([f64; 3], [f64; 3]); 4] = [
    ([250.0, 238.0, 200.0], [214.0, 188.0, 122.0]),
    ([250.0, 212.0, 156.0], [214.0, 150.0, 84.0]),
    ([242.0, 172.0, 156.0], [196.0, 104.0, 92.0]),
    ([204.0, 160.0, 214.0], [140.0, 88.0, 150.0]),
];
const WASH_PAPER: [f64; 3] = [238.0, 222.0, 190.0];

/// `ZONE_RULES`: the zone's laws, in the legend.
pub const ZONE_RULES: [&str; 5] = [
    "Other players can attack you. Only your party and guild are shown on your maps here.",
    "Foes are four times as strong, elites and champions included.",
    "Two Greater Giants roam every reach, each shown on the map.",
    "If another player kills you, nothing drops. They may take one uninsured worn piece, or gold. Insured gear is kept, but never a villain's.",
    "Travel here is slower: at most 20x in the wilds, 40x on the roads.",
];
/// ZONE_SAFE_TEXT.rule: the settlements' peace, beside the first law.
pub const ZONE_SAFE_RULE: &str = "Cities, towns and villages are safe zones: no player can attack another in their streets. A villain is never safe, and you can attack one from the streets.";
pub const ZONE_TRAVEL: &str =
    "No fast travel and no carriage reaches Cyrodiil or runs inside it: walk or ride, on the Overworld map.";
pub const ZONE_OFFLINE: &str = "You are offline, so no other player can reach you here. The zone's laws - stronger foes, more loot, what a player's kill takes - hold only online.";

/// The zone's cells (src/systems/wild/wildZone.js's mask): `cell` world pixels a side, the grid's origin on the world, each cell's
/// depth into the zone (0 outside) and the deepest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WildMask {
    pub ox: f64,
    pub oy: f64,
    pub cell: f64,
    pub width: usize,
    pub height: usize,
    /// `(x0, y0, x1, y1)` inclusive, cells; `None` for no zone.
    pub bounds: Option<(usize, usize, usize, usize)>,
    pub inside: Vec<u8>,
    pub depth: Vec<f64>,
    pub max_depth: f64,
}

impl WildMask {
    /// `maskWorld`: a cell's corner on the world.
    pub fn world(&self, cx: f64, cy: f64) -> (f64, f64) {
        (self.ox + cx * self.cell, self.oy + cy * self.cell)
    }

    /// `maskWorldBox`: the zone's box on the world, inclusive.
    pub fn world_box(&self) -> Option<(f64, f64, f64, f64)> {
        let (x0, y0, x1, y1) = self.bounds?;
        let (wx, wy) = self.world(x0 as f64, y0 as f64);
        Some((wx, wy, wx + (x1 - x0 + 1) as f64 * self.cell - 1.0, wy + (y1 - y0 + 1) as f64 * self.cell - 1.0))
    }

    pub fn is_in(&self, cx: i64, cy: i64) -> bool {
        cx >= 0
            && cy >= 0
            && (cx as usize) < self.width
            && (cy as usize) < self.height
            && self.inside[cy as usize * self.width + cx as usize] == 1
    }

    /// `ringOfCell`: 1..4 by depth, 0 outside.
    pub fn ring_of_cell(&self, cx: i64, cy: i64) -> u8 {
        if cx < 0 || cy < 0 || cx as usize >= self.width || cy as usize >= self.height || self.max_depth <= 0.0 {
            return 0;
        }
        let d = self.depth[cy as usize * self.width + cx as usize];
        if d == 0.0 {
            return 0;
        }
        (d / self.max_depth * WILD_RINGS as f64).ceil().clamp(1.0, WILD_RINGS as f64) as u8
    }

    /// The ring under a world pixel.
    pub fn ring_at_world(&self, x: f64, y: f64) -> u8 {
        let c = self.cell.max(1e-9);
        self.ring_of_cell(((x - self.ox) / c).floor() as i64, ((y - self.oy) / c).floor() as i64)
    }
}

/// A chain point, world pixels.
pub type Chain = Vec<(f64, f64)>;

/// `grain`: the paper's tooth, 0..1.
pub fn grain(x: i64, y: i64) -> f64 {
    let mut h = ((x as i32).wrapping_mul(73856093)) ^ ((y as i32).wrapping_mul(19349663));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4294967295.0
}

/// `inkRes`: a coarse mask's ink at half the resolution.
pub fn ink_res(mask: &WildMask, res: usize) -> usize {
    if mask.cell > 1.0 {
        ((res as f64 / 2.0).round() as usize).max(1)
    } else {
        res
    }
}

/// An RGBA picture, its width and height, and its world corner.
pub type Pixels = (Vec<u8>, usize, usize, (f64, f64));

/// `ringPixels`: the rings' tones as RGBA, `res` pixels a cell, with the paper's grain. Answers the picture and its
/// world corner.
pub fn ring_pixels(mask: &WildMask, res: usize) -> Option<Pixels> {
    let (x0, y0, x1, y1) = mask.bounds?;
    let (mw, mh) = (x1 - x0 + 1, y1 - y0 + 1);
    let (w, h) = (mw * res, mh * res);
    let mut data = vec![0u8; w * h * 4];
    let clamp8 = |v: f64| v.clamp(0.0, 255.0).round_ties_even() as u8;
    for my in 0..mh {
        for mx in 0..mw {
            let ring = mask.ring_of_cell((x0 + mx) as i64, (y0 + my) as i64);
            if ring == 0 {
                continue;
            }
            let ink = &RING_INK[ring as usize - 1];
            for sy in 0..res {
                for sx in 0..res {
                    let (px, py) = (mx * res + sx, my * res + sy);
                    let g = grain(px as i64, py as i64) - 0.5;
                    let o = (py * w + px) * 4;
                    // Uint8ClampedArray clamps, then rounds half to even
                    data[o] = clamp8(ink.fill[0] + g * 18.0);
                    data[o + 1] = clamp8(ink.fill[1] + g * 14.0);
                    data[o + 2] = clamp8(ink.fill[2] + g * 10.0);
                    data[o + 3] = clamp8(255.0 * (ink.alpha + g * 0.08).clamp(0.0, 1.0));
                }
            }
        }
    }
    Some((data, w, h, mask.world(x0 as f64, y0 as f64)))
}

fn same(a: (f64, f64), b: (f64, f64)) -> bool {
    a.0 == b.0 && a.1 == b.1
}

/// `smoothChain`: Chaikin's corner cutting, `n` times, over a closed chain; closed again at the end.
pub fn smooth_chain(chain: &[(f64, f64)], n: usize) -> Chain {
    let mut pts: Chain = chain.to_vec();
    if pts.len() > 1 && same(pts[0], *pts.last().expect("non-empty")) {
        pts.pop();
    }
    let mut k = 0;
    while k < n && pts.len() > 2 {
        let mut out = Vec::with_capacity(pts.len() * 2);
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            out.push((a.0 * 0.75 + b.0 * 0.25, a.1 * 0.75 + b.1 * 0.25));
            out.push((a.0 * 0.25 + b.0 * 0.75, a.1 * 0.25 + b.1 * 0.75));
        }
        pts = out;
        k += 1;
    }
    if let Some(&p) = pts.first() {
        pts.push(p);
    }
    pts
}

/// `smoothContour`: densify to `step`, relax with Taubin's shrink-free smoothing (`relax` x3 passes), then cut
/// corners `cuts` times.
pub fn smooth_contour(chain: &[(f64, f64)], step: f64, relax: usize, cuts: usize) -> Chain {
    let mut pts: Chain = chain.to_vec();
    if pts.len() > 1 && same(pts[0], *pts.last().expect("non-empty")) {
        pts.pop();
    }
    if pts.len() < 4 {
        return smooth_chain(chain, 3);
    }
    let mut dense = Vec::new();
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let n = (((b.0 - a.0).hypot(b.1 - a.1) / step).round() as usize).max(1);
        for k in 0..n {
            dense.push((a.0 + (b.0 - a.0) * k as f64 / n as f64, a.1 + (b.1 - a.1) * k as f64 / n as f64));
        }
    }
    let mut pts = dense;
    let n = pts.len();
    let step2 = |pts: &mut Chain, k: f64| {
        let next: Chain = (0..n)
            .map(|i| {
                let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
                (b.0 + k * ((a.0 + c.0) / 2.0 - b.0), b.1 + k * ((a.1 + c.1) / 2.0 - b.1))
            })
            .collect();
        *pts = next;
    };
    for _ in 0..relax * 3 {
        step2(&mut pts, 0.6);
        step2(&mut pts, -0.63);
    }
    pts.push(pts[0]);
    smooth_chain(&pts, cuts)
}

/// The zone map's limits (`zoneMapLimits`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneLimits {
    pub map_w: f64,
    pub map_h: f64,
    pub paper_w: f64,
    pub paper_h: f64,
    /// `(x0, y0, x1, y1)`: how far a drag may go.
    pub pan: (f64, f64, f64, f64),
}

fn room(paper_w: f64, legend_w: f64) -> f64 {
    (paper_w * 0.5).max(paper_w - if paper_w > 720.0 { legend_w } else { 0.0 })
}

/// `zoneMapView`: the zone fitted beside the legend.
pub fn zone_map_view(mask: &WildMask, paper_w: f64, paper_h: f64, legend_w: f64) -> Option<SheetView> {
    let (x0, y0, x1, y1) = mask.world_box()?;
    let (bw, bh, pad) = (x1 - x0 + 1.0, y1 - y0 + 1.0, 3.0 * mask.cell);
    let room = room(paper_w, legend_w);
    let scale = (room / (bw + pad * 2.0)).min(paper_h / (bh + pad * 2.0));
    let (cx, cy) = (x0 + bw / 2.0, y0 + bh / 2.0);
    Some(SheetView { ox: cx - room / (2.0 * scale), oy: cy - paper_h / (2.0 * scale), scale })
}

/// `zoneMapLimits`.
pub fn zone_map_limits(mask: &WildMask, paper_w: f64, paper_h: f64, legend_w: f64) -> Option<ZoneLimits> {
    let (x0, y0, x1, y1) = mask.world_box()?;
    let pad = 6.0 * mask.cell;
    let room = room(paper_w, legend_w);
    Some(ZoneLimits {
        map_w: (x1 - x0 + 1.0 + pad * 2.0) * (paper_w / room),
        map_h: y1 - y0 + 1.0 + pad * 2.0,
        paper_w,
        paper_h,
        pan: (x0 - pad, y0 - pad, x1 + 1.0 + pad, y1 + 1.0 + pad),
    })
}

/// `tierSwatch`: a ring's legend swatch (its tone and shade multiplied onto the paper).
pub fn tier_swatch(r: u8) -> (Rgba, Rgba) {
    let t = &TIER_WASH[r.clamp(1, WILD_RINGS) as usize - 1];
    let mul = |c: [f64; 3]| [0, 1, 2].map(|i| (c[i] * WASH_PAPER[i] / 255.0).round() / 255.0);
    let (f, e) = (mul(t.0), mul(t.1));
    ([f[0], f[1], f[2], 1.0], [e[0], e[1], e[2], 1.0])
}

/// `zoneRules`: the laws online, or the one offline line.
pub fn zone_rules(laws: bool) -> Vec<&'static str> {
    if laws {
        let mut v = vec![ZONE_RULES[0], ZONE_SAFE_RULE];
        v.extend_from_slice(&ZONE_RULES[1..4]);
        v.push(ZONE_TRAVEL);
        v.extend_from_slice(&ZONE_RULES[4..]);
        v
    } else {
        vec![ZONE_OFFLINE]
    }
}

/// The rings' words: src/systems/wild/wildZone.js's names and loot lines, which are the game's.
pub trait ZoneWords {
    /// "The Borderlands" .. "The Heart".
    fn ring_name(&self, ring: u8) -> String;
    /// "+25% loot" ..
    fn ring_bonus(&self, ring: u8) -> String;
}

/// A place the zone map names.
#[derive(Debug, Clone, PartialEq)]
pub struct ZonePlace {
    pub x: f64,
    pub y: f64,
    pub name: String,
    /// "city", "village", "hamlet", "dungeon" ...
    pub kind: String,
}

/// A ring's anchor: where its plaque stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub ring: u8,
}

/// The zone's lines, as `zoneMapInk` keeps them: the rings 2..4's smoothed contours and the zone's edge.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ZoneInk {
    pub lines: [Vec<Chain>; 3],
    pub edge: Vec<Chain>,
    pub anchors: Vec<Anchor>,
}

impl ZoneInk {
    /// `zoneMapInk`: the raw contours smoothed at the grid's step. `edge_smoothed`: the edge is the bits outline
    /// (`wildOutline`), already smooth.
    pub fn new(
        mask: &WildMask,
        rings: [Vec<Chain>; 3],
        edge: Vec<Chain>,
        edge_smoothed: bool,
        anchors: Vec<Anchor>,
    ) -> ZoneInk {
        let step = 0.6 * mask.cell;
        let smooth = |cs: Vec<Chain>| cs.iter().map(|c| smooth_contour(c, step, 10, 1)).collect::<Vec<_>>();
        let [a, b, c] = rings;
        ZoneInk {
            lines: [smooth(a), smooth(b), smooth(c)],
            edge: if edge_smoothed { edge } else { smooth(edge) },
            anchors,
        }
    }
}

/// `paintZoneMapStatic`'s two parts: the tiers by ring under the rings' lines, and the dark wash outside the zone.
/// Returns where each named place's label goes (paper pixels, after the JS's overlap test), for the caller's text.
pub fn paint_zone_map(
    c: &mut Canvas,
    view: &SheetView,
    mask: &WildMask,
    ink: &ZoneInk,
    places: &[ZonePlace],
    zoom: f64,
    measure: &dyn Fn(&str, f64) -> f64,
) -> Vec<(ZonePlace, (f64, f64), f64)> {
    let tiers: [Rgba; 4] = std::array::from_fn(|i| tier_swatch(i as u8 + 1).0);
    // sampled straight off the mask: tone inside, the wash outside
    for y in 0..c.height {
        for x in 0..c.width {
            let (mx, my) = view.to_map(x as f64 + 0.5, y as f64 + 0.5);
            let r = mask.ring_at_world(mx, my);
            let col = if r == 0 { ZONE_WASH } else { tiers[r as usize - 1] };
            c.blend_px(x as usize, y as usize, col);
        }
    }
    for r in 2..=WILD_RINGS {
        let pen = (view.scale * 0.1).clamp(0.8, 1.5);
        let halo = (view.scale * 0.22).clamp(1.6, 3.0);
        for chain in &ink.lines[r as usize - 2] {
            let pts: Vec<(f64, f64)> = chain.iter().map(|p| view.to_paper(p.0, p.1)).collect();
            c.stroke(&pts, halo, [250.0 / 255.0, 242.0 / 255.0, 222.0 / 255.0, 0.55]);
            c.stroke_dashed(
                &pts,
                pen,
                (view.scale * 1.1).max(6.0),
                (view.scale * 0.45).max(3.0),
                RING_INK[r as usize - 1].line,
            );
        }
    }
    let townish = |k: &str| k == "city" || k == "village" || k == "hamlet";
    let shown_at = |k: &str| {
        if k == "city" {
            0.0
        } else if townish(k) {
            ZONE_NAMES_TOWNS
        } else {
            ZONE_NAMES_ALL
        }
    };
    let vis: Vec<&ZonePlace> = places.iter().filter(|p| zoom >= shown_at(&p.kind)).collect();
    let mut order: Vec<&ZonePlace> = vis.iter().copied().filter(|p| p.kind == "city").collect();
    order.extend(vis.iter().copied().filter(|p| p.kind != "city" && townish(&p.kind)));
    order.extend(vis.iter().copied().filter(|p| !townish(&p.kind)));
    let mut taken: Vec<[f64; 4]> = Vec::new();
    let mut out = Vec::new();
    for p in order {
        let (x, y) = view.to_paper(p.x, p.y);
        if x < 0.0 || y < 0.0 || x > c.width as f64 || y > c.height as f64 || p.name.is_empty() {
            continue;
        }
        let size = if p.kind == "city" {
            14.0
        } else if townish(&p.kind) {
            12.0
        } else {
            11.0
        };
        let b = [x + 7.0, y - size / 2.0, measure(&p.name, size), size];
        if taken.iter().any(|t| {
            b[0] < t[0] + t[2] + 4.0 && t[0] < b[0] + b[2] + 4.0 && b[1] < t[1] + t[3] + 2.0 && t[1] < b[1] + b[3] + 2.0
        }) {
            continue;
        }
        taken.push(b);
        out.push((p.clone(), (b[0], y), size));
    }
    out
}

/// What the legend asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendRequest {
    /// Back to the world map.
    Back,
    /// Show or hide the place names.
    ToggleNames,
    /// Begin the planned journey.
    Begin,
}

/// The legend's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Legend {
    /// The ring the player stands in, 0 outside.
    pub ring: u8,
    pub laws: bool,
    pub names: bool,
    pub can_begin: bool,
}

const FOOT_ROW: &str = "";

/// `buildZoneLegend` as a page: the title, where the player stands, the four rings, the laws and the buttons.
pub fn zone_legend(l: Legend, words: &dyn ZoneWords) -> PageView {
    let mut rows = vec![Row::note("Open PvP zone")];
    let where_ = if l.ring > 0 {
        let r = l.ring;
        let bonus = if l.laws { format!(" - {}", words.ring_bonus(r)) } else { String::new() };
        format!("You stand in {} · {}{bonus}", RING_NUMERALS[r as usize - 1], words.ring_name(r))
    } else {
        "You stand outside the zone".to_string()
    };
    rows.push(Row { label: where_, tone: if l.ring > 0 { Tone::Good } else { Tone::Dim }, ..Row::default() });
    for r in 1..=WILD_RINGS {
        let depth = match r {
            1 => "the outer quarter",
            4 => "the heart",
            2 => "second quarter in",
            _ => "third quarter in",
        };
        let mut cells = vec![Cell::Text(depth.into())];
        if l.laws {
            cells.insert(0, Cell::Text(words.ring_bonus(r)));
        }
        rows.push(Row {
            label: format!("{} {}", RING_NUMERALS[r as usize - 1], words.ring_name(r)),
            tone: Tone::Plain,
            cells,
            selected: r == l.ring,
        });
    }
    rows.push(Row::title(""));
    rows.extend(zone_rules(l.laws).into_iter().map(Row::note));
    rows.push(Row::title(FOOT_ROW));
    let mut buttons = Vec::new();
    if l.can_begin {
        buttons.push(Cell::Button { label: "Begin journey".into(), enabled: true });
    }
    buttons.push(Cell::Button {
        label: if l.names { "Hide place names" } else { "Show place names" }.into(),
        enabled: true,
    });
    buttons.push(Cell::Button { label: "World map".into(), enabled: true });
    rows.push(Row::plain("", buttons));
    PageView { title: WILD_NAME.into(), tabs: vec![], tab: 0, rows, foot: String::new() }
}

/// A legend press as a request.
pub fn legend_hit(l: Legend, v: &PageView, hit: PageHit) -> Option<LegendRequest> {
    match hit {
        PageHit::Close => Some(LegendRequest::Back),
        PageHit::Cell { row, cell, .. } if row + 1 == v.rows.len() => {
            let i = if l.can_begin { cell } else { cell + 1 };
            [LegendRequest::Begin, LegendRequest::ToggleNames, LegendRequest::Back].get(i).copied()
        }
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn mask() -> WildMask {
        // a 6x6 zone past the Bay's west edge, depth rising to the middle
        let (w, h) = (8, 8);
        let mut inside = vec![0u8; w * h];
        let mut depth = vec![0.0; w * h];
        for y in 1..7 {
            for x in 1..7 {
                inside[y * w + x] = 1;
                depth[y * w + x] = 1.0 + (x.min(y).min(7 - x).min(7 - y) - 1) as f64;
            }
        }
        WildMask {
            ox: -1600.0,
            oy: -400.0,
            cell: 1.0,
            width: w,
            height: h,
            bounds: Some((1, 1, 6, 6)),
            inside,
            depth,
            max_depth: 3.0,
        }
    }

    #[test]
    fn rings_rise_inward_and_the_box_is_on_the_world() {
        let m = mask();
        assert_eq!(m.ring_of_cell(1, 1), 2);
        assert_eq!(m.ring_of_cell(3, 3), 4);
        assert_eq!(m.ring_of_cell(0, 0), 0);
        assert_eq!(m.world_box(), Some((-1599.0, -399.0, -1594.0, -394.0)));
        let v = zone_map_view(&m, 600.0, 400.0, ZONE_LEGEND_W).unwrap();
        assert!((v.scale - 400.0 / 12.0).abs() < 1e-9);
    }

    #[test]
    fn smoothing_closes_its_chain() {
        let sq = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (0.0, 0.0)];
        let s = smooth_chain(&sq, 1);
        assert_eq!(s.len(), 9);
        assert_eq!(s[0], *s.last().unwrap());
        let c = smooth_contour(&sq, 0.6, 10, 1);
        assert_eq!(c[0], *c.last().unwrap());
    }

    struct W;
    impl ZoneWords for W {
        fn ring_name(&self, r: u8) -> String {
            ["The Borderlands", "The Wilds", "The Heartlands", "The Heart"][r as usize - 1].into()
        }
        fn ring_bonus(&self, r: u8) -> String {
            format!("+{}% loot", r as u32 * 25)
        }
    }

    #[test]
    fn the_legend_says_where_and_its_buttons_answer() {
        let l = Legend { ring: 2, laws: true, names: true, can_begin: false };
        let v = zone_legend(l, &W);
        assert_eq!(v.rows[1].label, "You stand in II · The Wilds - +50% loot");
        assert_eq!(
            legend_hit(l, &v, PageHit::Cell { row: v.rows.len() - 1, cell: 1, dir: 0 }),
            Some(LegendRequest::Back)
        );
        assert_eq!(zone_rules(true).len(), 7);
    }
}
