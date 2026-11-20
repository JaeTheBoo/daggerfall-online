//! A Morrowind effect mesh, running, ported from src/formats/morrowind/mwVfx.js. `vfx_of` reads a parsed file once
//! into a descriptor; `Vfx` is one running instance whose `update` advances the effect's own clock, poses the graph
//! (keyframes, visibility, billboards) and answers packed streams in the particle stream's format, so one program
//! draws an effect's triangles and its particles alike. A triangle vertex carries corner (0, 0) and size 0.
//!
//! Not carried, as in the JS: lighting beyond a white ambient, AutoPlay's frame clock, the roll/path/look-at/morph
//! controllers, back-to-front sorting, and a flipbook under the first-root texture override (the override wins).
use crate::affine::{affine_apply, affine_mul, affine_of, mat33_mul, Affine, Mat3, AFFINE_IDENTITY};
use crate::anim::{sample_track, track_from_controller, Track};
use crate::jsmath::hypot;
use crate::keys::sample_key_group;
use crate::mesh::{
    has_marker_flag, resolve_material, selected_child, skip_geometry_name, strips_to_triangles, vertex_color_mode,
    FlattenOpts, Material, GEOMETRY_TYPES, NODE_TYPES, PARTICLE_TYPES,
};
use crate::nif::{Body, KeyGroup, Nif, Record, Ref, VisKey};
use crate::particles::{
    affine_inverse, affine_of_world, affine_ortho_normalize, affine_rotate, affine_scale, controller_time, js_max,
    js_min, pack_particle_quads, particle_draw_state, particle_systems_of, DrawState, ParticleDesc, ParticleSystem,
    Timing, CONTROLLER_FLAG_ACTIVE, PARTICLE_FLOATS,
};
use crate::skin::{quat_to_mat33, Local};
use serde::Serialize;
use std::collections::HashMap;

/// NiMaterialColorController's targets, `(flags >> 4) & 3`.
pub mod color_target {
    pub const AMBIENT: u16 = 0;
    pub const DIFFUSE: u16 = 1;
    pub const SPECULAR: u16 = 2;
    pub const EMISSIVE: u16 = 3;
}
/// NiBillboardNode's modes, `(flags >> 5) & 3`.
pub mod billboard_mode {
    pub const ALWAYS_FACE_CAMERA: u16 = 0;
    pub const ROTATE_ABOUT_UP: u16 = 1;
    pub const RIGID_FACE_CAMERA: u16 = 2;
    pub const ALWAYS_FACE_CENTER: u16 = 3;
}
/// The override texture's wrap: clamped at the edge on both axes.
pub const OVERRIDE_CLAMP_MODE: u32 = 0;

/// Every active controller on a record's chain, in chain order.
pub fn active_controllers(nif: &Nif, rec: Option<&Record>) -> Vec<Ref> {
    let mut out = vec![];
    let mut seen = std::collections::HashSet::new();
    let mut r = rec.and_then(|r| r.net()).map_or(-1, |n| n.controller);
    while r >= 0 && seen.insert(r) {
        let Some(c) = nif.get(r) else { break };
        if c.controller().is_some_and(|t| t.flags & CONTROLLER_FLAG_ACTIVE != 0) {
            out.push(r);
        }
        r = c.next().unwrap_or(-1);
    }
    out
}

fn timing_of(nif: &Nif, r: Ref) -> Timing {
    Timing::of(nif.get(r).and_then(|c| c.controller()).unwrap())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NodeTrack {
    #[serde(flatten)]
    pub track: Track,
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VisTrack {
    pub keys: Vec<VisKey>,
    pub timing: Timing,
}

/// A node, shape or particle geometry of the effect's graph.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VfxNode {
    #[serde(rename = "ref")]
    pub node: Ref,
    pub parent: Ref,
    pub name: String,
    /// Rotation without scale, translation, scale.
    pub rest: Local,
    pub billboard: Option<u16>,
    pub hidden: bool,
    pub track: Option<NodeTrack>,
    pub vis: Option<VisTrack>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AlphaRamp {
    pub group: KeyGroup,
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ColorRamp {
    pub group: KeyGroup,
    pub target: u16,
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FlipRamp {
    /// A source with no external name keeps its slot and draws the base texture.
    pub files: Vec<Option<String>>,
    pub delta: f32,
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UvRamp {
    pub groups: [KeyGroup; 4],
    pub timing: Timing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VfxShape {
    #[serde(rename = "ref")]
    pub shape: Ref,
    pub name: String,
    pub positions: Vec<f32>,
    pub uvs: Option<Vec<f32>>,
    pub colors: Option<Vec<f32>>,
    pub indices: Vec<u16>,
    pub material: Material,
    pub uv: Option<UvRamp>,
    #[serde(rename = "override")]
    pub overridden: bool,
    pub alpha: Option<AlphaRamp>,
    pub color: Option<ColorRamp>,
    pub flip: Option<FlipRamp>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VfxParticles {
    pub desc: ParticleDesc,
    pub node: Ref,
    pub emitter: Option<Ref>,
    pub alpha: Option<AlphaRamp>,
    pub flip: Option<FlipRamp>,
    #[serde(rename = "override")]
    pub overridden: bool,
}

/// The effect, read once: nodes parents first, shapes, particle systems, and its life (the longest active
/// controller's stop time; 0 is gone at once).
#[derive(Clone, Debug, PartialEq)]
pub struct VfxDesc {
    pub nodes: Vec<VfxNode>,
    pub node_index: HashMap<Ref, usize>,
    pub shapes: Vec<VfxShape>,
    pub particles: Vec<VfxParticles>,
    pub length: f64,
}

struct PropRamps {
    alpha: Option<AlphaRamp>,
    color: Option<ColorRamp>,
    flip: Option<FlipRamp>,
}

/// The nearest NiMaterialProperty's alpha and colour ramps and the nearest NiTexturingProperty's flipbook.
fn property_controllers(nif: &Nif, chain: &[Ref], grow: &mut dyn FnMut(&Timing)) -> PropRamps {
    let last = |kind: &str| chain.iter().rev().filter_map(|&r| nif.get(r)).find(|r| r.kind == kind);
    let mut out = PropRamps { alpha: None, color: None, flip: None };
    for c in active_controllers(nif, last("NiMaterialProperty")) {
        let rec = nif.get(c).unwrap();
        let Body::DataController(dc) = &rec.body else { continue };
        let Some(Body::KeyData(d)) = nif.get(dc.data).map(|r| &r.body) else { continue };
        let timing = Timing::of(&dc.ctl);
        if rec.kind == "NiAlphaController" {
            out.alpha = Some(AlphaRamp { group: d.data.clone(), timing });
            grow(&timing);
        } else if rec.kind == "NiMaterialColorController" {
            out.color = Some(ColorRamp { group: d.data.clone(), target: (dc.ctl.flags >> 4) & 3, timing });
            grow(&timing);
        }
    }
    for c in active_controllers(nif, last("NiTexturingProperty")) {
        let rec = nif.get(c).unwrap();
        let Body::Flip(f) = &rec.body else { continue };
        let files: Vec<Option<String>> = f
            .sources
            .iter()
            .filter(|&&s| s >= 0)
            .map(|&s| match nif.get(s).map(|r| &r.body) {
                Some(Body::SourceTexture(t)) if t.external => t.file_name.clone().filter(|f| !f.is_empty()),
                _ => None,
            })
            .collect();
        if !files.is_empty() {
            let timing = Timing::of(&f.ctl);
            out.flip = Some(FlipRamp { files, delta: f.delta, timing });
            grow(&timing);
        }
    }
    out
}

struct Walk<'a> {
    nif: &'a Nif,
    root_tex: Ref,
    has_markers: bool,
    length: f64,
    nodes: Vec<VfxNode>,
    node_index: HashMap<Ref, usize>,
    shapes: Vec<VfxShape>,
    particle_chains: HashMap<Ref, (Vec<Ref>, bool)>,
}

fn grow_into(length: &mut f64, t: &Timing) {
    if t.stop_time.is_finite() {
        *length = js_max(*length, t.stop_time as f64);
    }
}

impl Walk<'_> {
    fn visit(&mut self, r: Ref, parent: Ref, chain: &[Ref], overridden: bool, skip_meshes: bool, is_root: bool) {
        let nif = self.nif;
        let Some(rec) = nif.get(r) else { return };
        if !is_root && rec.name().to_lowercase() == "bounding box" {
            return;
        }
        if rec.kind == "RootCollisionNode" {
            return; // hidden, its meshes skipped: nothing of it draws
        }
        let kind = rec.kind.as_str();
        let (is_node, is_shape, is_particles) =
            (NODE_TYPES.contains(&kind), GEOMETRY_TYPES.contains(&kind), PARTICLE_TYPES.contains(&kind));
        let Some(av) = rec.av().filter(|_| is_node || is_shape || is_particles) else { return };
        let own: Vec<Ref> = av.properties.iter().copied().filter(|&p| p >= 0).collect();
        // Any node but the root listing the root's texturing property is marked, over its whole subtree.
        let marked = overridden || (!is_root && self.root_tex >= 0 && own.contains(&self.root_tex));
        let mut next_chain = chain.to_vec();
        next_chain.extend(&own);
        let controllers = active_controllers(nif, Some(rec));
        let hidden = av.flags & 1 != 0;
        let has_vis = controllers.iter().any(|&c| nif.get(c).unwrap().kind == "NiVisController");
        let mut entry = VfxNode {
            node: r,
            parent,
            name: rec.name().to_string(),
            rest: Local {
                rotation: av.rotation,
                translation: av.translation.map(|v| v as f64),
                scale: av.scale as f64,
            },
            billboard: (kind == "NiBillboardNode").then_some((av.flags >> 5) & 3),
            hidden,
            track: None,
            vis: None,
        };
        for &c in &controllers {
            let crec = nif.get(c).unwrap();
            if crec.kind == "NiKeyframeController" {
                if let Some(track) = track_from_controller(nif, c) {
                    let timing = timing_of(nif, c);
                    entry.track = Some(NodeTrack { track, timing });
                    grow_into(&mut self.length, &timing);
                }
            } else if crec.kind == "NiVisController" {
                let keys = match &crec.body {
                    Body::DataController(dc) => match nif.get(dc.data).map(|r| &r.body) {
                        Some(Body::VisData(v)) => v.keys.clone(),
                        _ => vec![],
                    },
                    _ => vec![],
                };
                let timing = timing_of(nif, c);
                entry.vis = Some(VisTrack { keys, timing });
                grow_into(&mut self.length, &timing);
            }
        }
        // A re-met record keeps its first place in the walk's order, as a Map's set does.
        match self.node_index.get(&r) {
            Some(&i) => self.nodes[i] = entry,
            None => {
                self.node_index.insert(r, self.nodes.len());
                self.nodes.push(entry);
            }
        }
        // A hidden node with no visibility controller skips every mesh beneath it.
        let skip = skip_meshes || (hidden && !has_vis);
        if is_particles {
            if !skip && !skip_geometry_name(rec.name(), self.has_markers) {
                self.particle_chains.insert(r, (next_chain, marked));
            }
            return;
        }
        if is_node {
            let children = rec.children().to_vec();
            let kids: Vec<Ref> = match selected_child(rec) {
                Some(i) => usize::try_from(i).ok().and_then(|i| children.get(i).copied()).into_iter().collect(),
                None => children,
            };
            for c in kids.into_iter().filter(|&c| c >= 0) {
                self.visit(c, r, &next_chain, marked, skip, false);
            }
            return;
        }
        let Body::Shape(shape) = &rec.body else { return };
        if skip || shape.skin >= 0 || skip_geometry_name(rec.name(), self.has_markers) {
            return; // a skinned shape is no effect's
        }
        let (geom, indices) = match nif.get(shape.data).map(|d| &d.body) {
            Some(Body::TriShapeData(d)) => (&d.geom, if kind == "NiTriStrips" { vec![] } else { d.triangles.clone() }),
            Some(Body::TriStripsData(d)) => {
                (&d.geom, if kind == "NiTriStrips" { strips_to_triangles(&d.strips) } else { vec![] })
            }
            Some(Body::LinesData(d)) => (&d.geom, vec![]),
            Some(Body::ParticlesData(d)) => (&d.geom, vec![]),
            _ => return,
        };
        let Some(positions) = geom.vertices.clone() else { return };
        if indices.is_empty() {
            return;
        }
        let length = &mut self.length;
        let ramps = property_controllers(nif, &next_chain, &mut |t| grow_into(length, t));
        let mut out = VfxShape {
            shape: r,
            name: rec.name().to_string(),
            positions,
            uvs: geom.uv_sets.first().cloned(),
            colors: geom.colors.clone(),
            indices,
            material: resolve_material(nif, &next_chain, geom.colors.is_some()),
            uv: None,
            overridden: marked,
            alpha: ramps.alpha,
            color: ramps.color,
            flip: ramps.flip,
        };
        for &c in &controllers {
            let Body::Uv(u) = &nif.get(c).unwrap().body else { continue };
            if let Some(Body::UvData(d)) = nif.get(u.data).map(|r| &r.body) {
                let timing = Timing::of(&u.ctl);
                out.uv = Some(UvRamp { groups: d.groups.clone(), timing });
                grow_into(&mut self.length, &timing);
            }
        }
        self.shapes.push(out);
    }
}

/// The effect, read once. Errs where the particle walk meets a record it cannot compose (no scene to draw).
pub fn vfx_of(nif: &Nif) -> Result<VfxDesc, String> {
    let root_rec = nif.roots.iter().find(|&&r| r >= 0).and_then(|&r| nif.get(r));
    // The root's first NiTexturingProperty: what an effect's particle texture replaces.
    let root_tex = root_rec
        .and_then(|r| r.av())
        .and_then(|av| {
            av.properties.iter().copied().find(|&p| nif.get(p).is_some_and(|r| r.kind == "NiTexturingProperty"))
        })
        .unwrap_or(-1);
    let mut w = Walk {
        nif,
        root_tex,
        has_markers: root_rec.is_some_and(|r| has_marker_flag(nif, r)),
        length: 0.0,
        nodes: vec![],
        node_index: HashMap::new(),
        shapes: vec![],
        particle_chains: HashMap::new(),
    };
    for &r in &nif.roots {
        if r >= 0 {
            w.visit(r, -1, &[], false, false, true);
        }
    }
    // The particle systems through the flattener's walk, from the roots that are scene objects.
    let scene_roots: Vec<Ref> =
        nif.roots.iter().copied().filter(|&r| r >= 0 && nif.get(r).is_some_and(|x| x.av().is_some())).collect();
    let opts = FlattenOpts { include_hidden: true, ..FlattenOpts::default() };
    let descs = if scene_roots.len() == nif.roots.len() {
        particle_systems_of(nif, &opts)?
    } else {
        particle_systems_of(&Nif { roots: scene_roots, ..nif.clone() }, &opts)?
    };
    let mut particles = vec![];
    for desc in descs {
        // Under a hidden node with no visibility controller, or skipped by name: never drawn.
        let Some((chain, overridden)) = w.particle_chains.get(&desc.shape) else { continue };
        grow_into(&mut w.length, &desc.controller.timing);
        let length = &mut w.length;
        let ramps = property_controllers(nif, chain, &mut |t| grow_into(length, t));
        particles.push(VfxParticles {
            node: desc.shape,
            emitter: desc.emitter.as_ref().map(|e| e.node),
            alpha: ramps.alpha,
            flip: ramps.flip,
            overridden: *overridden,
            desc,
        });
    }
    Ok(VfxDesc { nodes: w.nodes, node_index: w.node_index, shapes: w.shapes, particles, length: w.length })
}

/// VisController::calculate: the key at or before the time; no keys is visible.
pub fn vis_at(keys: &[VisKey], time: f64) -> bool {
    if keys.is_empty() {
        return true;
    }
    let (mut lo, mut hi) = (0, keys.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if time < keys[mid].time as f64 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    keys[lo.saturating_sub(1)].value != 0
}

/// UVController's texture transform terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvTransform {
    pub u_trans: f64,
    pub v_trans: f64,
    pub u_scale: f64,
    pub v_scale: f64,
}

impl Default for UvTransform {
    fn default() -> Self {
        UvTransform { u_trans: 0.0, v_trans: 0.0, u_scale: 1.0, v_scale: 1.0 }
    }
}

/// The texture matrix on one coordinate pair: scaled about (0.5, 0.5), then offset, U's offset negated.
pub fn uv_at(u: f64, v: f64, t: &UvTransform) -> [f64; 2] {
    [(u - 0.5) * t.u_scale + 0.5 - t.u_trans, (v - 0.5) * t.v_scale + 0.5 + t.v_trans]
}

/// FlipController's slot: int(t / delta) % count, the first when delta is 0, -1 with no slots.
pub fn flip_index(time: f64, delta: f64, count: usize) -> i64 {
    if count == 0 {
        return -1;
    }
    if delta == 0.0 || delta.is_nan() {
        return 0;
    }
    let i = (time / delta).trunc() % count as f64;
    if !i.is_finite() {
        return -1; // the JS indexes with NaN: no slot, the base texture
    }
    let i = if i < 0.0 { i + count as f64 } else { i };
    i as i64
}

fn clamp01(v: f64) -> f64 {
    js_min(1.0, js_max(0.0, v))
}

/// The colour terms a surface is shaded with, f64 because a colour ramp writes doubles into them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub emissive: [f64; 3],
    pub ambient: [f64; 3],
    pub alpha: f64,
    pub vertex_color_mode: u8,
}

impl Shade {
    pub fn of(m: &Material) -> Shade {
        Shade {
            emissive: m.emissive.map(|v| v as f64),
            ambient: m.ambient.map(|v| v as f64),
            alpha: m.alpha as f64,
            vertex_color_mode: m.vertex_color_mode,
        }
    }
}

/// A surface's colour under the effect's white ambient, per vertex: rgb the emission plus the ambient, the vertex
/// colour substituted into the channel its mode names; alpha the diffuse alpha times the alpha ramp's uniform.
pub fn shape_vertex_colour(s: &Shade, colors: Option<&[f32]>, i: usize, alpha_uniform: f64) -> [f64; 4] {
    use vertex_color_mode as vcm;
    let vc = colors.map(|c| [c[i * 4], c[i * 4 + 1], c[i * 4 + 2], c[i * 4 + 3]].map(|v| v as f64));
    let mode = s.vertex_color_mode;
    let emissive = match vc {
        Some(v) if mode == vcm::EMISSION => [v[0], v[1], v[2]],
        _ => s.emissive,
    };
    let ambient = match vc {
        Some(v) if mode == vcm::AMBIENT_AND_DIFFUSE || mode == vcm::AMBIENT => [v[0], v[1], v[2]],
        _ => s.ambient,
    };
    let diffuse_a = match vc {
        Some(v) if mode == vcm::AMBIENT_AND_DIFFUSE || mode == vcm::DIFFUSE => v[3],
        _ => s.alpha,
    };
    [
        clamp01(emissive[0] + ambient[0]),
        clamp01(emissive[1] + ambient[1]),
        clamp01(emissive[2] + ambient[2]),
        clamp01(diffuse_a * alpha_uniform),
    ]
}

// ---- 3x3 helpers, row-major, column vectors -------------------------------------------------------------------

/// The transpose applied: the inverse of a rotation.
fn m3t_apply(a: &Mat3, v: [f64; 3]) -> [f64; 3] {
    let a = a.map(|x| x as f64);
    [
        a[0] * v[0] + a[3] * v[1] + a[6] * v[2],
        a[1] * v[0] + a[4] * v[1] + a[7] * v[2],
        a[2] * v[0] + a[5] * v[1] + a[8] * v[2],
    ]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = hypot(&v);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}
/// A 3x3 whose columns are the three vectors.
fn from_columns(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Mat3 {
    [a[0], b[0], c[0], a[1], b[1], c[1], a[2], b[2], c[2]].map(|v| v as f32)
}

/// AutoTransform::computeMatrixForFrame's rotation as the node's local 3x3: R = base * mat. `eye`, `look` and `up`
/// are in the node's parent's space; a degenerate frame leaves the file's rotation alone.
pub fn billboard_rotation(
    mode: u16,
    base: &Mat3,
    translation: [f64; 3],
    eye: [f64; 3],
    look: [f64; 3],
    up: [f64; 3],
) -> Mat3 {
    let mut mat = None;
    if mode == billboard_mode::ROTATE_ABOUT_UP {
        let d = m3t_apply(base, [eye[0] - translation[0], eye[1] - translation[1], eye[2] - translation[2]]);
        let n = hypot(&[d[0], d[2]]);
        if n > 1e-12 {
            let (x, z) = (d[0] / n, d[2] / n);
            mat = Some(from_columns([z, 0.0, -x], [0.0, 1.0, 0.0], [x, 0.0, z]));
        }
    } else {
        // The two centre modes are built with the default mode, RigidFaceCamera.
        let rel_forward = norm(m3t_apply(base, look));
        let rel_up = m3t_apply(base, up);
        let rel_right = norm(cross(rel_up, rel_forward));
        let rel_up = norm(cross(rel_forward, rel_right));
        if mode == billboard_mode::ALWAYS_FACE_CAMERA {
            let n = (rel_up[1] * rel_up[1] + rel_right[1] * rel_right[1]).sqrt();
            if n > 1e-6 {
                let (cos, sin) = (rel_up[1] / n, -rel_right[1] / n);
                mat = Some(from_columns(
                    [
                        -rel_right[0] * cos - rel_up[0] * sin,
                        -rel_right[1] * cos - rel_up[1] * sin,
                        -rel_right[2] * cos - rel_up[2] * sin,
                    ],
                    [
                        rel_up[0] * cos - rel_right[0] * sin,
                        rel_up[1] * cos - rel_right[1] * sin,
                        rel_up[2] * cos - rel_right[2] * sin,
                    ],
                    [-rel_forward[0], -rel_forward[1], -rel_forward[2]],
                ));
            }
        } else {
            mat = Some(from_columns(rel_right, rel_up, rel_forward));
        }
    }
    mat.map_or(*base, |m| mat33_mul(base, &m))
}

/// The node's local transform at `clock`: its track over its rest (no rotation keys is the rest rotation, no
/// translation or scale keys leaves what was there).
fn local_parts(node: &VfxNode, clock: f64) -> Local {
    let Some(t) = &node.track else { return node.rest };
    let s = sample_track(&t.track, controller_time(&t.timing, clock));
    Local {
        rotation: s.rotation.map_or(node.rest.rotation, quat_to_mat33),
        translation: s.translation.unwrap_or(node.rest.translation),
        scale: s.scale.unwrap_or(node.rest.scale),
    }
}

fn turn(m: &Affine, v: [f64; 3]) -> [f64; 3] {
    affine_rotate(m, v[0], v[1], v[2])
}

/// The eye for the billboards: position, look direction and up, in the caller's space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub position: [f64; 3],
    pub look: [f64; 3],
    pub up: [f64; 3],
}

/// One frame's frames: `place` carries the effect into the Morrowind world, `view` that world into the caller's
/// space (None is identity for both); `eye` turns the billboards (None leaves them as authored).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VfxFrame {
    pub place: Option<Affine>,
    pub view: Option<Affine>,
    pub eye: Option<Eye>,
}

/// One stream, in the caller's space: draw it with the identity model. `count` is in vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub key: String,
    pub packed: Vec<f32>,
    pub count: usize,
    pub draw_state: DrawState,
    pub texture: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VfxUpdate {
    pub time: f64,
    pub done: bool,
    pub streams: Vec<Stream>,
}

#[derive(Clone, Debug, Default)]
pub struct VfxOpts {
    /// The effect's particle texture (an MGEF's PTEX), for what the first-root rule marked.
    pub texture_override: Option<String>,
    /// Keeps it running past its length, the remainder carried.
    pub looping: bool,
}

/// One running effect on its own clock.
#[derive(Clone, Debug)]
pub struct Vfx<'a> {
    pub desc: &'a VfxDesc,
    pub time: f64,
    pub done: bool,
    pub systems: Vec<ParticleSystem<'a>>,
    opts: VfxOpts,
}

fn alpha_of(ramp: &Option<AlphaRamp>, time: f64) -> f64 {
    ramp.as_ref().and_then(|a| sample_key_group(&a.group, 1, controller_time(&a.timing, time))).map_or(1.0, |v| v[0])
}

impl<'a> Vfx<'a> {
    pub fn new(desc: &'a VfxDesc, opts: VfxOpts) -> Self {
        let systems = desc.particles.iter().map(|p| ParticleSystem::new(&p.desc)).collect();
        Vfx { desc, time: 0.0, done: false, systems, opts }
    }

    fn texture_of(&self, overridden: bool, flip: &Option<FlipRamp>, base: Option<String>) -> Option<String> {
        if overridden && self.opts.texture_override.is_some() {
            return self.opts.texture_override.clone();
        }
        if let Some(f) = flip {
            let i = flip_index(controller_time(&f.timing, self.time), f.delta as f64, f.files.len());
            return usize::try_from(i).ok().and_then(|i| f.files.get(i).cloned().flatten()).or(base);
        }
        base
    }

    fn draw_state_of(&self, overridden: bool, material: &Material) -> DrawState {
        let mut s = particle_draw_state(material);
        if let (true, Some(t)) = (overridden, &self.opts.texture_override) {
            s.texture_file = Some(t.clone());
            s.clamp_mode = OVERRIDE_CLAMP_MODE;
        }
        s
    }

    fn pose(&self, eye_local: Option<&Eye>) -> (HashMap<Ref, Affine>, HashMap<Ref, bool>) {
        let mut world_of: HashMap<Ref, Affine> = HashMap::new();
        let mut visible_of: HashMap<Ref, bool> = HashMap::new();
        for node in &self.desc.nodes {
            let parent_w = if node.parent >= 0 {
                world_of.get(&node.parent).copied().unwrap_or(AFFINE_IDENTITY)
            } else {
                AFFINE_IDENTITY
            };
            let p = local_parts(node, self.time);
            let mut rotation = p.rotation;
            if let (Some(mode), Some(e)) = (node.billboard, eye_local) {
                let inv = affine_inverse(&parent_w);
                let eye = affine_apply(&inv, e.position[0], e.position[1], e.position[2]);
                rotation =
                    billboard_rotation(mode, &p.rotation, p.translation, eye, turn(&inv, e.look), turn(&inv, e.up));
            }
            world_of.insert(node.node, affine_mul(&parent_w, &affine_of(&rotation, p.translation, p.scale)));
            // The hidden flag hides; a visibility controller overrides it every frame.
            let vis = match &node.vis {
                Some(v) => vis_at(&v.keys, controller_time(&v.timing, self.time)),
                None => !node.hidden,
            };
            let parent_vis = node.parent < 0 || visible_of.get(&node.parent).copied().unwrap_or(true);
            visible_of.insert(node.node, vis && parent_vis);
        }
        (world_of, visible_of)
    }

    fn pack_shape(&self, i: usize, shape: &VfxShape, m: &Affine) -> Stream {
        let time = self.time;
        let mut shade = Shade::of(&shape.material);
        if let Some(c) = &shape.color {
            let v = sample_key_group(&c.group, 3, controller_time(&c.timing, time)).unwrap_or(vec![1.0; 3]);
            match c.target {
                color_target::AMBIENT => shade.ambient = [v[0], v[1], v[2]],
                color_target::EMISSIVE => shade.emissive = [v[0], v[1], v[2]],
                _ => {} // diffuse does not reach this shading; specular is no channel here
            }
        }
        let alpha = alpha_of(&shape.alpha, time);
        let uv_t = match (&shape.uv, &shape.uvs) {
            (Some(uv), Some(_)) => {
                let t = controller_time(&uv.timing, time);
                let g = &uv.groups;
                let at = |k: usize, d: f64| sample_key_group(&g[k], 1, t).map_or(d, |v| v[0]);
                Some(UvTransform { u_trans: at(0, 0.0), v_trans: at(1, 0.0), u_scale: at(2, 1.0), v_scale: at(3, 1.0) })
            }
            _ => None,
        };
        let n = shape.indices.len();
        let mut buf = Vec::with_capacity(n * PARTICLE_FLOATS);
        for &v in &shape.indices {
            let v = v as usize;
            let pos = &shape.positions;
            let p = affine_apply(m, pos[v * 3] as f64, pos[v * 3 + 1] as f64, pos[v * 3 + 2] as f64);
            let (mut u, mut w) = shape.uvs.as_ref().map_or((0.0, 0.0), |uv| (uv[v * 2] as f64, uv[v * 2 + 1] as f64));
            if let Some(t) = &uv_t {
                [u, w] = uv_at(u, w, t);
            }
            let c = shape_vertex_colour(&shade, shape.colors.as_deref(), v, alpha);
            buf.extend([p[0], p[1], p[2], 0.0, 0.0, u, w, c[0], c[1], c[2], c[3], 0.0].map(|x| x as f32));
        }
        Stream {
            key: format!("shape:{i}"),
            packed: buf,
            count: n,
            draw_state: self.draw_state_of(shape.overridden, &shape.material),
            texture: self.texture_of(shape.overridden, &shape.flip, shape.material.texture_file.clone()),
        }
    }

    /// Advance the clock by `dt` and answer the frame. `rolls` is the particles' dice, uniform on [0, 1].
    pub fn update(&mut self, dt: f64, f: &VfxFrame, rolls: &mut dyn FnMut() -> f64) -> VfxUpdate {
        if self.done {
            return VfxUpdate { time: self.time, done: true, streams: vec![] };
        }
        let desc = self.desc;
        self.time += dt;
        if self.time >= desc.length {
            if self.opts.looping && desc.length > 0.0 {
                self.time -= desc.length * (self.time / desc.length).floor();
            } else {
                self.done = true; // hidden at once
                return VfxUpdate { time: self.time, done: true, streams: vec![] };
            }
        }
        let place_a = f.place.unwrap_or(AFFINE_IDENTITY);
        let view_a = f.view.unwrap_or(AFFINE_IDENTITY);
        let out = affine_mul(&view_a, &place_a);
        let eye_local = f.eye.map(|e| {
            let inv = affine_inverse(&out);
            Eye {
                position: affine_apply(&inv, e.position[0], e.position[1], e.position[2]),
                look: turn(&inv, e.look),
                up: turn(&inv, e.up),
            }
        });
        let (world_of, visible_of) = self.pose(eye_local.as_ref());
        let mut streams = vec![];
        for (i, shape) in desc.shapes.iter().enumerate() {
            if visible_of.get(&shape.shape).copied().unwrap_or(true) {
                let m = affine_mul(&out, &world_of.get(&shape.shape).copied().unwrap_or(AFFINE_IDENTITY));
                streams.push(self.pack_shape(i, shape, &m));
            }
        }
        let time = self.time;
        for (i, p) in desc.particles.iter().enumerate() {
            let ps = world_of.get(&p.node).copied().unwrap_or_else(|| affine_of_world(&p.desc.world));
            let em = p.emitter.and_then(|e| world_of.get(&e).copied());
            let sim = &mut self.systems[i];
            let mut packed = if p.desc.local_space {
                // Relative: kept in the node's space and carried with it, sized through the placement.
                let ef = em.map(|em| affine_mul(&affine_inverse(&ps), &em));
                sim.update(dt, Some(time), None, ef.as_ref(), rolls);
                let m = affine_mul(&out, &ps);
                pack_particle_quads(&sim.quads(), Some(&|x, y, z| affine_apply(&m, x, y, z)), affine_scale(&m))
            } else {
                // Absolute: kept in the Morrowind world, emitted through the emitter's orthonormalised world frame.
                let frame = affine_ortho_normalize(&affine_mul(&place_a, &ps));
                let em_w = em.map(|em| affine_ortho_normalize(&affine_mul(&place_a, &em)));
                let ef = em_w.map(|e| affine_mul(&affine_inverse(&frame), &e));
                sim.update(dt, Some(time), Some(&frame), ef.as_ref(), rolls);
                pack_particle_quads(
                    &sim.quads(),
                    Some(&|x, y, z| affine_apply(&view_a, x, y, z)),
                    affine_scale(&view_a),
                )
            };
            let count = packed.len() / PARTICLE_FLOATS;
            if !visible_of.get(&p.node).copied().unwrap_or(true) || count == 0 {
                continue;
            }
            let alpha = alpha_of(&p.alpha, time);
            if alpha != 1.0 {
                for k in (10..packed.len()).step_by(PARTICLE_FLOATS) {
                    packed[k] = clamp01(packed[k] as f64 * alpha) as f32;
                }
            }
            streams.push(Stream {
                key: format!("particles:{i}"),
                packed,
                count,
                draw_state: self.draw_state_of(p.overridden, &p.desc.material),
                texture: self.texture_of(p.overridden, &p.flip, p.desc.material.texture_file.clone()),
            });
        }
        VfxUpdate { time: self.time, done: false, streams }
    }
}

/// Every texture an effect can ask for (shapes', their flipbooks', its particles'), first seen first.
pub fn vfx_textures(desc: &VfxDesc) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut add = |f: &Option<String>| {
        if let Some(f) = f.as_ref().filter(|f| !f.is_empty() && !out.contains(f)) {
            out.push(f.clone());
        }
    };
    for s in &desc.shapes {
        add(&s.material.texture_file);
        s.flip.iter().flat_map(|f| &f.files).for_each(&mut add);
    }
    for p in &desc.particles {
        add(&p.desc.material.texture_file);
        p.flip.iter().flat_map(|f| &f.files).for_each(&mut add);
    }
    out
}

/// The most vertices each stream can hold (a shape's triangles, a particle system's quota of quads), keyed as
/// `update`'s streams are.
pub fn vfx_capacity(desc: &VfxDesc) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> =
        desc.shapes.iter().enumerate().map(|(i, s)| (format!("shape:{i}"), s.indices.len())).collect();
    for (i, p) in desc.particles.iter().enumerate() {
        out.push((format!("particles:{i}"), p.desc.data.num_particles.max(1) * 6));
    }
    out
}
