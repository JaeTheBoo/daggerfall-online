//! The NIF scene flattener, ported from src/formats/morrowind/mwNifMesh.js: walks a parsed NIF, composes node
//! transforms down the graph and emits draw-ready batches (world-space positions and normals, UVs, colours, the
//! accumulated material and base texture). Skinned shapes stay as authored and carry their skin; particle systems go
//! to an effects list whole. Pure data in, pure data out.
use crate::affine::{compose, mat33_apply, World, WORLD_IDENTITY};
use crate::nif::{tex_slot, Body, Nif, Record, Ref, Xform};
use serde::Serialize;

/// Every NiNode-derived record the drawing walk recurses into.
pub const NODE_TYPES: [&str; 9] = [
    "NiNode",
    "NiBSAnimationNode",
    "NiBSParticleNode",
    "NiBillboardNode",
    "AvoidNode",
    "NiSwitchNode",
    "NiLODNode",
    "NiSortAdjustNode",
    "NiCollisionSwitch",
];
/// The geometry drawn as triangle lists. NiLines is parsed and not drawn (it has no triangle form).
pub const GEOMETRY_TYPES: [&str; 2] = ["NiTriShape", "NiTriStrips"];
pub const PARTICLE_TYPES: [&str; 3] = ["NiParticles", "NiAutoNormalParticles", "NiRotatingParticles"];
pub const ANIM_FLAG_NODES: [&str; 2] = ["NiBSAnimationNode", "NiBSParticleNode"];

/// The one child a selector node shows: Some(i) for a switch or LOD (i may be out of range or -1: nothing shows),
/// None for a plain node that shows them all. A LOD is read at its own centre (distance 0).
pub fn selected_child(rec: &Record) -> Option<i64> {
    match &rec.body {
        Body::LodNode(l) => {
            for (i, lv) in l.lod_levels.iter().enumerate() {
                if lv.near <= 0.0 && lv.far > 0.0 {
                    return Some(i as i64);
                }
            }
            Some(if l.lod_levels.is_empty() { 0 } else { -1 })
        }
        Body::SwitchNode(s) if rec.kind == "NiSwitchNode" => Some(s.index as i64),
        _ => None,
    }
}

/// Unroll triangle strips to a triangle list: strips under 3 skipped, odd triangles flipped, degenerates dropped.
pub fn strips_to_triangles(strips: &[Vec<u16>]) -> Vec<u16> {
    let mut out = Vec::new();
    for strip in strips {
        if strip.len() < 3 {
            continue;
        }
        for i in 0..strip.len() - 2 {
            let (a, b, c) = (strip[i], strip[i + 1], strip[i + 2]);
            if a == b || b == c || a == c {
                continue;
            }
            if i & 1 == 1 {
                out.extend([b, a, c]);
            } else {
                out.extend([a, b, c]);
            }
        }
    }
    out
}

/// OpenMW's vertex colour modes (SceneUtil::VertexColorModes); the numbers reach the shader.
pub mod vertex_color_mode {
    pub const NONE: u8 = 0;
    pub const EMISSION: u8 = 1;
    pub const AMBIENT_AND_DIFFUSE: u8 = 2;
    pub const AMBIENT: u8 = 3;
    pub const DIFFUSE: u8 = 4;
}

/// A shape's resolved material: applyDrawableProperties (nifloader.cpp) over the ordered property chain.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Material {
    pub name: Option<String>,
    pub diffuse: [f32; 3],
    pub ambient: [f32; 3],
    pub emissive: [f32; 3],
    /// Morrowind files have specular disabled: always 0.
    pub glossiness: f32,
    pub alpha: f32,
    #[serde(rename = "textureFile")]
    pub texture_file: Option<String>,
    #[serde(rename = "clampMode")]
    pub clamp_mode: u32,
    #[serde(rename = "alphaBlend")]
    pub alpha_blend: bool,
    #[serde(rename = "alphaTest")]
    pub alpha_test: bool,
    #[serde(rename = "alphaThreshold")]
    pub alpha_threshold: u8,
    /// Blend factor indices from NiAlphaProperty (getBlendMode's table); the renderer owns the GPU names.
    #[serde(rename = "srcBlend")]
    pub src_blend: u16,
    #[serde(rename = "dstBlend")]
    pub dst_blend: u16,
    #[serde(rename = "depthTest")]
    pub depth_test: bool,
    #[serde(rename = "depthWrite")]
    pub depth_write: bool,
    #[serde(rename = "vertexColorMode")]
    pub vertex_color_mode: u8,
    #[serde(rename = "twoSided")]
    pub two_sided: bool,
    pub clockwise: bool,
}

/// The ordered property chain (root first, the drawable's own last) to a material. One rule reads state a nearer
/// property did not set: an ancestor's SrcAmbDif + Emissive light mode still blacks the surface out.
pub fn resolve_material(nif: &Nif, props: &[Ref], has_vertex_colors: bool) -> Material {
    use vertex_color_mode as vcm;
    let mut out = Material {
        name: None,
        diffuse: [1.0; 3],
        ambient: [1.0; 3],
        emissive: [0.0; 3],
        glossiness: 0.0,
        alpha: 1.0,
        texture_file: None,
        clamp_mode: 3,
        alpha_blend: false,
        alpha_test: false,
        alpha_threshold: 0,
        src_blend: 6,
        dst_blend: 7,
        depth_test: true,
        depth_write: true,
        vertex_color_mode: if has_vertex_colors { vcm::AMBIENT_AND_DIFFUSE } else { vcm::NONE },
        two_sided: false,
        clockwise: false,
    };
    const LIGHT_EMISSIVE: u32 = 0;
    let mut lightmode = 1; // EmiAmbDif
    for &r in props {
        let Some(prop) = nif.get(r) else { continue };
        match &prop.body {
            Body::Material(m) => {
                out.name = Some(m.net.name.clone()).filter(|n| !n.is_empty());
                out.diffuse = m.diffuse;
                out.ambient = m.ambient;
                out.emissive = m.emissive;
                out.alpha = m.alpha;
            }
            Body::Texturing(t) => {
                if let Some(Some(base)) = t.textures.get(tex_slot::BASE) {
                    if let Some(Body::SourceTexture(src)) = nif.get(base.source).map(|r| &r.body) {
                        if let (true, Some(f)) = (src.external, src.file_name.as_ref().filter(|f| !f.is_empty())) {
                            out.texture_file = Some(f.clone());
                            out.clamp_mode = base.clamp_mode;
                        }
                    }
                }
            }
            Body::Alpha(a) => {
                out.alpha_blend = a.flags & 0x0001 != 0;
                out.alpha_test = a.flags & 0x0200 != 0;
                out.alpha_threshold = a.threshold;
                out.src_blend = (a.flags >> 1) & 0xf;
                out.dst_blend = (a.flags >> 5) & 0xf;
            }
            Body::Flags(f) if prop.kind == "NiZBufferProperty" => {
                out.depth_test = f.flags & 1 != 0;
                out.depth_write = f.flags & 2 != 0;
            }
            Body::VertexColor(v) => match v.vertex_mode {
                0 => out.vertex_color_mode = vcm::NONE,
                1 => out.vertex_color_mode = vcm::EMISSION,
                2 => {
                    lightmode = v.lighting_mode;
                    out.vertex_color_mode =
                        if lightmode == LIGHT_EMISSIVE { vcm::NONE } else { vcm::AMBIENT_AND_DIFFUSE };
                }
                _ => {}
            },
            Body::Stencil(s) => {
                // The draw mode is acted on even when stencilling itself is off.
                out.clockwise = s.draw_mode == 2;
                out.two_sided = s.draw_mode == 3;
            }
            _ => {}
        }
    }
    if lightmode == LIGHT_EMISSIVE {
        out.diffuse = [0.0; 3];
        out.ambient = [0.0; 3];
    }
    if !has_vertex_colors {
        // Told to use vertex colours with none to use: the named channel goes white and the mode to None.
        match out.vertex_color_mode {
            vcm::DIFFUSE => out.diffuse = [1.0; 3],
            vcm::AMBIENT_AND_DIFFUSE => {
                out.diffuse = [1.0; 3];
                out.ambient = [1.0; 3];
            }
            vcm::AMBIENT => out.ambient = [1.0; 3],
            vcm::EMISSION => out.emissive = [1.0; 3],
            _ => {}
        }
        out.vertex_color_mode = vcm::NONE;
    }
    out
}

/// The diffuse colour of vertex i: the vertex colour SUBSTITUTES the material's where the mode names it.
pub fn diffuse_at(m: &Material, colors: Option<&[f32]>, i: usize) -> [f32; 3] {
    match colors {
        Some(c)
            if m.vertex_color_mode == vertex_color_mode::AMBIENT_AND_DIFFUSE
                || m.vertex_color_mode == vertex_color_mode::DIFFUSE =>
        {
            [c[i * 4], c[i * 4 + 1], c[i * 4 + 2]]
        }
        _ => m.diffuse,
    }
}

/// The emission of vertex i: the vertex colour where the mode is Emission, the material's own otherwise.
pub fn emissive_at(m: &Material, colors: Option<&[f32]>, i: usize) -> [f32; 3] {
    match colors {
        Some(c) if m.vertex_color_mode == vertex_color_mode::EMISSION => [c[i * 4], c[i * 4 + 1], c[i * 4 + 2]],
        _ => m.emissive,
    }
}

/// The root's extra chain names "MRK" (exact, case-sensitive): editor markers are then skipped.
pub fn has_marker_flag(nif: &Nif, rec: &Record) -> bool {
    has_extra_string(nif, rec, "MRK")
}

/// Whether a record's extra-data chain carries a NiStringExtraData of exactly `want`.
pub fn has_extra_string(nif: &Nif, rec: &Record, want: &str) -> bool {
    let mut r = rec.net().map_or(-1, |n| n.extra);
    let mut guard = 0;
    while let Some(e) = nif.get(r) {
        if guard > 64 {
            break;
        }
        guard += 1;
        if let Body::StringExtra(s) = &e.body {
            if s.string == want {
                return true;
            }
        }
        r = e.next().unwrap_or(-1);
    }
    false
}

fn ci_starts_with(name: &str, prefix: &str) -> bool {
    name.to_lowercase().starts_with(prefix)
}

/// The geometry name skip list: editor markers only under MRK, shadow meshes always.
pub fn skip_geometry_name(name: &str, has_markers: bool) -> bool {
    (has_markers && ci_starts_with(name, "tri editormarker"))
        || ci_starts_with(name, "shadow")
        || ci_starts_with(name, "tri shadow")
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct InvBind {
    pub a: [f32; 9],
    pub t: [f32; 3],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BoneBinding {
    /// The bone's record in this file; None once rebound to a skeleton that lacks it (skipped in the blend).
    #[serde(rename = "ref")]
    pub bone: Option<Ref>,
    pub name: String,
    #[serde(rename = "invBind")]
    pub inv_bind: InvBind,
    pub indices: Vec<u16>,
    pub weights: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SkinRef {
    #[serde(rename = "skeletonRoot")]
    pub skeleton_root: Ref,
    #[serde(rename = "rootBone")]
    pub root_bone: Ref,
    pub transform: Xform,
    /// The shape's own local transform: applied after the blend (riggeometry.cpp).
    #[serde(rename = "shapeTransform")]
    pub shape_transform: Xform,
    pub bones: Vec<BoneBinding>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Batch {
    pub name: String,
    /// The shape's record and every record from the file root down to it.
    pub shape: Ref,
    pub chain: Vec<Ref>,
    #[serde(rename = "animFlags")]
    pub anim_flags: u16,
    pub skinned: bool,
    pub skin: Option<SkinRef>,
    pub positions: Vec<f32>,
    pub normals: Option<Vec<f32>>,
    pub uvs: Option<Vec<f32>>,
    pub colors: Option<Vec<f32>>,
    pub indices: Vec<u16>,
    pub material: Material,
    /// The node the shape hangs under.
    #[serde(rename = "parentRef")]
    pub parent_ref: Ref,
}

/// A particle geometry handed whole to the particle builder, with its composed transform and property chain.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectBundle {
    pub shape: Ref,
    pub world: World,
    pub props: Vec<Ref>,
    pub anim_flags: u16,
    pub parent_ref: Ref,
}

#[derive(Clone, Debug, Default)]
pub struct FlattenOpts {
    pub include_hidden: bool,
    /// Emit only the geometry under the node of this name (case-insensitive exact).
    pub under_node: Option<String>,
    /// Emit everything but that node's subtree.
    pub exclude_node: Option<String>,
}

struct Walk<'a> {
    nif: &'a Nif,
    opts: &'a FlattenOpts,
    has_markers: bool,
    batches: Vec<Batch>,
    effects: Vec<EffectBundle>,
    error: Option<String>,
}

impl Walk<'_> {
    fn emit(&mut self, r: Ref, world: &World, props: &[Ref], chain: Vec<Ref>, anim_flags: u16, parent_ref: Ref) {
        let nif = self.nif;
        let rec = nif.get(r).unwrap();
        let Body::Shape(shape) = &rec.body else { return };
        let geom = match nif.get(shape.data).map(|d| &d.body) {
            Some(Body::TriShapeData(d)) => &d.geom,
            Some(Body::TriStripsData(d)) => &d.geom,
            Some(Body::LinesData(d)) => &d.geom,
            Some(Body::ParticlesData(d)) => &d.geom,
            _ => return,
        };
        let Some(verts) = &geom.vertices else { return };
        let indices = match (rec.kind.as_str(), nif.get(shape.data).map(|d| &d.body)) {
            ("NiTriStrips", data) => {
                let t = match data {
                    Some(Body::TriStripsData(d)) => strips_to_triangles(&d.strips),
                    _ => vec![],
                };
                if t.is_empty() {
                    return; // no strip of 3: the reference draws none
                }
                t
            }
            (_, Some(Body::TriShapeData(d))) => d.triangles.clone(),
            _ => return,
        };
        let skinned = shape.skin >= 0;
        let n = geom.num_vertices as usize;
        let (positions, normals) = if skinned {
            (verts.clone(), geom.normals.clone())
        } else {
            let mut p = vec![0.0f32; n * 3];
            for i in 0..n {
                let v = mat33_apply(
                    &world.rotation,
                    verts[i * 3] as f64 * world.scale,
                    verts[i * 3 + 1] as f64 * world.scale,
                    verts[i * 3 + 2] as f64 * world.scale,
                );
                for k in 0..3 {
                    p[i * 3 + k] = (v[k] + world.translation[k]) as f32;
                }
            }
            let nm = geom.normals.as_ref().map(|nm| {
                let mut o = vec![0.0f32; n * 3];
                for i in 0..n {
                    let v = mat33_apply(&world.rotation, nm[i * 3] as f64, nm[i * 3 + 1] as f64, nm[i * 3 + 2] as f64);
                    for k in 0..3 {
                        o[i * 3 + k] = v[k] as f32;
                    }
                }
                o
            });
            (p, nm)
        };
        let skin = if skinned {
            let (Some(Body::SkinInstance(si)), av) = (nif.get(shape.skin).map(|r| &r.body), &shape.av) else { return };
            let Some(Body::SkinData(sd)) = nif.get(si.data).map(|r| &r.body) else { return };
            Some(SkinRef {
                skeleton_root: si.skeleton_root,
                root_bone: si.skeleton_root,
                transform: sd.transform,
                shape_transform: Xform { rotation: av.rotation, translation: av.translation, scale: av.scale },
                bones: si
                    .bones
                    .iter()
                    .zip(&sd.bones)
                    .map(|(&b, sb)| BoneBinding {
                        bone: Some(b),
                        name: nif.get(b).map_or(String::new(), |r| r.name().to_lowercase()),
                        inv_bind: InvBind {
                            a: sb.transform.rotation.map(|v| (v as f64 * sb.transform.scale as f64) as f32),
                            t: sb.transform.translation,
                        },
                        indices: sb.indices.clone(),
                        weights: sb.weights.clone(),
                    })
                    .collect(),
            })
        } else {
            None
        };
        self.batches.push(Batch {
            name: rec.name().to_string(),
            shape: r,
            chain,
            anim_flags,
            skinned,
            skin,
            positions,
            normals,
            uvs: geom.uv_sets.first().cloned(),
            colors: geom.colors.clone(),
            indices,
            material: resolve_material(nif, props, geom.colors.is_some()),
            parent_ref,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        r: Ref,
        world: &World,
        props: &[Ref],
        is_root: bool,
        mut inside: bool,
        mut anim_flags: u16,
        chain: &[Ref],
        parent_ref: Ref,
    ) {
        let nif = self.nif;
        let Some(rec) = nif.get(r) else { return };
        let mut next_chain = chain.to_vec();
        next_chain.push(r);
        let Some(av) = rec.av() else {
            // The JS composes a transform the record lacks and throws: the file is no scene to draw.
            self.error.get_or_insert_with(|| format!("NIF: {} record {r} has no transform to compose", rec.kind));
            return;
        };
        if ANIM_FLAG_NODES.contains(&rec.kind.as_str()) {
            anim_flags = av.flags;
        }
        let lname = rec.name().to_lowercase();
        if self.opts.exclude_node.as_deref().is_some_and(|x| x.to_lowercase() == lname) {
            return;
        }
        if self.opts.under_node.as_deref().is_some_and(|x| x.to_lowercase() == lname) {
            inside = true;
        }
        // "Bounding Box" (not at the root) and RootCollisionNode subtrees never draw.
        if !is_root && lname == "bounding box" {
            return;
        }
        if rec.kind == "RootCollisionNode" {
            return;
        }
        if !self.opts.include_hidden && av.flags & 1 != 0 {
            return;
        }
        if is_root {
            self.has_markers = has_marker_flag(nif, rec);
        }
        let next_world = compose(world, &rec.xform().unwrap());
        let mut next_props = props.to_vec();
        next_props.extend(av.properties.iter().copied().filter(|&p| nif.get(p).is_some()));
        if GEOMETRY_TYPES.contains(&rec.kind.as_str()) {
            if inside && !skip_geometry_name(rec.name(), self.has_markers) {
                self.emit(r, &next_world, &next_props, next_chain, anim_flags, parent_ref);
            }
            return;
        }
        if PARTICLE_TYPES.contains(&rec.kind.as_str()) {
            if inside && !skip_geometry_name(rec.name(), self.has_markers) {
                self.effects.push(EffectBundle {
                    shape: r,
                    world: next_world,
                    props: next_props,
                    anim_flags,
                    parent_ref,
                });
            }
            return;
        }
        if NODE_TYPES.contains(&rec.kind.as_str()) {
            let children = rec.children();
            if let Some(only) = selected_child(rec) {
                if let Some(&c) = usize::try_from(only).ok().and_then(|i| children.get(i)) {
                    if c >= 0 {
                        self.walk(c, &next_world, &next_props, false, inside, anim_flags, &next_chain, r);
                    }
                }
                return;
            }
            for &c in children {
                if c >= 0 {
                    self.walk(c, &next_world, &next_props, false, inside, anim_flags, &next_chain, r);
                }
            }
        }
    }
}

/// Flatten a parsed NIF into draw-ready batches and the particle systems it holds. Errs when the graph walks into a
/// record with no transform (a .kf's sequence helper is no scene).
pub fn flatten_nif(nif: &Nif, opts: &FlattenOpts) -> Result<(Vec<Batch>, Vec<EffectBundle>), String> {
    let mut w = Walk { nif, opts, has_markers: false, batches: vec![], effects: vec![], error: None };
    for &root in &nif.roots {
        if root >= 0 {
            w.walk(root, &WORLD_IDENTITY, &[], true, opts.under_node.is_none(), 0, &[], -1);
        }
    }
    match w.error {
        Some(e) => Err(e),
        None => Ok((w.batches, w.effects)),
    }
}
