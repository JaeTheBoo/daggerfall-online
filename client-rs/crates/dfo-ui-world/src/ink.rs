//! The held map's ink, ported from `src/ui/ink/inkMap.js`: the pen's colours, the zoom bands and what each shows,
//! the mark kinds and their glyphs, the coast and border tracing (pixel edges linked into chains, simplified and
//! rounded), the sheet's view (pan, zoom, fit, clamp), the name placement, and the static paint of a world sheet.
//!
//! The model's inputs (height bytes, climate, region per pixel, the road masks, the location list) are the caller's:
//! [`InkModel`] holds what `buildInkModel` derives from them, built by [`build_ink_model`] from closures, so the
//! world crates hand pixels in and this module never reads MAPS itself. Departures: names and region names are
//! classic bitmap-font quads ([`InkNames`]), not the Cormorant face, so the caller passes their measure; the marks'
//! cached layer, the party carets' labels and the event rings (gate, bounty, raid, star, fissure) are not painted.

use crate::canvas::{Canvas, Pt, Rgba};

/// inkMap.js INK_RGB and PARCHMENT_RGB, 0..255.
pub const INK_RGB: [f64; 3] = [58.0, 40.0, 22.0];
pub const PARCHMENT_RGB: [f64; 3] = [238.0, 222.0, 190.0];

/// `rgba(rgb, a)` as 0..1 channels.
pub const fn rgba(rgb: [f64; 3], a: f64) -> Rgba {
    [rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, a]
}

/// `mixRgb`.
pub fn mix_rgb(from: [f64; 3], to: [f64; 3], t: f64) -> [f64; 3] {
    [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t)
}

/// inkMap.js PEN.
pub mod pen {
    use super::{rgba, Rgba, INK_RGB, PARCHMENT_RGB};
    pub const LINE: Rgba = rgba(INK_RGB, 0.92);
    pub const SOFT: Rgba = rgba(INK_RGB, 0.42);
    pub const RELIEF: Rgba = rgba(INK_RGB, 0.26);
    pub const WASH: Rgba = rgba(INK_RGB, 0.1);
    pub const NAME: Rgba = rgba([46.0, 32.0, 18.0], 0.95);
    pub const REGION: Rgba = rgba(INK_RGB, 0.55);
    pub const SELECT: Rgba = rgba([168.0, 112.0, 24.0], 0.95);
    pub const PLAYER: Rgba = rgba([120.0, 28.0, 20.0], 0.95);
    pub const COORDS: Rgba = rgba([120.0, 28.0, 20.0], 0.75);
    pub const HALO: Rgba = rgba(PARCHMENT_RGB, 0.8);
}

/// The paper itself, opaque (the held sheet's ground).
pub const PARCHMENT: Rgba = rgba(PARCHMENT_RGB, 1.0);

pub const QUARTER_WASH_A: f64 = 0.36;
pub const QUARTER_INK_MIX: f64 = 0.55;
pub const QUARTER_INK_A: f64 = 0.95;
pub const MARK_INK_MIX: f64 = 0.58;
pub const GLYPH_PEN: f64 = 1.5;
pub const HALO_PEN: f64 = 1.6;

/// `quarterWash(c)`: a quarter's fill.
pub fn quarter_wash(c: [f64; 3]) -> Rgba {
    rgba(c, QUARTER_WASH_A)
}

/// `quarterInk(c, mix)`: a quarter's colour drawn toward the pen.
pub fn quarter_ink(c: [f64; 3], mix: f64) -> Rgba {
    rgba(mix_rgb(c, INK_RGB, mix), QUARTER_INK_A)
}

/// The kinds of mark the sheet draws, from the classic's dot colour bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkKind {
    City,
    Hamlet,
    Village,
    Temple,
    Cult,
    Dungeon,
    Graveyard,
    Coven,
    Tavern,
    Home,
    Hall,
}

impl MarkKind {
    /// GLYPH_R: how far a glyph reaches from its pixel.
    pub fn reach(self) -> f64 {
        match self {
            MarkKind::City => 6.5,
            MarkKind::Hamlet => 3.5,
            MarkKind::Village => 2.8,
            MarkKind::Temple | MarkKind::Dungeon | MarkKind::Coven | MarkKind::Hall => 5.0,
            MarkKind::Cult => 4.5,
            MarkKind::Graveyard => 3.8,
            MarkKind::Tavern | MarkKind::Home => 3.2,
        }
    }

    /// KIND_WORD.
    pub fn word(self) -> &'static str {
        match self {
            MarkKind::Dungeon => "Dungeon",
            MarkKind::Graveyard => "Graveyard",
            MarkKind::Coven => "Coven",
            MarkKind::Home => "Home",
            MarkKind::Temple => "Temple",
            MarkKind::Cult => "Cult",
            MarkKind::Tavern => "Tavern",
            MarkKind::City => "City",
            MarkKind::Hamlet => "Hamlet",
            MarkKind::Village => "Village",
            MarkKind::Hall => "Hall",
        }
    }
}

/// `markKind`: the classic dot colour bucket (travelMapWindow.js getPixelColorIndex) to a glyph.
pub fn mark_kind(color_index: u8) -> MarkKind {
    match color_index {
        0..=2 => MarkKind::Dungeon,
        3 => MarkKind::Graveyard,
        4 => MarkKind::Coven,
        5..=7 => MarkKind::Home,
        8 => MarkKind::Temple,
        9 => MarkKind::Cult,
        10 => MarkKind::Tavern,
        11 => MarkKind::City,
        12 => MarkKind::Hamlet,
        _ => MarkKind::Village,
    }
}

/// ZOOM_BANDS: what the sheet shows at a scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Far,
    Mid,
    Near,
}

/// `zoomBand`.
pub fn zoom_band(scale: f64) -> Band {
    if scale >= 5.5 {
        Band::Near
    } else if scale >= 2.4 {
        Band::Mid
    } else {
        Band::Far
    }
}

/// BAND_MARKS: the colour buckets each band draws.
pub fn band_shows(band: Band, color_index: u8) -> bool {
    match band {
        Band::Far => color_index == 11,
        Band::Mid => matches!(color_index, 0 | 1 | 2 | 8..=13),
        Band::Near => color_index <= 13,
    }
}

/// BAND_NAMES: the colour buckets each band names.
pub fn band_names(band: Band, color_index: u8) -> bool {
    match band {
        Band::Far => color_index == 11,
        Band::Mid => matches!(color_index, 11 | 12),
        Band::Near => color_index <= 13,
    }
}

/// NAME_RANK: who is named first when names compete.
pub const NAME_RANK: [u8; 14] = [11, 12, 13, 8, 9, 10, 0, 1, 2, 3, 4, 5, 6, 7];

/// CARET_STEP: the high ground's caret spacing per band (and on the whole continent).
pub fn caret_step(band: Band, continent: bool) -> i32 {
    if continent {
        return 12;
    }
    match band {
        Band::Far => 6,
        Band::Mid => 3,
        Band::Near => 2,
    }
}

/// `spacedName`: a province's name in capitals, a thin space between letters.
pub fn spaced_name(name: &str) -> String {
    name.to_uppercase().chars().map(String::from).collect::<Vec<_>>().join("\u{2009}")
}

/// overworldModel.js TREELINE_BYTE and SNOWLINE_BYTE: the high ground's carets.
pub const TREELINE_BYTE: u8 = 64;
pub const SNOWLINE_BYTE: u8 = 104;

/// A pixel-edge segment `[x0, y0, x1, y1]`, whole map pixels.
pub type Seg = [i32; 4];

/// `boundarySegments`: the edges between an inside pixel and an outside one.
pub fn boundary_segments(inside: &dyn Fn(i32, i32) -> bool, width: i32, height: i32) -> Vec<Seg> {
    let mut segs = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let here = inside(x, y);
            if x + 1 < width && here != inside(x + 1, y) {
                segs.push([x + 1, y, x + 1, y + 1]);
            }
            if y + 1 < height && here != inside(x, y + 1) {
                segs.push([x, y + 1, x + 1, y + 1]);
            }
        }
    }
    segs
}

/// `linkSegments`: segments joined end to end into chains, open chains first (from an end that is not a degree-two
/// point), then the closed rings that remain.
pub fn link_segments(segs: &[Seg]) -> Vec<Vec<Pt>> {
    use std::collections::HashMap;
    let mut at: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        at.entry((s[0], s[1])).or_default().push(i);
        at.entry((s[2], s[3])).or_default().push(i);
    }
    let degree = |x: i32, y: i32| at.get(&(x, y)).map_or(0, |l| l.len());
    let mut used = vec![false; segs.len()];
    let walk = |used: &mut Vec<bool>, mut x: i32, mut y: i32| {
        let mut out = Vec::new();
        while degree(x, y) == 2 {
            let Some(&i) = at.get(&(x, y)).and_then(|l| l.iter().find(|&&i| !used[i])) else { break };
            used[i] = true;
            let s = segs[i];
            let (nx, ny) = if s[0] == x && s[1] == y { (s[2], s[3]) } else { (s[0], s[1]) };
            out.push((nx as f64, ny as f64));
            (x, y) = (nx, ny);
        }
        out
    };
    let mut chains = Vec::new();
    let mut from = |used: &mut Vec<bool>, i: usize| {
        used[i] = true;
        let s = segs[i];
        let forward = walk(used, s[2], s[3]);
        let mut backward = walk(used, s[0], s[1]);
        backward.reverse();
        backward.push((s[0] as f64, s[1] as f64));
        backward.push((s[2] as f64, s[3] as f64));
        backward.extend(forward);
        chains.push(backward);
    };
    for i in 0..segs.len() {
        let s = segs[i];
        if !used[i] && (degree(s[0], s[1]) != 2 || degree(s[2], s[3]) != 2) {
            from(&mut used, i);
        }
    }
    for i in 0..segs.len() {
        if !used[i] {
            from(&mut used, i);
        }
    }
    chains
}

/// overworldModel.js `simplifyChain`: Douglas-Peucker at `eps` map pixels.
pub fn simplify_chain(line: &[Pt], eps: f64) -> Vec<Pt> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let mut keep = vec![false; line.len()];
    keep[0] = true;
    keep[line.len() - 1] = true;
    let mut stack = vec![(0usize, line.len() - 1)];
    while let Some((lo, hi)) = stack.pop() {
        if hi - lo < 2 {
            continue;
        }
        let (a, b) = (line[lo], line[hi]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        let (mut idx, mut dmax) = (0, 0.0);
        for (i, p) in line.iter().enumerate().take(hi).skip(lo + 1) {
            let d = if len == 0.0 {
                (p.0 - a.0).hypot(p.1 - a.1)
            } else {
                (dy * p.0 - dx * p.1 + b.0 * a.1 - b.1 * a.0).abs() / len
            };
            if d > dmax {
                dmax = d;
                idx = i;
            }
        }
        if dmax <= eps {
            continue;
        }
        keep[idx] = true;
        stack.push((idx, hi));
        stack.push((lo, idx));
    }
    line.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

/// `roundCorners`: each leg's ends cut back by at most `max_cut` (a quarter of the leg at most), so corners round.
pub fn round_corners(line: &[Pt], max_cut: f64) -> Vec<Pt> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let closed = line[0] == line[line.len() - 1];
    let pts = if closed { &line[..line.len() - 1] } else { line };
    let n = pts.len();
    let cut = |a: Pt, b: Pt| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        let t = if len == 0.0 { 0.0 } else { 0.25f64.min(max_cut / len) };
        ((a.0 + dx * t, a.1 + dy * t), (b.0 - dx * t, b.1 - dy * t))
    };
    let mut out = Vec::new();
    if !closed {
        out.push(pts[0]);
    }
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let (p, q) = cut(pts[i], pts[(i + 1) % n]);
        if closed || i > 0 {
            out.push(p);
        }
        if closed || i + 2 < n {
            out.push(q);
        }
    }
    if closed {
        out.push(out[0]);
    } else {
        out.push(pts[n - 1]);
    }
    out
}

/// `inkChain`: simplified, then rounded.
pub fn ink_chain(chain: &[Pt], eps: f64) -> Vec<Pt> {
    round_corners(&simplify_chain(chain, eps), 1.5)
}

/// `borderChains`: the edges between two provinces' land.
pub fn border_chains(
    width: i32,
    height: i32,
    region_at: &dyn Fn(i32, i32) -> i32,
    is_land: &dyn Fn(i32, i32) -> bool,
) -> Vec<Vec<Pt>> {
    let mut segs = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if !is_land(x, y) {
                continue;
            }
            let r = region_at(x, y);
            if r < 0 {
                continue;
            }
            if x + 1 < width && is_land(x + 1, y) {
                let q = region_at(x + 1, y);
                if q >= 0 && q != r {
                    segs.push([x + 1, y, x + 1, y + 1]);
                }
            }
            if y + 1 < height && is_land(x, y + 1) {
                let q = region_at(x, y + 1);
                if q >= 0 && q != r {
                    segs.push([x, y + 1, x + 1, y + 1]);
                }
            }
        }
    }
    link_segments(&segs).iter().map(|c| ink_chain(c, 0.9)).collect()
}

/// A province's label point (`regionCentroids`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionPoint {
    pub region: i32,
    pub x: f64,
    pub y: f64,
    pub n: u32,
}

/// A high-ground pixel and whether it is above the snowline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct High {
    pub x: i32,
    pub y: i32,
    pub peak: bool,
}

/// A mark on the sheet: a location's pixel centre in map pixels (y down) and what the window needs to draw it.
#[derive(Debug, Clone, PartialEq)]
pub struct InkMark {
    pub x: f64,
    pub y: f64,
    pub color_index: u8,
    pub kind: MarkKind,
    pub name: String,
    pub port: bool,
    pub carriage: bool,
    pub hub: bool,
    pub seat: bool,
}

pub const CARRIAGE_WHEEL_R: f64 = 3.6;
pub const HUB_CIRCLE_PAD: f64 = 3.5;
pub const SEAT_RING_PAD: f64 = 2.5;

/// `markReach`: a glyph's reach with its hub circle and seat ring.
pub fn mark_reach(m: &InkMark) -> f64 {
    m.kind.reach() + if m.hub { HUB_CIRCLE_PAD } else { 0.0 } + if m.seat { SEAT_RING_PAD } else { 0.0 }
}

/// `carriageWheelAt`: a carriage town's wheel, beside its glyph.
pub fn carriage_wheel_at(m: &InkMark, x: f64, y: f64) -> Pt {
    (x - mark_reach(m) - CARRIAGE_WHEEL_R - 1.0, y - 1.0)
}

/// What `buildInkModel` derives from the world's pixels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InkModel {
    pub width: i32,
    pub height: i32,
    pub coast: Vec<Vec<Pt>>,
    pub borders: Vec<Vec<Pt>>,
    pub roads: Vec<Vec<Pt>>,
    pub tracks: Vec<Vec<Pt>>,
    pub regions: Vec<RegionPoint>,
    pub high: Vec<High>,
    pub marks: Vec<InkMark>,
}

/// The world's pixels as the sheet reads them.
pub struct InkSource<'a> {
    pub width: i32,
    pub height: i32,
    /// Is this pixel land (not `isWaterPixel` of its climate and height byte)?
    pub is_land: &'a dyn Fn(i32, i32) -> bool,
    /// The pixel's height byte (WOODS.WLD's), for the carets.
    pub height_byte: &'a dyn Fn(i32, i32) -> u8,
    /// The pixel's province, -1 for none.
    pub region_at: &'a dyn Fn(i32, i32) -> i32,
    pub region_count: usize,
    /// The road and track chains (pixel centres), already traced by the roads crate.
    pub roads: Vec<Vec<Pt>>,
    pub tracks: Vec<Vec<Pt>>,
    pub marks: Vec<InkMark>,
}

/// `buildInkModel`.
pub fn build_ink_model(src: InkSource) -> InkModel {
    let (w, h) = (src.width, src.height);
    let coast = link_segments(&boundary_segments(src.is_land, w, h)).iter().map(|c| ink_chain(c, 0.7)).collect();
    let borders = border_chains(w, h, src.region_at, src.is_land);
    let (mut sx, mut sy, mut n) =
        (vec![0.0; src.region_count], vec![0.0; src.region_count], vec![0u32; src.region_count]);
    let mut high = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !(src.is_land)(x, y) {
                continue;
            }
            let r = (src.region_at)(x, y);
            if r >= 0 && (r as usize) < src.region_count {
                sx[r as usize] += x as f64 + 0.5;
                sy[r as usize] += y as f64 + 0.5;
                n[r as usize] += 1;
            }
            let b = (src.height_byte)(x, y);
            if b >= TREELINE_BYTE {
                high.push(High { x, y, peak: b >= SNOWLINE_BYTE });
            }
        }
    }
    let regions = (0..src.region_count)
        .filter(|&r| n[r] > 0)
        .map(|r| RegionPoint { region: r as i32, x: sx[r] / n[r] as f64, y: sy[r] / n[r] as f64, n: n[r] })
        .collect();
    InkModel {
        width: w,
        height: h,
        coast,
        borders,
        roads: src.roads,
        tracks: src.tracks,
        regions,
        high,
        marks: src.marks,
    }
}

/// The sheet's view: map pixel `(ox, oy)` at the paper's top-left, `scale` paper pixels per map pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub ox: f64,
    pub oy: f64,
    pub scale: f64,
}

/// The paper and the map it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub map_w: f64,
    pub map_h: f64,
    pub paper_w: f64,
    pub paper_h: f64,
    /// The map's top-left (non-zero where the sheet reaches past the Bay's corner).
    pub map_x0: f64,
    pub map_y0: f64,
}

/// The pan box `clampView` keeps the view's middle in (`pan`): `x0..x1`, `y0..y1`, and the player's pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanBox {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub me: Option<Pt>,
}

pub const SCALE_MAX: f64 = 14.0;
pub const PAN_SLACK: f64 = 0.5;
pub const FIT_MARGIN: f64 = 0.92;

/// `scaleMinOf`: the scale that fits the whole map.
pub fn scale_min_of(l: &Limits) -> f64 {
    (l.paper_w / l.map_w).min(l.paper_h / l.map_h)
}

/// `clampView`: the scale held between the fit and SCALE_MAX; without a pan box the map is kept on the paper (and
/// centred on an axis it does not fill); with one the view's middle stays in the box grown by half a view, widened to
/// reach the player and the view's previous middle.
pub fn clamp_view(view: View, l: &Limits, pan: Option<PanBox>, prev: Option<View>) -> View {
    let scale_min = scale_min_of(l);
    let view = if view.scale.is_finite() { view } else { View { ox: l.map_x0, oy: l.map_y0, scale: scale_min } };
    let scale = scale_min.max(SCALE_MAX.min(view.scale));
    if let Some(p) = pan {
        let in_box = |o: f64, lo: f64, hi: f64, vis: f64, me: Option<f64>, was: Option<f64>| {
            let k = vis * PAN_SLACK;
            let (mut a, mut b) = (lo - k + vis / 2.0, hi + k - vis / 2.0);
            if a > b {
                a = (lo + hi) / 2.0;
                b = a;
            }
            for v in [me, was].into_iter().flatten().filter(|v| v.is_finite()) {
                a = a.min(v);
                b = b.max(v);
            }
            b.min(a.max(o + vis / 2.0)) - vis / 2.0
        };
        let prev = prev.filter(|v| v.scale.is_finite() && v.scale > 0.0);
        return View {
            ox: in_box(
                view.ox,
                p.x0,
                p.x1,
                l.paper_w / scale,
                p.me.map(|m| m.0),
                prev.map(|v| v.ox + l.paper_w / (2.0 * v.scale)),
            ),
            oy: in_box(
                view.oy,
                p.y0,
                p.y1,
                l.paper_h / scale,
                p.me.map(|m| m.1),
                prev.map(|v| v.oy + l.paper_h / (2.0 * v.scale)),
            ),
            scale,
        };
    }
    let axis = |o: f64, lo: f64, map: f64, paper: f64| {
        let visible = paper / scale;
        if visible >= map {
            lo + (map - visible) / 2.0
        } else {
            (lo + map - visible).min(lo.max(o))
        }
    };
    View { ox: axis(view.ox, l.map_x0, l.map_w, l.paper_w), oy: axis(view.oy, l.map_y0, l.map_h, l.paper_h), scale }
}

/// `viewCentredOn`.
pub fn view_centred_on(x: f64, y: f64, scale: f64, l: &Limits) -> View {
    View { ox: x - l.paper_w / (2.0 * scale), oy: y - l.paper_h / (2.0 * scale), scale }
}

/// `zoomAt`: zoom by `factor` keeping paper point `(px, py)` over the same map point.
pub fn zoom_at(v: View, factor: f64, px: f64, py: f64) -> View {
    let scale = v.scale * factor;
    let (mx, my) = (v.ox + px / v.scale, v.oy + py / v.scale);
    View { ox: mx - px / scale, oy: my - py / scale, scale }
}

/// `toPaper`.
pub fn to_paper(v: View, x: f64, y: f64) -> Pt {
    ((x - v.ox) * v.scale, (y - v.oy) * v.scale)
}

/// `toMap`.
pub fn to_map(v: View, px: f64, py: f64) -> Pt {
    (v.ox + px / v.scale, v.oy + py / v.scale)
}

/// `fitView`: the whole map, or centred on `focus` a little closer than the fit.
pub fn fit_view(l: &Limits, focus: Option<Pt>) -> View {
    let min = scale_min_of(l);
    match focus {
        None => View { ox: 0.0, oy: 0.0, scale: min },
        Some((x, y)) => view_centred_on(x, y, min / FIT_MARGIN, l),
    }
}

pub const NAME_ASC: f64 = 0.78;
pub const NAME_DESC: f64 = 0.28;

/// A box in paper pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `nameBox`: a label's box from its baseline.
pub fn name_box(x: f64, baseline: f64, w: f64, size: f64) -> PBox {
    PBox { x, y: baseline - size * NAME_ASC, w, h: size * (NAME_ASC + NAME_DESC) }
}

/// A placed name: its mark's index, its baseline start, size and box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedName {
    pub mark: usize,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub w: f64,
    pub b: PBox,
}

/// `placeNames`: names in rank order, each tried right, left, above and below its glyph, kept on the paper and off
/// every glyph and name already placed; a name with nowhere to go is dropped. `measure(name, size, city)` is the
/// face's width.
pub fn place_names(
    marks: &[InkMark],
    view: View,
    band: Band,
    paper_w: f64,
    paper_h: f64,
    measure: &dyn Fn(&str, f64, bool) -> f64,
) -> Vec<PlacedName> {
    let size = if band == Band::Near { 14.0 } else { 13.0 };
    let on_sheet = |m: &InkMark| {
        let (px, py) = to_paper(view, m.x, m.y);
        !(px < -40.0 || py < -20.0 || px > paper_w + 40.0 || py > paper_h + 20.0)
    };
    let rank = |c: u8| NAME_RANK.iter().position(|r| *r == c).unwrap_or(99);
    let mut sorted: Vec<usize> = (0..marks.len())
        .filter(|&i| !marks[i].name.is_empty() && band_names(band, marks[i].color_index) && on_sheet(&marks[i]))
        .collect();
    sorted.sort_by_key(|&i| rank(marks[i].color_index));
    let mut boxes = Vec::new();
    for m in marks.iter().filter(|m| band_shows(band, m.color_index) && on_sheet(m)) {
        let (px, py) = to_paper(view, m.x, m.y);
        let r = mark_reach(m) + 1.0;
        boxes.push(PBox { x: px - r, y: py - r, w: r * 2.0, h: r * 2.0 });
        if m.carriage {
            let (wx, wy) = carriage_wheel_at(m, px, py);
            let wr = CARRIAGE_WHEEL_R + 1.0;
            boxes.push(PBox { x: wx - wr, y: wy - wr, w: wr * 2.0, h: wr * 2.0 });
        }
    }
    let mut out = Vec::new();
    for i in sorted {
        let m = &marks[i];
        let (px, py) = to_paper(view, m.x, m.y);
        let measured = measure(&m.name, size, m.kind == MarkKind::City);
        let w = if measured.is_finite() { measured } else { 0.0 };
        let glyph = mark_reach(m) + 1.0;
        let left = if m.carriage { mark_reach(m) + 2.0 * CARRIAGE_WHEEL_R + 2.0 } else { glyph };
        let cands = [
            (px + glyph + 3.0, py + size * 0.35),
            (px - left - 3.0 - w, py + size * 0.35),
            (px - w * 0.5, py - glyph - 5.0),
            (px - w * 0.5, py + glyph + 2.0 + size * 0.85),
        ];
        let hits = |b: &PBox, boxes: &[PBox]| {
            boxes.iter().any(|o| o.x < b.x + b.w && o.x + o.w > b.x && o.y < b.y + b.h && o.y + o.h > b.y)
        };
        let fit = cands.iter().map(|&(x, base)| (x, base, name_box(x, base, w, size))).find(|(_, _, b)| {
            b.x >= 2.0 && b.x + b.w <= paper_w - 2.0 && b.y >= 2.0 && b.y + b.h <= paper_h - 2.0 && !hits(b, &boxes)
        });
        if let Some((x, y, b)) = fit {
            boxes.push(b);
            out.push(PlacedName { mark: i, x, y, size, w, b });
        }
    }
    out
}

/// `paintGlyph`: a mark's glyph at paper `(x, y)`; `halo` paints its parchment halo instead.
pub fn paint_glyph(c: &mut Canvas, kind: MarkKind, x: f64, y: f64, halo: bool, ink: Rgba) {
    let col = if halo { pen::HALO } else { ink };
    let w = if halo { GLYPH_PEN + 2.0 * HALO_PEN } else { GLYPH_PEN };
    let solid = |c: &mut Canvas, ring: &[Pt]| {
        c.fill_poly(ring, col);
        if halo {
            c.stroke_ring(ring, w, col);
        }
    };
    let circ = crate::canvas::circle;
    match kind {
        MarkKind::City => {
            solid(c, &circ((x, y), 3.2));
            c.stroke_circle((x, y), 6.0, w, col);
        }
        MarkKind::Hamlet => solid(c, &circ((x, y), 3.0)),
        MarkKind::Village => solid(c, &circ((x, y), 2.2)),
        MarkKind::Temple => {
            c.stroke(&[(x, y - 5.0), (x, y + 4.0)], w, col);
            c.stroke(&[(x - 3.0, y - 2.0), (x + 3.0, y - 2.0)], w, col);
        }
        MarkKind::Cult => c.stroke_ring(&[(x, y - 4.0), (x + 4.0, y), (x, y + 4.0), (x - 4.0, y)], w, col),
        MarkKind::Dungeon => c.stroke_ring(&[(x, y - 4.5), (x + 4.0, y + 3.0), (x - 4.0, y + 3.0)], w, col),
        MarkKind::Hall => {
            let (hw, top, base) = (3.4, y - 1.2, y + 4.2);
            let mut arch = vec![(x - hw, base), (x - hw, top)];
            arch.extend((1..12).map(|i| {
                let a = std::f64::consts::PI * (1.0 + i as f64 / 12.0);
                (x + hw * a.cos(), top + hw * a.sin())
            }));
            arch.extend([(x + hw, top), (x + hw, base)]);
            if halo {
                solid(c, &arch);
                return;
            }
            c.fill_poly(&arch, [col[0], col[1], col[2], col[3] * 0.28]);
            c.stroke_ring(&arch, w, col);
        }
        MarkKind::Graveyard => {
            c.stroke(&[(x - 3.0, y - 3.0), (x + 3.0, y + 3.0)], w, col);
            c.stroke(&[(x + 3.0, y - 3.0), (x - 3.0, y + 3.0)], w, col);
        }
        MarkKind::Coven => {
            let star: Vec<Pt> = (0..5)
                .map(|i| {
                    let a = -std::f64::consts::FRAC_PI_2 + i as f64 * 4.0 * std::f64::consts::PI / 5.0;
                    (x + a.cos() * 4.5, y + a.sin() * 4.5)
                })
                .collect();
            c.stroke_ring(&star, w, col);
        }
        MarkKind::Tavern => solid(c, &[(x - 2.5, y - 2.5), (x + 2.5, y - 2.5), (x + 2.5, y + 2.5), (x - 2.5, y + 2.5)]),
        MarkKind::Home => {
            c.stroke_ring(&[(x - 2.5, y - 2.5), (x + 2.5, y - 2.5), (x + 2.5, y + 2.5), (x - 2.5, y + 2.5)], w, col)
        }
    }
}

pub const CARET_R: f64 = 8.0;

/// `paintCaret`: the player's arrowhead at paper `(x, y)` facing `yaw` (0 north, clockwise), haloed.
pub fn paint_caret(c: &mut Canvas, x: f64, y: f64, yaw: f64, fill: Rgba) {
    let (hx, hy) = (yaw.sin(), -yaw.cos());
    let (px, py) = (-hy, hx);
    let r = CARET_R;
    let ring = [
        (x + hx * r, y + hy * r),
        (x + px * r * 0.55 - hx * r * 0.6, y + py * r * 0.55 - hy * r * 0.6),
        (x - hx * r * 0.25, y - hy * r * 0.25),
        (x - px * r * 0.55 - hx * r * 0.6, y - py * r * 0.55 - hy * r * 0.6),
    ];
    c.stroke_ring(&ring, 2.0 * HALO_PEN, pen::HALO);
    c.fill_poly(&ring, fill);
}

/// What `paintInkStatic` paints besides the model.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InkOpts {
    /// The whole continent is on the sheet: the carets thin and the borders go.
    pub continent: bool,
    /// The Filters' roads/tracks switches: true hides that kind.
    pub hide_roads: bool,
    pub hide_tracks: bool,
    /// Paint over what the canvas holds (the painting's parchment) instead of clearing it to [`PARCHMENT`].
    pub keep_ground: bool,
}

/// `paintInkStatic`: the parchment, the coast's wash and line, the high ground's carets, the province borders, the
/// roads and tracks, then the marks and their halos, on a canvas the paper's size.
pub fn paint_ink_static(c: &mut Canvas, model: &InkModel, view: View, opts: InkOpts) {
    let band = zoom_band(view.scale);
    let s = view.scale;
    let (pw, ph) = (c.width as f64, c.height as f64);
    let visible = |x: f64, y: f64, pad: f64| {
        let (px, py) = to_paper(view, x, y);
        px >= -pad && py >= -pad && px <= pw + pad && py <= ph + pad
    };
    let paper = |chain: &[Pt]| chain.iter().map(|p| to_paper(view, p.0, p.1)).collect::<Vec<_>>();
    let on = |chain: &[Pt]| chain.iter().any(|p| visible(p.0, p.1, 20.0));
    if !opts.keep_ground {
        c.clear(PARCHMENT);
    }
    for ch in model.coast.iter().filter(|ch| on(ch)) {
        c.stroke(&paper(ch), (s * 1.6).max(3.0), pen::WASH);
    }
    for ch in model.coast.iter().filter(|ch| on(ch)) {
        c.stroke(&paper(ch), 1.3, pen::LINE);
    }
    let caret = (s * 0.9).clamp(2.5, 7.0);
    let step = caret_step(band, opts.continent);
    for h in model.high.iter().filter(|h| h.x % step == 0 && h.y % step == 0) {
        if !visible(h.x as f64 + 0.5, h.y as f64 + 0.5, 10.0) {
            continue;
        }
        let (x, y) = to_paper(view, h.x as f64 + 0.5, h.y as f64 + 0.5);
        let k = if h.peak { caret * 1.3 } else { caret };
        c.stroke(&[(x - k, y + k * 0.6), (x, y - k * 0.6), (x + k, y + k * 0.6)], 1.0, pen::RELIEF);
    }
    if !opts.continent {
        for ch in model.borders.iter().filter(|ch| on(ch)) {
            c.stroke_dashed(&paper(ch), 1.0, 4.0, 3.0, pen::SOFT);
        }
    }
    if !opts.hide_roads {
        let w = if band == Band::Far { 1.0 } else { 1.5 };
        for ch in model.roads.iter().filter(|ch| on(ch)) {
            c.stroke(&paper(ch), w, pen::LINE);
        }
    }
    if !opts.hide_tracks {
        for ch in model.tracks.iter().filter(|ch| on(ch)) {
            if band == Band::Far {
                c.stroke(&paper(ch), 0.6, pen::SOFT);
            } else {
                c.stroke_dashed(&paper(ch), 1.0, 2.0, 3.0, pen::SOFT);
            }
        }
    }
    for halo in [true, false] {
        for m in model.marks.iter().filter(|m| band_shows(band, m.color_index) && visible(m.x, m.y, 10.0)) {
            let (x, y) = to_paper(view, m.x, m.y);
            paint_glyph(c, m.kind, x, y, halo, pen::LINE);
        }
    }
}

/// The text the sheet letters over its picture, in paper pixels: the placed names, and (away from the near band and
/// the continent) the provinces' spaced names at their centroids.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InkNames {
    pub names: Vec<(String, Pt)>,
    pub regions: Vec<(String, Pt)>,
}

/// The names `paintInkStatic` letters, laid out; `region_name(r)` is a province's name.
pub fn ink_names(
    model: &InkModel,
    view: View,
    paper: (f64, f64),
    continent: bool,
    measure: &dyn Fn(&str, f64, bool) -> f64,
    region_name: &dyn Fn(i32) -> Option<String>,
) -> InkNames {
    let band = zoom_band(view.scale);
    let names = place_names(&model.marks, view, band, paper.0, paper.1, measure)
        .into_iter()
        .map(|n| (model.marks[n.mark].name.clone(), (n.x, n.b.y)))
        .collect();
    let mut regions = Vec::new();
    if band != Band::Near && !continent {
        for r in &model.regions {
            let (x, y) = to_paper(view, r.x, r.y);
            if x < -30.0 || y < -30.0 || x > paper.0 + 30.0 || y > paper.1 + 30.0 {
                continue;
            }
            if let Some(n) = region_name(r.region) {
                // the classic font has no thin space: a plain one stands in
                regions.push((spaced_name(&n).replace('\u{2009}', " "), (x, y)));
            }
        }
    }
    InkNames { names, regions }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_island_traces_one_closed_coast() {
        let land = |x: i32, y: i32| (2..5).contains(&x) && (2..5).contains(&y);
        let segs = boundary_segments(&land, 8, 8);
        assert_eq!(segs.len(), 12);
        let chains = link_segments(&segs);
        assert_eq!(chains.len(), 1);
        assert_eq!(chains[0].first(), chains[0].last());
        assert_eq!(chains[0].len(), 13);
    }

    #[test]
    fn bands_and_kinds() {
        assert_eq!(zoom_band(1.0), Band::Far);
        assert_eq!(zoom_band(2.4), Band::Mid);
        assert_eq!(zoom_band(5.5), Band::Near);
        assert_eq!(mark_kind(11), MarkKind::City);
        assert_eq!(mark_kind(6), MarkKind::Home);
        assert_eq!(spaced_name("Ab"), "A\u{2009}B");
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer() {
        let v = View { ox: 10.0, oy: 20.0, scale: 2.0 };
        let z = zoom_at(v, 1.5, 100.0, 50.0);
        let (a, b) = (to_map(v, 100.0, 50.0), to_map(z, 100.0, 50.0));
        assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    }
}
