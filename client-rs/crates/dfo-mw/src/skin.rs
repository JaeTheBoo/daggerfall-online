//! Skeleton, pose and CPU skinning, ported from src/formats/morrowind/mwSkin.js (OpenMW riggeometry.cpp read
//! behaviourally):
//!
//!   v' = ShapeTransform( DataTransform( SkinToSkel( SUM_b w_b * BoneInSkelSpace_b( InvBind_b(v) ) ) ) )
//!
//! The weighted sum blends affine matrices (translations included) and is never renormalised.
use crate::affine::{affine_mul, affine_of, affine_of_xform, Affine, Mat3, AFFINE_IDENTITY};
use crate::anim::{sample_track, Track};
use crate::jsmath::hypot3;
use crate::mesh::{has_extra_string, Batch, SkinRef};
use crate::nif::{Nif, Ref};
use std::collections::HashMap;

/// Every NiNode-derived record (the reference recurses whatever casts to NiNode).
const NODE_TYPES: [&str; 10] = [
    "NiNode",
    "NiBSAnimationNode",
    "NiBSParticleNode",
    "NiBillboardNode",
    "AvoidNode",
    "RootCollisionNode",
    "NiSwitchNode",
    "NiLODNode",
    "NiSortAdjustNode",
    "NiCollisionSwitch",
];

/// A local transform: f32 rotation, f64 translation and scale (a sampled pose is f64, a file rest value f32).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Local {
    pub rotation: Mat3,
    pub translation: [f64; 3],
    pub scale: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkelNode {
    pub node: Ref,
    pub name: String,
    pub parent: Ref,
    pub rest: Local,
    pub injected: bool,
}

/// The bone hierarchy of a NIF: nodes in traversal order, by ref and by lower-case name (the first of a name wins).
#[derive(Clone, Debug, Default)]
pub struct Skeleton {
    pub nodes: Vec<SkelNode>,
    pub index: HashMap<Ref, usize>,
    pub by_name: HashMap<String, Ref>,
}

impl Skeleton {
    pub fn node(&self, r: Ref) -> Option<&SkelNode> {
        self.index.get(&r).map(|&i| &self.nodes[i])
    }
    fn push(&mut self, n: SkelNode) {
        let key = n.name.to_lowercase();
        if !key.is_empty() {
            self.by_name.entry(key).or_insert(n.node);
        }
        self.index.insert(n.node, self.nodes.len());
        self.nodes.push(n);
    }
}

fn rest_of(nif: &Nif, r: Ref) -> Option<(String, Local, Vec<Ref>)> {
    let rec = nif.get(r)?;
    if !NODE_TYPES.contains(&rec.kind.as_str()) {
        return None;
    }
    let av = rec.av()?;
    let rest = Local { rotation: av.rotation, translation: av.translation.map(|v| v as f64), scale: av.scale as f64 };
    Some((av.net.name.clone(), rest, rec.children().to_vec()))
}

/// Every node in the graph with its rest transform and parent link.
pub fn build_skeleton(nif: &Nif) -> Skeleton {
    fn walk(nif: &Nif, sk: &mut Skeleton, r: Ref, parent: Ref) {
        let Some((name, rest, children)) = rest_of(nif, r) else { return };
        sk.push(SkelNode { node: r, name, parent, rest, injected: false });
        for c in children {
            if c >= 0 {
                walk(nif, sk, c, r);
            }
        }
    }
    let mut sk = Skeleton::default();
    for &root in &nif.roots {
        if root >= 0 {
            walk(nif, &mut sk, root, -1);
        }
    }
    sk
}

/// An injected node's ref: past any record index a NIF can carry.
pub const INJECTED_REF_BASE: Ref = 1 << 24;

/// Custom bones (OpenMW's additional anim sources): every node of `addon` carrying a "BONE" NiStringExtraData is
/// copied with its subtree under the skeleton's node named like its addon parent. Returns (added, skipped).
pub fn inject_skeleton_nodes(sk: &mut Skeleton, addon: &Nif) -> (Vec<String>, Vec<String>) {
    let mut added = vec![];
    let mut skipped = vec![];
    let mut next = sk.nodes.iter().map(|n| n.node + 1).fold(INJECTED_REF_BASE, Ref::max);
    fn copy(addon: &Nif, sk: &mut Skeleton, r: Ref, parent: Ref, next: &mut Ref, added: &mut Vec<String>) {
        let Some((name, rest, children)) = rest_of(addon, r) else { return };
        let here = *next;
        *next += 1;
        added.push(if name.is_empty() { "(nameless)".into() } else { name.clone() });
        sk.push(SkelNode { node: here, name, parent, rest, injected: true });
        for c in children {
            if c >= 0 {
                copy(addon, sk, c, here, next, added);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn walk(
        addon: &Nif,
        sk: &mut Skeleton,
        r: Ref,
        parent_name: Option<&str>,
        next: &mut Ref,
        added: &mut Vec<String>,
        skipped: &mut Vec<String>,
    ) {
        let Some((name, _, children)) = rest_of(addon, r) else { return };
        let rec = addon.get(r).unwrap();
        if has_extra_string(addon, rec, "BONE") {
            let pkey = parent_name.unwrap_or("").to_lowercase();
            let base = if pkey.is_empty() { None } else { sk.by_name.get(&pkey).copied() };
            let label = if name.is_empty() { "(nameless)" } else { &name };
            let Some(base) = base else {
                skipped.push(format!("{label} (no \"{}\" here)", parent_name.unwrap_or("")));
                return;
            };
            if !name.is_empty() && sk.by_name.contains_key(&name.to_lowercase()) {
                skipped.push(format!("{name} (already here)"));
                return;
            }
            copy(addon, sk, r, base, next, added);
            return;
        }
        for c in children {
            if c >= 0 {
                walk(addon, sk, c, Some(&name), next, added, skipped);
            }
        }
    }
    for &root in &addon.roots {
        if root >= 0 {
            walk(addon, sk, root, None, &mut next, &mut added, &mut skipped);
        }
    }
    (added, skipped)
}

/// The accumulation root: "bip01" then "root bone", only when the skeleton has it AND the tracks drive it.
pub const ACCUM_ROOT_NAMES: [&str; 2] = ["bip01", "root bone"];

pub fn accum_root_ref(sk: &Skeleton, tracks: &HashMap<String, Track>) -> Option<Ref> {
    ACCUM_ROOT_NAMES.iter().find(|n| sk.by_name.contains_key(**n) && tracks.contains_key(**n)).map(|n| sk.by_name[*n])
}

/// A quaternion [w, x, y, z] to a row-major rotation, rounded to f32.
pub fn quat_to_mat33(q: [f64; 4]) -> Mat3 {
    let [w, x, y, z] = q;
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y - w * z),
        2.0 * (x * z + w * y),
        2.0 * (x * y + w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z - w * x),
        2.0 * (x * z - w * y),
        2.0 * (y * z + w * x),
        1.0 - 2.0 * (x * x + y * y),
    ]
    .map(|v| v as f32)
}

pub type Pose = HashMap<Ref, Local>;

/// Pose the skeleton from tracks at a time: rest where a bone has no track or a channel no keys. The accum root's
/// X and Y translation are zeroed (the reference multiplies by (0,0,1)); Z stays.
pub fn pose_skeleton(sk: &Skeleton, tracks: &HashMap<String, Track>, time: f64, accum_root: Option<Ref>) -> Pose {
    let mut pose = Pose::new();
    for n in &sk.nodes {
        let Some(track) = tracks.get(&n.name.to_lowercase()) else {
            pose.insert(n.node, n.rest);
            continue;
        };
        let s = sample_track(track, time);
        let mut translation = s.translation.unwrap_or(n.rest.translation);
        if Some(n.node) == accum_root {
            translation = [0.0, 0.0, translation[2]];
        }
        pose.insert(
            n.node,
            Local {
                rotation: s.rotation.map_or(n.rest.rotation, quat_to_mat33),
                translation,
                scale: s.scale.unwrap_or(n.rest.scale),
            },
        );
    }
    pose
}

/// The graph-space sentinel: no node is the skeleton root, so every node's own transform is included.
pub const GRAPH_ROOT: Ref = -1;

fn affine_of_local(l: &Local) -> Affine {
    affine_of(&l.rotation, l.translation, l.scale)
}

/// Affine per node relative to `skeleton_root` (the root itself identity); GRAPH_ROOT for the reference's space.
pub fn skeleton_space_matrices(sk: &Skeleton, pose: &Pose, skeleton_root: Ref) -> HashMap<Ref, Affine> {
    fn mat_of(sk: &Skeleton, pose: &Pose, root: Ref, r: Ref, out: &mut HashMap<Ref, Affine>) -> Affine {
        if let Some(m) = out.get(&r) {
            return *m;
        }
        let m = match sk.node(r) {
            Some(n) if r != root && r >= 0 => {
                let local = pose.get(&r).unwrap_or(&n.rest);
                affine_mul(&mat_of(sk, pose, root, n.parent, out), &affine_of_local(local))
            }
            _ => AFFINE_IDENTITY,
        };
        out.insert(r, m);
        m
    }
    let mut out = HashMap::new();
    for n in &sk.nodes {
        mat_of(sk, pose, skeleton_root, n.node, &mut out);
    }
    out
}

/// mwSkin's inverse of a rotation*uniform-scale affine: transpose / s^2.
fn affine_inverse(m: &Affine) -> Affine {
    let a = m.a.map(|v| v as f64);
    let s2 = a[0] * a[0] + a[3] * a[3] + a[6] * a[6];
    let mut inv = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            inv[r * 3 + c] = (a[c * 3 + r] / s2) as f32;
        }
    }
    let i = inv.map(|v| v as f64);
    let t = [
        -(i[0] * m.t[0] + i[1] * m.t[1] + i[2] * m.t[2]),
        -(i[3] * m.t[0] + i[4] * m.t[1] + i[5] * m.t[2]),
        -(i[6] * m.t[0] + i[7] * m.t[1] + i[8] * m.t[2]),
    ];
    Affine { a: inv, t }
}

/// The transform cancelling the chain between the skeleton root and the skin's root bone (root bone inclusive).
pub fn skin_to_skel_matrix(sk: &Skeleton, pose: &Pose, skeleton_root: Ref, root_bone: Ref) -> Affine {
    let mut chain = vec![];
    let mut r = root_bone;
    while r >= 0 && r != skeleton_root {
        let Some(n) = sk.node(r) else { break };
        chain.insert(0, r);
        r = n.parent;
    }
    if r != skeleton_root || chain.is_empty() {
        return AFFINE_IDENTITY;
    }
    let mut m = AFFINE_IDENTITY;
    for c in chain {
        let local = pose.get(&c).copied().unwrap_or(sk.node(c).unwrap().rest);
        m = affine_mul(&m, &affine_of_local(&local));
    }
    affine_inverse(&m)
}

/// The affine composed once onto each vertex's blended one: data transform after the skin-to-skeleton cancel, the
/// shape's own transform after that.
pub fn skin_post(skin: &SkinRef, sk: &Skeleton, pose: &Pose) -> Affine {
    let post = affine_mul(
        &affine_of_xform(&skin.transform),
        &skin_to_skel_matrix(sk, pose, skin.skeleton_root, skin.root_bone),
    );
    affine_mul(&affine_of_xform(&skin.shape_transform), &post)
}

/// affineMul written as the JS affineMulInto writes it: f32 rotation, f64 translation.
pub fn affine_mul_into(p: &Affine, l: &Affine) -> Affine {
    let pa = p.a.map(|v| v as f64);
    let la = l.a.map(|v| v as f64);
    let mut a = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            a[r * 3 + c] = (pa[r * 3] * la[c] + pa[r * 3 + 1] * la[3 + c] + pa[r * 3 + 2] * la[6 + c]) as f32;
        }
    }
    let t = [
        pa[0] * l.t[0] + pa[1] * l.t[1] + pa[2] * l.t[2] + p.t[0],
        pa[3] * l.t[0] + pa[4] * l.t[1] + pa[5] * l.t[2] + p.t[1],
        pa[6] * l.t[0] + pa[7] * l.t[1] + pa[8] * l.t[2] + p.t[2],
    ];
    Affine { a, t }
}

/// CPU-skin one batch into (positions, normals). A vertex with no influence keeps its authored place; one weighted
/// only to missing bones collapses onto the post's translation (the reference's zero accumulator).
pub fn skin_batch(
    batch: &Batch,
    sk: &Skeleton,
    pose: &Pose,
    mats: &HashMap<Ref, Affine>,
) -> (Vec<f32>, Option<Vec<f32>>) {
    let skin = batch.skin.as_ref().expect("skin_batch needs a skinned batch");
    let post = skin_post(skin, sk, pose);
    let n = batch.positions.len() / 3;
    let mut acc = vec![0.0f32; n * 12];
    let mut wsum = vec![0.0f32; n];
    let mut touched = vec![false; n];
    for bone in &skin.bones {
        let Some(b) = bone.bone else {
            for &v in &bone.indices {
                touched[v as usize] = true;
            }
            continue;
        };
        let inv = Affine { a: bone.inv_bind.a, t: bone.inv_bind.t.map(|v| v as f64) };
        let m = affine_mul_into(mats.get(&b).unwrap_or(&AFFINE_IDENTITY), &inv);
        for (k, &v) in bone.indices.iter().enumerate() {
            let v = v as usize;
            let w = bone.weights[k] as f64;
            let o = v * 12;
            for i in 0..9 {
                acc[o + i] = (acc[o + i] as f64 + m.a[i] as f64 * w) as f32;
            }
            for i in 0..3 {
                acc[o + 9 + i] = (acc[o + 9 + i] as f64 + m.t[i] * w) as f32;
            }
            wsum[v] = (wsum[v] as f64 + w) as f32;
            touched[v] = true;
        }
    }
    let pa = post.a.map(|v| v as f64);
    let pt = post.t;
    let collapse: [f32; 12] = [0., 0., 0., 0., 0., 0., 0., 0., 0., pt[0] as f32, pt[1] as f32, pt[2] as f32];
    let compose = |o: usize| -> [f32; 12] {
        let mut c = [0.0f32; 12];
        for col in 0..3 {
            let (x, y, z) = (acc[o + col] as f64, acc[o + 3 + col] as f64, acc[o + 6 + col] as f64);
            c[col] = (pa[0] * x + pa[1] * y + pa[2] * z) as f32;
            c[3 + col] = (pa[3] * x + pa[4] * y + pa[5] * z) as f32;
            c[6 + col] = (pa[6] * x + pa[7] * y + pa[8] * z) as f32;
        }
        let (tx, ty, tz) = (acc[o + 9] as f64, acc[o + 10] as f64, acc[o + 11] as f64);
        c[9] = (pa[0] * tx + pa[1] * ty + pa[2] * tz + pt[0]) as f32;
        c[10] = (pa[3] * tx + pa[4] * ty + pa[5] * tz + pt[1]) as f32;
        c[11] = (pa[6] * tx + pa[7] * ty + pa[8] * tz + pt[2]) as f32;
        c
    };
    let mut pos = vec![0.0f32; n * 3];
    let mut nrm = batch.normals.as_ref().map(|_| vec![0.0f32; n * 3]);
    for v in 0..n {
        let a = if wsum[v] > 0.0 {
            Some(compose(v * 12))
        } else if touched[v] {
            Some(collapse)
        } else {
            None
        };
        let a = a.map(|a| a.map(|x| x as f64));
        let p = &batch.positions[v * 3..v * 3 + 3];
        let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
        match a {
            Some(a) => {
                pos[v * 3] = (a[0] * x + a[1] * y + a[2] * z + a[9]) as f32;
                pos[v * 3 + 1] = (a[3] * x + a[4] * y + a[5] * z + a[10]) as f32;
                pos[v * 3 + 2] = (a[6] * x + a[7] * y + a[8] * z + a[11]) as f32;
            }
            None => pos[v * 3..v * 3 + 3].copy_from_slice(p),
        }
        if let (Some(out), Some(src)) = (nrm.as_mut(), batch.normals.as_ref()) {
            let (nx, ny, nz) = (src[v * 3] as f64, src[v * 3 + 1] as f64, src[v * 3 + 2] as f64);
            let (ox, oy, oz) = match a {
                Some(a) => (
                    a[0] * nx + a[1] * ny + a[2] * nz,
                    a[3] * nx + a[4] * ny + a[5] * nz,
                    a[6] * nx + a[7] * ny + a[8] * nz,
                ),
                None => (nx, ny, nz),
            };
            let h = hypot3(ox, oy, oz);
            let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
            out[v * 3] = (ox / len) as f32;
            out[v * 3 + 1] = (oy / len) as f32;
            out[v * 3 + 2] = (oz / len) as f32;
        }
    }
    (pos, nrm)
}

/// Which bones the clip drives: (matched, unmatched tracks, untracked bones). A .kf that keys nothing here would
/// otherwise pose every bone at rest with no error.
pub fn track_binding(sk: &Skeleton, tracks: &HashMap<String, Track>) -> (Vec<(String, Ref)>, Vec<String>, Vec<String>) {
    let mut matched = vec![];
    let mut untracked = vec![];
    let mut hit = std::collections::HashSet::new();
    for n in &sk.nodes {
        let key = n.name.to_lowercase();
        if tracks.contains_key(&key) {
            matched.push((n.name.clone(), n.node));
            hit.insert(key);
        } else {
            untracked.push(n.name.clone());
        }
    }
    let mut unmatched: Vec<String> = tracks.keys().filter(|k| !hit.contains(*k)).cloned().collect();
    unmatched.sort();
    (matched, unmatched, untracked)
}
