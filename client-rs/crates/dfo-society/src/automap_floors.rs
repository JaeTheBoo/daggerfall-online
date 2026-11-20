//! The automap's floors (`src/systems/automap/automapFloors.js`): a Daggerfall dungeon has no floor field, so the map
//! derives its storeys from the flat floors its models stand on, finds the stairs between them, groups storeys that
//! never lie over one another into sheets, and cuts a storey's plan into wall and opening edges. No drawing: the ink
//! renderer's outline linker is handed in.

use crate::party_js::{cos, fround, hypot3};
use dfo_sheet::js;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// motor.js's slope limit, capsule and step.
pub const SLOPE_LIMIT_DEG: f64 = 70.0;
pub const CAPSULE_HEIGHT: f64 = 1.8;
pub const STEP_OFFSET: f64 = 0.5;
pub const FLOOR_MIN_GAP: f64 = CAPSULE_HEIGHT + 1.2;
pub const PLAN_CELL: f64 = 1.0;
pub const MIN_TRI_AREA: f64 = 0.05;
pub const LEVEL_TOL: f64 = 0.1;
pub const STOREY_MIN_AREA: f64 = 12.0;
pub const STOREY_NEAR: f64 = 1.0;
pub const STAIR_RISE: f64 = 2.0 * STEP_OFFSET + 0.2;
pub const SHEET_OVERLAP: i32 = 4;
pub const LINK_JOIN: i64 = 2;

/// `FLOOR_NY`: a triangle is a floor when its normal leans up no further than the motor's slope limit.
pub fn floor_ny() -> f64 {
    cos((SLOPE_LIMIT_DEG * std::f64::consts::PI) / 180.0)
}

/// `LEVEL_NY`: the lean a triangle may have and still vote for a storey.
pub fn level_ny() -> f64 {
    cos((20.0 * std::f64::consts::PI) / 180.0)
}

/// A model's CPU geometry: positions (x, y, z), triangle indices, the file's per-vertex normals, and its placement
/// (a column-major 4x4; none when already in world space).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloorRow {
    pub positions: Option<Vec<f64>>,
    pub indices: Option<Vec<u32>>,
    pub normals: Option<Vec<f64>>,
    pub matrix: Option<[f64; 16]>,
}

/// An up-facing triangle in world space: its mean height, area, whether flat enough to vote, its plan footprint and
/// (for a model's triangle) its corners' heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorTri {
    pub y: f64,
    pub area: f64,
    pub flat: Option<bool>,
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub cx: f64,
    pub cz: f64,
    pub ay: Option<f64>,
    pub by: Option<f64>,
    pub cy: Option<f64>,
}

fn tx(m: Option<&[f64; 16]>, x: f64, y: f64, z: f64) -> [f64; 3] {
    match m {
        None => [x, y, z],
        Some(m) => [
            m[0] * x + m[4] * y + m[8] * z + m[12],
            m[1] * x + m[5] * y + m[9] * z + m[13],
            m[2] * x + m[6] * y + m[10] * z + m[14],
        ],
    }
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn file_up(m: Option<&[f64; 16]>, n: &[f64], i0: usize, i1: usize, i2: usize) -> f64 {
    let mut x = at(n, i0) + at(n, i1) + at(n, i2);
    let mut y = at(n, i0 + 1) + at(n, i1 + 1) + at(n, i2 + 1);
    let mut z = at(n, i0 + 2) + at(n, i1 + 2) + at(n, i2 + 2);
    if let Some(m) = m {
        let ny = m[1] * x + m[5] * y + m[9] * z;
        let nx = m[0] * x + m[4] * y + m[8] * z;
        let nz = m[2] * x + m[6] * y + m[10] * z;
        x = nx;
        y = ny;
        z = nz;
    }
    let len = hypot3(x, y, z);
    if len > 0.0 {
        y / len
    } else {
        f64::NAN
    }
}

fn row_floor_triangles(r: &FloorRow, out: &mut Vec<FloorTri>) {
    let (Some(p), Some(idx)) = (r.positions.as_deref(), r.indices.as_deref()) else { return };
    let m = r.matrix.as_ref();
    let (floor_ny, level_ny) = (floor_ny(), level_ny());
    let mut i = 0;
    while i + 2 < idx.len() {
        let (i0, i1, i2) = (idx[i] as usize * 3, idx[i + 1] as usize * 3, idx[i + 2] as usize * 3);
        i += 3;
        let a = tx(m, at(p, i0), at(p, i0 + 1), at(p, i0 + 2));
        let b = tx(m, at(p, i1), at(p, i1 + 1), at(p, i1 + 2));
        let c = tx(m, at(p, i2), at(p, i2 + 1), at(p, i2 + 2));
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let nx = uy * vz - uz * vy;
        let ny = uz * vx - ux * vz;
        let nz = ux * vy - uy * vx;
        let len = hypot3(nx, ny, nz);
        if !(len > 0.0) {
            continue;
        }
        let area = len / 2.0;
        if area < MIN_TRI_AREA {
            continue;
        }
        let up = match r.normals.as_deref() {
            Some(n) => file_up(m, n, i0, i1, i2),
            None => ny.abs() / len,
        };
        if !(up >= floor_ny) {
            continue;
        }
        out.push(FloorTri {
            y: (a[1] + b[1] + c[1]) / 3.0,
            area,
            flat: Some(up >= level_ny),
            ax: a[0],
            az: a[2],
            bx: b[0],
            bz: b[2],
            cx: c[0],
            cz: c[2],
            ay: Some(a[1]),
            by: Some(b[1]),
            cy: Some(c[1]),
        });
    }
}

/// `floorTriangles(rows)`: every up-facing triangle of these rows, in world space. (The JS caches each row's; this
/// recomputes them.)
pub fn floor_triangles(rows: &[&FloorRow]) -> Vec<FloorTri> {
    let mut out = Vec::new();
    for r in rows {
        row_floor_triangles(r, &mut out);
    }
    out
}

/// A storey: its height, the heights it spans, its label.
#[derive(Clone, Debug, PartialEq)]
pub struct Floor {
    pub index: usize,
    pub y: f64,
    pub y0: f64,
    pub y1: f64,
    pub label: String,
}

#[derive(Clone, Copy, Debug)]
struct Level {
    sum: f64,
    area: f64,
    lo: f64,
    hi: f64,
    y: f64,
}

/// Ascending; a NaN (never in real data) sorts first so the order stays total and Rust's sort cannot panic.
pub(crate) fn by_y(a: f64, b: f64) -> std::cmp::Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal),
    }
}

fn min_of(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(f64::INFINITY, js::min)
}

fn max_of(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(f64::NEG_INFINITY, js::max)
}

/// `deriveFloors(tris, {minGap, minArea})`: the storeys, bottom first. Flat surfaces at one height are a level; levels
/// chain into runs by the headroom rule; inside a run each level carrying a real floor far enough from a bigger one
/// anchors a storey, and every level belongs to the nearest anchor.
pub fn derive_floors(tris: &[FloorTri], min_gap: f64, min_area: f64) -> Vec<Floor> {
    if tris.is_empty() {
        return Vec::new();
    }
    let voters: Vec<&FloorTri> = tris.iter().filter(|t| t.flat != Some(false)).collect();
    let mut sorted: Vec<&FloorTri> = if voters.is_empty() { tris.iter().collect() } else { voters };
    sorted.sort_by(|a, b| by_y(a.y, b.y));
    let mut levels: Vec<Level> = Vec::new();
    for t in sorted {
        match levels.last_mut() {
            Some(last) if t.y - last.hi <= LEVEL_TOL => {
                last.sum += t.y * t.area;
                last.area += t.area;
                last.hi = t.y;
            }
            _ => levels.push(Level { sum: t.y * t.area, area: t.area, lo: t.y, hi: t.y, y: 0.0 }),
        }
    }
    for l in &mut levels {
        l.y = if l.area > 0.0 { l.sum / l.area } else { l.lo };
    }
    let mut runs: Vec<Vec<Level>> = Vec::new();
    for l in levels {
        match runs.last_mut() {
            Some(last) if l.lo - last[last.len() - 1].hi <= min_gap => last.push(l),
            _ => runs.push(vec![l]),
        }
    }
    let mut storeys: Vec<(f64, f64, f64)> = Vec::new();
    for run in &runs {
        let mut big: Vec<&Level> = run.iter().filter(|v| v.area >= min_area).collect();
        big.sort_by(|a, b| by_y(b.area, a.area));
        let mut anchors: Vec<&Level> = Vec::new();
        for l in big {
            if anchors.iter().all(|a| (a.y - l.y).abs() >= min_gap) {
                anchors.push(l);
            }
        }
        if anchors.is_empty() {
            let sum = run.iter().fold(0.0, |n, l| n + l.sum);
            let area = run.iter().fold(0.0, |n, l| n + l.area);
            storeys.push((if area > 0.0 { sum / area } else { run[0].lo }, run[0].lo, run[run.len() - 1].hi));
            continue;
        }
        anchors.sort_by(|a, b| by_y(a.y, b.y));
        let mut mine: Vec<Vec<&Level>> = vec![Vec::new(); anchors.len()];
        for l in run {
            let mut best = 0;
            let mut best_d = f64::INFINITY;
            for (i, a) in anchors.iter().enumerate() {
                let d = (a.y - l.y).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            mine[best].push(l);
        }
        for (a, ls) in anchors.iter().zip(&mine) {
            let near: Vec<&&Level> = ls.iter().filter(|l| (l.y - a.y).abs() <= STOREY_NEAR).collect();
            let sum = near.iter().fold(0.0, |n, l| n + l.sum);
            let area = near.iter().fold(0.0, |n, l| n + l.area);
            storeys.push((
                if area > 0.0 { sum / area } else { a.y },
                min_of(ls.iter().map(|l| l.lo)),
                max_of(ls.iter().map(|l| l.hi)),
            ));
        }
    }
    storeys
        .into_iter()
        .enumerate()
        .map(|(index, (y, y0, y1))| Floor { index, y, y0, y1, label: format!("Floor {}", index + 1) })
        .collect()
}

/// `floorAt(floors, y)`: the nearest storey; -1 with none.
pub fn floor_at(floors: &[Floor], y: f64) -> i64 {
    if floors.is_empty() {
        return -1;
    }
    let mut best = 0;
    let mut best_d = f64::INFINITY;
    for (i, f) in floors.iter().enumerate() {
        let d = (f.y - y).abs();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best as i64
}

/// `surfaceY(t, px, pz)`: the triangle's own plane read at the point, or its mean height.
pub fn surface_y(t: &FloorTri, px: f64, pz: f64) -> f64 {
    let (Some(ay), Some(by), Some(cy)) = (t.ay, t.by, t.cy) else { return t.y };
    let det = (t.bz - t.cz) * (t.ax - t.cx) + (t.cx - t.bx) * (t.az - t.cz);
    if !(det.abs() > 1e-12) {
        return t.y;
    }
    let l1 = ((t.bz - t.cz) * (px - t.cx) + (t.cx - t.bx) * (pz - t.cz)) / det;
    let l2 = ((t.cz - t.az) * (px - t.cx) + (t.ax - t.cx) * (pz - t.cz)) / det;
    l1 * ay + l2 * by + (1.0 - l1 - l2) * cy
}

fn storey_band(floors: &[Floor], set: &[usize]) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &i in set {
        let below = if i > 0 { (floors[i - 1].y + floors[i].y) / 2.0 } else { f64::NEG_INFINITY };
        let above = if i + 1 < floors.len() { (floors[i].y + floors[i + 1].y) / 2.0 } else { f64::INFINITY };
        if below < lo {
            lo = below;
        }
        if above > hi {
            hi = above;
        }
    }
    (lo - 1e-6, hi + 1e-6)
}

/// The storeys a plan cuts: one index (clamped), or a sheet's list.
#[derive(Clone, Debug, PartialEq)]
pub enum Wanted {
    One(Option<i64>),
    Many(Vec<f64>),
}

fn storey_set(floors: &[Floor], wanted: &Wanted) -> Vec<usize> {
    match wanted {
        Wanted::Many(list) => {
            let mut s: Vec<usize> = list
                .iter()
                .filter(|&&i| crate::party_js::is_integer(i) && i >= 0.0 && i < floors.len() as f64)
                .map(|&i| i as usize)
                .collect();
            s.sort();
            s
        }
        Wanted::One(w) => {
            let top = floors.len() as i64 - 1;
            vec![w.unwrap_or(0).min(top).max(0) as usize]
        }
    }
}

fn triangles_for(tris: &[FloorTri], floors: &[Floor], set: &[usize]) -> Vec<FloorTri> {
    let (lo, hi) = storey_band(floors, set);
    tris.iter()
        .filter(|t| {
            let (top, bottom) = match (t.ay, t.by, t.cy) {
                (Some(a), b, c) => {
                    let (b, c) = (b.unwrap_or(f64::NAN), c.unwrap_or(f64::NAN));
                    (js::max(js::max(a, b), c), js::min(js::min(a, b), c))
                }
                _ => (t.y, t.y),
            };
            top > lo && bottom <= hi
        })
        .copied()
        .collect()
}

/// A plan's grid bounds (world units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x0: f64,
    pub z0: f64,
    pub x1: f64,
    pub z1: f64,
}

/// `planBounds(tris, cell)`: the triangles' plan bounds grown by one cell.
pub fn plan_bounds(tris: &[FloorTri], cell: f64) -> Option<Bounds> {
    let (mut x0, mut z0, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for t in tris {
        x0 = js::min(js::min(js::min(x0, t.ax), t.bx), t.cx);
        x1 = js::max(js::max(js::max(x1, t.ax), t.bx), t.cx);
        z0 = js::min(js::min(js::min(z0, t.az), t.bz), t.cz);
        z1 = js::max(js::max(js::max(z1, t.az), t.bz), t.cz);
    }
    if !(x1 >= x0) {
        return None;
    }
    Some(Bounds { x0: x0 - cell, z0: z0 - cell, x1: x1 + cell, z1: z1 + cell })
}

fn in_tri(px: f64, pz: f64, t: &FloorTri) -> bool {
    let d1 = (px - t.bx) * (t.az - t.bz) - (t.ax - t.bx) * (pz - t.bz);
    let d2 = (px - t.cx) * (t.bz - t.cz) - (t.bx - t.cx) * (pz - t.cz);
    let d3 = (px - t.ax) * (t.cz - t.az) - (t.cx - t.ax) * (pz - t.az);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// A grid of covered cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Occupancy {
    pub w: usize,
    pub h: usize,
    pub cell: f64,
    pub x0: f64,
    pub z0: f64,
    pub covered: Vec<u8>,
}

impl Occupancy {
    /// `at(x, y)`.
    pub fn at(&self, x: i64, y: i64) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.w
            && (y as usize) < self.h
            && self.covered[y as usize * self.w + x as usize] == 1
    }
}

fn grid_size(b: &Bounds, cell: f64) -> (usize, usize) {
    let w = js::max(1.0, ((b.x1 - b.x0) / cell).ceil());
    let h = js::max(1.0, ((b.z1 - b.z0) / cell).ceil());
    (w as usize, h as usize)
}

/// `eachCellOf(t, b, w, h, cell, visit)`: every cell whose centre lies under the triangle.
fn each_cell_of(t: &FloorTri, b: &Bounds, w: usize, h: usize, cell: f64, visit: &mut dyn FnMut(usize, f64, f64)) {
    let gx0 = js::max(0.0, ((js::min(js::min(t.ax, t.bx), t.cx) - b.x0) / cell).floor());
    let gx1 = js::min(w as f64 - 1.0, ((js::max(js::max(t.ax, t.bx), t.cx) - b.x0) / cell).ceil());
    let gz0 = js::max(0.0, ((js::min(js::min(t.az, t.bz), t.cz) - b.z0) / cell).floor());
    let gz1 = js::min(h as f64 - 1.0, ((js::max(js::max(t.az, t.bz), t.cz) - b.z0) / cell).ceil());
    let mut gz = gz0;
    while gz <= gz1 {
        let pz = b.z0 + (gz + 0.5) * cell;
        let mut gx = gx0;
        while gx <= gx1 {
            let px = b.x0 + (gx + 0.5) * cell;
            if in_tri(px, pz, t) {
                visit(gz as usize * w + gx as usize, px, pz);
            }
            gx += 1.0;
        }
        gz += 1.0;
    }
}

/// `floorOccupancy(tris, {cell, bounds, keep})`: a cell is covered when its centre lies under a triangle (and, with
/// `keep`, the triangle's own surface there passes it).
pub fn floor_occupancy(
    tris: &[FloorTri],
    cell: f64,
    bounds: Option<Bounds>,
    keep: Option<&dyn Fn(f64) -> bool>,
) -> Option<Occupancy> {
    let b = bounds.or_else(|| plan_bounds(tris, cell))?;
    if tris.is_empty() {
        return None;
    }
    let (w, h) = grid_size(&b, cell);
    let mut covered = vec![0u8; w * h];
    for t in tris {
        each_cell_of(t, &b, w, h, cell, &mut |k, px, pz| {
            if covered[k] == 1 {
                return;
            }
            if keep.is_none_or(|f| f(surface_y(t, px, pz))) {
                covered[k] = 1;
            }
        });
    }
    Some(Occupancy { w, h, cell, x0: b.x0, z0: b.z0, covered })
}

/// A unit edge in grid cells: (x0, y0, x1, y1).
pub type Seg = [i64; 4];

/// `splitEdges(inside, open, width, height, pass)`: every edge between a revealed cell and another, sorted into an
/// opening (the far cell is real floor), a stair's pass onto another sheet (dropped), or a wall.
pub fn split_edges(
    inside: &dyn Fn(i64, i64) -> bool,
    open: &dyn Fn(i64, i64) -> bool,
    width: i64,
    height: i64,
    pass: Option<&dyn Fn(i64, i64) -> bool>,
) -> (Vec<Seg>, Vec<Seg>) {
    let (mut walls, mut openings) = (Vec::new(), Vec::new());
    let mut sort = |ox: i64, oy: i64, seg: Seg| {
        if open(ox, oy) {
            openings.push(seg);
        } else if !pass.is_some_and(|p| p(ox, oy)) {
            walls.push(seg);
        }
    };
    for y in 0..height {
        for x in 0..width {
            let here = inside(x, y);
            if x + 1 < width && here != inside(x + 1, y) {
                let (ox, oy) = if here { (x + 1, y) } else { (x, y) };
                sort(ox, oy, [x + 1, y, x + 1, y + 1]);
            }
            if y + 1 < height && here != inside(x, y + 1) {
                let (ox, oy) = if here { (x, y + 1) } else { (x, y) };
                sort(ox, oy, [x, y + 1, x + 1, y + 1]);
            }
        }
    }
    (walls, openings)
}

/// `levelField(rows, floors, {cell, bounds})`: every walkable surface laid on the plan's grid a cell at a time, packed
/// by cell (`start[k]..start[k+1]`), with its height (stored as a single), its storey and its row.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelField {
    pub w: usize,
    pub h: usize,
    pub cell: f64,
    pub x0: f64,
    pub z0: f64,
    pub start: Vec<i32>,
    pub y: Vec<f64>,
    pub storey: Vec<i16>,
    pub row: Vec<i32>,
    pub count: usize,
}

/// `levelField(rows, floors, {cell, bounds})`.
pub fn level_field(rows: &[&FloorRow], floors: &[Floor], cell: f64, bounds: Option<Bounds>) -> Option<LevelField> {
    if rows.is_empty() || floors.is_empty() {
        return None;
    }
    let b = bounds.or_else(|| plan_bounds(&floor_triangles(rows), cell))?;
    let (w, h) = grid_size(&b, cell);
    let (mut cells_of, mut ys, mut row_of) = (Vec::new(), Vec::new(), Vec::new());
    for (ri, r) in rows.iter().enumerate() {
        for t in floor_triangles(&[r]) {
            each_cell_of(&t, &b, w, h, cell, &mut |k, px, pz| {
                cells_of.push(k);
                ys.push(surface_y(&t, px, pz));
                row_of.push(ri as i32);
            });
        }
    }
    let n = cells_of.len();
    let mut start = vec![0i32; w * h + 1];
    for &c in &cells_of {
        start[c + 1] += 1;
    }
    for k in 0..w * h {
        start[k + 1] += start[k];
    }
    let mut fill: Vec<i32> = start[..w * h].to_vec();
    let (mut y, mut storey, mut row) = (vec![0.0; n], vec![0i16; n], vec![0i32; n]);
    for e in 0..n {
        let at = fill[cells_of[e]] as usize;
        fill[cells_of[e]] += 1;
        y[at] = fround(ys[e]);
        storey[at] = floor_at(floors, ys[e]) as i16;
        row[at] = row_of[e];
    }
    Some(LevelField { w, h, cell, x0: b.x0, z0: b.z0, start, y, storey, row, count: n })
}

/// A stair between two storeys: where it leaves `from` (world), which way it goes on the plan, its own cells and the
/// far storey's cells it steps onto.
#[derive(Clone, Debug, PartialEq)]
pub struct StoreyLink {
    pub from: i64,
    pub to: i64,
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub cells: Vec<i32>,
    pub far: Vec<i32>,
}

/// `storeyLinks(field, {rise, join})`: wherever surfaces of two storeys meet in one cell or the next within `rise`,
/// gathered per ordered pair into stairs of cells within `join` of each other.
pub fn storey_links(field: Option<&LevelField>, rise: f64, join: i64) -> Vec<StoreyLink> {
    let Some(field) = field else { return Vec::new() };
    let (w, h) = (field.w as i64, field.h as i64);
    let (start, y, storey) = (&field.start, &field.y, &field.storey);
    // per ordered pair: the near cells, and the far cells each near cell steps onto
    let mut pairs: BTreeMap<i64, NearFar> = BTreeMap::new();
    let mut add = |s: i64, t: i64, a: i64, b: i64| {
        let p = pairs.entry(s * 65536 + t).or_default();
        p.0.insert(a);
        p.1.entry(a).or_default().insert(b);
    };
    let mut meet = |i: usize, a: i64, j: usize, b: i64| {
        let (s, t) = (storey[i] as i64, storey[j] as i64);
        if s == t || !((y[i] - y[j]).abs() <= rise) {
            return;
        }
        add(s, t, a, b);
        add(t, s, b, a);
    };
    for k in 0..w * h {
        let (e0, e1) = (start[k as usize] as usize, start[k as usize + 1] as usize);
        if e0 == e1 {
            continue;
        }
        let (gx, gz) = (k % w, k / w);
        for i in e0..e1 {
            for j in i + 1..e1 {
                meet(i, k, j, k);
            }
        }
        for n in [if gx + 1 < w { k + 1 } else { -1 }, if gz + 1 < h { k + w } else { -1 }] {
            if n < 0 {
                continue;
            }
            for i in e0..e1 {
                for j in start[n as usize] as usize..start[n as usize + 1] as usize {
                    meet(i, k, j, n);
                }
            }
        }
    }
    let centre = |cells: &[i64]| {
        let (mut sx, mut sz) = (0.0, 0.0);
        for &k in cells {
            sx += (k % w) as f64;
            sz += (k / w) as f64;
        }
        let n = cells.len() as f64;
        (field.x0 + (sx / n + 0.5) * field.cell, field.z0 + (sz / n + 0.5) * field.cell)
    };
    let mut links = Vec::new();
    for (key, (near, far)) in &pairs {
        let (from, to) = (key.div_euclid(65536), key.rem_euclid(65536));
        let mut left: HashSet<i64> = near.iter().copied().collect();
        for &seed in near {
            if !left.remove(&seed) {
                continue;
            }
            let mut comp = vec![seed];
            let mut q = 0;
            while q < comp.len() {
                let k = comp[q];
                q += 1;
                let (gx, gz) = (k % w, k / w);
                for dz in -join..=join {
                    for dx in -join..=join {
                        let (x, z) = (gx + dx, gz + dz);
                        if x < 0 || z < 0 || x >= w || z >= h {
                            continue;
                        }
                        let n = z * w + x;
                        if left.remove(&n) {
                            comp.push(n);
                        }
                    }
                }
            }
            comp.sort();
            let far_cells: Vec<i64> = comp
                .iter()
                .flat_map(|k| far.get(k).into_iter().flatten().copied())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let (x, z) = centre(&comp);
            let (fx, fz) = centre(&far_cells);
            let len = crate::party_js::hypot2(fx - x, fz - z);
            links.push(StoreyLink {
                from,
                to,
                x,
                z,
                dx: if len > 1e-6 { (fx - x) / len } else { 0.0 },
                dz: if len > 1e-6 { (fz - z) / len } else { 0.0 },
                cells: comp.iter().map(|&c| c as i32).collect(),
                far: far_cells.iter().map(|&c| c as i32).collect(),
            });
        }
    }
    links
}

/// A sheet: a floor of the map, a run of storeys none of which lies over another.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub index: usize,
    pub storeys: Vec<usize>,
    pub y: f64,
    pub y0: f64,
    pub y1: f64,
    pub label: String,
}

/// `groupSheets(field, floors, {overlap, rise})`: greedy from the bottom; a storey that stacks over one already on the
/// sheet in more than `overlap` cells starts the next.
pub fn group_sheets(field: Option<&LevelField>, floors: &[Floor], overlap: i32, rise: f64) -> Vec<Sheet> {
    let n = floors.len();
    if n == 0 {
        return Vec::new();
    }
    let mut stack = vec![0i32; n * n];
    let mut area = vec![0i32; n];
    if let Some(f) = field {
        let mut seen = vec![-1i64; n];
        let mut pair_seen = vec![-1i64; n * n];
        for k in 0..f.start.len().saturating_sub(1) {
            let (e0, e1) = (f.start[k] as usize, f.start[k + 1] as usize);
            for i in e0..e1 {
                let Ok(s) = usize::try_from(f.storey[i]) else { continue };
                if s >= n {
                    continue;
                }
                if seen[s] != k as i64 {
                    seen[s] = k as i64;
                    area[s] += 1;
                }
                for j in i + 1..e1 {
                    let Ok(t) = usize::try_from(f.storey[j]) else { continue };
                    if t >= n || t == s || !((f.y[i] - f.y[j]).abs() > rise) {
                        continue;
                    }
                    let pair = s.min(t) * n + s.max(t);
                    if pair_seen[pair] != k as i64 {
                        pair_seen[pair] = k as i64;
                        stack[pair] += 1;
                    }
                }
            }
        }
    }
    let mut runs: Vec<Vec<usize>> = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    for i in 0..n {
        if run.iter().all(|&j| stack[j * n + i] <= overlap) {
            run.push(i);
        } else {
            runs.push(std::mem::replace(&mut run, vec![i]));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs.into_iter()
        .enumerate()
        .map(|(index, storeys)| {
            let mut main = storeys[0];
            for &s in &storeys {
                if area[s] > area[main] {
                    main = s;
                }
            }
            Sheet {
                index,
                y: floors[main].y,
                y0: min_of(storeys.iter().map(|&s| floors[s].y0)),
                y1: max_of(storeys.iter().map(|&s| floors[s].y1)),
                label: format!("Floor {}", index + 1),
                storeys,
            }
        })
        .collect()
}

/// `sheetOfStorey(sheets, count)`: which sheet each storey is on (-1 for none).
pub fn sheet_of_storey(sheets: &[Sheet], count: usize) -> Vec<i16> {
    let mut out = vec![-1i16; count];
    for s in sheets {
        for &i in &s.storeys {
            if i < count {
                out[i] = s.index as i16;
            }
        }
    }
    out
}

/// `fieldOccupancy(field, storeys, {rowMask})`: a set of storeys' surfaces off the level field as an occupancy grid.
pub fn field_occupancy(field: Option<&LevelField>, storeys: &[i64], row_mask: Option<&[u8]>) -> Option<Occupancy> {
    let f = field?;
    let want: HashSet<i64> = storeys.iter().copied().collect();
    let mut covered = vec![0u8; f.w * f.h];
    for (k, c) in covered.iter_mut().enumerate() {
        for e in f.start[k] as usize..f.start[k + 1] as usize {
            let row_ok = match row_mask {
                None => true,
                Some(m) => m.get(f.row[e] as usize).is_some_and(|&v| v != 0),
            };
            if want.contains(&(f.storey[e] as i64)) && row_ok {
                *c = 1;
                break;
            }
        }
    }
    Some(Occupancy { w: f.w, h: f.h, cell: f.cell, x0: f.x0, z0: f.z0, covered })
}

/// A chain of points in world units (x, z).
pub type Chain = Vec<(f64, f64)>;

/// The ink renderer's two outline functions (ui/ink/inkMap.js), handed in: `segments` the plain outline of the
/// covered cells, `link` the joining of unit edges into chains (grid units).
pub struct Ink<'a> {
    pub segments: Option<SegmentsFn<'a>>,
    pub link: Option<LinkFn<'a>>,
}

/// `segments(inside, width, height)`: the plain outline's unit edges.
pub type SegmentsFn<'a> = &'a dyn Fn(&dyn Fn(i64, i64) -> bool, i64, i64) -> Vec<Seg>;
/// `link(segments)`: unit edges joined into chains.
pub type LinkFn<'a> = &'a dyn Fn(&[Seg]) -> Vec<Chain>;
/// A stair pair's near cells, and the far cells each near cell steps onto.
type NearFar = (BTreeSet<i64>, BTreeMap<i64, BTreeSet<i64>>);

/// `floorPlan`'s options.
pub struct PlanOpts<'a> {
    pub cell: f64,
    pub min_gap: f64,
    pub ink: Ink<'a>,
    pub floors: Option<Vec<Floor>>,
    pub bounds: Option<Bounds>,
    /// The storey's whole floor on the same grid, revealed or not: an edge onto it is an opening.
    pub full: Option<&'a Occupancy>,
    /// Cells on the plan's grid that are a stair's far side onto another sheet: left open.
    pub pass: Option<&'a HashSet<i64>>,
}

impl Default for PlanOpts<'_> {
    fn default() -> Self {
        PlanOpts {
            cell: PLAN_CELL,
            min_gap: FLOOR_MIN_GAP,
            ink: Ink { segments: None, link: None },
            floors: None,
            bounds: None,
            full: None,
            pass: None,
        }
    }
}

/// The whole plan for one storey (or a sheet's storeys).
#[derive(Clone, Debug, PartialEq)]
pub struct FloorPlan {
    pub floors: Vec<Floor>,
    pub index: i64,
    pub chains: Vec<Chain>,
    pub open_chains: Vec<Chain>,
    pub occupancy: Option<Occupancy>,
    pub bounds: Option<Bounds>,
}

/// `floorPlan(rows, wanted, opts)`: the storeys, and the chosen storey's wall and opening chains in world units.
pub fn floor_plan(rows: &[&FloorRow], wanted: &Wanted, o: PlanOpts) -> FloorPlan {
    let tris = floor_triangles(rows);
    let floors = match o.floors.filter(|f| !f.is_empty()) {
        Some(f) => f,
        None => derive_floors(&tris, o.min_gap, STOREY_MIN_AREA),
    };
    if floors.is_empty() {
        return FloorPlan { floors, index: -1, chains: vec![], open_chains: vec![], occupancy: None, bounds: o.bounds };
    }
    let set = storey_set(&floors, wanted);
    let index = set.first().map(|&i| i as i64).unwrap_or(-1);
    let want: HashSet<i64> = set.iter().map(|&i| i as i64).collect();
    let mine = if set.is_empty() { Vec::new() } else { triangles_for(&tris, &floors, &set) };
    let bounds = o.bounds.or_else(|| plan_bounds(&mine, o.cell));
    let keep = |y: f64| want.contains(&floor_at(&floors, y));
    let occ = floor_occupancy(&mine, o.cell, bounds, Some(&keep));
    let (Some(occ), Some(link)) = (occ.clone(), o.ink.link) else {
        return FloorPlan { floors, index, chains: vec![], open_chains: vec![], occupancy: occ, bounds };
    };
    if o.ink.segments.is_none() && o.full.is_none() {
        return FloorPlan { floors, index, chains: vec![], open_chains: vec![], occupancy: Some(occ), bounds };
    }
    let cell = o.cell;
    let to_world =
        |chain: Chain| -> Chain { chain.into_iter().map(|(x, y)| (occ.x0 + x * cell, occ.z0 + y * cell)).collect() };
    let (w, h) = (occ.w as i64, occ.h as i64);
    let inside = |x: i64, y: i64| occ.at(x, y);
    if let Some(full) = o.full.filter(|f| f.w == occ.w && f.h == occ.h && f.x0 == occ.x0 && f.z0 == occ.z0) {
        let through = |x: i64, y: i64| o.pass.is_some_and(|p| p.contains(&(y * w + x)));
        let has_pass = o.pass.is_some_and(|p| !p.is_empty());
        let open = |x: i64, y: i64| full.at(x, y);
        let (walls, openings) = split_edges(
            &inside,
            &open,
            w,
            h,
            if has_pass { Some(&through as &dyn Fn(i64, i64) -> bool) } else { None },
        );
        let chains = link(&walls).into_iter().map(to_world).collect();
        let open_chains = link(&openings).into_iter().map(to_world).collect();
        return FloorPlan { floors, index, chains, open_chains, occupancy: Some(occ.clone()), bounds };
    }
    let segs = match o.ink.segments {
        Some(s) => s(&inside, w, h),
        None => split_edges(&inside, &|_, _| false, w, h, None).0,
    };
    let chains = link(&segs).into_iter().map(to_world).collect();
    FloorPlan { floors, index, chains, open_chains: vec![], occupancy: Some(occ.clone()), bounds }
}
