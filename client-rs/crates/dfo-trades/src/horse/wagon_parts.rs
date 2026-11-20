//! Horse Cart and Cargo's wagon, split (src/systems/wagon/wagon41214.js): `Wagon41214VisualBuilder` takes the classic
//! wagon (model 41214, one mesh) apart so its wheels can turn, and `WagonCargoVisual`'s table lays its cargo on.
//!
//! Every triangle is joined to every other that shares a welded vertex (positions within 1e-4). The classic model
//! gives exactly five pieces: the body (14 triangles), two wheels (10 each, flat in X) and two shafts (7 each). Any
//! other topology is refused, so a replacement model is never taken for the classic one. Each wheel is its own mesh
//! about its bounds' centre; the radius is the average of the wheels' (Y + Z extents) / 4.

use std::collections::HashMap;

pub const EXPECTED_VERTEX_COUNT: usize = 102;
pub const EXPECTED_TRIANGLE_COUNT: usize = 48;
pub const EXPECTED_SUBMESH_COUNT: usize = 4;
pub const EXPECTED_COMPONENT_COUNT: usize = 5;
pub const BODY_TRIANGLES: usize = 14;
pub const WHEEL_TRIANGLES: usize = 10;
pub const SHAFT_TRIANGLES: usize = 7;
pub const POSITION_WELD_TOLERANCE_SQUARED: f64 = 1e-8;
pub const WHEEL_PLANARITY_TOLERANCE: f64 = 0.001;

/// A sub-mesh of a model record: its texture and its index range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubMesh {
    pub texture_archive: u32,
    pub texture_record: u32,
    pub start_index: usize,
    pub primitive_count: usize,
}

/// A model record as the scene's CPU copy holds it (src/scenes/dataPipeline.js): one vertex per plane point.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub name: String,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub sub_meshes: Vec<SubMesh>,
}

/// One triangle and the sub-mesh it is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tri {
    pub sub_mesh: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
}

/// A box: its corners, centre and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub center: [f64; 3],
    pub size: [f64; 3],
}

/// A connected set of triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct Component {
    pub triangle_indices: Vec<usize>,
    pub bounds: Bounds,
}

/// The wagon's five pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct WagonParts {
    pub body: Model,
    pub shaft_left: Model,
    pub shaft_right: Model,
    pub wheel_left: Model,
    pub wheel_right: Model,
    pub wheel_left_pivot: [f64; 3],
    pub wheel_right_pivot: [f64; 3],
    pub wheel_radius: f64,
    pub bounds: Bounds,
}

/// DisjointSet: union by rank, full path compression.
struct DisjointSet {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl DisjointSet {
    fn new(n: usize) -> Self {
        Self { parent: (0..n).collect(), rank: vec![0; n] }
    }
    fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        while self.parent[x] != x {
            let next = self.parent[x];
            self.parent[x] = root;
            x = next;
        }
        root
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else if self.rank[ra] > self.rank[rb] {
            self.parent[rb] = ra;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] += 1;
        }
    }
}

fn bounds_of(positions: &[f32], verts: impl Iterator<Item = usize>) -> Bounds {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for v in verts {
        for k in 0..3 {
            let x = positions[v * 3 + k] as f64;
            if x < min[k] {
                min[k] = x;
            }
            if x > max[k] {
                max[k] = x;
            }
        }
    }
    Bounds { min, max, center: [0, 1, 2].map(|k| (min[k] + max[k]) / 2.0), size: [0, 1, 2].map(|k| max[k] - min[k]) }
}

/// ReadTriangles: every sub-mesh's triangles, each index checked.
pub fn read_triangles(model: &Model) -> Result<Vec<Tri>, String> {
    let vertex_count = model.positions.len() / 3;
    let mut list = Vec::new();
    for (sub, sm) in model.sub_meshes.iter().enumerate() {
        for i in (0..sm.primitive_count * 3).step_by(3) {
            let at = |k: usize| model.indices.get(sm.start_index + i + k).map(|&v| v as usize);
            let tri = [at(0), at(1), at(2)];
            let mut ok = [0usize; 3];
            for (k, v) in tri.into_iter().enumerate() {
                match v {
                    Some(v) if v < vertex_count => ok[k] = v,
                    Some(v) => return Err(format!("Submesh {sub} references invalid vertex {v}.")),
                    None => return Err(format!("Submesh {sub} references invalid vertex undefined.")),
                }
            }
            list.push(Tri { sub_mesh: sub, a: ok[0], b: ok[1], c: ok[2] });
        }
    }
    Ok(list)
}

/// BuildComponents: weld the used vertices by position, join triangles through shared welded vertices, gather each
/// set's triangles and bounds, sorted with more triangles first, then the larger volume, then the smaller centre x.
pub fn build_components(model: &Model, triangles: &[Tri]) -> Result<Vec<Component>, String> {
    let p = &model.positions;
    let vertex_count = p.len() / 3;
    let mut used = vec![false; vertex_count];
    for t in triangles {
        used[t.a] = true;
        used[t.b] = true;
        used[t.c] = true;
    }
    let mut vertex_sets = DisjointSet::new(vertex_count);
    for i in 0..vertex_count {
        if !used[i] {
            continue;
        }
        if !(0..3).all(|k| p[i * 3 + k].is_finite()) {
            return Err(format!("Vertex {i} is not finite."));
        }
        for j in i + 1..vertex_count {
            if !used[j] {
                continue;
            }
            let d = [0, 1, 2].map(|k| p[i * 3 + k] as f64 - p[j * 3 + k] as f64);
            if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > POSITION_WELD_TOLERANCE_SQUARED {
                continue;
            }
            vertex_sets.union(i, j);
        }
    }
    let mut triangle_sets = DisjointSet::new(triangles.len());
    let mut owner: HashMap<usize, usize> = HashMap::new();
    for (t, tri) in triangles.iter().enumerate() {
        for v in [tri.a, tri.b, tri.c] {
            let root = vertex_sets.find(v);
            match owner.get(&root) {
                Some(&o) => triangle_sets.union(t, o),
                None => {
                    owner.insert(root, t);
                }
            }
        }
    }
    // The JS's Map keeps first-insertion order; the sort below is stable over it.
    let mut order: Vec<usize> = Vec::new();
    let mut by_root: HashMap<usize, (Vec<usize>, Vec<usize>)> = HashMap::new();
    for (t, tri) in triangles.iter().enumerate() {
        let root = triangle_sets.find(t);
        let comp = by_root.entry(root).or_insert_with(|| {
            order.push(root);
            (Vec::new(), Vec::new())
        });
        comp.0.push(t);
        for v in [tri.a, tri.b, tri.c] {
            if !comp.1.contains(&v) {
                comp.1.push(v);
            }
        }
    }
    let mut result: Vec<Component> = order
        .iter()
        .map(|r| {
            let (tris, verts) = &by_root[r];
            Component { triangle_indices: tris.clone(), bounds: bounds_of(p, verts.iter().copied()) }
        })
        .collect();
    let volume = |c: &Component| c.bounds.size[0] * c.bounds.size[1] * c.bounds.size[2];
    result.sort_by(|a, b| {
        let d = b.triangle_indices.len() as f64 - a.triangle_indices.len() as f64;
        let d = if d != 0.0 { d } else { volume(b) - volume(a) };
        let d = if d != 0.0 && !d.is_nan() { d } else { a.bounds.center[0] - b.bounds.center[0] };
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(result)
}

/// The five verified pieces: body, left and right wheel, left and right shaft (left the smaller centre x).
pub struct Verified<'a> {
    pub body: &'a Component,
    pub wheel_left: &'a Component,
    pub wheel_right: &'a Component,
    pub shaft_left: &'a Component,
    pub shaft_right: &'a Component,
}

/// IdentifyVerifiedParts: five components - one body of 14, two wheels of 10 planar in X, two shafts of 7.
pub fn identify_verified_parts(components: &[Component]) -> Result<Verified<'_>, String> {
    if components.len() != EXPECTED_COMPONENT_COUNT {
        return Err(format!(
            "Model 41214 produced {} components instead of {EXPECTED_COMPONENT_COUNT}.",
            components.len()
        ));
    }
    let of = |n: usize| {
        let mut v: Vec<&Component> = components.iter().filter(|c| c.triangle_indices.len() == n).collect();
        v.sort_by(|a, b| a.bounds.center[0].partial_cmp(&b.bounds.center[0]).unwrap_or(std::cmp::Ordering::Equal));
        v
    };
    let (bodies, wheels, shafts) = (of(BODY_TRIANGLES), of(WHEEL_TRIANGLES), of(SHAFT_TRIANGLES));
    if bodies.len() != 1 || wheels.len() != 2 || shafts.len() != 2 {
        return Err("Model 41214 component triangle counts no longer match the verified topology.".into());
    }
    if wheels[0].bounds.size[0] > WHEEL_PLANARITY_TOLERANCE || wheels[1].bounds.size[0] > WHEEL_PLANARITY_TOLERANCE {
        return Err("Model 41214 wheel components are no longer planar on local X.".into());
    }
    Ok(Verified {
        body: bodies[0],
        wheel_left: wheels[0],
        wheel_right: wheels[1],
        shaft_left: shafts[0],
        shaft_right: shafts[1],
    })
}

/// BuildComponentMesh: the component's triangles, its vertices renumbered in first-use order and re-based on `pivot`,
/// one sub-mesh per source sub-mesh it has triangles in.
pub fn build_component_model(
    model: &Model,
    triangles: &[Tri],
    component: &Component,
    pivot: [f64; 3],
    name: &str,
) -> Model {
    let mut remap: HashMap<usize, u32> = HashMap::new();
    let mut order: Vec<usize> = Vec::new();
    let mut per_sub: Vec<Vec<u32>> = vec![Vec::new(); model.sub_meshes.len()];
    for &t in &component.triangle_indices {
        let tri = triangles[t];
        for s in [tri.a, tri.b, tri.c] {
            let i = *remap.entry(s).or_insert_with(|| {
                order.push(s);
                order.len() as u32 - 1
            });
            per_sub[tri.sub_mesh].push(i);
        }
    }
    let mut out = Model { name: format!("TrailingWagon41214_{name}"), ..Model::default() };
    for &s in &order {
        for (k, p) in pivot.iter().enumerate() {
            out.positions.push((model.positions[s * 3 + k] as f64 - p) as f32);
        }
        out.normals
            .extend((0..3).map(|k| model.normals.get(s * 3 + k).copied().unwrap_or(if k == 1 { 1.0 } else { 0.0 })));
        out.uvs.extend((0..2).map(|k| model.uvs.get(s * 2 + k).copied().unwrap_or(0.0)));
    }
    for (sub, l) in per_sub.iter().enumerate() {
        if l.is_empty() {
            continue;
        }
        let src = model.sub_meshes[sub];
        out.sub_meshes.push(SubMesh {
            texture_archive: src.texture_archive,
            texture_record: src.texture_record,
            start_index: out.indices.len(),
            primitive_count: l.len() / 3,
        });
        out.indices.extend_from_slice(l);
    }
    out
}

/// TryBuild: the five pieces of the classic wagon, or the error naming what the model failed.
pub fn build_wagon_parts(model: &Model) -> Result<WagonParts, String> {
    let vertex_count = model.positions.len() / 3;
    if vertex_count != EXPECTED_VERTEX_COUNT || model.sub_meshes.len() != EXPECTED_SUBMESH_COUNT {
        return Err(format!(
            "Model 41214 topology changed (vertices={vertex_count}, submeshes={}).",
            model.sub_meshes.len()
        ));
    }
    if model.normals.len() != vertex_count * 3 || model.uvs.len() != vertex_count * 2 {
        return Err("Model 41214 did not provide complete normals and UVs.".into());
    }
    let triangles = read_triangles(model)?;
    if triangles.len() != EXPECTED_TRIANGLE_COUNT {
        return Err(format!("Model 41214 topology changed (triangles={}).", triangles.len()));
    }
    let components = build_components(model, &triangles)?;
    let p = identify_verified_parts(&components)?;
    let (wl, wr) = (p.wheel_left.bounds, p.wheel_right.bounds);
    let wheel_radius = ((wl.size[1] + wl.size[2]) * 0.25 + (wr.size[1] + wr.size[2]) * 0.25) * 0.5;
    if !(wheel_radius > 0.0) {
        return Err("Model 41214 produced an invalid wheel radius.".into());
    }
    let zero = [0.0; 3];
    Ok(WagonParts {
        body: build_component_model(model, &triangles, p.body, zero, "Body"),
        shaft_left: build_component_model(model, &triangles, p.shaft_left, zero, "ShaftLeft"),
        shaft_right: build_component_model(model, &triangles, p.shaft_right, zero, "ShaftRight"),
        wheel_left: build_component_model(model, &triangles, p.wheel_left, wl.center, "WheelLeft"),
        wheel_right: build_component_model(model, &triangles, p.wheel_right, wr.center, "WheelRight"),
        wheel_left_pivot: wl.center,
        wheel_right_pivot: wr.center,
        wheel_radius,
        bounds: bounds_of(&model.positions, 0..vertex_count),
    })
}

/// One cargo piece: the fullness it shows from, its classic model and its place in the wagon's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CargoDef {
    pub threshold: u32,
    pub model_id: u32,
    pub position: [f64; 3],
    /// x, y, z, w.
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

const fn cargo(threshold: u32, model_id: u32, position: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> CargoDef {
    CargoDef { threshold, model_id, position, rotation, scale }
}
const ONE: [f64; 3] = [1.0, 1.0, 1.0];
const NO_TURN: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const SACK: [f64; 3] = [1.4088822603225708, 1.4088822603225708, 1.4088823795318604];

/// WagonCargoVisual's twelve pieces; tiers are cumulative.
pub const CARGO_DEFINITIONS: [CargoDef; 12] = [
    cargo(
        25,
        41815,
        [-0.4324226379394531, -0.017484188079833984, -1.0604987144470215],
        [-0.050840601325035095, -0.5570908188819885, 0.02464766800403595, 0.8285273313522339],
        SACK,
    ),
    cargo(
        25,
        41815,
        [0.45854616165161133, -0.014197111129760742, -0.1106463074684143],
        [-0.05616017431020737, -0.24730263650417328, 0.006189450621604919, 0.9672896265983582],
        SACK,
    ),
    cargo(50, 41817, [-0.5439999103546143, 0.03000009059906006, -0.10999998450279236], NO_TURN, ONE),
    cargo(50, 41821, [-0.4440000057220459, 0.3089999556541443, -1.1030000448226929], NO_TURN, ONE),
    cargo(50, 41822, [0.5290000438690186, 0.20299994945526123, -1.3799999952316284], NO_TURN, ONE),
    cargo(
        75,
        41824,
        [-0.7549999952316284, 0.40599995851516724, -0.3100000023841858],
        [0.0, 0.7444443106651306, 0.0, 0.6676845550537109],
        ONE,
    ),
    cargo(
        75,
        41825,
        [0.6460000276565552, 0.3539999723434448, -0.3149999976158142],
        [0.0, 0.11213237792253494, 0.0, 0.9936932921409607],
        ONE,
    ),
    cargo(75, 41826, [-0.14399999380111694, 0.4589999318122864, -0.2720000147819519], NO_TURN, ONE),
    cargo(90, 41827, [-0.43400001525878906, 0.5889999270439148, -1.2999999523162842], NO_TURN, ONE),
    cargo(90, 41828, [0.5529999732971191, 0.8370000720024109, -1.4609999656677246], NO_TURN, ONE),
    cargo(
        90,
        41829,
        [0.5299999713897705, 0.6119999289512634, -0.33399999141693115],
        NO_TURN,
        [0.5192000269889832, 0.5192000269889832, 0.5192000269889832],
    ),
    cargo(
        90,
        41830,
        [0.550000011920929, 0.8439999222755432, -0.7860000133514404],
        [-0.0019527215044945478, -0.011217683553695679, 0.0041197012178599834, 0.9999266862869263],
        ONE,
    ),
];

/// The object name the mod gives a piece: Cargo_{threshold}_{ordinal:00}_Model_{id}.
pub fn cargo_piece_name(def: &CargoDef, ordinal: usize) -> String {
    format!("Cargo_{}_{ordinal:02}_Model_{}", def.threshold, def.model_id)
}

/// ApplyTier: the pieces that show at a tier - every piece whose threshold the tier reaches.
pub fn cargo_pieces_shown(tier: f64) -> Vec<&'static CargoDef> {
    CARGO_DEFINITIONS.iter().filter(|d| tier >= d.threshold as f64).collect()
}
