//! A road's or a track's bridge over a river (`src/world/road/bridgeModels.js`, and `src/world/road/roadBridges.js`'s
//! BRIDGE kinds, bridgeShape and bridgeFrame): a stone bridge of arches and parapets, or a timber one on trestles, in
//! its pixel's own frame, at vanilla's texel density. Where the crossings are is the waters' law's; it is the input.

use crate::makers::js::hypot;
use crate::makers::meshkit::{vanilla_texels, MeshBuilder, Model, Tex, CAPITAL_TEXEL_METRES, V3};
use crate::makers::paint::CAPITAL_ARCHIVE;

/// capitalShapes.js CAPITAL_ART: the bridge's stone and the track's timber.
const STONE: Tex = [CAPITAL_ARCHIVE, 4];
const TIMBER: Tex = [CAPITAL_ARCHIVE, 8];
/// The arches' springing over the water (m).
pub const SPRING: f64 = 0.4;
/// A road's arch drawn in this many straight runs.
const ARCH_STEPS: u32 = 8;
/// A map pixel's side (m).
const PIXEL_M: f64 = 819.2;

/// One kind's measures (roadBridges.js BRIDGE.road / BRIDGE.track), metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub width: f64,
    pub clearance: f64,
    pub deck: f64,
    pub bank: f64,
    pub ramp: f64,
    pub span: f64,
    pub pier: f64,
    pub parapet: f64,
    pub wall: f64,
    pub foot: f64,
}

/// BRIDGE.road: stone, as wide as the road.
pub const ROAD: Kind = Kind {
    width: 12.8,
    clearance: 4.5,
    deck: 1.0,
    bank: 4.0,
    ramp: 8.0,
    span: 26.0,
    pier: 2.4,
    parapet: 1.1,
    wall: 0.5,
    foot: 2.5,
};
/// BRIDGE.track: timber, a cart's width.
pub const TRACK: Kind = Kind {
    width: 4.8,
    clearance: 2.5,
    deck: 0.4,
    bank: 2.0,
    ramp: 8.0,
    span: 6.0,
    pier: 0.35,
    parapet: 1.0,
    wall: 0.2,
    foot: 1.5,
};
/// BRIDGE.fordMax and BRIDGE.minSine.
pub const FORD_MAX: f64 = 4.0 * 6.4;
pub const MIN_SINE: f64 = 0.35;

/// A crossing (crossingsOf's): the point in Bay pixels (y south), the line's unit heading, the sine it meets the river
/// at, the river's width and level (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub road: bool,
    pub x: f64,
    pub y: f64,
    pub ux: f64,
    pub uy: f64,
    pub sin: f64,
    pub width: f64,
    pub level: f64,
}

/// bridgeShape: a crossing with its half length over the water, its deck's top, the abutments' and the ramps' feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bridge {
    pub c: Crossing,
    pub half: f64,
    pub deck: f64,
    pub abut: f64,
    pub reach: f64,
}

impl Bridge {
    pub fn new(c: Crossing) -> Self {
        let k = kind_of(c.road);
        let half = c.width / MIN_SINE.max(c.sin) / 2.0;
        let deck = c.level + k.clearance + k.deck;
        Self { c, half, deck, abut: half + k.bank, reach: half + k.bank + (deck - c.level) * k.ramp }
    }
    fn kind(&self) -> Kind {
        kind_of(self.c.road)
    }
}

fn kind_of(road: bool) -> Kind {
    if road {
        ROAD
    } else {
        TRACK
    }
}

/// bridgeFrame: the line's middle in pixel (px, py)'s frame and its heading there (cx, cz, ax, az).
pub fn bridge_frame(b: &Bridge, px: f64, py: f64) -> [f64; 4] {
    [(b.c.x - px) * PIXEL_M, (py + 1.0 - b.c.y) * PIXEL_M, b.c.ux, -b.c.uy]
}

/// deckTop: the deck's top at `s` along the line: level on its length, its ramps down to the river's level.
pub fn deck_top(b: &Bridge, s: f64) -> f64 {
    let a = s.abs();
    if a <= b.abut {
        b.deck
    } else if a >= b.reach {
        b.c.level
    } else {
        b.deck - (a - b.abut) / b.kind().ramp
    }
}

/// openings: the openings over the water along the line, none longer than the kind's span, its piers between.
pub fn openings(b: &Bridge) -> Vec<[f64; 2]> {
    let k = b.kind();
    let l = 2.0 * b.half;
    let n = ((l + k.pier) / (k.span + k.pier)).ceil().max(1.0);
    let o = (l - (n - 1.0) * k.pier) / n;
    (0..n as u32)
        .map(|i| {
            let a = -b.half + i as f64 * (o + k.pier);
            [a, a + o]
        })
        .collect()
}

fn normal_of(p0: V3, p1: V3, p3: V3, hint: V3) -> V3 {
    let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v = [p3[0] - p0[0], p3[1] - p0[1], p3[2] - p0[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = hypot(&n);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let n = [n[0] / l, n[1] / l, n[2] / l];
    if n[0] * hint[0] + n[1] * hint[1] + n[2] * hint[2] < 0.0 {
        [-n[0], -n[1], -n[2]]
    } else {
        n
    }
}

fn quad_area(p0: V3, p1: V3, p2: V3, p3: V3) -> f64 {
    hypot(&[p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]]) * hypot(&[p3[0] - p1[0], p3[1] - p1[1], p3[2] - p1[2]])
}

/// A timber's box from p0 to p1 (its centre line), `w` wide across `side` and `h` deep.
fn beam(mb: &mut MeshBuilder, p0: V3, p1: V3, w: f64, h: f64, side: V3) {
    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let l = hypot(&d);
    if l < 1e-6 {
        return;
    }
    let a = [d[0] / l, d[1] / l, d[2] / l];
    let dot = side[0] * a[0] + side[1] * a[1] + side[2] * a[2];
    let u = [side[0] - dot * a[0], side[1] - dot * a[1], side[2] - dot * a[2]];
    let ul = hypot(&u);
    if ul < 1e-6 {
        return;
    }
    let u = [u[0] / ul, u[1] / ul, u[2] / ul];
    let v = [a[1] * u[2] - a[2] * u[1], a[2] * u[0] - a[0] * u[2], a[0] * u[1] - a[1] * u[0]];
    let c = |p: V3, su: f64, sv: f64| {
        [
            p[0] + (su * w * u[0]) / 2.0 + (sv * h * v[0]) / 2.0,
            p[1] + (su * w * u[1]) / 2.0 + (sv * h * v[1]) / 2.0,
            p[2] + (su * w * u[2]) / 2.0 + (sv * h * v[2]) / 2.0,
        ]
    };
    for (su, sv, n) in
        [(1.0, 0.0, u), (-1.0, 0.0, [-u[0], -u[1], -u[2]]), (0.0, 1.0, v), (0.0, -1.0, [-v[0], -v[1], -v[2]])]
    {
        let q = |o: f64| if su != 0.0 { (su, o) } else { (o, sv) };
        let ((a0, b0), (a1, b1)) = (q(-1.0), q(1.0));
        mb.quad(TIMBER, c(p0, a0, b0), c(p1, a0, b0), c(p1, a1, b1), c(p0, a1, b1), n);
    }
    for (p, n) in [(p0, [-a[0], -a[1], -a[2]]), (p1, a)] {
        mb.quad(TIMBER, c(p, -1.0, -1.0), c(p, 1.0, -1.0), c(p, 1.0, 1.0), c(p, -1.0, 1.0), n);
    }
}

/// buildBridgeMesh: the bridge's mesh in pixel (px, py)'s frame and its box [x0, y0, z0, x1, y1, z1].
pub fn build_bridge_mesh(b: &Bridge, px: f64, py: f64) -> (Model, [f64; 6]) {
    let [cx, cz, ax, az] = bridge_frame(b, px, py);
    let (road, k) = (b.c.road, b.kind());
    let (nx, nz) = (-az, ax);
    let p = |s: f64, n: f64, y: f64| [cx + s * ax + n * nx, y, cz + s * az + n * nz];
    let (along, across, up) = ([ax, 0.0, az], [nx, 0.0, nz], [0.0, 1.0, 0.0]);
    let mut mb = MeshBuilder::new();
    let face = |mb: &mut MeshBuilder, tex: Tex, p0: V3, p1: V3, p2: V3, p3: V3, hint: V3| {
        if quad_area(p0, p1, p2, p3) > 1e-6 {
            mb.quad(tex, p0, p1, p2, p3, normal_of(p0, p1, p3, hint));
        }
    };
    let (hw, bed) = (k.width / 2.0, b.c.level - k.foot);
    let ops = openings(b);
    let mut ss = vec![-b.reach, -b.abut, b.abut, b.reach];
    let cuts = if road { ARCH_STEPS } else { 1 };
    for &[a, c] in &ops {
        for i in 0..=cuts {
            ss.push(a + ((c - a) * i as f64) / cuts as f64);
        }
    }
    // a Set's values in insertion order, then sorted
    let mut s_: Vec<f64> = Vec::new();
    for v in ss {
        if !s_.contains(&v) {
            s_.push(v);
        }
    }
    s_.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal)); // NaN: no panic, as JS's sort
    let s = s_;
    let top = |x: f64| deck_top(b, x);
    if road {
        let (crown, spring) = (b.c.level + k.clearance, b.c.level + SPRING);
        let arch_at = |x: f64| {
            for &[a, c] in &ops {
                if x >= a - 1e-9 && x <= c + 1e-9 {
                    let t = (2.0 * (x - a)) / (c - a) - 1.0;
                    return spring + (crown - spring) * (1.0 - t * t);
                }
            }
            bed
        };
        for side in [-1.0, 1.0] {
            for i in 0..s.len().saturating_sub(1) {
                let (s0, s1) = (s[i], s[i + 1]);
                let mid = (s0 + s1) / 2.0;
                let in_water = ops.iter().any(|&[a, c]| mid > a && mid < c);
                let (b0, b1) = if in_water { (arch_at(s0), arch_at(s1)) } else { (bed, bed) };
                face(
                    &mut mb,
                    STONE,
                    p(s0, side * hw, b0),
                    p(s1, side * hw, b1),
                    p(s1, side * hw, top(s1) + k.parapet),
                    p(s0, side * hw, top(s0) + k.parapet),
                    [side * nx, 0.0, side * nz],
                );
                let inner = side * (hw - k.wall);
                face(
                    &mut mb,
                    STONE,
                    p(s0, inner, top(s0)),
                    p(s1, inner, top(s1)),
                    p(s1, inner, top(s1) + k.parapet),
                    p(s0, inner, top(s0) + k.parapet),
                    [-side * nx, 0.0, -side * nz],
                );
                face(
                    &mut mb,
                    STONE,
                    p(s0, inner, top(s0) + k.parapet),
                    p(s1, inner, top(s1) + k.parapet),
                    p(s1, side * hw, top(s1) + k.parapet),
                    p(s0, side * hw, top(s0) + k.parapet),
                    up,
                );
            }
            for e in [-1.0, 1.0] {
                face(
                    &mut mb,
                    STONE,
                    p(e * b.reach, side * (hw - k.wall), b.c.level),
                    p(e * b.reach, side * hw, b.c.level),
                    p(e * b.reach, side * hw, b.c.level + k.parapet),
                    p(e * b.reach, side * (hw - k.wall), b.c.level + k.parapet),
                    [e * ax, 0.0, e * az],
                );
            }
        }
        let w = hw - k.wall;
        for i in 0..s.len().saturating_sub(1) {
            let (s0, s1) = (s[i], s[i + 1]);
            face(&mut mb, STONE, p(s0, -w, top(s0)), p(s1, -w, top(s1)), p(s1, w, top(s1)), p(s0, w, top(s0)), up);
        }
        for &[a, c] in &ops {
            for i in 0..ARCH_STEPS {
                let s0 = a + ((c - a) * i as f64) / ARCH_STEPS as f64;
                let s1 = a + ((c - a) * (i + 1) as f64) / ARCH_STEPS as f64;
                face(
                    &mut mb,
                    STONE,
                    p(s0, -hw, arch_at(s0)),
                    p(s1, -hw, arch_at(s1)),
                    p(s1, hw, arch_at(s1)),
                    p(s0, hw, arch_at(s0)),
                    [0.0, -1.0, 0.0],
                );
            }
            face(&mut mb, STONE, p(a, -hw, bed), p(a, hw, bed), p(a, hw, spring), p(a, -hw, spring), along);
            face(&mut mb, STONE, p(c, -hw, bed), p(c, hw, bed), p(c, hw, spring), p(c, -hw, spring), [-ax, 0.0, -az]);
        }
    } else {
        let t = k.deck;
        for i in 0..s.len().saturating_sub(1) {
            let (s0, s1) = (s[i], s[i + 1]);
            let (y0, y1) = (top(s0), top(s1));
            face(&mut mb, TIMBER, p(s0, -hw, y0), p(s1, -hw, y1), p(s1, hw, y1), p(s0, hw, y0), up);
            face(
                &mut mb,
                TIMBER,
                p(s0, -hw, y0 - t),
                p(s1, -hw, y1 - t),
                p(s1, hw, y1 - t),
                p(s0, hw, y0 - t),
                [0.0, -1.0, 0.0],
            );
            for side in [-1.0, 1.0] {
                face(
                    &mut mb,
                    TIMBER,
                    p(s0, side * hw, y0 - t),
                    p(s1, side * hw, y1 - t),
                    p(s1, side * hw, y1),
                    p(s0, side * hw, y0),
                    [side * nx, 0.0, side * nz],
                );
            }
        }
        let bents = (((2.0 * b.reach) / k.span).ceil() as u32 + 1).max(2);
        for j in 0..bents {
            let x = -b.reach + (2.0 * b.reach * j as f64) / (bents - 1) as f64;
            let y = top(x);
            for side in [-1.0, 1.0] {
                let n = side * (hw - k.pier / 2.0);
                if y - t > bed + 0.05 {
                    beam(&mut mb, p(x, n, bed), p(x, n, y - t), k.pier, k.pier, along);
                }
                beam(&mut mb, p(x, n, y), p(x, n, y + k.parapet), k.pier * 0.7, k.pier * 0.7, along);
            }
            if y - t > bed + 0.05 {
                let cap = y - t - k.pier / 2.0;
                beam(&mut mb, p(x, -hw, cap), p(x, hw, cap), k.pier, k.pier, along);
            }
        }
        for side in [-1.0, 1.0] {
            let n = side * (hw - k.pier / 2.0);
            for h in [k.parapet, k.parapet / 2.0] {
                for i in 0..s.len().saturating_sub(1) {
                    let (a, c) = (s[i], s[i + 1]);
                    beam(&mut mb, p(a, n, top(a) + h), p(c, n, top(c) + h), k.pier * 0.6, k.pier * 0.6, across);
                }
            }
        }
    }
    let m = vanilla_texels(mb.build(), CAPITAL_TEXEL_METRES);
    let mut bx = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for v in m.positions.chunks_exact(3) {
        for a in 0..3 {
            bx[a] = bx[a].min(v[a] as f64);
            bx[3 + a] = bx[3 + a].max(v[a] as f64);
        }
    }
    (m, bx)
}
