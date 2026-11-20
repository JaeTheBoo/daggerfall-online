//! The instanced landmarks' frame (src/scenes/grahtHost.js, Valenwood's graht-oaks, and src/scenes/landPropsHost.js,
//! the lands' landmarks past the Bay): every built pixel's trees or props culled to the fog, a kind's farthest and the
//! view, each at its LOD, bucketed by mesh and LOD for the renderer's low-poly trees slot, and the nearest few bodied
//! ones kept for the sun's shadow maps. Also their one packed vertex buffer and their submeshes' tints.
// `!(a < b)` keeps the JS's NaN arm: a NaN distance is not within the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath;
use dfo_scene::jungle::graht::{graht_lod_of, graht_measures, GRAHT_TREE_FLOATS, GRAHT_VARIANTS};
use dfo_scene::lands::mesh::{LAND_LODS, LAND_VARIANTS};
use dfo_scene::lands::props::{land_lod_of, land_measures, LAND_KIND_LAW, LAND_LOOKS, LAND_PROP_FLOATS};

/// src/world/lowPolyTrees.js LPT_INSTANCE_FLOATS: x, y, z, yaw, scale.
pub const LPT_INSTANCE_FLOATS: usize = 5;
/// src/world/jungle/grahtOakMesh.js GRAHT_LODS.
pub const GRAHT_LODS: usize = 3;
/// The renderer's low-poly trees slots: the graht-oaks' and the landmarks'.
pub const GRAHT_SLOT: u32 = 2;
pub const LAND_PROPS_SLOT: u32 = 3;

/// A host's draw dials: the leaves' sway, the sun's lift, how far and how many cast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawDials {
    pub sway: f64,
    pub sun_lift: f64,
    pub cast_reach: f64,
    pub casters: usize,
}
/// GRAHT_DRAW.
pub const GRAHT_DRAW: DrawDials = DrawDials { sway: 0.12, sun_lift: 0.96, cast_reach: 360.0, casters: 24 };
/// LAND_DRAW (each kind's own sway is LAND_KIND_LAW's); LAND_CHUNK is its `chunk`.
pub const LAND_DRAW: DrawDials = DrawDials { sway: 0.0, sun_lift: 0.6, cast_reach: 240.0, casters: 16 };
pub const LAND_CHUNK: usize = 256;
/// GRAHT_TINTS: the leaves' tint by variant (the bark is never tinted).
pub const GRAHT_TINTS: [[f64; 3]; 3] = [[1.0, 1.0, 1.0], [0.93, 1.02, 0.9], [1.05, 1.0, 0.86]];

/// `fogReach`: how far the renderer's fog leaves anything to see (its mode 1 linear end, 2 exp, 3 exp2; else none).
pub fn fog_reach(mode: u32, density: f64, range_end: f64) -> f64 {
    match mode {
        1 if range_end > 0.0 => range_end,
        2 if density > 0.0 => 256f64.ln() / density,
        3 if density > 0.0 => 256f64.ln().sqrt() / density,
        _ => f64::INFINITY,
    }
}

/// A mesh to pack: three vertices a face, and its submeshes as [first vertex, vertex count].
pub struct MeshIn<'a> {
    pub positions: &'a [f32],
    pub normals: &'a [f32],
    pub uvs: &'a [f32],
    pub subs: &'a [[u32; 2]],
}

/// One packed mesh's place in the buffers.
#[derive(Clone, Debug, PartialEq)]
pub struct PackedMesh {
    pub vertex: usize,
    pub vertices: usize,
    pub index: usize,
    pub subs: Vec<[u32; 2]>,
}

/// The packed buffers: interleaved vertices, the u16 index list, and each mesh's place.
pub type Packed = (Vec<f32>, Vec<u16>, Vec<PackedMesh>);

/// `packGrahtMeshes`: every mesh in one interleaved buffer (position, normal, uv: 8 floats a vertex) and one u16 index
/// list counting each mesh's vertices from 0. Err for a mesh past 65535 vertices.
pub fn pack_meshes(made: &[MeshIn]) -> Result<Packed, String> {
    let verts: usize = made.iter().map(|m| m.positions.len() / 3).sum();
    let (mut vf, mut idx) = (vec![0f32; verts * 8], vec![0u16; verts]);
    let mut meshes = Vec::with_capacity(made.len());
    let mut at = 0;
    for m in made {
        let n = m.positions.len() / 3;
        if n > 65535 {
            return Err(format!("a graht-oak mesh of {n} vertices"));
        }
        for i in 0..n {
            let o = (at + i) * 8;
            vf[o..o + 3].copy_from_slice(&m.positions[i * 3..i * 3 + 3]);
            vf[o + 3..o + 6].copy_from_slice(&m.normals[i * 3..i * 3 + 3]);
            vf[o + 6..o + 8].copy_from_slice(&m.uvs[i * 2..i * 2 + 2]);
            idx[at + i] = i as u16;
        }
        meshes.push(PackedMesh { vertex: at, vertices: n, index: at, subs: m.subs.to_vec() });
        at += n;
    }
    Ok((vf, idx, meshes))
}

/// `landMeshIndex`: a kind's variant's LOD in the packed list (every kind's every variant, LAND_LODS each).
pub fn land_mesh_index(k: usize, v: usize, lod: usize) -> usize {
    LAND_VARIANTS[..k].iter().map(|n| *n as usize * LAND_LODS as usize).sum::<usize>() + v * LAND_LODS as usize + lod
}

/// `lookTint`: a look's colour (hex) over a grey picture's mean, so the picture is drawn in the look's colour; a
/// picture in its own colours (`grey` false) or no colour is drawn as it is.
pub fn look_tint(hex: Option<&str>, grey: bool, mean: [f64; 3]) -> [f64; 3] {
    let Some(hex) = hex.filter(|h| !h.is_empty() && grey) else { return [1.0; 3] };
    let n = i64::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    let c = [((n >> 16) & 255) as f64 / 255.0, ((n >> 8) & 255) as f64 / 255.0, (n & 255) as f64 / 255.0];
    std::array::from_fn(|i| c[i] / mean[i].max(0.05))
}

/// The casters kept: the nearest K by distance, each [d, mesh, x, y, z, yaw, scale] (the JS's insertion `castIn`).
#[derive(Clone, Debug, Default)]
pub struct Casters {
    pub kept: Vec<[f64; 7]>,
    pub max: usize,
}

impl Casters {
    pub fn new(max: usize) -> Self {
        Self { kept: Vec::with_capacity(max), max }
    }
    /// `castIn`: a full list takes a new one only nearer than its last; ties keep the older first.
    pub fn offer(&mut self, row: [f64; 7]) {
        let k = self.max;
        if k == 0 || (self.kept.len() == k && row[0] >= self.kept[k - 1][0]) {
            return;
        }
        if self.kept.len() == k {
            self.kept.pop();
        }
        let at = self.kept.iter().position(|c| c[0] > row[0]).unwrap_or(self.kept.len());
        self.kept.insert(at, row);
    }
    /// A caster's matrix: turned by its yaw, scaled, at its spot (column-major).
    pub fn matrix(row: &[f64; 7]) -> [f32; 16] {
        let (yaw, s) = (row[5], row[6]);
        let (c, sn) = (jsmath::cos(yaw) * s, jsmath::sin(yaw) * s);
        [c, 0.0, -sn, 0.0, 0.0, s, 0.0, 0.0, sn, 0.0, c, 0.0, row[2], row[3], row[4], 1.0].map(|v| v as f32)
    }
}

/// The frame's instances bucketed by mesh and LOD: `instances` LPT_INSTANCE_FLOATS each in bucket order, and each
/// bucket's first instance and count (a run draws `count` from `start`).
#[derive(Clone, Debug, Default)]
pub struct InstanceFrame {
    pub instances: Vec<f32>,
    pub starts: Vec<usize>,
    pub counts: Vec<usize>,
    pub casters: Casters,
    /// The landmarks' runs passed over whole (the land props' only).
    pub skipped: usize,
    pub sets: usize,
    pub total: usize,
}

impl InstanceFrame {
    fn bucket(&mut self, items: Vec<(usize, [f32; LPT_INSTANCE_FLOATS])>, buckets: usize) {
        self.counts = vec![0; buckets];
        for (b, _) in &items {
            self.counts[*b] += 1;
        }
        self.starts = vec![0; buckets];
        let mut at = 0;
        for b in 0..buckets {
            self.starts[b] = at;
            at += self.counts[b];
        }
        let mut fill = self.starts.clone();
        self.instances = vec![0.0; items.len() * LPT_INSTANCE_FLOATS];
        for (b, row) in items {
            let dst = fill[b] * LPT_INSTANCE_FLOATS;
            self.instances[dst..dst + LPT_INSTANCE_FLOATS].copy_from_slice(&row);
            fill[b] += 1;
        }
    }
}

/// Is a sphere (centre x, cy, z; radius rad) inside the view's six planes (normalised, 4 floats each)?
pub fn sphere_in_planes(planes: &[f32], x: f64, cy: f64, z: f64, rad: f64) -> bool {
    (0..24).step_by(4).all(|q| {
        let d = f64::from(planes[q]) * x
            + f64::from(planes[q + 1]) * cy
            + f64::from(planes[q + 2]) * z
            + f64::from(planes[q + 3]);
        !(d < -rad)
    })
}

/// A built pixel's set as the frame reads it: its packed trees or props, their rises to the drawn ground
/// (src/scenes/floraSeat.js), and the pixel's translation.
pub struct PixelSet<'a> {
    pub items: &'a [f32],
    pub lift: Option<&'a [f32]>,
    pub t: [f64; 3],
}

/// `createGrahtHost().frame`: the graht-oaks of every pixel. `focus` is the travel view's traveller (casters are
/// measured from it); `hides(box, t)` is the jungle's haze hiding a tree whole (src/world/jungle/jungleHaze.js hazeHides).
pub fn graht_frame(
    sets: &[PixelSet],
    eye: [f64; 3],
    planes: Option<&[f32]>,
    reach: f64,
    focus: Option<[f64; 3]>,
    hides: Option<&dyn Fn([f64; 6], [f64; 3]) -> bool>,
) -> InstanceFrame {
    let ms = graht_measures();
    let mut out = InstanceFrame { casters: Casters::new(GRAHT_DRAW.casters), ..Default::default() };
    let mut items = Vec::new();
    for set in sets {
        out.sets += 1;
        let (tr, t) = (set.items, set.t);
        out.total += tr.len() / GRAHT_TREE_FLOATS;
        for (j, i) in (0..tr.len()).step_by(GRAHT_TREE_FLOATS).enumerate() {
            let v = tr[i + 5] as usize;
            let s = f64::from(tr[i + 4]);
            let m = &ms[v];
            let y0 = tr[i + 1] as f64 + set.lift.map_or(0.0, |l| l[j] as f64);
            let (x, y, z) = (tr[i] as f64 + t[0], y0 + t[1], tr[i + 2] as f64 + t[2]);
            let (r, h) = (m.crown_r * s, m.height * s);
            let (dx, dz) = (x - eye[0], z - eye[2]);
            let dh = jsmath::hypot2(dx, dz);
            let cd = focus.map_or(dh, |f| jsmath::hypot2(x - f[0], z - f[2]));
            if cd < GRAHT_DRAW.cast_reach + r {
                out.casters.offer([cd, v as f64, x, y, z, tr[i + 3] as f64, s]);
            }
            if dh - r > reach {
                continue;
            }
            if let Some(p) = planes {
                if !sphere_in_planes(p, x, y + h * 0.5, z, jsmath::hypot2(r, h * 0.5)) {
                    continue;
                }
            }
            if let Some(hides) = hides {
                let (lx, lz) = (tr[i] as f64, tr[i + 2] as f64);
                if hides([lx - r, y0, lz - r, lx + r, y0 + h, lz + r], t) {
                    continue;
                }
            }
            let lod = graht_lod_of(jsmath::hypot2(dh, y - eye[1]) / s);
            items.push((v * GRAHT_LODS + lod, [x as f32, y as f32, z as f32, tr[i + 3], tr[i + 4]]));
        }
    }
    out.bucket(items, GRAHT_VARIANTS * GRAHT_LODS);
    out
}

/// One run of a land set: a kind's props together, cut every LAND_CHUNK, with its feet's box (pixel-local x0, z0,
/// x1, z1, out by their reach).
#[derive(Clone, Debug, PartialEq)]
pub struct LandRun {
    pub k: usize,
    pub from: usize,
    pub to: usize,
    pub bx: [f64; 4],
}

fn land_reach(k: usize, v: usize) -> f64 {
    land_measures(k, v as u32).map_or(0.0, |m| m.reach)
}

/// `runsOf`: a set's runs (made once a set by the host).
pub fn land_runs(props: &[f32]) -> Vec<LandRun> {
    let mut out: Vec<LandRun> = Vec::new();
    for i in (0..props.len()).step_by(LAND_PROP_FLOATS) {
        let k = props[i + 5] as usize;
        let r = land_reach(k, props[i + 6] as usize) * props[i + 4] as f64;
        let fresh = out.last().is_none_or(|run| run.k != k || run.to - run.from >= LAND_CHUNK * LAND_PROP_FLOATS);
        if fresh {
            out.push(LandRun {
                k,
                from: i,
                to: i,
                bx: [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY],
            });
        }
        let run = out.last_mut().unwrap();
        run.to = i + LAND_PROP_FLOATS;
        let (x, z) = (props[i] as f64, props[i + 2] as f64);
        run.bx[0] = run.bx[0].min(x - r);
        run.bx[1] = run.bx[1].min(z - r);
        run.bx[2] = run.bx[2].max(x + r);
        run.bx[3] = run.bx[3].max(z + r);
    }
    out
}

/// `runNear`: does a run come within its kind's farthest (or the fog; for a bodied kind at least the casters' reach)?
pub fn land_run_near(run: &LandRun, t: [f64; 3], ex: f64, ez: f64, reach: f64) -> bool {
    let bx = (run.bx[0] + t[0] - ex).max(0.0).max(ex - run.bx[2] - t[0]);
    let bz = (run.bx[1] + t[2] - ez).max(0.0).max(ez - run.bx[3] - t[2]);
    let law = &LAND_KIND_LAW[run.k];
    let cut = law.far.min(reach);
    jsmath::hypot2(bx, bz) <= if law.body { cut.max(LAND_DRAW.cast_reach) } else { cut }
}

/// The largest variant count of any kind (the buckets' stride).
pub fn land_max_variants() -> usize {
    LAND_VARIANTS.iter().copied().max().unwrap_or(0) as usize
}

/// `createLandPropsHost().frame`: every pixel's landmarks, bucketed by look, variant and LOD
/// ((look * MAXV + variant) * LAND_LODS + lod). `drawn(bucket)` is whether the host has a run for it (a look's variant it
/// never draws is skipped). Casters are the bodied kinds' nearest, by mesh (kind * MAXV + variant).
pub fn land_frame(
    sets: &[PixelSet],
    eye: [f64; 3],
    planes: Option<&[f32]>,
    reach: f64,
    drawn: impl Fn(usize) -> bool,
) -> InstanceFrame {
    let maxv = land_max_variants();
    let lods = LAND_LODS as usize;
    let mut out = InstanceFrame { casters: Casters::new(LAND_DRAW.casters), ..Default::default() };
    let mut items = Vec::new();
    for set in sets {
        out.sets += 1;
        let (pr, t) = (set.items, set.t);
        for run in land_runs(pr) {
            if !land_run_near(&run, t, eye[0], eye[2], reach) {
                out.skipped += 1;
                continue;
            }
            out.total += (run.to - run.from) / LAND_PROP_FLOATS;
            for i in (run.from..run.to).step_by(LAND_PROP_FLOATS) {
                let (k, v, li, s) = (pr[i + 5] as usize, pr[i + 6] as usize, pr[i + 7] as usize, pr[i + 4] as f64);
                let lift = set.lift.map_or(0.0, |l| l[i / LAND_PROP_FLOATS] as f64);
                let (x, y, z) = (pr[i] as f64 + t[0], pr[i + 1] as f64 + t[1] + lift, pr[i + 2] as f64 + t[2]);
                let m = land_measures(k, v as u32);
                let (r, h) = (m.map_or(0.0, |m| m.reach) * s, m.map_or(0.0, |m| m.top) * s);
                let dh = jsmath::hypot2(x - eye[0], z - eye[2]);
                if LAND_KIND_LAW[k].body && dh < LAND_DRAW.cast_reach + r {
                    out.casters.offer([dh, (k * maxv + v) as f64, x, y, z, pr[i + 3] as f64, s]);
                }
                if dh - r > reach.min(LAND_KIND_LAW[k].far) {
                    continue;
                }
                if let Some(p) = planes {
                    if !sphere_in_planes(p, x, y + h * 0.5, z, jsmath::hypot2(r, h * 0.5)) {
                        continue;
                    }
                }
                let b = (li * maxv + v) * lods + land_lod_of(k, jsmath::hypot2(dh, y - eye[1]) / s);
                if !drawn(b) {
                    continue;
                }
                items.push((b, [x as f32, y as f32, z as f32, pr[i + 3], pr[i + 4]]));
            }
        }
    }
    out.bucket(items, LAND_LOOKS.len() * maxv * lods);
    out
}

/// The land host's runs: every look's distinct variants at every LOD, as buckets ((look * MAXV + variant) *
/// LAND_LODS + lod), in the JS's order. A bucket not listed has no run.
pub fn land_buckets() -> Vec<usize> {
    let maxv = land_max_variants();
    let lods = LAND_LODS as usize;
    let mut out = Vec::new();
    for (li, (_, look)) in LAND_LOOKS.iter().enumerate() {
        let mut seen = Vec::new();
        for v in look.variants {
            if seen.contains(v) {
                continue;
            }
            seen.push(*v);
            for l in 0..lods {
                out.push((li * maxv + *v as usize) * lods + l);
            }
        }
    }
    out
}
