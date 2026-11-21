//! Past the Bay a road is drawn as a curve (`src/world/road/roadCurves.js`): each compass byte's quadratics in its
//! pixel's tile frame, their polylines, a point's distance from the road line and a bend's apex (the verge and the
//! walk read these), and the curved painter the kernel runs past the Bay (curveField, paintCurvedPaths).

use crate::arena_roads::DIR_DELTA;
use std::sync::OnceLock;

/// A pixel's tiles a side.
pub const CURVE_DIM: f64 = 128.0;
const MID: f64 = CURVE_DIM / 2.0;
/// How finely a curve is cut into straight runs.
pub const CURVE_STEPS: usize = 32;
/// A road's half width, tiles.
pub const ROAD_HALF: f64 = 1.0;
/// Past a road's paving, its shoulder, tiles.
pub const ROAD_SHOULDER: f64 = 0.9;
/// A track's half width, tiles.
pub const TRACK_HALF: f64 = 0.75;
/// A junction's paving round its centre, tiles.
pub const JUNCTION_R: f64 = 2.5;

/// A quadratic: [ax, ay, cx, cy, bx, by].
pub type Quad = [f64; 6];

/// The curves a byte draws and whether a junction's hub is paved round its centre.
#[derive(Clone, Debug, PartialEq)]
pub struct Curves {
    pub curves: Vec<Quad>,
    pub hub: bool,
}

/// Each bit's edge point, tiles (x east, y north): the edge's middle for a cardinal, the corner for a diagonal.
fn exit(bit: u8) -> Option<[f64; 2]> {
    DIR_DELTA.iter().find(|d| d.0 == bit).map(|&(_, dx, dy)| [MID + MID * dx as f64, MID - MID * dy as f64])
}

fn build(b: u8) -> Curves {
    let ks: Vec<usize> = (0..8).filter(|&k| b & DIR_DELTA[k].0 != 0).collect();
    let mut out = Vec::new();
    let ex = |k: usize| exit(DIR_DELTA[k].0).expect("a compass bit");
    let quad = |out: &mut Vec<Quad>, ka: usize, kb: usize| {
        let (a, c) = (ex(ka), ex(kb));
        out.push([a[0], a[1], MID, MID, c[0], c[1]]);
    };
    let end = |out: &mut Vec<Quad>, ka: usize| {
        let a = ex(ka);
        out.push([a[0], a[1], (a[0] + MID) / 2.0, (a[1] + MID) / 2.0, MID, MID]);
    };
    match ks.len() {
        0 => {}
        1 => end(&mut out, ks[0]),
        2 => quad(&mut out, ks[0], ks[1]),
        _ => {
            let mut paired = [false; 8];
            for i in 0..ks.len() {
                for j in i + 1..ks.len() {
                    let d = ks[i].abs_diff(ks[j]);
                    if d.min(8 - d) >= 3 {
                        quad(&mut out, ks[i], ks[j]);
                        paired[ks[i]] = true;
                        paired[ks[j]] = true;
                    }
                }
            }
            for &k in &ks {
                if !paired[k] {
                    end(&mut out, k);
                }
            }
        }
    }
    Curves { curves: out, hub: ks.len() > 2 }
}

fn table() -> &'static Vec<(Curves, Vec<Vec<f64>>)> {
    static T: OnceLock<Vec<(Curves, Vec<Vec<f64>>)>> = OnceLock::new();
    T.get_or_init(|| {
        (0..=255u8)
            .map(|b| {
                let c = build(b);
                let polys = c.curves.iter().map(curve_polyline).collect();
                (c, polys)
            })
            .collect()
    })
}

/// curvesOf: the curves a byte draws.
pub fn curves_of(bits: u8) -> &'static Curves {
    &table()[bits as usize].0
}

/// curvePolyline: a quadratic's CURVE_STEPS + 1 points as [x0, y0, x1, y1, ...].
pub fn curve_polyline(q: &Quad) -> Vec<f64> {
    let mut p = vec![0.0; 2 * (CURVE_STEPS + 1)];
    for s in 0..=CURVE_STEPS {
        let t = s as f64 / CURVE_STEPS as f64;
        let u = 1.0 - t;
        p[2 * s] = u * u * q[0] + 2.0 * u * t * q[2] + t * t * q[4];
        p[2 * s + 1] = u * u * q[1] + 2.0 * u * t * q[3] + t * t * q[5];
    }
    p
}

/// The distance from (x, y) to the segment (ax, ay)-(bx, by).
fn seg_dist(x: f64, y: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (ex, ey) = (bx - ax, by - ay);
    let l = ex * ex + ey * ey;
    let t = if l > 0.0 { ((x - ax) * ex + (y - ay) * ey) / l } else { 0.0 };
    let t = t.clamp(0.0, 1.0);
    let (dx, dy) = (x - ax - t * ex, y - ay - t * ey);
    (dx * dx + dy * dy).sqrt()
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    a.min(b).min(c)
}
fn max3(a: f64, b: f64, c: f64) -> f64 {
    a.max(b).max(c)
}

/// curveDistance: how far (x, y) stands from a byte's road line, tiles, less the junction's paving where the hub is
/// nearer; infinite for a byte with no curve.
pub fn curve_distance(bits: u8, x: f64, y: f64) -> f64 {
    let (c, polys) = &table()[bits as usize];
    let mut best = f64::INFINITY;
    for (q, p) in c.curves.iter().zip(polys) {
        // a quadratic lies inside the box of its three points: a point farther from that box than the best is passed
        let bx = max3(min3(q[0], q[2], q[4]) - x, 0.0, x - max3(q[0], q[2], q[4]));
        let by = max3(min3(q[1], q[3], q[5]) - y, 0.0, y - max3(q[1], q[3], q[5]));
        if bx * bx + by * by >= best * best {
            continue;
        }
        for s in 0..CURVE_STEPS {
            let d = seg_dist(x, y, p[2 * s], p[2 * s + 1], p[2 * s + 2], p[2 * s + 3]);
            if d < best {
                best = d;
            }
        }
    }
    if c.hub {
        let (dx, dy) = (x - MID, y - MID);
        let d = (dx * dx + dy * dy).sqrt() - (JUNCTION_R - ROAD_HALF);
        if d < best {
            best = d.max(0.0);
        }
    }
    best
}

/// curveApex: the point of a byte's curve halfway between the bit a walk comes in by and the one it leaves by; the
/// centre for a way straight through or a pair the byte draws no curve for.
pub fn curve_apex(bits: u8, in_bit: u8, out_bit: u8) -> [f64; 2] {
    let (Some(a), Some(b)) = (exit(in_bit), exit(out_bit)) else { return [MID, MID] };
    for q in &curves_of(bits).curves {
        let ends = (q[0] == a[0] && q[1] == a[1] && q[4] == b[0] && q[5] == b[1])
            || (q[0] == b[0] && q[1] == b[1] && q[4] == a[0] && q[5] == a[1]);
        if ends && q[2] == MID && q[3] == MID {
            return [0.25 * q[0] + 0.5 * MID + 0.25 * q[4], 0.25 * q[1] + 0.5 * MID + 0.25 * q[5]];
        }
    }
    [MID, MID]
}

/// The ground's rows and columns a band reaches past its line: a road's paving and shoulder.
const REACH: f64 = ROAD_HALF + ROAD_SHOULDER + 1.0;
/// tan(22.5 degrees): a run within it of a compass axis is that axis's.
const TAN_HALF_POINT: f64 = 0.414_213_562_373_095_03;
/// A tile's lie by its nearest run: the run's axis, and which side of the line the tile is.
pub mod lie {
    pub const EW: u8 = 0;
    pub const NS: u8 = 1;
    pub const NESW: u8 = 2;
    pub const NWSE: u8 = 3;
    pub const HUB: u8 = 4;
    pub const SIDE: u8 = 8;
}

/// curveField's answer: each tile's and each corner's least distance to a curve, tiles, and each tile's lie. The
/// distances are kept as f32, as the JS's Float32Arrays keep them, so the painter's thresholds land on the same tiles.
pub struct CurveField {
    pub tiles: Vec<f32>,
    pub corners: Vec<f32>,
    pub lie: Vec<u8>,
}

/// curveField: the least distance from each tile centre and corner of pixel (px, py) to the curves of its own byte and
/// its eight neighbours' (`byte_at`, map pixels; north is y - 1) that come within REACH of it; None where no byte is set.
pub fn curve_field(px: i32, py: i32, own: u8, byte_at: impl Fn(i32, i32) -> u8) -> Option<CurveField> {
    let d = CURVE_DIM as usize;
    let mut f: Option<CurveField> = None;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let bits = if dx == 0 && dy == 0 { own } else { byte_at(px + dx, py + dy) };
            if bits == 0 {
                continue;
            }
            let (c, polys) = &table()[bits as usize];
            // the neighbour's frame in this one's: north (map y - 1) is +y
            let (ox, oy) = (f64::from(dx) * CURVE_DIM, f64::from(-dy) * CURVE_DIM);
            let f = f.get_or_insert_with(|| CurveField {
                tiles: vec![f32::INFINITY; d * d],
                corners: vec![f32::INFINITY; (d + 1) * (d + 1)],
                lie: vec![0; d * d],
            });
            for p in polys {
                for s in 0..CURVE_STEPS {
                    let (ax, ay, bx, by) = (p[2 * s], p[2 * s + 1], p[2 * s + 2], p[2 * s + 3]);
                    stamp_segment(f, ox + ax, oy + ay, ox + bx, oy + by, 0.0);
                }
            }
            if c.hub {
                stamp_segment(f, ox + MID, oy + MID, ox + MID, oy + MID, JUNCTION_R - ROAD_HALF);
            }
        }
    }
    f
}

/// stampSegment: the field's distances lowered to one segment (less `grow`) over the tiles and corners within
/// REACH + grow of it, each tile it is now nearest taking its lie.
fn stamp_segment(f: &mut CurveField, ax: f64, ay: f64, bx: f64, by: f64, grow: f64) {
    let (d, c) = (CURVE_DIM as i64, CURVE_DIM as i64 + 1);
    let r = REACH + grow;
    let x0 = ((ax.min(bx) - r).floor() as i64).max(0);
    let x1 = ((ax.max(bx) + r).ceil() as i64).min(d);
    let y0 = ((ay.min(by) - r).floor() as i64).max(0);
    let y1 = ((ay.max(by) + r).ceil() as i64).min(d);
    if x0 > x1 || y0 > y1 {
        return;
    }
    let (ex, ey) = (bx - ax, by - ay);
    let (aex, aey, l) = (ex.abs(), ey.abs(), ex * ex + ey * ey);
    let axis = if grow > 0.0 || l == 0.0 {
        lie::HUB
    } else if aey <= TAN_HALF_POINT * aex {
        lie::EW
    } else if aex <= TAN_HALF_POINT * aey {
        lie::NS
    } else if ex * ey > 0.0 {
        lie::NESW
    } else {
        lie::NWSE
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let ci = (x + y * c) as usize;
            let dc = (seg_dist(x as f64, y as f64, ax, ay, bx, by) - grow).max(0.0);
            if dc < f64::from(f.corners[ci]) {
                f.corners[ci] = dc as f32;
            }
            if x >= d || y >= d {
                continue;
            }
            let ti = (y * d + x) as usize;
            let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
            let dt = (seg_dist(cx, cy, ax, ay, bx, by) - grow).max(0.0);
            if dt >= f64::from(f.tiles[ti]) {
                continue;
            }
            f.tiles[ti] = dt as f32;
            // the side: the tile's offset from the run's nearest point, across the axis
            let t = if l > 0.0 { ((cx - ax) * ex + (cy - ay) * ey) / l } else { 0.0 };
            let t = t.clamp(0.0, 1.0);
            let (ox, oy) = (cx - ax - t * ex, cy - ay - t * ey);
            let side = match axis {
                lie::EW => oy > 0.0,
                lie::NS => ox > 0.0,
                lie::NESW => ox - oy > 0.0,
                lie::NWSE => ox + oy > 0.0,
                _ => false,
            };
            f.lie[ti] = axis | if side { lie::SIDE } else { 0 };
        }
    }
}

const WATER: u8 = 0;
const DIRT: u8 = 1;
const GRASS: u8 = 2;
const ROAD_TILE: u8 = 46;
/// Basic Roads' diagonal flank by the ground: half paving, half the ground's edge.
const FLANK: [u8; 4] = [47, 47, 55, 55];

fn flank(ground: u8) -> u8 {
    FLANK[if ground > 3 { 2 } else { ground as usize }]
}

/// pavedTile: a paved tile's byte by its lie and its distance off the line, Basic Roads' rotations and flips.
fn paved_tile(l: u8, d: f32, ground: u8) -> u8 {
    let (axis, side) = (l & 7, l & lie::SIDE != 0);
    let flip = if side { 128 } else { 0 };
    match axis {
        lie::EW => ROAD_TILE + 64 + flip,
        lie::NS => ROAD_TILE + flip,
        lie::HUB => ROAD_TILE,
        _ => {
            let nw = if axis == lie::NWSE { 64 } else { 0 };
            if d < 0.5 {
                ROAD_TILE + nw
            } else {
                flank(ground) + nw + flip
            }
        }
    }
}

/// paintCurvedPaths: pixel (px, py) past the Bay has its roads and tracks drawn as curves, before the marching squares.
/// A road paves every tile its line comes within ROAD_HALF of (never water, never a tile already set) and wears the
/// grass corners of its shoulder to dirt; a track wears its corners within TRACK_HALF; a road's pixel paves its place's
/// padding (or its ring, with the ring's half tiles). `byte_at(is_road, x, y)` reads the layer; `paths` marks each tile
/// paved and each tile worn half or more. `tile_data` is 129 x 129 and is worn in place. Answers the tiles paved.
#[allow(clippy::too_many_arguments)]
pub fn paint_curved_paths(
    tile_data: &mut [u8],
    tilemap: &mut [u8],
    (px, py): (i32, i32),
    road: u8,
    track: u8,
    byte_at: impl Fn(bool, i32, i32) -> u8,
    place: Option<crate::roads::Place<'_>>,
    paths: &mut [u8],
) -> usize {
    use crate::roads::ring;
    let d = CURVE_DIM as usize;
    let td = d + 1;
    let roads = curve_field(px, py, road, |x, y| byte_at(true, x, y));
    let tracks = curve_field(px, py, track, |x, y| byte_at(false, x, y));
    if roads.is_none() && tracks.is_none() {
        return 0;
    }
    let rect = place.map(|p| p.rect);
    let mut paved = 0;
    let mut worn = vec![0u8; td * td];
    for y in 0..td {
        for x in 0..td {
            let i = x + y * td;
            if tile_data[i] == WATER {
                continue;
            }
            // the town's own ground, to its edge
            let (xi, yi) = (x as i32, y as i32);
            if rect.is_some_and(|r| xi >= r.x_min && xi <= r.x_max && yi >= r.y_min && yi <= r.y_max) {
                continue;
            }
            let near_road = roads.as_ref().is_some_and(|f| f64::from(f.corners[i]) <= ROAD_HALF + ROAD_SHOULDER);
            let near_track = tracks.as_ref().is_some_and(|f| f64::from(f.corners[i]) <= TRACK_HALF);
            if near_road || near_track {
                if tile_data[i] == GRASS {
                    tile_data[i] = DIRT;
                }
                worn[i] = 1;
            }
        }
    }
    for y in 0..d {
        for x in 0..d {
            let (t, i) = (y * d + x, x + y * td);
            if tilemap[t] != 0 {
                continue;
            }
            if let Some(f) = roads.as_ref().filter(|f| f64::from(f.tiles[t]) <= ROAD_HALF && tile_data[i] != WATER) {
                tilemap[t] = paved_tile(f.lie[t], f.tiles[t], tile_data[i]);
                paved += 1;
                paths[t] = 1;
                continue;
            }
            if worn[i] + worn[i + 1] + worn[i + td] + worn[i + td + 1] >= 2 {
                paths[t] = 1;
            }
        }
    }
    // Basic Roads' "paint roads around locations": a road's pixel paves its place's padding, or its ring and the
    // ring's half tiles, never over the sea nor over a tile a curve paved
    if let (true, Some(p)) = (road != 0, place) {
        let r = p.rect;
        for y in 0..d {
            for x in 0..d {
                let t = y * d + x;
                let code = p.ring.map_or(0, |ring| ring[t]);
                let half = crate::roads::ring_half(code);
                let (xi, yi) = (x as i32, y as i32);
                let inside = match p.ring {
                    Some(_) => code == ring::ROAD || half.is_some(),
                    None => xi > r.x_min && xi < r.x_max && yi > r.y_min && yi < r.y_max,
                };
                if tilemap[t] != 0 || !inside {
                    continue;
                }
                let ground = tile_data[x + y * td];
                if ground == WATER {
                    continue;
                }
                tilemap[t] = match half {
                    Some((rot, flip)) => flank(ground) + if rot { 64 } else { 0 } + if flip { 128 } else { 0 },
                    None => ROAD_TILE,
                };
                paved += 1;
                paths[t] = 1;
            }
        }
    }
    paved
}
