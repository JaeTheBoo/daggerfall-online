//! The continent past the Bay on the held map, ported from `src/ui/tamrielInk.js`: the geometry that cuts the
//! continent's lines to the outside of the Bay's rectangle and stitches them to the Bay's own coast, the marching
//! squares and corner cuts that smooth the traced land, the Find box's rows past the Bay, the hover's words, and the
//! painter of the continent's layer.
//!
//! The sheet's coordinates are the Bay's map pixels (the Bay at `0..1000 x 0..500`, the rest of Tamriel negative or
//! past those edges), which is what [`dfo_intent::world_pixel_key`] keys. What the land is (its traced chains, its
//! provinces, seas and cities) is the world crates': they fill a [`TamrielInk`] and answer [`TamrielLand`]. The
//! roads' tiles past the Bay and the countryside's marks are not painted here (`paintPastBay`).

use crate::canvas::{Canvas, Pt};
use crate::ink::{mark_kind, pen, round_corners, spaced_name, to_paper, View};

/// The Bay's own map: MAPS.BSA's 1000x500 grid (tamrielFrame.js BAY_W, BAY_H).
pub const BAY_W: f64 = 1000.0;
pub const BAY_H: f64 = 500.0;

pub const STITCH_REACH: f64 = 64.0;
pub const CONTINENT_BELOW: f64 = 0.85;
pub const CITY_HIT_PX: f64 = 9.0;
pub const EDGE_RUN_PX: f64 = 0.5;
pub const CITY_SNAP_PX: f64 = 10.0;
pub const SMOOTH_PASSES: usize = 3;
pub const COAST_SIMPLIFY_PX: f64 = 0.4;
pub const COAST_CUT_PX: f64 = 0.75;
pub const BORDER_SNAP_PX: f64 = 1.5;
/// PROVINCE_PEN: a province line's halo and line widths.
pub const PROVINCE_HALO: f64 = 8.0;
pub const PROVINCE_LINE: f64 = 2.6;

/// A rectangle `x0..x1, y0..y1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

// BAY-OWN: the Bay's own rectangle on its own map, the seam the continent's lines are cut at.
pub const BAY_RECT: R = R { x0: 0.0, y0: 0.0, x1: BAY_W, y1: BAY_H };

/// `inBay`: a sheet point on the Bay's own map.
pub fn in_bay(x: f64, y: f64) -> bool {
    // BAY-OWN: inBay itself
    x >= 0.0 && y >= 0.0 && x < BAY_W && y < BAY_H
}

/// `rectCrossings`: the segment's parameters `[t0, t1]` inside the rectangle (Liang-Barsky), or `None`.
pub fn rect_crossings(a: Pt, b: Pt, r: R) -> Option<(f64, f64)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0, 1.0);
    for (p, q) in [(-dx, a.0 - r.x0), (dx, r.x1 - a.0), (-dy, a.1 - r.y0), (dy, r.y1 - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            if t > t1 {
                return None;
            }
            if t > t0 {
                t0 = t;
            }
        } else {
            if t < t0 {
                return None;
            }
            if t < t1 {
                t1 = t;
            }
        }
    }
    Some((t0, t1))
}

fn lerp(a: Pt, b: Pt, t: f64) -> Pt {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn inside(p: Pt, r: R) -> bool {
    p.0 > r.x0 && p.0 < r.x1 && p.1 > r.y0 && p.1 < r.y1
}

/// `clipOutsideRect`: the pieces of a chain outside the rectangle, cut where they cross it. A closed ring is rotated
/// to start inside, so a ring that leaves and comes back stays one piece.
pub fn clip_outside_rect(chain: &[Pt], r: R) -> Vec<Vec<Pt>> {
    if chain.len() < 2 {
        return if chain.len() == 1 && !inside(chain[0], r) { vec![chain.to_vec()] } else { vec![] };
    }
    let closed = chain[0] == chain[chain.len() - 1];
    let pts0: Vec<Pt> = if closed {
        let open = &chain[..chain.len() - 1];
        let k = open.iter().position(|p| inside(*p, r)).unwrap_or(0);
        let mut v: Vec<Pt> = open[k..].iter().chain(&open[..k]).copied().collect();
        v.push(open[k]);
        v
    } else {
        chain.to_vec()
    };
    let mut out: Vec<Vec<Pt>> = Vec::new();
    let mut run: Vec<Pt> = Vec::new();
    let flush = |run: &mut Vec<Pt>, out: &mut Vec<Vec<Pt>>| {
        if run.len() > 1 {
            out.push(std::mem::take(run));
        } else {
            run.clear();
        }
    };
    let mut prev_in = inside(pts0[0], r);
    if !prev_in {
        run.push(pts0[0]);
    }
    for i in 1..pts0.len() {
        let (a, b) = (pts0[i - 1], pts0[i]);
        let now_in = inside(b, r);
        let cross = rect_crossings(a, b, r);
        if !prev_in && !now_in {
            if let Some((t0, t1)) = cross.filter(|c| c.0 > 0.0 && c.1 < 1.0 && c.0 < c.1) {
                run.push(lerp(a, b, t0));
                flush(&mut run, &mut out);
                run.push(lerp(a, b, t1));
            }
            run.push(b);
        } else if !prev_in && now_in {
            run.push(lerp(a, b, cross.map_or(0.0, |c| c.0)));
            flush(&mut run, &mut out);
        } else if prev_in && !now_in {
            run.push(lerp(a, b, cross.map_or(1.0, |c| c.1)));
            run.push(b);
        }
        prev_in = now_in;
    }
    flush(&mut run, &mut out);
    if closed && out.len() == 1 && !inside(pts0[0], r) && out[0].len() == pts0.len() {
        return out;
    }
    if closed && out.len() > 1 && !inside(pts0[0], r) && out[out.len() - 1].last() == pts0.last() {
        let last = out.pop().unwrap();
        let first = std::mem::take(&mut out[0]);
        out[0] = last.into_iter().chain(first.into_iter().skip(1)).collect();
    }
    out
}

/// `dropEdgeRuns`: a chain cut where it runs along the rectangle's edge (the trace's own border with the Bay).
pub fn drop_edge_runs(chain: &[Pt], r: R) -> Vec<Vec<Pt>> {
    let near = |u: f64, v: f64, e: f64| (u - e).abs() <= EDGE_RUN_PX && (v - e).abs() <= EDGE_RUN_PX;
    let on_edge =
        |a: Pt, b: Pt| near(a.0, b.0, r.x0) || near(a.0, b.0, r.x1) || near(a.1, b.1, r.y0) || near(a.1, b.1, r.y1);
    let mut out = Vec::new();
    let Some(&first) = chain.first() else { return out };
    let mut run = vec![first];
    for i in 1..chain.len() {
        if on_edge(chain[i - 1], chain[i]) {
            if run.len() > 1 {
                out.push(std::mem::take(&mut run));
            }
            run = vec![chain[i]];
        } else {
            run.push(chain[i]);
        }
    }
    if run.len() > 1 {
        out.push(run);
    }
    out
}

/// `distToRectEdge`: outside, the distance to the rectangle; inside, to its nearest edge.
pub fn dist_to_rect_edge(x: f64, y: f64, r: R) -> f64 {
    let dx = (r.x0 - x).max(0.0).max(x - r.x1);
    let dy = (r.y0 - y).max(0.0).max(y - r.y1);
    if dx > 0.0 || dy > 0.0 {
        return dx.hypot(dy);
    }
    (x - r.x0).min(r.x1 - x).min(y - r.y0).min(r.y1 - y)
}

/// `bayCoastEnds`: the Bay's coast chains' ends that lie on the Bay's edge.
pub fn bay_coast_ends(bay_coast: &[Vec<Pt>]) -> Vec<Pt> {
    let on_edge = |p: Pt| p.0 == 0.0 || p.0 == BAY_W || p.1 == 0.0 || p.1 == BAY_H;
    let mut ends = Vec::new();
    for c in bay_coast.iter().filter(|c| c.len() >= 2) {
        let (a, b) = (c[0], c[c.len() - 1]);
        if on_edge(a) {
            ends.push(a);
        }
        if on_edge(b) && b != a {
            ends.push(b);
        }
    }
    ends
}

fn edge_of(p: Pt) -> Option<char> {
    if p.0 <= 0.0 {
        Some('w')
    } else if p.0 >= BAY_W {
        Some('e')
    } else if p.1 <= 0.0 {
        Some('n')
    } else if p.1 >= BAY_H {
        Some('s')
    } else {
        None
    }
}

/// `stitchToBay`: each chain end on the Bay's edge snapped to the nearest free Bay coast end on the same edge within
/// `reach`; answers the chains and how many ends joined.
pub fn stitch_to_bay(chains: &[Vec<Pt>], ends: &[Pt], reach: f64) -> (Vec<Vec<Pt>>, usize) {
    let mut used = vec![false; ends.len()];
    let mut joined = 0;
    let mut snap = |p: Pt| {
        let Some(e) = edge_of(p) else { return p };
        let mut best: Option<usize> = None;
        let mut bd = reach;
        for (i, f) in ends.iter().enumerate() {
            if used[i] || edge_of(*f) != Some(e) {
                continue;
            }
            let d = (f.0 - p.0).hypot(f.1 - p.1);
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        match best {
            Some(i) => {
                used[i] = true;
                joined += 1;
                ends[i]
            }
            None => p,
        }
    };
    let out = chains
        .iter()
        .map(|c| {
            if c.len() < 2 {
                return c.clone();
            }
            let mut r = c.clone();
            let n = r.len();
            r[0] = snap(r[0]);
            r[n - 1] = snap(r[n - 1]);
            r
        })
        .collect();
    (out, joined)
}

/// `contourSegments`: marching squares over a pixel mask (`[x0, y0, x1, y1]`, half-pixel midpoints), each saddle
/// cut two ways so diagonal land stays apart.
pub fn contour_segments(inside: &dyn Fn(i32, i32) -> bool, w: i32, h: i32) -> Vec<[f64; 4]> {
    let v = |x: i32, y: i32| (x >= 0 && y >= 0 && x < w && y < h && inside(x, y)) as u8;
    let mut segs = Vec::new();
    for y in -1..h {
        for x in -1..w {
            let k = v(x, y) * 8 + v(x + 1, y) * 4 + v(x + 1, y + 1) * 2 + v(x, y + 1);
            let (fx, fy) = (x as f64, y as f64);
            let t = (fx + 1.0, fy + 0.5);
            let r = (fx + 1.5, fy + 1.0);
            let b = (fx + 1.0, fy + 1.5);
            let l = (fx + 0.5, fy + 1.0);
            let mut seg = |p: Pt, q: Pt| segs.push([p.0, p.1, q.0, q.1]);
            match k {
                1 | 14 => seg(l, b),
                2 | 13 => seg(b, r),
                3 | 12 => seg(l, r),
                4 | 11 => seg(t, r),
                6 | 9 => seg(t, b),
                7 | 8 => seg(t, l),
                5 => {
                    seg(t, r);
                    seg(l, b);
                }
                10 => {
                    seg(t, l);
                    seg(b, r);
                }
                _ => {}
            }
        }
    }
    segs
}

/// `chaikinCapped`: Chaikin's corner cut, `passes` times, each cut at most `max_cut` along its leg.
pub fn chaikin_capped(chain: &[Pt], passes: usize, max_cut: f64) -> Vec<Pt> {
    let mut pts = chain.to_vec();
    for _ in 0..passes {
        if pts.len() <= 2 {
            break;
        }
        let closed = pts[0] == pts[pts.len() - 1];
        let src = if closed { &pts[..pts.len() - 1] } else { &pts[..] };
        let m = src.len();
        let q = |a: Pt, b: Pt| {
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            let t = if len > 0.0 { 0.25f64.min(max_cut / len) } else { 0.25 };
            lerp(a, b, t)
        };
        let mut out = Vec::new();
        if closed {
            for i in 0..m {
                let (a, b) = (src[i], src[(i + 1) % m]);
                out.push(q(a, b));
                out.push(q(b, a));
            }
            out.push(out[0]);
        } else {
            out.push(src[0]);
            for i in 0..m - 1 {
                let (a, b) = (src[i], src[i + 1]);
                if i > 0 {
                    out.push(q(a, b));
                }
                if i + 2 < m {
                    out.push(q(b, a));
                }
            }
            out.push(src[m - 1]);
        }
        pts = out;
    }
    pts
}

/// `viewLeavesBay`: the view reaches past the Bay's own ground.
pub fn view_leaves_bay(v: View, paper_w: f64, paper_h: f64) -> bool {
    let s = v.scale;
    v.ox < 0.0 || v.oy < 0.0 || v.ox + paper_w / s > BAY_W || v.oy + paper_h / s > BAY_H
}

/// `onContinent`: zoomed out past CONTINENT_BELOW of the Bay's own fit.
pub fn on_continent(scale: f64, bay_fit: f64) -> bool {
    scale < bay_fit * CONTINENT_BELOW
}

/// `farInBay`: on the Bay's ground and further than `reach` from its edge.
pub fn far_in_bay(x: f64, y: f64, reach: f64) -> bool {
    in_bay(x, y) && x.min(BAY_W - x).min(y).min(BAY_H - y) >= reach
}

/// Arena's kind of a place past the Bay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaKind {
    CityState,
    Town,
    Village,
}

impl ArenaKind {
    /// ARENA_KIND_WORDS.
    pub fn word(self) -> &'static str {
        match self {
            ArenaKind::CityState => "city-state",
            ArenaKind::Town => "town",
            ArenaKind::Village => "village",
        }
    }

    /// The classic dot bucket of its type (ARENA_KIND_TYPES through getPixelColorIndex, no filters): City 11,
    /// Hamlet 12, Village 13.
    pub fn bucket(self) -> u8 {
        match self {
            ArenaKind::CityState => 11,
            ArenaKind::Town => 12,
            ArenaKind::Village => 13,
        }
    }
}

/// A city of the continent's layer.
#[derive(Debug, Clone, PartialEq)]
pub struct TamrielCity {
    pub name: String,
    /// Its province's shown name.
    pub province: String,
    /// Its region's name as the Find box shows it (REGION_NAMES of its theatre, else the province's).
    pub region_name: String,
    pub capital: bool,
    pub kind: Option<ArenaKind>,
    /// Its sheet point (pixel centre).
    pub x: f64,
    pub y: f64,
    /// The world pixel it stands on, where the world stands it.
    pub pixel: Option<(i32, i32)>,
    pub port: bool,
}

impl TamrielCity {
    /// `tamrielCityBucket` without filters: a capital is a city, else its kind's bucket.
    pub fn bucket(&self) -> u8 {
        if self.capital {
            11
        } else {
            self.kind.map_or(12, ArenaKind::bucket)
        }
    }
}

/// A named point (a province's label, a sea's name).
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// A mountain caret: its sheet point, its lattice cell and whether it is a peak.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caret {
    pub x: f64,
    pub y: f64,
    pub ix: i32,
    pub iy: i32,
    pub peak: bool,
}

/// `buildTamrielInk`'s model, in sheet coordinates, already cut to the outside of the Bay and stitched.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TamrielInk {
    pub coast: Vec<Vec<Pt>>,
    pub borders: Vec<Vec<Pt>>,
    pub rivers: Vec<Vec<Pt>>,
    pub carets: Vec<Caret>,
    pub provinces: Vec<Named>,
    pub seas: Vec<Named>,
    pub cities: Vec<TamrielCity>,
    /// The Bay's capitals as the continent names them (REGION-LINES).
    pub bay_capitals: Vec<TamrielCity>,
    /// Paper pixels between caret lattice points per unit of scale (`tamrielFit().ppu * CARET_LATTICE`).
    pub caret_unit: f64,
}

/// `buildTamrielInk`'s cut and stitch over the traced chains: the coast cut outside the Bay, its runs along the
/// Bay's edge dropped, its ends snapped to the Bay's own coast ends; the borders cut outside the Bay.
pub fn cut_and_stitch(
    coast: &[Vec<Pt>],
    borders: &[Vec<Pt>],
    bay_coast: &[Vec<Pt>],
) -> (Vec<Vec<Pt>>, Vec<Vec<Pt>>, usize) {
    let mut cut = Vec::new();
    for c in coast {
        for piece in clip_outside_rect(c, BAY_RECT) {
            cut.extend(drop_edge_runs(&piece, BAY_RECT));
        }
    }
    let (coast, joined) = stitch_to_bay(&cut, &bay_coast_ends(bay_coast), STITCH_REACH);
    let borders = borders.iter().flat_map(|c| clip_outside_rect(c, BAY_RECT)).collect();
    (coast, borders, joined)
}

/// A Find box row: a place's name, its region's name and its world pixel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindRow {
    pub name: String,
    pub region_name: String,
    pub x: i32,
    pub y: i32,
    pub port: bool,
}

/// `tamrielFindRows`: the continent's cities on their pixels. A capital's other named slices (its districts and
/// harbour, from the capitals registry) are the caller's extra rows.
pub fn tamriel_find_rows(ink: &TamrielInk) -> Vec<FindRow> {
    ink.cities
        .iter()
        .map(|c| {
            let (x, y) = c.pixel.unwrap_or((c.x.floor() as i32, c.y.floor() as i32));
            FindRow { name: c.name.clone(), region_name: c.region_name.clone(), x, y, port: c.port }
        })
        .collect()
}

/// `tamrielFoundRows`: places past the Bay the player has found (`(name, region, pixel)`); a Bay pixel is left out.
pub fn tamriel_found_rows(found: &[(String, String, (i32, i32))]) -> Vec<FindRow> {
    found
        .iter()
        .filter(|(_, _, (x, y))| !in_bay(*x as f64, *y as f64))
        .map(|(n, r, (x, y))| FindRow { name: n.clone(), region_name: r.clone(), x: *x, y: *y, port: false })
        .collect()
}

/// `tamrielCityAt`: the city within CITY_HIT_PX (paper) of a sheet point; on the continent only capitals answer.
pub fn tamriel_city_at(
    mx: f64,
    my: f64,
    v: View,
    ink: &TamrielInk,
    continent: bool,
    ports_only: bool,
) -> Option<&TamrielCity> {
    let reach = CITY_HIT_PX / v.scale;
    if far_in_bay(mx, my, reach) {
        return None;
    }
    let mut best = None;
    let mut bd = reach;
    for c in &ink.cities {
        if (continent && !c.capital) || (ports_only && !c.port) {
            continue;
        }
        let d = (c.x - mx).hypot(c.y - my);
        if d < bd {
            bd = d;
            best = Some(c);
        }
    }
    best
}

/// What the land past the Bay is at a sheet point (the land module's province and sea lookups).
pub trait TamrielLand {
    fn province_at(&self, x: f64, y: f64) -> Option<String>;
    fn sea_at(&self, x: f64, y: f64) -> Option<String>;
}

/// What the hover read: on a city, the land or the sea, with its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hover {
    City(String),
    Land(String),
    Sea(String),
}

/// TAMRIEL_TEXT.city: `{province} : {place}`, with ` ({kind})` where the place has a kind.
pub fn city_words(province: &str, place: &str, kind: Option<&str>) -> String {
    match kind {
        Some(k) => format!("{province} : {place} ({k})"),
        None => format!("{province} : {place}"),
    }
}

/// `tamrielHoverAt` (without the countryside's marks): a city first, then past the Bay its land or its sea.
pub fn tamriel_hover_at(
    mx: f64,
    my: f64,
    v: View,
    ink: &TamrielInk,
    land: &dyn TamrielLand,
    continent: bool,
) -> Option<Hover> {
    if let Some(c) = tamriel_city_at(mx, my, v, ink, continent, false) {
        return Some(Hover::City(city_words(&c.province, &c.name, c.kind.map(ArenaKind::word))));
    }
    if in_bay(mx, my) {
        return None;
    }
    if let Some(p) = land.province_at(mx, my) {
        return Some(Hover::Land(p));
    }
    land.sea_at(mx, my).map(Hover::Sea)
}

/// `paintTamrielInk`'s layer under and over the roads: the coast's wash and line, the mountain carets, the rivers,
/// the province lines (a parchment halo under a soft line), the Bay's dashed frame, the cities' glyphs. Answers false
/// (and paints nothing) while the view stays on the Bay. Names are [`tamriel_names`]'s.
pub fn paint_tamriel_ink(c: &mut Canvas, v: View, ink: &TamrielInk, continent: bool) -> bool {
    let (pw, ph) = (c.width as f64, c.height as f64);
    if !view_leaves_bay(v, pw, ph) {
        return false;
    }
    let s = v.scale;
    let visible = |x: f64, y: f64| {
        let (px, py) = to_paper(v, x, y);
        px >= -20.0 && py >= -20.0 && px <= pw + 20.0 && py <= ph + 20.0
    };
    let paper = |ch: &[Pt]| ch.iter().map(|p| to_paper(v, p.0, p.1)).collect::<Vec<_>>();
    let on = |ch: &[Pt]| ch.iter().any(|p| visible(p.0, p.1));
    for ch in ink.coast.iter().filter(|ch| on(ch)) {
        c.stroke(&paper(ch), (s * 1.6).max(3.0), pen::WASH);
    }
    for ch in ink.coast.iter().filter(|ch| on(ch)) {
        c.stroke(&paper(ch), 1.3, pen::LINE);
    }
    let unit = s * ink.caret_unit.max(1e-6);
    let k = (5.0 / unit.max(1e-6)).ceil().max(1.0) as i32;
    let caret = (s * 0.9).clamp(2.5, 7.0);
    for h in ink.carets.iter().filter(|h| h.ix % k == 0 && h.iy % k == 0 && visible(h.x, h.y)) {
        let (x, y) = to_paper(v, h.x, h.y);
        let cr = if h.peak { caret * 1.3 } else { caret };
        c.stroke(&[(x - cr, y + cr * 0.6), (x, y - cr * 0.6), (x + cr, y + cr * 0.6)], 1.0, pen::RELIEF);
    }
    for ch in ink.rivers.iter().filter(|ch| on(ch)) {
        c.stroke(&paper(ch), 1.0, pen::SOFT);
    }
    for ch in ink.borders.iter().filter(|ch| on(ch)) {
        let p = round_corners(&paper(ch), 6.0);
        c.stroke(&p, PROVINCE_HALO, pen::HALO);
        c.stroke(&p, PROVINCE_LINE, pen::SOFT);
    }
    let bay = [(0.0, 0.0), (BAY_W, 0.0), (BAY_W, BAY_H), (0.0, BAY_H), (0.0, 0.0)];
    c.stroke_dashed(&paper(&bay), 1.0, 2.0, 4.0, pen::WASH);
    let cities: Vec<&TamrielCity> =
        if continent { ink.cities.iter().chain(&ink.bay_capitals).collect() } else { ink.cities.iter().collect() };
    for halo in [true, false] {
        for city in cities.iter().filter(|cy| (cy.capital || !continent) && visible(cy.x, cy.y)) {
            let (x, y) = to_paper(v, city.x, city.y);
            crate::ink::paint_glyph(c, mark_kind(city.bucket()), x, y, halo, pen::LINE);
        }
    }
    true
}

/// The continent's text in paper pixels: the cities' names right of their glyphs (on the continent the capitals
/// alone), the provinces' spaced names and the seas' names.
pub fn tamriel_names(v: View, ink: &TamrielInk, paper: (f64, f64), continent: bool) -> Vec<(String, Pt)> {
    let on = |p: Pt| p.0 >= -40.0 && p.1 >= -20.0 && p.0 <= paper.0 + 40.0 && p.1 <= paper.1 + 20.0;
    let mut out = Vec::new();
    let cities: Vec<&TamrielCity> =
        if continent { ink.cities.iter().chain(&ink.bay_capitals).collect() } else { ink.cities.iter().collect() };
    for c in cities.into_iter().filter(|c| c.capital || !continent) {
        let p = to_paper(v, c.x, c.y);
        if on(p) {
            let r = mark_kind(c.bucket()).reach() + 4.0;
            out.push((c.name.clone(), (p.0 + r, p.1 - 5.0)));
        }
    }
    for n in &ink.provinces {
        let p = to_paper(v, n.x, n.y);
        if on(p) && !in_bay(n.x, n.y) {
            out.push((spaced_name(&n.name), p));
        }
    }
    for n in &ink.seas {
        let p = to_paper(v, n.x, n.y);
        if on(p) {
            out.push((n.name.clone(), p));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_through_the_bay_keeps_its_two_outside_halves() {
        let pieces = clip_outside_rect(&[(-10.0, 250.0), (1010.0, 250.0)], BAY_RECT);
        assert_eq!(pieces, vec![vec![(-10.0, 250.0), (0.0, 250.0)], vec![(1000.0, 250.0), (1010.0, 250.0)]]);
    }

    #[test]
    fn a_ring_round_the_bay_stays_whole() {
        let ring = [(-5.0, -5.0), (1005.0, -5.0), (1005.0, 505.0), (-5.0, 505.0), (-5.0, -5.0)];
        assert_eq!(clip_outside_rect(&ring, BAY_RECT).len(), 1);
    }

    #[test]
    fn ends_snap_only_on_their_own_edge() {
        let (out, n) = stitch_to_bay(&[vec![(0.0, 100.0), (-50.0, 100.0)]], &[(0.0, 120.0), (10.0, 0.0)], 64.0);
        assert_eq!(n, 1);
        assert_eq!(out[0][0], (0.0, 120.0));
    }

    #[test]
    fn a_single_pixel_contours_into_four_segments() {
        let segs = contour_segments(&|x, y| x == 0 && y == 0, 1, 1);
        assert_eq!(segs.len(), 4);
    }

    #[test]
    fn a_far_place_past_the_bay_is_found_and_a_bay_place_is_not() {
        let rows = tamriel_found_rows(&[
            ("Helbenar".into(), "Elsweyr".into(), (1900, -300)),
            ("Daggerfall".into(), "Daggerfall".into(), (200, 300)),
        ]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].x, 1900);
        assert!(dfo_intent::world_pixel_ok(rows[0].x) && dfo_intent::world_pixel_ok(rows[0].y));
    }
}
