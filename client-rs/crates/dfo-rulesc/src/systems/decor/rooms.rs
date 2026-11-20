//! `src/systems/decor/decorRooms.js`: a house's rooms, found in its own walls. The interior's collider is sampled on a
//! grid across its box: each column is cast down through every surface, a surface with headroom and a ceiling is a
//! floor, and floors in neighbouring columns a step apart with nothing between them at waist height are one room.
//! Stepped: a few hundred rays a call. The collider's ray is the host's, handed to each call.

use crate::js::{jsmath, round};

/// Metres between two samples of the floor.
pub const DECOR_ROOM_CELL: f64 = 1.0;
/// The most columns one house is sampled in.
pub const DECOR_ROOM_MAX_COLUMNS: f64 = 4096.0;
/// A floor has at least this much room above it.
pub const DECOR_ROOM_HEADROOM: f64 = 1.7;
/// And a ceiling within this.
pub const DECOR_ROOM_CEILING: f64 = 10.0;
/// The most rise between two floors of one room.
pub const DECOR_ROOM_STEP: f64 = 0.75;
/// The height over the higher floor the join's ray runs at.
pub const DECOR_ROOM_WAIST: f64 = 1.0;
/// The fewest floors a room has.
pub const DECOR_ROOM_MIN_CELLS: usize = 6;
/// The most surfaces a column is cast through.
pub const DECOR_ROOM_LEVELS: usize = 8;
/// A step's rays.
pub const DECOR_ROOM_RAYS_A_STEP: usize = 600;
/// The grid's offset off the box's round numbers.
pub const DECOR_ROOM_OFFSET: f64 = 0.0173;
/// The eye's height over a room's floor.
pub const DECOR_ROOM_EYE: f64 = 1.6;

/// A ray's hit: its distance and whether it met a back face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub dist: f64,
    pub back: bool,
}

/// The collider's ray (`raycastHit(origin, dir, max)`); None for no hit (or a throw).
pub type Ray<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> Option<Hit>;

/// A found room.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub id: usize,
    pub name: String,
    pub cells: usize,
    pub floor: f64,
    pub eye: [f64; 3],
}

/// A link between two neighbouring floors: the floors' points and the step from `a` to `b`.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub dir: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
struct Node {
    x: f64,
    y: f64,
    z: f64,
    col: usize,
}

/// The stepped search (`createDecorRooms`).
#[derive(Clone, Debug)]
pub struct DecorRooms {
    size: f64,
    nx: usize,
    nz: usize,
    x0: f64,
    z0: f64,
    top: f64,
    bottom: f64,
    nodes: Vec<Node>,
    by_col: Vec<Vec<usize>>,
    col: usize,
    link: usize,
    parent: Vec<usize>,
    found: Option<Vec<Room>>,
    room_of_root: Vec<(usize, usize)>,
    linked: Vec<(usize, usize, f64, f64)>,
}

fn cast(ray: &mut Ray, o: [f64; 3], d: [f64; 3], max: f64, back: Option<&mut bool>) -> f64 {
    let h = ray(o, d, max);
    if let Some(b) = back {
        *b = h.is_some_and(|h| h.back);
    }
    match h {
        Some(h) if h.dist >= 0.0 => h.dist,
        _ => f64::INFINITY,
    }
}

impl DecorRooms {
    /// A search over the interior's box `(min, max)` at `cell` metres (non-positive: the default).
    pub fn new(bx: Option<([f64; 3], [f64; 3])>, cell: f64) -> Self {
        let bx = bx.filter(|(lo, hi)| (0..3).all(|i| lo[i].is_finite() && hi[i].is_finite() && hi[i] >= lo[i]));
        let (span_x, span_z) = bx.map_or((0.0, 0.0), |(lo, hi)| (hi[0] - lo[0], hi[2] - lo[2]));
        let mut size = if cell > 0.0 { cell } else { DECOR_ROOM_CELL };
        while jsmath::ceil(span_x / size) * jsmath::ceil(span_z / size) > DECOR_ROOM_MAX_COLUMNS {
            size *= 1.25;
        }
        let n = |span: f64| if bx.is_some() { jsmath::max(1.0, jsmath::ceil(span / size)) as usize } else { 0 };
        let (nx, nz) = (n(span_x), n(span_z));
        let (x0, z0, top, bottom) = match bx {
            Some((lo, hi)) => (
                lo[0] + (span_x - (nx as f64 - 1.0) * size) / 2.0 + DECOR_ROOM_OFFSET,
                lo[2] + (span_z - (nz as f64 - 1.0) * size) / 2.0 + DECOR_ROOM_OFFSET,
                hi[1] + 0.5,
                lo[1] - 0.5,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        DecorRooms {
            size,
            nx,
            nz,
            x0,
            z0,
            top,
            bottom,
            nodes: Vec::new(),
            by_col: vec![Vec::new(); nx * nz],
            col: 0,
            link: 0,
            parent: Vec::new(),
            found: None,
            room_of_root: Vec::new(),
            linked: Vec::new(),
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[ra.max(rb)] = ra.min(rb);
        }
    }

    fn sample(&mut self, c: usize, ray: &mut Ray) -> usize {
        let x = self.x0 + (c % self.nx) as f64 * self.size;
        let z = self.z0 + (c / self.nx) as f64 * self.size;
        let mut y = self.top;
        let mut rays = 0;
        let (mut below, mut above) = (false, false);
        let mut level = 0;
        while level < DECOR_ROOM_LEVELS && y > self.bottom {
            level += 1;
            let d = cast(ray, [x, y, z], [0.0, -1.0, 0.0], y - self.bottom, Some(&mut below));
            rays += 1;
            if !d.is_finite() {
                break;
            }
            let fy = y - d;
            let head = cast(ray, [x, fy + 0.05, z], [0.0, 1.0, 0.0], DECOR_ROOM_CEILING, Some(&mut above));
            rays += 1;
            if below && above {
                y = fy - 0.05;
                continue;
            }
            if head >= DECOR_ROOM_HEADROOM && head.is_finite() {
                let i = self.nodes.len();
                self.nodes.push(Node { x, y: fy, z, col: c });
                self.parent.push(i);
                self.by_col[c].push(i);
            }
            y = fy - 0.05;
        }
        rays
    }

    fn join_node(&mut self, i: usize, ray: &mut Ray) -> usize {
        let a = self.nodes[i];
        let (cx, cz) = (a.col % self.nx, a.col / self.nx);
        let mut rays = 0;
        for (dx, dz) in [(1usize, 0usize), (0, 1)] {
            if cx + dx >= self.nx || cz + dz >= self.nz {
                continue;
            }
            for j in self.by_col[a.col + dx + dz * self.nx].clone() {
                let b = self.nodes[j];
                if (b.y - a.y).abs() > DECOR_ROOM_STEP {
                    continue;
                }
                let from = [a.x, jsmath::max(a.y, b.y) + DECOR_ROOM_WAIST, a.z];
                let d = cast(ray, from, [dx as f64, 0.0, dz as f64], self.size, None);
                rays += 1;
                if d >= self.size - 1e-6 {
                    self.join(i, j);
                    self.linked.push((i, j, dx as f64, dz as f64));
                }
            }
        }
        rays
    }

    fn finish(&mut self) {
        let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
        for i in 0..self.nodes.len() {
            let r = self.find(i);
            match groups.iter_mut().find(|g| g.0 == r) {
                Some(g) => g.1.push(i),
                None => groups.push((r, vec![i])),
            }
        }
        struct Kept {
            root: usize,
            cells: usize,
            floor: f64,
            eye: [f64; 3],
        }
        let nodes = &self.nodes;
        let mut kept: Vec<Kept> = groups
            .iter()
            .filter(|(_, g)| g.len() >= DECOR_ROOM_MIN_CELLS)
            .map(|(root, g)| {
                let floor = g.iter().map(|&i| nodes[i].y).fold(f64::INFINITY, jsmath::min);
                let cxm = g.iter().fold(0.0, |s, &i| s + nodes[i].x) / g.len() as f64;
                let czm = g.iter().fold(0.0, |s, &i| s + nodes[i].z) / g.len() as f64;
                let mut best = g[0];
                let mut best_d = f64::INFINITY;
                for &i in g {
                    let n = nodes[i];
                    let dd = (n.x - cxm) * (n.x - cxm) + (n.z - czm) * (n.z - czm) + (n.y - floor) * (n.y - floor);
                    if dd < best_d {
                        best_d = dd;
                        best = i;
                    }
                }
                let n = nodes[best];
                Kept { root: *root, cells: g.len(), floor, eye: [n.x, n.y + DECOR_ROOM_EYE, n.z] }
            })
            .collect();
        dfo_js::sort_by(&mut kept, |a, b| {
            ({
                let mut v = a.floor - b.floor;
                if v == 0.0 || v.is_nan() {
                    v = b.cells as f64 - a.cells as f64;
                }
                if v == 0.0 {
                    v = a.eye[0] - b.eye[0];
                }
                if v == 0.0 || v.is_nan() {
                    v = a.eye[2] - b.eye[2];
                }
                v.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
            }) as i8 as f64
        });
        self.room_of_root = kept.iter().enumerate().map(|(k, r)| (r.root, k)).collect();
        self.found = Some(
            kept.iter()
                .enumerate()
                .map(|(k, r)| Room {
                    id: k + 1,
                    name: format!("Room {}", k + 1),
                    cells: r.cells,
                    floor: r.floor,
                    eye: r.eye,
                })
                .collect(),
        );
    }

    /// Spends up to `budget` rays; true once the rooms are found.
    pub fn step(&mut self, budget: usize, ray: Ray) -> bool {
        let mut ray = ray;
        if self.found.is_some() {
            return true;
        }
        let cols = self.nx * self.nz;
        let mut spent = 0;
        while spent < budget && self.col < cols {
            let c = self.col;
            self.col += 1;
            spent += self.sample(c, &mut ray);
        }
        while spent < budget && self.col >= cols && self.link < self.nodes.len() {
            let l = self.link;
            self.link += 1;
            spent += self.join_node(l, &mut ray);
        }
        if self.col >= cols && self.link >= self.nodes.len() {
            self.finish();
        }
        self.found.is_some()
    }

    /// Whether the rooms are found.
    pub fn done(&self) -> bool {
        self.found.is_some()
    }

    /// The rooms, lowest floor first, once found.
    pub fn rooms(&self) -> Option<&[Room]> {
        self.found.as_deref()
    }

    /// The room a point stands in: the nearest floor within two samples, a little below the point.
    pub fn room_of(&mut self, p: [f64; 3]) -> Option<Room> {
        if self.found.is_none() || self.nx == 0 {
            return None;
        }
        let cx = round((p[0] - self.x0) / self.size);
        let cz = round((p[2] - self.z0) / self.size);
        let mut best: Option<usize> = None;
        let mut best_d = f64::INFINITY;
        let mut r = 0i64;
        while r <= 2 && best.is_none() {
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let (gx, gz) = (cx + dx as f64, cz + dz as f64);
                    if gx < 0.0 || gz < 0.0 || gx >= self.nx as f64 || gz >= self.nz as f64 {
                        continue;
                    }
                    for i in self.by_col[gx as usize + gz as usize * self.nx].clone() {
                        let n = self.nodes[i];
                        let below = p[1] - n.y;
                        if below < -0.3 || below > 3.5 {
                            continue;
                        }
                        let root = self.find(i);
                        let Some(&(_, k)) = self.room_of_root.iter().find(|x| x.0 == root) else { continue };
                        let d = (n.x - p[0]) * (n.x - p[0]) + (n.z - p[2]) * (n.z - p[2]) + below * 0.01;
                        if d < best_d {
                            best_d = d;
                            best = Some(k);
                        }
                    }
                }
            }
            r += 1;
        }
        best.and_then(|k| self.found.as_ref()?.get(k).cloned())
    }

    /// Once done, every pair of neighbouring floors the eye passes between.
    pub fn links(&self) -> Option<Vec<Link>> {
        self.found.as_ref()?;
        Some(
            self.linked
                .iter()
                .map(|&(i, j, dx, dz)| {
                    let (a, b) = (self.nodes[i], self.nodes[j]);
                    Link { a: [a.x, a.y, a.z], b: [b.x, b.y, b.z], dir: [dx, 0.0, dz] }
                })
                .collect(),
        )
    }

    /// How far along, 0..1: the columns, then the joins.
    pub fn progress(&self) -> f64 {
        if self.found.is_some() {
            return 1.0;
        }
        (self.col + self.link) as f64 / jsmath::max(1.0, (self.nx * self.nz + self.nodes.len()) as f64)
    }
}
