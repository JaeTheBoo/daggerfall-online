//! The automap picker (`src/systems/automap/automapPick.js`, DFU's GetRayCastNearestHitOnAutomapLayer): a panel
//! point's ray against the marker proxies' boxes and the revealed models' triangles, the nearest first (a tie to the
//! marker), and the hover text key a hit answers. Only revealed geometry is pickable.

use crate::automap::{Aabb, AutomapModel, Entry};
use crate::automap_floors::FloorRow;
use crate::automap_store::AutomapRecord;
use crate::party_js::hypot3;

/// The gameobject names DFU dispatches its hover text on.
pub const PLAYER_ARROW: &str = "PlayerMarkerArrow";
pub const PLAYER_BEACON: &str = "BeaconPlayerPosition";
pub const PIVOT_BEACON: &str = "BeaconRotationPivotAxis";
pub const ROTATE_ARROW: &str = "CurvedArrow";
pub const ENTRANCE_RAY: &str = "BeaconEntrancePositionMarker";
pub const ENTRANCE_CUBE: &str = "CubeEntrancePositionMarker";
pub const PORTAL: &str = "PortalMarker";
pub const NOTE_PREFIX: &str = "UserNoteMarker_";

/// `hoverKeyForHit(hit)`: the Internal_Strings key a hit's name answers; none for a note (it answers its own text)
/// and for geometry.
pub fn hover_key_for_hit(name: Option<&str>, portal: Option<&str>) -> Option<&'static str> {
    match name? {
        PLAYER_BEACON => Some("automapPlayerPositionBeacon"),
        PIVOT_BEACON | ROTATE_ARROW => Some("automapRotationPivotAxis"),
        ENTRANCE_RAY => Some("automapEntranceExitPositionBeacon"),
        ENTRANCE_CUBE => Some("automapEntranceExit"),
        PLAYER_ARROW => Some("automapPlayerMarker"),
        PORTAL => match portal {
            Some("exit") => Some("automapTeleporterExit"),
            Some("entrance") => Some("automapTeleporterEntrance"),
            _ => None,
        },
        _ => None,
    }
}

/// A column-major 4x4.
pub type Mat4 = [f64; 16];

/// src/player/tapRay.js `invert4` in doubles: the inverse, or none for a singular matrix.
pub fn invert_mat4(m: &Mat4) -> Option<Mat4> {
    let [a00, a01, a02, a03, a10, a11, a12, a13, a20, a21, a22, a23, a30, a31, a32, a33] = *m;
    let b00 = a00 * a11 - a01 * a10;
    let b01 = a00 * a12 - a02 * a10;
    let b02 = a00 * a13 - a03 * a10;
    let b03 = a01 * a12 - a02 * a11;
    let b04 = a01 * a13 - a03 * a11;
    let b05 = a02 * a13 - a03 * a12;
    let b06 = a20 * a31 - a21 * a30;
    let b07 = a20 * a32 - a22 * a30;
    let b08 = a20 * a33 - a23 * a30;
    let b09 = a21 * a32 - a22 * a31;
    let b10 = a21 * a33 - a23 * a31;
    let b11 = a22 * a33 - a23 * a32;
    let det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let det = 1.0 / det;
    Some([
        (a11 * b11 - a12 * b10 + a13 * b09) * det,
        (a02 * b10 - a01 * b11 - a03 * b09) * det,
        (a31 * b05 - a32 * b04 + a33 * b03) * det,
        (a22 * b04 - a21 * b05 - a23 * b03) * det,
        (a12 * b08 - a10 * b11 - a13 * b07) * det,
        (a00 * b11 - a02 * b08 + a03 * b07) * det,
        (a32 * b02 - a30 * b05 - a33 * b01) * det,
        (a20 * b05 - a22 * b02 + a23 * b01) * det,
        (a10 * b10 - a11 * b08 + a13 * b06) * det,
        (a01 * b08 - a00 * b10 - a03 * b06) * det,
        (a30 * b04 - a31 * b02 + a33 * b00) * det,
        (a21 * b02 - a20 * b04 - a23 * b00) * det,
        (a11 * b07 - a10 * b09 - a12 * b06) * det,
        (a00 * b09 - a01 * b07 + a02 * b06) * det,
        (a31 * b01 - a30 * b03 - a32 * b00) * det,
        (a20 * b03 - a21 * b01 + a22 * b00) * det,
    ])
}

/// `transformPoint4(m, x, y, z)`: dividing through by w (a zero w as one).
pub fn transform_point4(m: &Mat4, x: f64, y: f64, z: f64) -> [f64; 3] {
    let w = m[3] * x + m[7] * y + m[11] * z + m[15];
    let iw = if w == 0.0 { 1.0 } else { 1.0 / w };
    [
        (m[0] * x + m[4] * y + m[8] * z + m[12]) * iw,
        (m[1] * x + m[5] * y + m[9] * z + m[13]) * iw,
        (m[2] * x + m[6] * y + m[10] * z + m[14]) * iw,
    ]
}

/// `transformBounds(bounds, m)`: the box re-fitted around its eight transformed corners.
pub fn transform_bounds(b: &Aabb, m: &Mat4) -> Aabb {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for i in 0..8 {
        let p = transform_point4(
            m,
            if i & 1 != 0 { b.max[0] } else { b.min[0] },
            if i & 2 != 0 { b.max[1] } else { b.min[1] },
            if i & 4 != 0 { b.max[2] } else { b.min[2] },
        );
        for k in 0..3 {
            if p[k] < lo[k] {
                lo[k] = p[k];
            }
            if p[k] > hi[k] {
                hi[k] = p[k];
            }
        }
    }
    Aabb { min: lo, max: hi }
}

/// Moller-Trumbore, double sided: the ray parameter or none.
#[allow(clippy::too_many_arguments)]
pub fn ray_triangle(
    o: [f64; 3],
    d: [f64; 3],
    ax: f64,
    ay: f64,
    az: f64,
    bx: f64,
    by: f64,
    bz: f64,
    cx: f64,
    cy: f64,
    cz: f64,
) -> Option<f64> {
    let (e1x, e1y, e1z) = (bx - ax, by - ay, bz - az);
    let (e2x, e2y, e2z) = (cx - ax, cy - ay, cz - az);
    let px = d[1] * e2z - d[2] * e2y;
    let py = d[2] * e2x - d[0] * e2z;
    let pz = d[0] * e2y - d[1] * e2x;
    let det = e1x * px + e1y * py + e1z * pz;
    if det > -1e-12 && det < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let (tx, ty, tz) = (o[0] - ax, o[1] - ay, o[2] - az);
    let u = (tx * px + ty * py + tz * pz) * inv;
    if u < 0.0 || u > 1.0 {
        return None;
    }
    let qx = ty * e1z - tz * e1y;
    let qy = tz * e1x - tx * e1z;
    let qz = tx * e1y - ty * e1x;
    let v = (d[0] * qx + d[1] * qy + d[2] * qz) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = (e2x * qx + e2y * qy + e2z * qz) * inv;
    (t > 1e-9).then_some(t)
}

/// src/player/activate.js `rayAabb(origin, dir, aabb)`: the slab test, an origin inside answering 0.
pub fn ray_aabb(o: [f64; 3], d: [f64; 3], b: &Aabb) -> Option<f64> {
    let mut t_min = 0.0;
    let mut t_max = f64::INFINITY;
    for a in 0..3 {
        if d[a].abs() < 1e-9 {
            if o[a] < b.min[a] || o[a] > b.max[a] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d[a];
        let mut t0 = (b.min[a] - o[a]) * inv;
        let mut t1 = (b.max[a] - o[a]) * inv;
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        if t0 > t_min {
            t_min = t0;
        }
        if t1 < t_max {
            t_max = t1;
        }
        if t_min > t_max {
            return None;
        }
    }
    Some(t_min)
}

fn mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = sum;
        }
    }
    out
}

/// A ray: origin and unit direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: [f64; 3],
    pub dir: [f64; 3],
}

/// `panelRay(proj, view, panel, px, py)`: a panel-local point (top-left origin) as a world ray.
pub fn panel_ray(proj: &Mat4, view: &Mat4, panel_w: f64, panel_h: f64, px: f64, py: f64) -> Option<Ray> {
    let inv = invert_mat4(&mul_mat4(proj, view))?;
    let ndc_x = (px / panel_w) * 2.0 - 1.0;
    let ndc_y = 1.0 - (py / panel_h) * 2.0;
    let near = transform_point4(&inv, ndc_x, ndc_y, -1.0);
    let far = transform_point4(&inv, ndc_x, ndc_y, 1.0);
    let (dx, dy, dz) = (far[0] - near[0], far[1] - near[1], far[2] - near[2]);
    let len = hypot3(dx, dy, dz);
    if !(len > 0.0) {
        return None;
    }
    Some(Ray { origin: near, dir: [dx / len, dy / len, dz / len] })
}

/// A marker's proxy: its name, its box (or its local bounds and matrix), and what a hit on it carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkerProxy {
    pub name: String,
    pub aabb: Option<Aabb>,
    pub bounds: Option<Aabb>,
    pub matrix: Option<Mat4>,
    pub portal: Option<String>,
    pub id: Option<f64>,
    pub note: Option<String>,
    pub teleporter_key: Option<String>,
}

/// A pick's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct PickHit {
    /// A marker's name; none for geometry.
    pub name: Option<String>,
    pub marker: bool,
    pub portal: Option<String>,
    pub id: Option<f64>,
    pub note: Option<String>,
    pub teleporter_key: Option<String>,
    /// The model row's key and index, for geometry.
    pub key: Option<String>,
    pub row: Option<usize>,
    pub distance: f64,
    pub point: [f64; 3],
    pub normal: [f64; 3],
}

/// The pick's cost, for the budget pins.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PickStats {
    pub picks: u64,
    pub triangle_tests: f64,
}

const TIE: f64 = 1e-6;

fn aabb_normal_at(b: &Aabb, p: [f64; 3]) -> [f64; 3] {
    let faces = [
        ((p[0] - b.min[0]).abs(), [-1.0, 0.0, 0.0]),
        ((p[0] - b.max[0]).abs(), [1.0, 0.0, 0.0]),
        ((p[1] - b.min[1]).abs(), [0.0, -1.0, 0.0]),
        ((p[1] - b.max[1]).abs(), [0.0, 1.0, 0.0]),
        ((p[2] - b.min[2]).abs(), [0.0, 0.0, -1.0]),
        ((p[2] - b.max[2]).abs(), [0.0, 0.0, 1.0]),
    ];
    let mut best = f64::INFINITY;
    let mut n = [0.0, 1.0, 0.0];
    for (dist, v) in faces {
        if dist < best {
            best = dist;
            n = v;
        }
    }
    n
}

fn along(o: [f64; 3], d: [f64; 3], t: f64) -> [f64; 3] {
    [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t]
}

fn triangle_hit(
    o: [f64; 3],
    d: [f64; 3],
    g: &FloorRow,
    limit: f64,
    stats: &mut PickStats,
) -> Option<(f64, [f64; 3], [f64; 3])> {
    let (pos, idx, m) = (g.positions.as_deref()?, g.indices.as_deref()?, g.matrix.as_ref()?);
    let inv = invert_mat4(m)?;
    let lo = transform_point4(&inv, o[0], o[1], o[2]);
    let ld = [
        inv[0] * d[0] + inv[4] * d[1] + inv[8] * d[2],
        inv[1] * d[0] + inv[5] * d[1] + inv[9] * d[2],
        inv[2] * d[0] + inv[6] * d[1] + inv[10] * d[2],
    ];
    let p = |i: usize| pos.get(i).copied().unwrap_or(f64::NAN);
    let mut best_t = limit;
    let mut bi: Option<usize> = None;
    let mut i = 0;
    while i + 2 < idx.len() {
        let (a, b, c) = (idx[i] as usize * 3, idx[i + 1] as usize * 3, idx[i + 2] as usize * 3);
        if let Some(t) =
            ray_triangle(lo, ld, p(a), p(a + 1), p(a + 2), p(b), p(b + 1), p(b + 2), p(c), p(c + 1), p(c + 2))
        {
            if t < best_t {
                best_t = t;
                bi = Some(i);
            }
        }
        i += 3;
    }
    stats.triangle_tests += idx.len() as f64 / 3.0;
    let bi = bi?;
    let (a, b, c) = (idx[bi] as usize * 3, idx[bi + 1] as usize * 3, idx[bi + 2] as usize * 3);
    let (ux, uy, uz) = (p(b) - p(a), p(b + 1) - p(a + 1), p(b + 2) - p(a + 2));
    let (vx, vy, vz) = (p(c) - p(a), p(c + 1) - p(a + 1), p(c + 2) - p(a + 2));
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let wx = m[0] * nx + m[4] * ny + m[8] * nz;
    let wy = m[1] * nx + m[5] * ny + m[9] * nz;
    let wz = m[2] * nx + m[6] * ny + m[10] * nz;
    let len = hypot3(wx, wy, wz);
    let len = if len != 0.0 && !len.is_nan() { len } else { 1.0 };
    let mut n = [wx / len, wy / len, wz / len];
    if n[0] * d[0] + n[1] * d[1] + n[2] * d[2] > 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    Some((best_t, along(o, d, best_t), n))
}

/// A model row's CPU geometry, as the host drew it (none for a row with none: it answers its box).
pub type Geometry<'a> = &'a dyn Fn(&Entry) -> Option<&'a FloorRow>;

/// `pickAutomap({ray, model, rec, markers, stats})`.
pub fn pick_automap(
    ray: Option<&Ray>,
    model: Option<&AutomapModel>,
    geometry: Geometry,
    rec: Option<&AutomapRecord>,
    markers: &[MarkerProxy],
    stats: &mut PickStats,
) -> Option<PickHit> {
    let ray = ray?;
    let (o, d) = (ray.origin, ray.dir);
    let mut best: Option<PickHit> = None;
    for mk in markers {
        let b = match (&mk.aabb, &mk.bounds, &mk.matrix) {
            (Some(a), _, _) => *a,
            (None, Some(b), Some(m)) => transform_bounds(b, m),
            _ => continue,
        };
        let Some(t) = ray_aabb(o, d, &b) else { continue };
        if best.as_ref().is_some_and(|h| t >= h.distance) {
            continue;
        }
        let point = along(o, d, t);
        best = Some(PickHit {
            name: Some(mk.name.clone()),
            marker: true,
            portal: mk.portal.clone(),
            id: mk.id,
            note: mk.note.clone(),
            teleporter_key: mk.teleporter_key.clone(),
            key: None,
            row: None,
            distance: t,
            point,
            normal: aabb_normal_at(&b, point),
        });
    }
    let marker_distance = best.as_ref().map(|h| h.distance).unwrap_or(f64::INFINITY);
    let mut geo: Option<PickHit> = None;
    for (ri, row) in model.map(|m| m.rows.as_slice()).unwrap_or(&[]).iter().enumerate() {
        if !rec.is_some_and(|r| r.revealed.contains(&row.key)) {
            continue;
        }
        let Some(boxt) = ray_aabb(o, d, &row.aabb) else { continue };
        if geo.as_ref().is_some_and(|g| boxt >= g.distance) {
            continue;
        }
        let g = geometry(row);
        let limit = geo.as_ref().map(|g| g.distance).unwrap_or(f64::INFINITY);
        let geo_hit = |distance: f64, point: [f64; 3], normal: [f64; 3]| PickHit {
            name: None,
            marker: false,
            portal: None,
            id: None,
            note: None,
            teleporter_key: None,
            key: Some(row.key.clone()),
            row: Some(ri),
            distance,
            point,
            normal,
        };
        if let Some((t, point, normal)) = g.and_then(|g| triangle_hit(o, d, g, limit, stats)) {
            geo = Some(geo_hit(t, point, normal));
            continue;
        }
        if g.is_some_and(|g| g.positions.is_some() && g.indices.is_some()) {
            continue;
        }
        let p = along(o, d, boxt);
        geo = Some(geo_hit(boxt, p, aabb_normal_at(&row.aabb, p)));
    }
    if let Some(g) = geo.as_ref() {
        if g.distance + TIE < marker_distance {
            return geo;
        }
    }
    best.or(geo)
}

/// `createAutomapPicker()`: the hover cache, keyed by the mouse position and the caller's stamp of everything else.
#[derive(Clone, Debug, Default)]
pub struct AutomapPicker {
    cached: Option<(f64, f64, String, Option<PickHit>)>,
    pub stats: PickStats,
}

/// One pick's inputs.
pub struct PickQuery<'a> {
    pub proj: &'a Mat4,
    pub view: &'a Mat4,
    pub panel_w: f64,
    pub panel_h: f64,
    pub px: f64,
    pub py: f64,
    pub model: Option<&'a AutomapModel>,
    pub geometry: Geometry<'a>,
    pub rec: Option<&'a AutomapRecord>,
    pub markers: &'a [MarkerProxy],
    pub stamp: &'a str,
}

impl AutomapPicker {
    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    /// The cached answer for the same position and stamp, else a traversal.
    pub fn pick(&mut self, q: &PickQuery) -> Option<PickHit> {
        if let Some((px, py, stamp, hit)) = &self.cached {
            if *px == q.px && *py == q.py && stamp == q.stamp {
                return hit.clone();
            }
        }
        self.stats.picks += 1;
        let ray = panel_ray(q.proj, q.view, q.panel_w, q.panel_h, q.px, q.py);
        let hit = pick_automap(ray.as_ref(), q.model, q.geometry, q.rec, q.markers, &mut self.stats);
        self.cached = Some((q.px, q.py, q.stamp.to_string(), hit.clone()));
        hit
    }
}
