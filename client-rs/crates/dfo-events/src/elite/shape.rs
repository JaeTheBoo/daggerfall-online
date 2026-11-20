//! A blow's shapes on the ground, ported from `src/net/eliteGates/egShape.js`: the stamps the relay sends (disc, lane,
//! cone, ring, all, out), whether a point stands in one, the polygon tests the fight floors use, a blow's verdict and
//! the order the client draws blows in. The dragon and the Sky-Ketch share these.

use dfo_motor::jsmath;
use serde_json::{json, Value};

/// How fast a body escapes a shape, in metres a second (the walk at the escape's pace).
pub const EG_ESCAPE_MPS: f64 = (40.0 + 150.0) / 39.5 * (1.35 + 20.0 / 200.0);
/// The seconds a body takes to start moving out.
pub const EG_REACT_S: f64 = 0.5;
/// The narrowest shape a blow may draw, in metres.
pub const EG_WIDTH_MIN: f64 = 4.0;
/// The most blows the client draws at once.
pub const EG_SHAPES_DRAWN_MAX: usize = 24;
/// The most stamps one blow carries.
pub const EG_STAMPS_MAX: usize = 10;
/// The most blows a fight keeps in flight.
pub const EG_BLOWS_MAX: usize = 32;
/// The gap a chained blow keeps after the last one's floor.
pub const EG_CHAIN_PAD_MS: f64 = 300.0;
/// The shortest gap between chained blows.
pub const EG_CHAIN_MIN_MS: f64 = 1000.0;
/// The longest outline a blow shows before its windup.
pub const EG_OUTLINE_MAX_MS: f64 = 30_000.0;

const DEG: f64 = std::f64::consts::PI / 180.0;

/// An angle wrapped into -pi..pi, the way the JS `%` does it.
pub(crate) fn wrap(a: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let mut x = (a + pi) % (2.0 * pi);
    if x < 0.0 {
        x += 2.0 * pi;
    }
    x - pi
}

/// `Math.round` with its sign: a value from -0.5 up to 0 rounds to -0, as the JS writes it on the wire.
pub(crate) fn round(x: f64) -> f64 {
    let r = crate::js::round(x);
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}

/// A number rounded to centimetres.
pub(crate) fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// A stamp: one shape of a blow, as the wire carries it (`["d", x, z, r]` and so on).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A disc: centre and radius.
    Disc { x: f64, z: f64, r: f64 },
    /// A lane from a to b, `w` wide.
    Lane { ax: f64, az: f64, bx: f64, bz: f64, w: f64 },
    /// A cone from a point, facing `yaw` (radians), `r` long and `arc` degrees wide.
    Cone { x: f64, z: f64, yaw: f64, r: f64, arc: f64 },
    /// A ring between two radii.
    Ring { x: f64, z: f64, r0: f64, r1: f64 },
    /// The whole floor.
    All,
    /// Everywhere outside the havens (`[x, z, r]` each).
    Out(Vec<[f64; 3]>),
}

impl Shape {
    /// Reads a wire stamp. Missing numbers read as NaN, as the JS reads `undefined` in a sum.
    pub fn from_json(v: &Value) -> Option<Shape> {
        let a = v.as_array()?;
        let n = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        Some(match a.first()?.as_str()? {
            "d" => Shape::Disc { x: n(1), z: n(2), r: n(3) },
            "l" => Shape::Lane { ax: n(1), az: n(2), bx: n(3), bz: n(4), w: n(5) },
            "c" => Shape::Cone { x: n(1), z: n(2), yaw: n(3), r: n(4), arc: n(5) },
            "r" => Shape::Ring { x: n(1), z: n(2), r0: n(3), r1: n(4) },
            "a" => Shape::All,
            "h" => Shape::Out(
                a[1..]
                    .chunks(3)
                    .map(|c| [0, 1, 2].map(|i| c.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN)))
                    .collect(),
            ),
            _ => return None,
        })
    }

    /// The stamp as the wire carries it.
    pub fn to_json(&self) -> Value {
        match self {
            Shape::Disc { x, z, r } => json!(["d", x, z, r]),
            Shape::Lane { ax, az, bx, bz, w } => json!(["l", ax, az, bx, bz, w]),
            Shape::Cone { x, z, yaw, r, arc } => json!(["c", x, z, yaw, r, arc]),
            Shape::Ring { x, z, r0, r1 } => json!(["r", x, z, r0, r1]),
            Shape::All => json!(["a"]),
            Shape::Out(h) => {
                let mut v = vec![json!("h")];
                for q in h {
                    v.extend(q.iter().map(|x| json!(x)));
                }
                Value::Array(v)
            }
        }
    }

    /// The point a blow's distance is measured from (`near` in `egShapeOrder`): discs, cones and rings by their centre.
    fn centre(&self) -> Option<(f64, f64)> {
        match self {
            Shape::Disc { x, z, .. } | Shape::Cone { x, z, .. } | Shape::Ring { x, z, .. } => Some((*x, *z)),
            _ => None,
        }
    }
}

/// `segDist`: a point's distance from the segment a-b.
pub fn seg_dist(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (dx, dz) = (bx - ax, bz - az);
    let l = dx * dx + dz * dz;
    let t = if l > 0.0 { (((px - ax) * dx + (pz - az) * dz) / l).clamp(0.0, 1.0) } else { 0.0 };
    jsmath::hypot2(px - (ax + dx * t), pz - (az + dz * t))
}

/// `egPolyIn`: a point inside the polygon (`[x, z]` corners), or within `pad` of its edge.
pub fn eg_poly_in(poly: &[[f64; 2]], x: f64, z: f64, pad: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let ([ax, az], [bx, bz]) = (poly[j], poly[i]);
        if (az > z) != (bz > z) && x < ax + (bx - ax) * (z - az) / (bz - az) {
            inside = !inside;
        }
        j = i;
    }
    inside || eg_poly_edge_dist(poly, x, z) <= pad.max(0.0) + 1e-9
}

/// `egPolyEdgeDist`: a point's distance from the polygon's nearest edge.
pub fn eg_poly_edge_dist(poly: &[[f64; 2]], x: f64, z: f64) -> f64 {
    let mut d = f64::INFINITY;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        d = jsmath::min(d, seg_dist(x, z, poly[j][0], poly[j][1], poly[i][0], poly[i][1]));
        j = i;
    }
    d
}

/// `egPolyDist`: the signed distance from the edge, negative inside.
pub fn eg_poly_dist(poly: &[[f64; 2]], x: f64, z: f64) -> f64 {
    if eg_poly_in(poly, x, z, 0.0) {
        -eg_poly_edge_dist(poly, x, z)
    } else {
        eg_poly_edge_dist(poly, x, z)
    }
}

/// `egPolyKeep`: the point kept inside the polygon, `inset` from its edge where the polygon allows.
pub fn eg_poly_keep(poly: &[[f64; 2]], x: f64, z: f64, inset: f64) -> [f64; 2] {
    if eg_poly_in(poly, x, z, 0.0) && eg_poly_edge_dist(poly, x, z) >= inset {
        return [x, z];
    }
    let mut best: Option<[f64; 4]> = None;
    let mut bd = f64::INFINITY;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (ax, az) = (poly[j][0], poly[j][1]);
        let (ex, ez) = (poly[i][0] - ax, poly[i][1] - az);
        let l2 = ex * ex + ez * ez;
        let t = if l2 > 0.0 { (((x - ax) * ex + (z - az) * ez) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let (px, pz) = (ax + ex * t, az + ez * t);
        let d = jsmath::hypot2(x - px, z - pz);
        if d < bd {
            bd = d;
            let l = l2.sqrt();
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            best = Some([px, pz, -ez / l, ex / l]);
        }
        j = i;
    }
    let Some(b) = best else { return [x, z] };
    let q = [b[0] + b[2] * inset, b[1] + b[3] * inset];
    if eg_poly_in(poly, q[0], q[1], 0.0) {
        q
    } else {
        [b[0], b[1]]
    }
}

/// A fight floor's piece: a polygon, a disc or a lane, at a height.
#[derive(Clone, Debug, PartialEq)]
pub struct FightPiece {
    /// The piece's height (`y`, 0 when the spec leaves it out).
    pub y: f64,
    /// Its outline.
    pub kind: PieceKind,
}

/// A fight piece's outline.
#[derive(Clone, Debug, PartialEq)]
pub enum PieceKind {
    /// `t: "p"`: a polygon of `[x, z]` corners.
    Poly(Vec<[f64; 2]>),
    /// `t: "d"`: a disc.
    Disc { x: f64, z: f64, r: f64 },
    /// Any other `t`: a lane `hw` either side of a-b.
    Lane { ax: f64, az: f64, bx: f64, bz: f64, hw: f64 },
}

impl FightPiece {
    /// Reads a spec's `fl` entry.
    pub fn from_json(v: &Value) -> FightPiece {
        let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
        let kind = match v.get("t").and_then(Value::as_str) {
            Some("p") => PieceKind::Poly(poly_of(v.get("poly"))),
            Some("d") => PieceKind::Disc { x: n("x"), z: n("z"), r: n("r") },
            _ => PieceKind::Lane { ax: n("ax"), az: n("az"), bx: n("bx"), bz: n("bz"), hw: n("hw") },
        };
        FightPiece { y: v.get("y").and_then(Value::as_f64).unwrap_or(0.0), kind }
    }
}

/// A polygon's `[x, z]` corners from JSON (a corner of three reads its first and third).
pub fn poly_of(v: Option<&Value>) -> Vec<[f64; 2]> {
    let corner = |p: &Value| {
        let a = p.as_array().map(Vec::as_slice).unwrap_or(&[]);
        let n = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        [n(0), n(1)]
    };
    v.and_then(Value::as_array).map(|a| a.iter().map(corner).collect()).unwrap_or_default()
}

/// `egPieceIn`: a point on a fight piece, `pad` beyond its edge (a negative pad keeps the point that far inside).
pub fn eg_piece_in(f: &FightPiece, x: f64, z: f64, pad: f64) -> bool {
    match &f.kind {
        PieceKind::Poly(p) => eg_poly_in(p, x, z, pad.max(0.0)) && (pad >= 0.0 || eg_poly_edge_dist(p, x, z) >= -pad),
        PieceKind::Disc { x: cx, z: cz, r } => jsmath::hypot2(x - cx, z - cz) <= r + pad,
        PieceKind::Lane { ax, az, bx, bz, hw } => seg_dist(x, z, *ax, *az, *bx, *bz) <= hw + pad,
    }
}

/// `shDisc`.
pub fn sh_disc(x: f64, z: f64, r: f64) -> Shape {
    Shape::Disc { x: r2(x), z: r2(z), r: r2(r) }
}

/// `shLane`.
pub fn sh_lane(ax: f64, az: f64, bx: f64, bz: f64, w: f64) -> Shape {
    Shape::Lane { ax: r2(ax), az: r2(az), bx: r2(bx), bz: r2(bz), w: r2(w) }
}

/// `shLaneAt`: a lane from a point along a facing.
pub fn sh_lane_at(x: f64, z: f64, yaw: f64, len: f64, w: f64) -> Shape {
    sh_lane(x, z, x + jsmath::sin(yaw) * len, z + jsmath::cos(yaw) * len, w)
}

/// `shCone`.
pub fn sh_cone(x: f64, z: f64, yaw: f64, r: f64, arc: f64) -> Shape {
    Shape::Cone { x: r2(x), z: r2(z), yaw: round(wrap(yaw) * 1e3) / 1e3, r: r2(r), arc: round(arc) }
}

/// `shRing`.
pub fn sh_ring(x: f64, z: f64, r0: f64, r1: f64) -> Shape {
    Shape::Ring { x: r2(x), z: r2(z), r0: r2(r0), r1: r2(r1) }
}

/// `shAll`.
pub fn sh_all() -> Shape {
    Shape::All
}

/// `shOut`: everywhere outside the havens.
pub fn sh_out(havens: &[[f64; 3]]) -> Shape {
    Shape::Out(havens.iter().map(|h| [r2(h[0]), r2(h[1]), r2(h[2])]).collect())
}

/// `egStampOk`: a wire stamp the relay accepts, within `b` metres.
pub fn eg_stamp_ok(s: &Value, b: f64) -> bool {
    let Some(a) = s.as_array() else { return false };
    let Some(tag) = a.first().and_then(Value::as_str) else { return false };
    let n = |i: usize, lo: f64, hi: f64| {
        a.get(i).and_then(Value::as_f64).is_some_and(|x| x.is_finite() && x >= lo && x <= hi)
    };
    let nb = |i: usize| n(i, -b, b);
    match tag {
        "d" => a.len() == 4 && nb(1) && nb(2) && n(3, 0.1, 80.0),
        "l" => a.len() == 6 && nb(1) && nb(2) && nb(3) && nb(4) && n(5, 0.1, 80.0),
        "c" => a.len() == 6 && nb(1) && nb(2) && n(3, -4.0, 4.0) && n(4, 0.1, 80.0) && n(5, 1.0, 360.0),
        "r" => {
            a.len() == 5
                && nb(1)
                && nb(2)
                && n(3, 0.0, 80.0)
                && n(4, 0.1, 120.0)
                && a[3].as_f64().unwrap_or(f64::NAN) < a[4].as_f64().unwrap_or(f64::NAN)
        }
        "a" => a.len() == 1,
        "h" => {
            if a.len() < 4 || (a.len() - 1) % 3 != 0 || a.len() > 1 + 3 * 8 {
                return false;
            }
            (1..a.len()).all(|i| if (i - 1) % 3 == 2 { n(i, 0.1, 40.0) } else { nb(i) })
        }
        _ => false,
    }
}

/// `egInShape`: a point in a shape.
pub fn eg_in_shape(s: Option<&Shape>, px: f64, pz: f64) -> bool {
    let Some(s) = s else { return false };
    if !px.is_finite() || !pz.is_finite() {
        return false;
    }
    match s {
        Shape::Disc { x, z, r } => jsmath::hypot2(px - x, pz - z) <= *r,
        Shape::Lane { ax, az, bx, bz, w } => seg_dist(px, pz, *ax, *az, *bx, *bz) <= w / 2.0,
        Shape::Cone { x, z, yaw, r, arc } => {
            let (dx, dz) = (px - x, pz - z);
            let d = jsmath::hypot2(dx, dz);
            d <= *r && (d < 0.5 || wrap(jsmath::atan2(dx, dz) - yaw).abs() <= arc / 2.0 * DEG)
        }
        Shape::Ring { x, z, r0, r1 } => {
            let d = jsmath::hypot2(px - x, pz - z);
            d >= *r0 && d <= *r1
        }
        Shape::All => true,
        Shape::Out(h) => !h.iter().any(|q| jsmath::hypot2(px - q[0], pz - q[1]) <= q[2]),
    }
}

/// `coneInscribed`: the widest circle inside a cone.
pub fn cone_inscribed(r: f64, arc_deg: f64) -> f64 {
    if arc_deg >= 180.0 {
        return r / 2.0;
    }
    let s = jsmath::sin(arc_deg / 2.0 * DEG);
    r * s / (1.0 + s)
}

/// `egEscapeM`: how far a body in the shape must run to leave it.
pub fn eg_escape_m(s: Option<&Shape>) -> f64 {
    match s {
        Some(Shape::Disc { r, .. }) => *r,
        Some(Shape::Lane { w, .. }) => w / 2.0,
        Some(Shape::Cone { r, arc, .. }) => cone_inscribed(*r, *arc),
        Some(Shape::Ring { r0, r1, .. }) => (r1 - r0) / 2.0,
        _ => f64::INFINITY,
    }
}

/// `egWidthOf`.
pub fn eg_width_of(s: Option<&Shape>) -> f64 {
    2.0 * eg_escape_m(s)
}

/// `egWidthOk`: a shape no narrower than the law allows.
pub fn eg_width_ok(s: Option<&Shape>) -> bool {
    eg_width_of(s) >= EG_WIDTH_MIN - 1e-9
}

/// `egWindupFloorMs`: the shortest windup that lets a body escape the shape.
pub fn eg_windup_floor_ms(s: Option<&Shape>) -> f64 {
    let e = eg_escape_m(s);
    if !e.is_finite() {
        return 0.0;
    }
    ((e / EG_ESCAPE_MPS + EG_REACT_S) * 1e3 / 10.0).ceil() * 10.0
}

/// `egFloorWindup`: a windup raised to its shapes' floor (a chained blow's is its own).
pub fn eg_floor_windup(wu: f64, stamps: &[Shape], check: bool) -> f64 {
    if check {
        return wu;
    }
    let f = stamps.iter().fold(0.0, |f, s| jsmath::max(f, eg_windup_floor_ms(Some(s))));
    jsmath::max(wu, f)
}

/// `egChainGapMs`: the gap before a chained blow.
pub fn eg_chain_gap_ms(wu: f64, stamps: &[Shape]) -> f64 {
    let f = stamps.iter().fold(0.0, |f, s| jsmath::max(f, eg_windup_floor_ms(Some(s))));
    jsmath::max(jsmath::max(wu, f + EG_CHAIN_PAD_MS), EG_CHAIN_MIN_MS)
}

/// `egErrandMs`: the time a body takes to run a route of so many metres.
pub fn eg_errand_ms(route_m: f64) -> f64 {
    ((route_m / EG_ESCAPE_MPS + 1.5) * 1e3 / 10.0).ceil() * 10.0
}

/// A blow in flight: its stamps, when it lands and how long it winds up.
#[derive(Clone, Debug, PartialEq)]
pub struct Blow {
    /// Its id.
    pub i: f64,
    /// The foe that throws it.
    pub o: f64,
    /// Its stamps.
    pub s: Vec<Shape>,
    /// When it lands (ms).
    pub at: f64,
    /// Its windup (ms).
    pub wu: f64,
    /// The share of health it takes.
    pub p: f64,
    /// Its bits.
    pub b: f64,
    /// Its element.
    pub el: Option<String>,
    /// Its name.
    pub nm: String,
    /// 1 for a chained blow.
    pub ch: f64,
    /// Its push.
    pub pu: f64,
    /// How long it stays live (ms).
    pub sp: f64,
    /// The bodies it is aimed at, when it has them.
    pub on: Option<Vec<Value>>,
    /// Its outline (ms) before the windup.
    pub ol: Option<f64>,
    /// The height it lands at, when the spec reads heights.
    pub y: Option<f64>,
}

impl Blow {
    /// Reads a blow from JSON (missing numbers read as the JS defaults of `egBlowOf`).
    pub fn from_json(v: &Value) -> Blow {
        let n = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
        Blow {
            i: n("i", f64::NAN),
            o: n("o", 0.0),
            s: v.get("s")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Shape::from_json).collect())
                .unwrap_or_default(),
            at: n("at", f64::NAN),
            wu: n("wu", f64::NAN),
            p: n("p", f64::NAN),
            b: n("b", 0.0),
            el: v.get("el").and_then(Value::as_str).map(str::to_string),
            nm: v.get("nm").and_then(Value::as_str).unwrap_or("").to_string(),
            ch: n("ch", 0.0),
            pu: n("pu", 0.0),
            sp: n("sp", 0.0),
            on: v.get("on").and_then(Value::as_array).cloned(),
            ol: v.get("ol").and_then(Value::as_f64),
            y: v.get("y").and_then(Value::as_f64),
        }
    }

    /// The blow as the wire carries it.
    pub fn to_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("i".into(), json!(self.i));
        m.insert("o".into(), json!(self.o));
        m.insert("s".into(), Value::Array(self.s.iter().map(Shape::to_json).collect()));
        for (k, v) in [("at", self.at), ("wu", self.wu), ("p", self.p), ("b", self.b)] {
            m.insert(k.into(), json!(v));
        }
        m.insert("el".into(), json!(self.el));
        m.insert("nm".into(), json!(self.nm));
        for (k, v) in [("ch", self.ch), ("pu", self.pu), ("sp", self.sp)] {
            m.insert(k.into(), json!(v));
        }
        if let Some(on) = &self.on {
            m.insert("on".into(), Value::Array(on.clone()));
        }
        if let Some(ol) = self.ol {
            m.insert("ol".into(), json!(ol));
        }
        Value::Object(m)
    }
}

/// `egBlowOf`: a blow built for the wire, its windup raised to its shapes' floor.
pub fn eg_blow_of(raw: &Blow) -> Blow {
    let mut b = raw.clone();
    b.wu = eg_floor_windup(raw.wu, &raw.s, raw.ch != 0.0 && !raw.ch.is_nan());
    b.ch = if raw.ch != 0.0 && !raw.ch.is_nan() { 1.0 } else { 0.0 };
    b.on = raw.on.clone().filter(|o| !o.is_empty());
    b.ol = raw.ol.filter(|&ol| ol > 0.0).map(|ol| jsmath::min(EG_OUTLINE_MAX_MS, round(ol)));
    b.y = None;
    b
}

/// `egBlowOutlineFrom`: when a blow's outline first shows.
pub fn eg_blow_outline_from(b: &Blow) -> f64 {
    b.at - b.wu - b.ol.unwrap_or(0.0)
}

/// `egBlowFrom`: when a blow's windup starts.
pub fn eg_blow_from(b: &Blow) -> f64 {
    b.at - b.wu
}

/// `egInBlow`: a point in any of a blow's stamps.
pub fn eg_in_blow(b: Option<&Blow>, px: f64, pz: f64) -> bool {
    b.is_some_and(|b| b.s.iter().any(|s| eg_in_shape(Some(s), px, pz)))
}

/// `egBlowOn`: an aimed blow hits its bodies; any other its ground.
pub fn eg_blow_on(b: Option<&Blow>, sub: Option<&Value>, px: f64, pz: f64) -> bool {
    match b.and_then(|b| b.on.as_ref()) {
        Some(on) => sub.is_some_and(|s| !s.is_null() && on.contains(s)),
        None => eg_in_blow(b, px, pz),
    }
}

/// `egBlowVerdict`: whether a blow, now, has hit a body ("hit"), may yet ("wait") or has missed ("miss").
pub fn eg_blow_verdict(b: Option<&Blow>, px: f64, pz: f64, now: f64, late: f64, sub: Option<&Value>) -> &'static str {
    let Some(bl) = b.filter(|b| b.at.is_finite()) else { return "miss" };
    if now < bl.at {
        return "wait";
    }
    let span = jsmath::max(1.0, bl.sp);
    if now > bl.at + span + late {
        return "miss";
    }
    if eg_blow_on(b, sub, px, pz) {
        return "hit";
    }
    if now >= bl.at + span {
        "miss"
    } else {
        "wait"
    }
}

/// `egShapeOrder`: the blows the client draws, nearest danger first: those over `me` (or aimed at it), then chained or
/// lords' blows, then the soonest, then the nearest, then by id; at most `max`.
pub fn eg_shape_order<'a>(
    blows: &'a [Blow],
    me: Option<[f64; 2]>,
    now: f64,
    lords: &[f64],
    max: usize,
    aimed_at: impl Fn(&Blow) -> bool,
) -> Vec<&'a Blow> {
    let near = |b: &Blow, me: [f64; 2]| {
        let mut d = f64::INFINITY;
        for s in &b.s {
            d = jsmath::min(
                d,
                match (s, s.centre()) {
                    (_, Some((x, z))) => jsmath::hypot2(me[0] - x, me[1] - z),
                    (Shape::Lane { ax, az, bx, bz, .. }, _) => seg_dist(me[0], me[1], *ax, *az, *bx, *bz),
                    _ => 0.0,
                },
            );
        }
        d
    };
    let key = |b: &Blow| -> [f64; 5] {
        let over = me.is_some_and(|m| eg_in_blow(Some(b), m[0], m[1]) || aimed_at(b));
        [
            if over { 0.0 } else { 1.0 },
            if (b.ch != 0.0 && !b.ch.is_nan()) || lords.contains(&b.o) { 0.0 } else { 1.0 },
            jsmath::max(0.0, b.at - now),
            me.map_or(0.0, |m| near(b, m)),
            b.i,
        ]
    };
    let mut keyed: Vec<(&Blow, [f64; 5])> = blows.iter().map(|b| (b, key(b))).collect();
    keyed.sort_by(|x, y| {
        for i in 0..5 {
            if x.1[i] != y.1[i] {
                return (x.1[i] - y.1[i]).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
            }
        }
        std::cmp::Ordering::Equal
    });
    keyed.into_iter().take(max).map(|e| e.0).collect()
}
