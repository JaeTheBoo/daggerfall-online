//! A worn model skinned from the body under it, ported from src/formats/morrowind/mwSkinTransfer.js. Each garment
//! vertex copies the skin of the nearest body vertex (bones, weights, inverse binds, skin transform) and its own
//! position is solved so that skin puts it where it was authored in the fitting pose; from then on skin_batch draws
//! it, the same door the body goes through, so the two never come apart.
use crate::affine::{Affine, IDENTITY3};
use crate::jsmath::hypot3;
use crate::mesh::{Batch, BoneBinding, InvBind, SkinRef};
use crate::nif::{Ref, Xform};
use crate::skin::{skin_batch, Pose, Skeleton, GRAPH_ROOT};
use std::collections::HashMap;

/// The pose a transfer is solved in and drawn by.
pub struct SkinCtx<'a> {
    pub skeleton: &'a Skeleton,
    pub pose: &'a Pose,
    pub mats: &'a HashMap<Ref, Affine>,
}

impl SkinCtx<'_> {
    fn skin(&self, b: &Batch) -> Vec<f32> {
        skin_batch(b, self.skeleton, self.pose, self.mats).0
    }
}

const IDENT_XFORM: Xform = Xform { rotation: IDENTITY3, translation: [0.0; 3], scale: 1.0 };

/// A body batch as a skin: a skinned batch as it is; a rigid one becomes a skin of its one attach bone, the rigid
/// path's mirror and BoneOffset folded into the inverse bind so it lands where the rigid path draws it.
pub fn source_skin(batch: &Batch, attach_ref: Option<Ref>, mirrored: bool, bone_offset: Option<[f32; 3]>) -> Batch {
    if batch.skinned && batch.skin.is_some() {
        return batch.clone();
    }
    let n = batch.positions.len() / 3;
    let mut out = batch.clone();
    out.skinned = true;
    out.skin = Some(SkinRef {
        skeleton_root: GRAPH_ROOT,
        root_bone: GRAPH_ROOT,
        transform: IDENT_XFORM,
        // The JS leaves the shape transform out; identity composes to the same numbers.
        shape_transform: IDENT_XFORM,
        bones: vec![BoneBinding {
            bone: attach_ref,
            name: String::new(),
            inv_bind: InvBind {
                a: [if mirrored { -1.0 } else { 1.0 }, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                t: bone_offset.unwrap_or([0.0; 3]),
            },
            indices: (0..n as u32).map(|i| i as u16).collect(),
            weights: vec![1.0; n],
        }],
    });
    out
}

/// How far along +Z the garments must move so their top meets the top of `anchors` (skinned in the ctx pose).
/// Returns (lift, top, anchor top), or None with nothing to measure.
pub fn fit_lift(garments: &[Batch], anchors: &[Batch], ctx: &SkinCtx) -> Option<(f64, f64, f64)> {
    let top = garments
        .iter()
        .flat_map(|g| g.positions.iter().skip(2).step_by(3))
        .fold(f64::NEG_INFINITY, |m, &z| m.max(z as f64));
    let anchor_top = anchors
        .iter()
        .flat_map(|a| ctx.skin(a).into_iter().skip(2).step_by(3))
        .fold(f64::NEG_INFINITY, |m, z| m.max(z as f64));
    if !top.is_finite() || !anchor_top.is_finite() {
        return None;
    }
    Some((anchor_top - top, top, anchor_top))
}

/// The batch moved `lift` along +Z, on a copy.
pub fn lift_batch(batch: &Batch, lift: f64) -> Batch {
    let mut out = batch.clone();
    for z in out.positions.iter_mut().skip(2).step_by(3) {
        *z = (*z as f64 + lift) as f32;
    }
    out
}

/// Every vertex's influences as (bone index, weight), read off the skin's per-bone lists.
fn influences_of(skin: &SkinRef, n: usize) -> Vec<Vec<(usize, f32)>> {
    let mut out = vec![vec![]; n];
    for (bi, b) in skin.bones.iter().enumerate() {
        for (k, &v) in b.indices.iter().enumerate() {
            if let Some(list) = out.get_mut(v as usize) {
                list.push((bi, b.weights[k]));
            }
        }
    }
    out
}

fn invert33(m: &[f64; 9]) -> Option<[f64; 9]> {
    let [a, b, c, d, e, f, g, h, i] = *m;
    let big_a = e * i - f * h;
    let big_b = -(d * i - f * g);
    let big_c = d * h - e * g;
    let det = a * big_a + b * big_b + c * big_c;
    if det.abs().is_nan() || det.abs() <= 1e-12 {
        return None;
    }
    let k = 1.0 / det;
    Some([
        big_a * k,
        -(b * i - c * h) * k,
        (b * f - c * e) * k,
        big_b * k,
        (a * i - c * g) * k,
        -(a * f - c * d) * k,
        big_c * k,
        -(a * h - b * g) * k,
        (a * e - b * d) * k,
    ])
}

fn empty_bones(skin: &SkinRef) -> Vec<BoneBinding> {
    skin.bones
        .iter()
        .map(|b| BoneBinding {
            bone: b.bone,
            name: b.name.clone(),
            inv_bind: b.inv_bind.clone(),
            indices: vec![],
            weights: vec![],
        })
        .collect()
}

struct Source<'a> {
    batch: &'a Batch,
    n: usize,
    p: Vec<f32>,
    infl: Vec<Vec<(usize, f32)>>,
}

/// Each listed source vertex's whole skinning affine, measured through skin_batch itself: four probe vertices
/// (origin and the three unit axes) carrying its influences. Probes go in chunks so indices stay within u16.
fn measure_affines(src: &Source, js: &[usize], ctx: &SkinCtx) -> HashMap<usize, ([f64; 9], [f64; 3])> {
    let mut res = HashMap::new();
    for chunk in js.chunks(16000) {
        let mut bones = empty_bones(src.batch.skin.as_ref().unwrap());
        let mut positions = vec![0.0f32; chunk.len() * 12];
        for (q, &j) in chunk.iter().enumerate() {
            positions[q * 12..q * 12 + 12].copy_from_slice(&[0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1.]);
            for &(bi, w) in &src.infl[j] {
                for c in 0..4 {
                    bones[bi].indices.push((q * 4 + c) as u16);
                    bones[bi].weights.push(w);
                }
            }
        }
        let mut probe = src.batch.clone();
        probe.skin.as_mut().unwrap().bones = bones;
        probe.positions = positions;
        probe.normals = None;
        let out = ctx.skin(&probe);
        for (q, &j) in chunk.iter().enumerate() {
            let o = q * 12;
            let t = [out[o] as f64, out[o + 1] as f64, out[o + 2] as f64];
            let col = |k: usize| [0, 1, 2].map(|i| out[o + k * 3 + i] as f64 - t[i]);
            let (cx, cy, cz) = (col(1), col(2), col(3));
            res.insert(j, ([cx[0], cy[0], cz[0], cx[1], cy[1], cz[1], cx[2], cy[2], cz[2]], t));
        }
    }
    res
}

/// Skin `garment` (rigid, positioned where it was fitted in the ctx pose) from the body `sources` (skins, see
/// source_skin): one skinned batch per source its triangles land on. A triangle goes to the source nearest the
/// majority of its corners, and each corner copies the nearest vertex of that source.
pub fn transfer_skin(garment: &Batch, sources: &[Batch], ctx: &SkinCtx) -> Vec<Batch> {
    if sources.is_empty() {
        return vec![];
    }
    let src: Vec<Source> = sources
        .iter()
        .map(|b| {
            let n = b.positions.len() / 3;
            Source { batch: b, n, p: ctx.skin(b), infl: influences_of(b.skin.as_ref().unwrap(), n) }
        })
        .collect();
    let g = &garment.positions;
    let gn = g.len() / 3;
    let mut cache: HashMap<usize, (i64, f64)> = HashMap::new();
    let mut nearest = |s: usize, v: usize| -> (i64, f64) {
        *cache.entry(s * gn + v).or_insert_with(|| {
            let Source { p, n, .. } = &src[s];
            let (x, y, z) = (g[v * 3] as f64, g[v * 3 + 1] as f64, g[v * 3 + 2] as f64);
            let (mut best, mut bd) = (-1i64, f64::INFINITY);
            for j in 0..*n {
                let dx = p[j * 3] as f64 - x;
                let dy = p[j * 3 + 1] as f64 - y;
                let dz = p[j * 3 + 2] as f64 - z;
                let d = dx * dx + dy * dy + dz * dz;
                if d < bd {
                    bd = d;
                    best = j as i64;
                }
            }
            (best, bd)
        })
    };
    struct Sub {
        map: HashMap<u16, usize>,
        verts: Vec<(usize, i64)>,
        indices: Vec<u16>,
    }
    let mut subs: Vec<Sub> = src.iter().map(|_| Sub { map: HashMap::new(), verts: vec![], indices: vec![] }).collect();
    let tris = garment.indices.len() / 3;
    for t in 0..tris {
        let tri = [garment.indices[t * 3], garment.indices[t * 3 + 1], garment.indices[t * 3 + 2]];
        let votes = tri.map(|v| {
            let (mut bs, mut bd) = (0, f64::INFINITY);
            for s in 0..src.len() {
                let (_, d) = nearest(s, v as usize);
                if d < bd {
                    bd = d;
                    bs = s;
                }
            }
            bs
        });
        let s = votes.iter().copied().find(|x| votes.iter().filter(|y| *y == x).count() >= 2).unwrap_or(votes[0]);
        for v in tri {
            let at = match subs[s].map.get(&v) {
                Some(&at) => at,
                None => {
                    let at = subs[s].verts.len();
                    subs[s].map.insert(v, at);
                    let j = nearest(s, v as usize).0;
                    subs[s].verts.push((v as usize, j));
                    at
                }
            };
            subs[s].indices.push(at as u16);
        }
    }
    let mut out = vec![];
    for (s, sub) in subs.iter().enumerate() {
        if sub.indices.is_empty() {
            continue;
        }
        let source = &src[s];
        let mut js: Vec<usize> = vec![];
        for &(_, j) in &sub.verts {
            let j = j as usize;
            if !js.contains(&j) {
                js.push(j);
            }
        }
        let aff = measure_affines(source, &js, ctx);
        let skin = source.batch.skin.as_ref().unwrap();
        let mut bones = empty_bones(skin);
        let count = sub.verts.len();
        let mut positions = vec![0.0f32; count * 3];
        let mut uvs = garment.uvs.as_ref().map(|_| vec![0.0f32; count * 2]);
        let normals_in = garment.normals.as_ref().filter(|n| n.len() == g.len());
        let mut normals = normals_in.map(|_| vec![0.0f32; count * 3]);
        for (k, &(v, j)) in sub.verts.iter().enumerate() {
            let (ma, mt) = aff[&(j as usize)];
            let inv = invert33(&ma);
            let gx = g[v * 3] as f64 - mt[0];
            let gy = g[v * 3 + 1] as f64 - mt[1];
            let gz = g[v * 3 + 2] as f64 - mt[2];
            match inv {
                Some(i) => {
                    positions[k * 3] = (i[0] * gx + i[1] * gy + i[2] * gz) as f32;
                    positions[k * 3 + 1] = (i[3] * gx + i[4] * gy + i[5] * gz) as f32;
                    positions[k * 3 + 2] = (i[6] * gx + i[7] * gy + i[8] * gz) as f32;
                }
                None => positions[k * 3..k * 3 + 3].copy_from_slice(&g[v * 3..v * 3 + 3]),
            }
            if let (Some(out_n), Some(src_n)) = (normals.as_mut(), normals_in) {
                let (nx, ny, nz) = (src_n[v * 3] as f64, src_n[v * 3 + 1] as f64, src_n[v * 3 + 2] as f64);
                let (ox, oy, oz) = match inv {
                    Some(i) => (
                        i[0] * nx + i[1] * ny + i[2] * nz,
                        i[3] * nx + i[4] * ny + i[5] * nz,
                        i[6] * nx + i[7] * ny + i[8] * nz,
                    ),
                    None => (nx, ny, nz),
                };
                let h = hypot3(ox, oy, oz);
                let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
                out_n[k * 3] = (ox / len) as f32;
                out_n[k * 3 + 1] = (oy / len) as f32;
                out_n[k * 3 + 2] = (oz / len) as f32;
            }
            for &(bi, w) in &source.infl[j as usize] {
                bones[bi].indices.push(k as u16);
                bones[bi].weights.push(w);
            }
            if let (Some(u), Some(gu)) = (uvs.as_mut(), garment.uvs.as_ref()) {
                u[k * 2] = gu[v * 2];
                u[k * 2 + 1] = gu[v * 2 + 1];
            }
        }
        let mut skin = skin.clone();
        skin.bones = bones.into_iter().filter(|b| !b.indices.is_empty()).collect();
        let mut b = garment.clone();
        b.skinned = true;
        b.skin = Some(skin);
        b.positions = positions;
        b.normals = normals;
        b.uvs = uvs;
        b.colors = None;
        b.indices = sub.indices.clone();
        out.push(b);
    }
    out
}
