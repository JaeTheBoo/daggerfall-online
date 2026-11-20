//! The UV editor's hands (`src/poi/uv/uvEdit.js`): what is selected, what a press does, and every step back, over one
//! part's mesh, one material's faces at a time. dfo-ui-world's `poi::uv` draws it and hands it the presses.
//!
//! - Four ways to select: a UV vertex, an edge (a face's side as the picture shows it), a face, an island; a click the
//!   nearest within reach (or the face under it), `add` toggling, a box everything inside it.
//! - The tools over the selection (the whole material when nothing is selected): move, turn, size, flip; seams marked
//!   and cleared; unwrap; project; pack; fit; the texel density read and set.
//! - Every tool is one step of the editor's own undo, which keeps only what each step changed; a drag is one step.
//! - The result ([`UvEdit::result`]): the part's mesh made again.

use super::unwrap_client::{Laid, UnwrapJob};
use super::uv_mesh::{
    corners_of, edge_key, mesh_from_session, pack_islands, project_box, project_cylinder, project_planar,
    project_sphere, set_seam, set_texel_density, texel_density, transform_corners, unwrap_lscm, uv_bounds, uv_centre,
    uv_islands_of, uv_vertices, UnwrapOpts, UvSession, UvTransform, UvVertices,
};
use super::{js::hypot, PoiMesh};
use std::collections::HashSet;

/// The steps the undo keeps.
pub const UV_UNDO_DEPTH: usize = 100;
/// The bytes the steps may hold between them; the oldest let go past it (the latest is always kept).
pub const UV_UNDO_BYTES: usize = 128 * 1024 * 1024;

/// What a press selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UvMode {
    Vertex,
    Edge,
    Face,
    Island,
}
pub const UV_MODES: [UvMode; 4] = [UvMode::Vertex, UvMode::Edge, UvMode::Face, UvMode::Island];

/// A projection: planar along an axis, box, cylindrical or spherical (the curved ones about the selection's centre).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    X,
    Y,
    Z,
    Box,
    Cylinder,
    Sphere,
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    hypot(&[p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dy)])
}
fn in_tri(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let s1 = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let s2 = (c[0] - b[0]) * (p[1] - b[1]) - (c[1] - b[1]) * (p[0] - b[0]);
    let s3 = (a[0] - c[0]) * (p[1] - c[1]) - (a[1] - c[1]) * (p[0] - c[0]);
    (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
}

/// A set kept in the order its members came (the JS Set's iteration order).
#[derive(Debug, Clone, Default, PartialEq)]
struct Sel {
    order: Vec<usize>,
    has: HashSet<usize>,
}
impl Sel {
    fn add(&mut self, x: usize) {
        if self.has.insert(x) {
            self.order.push(x);
        }
    }
    fn remove(&mut self, x: usize) {
        if self.has.remove(&x) {
            self.order.retain(|&y| y != x);
        }
    }
}

/// One step: the corners it moved and their UVs on the other side of it, and the seams to mark (`add`) and clear
/// (`del`) when it is next applied.
#[derive(Debug, Clone)]
struct Step {
    corners: Vec<usize>,
    uv: Vec<f64>,
    add: Vec<(u32, u32)>,
    del: Vec<(u32, u32)>,
}
fn bytes_of(e: &Step) -> usize {
    e.corners.len() * 4 + e.uv.len() * 8 + 64 * (e.add.len() + e.del.len() + 1)
}

/// The UV editor over one part's mesh.
#[derive(Debug, Clone)]
pub struct UvEdit {
    pub session: UvSession,
    mesh: PoiMesh,
    mode: UvMode,
    shown_sub: usize,
    sel: Sel,
    undo: Vec<Step>,
    redo: Vec<Step>,
    drag_start: Option<(Vec<usize>, [f64; 2])>,
    gen: u64,
    uv_gen: u64,
    busy: bool,
    topo: Option<(u64, usize, UvVertices)>,
    kept: Vec<f64>,
    held: usize,
    dropped: bool,
    undo_bytes: usize,
}

impl UvEdit {
    /// The editor over `mesh`, showing submesh `sub`, its undo bounded by `undo_bytes`.
    pub fn new(mesh: &PoiMesh, sub: usize, undo_bytes: usize) -> UvEdit {
        let session = UvSession::new(mesh, 1e-5);
        let kept = session.corner_uv.clone();
        UvEdit {
            session,
            mesh: mesh.clone(),
            mode: UvMode::Face,
            shown_sub: sub,
            sel: Sel::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            drag_start: None,
            gen: 0,
            uv_gen: 0,
            busy: false,
            topo: None,
            kept,
            held: 0,
            dropped: false,
            undo_bytes,
        }
    }

    /// The faces of the material shown.
    pub fn faces(&self) -> Vec<usize> {
        (0..self.session.faces).filter(|&f| self.session.tri_sub[f] as usize == self.shown_sub).collect()
    }
    fn uv(&self, c: usize) -> [f64; 2] {
        [self.session.corner_uv[c * 2], self.session.corner_uv[c * 2 + 1]]
    }
    /// The UV vertices and islands, read once for each change of the UVs.
    fn topo(&mut self) -> &UvVertices {
        let fresh = matches!(&self.topo, Some((g, s, _)) if *g == self.uv_gen && *s == self.shown_sub);
        if !fresh {
            let faces = self.faces();
            self.topo = Some((self.uv_gen, self.shown_sub, uv_vertices(&self.session, Some(&faces))));
        }
        &self.topo.as_ref().expect("just read").2
    }
    fn island_of(&mut self, f: usize) -> Vec<usize> {
        let t = self.topo();
        let i = t.island_of[f];
        if i >= 0 {
            t.islands[i as usize].clone()
        } else {
            vec![f]
        }
    }

    /// One step from what changed since `kept`: the corners in `within` (every corner when None) whose UVs differ,
    /// and the seams marked and cleared. Answers whether there was one.
    fn record(&mut self, within: Option<&[usize]>, marked: Vec<(u32, u32)>, cleared: Vec<(u32, u32)>) -> bool {
        let s = &self.session;
        let differs =
            |c: usize| s.corner_uv[c * 2] != self.kept[c * 2] || s.corner_uv[c * 2 + 1] != self.kept[c * 2 + 1];
        let cs: Vec<usize> = match within {
            Some(w) => w.iter().copied().filter(|&c| differs(c)).collect(),
            None => (0..s.faces * 3).filter(|&c| differs(c)).collect(),
        };
        if cs.is_empty() && marked.is_empty() && cleared.is_empty() {
            return false;
        }
        let mut seen = HashSet::new();
        let corners: Vec<usize> = cs.into_iter().filter(|c| seen.insert(*c)).collect();
        let mut was = vec![0f64; corners.len() * 2];
        for (i, &c) in corners.iter().enumerate() {
            was[i * 2] = self.kept[c * 2];
            was[i * 2 + 1] = self.kept[c * 2 + 1];
            self.kept[c * 2] = self.session.corner_uv[c * 2];
            self.kept[c * 2 + 1] = self.session.corner_uv[c * 2 + 1];
        }
        let e = Step { corners, uv: was, add: cleared, del: marked };
        for r in self.redo.drain(..) {
            self.held -= bytes_of(&r);
        }
        self.held += bytes_of(&e);
        self.undo.push(e);
        while self.undo.len() > UV_UNDO_DEPTH || (self.held > self.undo_bytes && self.undo.len() > 1) {
            let old = self.undo.remove(0);
            self.held -= bytes_of(&old);
            self.dropped = true;
        }
        self.uv_gen += 1;
        self.gen += 1;
        true
    }
    /// A step applied, undone or redone alike: its corners and the session swap UVs, its seams marked and cleared.
    fn swap(&mut self, e: &mut Step) {
        for i in 0..e.corners.len() {
            for h in 0..2 {
                let a = e.corners[i] * 2 + h;
                let was = self.session.corner_uv[a];
                self.session.corner_uv[a] = e.uv[i * 2 + h];
                self.kept[a] = e.uv[i * 2 + h];
                e.uv[i * 2 + h] = was;
            }
        }
        for k in &e.del {
            self.session.seams.remove(k);
        }
        for k in &e.add {
            self.session.seams.insert(*k);
        }
        std::mem::swap(&mut e.add, &mut e.del);
        self.uv_gen += 1;
        self.gen += 1;
    }
    fn step(&mut self, within: Option<Vec<usize>>, f: impl FnOnce(&mut UvSession)) -> bool {
        if self.busy {
            return false;
        }
        f(&mut self.session);
        self.record(within.as_deref(), vec![], vec![])
    }

    pub fn generation(&self) -> u64 {
        self.gen
    }
    pub fn mode(&self) -> UvMode {
        self.mode
    }
    pub fn set_mode(&mut self, m: UvMode) {
        if m != self.mode {
            self.mode = m;
            self.sel = Sel::default();
            self.gen += 1;
        }
    }
    pub fn submesh(&self) -> usize {
        self.shown_sub
    }
    pub fn set_submesh(&mut self, n: usize) {
        if n < self.session.submeshes && n != self.shown_sub {
            self.shown_sub = n;
            self.sel = Sel::default();
            self.gen += 1;
        }
    }
    /// The selection: corners (vertex), face * 3 + side (edge), faces (face, island), in the order they came.
    pub fn selection(&self) -> Vec<usize> {
        self.sel.order.clone()
    }
    /// The faces the selection stands on (the whole material when nothing is selected).
    pub fn selected_faces(&self) -> Vec<usize> {
        if self.sel.order.is_empty() {
            return self.faces();
        }
        let mut out = Sel::default();
        match self.mode {
            UvMode::Face | UvMode::Island => self.sel.order.iter().for_each(|&f| out.add(f)),
            UvMode::Edge | UvMode::Vertex => self.sel.order.iter().for_each(|&e| out.add(e / 3)),
        }
        out.order
    }
    /// The corners a tool moves: every corner sharing a UV vertex with the selection (or the whole material).
    pub fn selected_corners(&mut self) -> Vec<usize> {
        if self.sel.order.is_empty() {
            return corners_of(&self.faces());
        }
        let (mode, sel) = (self.mode, self.sel.order.clone());
        let t = self.topo();
        let mut seen = vec![false; t.start.len() - 1];
        let mut out = Vec::new();
        let mut add_vertex = |c: usize| {
            let v = t.vert_of[c];
            if v < 0 || seen[v as usize] {
                return;
            }
            seen[v as usize] = true;
            out.extend_from_slice(&t.corners[t.start[v as usize]..t.start[v as usize + 1]]);
        };
        match mode {
            UvMode::Vertex => sel.iter().for_each(|&c| add_vertex(c)),
            UvMode::Edge => {
                for &e in &sel {
                    let (f, i) = (e / 3, e % 3);
                    add_vertex(f * 3 + i);
                    add_vertex(f * 3 + (i + 1) % 3);
                }
            }
            _ => {
                for &f in &sel {
                    for k in 0..3 {
                        add_vertex(f * 3 + k);
                    }
                }
            }
        }
        out
    }
    pub fn clear(&mut self) {
        if !self.sel.order.is_empty() {
            self.sel = Sel::default();
            self.gen += 1;
        }
    }
    pub fn select_all(&mut self) {
        self.sel = Sel::default();
        let faces = self.faces();
        match self.mode {
            UvMode::Vertex => corners_of(&faces).into_iter().for_each(|c| self.sel.add(c)),
            UvMode::Edge => faces.iter().for_each(|&f| (0..3).for_each(|i| self.sel.add(f * 3 + i))),
            _ => faces.iter().for_each(|&f| self.sel.add(f)),
        }
        self.gen += 1;
    }

    /// A click at (u, v): the nearest thing of the mode within `reach`, or the face under it; `add` toggles it in
    /// the selection. Answers what was hit.
    pub fn pick(&mut self, u: f64, v: f64, reach: f64, add: bool) -> Option<usize> {
        let p = [u, v];
        let faces = self.faces();
        let mut hit = None;
        match self.mode {
            UvMode::Vertex => {
                let mut best = reach;
                for c in corners_of(&faces) {
                    let q = self.uv(c);
                    let d = hypot(&[q[0] - u, q[1] - v]);
                    if d <= best {
                        best = d;
                        hit = Some(c);
                    }
                }
            }
            UvMode::Edge => {
                let mut best = reach;
                for &f in &faces {
                    for i in 0..3 {
                        let d = seg_dist(p, self.uv(f * 3 + i), self.uv(f * 3 + (i + 1) % 3));
                        if d <= best {
                            best = d;
                            hit = Some(f * 3 + i);
                        }
                    }
                }
            }
            _ => {
                hit = faces.iter().copied().find(|&f| in_tri(p, self.uv(f * 3), self.uv(f * 3 + 1), self.uv(f * 3 + 2)))
            }
        }
        let items = match hit {
            None => vec![],
            Some(h) if self.mode == UvMode::Island => self.island_of(h),
            Some(h) => vec![h],
        };
        if !add {
            self.sel = Sel::default();
        }
        let all = !items.is_empty() && items.iter().all(|x| self.sel.has.contains(x));
        for x in items {
            if add && all {
                self.sel.remove(x);
            } else {
                self.sel.add(x);
            }
        }
        self.gen += 1;
        hit
    }
    /// A box: every vertex inside it, every edge wholly inside, every face (or island) whose centre is inside.
    pub fn box_select(&mut self, u0: f64, v0: f64, u1: f64, v1: f64, add: bool) {
        let (a0, a1) = (u0.min(u1), u0.max(u1));
        let (b0, b1) = (v0.min(v1), v0.max(v1));
        let inside = |q: [f64; 2]| q[0] >= a0 && q[0] <= a1 && q[1] >= b0 && q[1] <= b1;
        if !add {
            self.sel = Sel::default();
        }
        let faces = self.faces();
        match self.mode {
            UvMode::Vertex => {
                for c in corners_of(&faces) {
                    if inside(self.uv(c)) {
                        self.sel.add(c);
                    }
                }
            }
            UvMode::Edge => {
                for &f in &faces {
                    for i in 0..3 {
                        if inside(self.uv(f * 3 + i)) && inside(self.uv(f * 3 + (i + 1) % 3)) {
                            self.sel.add(f * 3 + i);
                        }
                    }
                }
            }
            mode => {
                let topo = if mode == UvMode::Island { Some(self.topo().clone()) } else { None };
                let mut taken = vec![false; topo.as_ref().map_or(0, |t| t.islands.len())];
                for &f in &faces {
                    let (a, b, c) = (self.uv(f * 3), self.uv(f * 3 + 1), self.uv(f * 3 + 2));
                    if !inside([(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0]) {
                        continue;
                    }
                    let Some(t) = &topo else {
                        self.sel.add(f);
                        continue;
                    };
                    let i = t.island_of[f];
                    if i < 0 {
                        self.sel.add(f);
                        continue;
                    }
                    if taken[i as usize] {
                        continue;
                    }
                    taken[i as usize] = true;
                    t.islands[i as usize].iter().for_each(|&g| self.sel.add(g));
                }
            }
        }
        self.gen += 1;
    }

    /// The selection's centre (the tools' pivot).
    pub fn pivot(&mut self) -> [f64; 2] {
        let cs = self.selected_corners();
        uv_centre(&self.session, &cs)
    }
    /// Move, turn and size the selection about its centre: one step.
    pub fn transform(&mut self, op: UvTransform) -> bool {
        let cs = self.selected_corners();
        let pivot = op.pivot.unwrap_or_else(|| uv_centre(&self.session, &cs));
        let op = UvTransform { pivot: Some(pivot), ..op };
        let within = cs.clone();
        self.step(Some(within), |s| transform_corners(s, &cs, &op))
    }
    /// A drag begun from the UVs as they stand.
    pub fn begin(&mut self) {
        if self.busy {
            return;
        }
        let cs = self.selected_corners();
        let pivot = uv_centre(&self.session, &cs);
        self.drag_start = Some((cs, pivot));
    }
    /// The drag now: applied each time from its start.
    pub fn drag(&mut self, op: UvTransform) {
        let Some((cs, pivot)) = &self.drag_start else {
            return;
        };
        for &c in cs {
            self.session.corner_uv[c * 2] = self.kept[c * 2];
            self.session.corner_uv[c * 2 + 1] = self.kept[c * 2 + 1];
        }
        let op = UvTransform { pivot: Some(op.pivot.unwrap_or(*pivot)), ..op };
        transform_corners(&mut self.session, cs, &op);
        self.gen += 1;
    }
    /// The drag kept: one step.
    pub fn end(&mut self) -> bool {
        let Some((cs, _)) = self.drag_start.take() else {
            return false;
        };
        self.record(Some(&cs), vec![], vec![])
    }
    pub fn cancel(&mut self) {
        let Some((cs, _)) = self.drag_start.take() else {
            return;
        };
        for c in cs {
            self.session.corner_uv[c * 2] = self.kept[c * 2];
            self.session.corner_uv[c * 2 + 1] = self.kept[c * 2 + 1];
        }
        self.gen += 1;
    }
    pub fn dragging(&self) -> bool {
        self.drag_start.is_some()
    }
    /// Flip the selection over its centre, along u (`true`) or v.
    pub fn flip(&mut self, along_u: bool) -> bool {
        let scale = if along_u { [-1.0, 1.0] } else { [1.0, -1.0] };
        self.transform(UvTransform { scale, ..Default::default() })
    }

    /// Seams along the selected edges (edge mode), marked or cleared. Answers how many changed.
    pub fn seams(&mut self, on: bool) -> usize {
        if self.busy || self.mode != UvMode::Edge || self.sel.order.is_empty() {
            return 0;
        }
        let mut changed = Vec::new();
        for &e in &self.sel.order {
            let (f, i) = (e / 3, e % 3);
            let a = self.session.weld[self.session.tris[f * 3 + i] as usize];
            let b = self.session.weld[self.session.tris[f * 3 + (i + 1) % 3] as usize];
            let had = self.session.seams.contains(&edge_key(a, b));
            if had != on && set_seam(&mut self.session, a, b, on) {
                changed.push(edge_key(a, b));
            }
        }
        let n = changed.len();
        if on {
            self.record(Some(&[]), changed, vec![]);
        } else {
            self.record(Some(&[]), vec![], changed);
        }
        n
    }
    /// Unwrap the selection's faces (their islands, cut by the seams) on this thread. Answers the pieces it laid.
    pub fn unwrap(&mut self) -> usize {
        if self.busy {
            return 0;
        }
        let fs = self.selected_faces();
        let mut pieces = 0;
        self.step(None, |s| pieces = unwrap_lscm(s, &fs, UnwrapOpts::default()).len());
        pieces
    }
    /// The same unwrap to run off this thread: the tools that change the UVs wait (`busy`) until [`UvEdit::land`]
    /// lays its answer, or [`UvEdit::drop_job`] gives up on it.
    pub fn unwrap_job(&mut self) -> Option<UnwrapJob> {
        if self.busy {
            return None;
        }
        self.busy = true;
        self.gen += 1;
        Some(UnwrapJob {
            mesh: self.mesh.clone(),
            faces: self.selected_faces(),
            seams: self.session.seams.iter().copied().collect(),
        })
    }
    /// An unwrap job's answer laid as one step. Answers the pieces.
    pub fn land(&mut self, r: &Laid) -> usize {
        self.busy = false;
        self.gen += 1;
        for (i, &c) in r.corners.iter().enumerate() {
            self.session.corner_uv[c * 2] = r.uvs[i * 2];
            self.session.corner_uv[c * 2 + 1] = r.uvs[i * 2 + 1];
        }
        self.record(Some(&r.corners), vec![], vec![]);
        r.pieces
    }
    /// The job never answered: the tools are free again, nothing laid.
    pub fn drop_job(&mut self) {
        self.busy = false;
        self.gen += 1;
    }
    pub fn busy(&self) -> bool {
        self.busy
    }
    /// Project the selection's faces.
    pub fn project(&mut self, kind: Projection, axis: [f64; 3]) -> bool {
        let fs = self.selected_faces();
        let (mut cx, mut cy, mut cz, mut n) = (0.0, 0.0, 0.0, 0.0);
        for c in corners_of(&fs) {
            let v = self.session.tris[c] as usize * 3;
            cx += self.session.positions[v] as f64;
            cy += self.session.positions[v + 1] as f64;
            cz += self.session.positions[v + 2] as f64;
            n += 1.0;
        }
        let centre = if n > 0.0 { [cx / n, cy / n, cz / n] } else { [0.0, 0.0, 0.0] };
        self.step(None, |s| match kind {
            Projection::Box => project_box(s, &fs),
            Projection::Cylinder => project_cylinder(s, &fs, axis, centre),
            Projection::Sphere => project_sphere(s, &fs, centre),
            Projection::X => project_planar(s, &fs, [1.0, 0.0, 0.0]),
            Projection::Y => project_planar(s, &fs, [0.0, 1.0, 0.0]),
            Projection::Z => project_planar(s, &fs, [0.0, 0.0, 1.0]),
        })
    }
    /// Pack the selection's islands (as the UVs hold them) into the square. Answers the scale; 0 when they do not
    /// fit, and then nothing moved.
    pub fn pack(&mut self, margin: f64, rotate: bool) -> f64 {
        if self.busy {
            return 0.0;
        }
        let isl = uv_islands_of(&self.session, Some(&self.selected_faces()));
        let mut k = 0.0;
        self.step(None, |s| k = pack_islands(s, &isl, margin, rotate));
        k
    }
    /// Fit the selection into the square, its proportions kept.
    pub fn fit(&mut self) -> bool {
        let cs = self.selected_corners();
        let [u0, v0, u1, v1] = uv_bounds(&self.session, &cs);
        let k = 1.0 / (u1 - u0).max(v1 - v0).max(1e-9);
        let op = UvTransform { pivot: Some([u0, v0]), scale: [k, k], mv: [-u0, -v0], turn: 0.0 };
        let within = cs.clone();
        self.step(Some(within), |s| transform_corners(s, &cs, &op))
    }
    /// The selection's texel density against a `w` x `h` picture.
    pub fn density(&self, w: f64, h: f64) -> f64 {
        texel_density(&self.session, &self.selected_faces(), w, h)
    }
    /// Set each selected island's texel density.
    pub fn set_density(&mut self, target: f64, w: f64, h: f64) -> bool {
        let isl = uv_islands_of(&self.session, Some(&self.selected_faces()));
        self.step(None, |s| set_texel_density(s, &isl, target, w, h))
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        if self.busy {
            return false;
        }
        let Some(mut e) = self.undo.pop() else {
            return false;
        };
        self.swap(&mut e);
        self.redo.push(e);
        true
    }
    pub fn redo(&mut self) -> bool {
        if self.busy {
            return false;
        }
        let Some(mut e) = self.redo.pop() else {
            return false;
        };
        self.swap(&mut e);
        self.undo.push(e);
        true
    }
    /// Whether anything was changed since it opened.
    pub fn changed(&self) -> bool {
        !self.undo.is_empty() || self.dropped
    }
    /// The bytes the undo and redo hold.
    #[allow(clippy::misnamed_getters)]
    pub fn undo_bytes(&self) -> usize {
        self.held
    }
    /// The part's mesh made again from the UVs as they stand.
    pub fn result(&self) -> PoiMesh {
        mesh_from_session(&self.session)
    }
    /// A face's three UV points, for the panel to draw.
    pub fn face_uvs(&self, f: usize) -> [[f64; 2]; 3] {
        [self.uv(f * 3), self.uv(f * 3 + 1), self.uv(f * 3 + 2)]
    }
    /// Whether a face's side is a seam (the panel draws it red).
    pub fn is_seam(&self, f: usize, i: usize) -> bool {
        let s = &self.session;
        s.seams.contains(&edge_key(s.weld[s.tris[f * 3 + i] as usize], s.weld[s.tris[f * 3 + (i + 1) % 3] as usize]))
    }
}
