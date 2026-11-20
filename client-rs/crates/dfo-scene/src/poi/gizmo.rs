//! The POI editor's gizmo (`src/poi/poiGizmo.js`): the move, turn and size handles as world geometry, which handle a
//! screen ray is over, and what a drag on it means. Everything is in world metres round the gizmo's origin, sized to
//! stay the same on screen ([`gizmo_size`]). A handle that cannot be dragged from this view (an arrow or a box
//! pointing at the eye, a square seen edge on) is `hidden`: neither drawn nor picked.

use super::js::hypot;

/// The gizmo's arm on screen (CSS pixels).
pub const POI_GIZMO_PX: f64 = 110.0;
/// How near (CSS pixels) a ray must pass a handle to be over it.
pub const POI_GIZMO_PICK_PX: f64 = 9.0;

/// The snaps: a move's step (metres), a turn's (degrees), a size's (a share of the factor). 0 is no snap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snap {
    pub mv: f64,
    pub turn: f64,
    pub size: f64,
}
/// The snaps a builder starts with: a quarter metre, fifteen degrees, a tenth of the size.
pub const POI_SNAP_DEFAULT: Snap = Snap { mv: 0.25, turn: 15.0, size: 0.1 };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoMode {
    Move,
    Turn,
    Size,
}

/// A handle: an axis, a plane (two axes), the eye's own (`View`) or all three (`All`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Handle {
    X,
    Y,
    Z,
    Xy,
    Yz,
    Xz,
    View,
    All,
}

impl Handle {
    pub fn name(self) -> &'static str {
        match self {
            Handle::X => "x",
            Handle::Y => "y",
            Handle::Z => "z",
            Handle::Xy => "xy",
            Handle::Yz => "yz",
            Handle::Xz => "xz",
            Handle::View => "view",
            Handle::All => "all",
        }
    }
    fn axis(self) -> Option<usize> {
        match self {
            Handle::X => Some(0),
            Handle::Y => Some(1),
            Handle::Z => Some(2),
            _ => None,
        }
    }
    /// A plane's two axes, then its normal's.
    fn plane(self) -> Option<[usize; 3]> {
        match self {
            Handle::Xy => Some([0, 1, 2]),
            Handle::Yz => Some([1, 2, 0]),
            Handle::Xz => Some([0, 2, 1]),
            _ => None,
        }
    }
}

/// The handles of each mode.
pub fn gizmo_handles(mode: GizmoMode) -> &'static [Handle] {
    use Handle::*;
    match mode {
        GizmoMode::Move => &[X, Y, Z, Xy, Yz, Xz, View],
        GizmoMode::Turn => &[X, Y, Z, View],
        GizmoMode::Size => &[X, Y, Z, All],
    }
}

type V3 = [f64; 3];
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f64 {
    hypot(&a)
}
fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 0.0 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 0.0, 0.0]
    }
}
/// An axis this near the eye's line (|cos|) is end on; a plane's normal this far from it, edge on.
const END_ON: f64 = 0.985;
const EDGE_ON: f64 = 0.035;
/// A ring this near edge on is read by its tangent.
const EDGE_RING: f64 = 0.08;

/// The world length that is `px` CSS pixels on screen at `origin`.
pub fn gizmo_size(eye: V3, view_dir: V3, origin: V3, fov_y: f64, viewport_h: f64, px: f64) -> f64 {
    let d = f64::max(0.05, dot(sub(origin, eye), view_dir));
    (px * 2.0 * d * libm::tan(fov_y / 2.0)) / f64::max(1.0, viewport_h)
}

/// Where a ray meets a plane (point, normal): its distance along the ray, or None (behind it, or along the plane).
pub fn ray_plane(o: V3, d: V3, p: V3, n: V3) -> Option<f64> {
    let den = dot(d, n);
    if den.abs() < 1e-9 {
        return None;
    }
    let t = dot(sub(p, o), n) / den;
    (t >= 0.0).then_some(t)
}

/// The nearest a ray (o + t d, t >= 0) passes the segment a..b: (dist, t, s), s along the segment 0..1.
pub fn ray_segment(o: V3, d: V3, a: V3, b: V3) -> (f64, f64, f64) {
    let u = sub(b, a);
    let w = sub(o, a);
    let (aa, bb, cc, dd, ee) = (dot(d, d), dot(d, u), dot(u, u), dot(d, w), dot(u, w));
    let den = aa * cc - bb * bb;
    let clamp01 = |x: f64| x.clamp(0.0, 1.0);
    let (mut t, mut s);
    if den < 1e-12 {
        t = 0.0;
        s = if cc > 0.0 { clamp01(ee / cc) } else { 0.0 };
    } else {
        t = (bb * ee - cc * dd) / den;
        s = (aa * ee - bb * dd) / den;
        if !(0.0..=1.0).contains(&s) {
            s = clamp01(s);
            t = f64::max(0.0, dot(d, sub(add(a, mul(u, s)), o)) / aa);
        }
        if t < 0.0 {
            t = 0.0;
            s = if cc > 0.0 { clamp01(ee / cc) } else { 0.0 };
        }
    }
    let pa = add(o, mul(d, t));
    let pb = add(a, mul(u, s));
    (len(sub(pa, pb)), t, s)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Arrow,
    Box,
    Square,
    Ring,
}

/// A handle as the pass draws it and the pick measures it.
#[derive(Debug, Clone, PartialEq)]
pub struct HandleShape {
    pub handle: Handle,
    pub kind: ShapeKind,
    pub segs: Vec<[V3; 2]>,
    pub hidden: bool,
}

/// The gizmo's handles as world geometry: a ring as 64 chords, a box and a square as their edges.
pub fn gizmo_shape(mode: GizmoMode, c: V3, axes: &[V3; 3], l: f64, view_dir: V3) -> Vec<HandleShape> {
    let mut out = Vec::new();
    if mode != GizmoMode::Turn {
        for (h, ai) in [(Handle::X, 0), (Handle::Y, 1), (Handle::Z, 2)] {
            let a = axes[ai];
            let tip = add(c, mul(a, l));
            let mut segs = vec![[add(c, mul(a, l * 0.12)), tip]];
            let o = axes[(ai + 1) % 3];
            let q = axes[(ai + 2) % 3];
            if mode == GizmoMode::Size {
                // a box at the tip: its twelve edges, a seventh of the arm across
                let k = l * 0.07;
                let pm = |b: usize| if b == 1 { 1.0 } else { -1.0 };
                let corner = |i: usize, j: usize, m: usize| {
                    add(add(add(tip, mul(a, pm(i) * k)), mul(o, pm(j) * k)), mul(q, pm(m) * k))
                };
                for i in 0..2 {
                    for j in 0..2 {
                        segs.push([corner(0, i, j), corner(1, i, j)]);
                        segs.push([corner(i, 0, j), corner(i, 1, j)]);
                        segs.push([corner(i, j, 0), corner(i, j, 1)]);
                    }
                }
            } else {
                // an arrow head: four fins back from the tip
                let back = add(c, mul(a, l * 0.82));
                for f in [o, mul(o, -1.0), q, mul(q, -1.0)] {
                    segs.push([tip, add(back, mul(f, l * 0.06))]);
                }
            }
            out.push(HandleShape {
                handle: h,
                kind: if mode == GizmoMode::Size { ShapeKind::Box } else { ShapeKind::Arrow },
                segs,
                hidden: dot(a, view_dir).abs() > END_ON,
            });
        }
    }
    if mode == GizmoMode::Move {
        for h in [Handle::Xy, Handle::Yz, Handle::Xz] {
            let pl = h.plane().expect("a plane");
            let (u, v) = (axes[pl[0]], axes[pl[1]]);
            let p = |a: f64, b: f64| add(add(c, mul(u, a * l)), mul(v, b * l));
            out.push(HandleShape {
                handle: h,
                kind: ShapeKind::Square,
                segs: vec![
                    [p(0.25, 0.25), p(0.45, 0.25)],
                    [p(0.45, 0.25), p(0.45, 0.45)],
                    [p(0.45, 0.45), p(0.25, 0.45)],
                    [p(0.25, 0.45), p(0.25, 0.25)],
                ],
                hidden: dot(axes[pl[2]], view_dir).abs() < EDGE_ON,
            });
        }
    }
    if mode != GizmoMode::Turn {
        // the centre: a small square facing the eye
        let r = norm(if view_dir[1].abs() < 0.99 {
            cross(view_dir, [0.0, 1.0, 0.0])
        } else {
            cross(view_dir, [1.0, 0.0, 0.0])
        });
        let u = norm(cross(r, view_dir));
        let k = l * 0.08;
        let p = |a: f64, b: f64| add(add(c, mul(r, a * k)), mul(u, b * k));
        out.push(HandleShape {
            handle: if mode == GizmoMode::Size { Handle::All } else { Handle::View },
            kind: ShapeKind::Square,
            segs: vec![
                [p(-1.0, -1.0), p(1.0, -1.0)],
                [p(1.0, -1.0), p(1.0, 1.0)],
                [p(1.0, 1.0), p(-1.0, 1.0)],
                [p(-1.0, 1.0), p(-1.0, -1.0)],
            ],
            hidden: false,
        });
    }
    if mode == GizmoMode::Turn {
        let ring = |n: V3, rr: f64| {
            let r = norm(if n[1].abs() < 0.99 { cross(n, [0.0, 1.0, 0.0]) } else { cross(n, [1.0, 0.0, 0.0]) });
            let u = cross(n, r);
            let at = |a: f64| add(c, add(mul(r, libm::cos(a) * rr), mul(u, libm::sin(a) * rr)));
            (0..64)
                .map(|k| {
                    let a0 = (k as f64 / 64.0) * 2.0 * std::f64::consts::PI;
                    let a1 = ((k + 1) as f64 / 64.0) * 2.0 * std::f64::consts::PI;
                    [at(a0), at(a1)]
                })
                .collect::<Vec<_>>()
        };
        for (h, ai) in [(Handle::X, 0), (Handle::Y, 1), (Handle::Z, 2)] {
            out.push(HandleShape { handle: h, kind: ShapeKind::Ring, segs: ring(axes[ai], l), hidden: false });
        }
        out.push(HandleShape {
            handle: Handle::View,
            kind: ShapeKind::Ring,
            segs: ring(norm(mul(view_dir, -1.0)), l * 1.18),
            hidden: false,
        });
    }
    out
}

/// The gizmo as it stands: `px_world` one CSS pixel in world metres at the gizmo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gizmo {
    pub mode: GizmoMode,
    pub c: V3,
    pub axes: [V3; 3],
    pub l: f64,
    pub view_dir: V3,
    pub px_world: f64,
}

/// The handle a ray is over: the nearest within `pick_px` on screen.
pub fn pick_handle(g: &Gizmo, o: V3, d: V3, pick_px: f64) -> Option<Handle> {
    let tol = g.px_world * pick_px;
    let mut best: Option<(Handle, f64)> = None;
    for s in gizmo_shape(g.mode, g.c, &g.axes, g.l, g.view_dir) {
        if s.hidden {
            continue;
        }
        let mut near = f64::INFINITY;
        if s.kind == ShapeKind::Square {
            // inside the square counts (it is a face), else its edges
            let n = s.handle.plane().map_or(g.view_dir, |pl| g.axes[pl[2]]);
            if let Some(t) = ray_plane(o, d, s.segs[0][0], n) {
                let p = add(o, mul(d, t));
                let q: Vec<V3> = s.segs.iter().map(|e| e[0]).collect();
                let (e1, e2, w) = (sub(q[1], q[0]), sub(q[3], q[0]), sub(p, q[0]));
                let a = dot(w, e1) / dot(e1, e1);
                let b = dot(w, e2) / dot(e2, e2);
                if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) {
                    near = 0.0;
                }
            }
        }
        for [a, b] in &s.segs {
            near = f64::min(near, ray_segment(o, d, *a, *b).0);
        }
        // the turn's view ring and the centres are matched only when nothing nearer is
        let bias = if matches!(s.handle, Handle::View | Handle::All) { tol * 0.25 } else { 0.0 };
        if near <= tol && best.is_none_or(|(_, bn)| near + bias < bn) {
            best = Some((s.handle, near + bias));
        }
    }
    best.map(|(h, _)| h)
}

/// The plane an axis drag is read on: through the centre, holding the axis, facing the eye as squarely as it can.
fn axis_plane_normal(axis: V3, view_dir: V3) -> V3 {
    let n = cross(axis, cross(view_dir, axis));
    if len(n) > 1e-6 {
        norm(n)
    } else {
        norm(cross(axis, if axis[1].abs() < 0.99 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }))
    }
}
fn snap_to(v: f64, step: f64) -> f64 {
    if step > 0.0 {
        super::js::round(v / step) * step
    } else {
        v
    }
}

/// A drag's start on a handle: what [`drag_result`] measures from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GizmoDrag {
    pub mode: GizmoMode,
    pub handle: Handle,
    pub c: V3,
    pub axes: [V3; 3],
    pub plane: V3,
    /// The axis an axis drag or a turn is about (its index in `axes` for an axis handle).
    pub axis: Option<V3>,
    axis_index: Option<usize>,
    /// A ring seen edge on: the near side's tangent the cursor travels along.
    pub along: Option<V3>,
    /// The size-all handle's screen right and up.
    pub screen: Option<(V3, V3)>,
    pub hit0: V3,
    pub l: f64,
}

/// A drag begun on `handle`; None when the ray finds nothing to hold.
pub fn begin_gizmo_drag(g: &Gizmo, handle: Handle, o: V3, d: V3) -> Option<GizmoDrag> {
    let c = g.c;
    let (mut axis, mut axis_index, mut along) = (None, None, None);
    let plane = if g.mode == GizmoMode::Turn {
        let ax = match handle.axis() {
            Some(i) => {
                axis_index = Some(i);
                g.axes[i]
            }
            None => norm(mul(g.view_dir, -1.0)),
        };
        axis = Some(ax);
        if dot(ax, g.view_dir).abs() > EDGE_RING {
            ax
        } else {
            // a ring seen edge on: the screen's plane, read along the near side's tangent
            along = Some(norm(cross(ax, mul(g.view_dir, -1.0))));
            norm(g.view_dir)
        }
    } else if matches!(handle, Handle::View | Handle::All) {
        norm(g.view_dir)
    } else if let Some(pl) = handle.plane() {
        g.axes[pl[2]]
    } else {
        let i = handle.axis().unwrap_or(0);
        axis_index = Some(i);
        axis = Some(g.axes[i]);
        axis_plane_normal(g.axes[i], g.view_dir)
    };
    let t = ray_plane(o, d, c, plane)?;
    let hit = add(o, mul(d, t));
    let screen = (g.mode == GizmoMode::Size && handle == Handle::All).then(|| screen_basis(g.view_dir));
    Some(GizmoDrag { mode: g.mode, handle, c, axes: g.axes, plane, axis, axis_index, along, screen, hit0: hit, l: g.l })
}
/// The screen's right and up at a view direction (left-handed: looking +z, +x is right); straight up or down takes
/// north as its up.
fn screen_basis(view_dir: V3) -> (V3, V3) {
    let right = norm(if view_dir[1].abs() < 0.99 {
        cross([0.0, 1.0, 0.0], view_dir)
    } else {
        cross([0.0, 0.0, 1.0], view_dir)
    });
    (right, norm(cross(view_dir, right)))
}

/// What a drag means now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragResult {
    /// World metres.
    Move(V3),
    /// Degrees about a world axis through the centre.
    Turn { axis: V3, deg: f64 },
    /// Factors along the gizmo's axes.
    Size(V3),
}

/// What a drag means now, snapped when `snap` is given; None while the ray meets nothing.
pub fn drag_result(s: &GizmoDrag, o: V3, d: V3, snap: Option<Snap>) -> Option<DragResult> {
    let t = ray_plane(o, d, s.c, s.plane)?;
    let hit = add(o, mul(d, t));
    let sn = snap.unwrap_or(Snap { mv: 0.0, turn: 0.0, size: 0.0 });
    let zero = |deg: f64| if deg == 0.0 { 0.0 } else { deg };
    match s.mode {
        GizmoMode::Move => {
            if let Some(axis) = s.axis {
                let along = snap_to(dot(sub(hit, s.hit0), axis), sn.mv);
                return Some(DragResult::Move(mul(axis, along)));
            }
            let mut delta = sub(hit, s.hit0);
            if sn.mv != 0.0 && !sn.mv.is_nan() {
                // snapped along the plane's own axes (a view drag along the world's)
                let basis: Vec<V3> = match s.handle.plane() {
                    Some(pl) => vec![s.axes[pl[0]], s.axes[pl[1]]],
                    None => vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                };
                delta = basis.iter().fold([0.0; 3], |acc, &a| add(acc, mul(a, snap_to(dot(delta, a), sn.mv))));
            }
            Some(DragResult::Move(delta))
        }
        GizmoMode::Turn => {
            let axis = s.axis.unwrap_or([0.0, 1.0, 0.0]);
            if let Some(along) = s.along {
                let mut deg = ((dot(sub(hit, s.hit0), along) / f64::max(1e-9, s.l)) * 180.0) / std::f64::consts::PI;
                if sn.turn != 0.0 && !sn.turn.is_nan() {
                    deg = snap_to(deg, sn.turn);
                }
                return Some(DragResult::Turn { axis, deg: zero(deg) });
            }
            let flat = |v: V3| sub(v, mul(axis, dot(v, axis)));
            let a = flat(sub(s.hit0, s.c));
            let b = flat(sub(hit, s.c));
            if len(a) < 1e-9 || len(b) < 1e-9 {
                return Some(DragResult::Turn { axis, deg: 0.0 });
            }
            let mut deg = (libm::atan2(dot(axis, cross(a, b)), dot(a, b)) * 180.0) / std::f64::consts::PI;
            if sn.turn != 0.0 && !sn.turn.is_nan() {
                deg = snap_to(deg, sn.turn);
            }
            Some(DragResult::Turn { axis, deg: zero(deg) })
        }
        GizmoMode::Size => {
            let snap_size = |f: f64| {
                let f = if sn.size != 0.0 && !sn.size.is_nan() { 1.0 + snap_to(f - 1.0, sn.size) } else { f };
                f64::max(0.01, f)
            };
            if let (Some(axis), Some(i)) = (s.axis, s.axis_index) {
                let s0 = dot(sub(s.hit0, s.c), axis);
                let s1 = dot(sub(hit, s.c), axis);
                let f = snap_size(if s0.abs() > 1e-9 { s1 / s0 } else { 1.0 });
                let mut out = [1.0; 3];
                out[i] = f;
                return Some(DragResult::Size(out));
            }
            let (right, up) = s.screen.unwrap_or_else(|| screen_basis(s.plane));
            let travel = sub(hit, s.hit0);
            let f = snap_size(1.0 + (dot(travel, right) + dot(travel, up)) / f64::max(1e-9, s.l));
            Some(DragResult::Size([f, f, f]))
        }
    }
}
