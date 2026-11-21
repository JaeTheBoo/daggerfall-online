//! A Unity prefab, instantiated (`src/world/prefabNode.js`): the node tree Come Sail Away's C# walks by name. A node is a
//! GameObject and its Transform in one, its components the extractor's plain records (`prefabs.json`), each instance
//! holding its own copy so a runtime edit touches that boat alone.
//!
//! The Unity rules kept, bit for bit with the JS: a child's world matrix is its parent's times T * R * S (column-major,
//! each element stored as an f32 as the JS's `Float32Array`s store it); `active_in_hierarchy` is `active_self` on the
//! node and every ancestor; `component_in_children` searches depth first, this node first, and only active nodes;
//! children keep their order and a new one goes last; `set_parent_keep_world` keeps the world place and turn and
//! re-derives the local scale as Unity's Transform.SetWorldRotationAndScale does.
//!
//! **Departure:** the nodes live in one arena ([`PrefabTree`]) addressed by [`NodeId`], where the JS links objects. The
//! JS keeps each node's world matrix and turn while they read the same; the arena makes them again on each ask, which
//! is the same product of the same values. A node is never freed: a boat removed leaves its nodes unreachable.

use serde_json::Value;

use crate::mat::{multiply, Mat4};
use crate::poi::js::hypot;

/// A node's index in its [`PrefabTree`].
pub type NodeId = usize;
pub type V3 = [f64; 3];
pub type Quat = [f64; 4];

pub const IDENTITY: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// One GameObject and its Transform.
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub active_self: bool,
    pub layer: i64,
    pub tag: i64,
    pub local_position: V3,
    pub local_rotation: Quat,
    pub local_scale: V3,
    /// The component records, each the node's own copy (`{ "type": ..., ... }`).
    pub components: Vec<Value>,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    /// On a top node, its tree's shape stamp ([`PrefabTree::shape_stamp`]).
    tree_stamp: u64,
    /// On a top node, its tree's switches' stamp ([`PrefabTree::switch_stamp`]).
    tree_switch: u64,
    /// The root of the prefab instance the node came from.
    pub prefab_root: Option<NodeId>,
}

impl Node {
    pub fn new(name: &str) -> Node {
        Node {
            name: name.to_string(),
            active_self: true,
            layer: 0,
            tag: 0,
            local_position: [0.0; 3],
            local_rotation: [0.0, 0.0, 0.0, 1.0],
            local_scale: [1.0; 3],
            components: Vec::new(),
            parent: None,
            children: Vec::new(),
            tree_stamp: 0,
            tree_switch: 0,
            prefab_root: None,
        }
    }
    /// `getComponent(type)`: the first component of that type.
    pub fn component(&self, ty: &str) -> Option<&Value> {
        self.components.iter().find(|c| c["type"] == ty)
    }
    pub fn component_mut(&mut self, ty: &str) -> Option<&mut Value> {
        self.components.iter_mut().find(|c| c["type"] == ty)
    }
    /// The index in `components` of the first component of that type.
    pub fn component_index(&self, ty: &str) -> Option<usize> {
        self.components.iter().position(|c| c["type"] == ty)
    }
}

/// `src/world/quat.js quatToMat4` scaled and placed (`mat4FromQuatPosScale`): each rotation element made in f64 and stored as an
/// f32, then that f32 times the scale stored again.
pub fn mat4_from_quat_pos_scale(q: Quat, p: V3, s: V3) -> Mat4 {
    let [x, y, z, w] = q;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    #[rustfmt::skip]
    let r = [
        1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy), 0.0,
        2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx), 0.0,
        2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy), 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    let mut m = r.map(|v: f64| v as f32);
    for c in 0..3 {
        for k in 0..3 {
            m[c * 4 + k] = (m[c * 4 + k] as f64 * s[c]) as f32;
        }
    }
    m[12] = p[0] as f32;
    m[13] = p[1] as f32;
    m[14] = p[2] as f32;
    m
}

/// `src/world/quat.js mat4FromQuatPos`: the rotation and the place, no scale.
pub fn mat4_from_quat_pos(q: Quat, p: V3) -> Mat4 {
    mat4_from_quat_pos_scale(q, p, [1.0; 3])
}

/// `quatMultiply(a, b)`.
pub fn quat_multiply(a: Quat, b: Quat) -> Quat {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// `quatRotate(q, v)` (quatRotateInto's order).
pub fn quat_rotate(q: Quat, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let (uv0, uv1, uv2) = (y * v[2] - z * v[1], z * v[0] - x * v[2], x * v[1] - y * v[0]);
    let (uuv0, uuv1, uuv2) = (y * uv2 - z * uv1, z * uv0 - x * uv2, x * uv1 - y * uv0);
    [v[0] + 2.0 * (w * uv0 + uuv0), v[1] + 2.0 * (w * uv1 + uuv1), v[2] + 2.0 * (w * uv2 + uuv2)]
}

fn quat_inverse(q: Quat) -> Quat {
    let n = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
    [-q[0] / n, -q[1] / n, -q[2] / n, q[3] / n]
}

fn normalize_quat(q: Quat) -> Quat {
    let l = hypot(&q);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
}

/// 3x3 matrices row by row: `[m00 m01 m02 m10 m11 m12 m20 m21 m22]`.
type M3 = [f64; 9];

/// The rotation-and-scale block of a column-major 4x4 (`rs3`).
fn rs3(m: &Mat4) -> M3 {
    [m[0], m[4], m[8], m[1], m[5], m[9], m[2], m[6], m[10]].map(|v| v as f64)
}
fn mul3(a: &M3, b: &M3) -> M3 {
    let mut o = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    o
}
/// `inv3`: a singular matrix inverts to zeros, never NaN.
fn inv3(a: &M3) -> M3 {
    let [a00, a01, a02, a10, a11, a12, a20, a21, a22] = *a;
    let (c00, c01, c02) = (a11 * a22 - a12 * a21, a12 * a20 - a10 * a22, a10 * a21 - a11 * a20);
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    if det == 0.0 || det.is_nan() {
        return [0.0; 9];
    }
    let k = 1.0 / det;
    [
        c00 * k,
        (a02 * a21 - a01 * a22) * k,
        (a01 * a12 - a02 * a11) * k,
        c01 * k,
        (a00 * a22 - a02 * a20) * k,
        (a02 * a10 - a00 * a12) * k,
        c02 * k,
        (a01 * a20 - a00 * a21) * k,
        (a00 * a11 - a01 * a10) * k,
    ]
}

fn arr<const N: usize>(v: &Value, default: [f64; N]) -> [f64; N] {
    let mut out = default;
    if let Some(a) = v.as_array() {
        for (k, o) in out.iter_mut().enumerate() {
            if let Some(x) = a.get(k).and_then(Value::as_f64) {
                *o = x;
            }
        }
    }
    out
}

/// Every prefab node of a scene: the boats' trees, their fittings and their grafts.
#[derive(Clone, Debug, Default)]
pub struct PrefabTree {
    pub nodes: Vec<Node>,
    /// The one count every stamp is drawn from, so no bump repeats a value any stamp has had.
    shape_count: u64,
    /// An instance root's nodes by prefab path (`prefabPaths`), by the root's id.
    paths: std::collections::HashMap<NodeId, std::collections::HashMap<String, NodeId>>,
}

impl PrefabTree {
    pub fn new() -> PrefabTree {
        PrefabTree::default()
    }
    /// A new node, hung under nothing.
    pub fn add(&mut self, node: Node) -> NodeId {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    pub fn node(&self, n: NodeId) -> &Node {
        &self.nodes[n]
    }
    pub fn node_mut(&mut self, n: NodeId) -> &mut Node {
        &mut self.nodes[n]
    }

    /// The top node of `n`'s tree (`topOf`).
    pub fn top_of(&self, n: NodeId) -> NodeId {
        let mut r = n;
        while let Some(p) = self.nodes[r].parent {
            r = p;
        }
        r
    }
    fn reshaped(&mut self, n: NodeId) {
        let t = self.top_of(n);
        self.shape_count += 1;
        self.nodes[t].tree_stamp = self.shape_count;
    }
    /// `prefabShapeStamp`: another value once a node of `n`'s tree is hung elsewhere, one is hung in it, or one of its
    /// nodes is given a component; the same while only other trees change. A tree never reshaped reads 0.
    pub fn shape_stamp(&self, n: NodeId) -> u64 {
        self.nodes[self.top_of(n)].tree_stamp
    }
    /// `prefabSwitchStamp`: bumped by every `set_active` that turns a node of the tree on or off.
    pub fn switch_stamp(&self, n: NodeId) -> u64 {
        self.nodes[self.top_of(n)].tree_switch
    }

    /// Unity's SetParent(parent, false): the local transform is kept. A parent that is the node or one of its own is
    /// refused (the JS throws; here an Err, before anything moves).
    pub fn set_parent(&mut self, n: NodeId, parent: Option<NodeId>) -> Result<(), String> {
        let mut p = parent;
        while let Some(q) = p {
            if q == n {
                return Err(format!(
                    "PrefabNode.setParent: '{}' cannot hang under itself or a node of its own ('{}')",
                    self.nodes[n].name,
                    self.nodes[parent.unwrap_or(n)].name
                ));
            }
            p = self.nodes[q].parent;
        }
        let left = self.top_of(n);
        if let Some(old) = self.nodes[n].parent {
            let kids = &mut self.nodes[old].children;
            if let Some(i) = kids.iter().position(|&c| c == n) {
                kids.remove(i);
            }
        }
        self.nodes[n].parent = parent;
        if let Some(p) = parent {
            self.nodes[p].children.push(n);
        }
        self.reshaped(left);
        self.reshaped(n);
        Ok(())
    }

    /// `transform.parent = parent` (SetParent with worldPositionStays).
    pub fn set_parent_keep_world(&mut self, n: NodeId, parent: Option<NodeId>) -> Result<(), String> {
        let world_position = self.position(n);
        let world_rotation = self.rotation(n);
        let world_rs = rs3(&self.world_matrix(n));
        self.set_parent(n, parent)?;
        self.set_rotation(n, world_rotation);
        self.set_position(n, world_position);
        self.nodes[n].local_scale = [1.0; 3];
        let m = mul3(&inv3(&rs3(&self.world_matrix(n))), &world_rs);
        self.nodes[n].local_scale = [m[0], m[4], m[8]];
        Ok(())
    }

    /// T * R * S of the node alone (`localMatrix`).
    pub fn local_matrix(&self, n: NodeId) -> Mat4 {
        let o = &self.nodes[n];
        mat4_from_quat_pos_scale(o.local_rotation, o.local_position, o.local_scale)
    }
    /// The node's matrix in its root's frame, the root's own transform included (`worldMatrix`).
    pub fn world_matrix(&self, n: NodeId) -> Mat4 {
        let local = self.local_matrix(n);
        match self.nodes[n].parent {
            Some(p) => multiply(&self.world_matrix(p), &local),
            None => local,
        }
    }
    /// Transform.position: the node's origin in its root's frame.
    pub fn position(&self, n: NodeId) -> V3 {
        let m = self.world_matrix(n);
        [m[12] as f64, m[13] as f64, m[14] as f64]
    }
    pub fn set_position(&mut self, n: NodeId, p: V3) {
        self.nodes[n].local_position = match self.nodes[n].parent {
            Some(q) => self.inverse_transform_point(q, p),
            None => p,
        };
    }
    /// Transform.rotation: the local rotations multiplied down from the root.
    pub fn rotation(&self, n: NodeId) -> Quat {
        let q = self.nodes[n].local_rotation;
        match self.nodes[n].parent {
            Some(p) => quat_multiply(self.rotation(p), q),
            None => q,
        }
    }
    pub fn set_rotation(&mut self, n: NodeId, q: Quat) {
        self.nodes[n].local_rotation = match self.nodes[n].parent {
            Some(p) => normalize_quat(quat_multiply(quat_inverse(self.rotation(p)), q)),
            None => q,
        };
    }
    /// Transform.lossyScale over a world matrix already in hand (`lossyScaleOf`).
    pub fn lossy_scale_of(&self, n: NodeId, world: &Mat4) -> V3 {
        let r = mat4_from_quat_pos_scale(self.rotation(n), [0.0; 3], [1.0; 3]);
        let (r, w) = (r.map(|v| v as f64), world.map(|v| v as f64));
        [
            r[0] * w[0] + r[1] * w[1] + r[2] * w[2],
            r[4] * w[4] + r[5] * w[5] + r[6] * w[6],
            r[8] * w[8] + r[9] * w[9] + r[10] * w[10],
        ]
    }
    pub fn lossy_scale(&self, n: NodeId) -> V3 {
        self.lossy_scale_of(n, &self.world_matrix(n))
    }
    /// Transform.InverseTransformPoint: a point in the root's frame, in the node's.
    pub fn inverse_transform_point(&self, n: NodeId, p: V3) -> V3 {
        let m = self.world_matrix(n);
        let inv = inv3(&rs3(&m));
        let d = [p[0] - m[12] as f64, p[1] - m[13] as f64, p[2] - m[14] as f64];
        [
            inv[0] * d[0] + inv[1] * d[1] + inv[2] * d[2],
            inv[3] * d[0] + inv[4] * d[1] + inv[5] * d[2],
            inv[6] * d[0] + inv[7] * d[1] + inv[8] * d[2],
        ]
    }
    /// Transform.InverseTransformVector: rotation and scale undone, no place.
    pub fn inverse_transform_vector(&self, n: NodeId, v: V3) -> V3 {
        let inv = inv3(&rs3(&self.world_matrix(n)));
        [
            inv[0] * v[0] + inv[1] * v[1] + inv[2] * v[2],
            inv[3] * v[0] + inv[4] * v[1] + inv[5] * v[2],
            inv[6] * v[0] + inv[7] * v[1] + inv[8] * v[2],
        ]
    }
    /// A point in the node's frame, in its root's (`transformPoint`).
    pub fn transform_point(&self, n: NodeId, p: V3) -> V3 {
        let m = self.world_matrix(n).map(|v| v as f64);
        [
            m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
            m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
            m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
        ]
    }
    /// Transform.forward: the node's rotation of +Z.
    pub fn forward(&self, n: NodeId) -> V3 {
        quat_rotate(self.rotation(n), [0.0, 0.0, 1.0])
    }

    /// GameObject.SetActive: a switch that changes what the node reads stamps its tree's switches.
    pub fn set_active(&mut self, n: NodeId, on: bool) {
        if self.nodes[n].active_self != on {
            self.nodes[n].active_self = on;
            let t = self.top_of(n);
            self.shape_count += 1;
            self.nodes[t].tree_switch = self.shape_count;
        }
    }
    pub fn active_in_hierarchy(&self, n: NodeId) -> bool {
        let mut at = Some(n);
        while let Some(k) = at {
            if !self.nodes[k].active_self {
                return false;
            }
            at = self.nodes[k].parent;
        }
        true
    }

    /// `addComponent`: the component goes last, and the node's tree is reshaped. Answers its index.
    pub fn add_component(&mut self, n: NodeId, c: Value) -> usize {
        self.nodes[n].components.push(c);
        self.reshaped(n);
        self.nodes[n].components.len() - 1
    }
    /// `getComponentInChildren`: depth first, this node first, only on active nodes. Answers the node and the
    /// component's index on it.
    pub fn component_in_children(&self, n: NodeId, ty: &str) -> Option<(NodeId, usize)> {
        if !self.active_in_hierarchy(n) {
            return None;
        }
        self.find_active(n, ty)
    }
    fn find_active(&self, n: NodeId, ty: &str) -> Option<(NodeId, usize)> {
        if let Some(i) = self.nodes[n].component_index(ty) {
            return Some((n, i));
        }
        self.nodes[n].children.iter().filter(|&&c| self.nodes[c].active_self).find_map(|&c| self.find_active(c, ty))
    }
    /// `getComponentsInChildren`: every one, in the same order.
    pub fn components_in_children(&self, n: NodeId, ty: &str) -> Vec<(NodeId, usize)> {
        let mut out = Vec::new();
        if self.active_in_hierarchy(n) {
            self.collect_active(n, ty, &mut out);
        }
        out
    }
    fn collect_active(&self, n: NodeId, ty: &str, out: &mut Vec<(NodeId, usize)>) {
        for (i, c) in self.nodes[n].components.iter().enumerate() {
            if c["type"] == ty {
                out.push((n, i));
            }
        }
        for &c in &self.nodes[n].children {
            if self.nodes[c].active_self {
                self.collect_active(c, ty, out);
            }
        }
    }

    /// The node whose slash-joined names from `n` are `path` (`""` is `n`).
    pub fn find(&self, n: NodeId, path: &str) -> Option<NodeId> {
        if path.is_empty() {
            return Some(n);
        }
        let mut at = n;
        for part in path.split('/') {
            at = *self.nodes[at].children.iter().find(|&&c| self.nodes[c].name == part)?;
        }
        Some(at)
    }
    /// The node's path from `root` (Unity's AnimationUtility path: the root's own name not included).
    pub fn path_from(&self, n: NodeId, root: NodeId) -> String {
        let mut parts = Vec::new();
        let mut at = Some(n);
        while let Some(k) = at {
            if k == root {
                break;
            }
            parts.push(self.nodes[k].name.as_str());
            at = self.nodes[k].parent;
        }
        parts.reverse();
        parts.join("/")
    }
    /// Every node of the subtree, depth first, `n` first.
    pub fn walk(&self, n: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![n];
        while let Some(k) = stack.pop() {
            out.push(k);
            stack.extend(self.nodes[k].children.iter().rev());
        }
        out
    }

    /// `instantiatePrefab`: a prefab's tree (prefabs.json's `prefabs[id]`) as nodes, each component its own copy of
    /// the shared record it indexes. Answers the root.
    pub fn instantiate(&mut self, tree: &Value, components: &[Value]) -> NodeId {
        let mut by_path = std::collections::HashMap::new();
        let name = tree["name"].as_str().unwrap_or("").to_string();
        let root = self.build(tree, components, name, &mut by_path);
        for n in self.walk(root) {
            self.nodes[n].prefab_root = Some(root);
        }
        self.paths.insert(root, by_path);
        root
    }
    fn build(
        &mut self,
        t: &Value,
        components: &[Value],
        path: String,
        by_path: &mut std::collections::HashMap<String, NodeId>,
    ) -> NodeId {
        let mut node = Node::new(t["name"].as_str().unwrap_or(""));
        node.active_self = t["active"].as_bool().unwrap_or(true);
        node.layer = t["layer"].as_i64().unwrap_or(0);
        node.tag = t["tag"].as_i64().unwrap_or(0);
        node.local_position = arr(&t["position"], [0.0; 3]);
        node.local_rotation = arr(&t["rotation"], [0.0, 0.0, 0.0, 1.0]);
        node.local_scale = arr(&t["scale"], [1.0; 3]);
        node.components = t["components"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| i.as_u64().and_then(|i| components.get(i as usize)).cloned().unwrap_or(Value::Null))
            .collect();
        let id = self.add(node);
        by_path.entry(path.clone()).or_insert(id);
        for ch in t["children"].as_array().into_iter().flatten() {
            let child_path = format!("{path}/{}", ch["name"].as_str().unwrap_or(""));
            let c = self.build(ch, components, child_path, by_path);
            let _ = self.set_parent(c, Some(id));
        }
        id
    }

    /// `resolveNodePointer`: a component's `{ node: path }` pointer as the node of `n`'s own instance it names.
    pub fn resolve_node_pointer(&self, n: NodeId, pointer: &Value) -> Option<NodeId> {
        let path = pointer.get("node")?.as_str()?;
        let root = self.nodes[n].prefab_root?;
        self.paths.get(&root)?.get(path).copied()
    }
}

/// `src/world/prefabColliders.js invertAffine`: the inverse of an affine column-major matrix in f64, None when singular.
pub fn invert_affine(m: &Mat4) -> Option<[f64; 16]> {
    let m = m.map(|v| v as f64);
    let (a00, a10, a20, a01, a11, a21, a02, a12, a22) = (m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]);
    let (c00, c01, c02) = (a11 * a22 - a12 * a21, a12 * a20 - a10 * a22, a10 * a21 - a11 * a20);
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let k = 1.0 / det;
    let (i00, i01, i02) = (c00 * k, (a02 * a21 - a01 * a22) * k, (a01 * a12 - a02 * a11) * k);
    let (i10, i11, i12) = (c01 * k, (a00 * a22 - a02 * a20) * k, (a02 * a10 - a00 * a12) * k);
    let (i20, i21, i22) = (c02 * k, (a01 * a20 - a00 * a21) * k, (a00 * a11 - a01 * a10) * k);
    let (tx, ty, tz) = (m[12], m[13], m[14]);
    Some([
        i00,
        i10,
        i20,
        0.0,
        i01,
        i11,
        i21,
        0.0,
        i02,
        i12,
        i22,
        0.0,
        -(i00 * tx + i01 * ty + i02 * tz),
        -(i10 * tx + i11 * ty + i12 * tz),
        -(i20 * tx + i21 * ty + i22 * tz),
        1.0,
    ])
}

/// `src/world/mat4.js multiply(a, b)` over operands already in f64 (an inverse is a plain array in the JS), stored as f32.
pub fn multiply64(a: &[f64; 16], b: &[f64; 16]) -> Mat4 {
    let mut r = [0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0f64;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[col * 4 + k];
            }
            r[col * 4 + row] = sum as f32;
        }
    }
    r
}

/// `src/world/quat.js quatAngleAxis(deg, axis)`: the axis normalised (a zero axis turns about nothing), V8's fdlibm sin and cos.
pub fn quat_angle_axis(deg: f64, axis: V3) -> Quat {
    let l = hypot(&axis);
    let a = if l > 0.0 { [axis[0] / l, axis[1] / l, axis[2] / l] } else { [0.0; 3] };
    let h = (deg * std::f64::consts::PI) / 180.0 / 2.0;
    let s = libm::sin(h);
    [a[0] * s, a[1] * s, a[2] * s, libm::cos(h)]
}
