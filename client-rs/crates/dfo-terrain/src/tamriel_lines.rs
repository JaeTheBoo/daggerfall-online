//! src/world/tamriel/tamrielLines.js: every coast and every border past the Bay as the smooth land law draws it, at the
//! map's own pixel. A line's points lie on the edges between map pixels' centres whose labels differ, each found by
//! halving the edge [`LINE_BISECT`] times against the law (a coast's by the land's side, a border's by the two provinces'
//! distances), joined across each square of four centres as the marching cases join them; three labels and more meet at
//! a junction. The held map's coasts and borders and Cyrodiil's zone line are these lines.
//!
//! The JS walks the continent in steps an idle job advances; here [`LawLines::all`] walks it whole (the same pieces).

use std::collections::HashMap;

use crate::tamriel_land::{Fit, LandLaw, Trace};

/// Halvings of an edge between two centres: its crossing to 1 / 1024 of a map pixel.
pub const LINE_BISECT: usize = 10;

/// A map pixel's key (negative included).
fn pk(x: i64, y: i64) -> i64 {
    (x + 32768) * 65536 + (y + 32768)
}
const EAST: i64 = 0;
const SOUTH: i64 = 1;
const MIDDLE: i64 = 2;
const SECOND: i64 = 3;

/// A square's end ids (its top-left pixel (bx, by)): its four edges', its meeting point's and its second's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquareEnds {
    pub top: i64,
    pub right: i64,
    pub bottom: i64,
    pub left: i64,
    pub mid: i64,
    pub second: i64,
}

/// squareEnds.
pub fn square_ends(bx: i64, by: i64) -> SquareEnds {
    let k = pk(bx, by) * 4;
    SquareEnds {
        top: k + EAST,
        right: pk(bx + 1, by) * 4 + SOUTH,
        bottom: pk(bx, by + 1) * 4 + EAST,
        left: k + SOUTH,
        mid: k + MIDDLE,
        second: k + SECOND,
    }
}

/// What a piece divides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Coast,
    Border,
}

/// A piece: its ends' ids, what it divides, the pair of labels (low * 16 + high) and two map pixels it divides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub a: i64,
    pub b: i64,
    pub kind: Kind,
    pub pair: u8,
    pub side: [i64; 4],
}

/// A square of four map pixels with a line: its top-left pixel, its labels (a, b, c, d round it) and its pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct Square {
    pub bx: i64,
    pub by: i64,
    pub l: [u8; 4],
    pub segs: Vec<Seg>,
}

#[derive(Clone, Copy)]
struct Edge {
    id: i64,
    p: u8,
    q: u8,
    side: [i64; 4],
}

/// lawLines: the law's lines on a trace at a fit. Labels, squares and points are made as asked and kept.
pub struct LawLines<'a> {
    law: &'a LandLaw,
    trace: &'a Trace,
    fit: Fit,
    labels: HashMap<(i64, i64), u8>,
    squares: HashMap<(i64, i64), Option<usize>>,
    records: Vec<Square>,
    /// Every end's place (map coordinates), by id.
    pub points: HashMap<i64, (f64, f64)>,
}

fn pair_of(p: u8, q: u8) -> u8 {
    if p < q {
        p * 16 + q
    } else {
        q * 16 + p
    }
}

fn kind_of(p: u8, q: u8) -> Kind {
    if p == 0 || q == 0 {
        Kind::Coast
    } else {
        Kind::Border
    }
}

impl<'a> LawLines<'a> {
    pub fn new(law: &'a LandLaw, trace: &'a Trace, fit: Fit) -> Self {
        LawLines {
            law,
            trace,
            fit,
            labels: HashMap::new(),
            squares: HashMap::new(),
            records: Vec::new(),
            points: HashMap::new(),
        }
    }

    fn pic(&self, x: f64, y: f64) -> (f64, f64) {
        ((x + self.fit.ox) / self.fit.ppu, (y + self.fit.oy) / self.fit.ppu)
    }

    /// A map pixel's label (its centre's).
    pub fn label(&mut self, bx: i64, by: i64) -> u8 {
        if let Some(&v) = self.labels.get(&(bx, by)) {
            return v;
        }
        let (x, y) = self.pic(bx as f64 + 0.5, by as f64 + 0.5);
        let v = self.law.label_at(x, y);
        self.labels.insert((bx, by), v);
        v
    }

    /// An edge's crossing from pixel (ax, ay)'s centre (label p) toward its neighbour (dx, dy) away (label q).
    #[allow(clippy::too_many_arguments)]
    fn crossing(&mut self, id: i64, ax: i64, ay: i64, dx: f64, dy: f64, p: u8, q: u8) {
        if self.points.contains_key(&id) {
            return;
        }
        let (coast, land_first) = (p == 0 || q == 0, p != 0);
        let (mut lo, mut hi) = (0.0, 1.0);
        let (cx, cy) = (ax as f64 + 0.5, ay as f64 + 0.5);
        for _ in 0..LINE_BISECT {
            let t = (lo + hi) / 2.0;
            let (x, y) = self.pic(cx + dx * t, cy + dy * t);
            let same =
                if coast { self.law.land_side_at(x, y) == land_first } else { self.law.province_lead_at(x, y, p, q) };
            if same {
                lo = t;
            } else {
                hi = t;
            }
        }
        let t = (lo + hi) / 2.0;
        self.points.insert(id, (cx + dx * t, cy + dy * t));
    }

    /// The point on the chord between crossings `i` and `j` where labels l1's and l2's own distances are equal.
    fn on_chord(&self, i: i64, j: i64, l1: u8, l2: u8) -> (f64, f64) {
        let (a, b) = (self.points[&i], self.points[&j]);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..LINE_BISECT {
            let t = (lo + hi) / 2.0;
            let (x, y) = self.pic(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if self.law.province_lead_at(x, y, l1, l2) {
                lo = t;
            } else {
                hi = t;
            }
        }
        let t = (lo + hi) / 2.0;
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }

    /// Where the lines meet in a square of three labels and more: a border on the coast's chord, else the crossings'
    /// middle.
    fn junction(&self, e: &[Edge]) -> (f64, f64) {
        let coast: Vec<&Edge> = e.iter().filter(|e| e.p == 0 || e.q == 0).collect();
        if coast.len() == 2 && e.len() == 3 {
            let l1 = if coast[0].p != 0 { coast[0].p } else { coast[0].q };
            let l2 = if coast[1].p != 0 { coast[1].p } else { coast[1].q };
            if l1 != l2 {
                return self.on_chord(coast[0].id, coast[1].id, l1, l2);
            }
        }
        let n = e.len() as f64;
        let (mut sx, mut sy) = (0.0, 0.0);
        for x in e {
            let p = self.points[&x.id];
            sx += p.0;
            sy += p.1;
        }
        (sx / n, sy / n)
    }

    /// A square's record (its top-left (bx, by)), made once, or None where one label holds it.
    pub fn square(&mut self, bx: i64, by: i64) -> Option<&Square> {
        if let Some(r) = self.squares.get(&(bx, by)) {
            return r.map(|i| &self.records[i]);
        }
        let (a, b, c, d) =
            (self.label(bx, by), self.label(bx + 1, by), self.label(bx + 1, by + 1), self.label(bx, by + 1));
        if a == b && a == c && a == d {
            self.squares.insert((bx, by), None);
            return None;
        }
        let ends = square_ends(bx, by);
        let SquareEnds { top, right, bottom, left, mid, second } = ends;
        let mut e: Vec<Edge> = Vec::new();
        if a != b {
            self.crossing(top, bx, by, 1.0, 0.0, a, b);
            e.push(Edge { id: top, p: a, q: b, side: [bx, by, bx + 1, by] });
        }
        if b != c {
            self.crossing(right, bx + 1, by, 0.0, 1.0, b, c);
            e.push(Edge { id: right, p: b, q: c, side: [bx + 1, by, bx + 1, by + 1] });
        }
        if d != c {
            self.crossing(bottom, bx, by + 1, 1.0, 0.0, d, c);
            e.push(Edge { id: bottom, p: d, q: c, side: [bx, by + 1, bx + 1, by + 1] });
        }
        if a != d {
            self.crossing(left, bx, by, 0.0, 1.0, a, d);
            e.push(Edge { id: left, p: a, q: d, side: [bx, by, bx, by + 1] });
        }
        let edge = |i: i64| *e.iter().find(|x| x.id == i).unwrap();
        let mut segs = Vec::new();
        let piece = |segs: &mut Vec<Seg>, i: i64, j: i64, x: Edge| {
            segs.push(Seg { a: i, b: j, kind: kind_of(x.p, x.q), pair: pair_of(x.p, x.q), side: x.side })
        };
        let distinct = 1 + (b != a) as u8 + (c != a && c != b) as u8 + (d != a && d != b && d != c) as u8;
        let twice: i32 = if distinct == 3 && (a == c || b == d) { (if a == c { a } else { b }) as i32 } else { -1 };
        let m: i32 = if twice >= 0 || (distinct == 2 && e.len() == 4) {
            let (x, y) = self.pic((bx + 1) as f64, (by + 1) as f64);
            self.law.label_at(x, y) as i32
        } else {
            -1
        };
        if twice >= 0 && m == twice {
            let pairs = if a == c { [(top, right), (left, bottom)] } else { [(top, left), (right, bottom)] };
            for (i, j) in pairs {
                piece(&mut segs, i, j, edge(i));
            }
        } else if twice >= 0 {
            let (y, z, pairs) =
                if a == c { (b, d, [(top, left), (right, bottom)]) } else { (a, c, [(top, right), (left, bottom)]) };
            let ids = [mid, second];
            for (k, (i, j)) in pairs.into_iter().enumerate() {
                if !self.points.contains_key(&ids[k]) {
                    let p = self.on_chord(i, j, y, z);
                    self.points.insert(ids[k], p);
                }
                piece(&mut segs, i, ids[k], edge(i));
                piece(&mut segs, j, ids[k], edge(j));
            }
            let side = if a == c { [bx + 1, by, bx, by + 1] } else { [bx, by, bx + 1, by + 1] };
            piece(&mut segs, mid, second, Edge { id: 0, p: y, q: z, side });
        } else if distinct >= 3 {
            if !self.points.contains_key(&mid) {
                let p = self.junction(&e);
                self.points.insert(mid, p);
            }
            for x in &e {
                piece(&mut segs, x.id, mid, *x);
            }
        } else if e.len() == 2 {
            piece(&mut segs, e[0].id, e[1].id, e[0]);
        } else if m == a as i32 {
            // a saddle: the law at the square's middle says which pair is joined
            piece(&mut segs, top, right, edge(top));
            piece(&mut segs, left, bottom, edge(left));
        } else {
            piece(&mut segs, top, left, edge(top));
            piece(&mut segs, right, bottom, edge(right));
        }
        self.records.push(Square { bx, by, l: [a, b, c, d], segs });
        self.squares.insert((bx, by), Some(self.records.len() - 1));
        self.records.last()
    }

    /// The whole continent's walk: every square with a line, in the walk's order (the picture's squares of mixed
    /// centres, each one's map squares row by row), and their pieces.
    pub fn all(&mut self) -> (Vec<Square>, Vec<Seg>) {
        let (big_w, plab) = (self.law.big_w as i64, self.law.label.clone());
        let pad = (big_w - self.trace.w as i64) / 2;
        let Fit { ox, oy, ppu } = self.fit;
        let mut seen = std::collections::HashSet::new();
        let mut order: Vec<usize> = Vec::new();
        for sy in -1..self.trace.h as i64 {
            for sx in -1..self.trace.w as i64 {
                let i = ((sy + pad) * big_w + sx + pad) as usize;
                let a = plab[i];
                if a == plab[i + 1] && a == plab[i + big_w as usize] && a == plab[i + big_w as usize + 1] {
                    continue;
                }
                let (x0, y0) = ((sx as f64 + 0.5) * ppu - ox, (sy as f64 + 0.5) * ppu - oy);
                let (x1, y1) = ((sx as f64 + 1.5) * ppu - ox, (sy as f64 + 1.5) * ppu - oy);
                let (bx0, bx1) = (x0.floor() as i64 - 1, x1.ceil() as i64);
                let (by0, by1) = (y0.floor() as i64 - 1, y1.ceil() as i64);
                for by in by0..=by1 {
                    for bx in bx0..=bx1 {
                        let l = self.label(bx, by);
                        if self.label(bx + 1, by) == l && self.label(bx, by + 1) == l && self.label(bx + 1, by + 1) == l
                        {
                            continue;
                        }
                        self.square(bx, by);
                        if let Some(Some(r)) = self.squares.get(&(bx, by)) {
                            if seen.insert(*r) {
                                order.push(*r);
                            }
                        }
                    }
                }
            }
        }
        let squares: Vec<Square> = order.iter().map(|&r| self.records[r].clone()).collect();
        let segs = squares.iter().flat_map(|s| s.segs.iter().copied()).collect();
        (squares, segs)
    }
}

/// linkPieces: the pieces linked into chains (map coordinates) - each run from an end no other piece continues to the
/// next such end, then each closed ring with its first point again last. In the pieces' own order.
pub fn link_pieces(segs: &[Seg], points: &HashMap<i64, (f64, f64)>) -> Vec<Vec<(f64, f64)>> {
    // the ends in the order first met (the JS's Map), each with its pieces
    let mut slot: HashMap<i64, usize> = HashMap::new();
    let mut at: Vec<(i64, Vec<usize>)> = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        for id in [s.a, s.b] {
            match slot.get(&id) {
                Some(&k) => at[k].1.push(i),
                None => {
                    slot.insert(id, at.len());
                    at.push((id, vec![i]));
                }
            }
        }
    }
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    let mut walk = |i: usize, from: i64, used: &mut Vec<bool>| {
        let mut ids = vec![from];
        let (mut cur, mut end) = (i as i64, from);
        while cur >= 0 && !used[cur as usize] {
            let c = cur as usize;
            used[c] = true;
            let s = segs[c];
            let next = if s.a == end { s.b } else { s.a };
            ids.push(next);
            end = next;
            let list = slot.get(&next).map_or(&[][..], |&k| &at[k].1[..]);
            // continue only through an end two pieces share
            cur = if list.len() == 2 { (if list[0] == c { list[1] } else { list[0] }) as i64 } else { -1 };
        }
        chains.push(ids.iter().map(|id| points[id]).collect::<Vec<_>>());
    };
    for (id, list) in &at {
        if list.len() != 2 {
            for &i in list {
                if !used[i] {
                    walk(i, *id, &mut used);
                }
            }
        }
    }
    for i in 0..segs.len() {
        if !used[i] {
            walk(i, segs[i].a, &mut used);
        }
    }
    chains
}
