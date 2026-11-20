//! Port of src/render/midRing.js: the middle ring's mesh - its vertices off the worker's heights (positions in the base
//! pixel's corner frame, normals, the far ring's tints read bilinearly, the sea's byte, the far ring's surface under
//! each vertex), the snow cap whitening a summit, the woods a vertex grows (the canopy's cover, colour and lift, eased
//! to the far ring's expectation at the rim), the painter's order of its cells and the runs a built pixel cuts.
//!
//! Left to the host: the GL buffers and draws. [`MidRingMesh`] keeps the vertex data, the ordered indices and the runs
//! a draw walks ((first index, count) each), which dfo-render's seam uploads and draws inside the far ring's pass.

use std::rc::Rc;

use dfo_js::jsmath::hypot2;

use crate::farflora::{query_flag, GroundArt, LandsWoods, TreeArt};
use crate::floracover::{
    canopy_cover, expected_trees, trees_per_tile, FloraSpec, FLORA_DIRT, FLORA_GRASS, FLORA_GROUND, FLORA_LIFT,
    FLORA_STONE, FLORA_WOOD, FLORA_WOOD_SHARE,
};
use crate::midring::{mid_ring_normals, mid_ring_side, MID_RADIUS, MID_REBUILD_DRIFT, MID_SUB};
use crate::sampler::TERRAIN_SIZE;
use crate::snowcap::{cap_share, whiten};

/// `?midring=off`: the middle ring's kill door.
pub fn mid_ring_disabled(search: &str) -> bool {
    query_flag(search, "midring=off")
}

/// How near a vertex must stand to the sea's floor to be the sea (world units).
pub const MID_SEA_EPS: f64 = 0.01;
/// How many vertex rows a step of the build lays.
pub const MID_ROWS_A_STEP: usize = 12;
/// The band (pixels, Chebyshev from the base pixel's centre) over which the woods ease to the far ring's expectation.
pub const MID_FLORA_EASE: [f64; 2] =
    [(MID_RADIUS - MID_REBUILD_DRIFT - 2) as f64, (MID_RADIUS - MID_REBUILD_DRIFT) as f64];

fn js_round(v: f64) -> f64 {
    dfo_js::round(v)
}

/// plantCanopy: the canopy's cover and colour written at vertex `k` (four bytes); answers the canopy's lift.
pub fn plant_canopy(canopy: &mut [u8], k: usize, trees: f64, art: Option<&TreeArt>) -> f64 {
    let cover = art.map_or(0.0, |a| canopy_cover(trees, a.w));
    let o = k * 4;
    canopy[o] = js_round(cover * 255.0) as i64 as u8;
    let Some(art) = art.filter(|_| cover > 0.0) else { return 0.0 };
    for c in 0..3 {
        canopy[o + 1 + c] = js_round(art.rgb[c]) as i64 as u8;
    }
    cover * art.h * FLORA_LIFT
}

/// layGround: the ground's tiles mixed by its classes' shares into `colors` at `o`; left as it was where none grows.
pub fn lay_ground(colors: &mut [u8], o: usize, ground: Option<&GroundArt>, dirt: f64, grass: f64, stone: f64) {
    let sum = dirt + grass + stone;
    let Some(g) = ground.filter(|_| sum > 0.0) else { return };
    for c in 0..3 {
        colors[o + c] = js_round((g.dirt[c] * dirt + g.grass[c] * grass + g.stone[c] * stone) / sum) as i64 as u8;
    }
}

fn smooth01(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// A pixel's climate flora (render/farFlora.js floraOf, with the WOODS byte).
#[derive(Clone)]
pub struct PixelFlora {
    pub spec: FloraSpec,
    pub lands: Option<Rc<dyn LandsWoods>>,
    pub art: Option<TreeArt>,
    pub ground: Option<GroundArt>,
    pub byte: f64,
}

impl PixelFlora {
    /// A spec that grows Trees (its own, or its zone's cover).
    fn grows(&self) -> bool {
        self.spec.tree_share > 0.0 || self.lands.as_ref().is_some_and(|l| l.cover_share() > 0.0)
    }
    /// floraCover.js treesPerTile with a zone's lands.
    fn trees_per_tile(&self, wood: f64, dirt: f64, grass: f64, stone: f64) -> f64 {
        match &self.lands {
            Some(l) if self.grows() => l.trees(l.wood_of(wood), dirt, grass, stone),
            Some(_) => 0.0,
            None => trees_per_tile(wood, dirt, grass, stone, &self.spec, self.byte),
        }
    }
    /// floraCover.js expectedTrees.
    fn expected(&self) -> f64 {
        match &self.lands {
            Some(l) if self.grows() => l.trees(l.woods(), 0.0, 1.0, 0.0),
            Some(_) => self.trees_per_tile(FLORA_WOOD_SHARE, 0.0, 1.0, 0.0),
            None => expected_trees(&self.spec, self.byte),
        }
    }
    /// floraCover.js landsTreesAt on the forest field's own value.
    fn lands_trees_at(&self, cover: u8, dirt: f64, grass: f64, stone: f64) -> f64 {
        match &self.lands {
            Some(l) if self.grows() => l.trees(l.wood_at(cover), dirt, grass, stone),
            _ => 0.0,
        }
    }
}

/// midRingVertices' inputs. `tint_at(px, py)` a pixel centre's colour; `ring_at` its height on the far ring; `snow_at`
/// its cap line (m above the sea); `flora` the worker's packed woods at each sample and `flora_at` a pixel's flora;
/// `cover` the forest field's own packed value at each sample.
pub struct MidRingInput<'a> {
    pub heights: &'a [f32],
    pub base_x: i32,
    pub base_y: i32,
    pub radius: i32,
    pub sub: i32,
    pub tint_at: &'a dyn Fn(i32, i32) -> [u8; 3],
    pub sea_y: f64,
    pub ring_at: Option<&'a dyn Fn(i32, i32) -> f64>,
    pub wet: Option<&'a [u8]>,
    pub snow_at: Option<&'a dyn Fn(i32, i32) -> f64>,
    pub flora: Option<&'a [u32]>,
    pub flora_at: Option<&'a dyn Fn(i32, i32) -> Option<PixelFlora>>,
    pub cover: Option<&'a [u8]>,
}

impl<'a> MidRingInput<'a> {
    /// The ring's inputs at MID_RADIUS and MID_SUB, with none of the optional fields.
    pub fn new(
        heights: &'a [f32],
        base_x: i32,
        base_y: i32,
        tint_at: &'a dyn Fn(i32, i32) -> [u8; 3],
        sea_y: f64,
    ) -> Self {
        MidRingInput {
            heights,
            base_x,
            base_y,
            radius: MID_RADIUS,
            sub: MID_SUB,
            tint_at,
            sea_y,
            ring_at: None,
            wet: None,
            snow_at: None,
            flora: None,
            flora_at: None,
            cover: None,
        }
    }
}

/// midRingVertices' answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MidRingVertices {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<u8>,
    pub sea: Vec<u8>,
    pub coarse: Vec<f32>,
    pub side: usize,
    /// The canopy's cover and colour, four bytes a vertex, when the woods were given.
    pub flora: Option<Vec<u8>>,
}

/// A build done a step at a time: each `step` answers None until the last, which answers the build.
pub trait HorizonSteps {
    type Out;
    fn step(&mut self) -> Option<Self::Out>;
}

/// runHorizonSteps: a stepped build run whole.
pub fn run_horizon_steps<S: HorizonSteps>(mut s: S) -> S::Out {
    loop {
        if let Some(v) = s.step() {
            return v;
        }
    }
}

/// midRingVertices: the ring's vertex data whole.
pub fn mid_ring_vertices(o: MidRingInput<'_>) -> MidRingVertices {
    run_horizon_steps(MidRingVertexSteps::new(o))
}

/// Pixel flora worked out once: the flora and the far ring's expectation of its trees.
type Expected = Option<(PixelFlora, f64)>;

/// midRingVertexSteps: the build a step at a time - a row of pixel centres' tints, then MID_ROWS_A_STEP vertex rows
/// (half as many with the woods), then MID_ROWS_A_STEP rows of normals and snow, the JS generator's own breaks.
pub struct MidRingVertexSteps<'a> {
    o: MidRingInput<'a>,
    side: usize,
    n: usize,
    tw: usize,
    cell: f64,
    unit: usize,
    rows_a_step: usize,
    ring: Vec<f32>,
    tints: Vec<u8>,
    caps: Option<Vec<f32>>,
    cap_at: Option<Vec<f32>>,
    pix_flora: Vec<Option<Expected>>,
    lifted: Vec<f32>,
    out: MidRingVertices,
}

impl<'a> MidRingVertexSteps<'a> {
    pub fn new(o: MidRingInput<'a>) -> Self {
        let side = mid_ring_side(o.radius, o.sub);
        let n = (2 * o.radius + 1) as usize;
        let tw = n + 2;
        let woods = o.flora.is_some() && o.flora_at.is_some();
        let mut ring = vec![0f32; tw * tw];
        if let Some(ring_at) = o.ring_at {
            for tj in 0..tw {
                for ti in 0..tw {
                    ring[tj * tw + ti] =
                        ring_at(o.base_x - o.radius - 1 + ti as i32, o.base_y + o.radius + 1 - tj as i32) as f32;
                }
            }
        }
        let out = MidRingVertices {
            positions: vec![0.0; side * side * 3],
            normals: vec![0.0; side * side * 3],
            colors: vec![0; side * side * 3],
            sea: vec![0; side * side],
            coarse: vec![0.0; side * side],
            side,
            flora: woods.then(|| vec![0; side * side * 4]),
        };
        MidRingVertexSteps {
            side,
            n,
            tw,
            cell: TERRAIN_SIZE / o.sub as f64,
            unit: 0,
            rows_a_step: if woods { MID_ROWS_A_STEP / 2 } else { MID_ROWS_A_STEP },
            ring,
            tints: vec![0; tw * tw * 3],
            caps: o.snow_at.map(|_| vec![0f32; tw * tw]),
            cap_at: o.snow_at.map(|_| vec![0f32; side * side]),
            pix_flora: if woods { vec![None; n * n] } else { Vec::new() },
            lifted: o.heights.to_vec(),
            out,
            o,
        }
    }

    fn chunks(&self) -> usize {
        self.side.div_ceil(MID_ROWS_A_STEP)
    }

    /// Whether unit `u` opens with a yield.
    fn breaks_before(&self, u: usize) -> bool {
        let (tw, side) = (self.tw, self.side);
        if u < tw {
            u > 0
        } else if u < tw + side {
            let gz = u - tw;
            gz > 0 && gz.is_multiple_of(self.rows_a_step)
        } else {
            true
        }
    }

    fn run(&mut self, u: usize) {
        let (tw, side) = (self.tw, self.side);
        if u < tw {
            self.tint_row(u)
        } else if u < tw + side {
            self.vertex_row(u - tw)
        } else {
            self.normal_rows((u - tw - side) * MID_ROWS_A_STEP)
        }
    }

    fn tint_row(&mut self, tj: usize) {
        let (tw, o) = (self.tw, &self.o);
        for ti in 0..tw {
            let (px, py) = (o.base_x - o.radius - 1 + ti as i32, o.base_y + o.radius + 1 - tj as i32);
            let t = (o.tint_at)(px, py);
            self.tints[(tj * tw + ti) * 3..(tj * tw + ti) * 3 + 3].copy_from_slice(&t);
            if let (Some(caps), Some(snow_at)) = (self.caps.as_mut(), o.snow_at) {
                caps[tj * tw + ti] = snow_at(px, py) as f32;
            }
        }
    }

    fn flora_of_pixel(&mut self, pi: usize, pj: usize) -> Expected {
        let k = pj * self.n + pi;
        if self.pix_flora[k].is_none() {
            let o = &self.o;
            let f = (o.flora_at.unwrap())(o.base_x - o.radius + pi as i32, o.base_y + o.radius - pj as i32);
            self.pix_flora[k] = Some(f.map(|f| {
                let e = f.expected();
                (f, e)
            }));
        }
        self.pix_flora[k].clone().unwrap()
    }

    fn vertex_row(&mut self, gz: usize) {
        let (side, tw, n, cell) = (self.side, self.tw, self.n, self.cell);
        let (radius, sub) = (self.o.radius as f64, self.o.sub as f64);
        let sub_u = self.o.sub as usize;
        let fz = (gz as f64 - sub / 2.0) / sub + 1.0;
        let kz = ((tw - 2) as f64).min(fz.floor().max(0.0));
        let wz = 1f64.min((fz - kz).max(0.0));
        let kz = kz as usize;
        for gx in 0..side {
            let v = gz * side + gx;
            let o = v * 3;
            let h = self.o.heights[v];
            let pos_x = ((gx as f64 - radius * sub) * cell) as f32;
            let pos_z = ((gz as f64 - radius * sub) * cell) as f32;
            self.out.positions[o] = pos_x;
            self.out.positions[o + 1] = h;
            self.out.positions[o + 2] = pos_z;
            let fx = (gx as f64 - sub / 2.0) / sub + 1.0;
            let kx = ((tw - 2) as f64).min(fx.floor().max(0.0));
            let wx = 1f64.min((fx - kx).max(0.0));
            let kx = kx as usize;
            let a = (kz * tw + kx) * 3;
            let (b, c) = (a + 3, a + tw * 3);
            let d = c + 3;
            let t = |i: usize| self.tints[i] as f64;
            for k in 0..3 {
                self.out.colors[o + k] = js_round(
                    (t(a + k) * (1.0 - wx) + t(b + k) * wx) * (1.0 - wz) + (t(c + k) * (1.0 - wx) + t(d + k) * wx) * wz,
                ) as i64 as u8;
            }
            if let (Some(cap_at), Some(caps)) = (self.cap_at.as_mut(), self.caps.as_ref()) {
                let q = |i: usize| caps[i / 3] as f64;
                cap_at[v] =
                    ((q(a) * (1.0 - wx) + q(b) * wx) * (1.0 - wz) + (q(c) * (1.0 - wx) + q(d) * wx) * wz) as f32;
            }
            self.out.coarse[v] = if self.o.ring_at.is_some() {
                let r = |i: usize| self.ring[i] as f64;
                let (h00, h10) = (r((kz + 1) * tw + kx), r((kz + 1) * tw + kx + 1));
                let (h01, h11) = (r(kz * tw + kx), r(kz * tw + kx + 1));
                let (u, w) = (wx, 1.0 - wz);
                (if u >= w { h00 + u * (h10 - h00) + w * (h11 - h10) } else { h00 + w * (h01 - h00) + u * (h11 - h01) })
                    as f32
            } else {
                h
            };
            if (h as f64 - self.o.sea_y).abs() < MID_SEA_EPS || self.o.wet.is_some_and(|w| w[v] != 0) {
                self.out.sea[v] = 255;
            } else if self.out.flora.is_some() {
                let f = self.flora_of_pixel((n - 1).min(gx / sub_u), (n - 1).min(gz / sub_u));
                let Some((f, expected)) = f else { continue };
                let p = self.o.flora.unwrap()[v];
                let share = |s: u32| ((p >> s) & 255) as f64 / 255.0;
                let (dirt, grass, stone) = (share(FLORA_DIRT), share(FLORA_GRASS), share(FLORA_STONE));
                let reach = (pos_x as f64 / TERRAIN_SIZE - 0.5).abs().max((pos_z as f64 / TERRAIN_SIZE - 0.5).abs());
                let ease = smooth01((reach - MID_FLORA_EASE[0]) / (MID_FLORA_EASE[1] - MID_FLORA_EASE[0]));
                let near = match self.o.cover {
                    Some(cover) if f.lands.is_some() => f.lands_trees_at(cover[v], dirt, grass, stone),
                    _ => f.trees_per_tile(share(FLORA_WOOD), dirt, grass, stone),
                };
                let trees = near * (1.0 - ease) + expected * ease;
                let g = FLORA_GROUND;
                lay_ground(
                    &mut self.out.colors,
                    o,
                    f.ground.as_ref(),
                    dirt + (g[0] - dirt) * ease,
                    grass + (g[1] - grass) * ease,
                    stone + (g[2] - stone) * ease,
                );
                let lift = plant_canopy(self.out.flora.as_mut().unwrap(), v, trees, f.art.as_ref());
                self.lifted[v] = (h as f64 + lift) as f32;
                self.out.positions[o + 1] = self.lifted[v];
            }
        }
    }

    fn normal_rows(&mut self, z0: usize) {
        let side = self.side;
        let z1 = side.min(z0 + MID_ROWS_A_STEP);
        mid_ring_normals(&self.lifted, side, self.o.sub, &mut self.out.normals, z0, z1);
        let Some(cap_at) = self.cap_at.as_ref() else { return };
        for v in z0 * side..z1 * side {
            if self.out.sea[v] != 0 {
                continue;
            }
            let share = cap_share(
                self.o.heights[v] as f64 - self.o.sea_y,
                self.out.normals[v * 3 + 1] as f64,
                cap_at[v] as f64,
            );
            whiten(&mut self.out.colors, v * 3, share);
            if let Some(woods) = self.out.flora.as_mut().filter(|w| w[v * 4] != 0) {
                whiten(woods, v * 4 + 1, share);
            }
        }
    }
}

impl HorizonSteps for MidRingVertexSteps<'_> {
    type Out = MidRingVertices;
    fn step(&mut self) -> Option<MidRingVertices> {
        let total = self.tw + self.side + self.chunks();
        let mut fresh = true;
        while self.unit < total {
            if !fresh && self.breaks_before(self.unit) {
                return None;
            }
            fresh = false;
            self.run(self.unit);
            self.unit += 1;
        }
        Some(std::mem::take(&mut self.out))
    }
}

/// One pixel of the painter's order: its place, where its cells start in the indices, and its distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrderPixel {
    pub px: i32,
    pub py: i32,
    pub at: usize,
    pub d: f64,
}

/// midRingOrder's answer: the indices (16-bit where the ring's vertices fit, `wide` else) and the order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MidRingOrder {
    pub indices: Vec<u32>,
    pub wide: bool,
    pub order: Vec<OrderPixel>,
}

/// A pixel's sub x sub cells as offsets from its south-west vertex, in the far ring's winding, for each quarter the
/// traveller sees it from (bit 0: east of them, the east cells first; bit 1: north, the north first).
fn cell_templates(side: usize, sub: usize) -> [Vec<usize>; 4] {
    std::array::from_fn(|q| {
        let mut t = Vec::with_capacity(sub * sub * 6);
        for jj in 0..sub {
            let j = if q & 2 != 0 { sub - 1 - jj } else { jj };
            for ii in 0..sub {
                let i = if q & 1 != 0 { sub - 1 - ii } else { ii };
                let i0 = j * side + i;
                let (i1, i2) = (i0 + 1, i0 + side);
                t.extend_from_slice(&[i0, i2, i2 + 1, i0, i2 + 1, i1]);
            }
        }
        t
    })
}

/// midRingOrder: the footprint's pixels farthest first from the traveller's pixel (cur_x, cur_y), each its cells
/// farthest first along each axis.
pub fn mid_ring_order(base_x: i32, base_y: i32, cur_x: i32, cur_y: i32, radius: i32, sub: i32) -> MidRingOrder {
    let n = (2 * radius + 1) as usize;
    let side = mid_ring_side(radius, sub);
    let sub = sub as usize;
    let mut pixels = Vec::with_capacity(n * n);
    for pj in 0..n {
        for pi in 0..n {
            let (px, py) = (base_x - radius + pi as i32, base_y + radius - pj as i32);
            pixels.push((px, py, pi, pj, hypot2((px - cur_x) as f64, (py - cur_y) as f64)));
        }
    }
    // stable, as the JS sort: farthest first, then by row and column
    pixels.sort_by(|a, b| b.4.total_cmp(&a.4).then(a.3.cmp(&b.3)).then(a.2.cmp(&b.2)));
    let tpl = cell_templates(side, sub);
    let per = sub * sub * 6;
    let mut indices = Vec::with_capacity(n * n * per);
    let mut order = Vec::with_capacity(n * n);
    for (px, py, pi, pj, d) in pixels {
        order.push(OrderPixel { px, py, at: indices.len(), d });
        let t = &tpl[usize::from(px > cur_x) + if py < cur_y { 2 } else { 0 }];
        let first = pj * sub * side + pi * sub;
        indices.extend(t.iter().map(|&k| (first + k) as u32));
    }
    MidRingOrder { indices, wide: side * side > 65536, order }
}

/// midRingRuns: [first index, count] for each stretch of pixels `solid` does not stand.
pub fn mid_ring_runs(order: &[OrderPixel], total: usize, solid: impl Fn(i32, i32) -> bool) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for p in order {
        if solid(p.px, p.py) {
            if let Some(s) = start.take() {
                runs.push((s, p.at - s));
            }
            continue;
        }
        start.get_or_insert(p.at);
    }
    if let Some(s) = start {
        runs.push((s, total - s));
    }
    runs
}

/// groundHeights: the y of each vertex position.
pub fn ground_heights(positions: &[f32]) -> Vec<f32> {
    positions.chunks_exact(3).map(|p| p[1]).collect()
}

/// MidRingMesh without GL: the vertex data, the ordered indices and the runs a draw walks, each made again only when
/// its key moved.
#[derive(Default)]
pub struct MidRingMesh {
    pub vertices: Option<MidRingVertices>,
    pub base_x: i32,
    pub base_y: i32,
    pub radius: i32,
    pub sub: i32,
    pub order: Vec<OrderPixel>,
    pub indices: Vec<u32>,
    pub wide: bool,
    pub runs: Vec<(usize, usize)>,
    /// The drawn ground's heights, for the far trees' skyline.
    pub heights: Vec<f32>,
    /// Bumped each time the indices are written again: the host uploads them then.
    pub index_version: u32,
    order_key: Option<(i32, i32)>,
    runs_key: Option<((i32, i32), u64)>,
}

impl MidRingMesh {
    pub fn built(&self) -> bool {
        self.vertices.is_some()
    }

    /// build: the vertex data round (base_x, base_y) kept, the order written for the traveller's pixel.
    #[allow(clippy::too_many_arguments)]
    pub fn build(&mut self, v: MidRingVertices, base_x: i32, base_y: i32, radius: i32, sub: i32, cur: (i32, i32)) {
        self.dispose();
        self.heights = ground_heights(&v.positions);
        self.vertices = Some(v);
        (self.base_x, self.base_y, self.radius, self.sub) = (base_x, base_y, radius, sub);
        self.reorder(cur.0, cur.1);
    }

    /// reorder: the painter's order again for the traveller's pixel, only when it moved.
    pub fn reorder(&mut self, cur_x: i32, cur_y: i32) {
        if self.vertices.is_none() || self.order_key == Some((cur_x, cur_y)) {
            return;
        }
        let o = mid_ring_order(self.base_x, self.base_y, cur_x, cur_y, self.radius, self.sub);
        (self.indices, self.wide, self.order) = (o.indices, o.wide, o.order);
        self.index_version += 1;
        self.order_key = Some((cur_x, cur_y));
        self.runs_key = None;
    }

    /// cut: the runs past the pixels `solid` stands, asked again when `stamp` or the order moved.
    pub fn cut(&mut self, solid: impl Fn(i32, i32) -> bool, stamp: u64) {
        let Some(k) = self.order_key else { return };
        if self.runs_key == Some((k, stamp)) {
            return;
        }
        self.runs = mid_ring_runs(&self.order, self.indices.len(), solid);
        self.runs_key = Some((k, stamp));
    }

    /// draw's runs: none before a build.
    pub fn draws(&self) -> &[(usize, usize)] {
        if self.vertices.is_none() {
            &[]
        } else {
            &self.runs
        }
    }

    /// drawRange: the runs that fall in indices [a, b).
    pub fn draw_range(&self, a: usize, b: usize) -> Vec<(usize, usize)> {
        if self.vertices.is_none() || b <= a {
            return Vec::new();
        }
        self.runs
            .iter()
            .filter_map(|&(first, count)| {
                let (s, e) = (first.max(a), (first + count).min(b));
                (e > s).then(|| (s, e - s))
            })
            .collect()
    }

    /// dispose: everything the ring held let go.
    pub fn dispose(&mut self) {
        *self = MidRingMesh { index_version: self.index_version, ..Default::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canopy_and_ground_write_their_bytes() {
        let mut c = [0u8; 8];
        assert_eq!(plant_canopy(&mut c, 1, 0.0, None), 0.0);
        let art = TreeArt { rgb: [10.4, 20.5, 30.6], h: 10.0, w: 4.0 };
        let lift = plant_canopy(&mut c, 1, 2.0, Some(&art));
        assert!(lift > 0.0 && c[4] > 0 && c[5..8] == [10, 21, 31]);
        let mut col = [9u8; 3];
        lay_ground(&mut col, 0, None, 1.0, 0.0, 0.0);
        assert_eq!(col, [9; 3]);
        let g = GroundArt { dirt: [100.0; 3], grass: [0.0; 3], stone: [50.0; 3] };
        lay_ground(&mut col, 0, Some(&g), 1.0, 0.0, 1.0);
        assert_eq!(col, [75; 3]);
    }

    #[test]
    fn runs_cut_at_built_pixels() {
        let o = mid_ring_order(10, 10, 10, 10, 1, 2);
        assert_eq!(o.order.len(), 9);
        assert_eq!(o.order[8].px, 10, "the traveller's own pixel is drawn last");
        let total = o.indices.len();
        assert_eq!(mid_ring_runs(&o.order, total, |_, _| false), vec![(0, total)]);
        let runs = mid_ring_runs(&o.order, total, |x, y| (x, y) == (10, 10));
        assert_eq!(runs, vec![(0, total - 24)]);
        let mut m = MidRingMesh::default();
        assert!(m.draws().is_empty());
        let v = MidRingVertices { positions: vec![0.0; 7 * 7 * 3], ..Default::default() };
        m.build(v, 10, 10, 1, 2, (10, 10));
        m.cut(|x, y| (x, y) == (10, 11), 1);
        assert!(m.draws().len() >= 2);
        assert_eq!(m.draw_range(0, 24), vec![(0, 24)]);
    }
}
