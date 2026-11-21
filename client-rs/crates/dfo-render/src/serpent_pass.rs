//! The sea serpent drawn (src/render/serpentRender.js): its body (a smoothed tube along the host's spine points, the
//! dorsal sail, the horns, the burning eyes and the venom's glob in flight) lit with the opaque world, and its marks
//! on the sea (each attack's shape as it winds up, the maelstrom and the venom's pools) laid over the sea's top,
//! premultiplied (ONE, ONE_MINUS_SRC_ALPHA), depth-tested, never depth-written. Both two-sided.
//!
//! DEPARTURE: the Deep Waters fog (dwWaterFog), the travel focus and the jungle haze are not in these programs; the
//! frame's own fog is.

use crate::renderer::{buffer, shader, uniform_group, uniform_layout, DEPTH_FORMAT};

/// serpentRender.js: rings a segment, sides a ring, the section's width and depth.
pub const BODY_SUB: usize = 4;
pub const RING_SIDES: usize = 12;
pub const SECTION_W: f64 = 1.12;
pub const SECTION_H: f64 = 0.92;
/// The hide's colours (`HIDE`).
pub mod hide {
    pub const BACK: [f64; 3] = [0.07, 0.17, 0.16];
    pub const BAND: [f64; 3] = [0.12, 0.27, 0.23];
    pub const BELLY: [f64; 3] = [0.56, 0.52, 0.36];
    pub const FIN: [f64; 3] = [0.22, 0.12, 0.1];
    pub const EYE: [f64; 3] = [1.0, 0.82, 0.25];
    pub const BONE: [f64; 3] = [0.72, 0.68, 0.55];
    pub const GLOB: [f64; 3] = [0.45, 0.95, 0.25];
}
/// The scales' bands (m), the dorsal sail's reach, height and spines.
pub const BAND_M: f64 = 2.8;
pub const FIN_FROM: f64 = 11.0;
pub const FIN_TO: f64 = 128.0;
pub const FIN_H: f64 = 0.9;
pub const FIN_SPINE_M: f64 = 3.5;
/// Floats a vertex: the body's (position, normal, colour, emissive) and the marks' (position, premultiplied colour).
pub const MESH_STRIDE: usize = 10;
pub const FLAT_STRIDE: usize = 7;
/// The marks' colours (`MARK`).
pub mod mark {
    pub const WARN: [f64; 3] = [0.98, 0.34, 0.12];
    pub const COIL: [f64; 3] = [0.62, 0.28, 0.95];
    pub const VENOM: [f64; 3] = [0.45, 0.9, 0.22];
    pub const FOAM: [f64; 3] = [0.92, 0.96, 0.98];
    pub const EYE: [f64; 3] = [0.02, 0.05, 0.07];
}

type V3 = [f64; 3];
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn norm(a: V3) -> V3 {
    let l = Some(len(a)).filter(|l| *l != 0.0).unwrap_or(1.0);
    mul(a, 1.0 / l)
}
/// Catmull-Rom between p1 and p2 at u.
fn cr(p0: V3, p1: V3, p2: V3, p3: V3, u: f64) -> V3 {
    let (u2, u3) = (u * u, u * u * u);
    std::array::from_fn(|k| {
        0.5 * (2.0 * p1[k]
            + (-p0[k] + p2[k]) * u
            + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * u2
            + (-p0[k] + 3.0 * p1[k] - 3.0 * p2[k] + p3[k]) * u3)
    })
}

/// A spine point of the host's frame: where (scene metres), and its girth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinePoint {
    pub p: V3,
    pub r: f64,
}

/// A ring of the smoothed spine: its centre, girth, metres behind the snout and its frame (`t` toward the tail, `n` up,
/// `b` its side).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Ring {
    pub p: V3,
    pub r: f64,
    pub s: f64,
    pub t: V3,
    pub n: V3,
    pub b: V3,
}

/// `spineRings`: the points through a Catmull-Rom, BODY_SUB rings a segment, each framed by parallel transport.
pub fn spine_rings(points: &[SpinePoint], seg_len: f64) -> Vec<Ring> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let mut rings = Vec::with_capacity((n - 1) * BODY_SUB + 1);
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) =
            (points[i.saturating_sub(1)].p, points[i].p, points[i + 1].p, points[(i + 2).min(n - 1)].p);
        for k in 0..BODY_SUB {
            let u = k as f64 / BODY_SUB as f64;
            let r = points[i].r + (points[i + 1].r - points[i].r) * u;
            rings.push(Ring { p: cr(p0, p1, p2, p3, u), r, s: (i as f64 + u) * seg_len, ..Ring::default() });
        }
    }
    rings.push(Ring { p: points[n - 1].p, r: points[n - 1].r, s: (n - 1) as f64 * seg_len, ..Ring::default() });
    let mut up = [0.0, 1.0, 0.0];
    for i in 0..rings.len() {
        let (a, c) = (rings[i.saturating_sub(1)].p, rings[(i + 1).min(rings.len() - 1)].p);
        let t = norm(sub(c, a));
        let mut n_up = sub(up, mul(t, dot(up, t)));
        if len(n_up) < 1e-4 {
            n_up =
                if t[1].abs() < 0.9 { sub([0.0, 1.0, 0.0], mul(t, t[1])) } else { sub([1.0, 0.0, 0.0], mul(t, t[0])) };
        }
        n_up = norm(n_up);
        // a world-up pull, so the back keeps to the sky as it swims flat
        let wu = sub([0.0, 1.0, 0.0], mul(t, t[1]));
        if len(wu) > 0.3 {
            n_up = norm(add(mul(n_up, 0.85), mul(norm(wu), 0.15)));
        }
        up = n_up;
        rings[i].t = t;
        rings[i].n = n_up;
        rings[i].b = norm(cross(t, n_up));
    }
    rings
}

/// `hideAt`: the hide's colour `s` metres behind the snout, `top` 1 on the back and 0 on the belly.
pub fn hide_at(s: f64, top: f64) -> V3 {
    let back = if (s / BAND_M).floor() as i64 % 2 == 1 { hide::BAND } else { hide::BACK };
    let k = ((top - 0.28) / 0.44).clamp(0.0, 1.0);
    let kk = k * k * (3.0 - 2.0 * k);
    let head = if s < 9.0 { 0.75 } else { 1.0 };
    std::array::from_fn(|i| (hide::BELLY[i] * (1.0 - kk) + back[i] * kk) * head)
}

/// An attack's shape on the sea as the host frames it (`tele`): centre `c` and end `e` (scene x, z), its sizes, its
/// heading, how far through its wind-up, whether it landed and whether it is laid on my ship.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tele {
    pub shape: String,
    pub key: String,
    pub c: [f64; 2],
    pub e: Option<[f64; 2]>,
    pub r: f64,
    pub r0: f64,
    pub r1: f64,
    pub width: f64,
    pub arc: f64,
    pub yw: f64,
    pub k: f64,
    pub landed: bool,
    pub mine: bool,
}

/// The maelstrom: its centre, reach, when it formed and its fade.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Mael {
    pub c: [f64; 2],
    pub r: f64,
    pub at: f64,
    pub fade: f64,
}

/// The host's draw frame (serpentHost.js `drawFrame`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SerpentFrame {
    pub t: f64,
    pub sea_y: f64,
    pub points: Vec<SpinePoint>,
    pub tele: Vec<Tele>,
    pub mael: Option<Mael>,
    pub glob: Option<V3>,
    /// The venom's pools: centre, reach, strength.
    pub venom: Vec<([f64; 2], f64, f64)>,
    pub stunned: bool,
    pub dying: bool,
}

/// `bodyMesh`: the tube, the snout's cap, the sail, the horns, the eyes and the glob, MESH_STRIDE floats a vertex.
pub fn body_mesh(f: &SerpentFrame, seg_len: f64) -> Vec<f32> {
    let mut out: Vec<f32> = Vec::new();
    let put = |out: &mut Vec<f32>, p: V3, n: V3, c: V3, e: f64| {
        out.extend(p.iter().chain(&n).chain(&c).map(|v| *v as f32));
        out.push(e as f32);
    };
    let rings = spine_rings(&f.points, seg_len);
    if rings.is_empty() {
        return out;
    }
    // each ring's vertices: position, normal, colour
    let ring_v: Vec<Vec<(V3, V3, V3)>> = rings
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let r = g.r * if i == 0 { 0.35 } else { 1.0 };
            (0..RING_SIDES)
                .map(|k| {
                    let a = k as f64 / RING_SIDES as f64 * std::f64::consts::TAU;
                    let (ca, sa) = (a.cos(), a.sin());
                    let (dh, dw, nh, nw) = (ca * SECTION_H, sa * SECTION_W, ca / SECTION_H, sa / SECTION_W);
                    let p = add(g.p, mul(add(mul(g.n, dh), mul(g.b, dw)), r));
                    (p, norm(add(mul(g.n, nh), mul(g.b, nw))), hide_at(g.s, (ca + 1.0) / 2.0))
                })
                .collect()
        })
        .collect();
    let ring_put = |out: &mut Vec<f32>, i: usize, k: usize| {
        let (p, n, c) = ring_v[i][k];
        out.extend(p.iter().chain(&n).chain(&c).map(|v| *v as f32));
        out.push(0.0);
    };
    for i in 0..rings.len() - 1 {
        for k in 0..RING_SIDES {
            let k2 = (k + 1) % RING_SIDES;
            for (a, b) in [(i, k), (i + 1, k), (i + 1, k2), (i, k), (i + 1, k2), (i, k2)] {
                ring_put(&mut out, a, b);
            }
        }
    }
    // the snout capped
    let g0 = rings[0];
    let (tip, tip_n) = (add(g0.p, mul(g0.t, -g0.r * 0.9)), mul(g0.t, -1.0));
    for k in 0..RING_SIDES {
        put(&mut out, tip, tip_n, hide::BACK, 0.0);
        ring_put(&mut out, 0, (k + 1) % RING_SIDES);
        ring_put(&mut out, 0, k);
    }
    // the sail: membrane from the back's ridge up to its ragged edge, a spine standing every FIN_SPINE_M
    let h_of = |g: &Ring| {
        let life = (std::f64::consts::PI * (g.s - FIN_FROM) / (FIN_TO - FIN_FROM)).sin();
        let spine = 0.55 + 0.45 * (std::f64::consts::PI * g.s / FIN_SPINE_M).cos().abs().powi(6);
        g.r * FIN_H * life * spine + 0.15
    };
    for w in rings.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a.s < FIN_FROM || b.s > FIN_TO {
            continue;
        }
        let (ra, rb) = (add(a.p, mul(a.n, a.r * SECTION_H * 0.95)), add(b.p, mul(b.n, b.r * SECTION_H * 0.95)));
        let (ta, tb) = (add(ra, mul(a.n, h_of(&a))), add(rb, mul(b.n, h_of(&b))));
        for p in [ra, rb, tb, ra, tb, ta] {
            put(&mut out, p, a.b, hide::FIN, 0.0);
        }
    }
    // the horns: swept back and out from the skull's crown
    if rings.len() > 6 {
        let g = rings[5.min(rings.len() - 1)];
        for side in [-1.0, 1.0] {
            let base = add(g.p, add(mul(g.n, g.r * 0.7), mul(g.b, side * g.r * 0.55)));
            let tip = add(base, add(mul(g.t, g.r * 2.6), add(mul(g.n, g.r * 1.1), mul(g.b, side * g.r * 0.8))));
            let (w1, w2) = (add(base, mul(g.t, g.r * 0.5)), add(base, mul(g.b, side * g.r * 0.35)));
            let n = norm(cross(sub(w1, base), sub(tip, base)));
            for p in [base, w1, tip, base, tip, w2, w1, w2, tip] {
                put(&mut out, p, n, hide::BONE, 0.0);
            }
        }
    }
    // the eyes: a burning diamond each side of the skull
    if rings.len() > 3 {
        let g = rings[2];
        let burn = if f.stunned {
            0.35
        } else if f.dying {
            0.15
        } else {
            1.0
        };
        for side in [-1.0, 1.0] {
            let c = add(g.p, add(mul(g.b, side * g.r * SECTION_W * 1.01), mul(g.n, g.r * 0.35)));
            let o = mul(g.b, side);
            let e = 0.55 * g.r * 0.35;
            let (up, fw) = (mul(g.n, e), mul(g.t, e * 1.6));
            for p in [add(c, up), add(c, fw), sub(c, up), add(c, up), sub(c, up), sub(c, fw)] {
                put(&mut out, p, o, hide::EYE, burn);
            }
        }
    }
    // the glob of venom in flight: an octahedron, burning green
    if let Some(c) = f.glob {
        let r = 1.6;
        let ax = [[r, 0.0, 0.0], [-r, 0.0, 0.0], [0.0, r, 0.0], [0.0, -r, 0.0], [0.0, 0.0, r], [0.0, 0.0, -r]]
            .map(|d| add(c, d));
        for [a, b, d] in [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]] {
            let n = norm(sub(add(add(ax[a], ax[b]), ax[d]), mul(c, 3.0)));
            for p in [ax[a], ax[b], ax[d]] {
                put(&mut out, p, n, hide::GLOB, 1.0);
            }
        }
    }
    out
}

/// `marksMesh`: each attack's shape, the maelstrom and the venom on the sea, FLAT_STRIDE floats a vertex,
/// premultiplied.
pub fn marks_mesh(f: &SerpentFrame) -> Vec<f32> {
    let mut out: Vec<f32> = Vec::new();
    let y = f.sea_y + 0.25;
    let mut tri = |a: [f64; 2], b: [f64; 2], c: [f64; 2], col: V3, al: [f64; 3], dy: f64| {
        for (p, a) in [(a, al[0]), (b, al[1]), (c, al[2])] {
            out.extend([p[0], y + dy, p[1], col[0] * a, col[1] * a, col[2] * a, a].map(|v| v as f32));
        }
    };
    // an annulus sector (r0..r1, angles a0..a1, 0 north), its alpha at its inner and outer edge
    #[allow(clippy::too_many_arguments)]
    fn band(
        tri: &mut impl FnMut([f64; 2], [f64; 2], [f64; 2], V3, [f64; 3], f64),
        c: [f64; 2],
        r0: f64,
        r1: f64,
        a0: f64,
        a1: f64,
        col: V3,
        ai: f64,
        ao: f64,
        n: f64,
        dy: f64,
    ) {
        let steps = ((n * (a1 - a0).abs()) / std::f64::consts::TAU).ceil().max(2.0) as usize;
        let p = |r: f64, u: f64| [c[0] + u.sin() * r, c[1] + u.cos() * r];
        for i in 0..steps {
            let u0 = a0 + (a1 - a0) * (i as f64 / steps as f64);
            let u1 = a0 + (a1 - a0) * ((i + 1) as f64 / steps as f64);
            tri(p(r0, u0), p(r1, u0), p(r1, u1), col, [ai, ao, ao], dy);
            tri(p(r0, u0), p(r1, u1), p(r0, u1), col, [ai, ao, ai], dy);
        }
    }
    let tau = std::f64::consts::TAU;
    for t in &f.tele {
        let col = match t.key.as_str() {
            "coil" => mark::COIL,
            "spit" => mark::VENOM,
            _ => mark::WARN,
        };
        let hot = if t.landed { 1.0 } else { 0.55 + 0.45 * t.k };
        let (rim, fill) = (0.7 * hot, if t.mine { 0.28 } else { 0.18 } * hot);
        match t.shape.as_str() {
            "disc" | "ring" => {
                band(&mut tri, t.c, 0.0, t.r * t.k, 0.0, tau, col, fill, fill, 40.0, 0.0);
                band(&mut tri, t.c, (t.r - 1.4).max(0.0), t.r, 0.0, tau, col, rim * 0.3, rim, 48.0, 0.02);
                if t.shape == "ring" {
                    band(&mut tri, t.c, t.r * 0.62, t.r * 0.68, 0.0, tau, col, rim * 0.6, rim * 0.6, 48.0, 0.02);
                }
            }
            "rings" => {
                band(&mut tri, t.c, t.r0, t.r0 + (t.r1 - t.r0) * t.k, 0.0, tau, col, fill, fill, 40.0, 0.0);
                band(&mut tri, t.c, t.r1 - 1.6, t.r1, 0.0, tau, col, rim * 0.3, rim, 64.0, 0.02);
                band(&mut tri, t.c, t.r0, t.r0 + 1.2, 0.0, tau, col, rim, rim * 0.3, 32.0, 0.02);
            }
            "sector" => {
                let half = t.arc * std::f64::consts::PI / 360.0;
                let (a0, a1) = (t.yw - half, t.yw + half);
                band(&mut tri, t.c, 0.0, t.r * t.k, a0, a1, col, fill, fill, 40.0, 0.0);
                band(&mut tri, t.c, t.r - 1.6, t.r, a0, a1, col, rim * 0.3, rim, 40.0, 0.02);
            }
            "lane" => {
                let Some(e) = t.e else { continue };
                let (dx, dz) = (e[0] - t.c[0], e[1] - t.c[1]);
                let l = Some(dx.hypot(dz)).filter(|l| *l != 0.0).unwrap_or(1.0);
                let (ux, uz, w) = (dx / l, dz / l, t.width / 2.0);
                let q = |a: f64, s: f64| [t.c[0] + ux * a + uz * s, t.c[1] + uz * a - ux * s];
                let fl = l * t.k;
                tri(q(0.0, -w), q(fl, -w), q(fl, w), col, [fill; 3], 0.0);
                tri(q(0.0, -w), q(fl, w), q(0.0, w), col, [fill; 3], 0.0);
                for s in [-1.0, 1.0] {
                    tri(q(0.0, s * w), q(l, s * w), q(l, s * (w - 1.2)), col, [rim, rim, rim * 0.3], 0.02);
                    tri(
                        q(0.0, s * w),
                        q(l, s * (w - 1.2)),
                        q(0.0, s * (w - 1.2)),
                        col,
                        [rim, rim * 0.3, rim * 0.3],
                        0.02,
                    );
                }
            }
            _ => {}
        }
    }
    // the maelstrom: its black eye, its turning arms of foam, its rim
    if let Some(m) = &f.mael {
        let grow = ((f.t - m.at) / 4000.0).clamp(0.0, 1.0) * m.fade;
        if grow > 0.0 {
            band(&mut tri, m.c, 0.0, 40.0, 0.0, tau, mark::EYE, 0.85 * grow, 0.55 * grow, 40.0, -0.1);
            let spin = f.t / 1000.0 * 0.45;
            let al = |u: f64| 0.42 * grow * (std::f64::consts::PI * u).sin();
            let p = |r: f64, tt: f64, s: f64| [m.c[0] + tt.sin() * (r + s), m.c[1] + tt.cos() * (r + s)];
            for arm in 0..6 {
                let a0 = arm as f64 / 6.0 * tau + spin;
                const N: usize = 28;
                for i in 0..N {
                    let (u0, u1) = (i as f64 / N as f64, (i + 1) as f64 / N as f64);
                    let (r0, r1) = (40.0 + (m.r - 40.0) * u0, 40.0 + (m.r - 40.0) * u1);
                    let (t0, t1) = (a0 + u0 * 3.2, a0 + u1 * 3.2);
                    let (w0, w1) = (3.0 + 9.0 * u0, 3.0 + 9.0 * u1);
                    let foam = mark::FOAM;
                    tri(p(r0, t0, -w0), p(r1, t1, -w1), p(r1, t1, w1), foam, [al(u0) * 0.4, al(u1) * 0.4, al(u1)], 0.0);
                    tri(p(r0, t0, -w0), p(r1, t1, w1), p(r0, t0, w0), foam, [al(u0) * 0.4, al(u1), al(u0)], 0.0);
                }
            }
            band(&mut tri, m.c, m.r - 3.0, m.r, 0.0, tau, mark::FOAM, 0.0, 0.3 * grow, 64.0, 0.0);
        }
    }
    for &(c, r, k) in &f.venom {
        band(&mut tri, c, 0.0, r, 0.0, tau, mark::VENOM, 0.35 * k, 0.12 * k, 32.0, 0.05);
    }
    out
}

/// The body's and the marks' WGSL; the frame's group 0 (frame.wgsl) and the fog (fog.wgsl) are joined in front of it.
pub const SERPENT_WGSL: &str = r#"
struct Sea {
  y: vec4<f32>,  // x uSeaY
};
@group(1) @binding(0) var<uniform> sea: Sea;

struct BodyOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  @location(2) emit: f32,
  @location(3) world: vec3<f32>,
};

@vertex
fn vs_body(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) c: vec3<f32>, @location(3) e: f32) -> BodyOut {
  var o: BodyOut;
  o.normal = n; o.color = c; o.emit = e; o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_body(v: BodyOut) -> @location(0) vec4<f32> {
  var n = normalize(v.normal);
  let l = normalize(frame.light_dir.xyz);
  let e = normalize(frame.cam_pos.xyz - v.world);
  if (dot(n, e) < 0.0) { n = -n; }   // the sail and the horns are two-sided
  let sun = frame.sun_color.rgb * frame.light_dir.w;
  let diff = max(dot(n, l), 0.0);
  let spec = pow(max(dot(n, normalize(l + e)), 0.0), 28.0) * 0.45;   // a wet hide's sheen
  let lit = v.color * clamp(frame.ambient.rgb + sun * diff, vec3<f32>(0.0), vec3<f32>(1.5)) + sun * spec * 0.6;
  var c = mix(lit, v.color * 1.6, v.emit);
  // under the sea it darkens toward the deep the further down it lies
  let under = clamp((sea.y.x - v.world.y) / 9.0, 0.0, 1.0);
  c = mix(c, vec3<f32>(0.01, 0.05, 0.07), under * (1.0 - v.emit) * 0.85);
  return vec4<f32>(mix(frame.fog_color.rgb, c, fog_factor_at(v.world)), 1.0);
}

struct FlatOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) color: vec4<f32>,
  @location(1) world: vec3<f32>,
};

@vertex
fn vs_flat(@location(0) p: vec3<f32>, @location(1) c: vec4<f32>) -> FlatOut {
  var o: FlatOut;
  o.color = c; o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_flat(v: FlatOut) -> @location(0) vec4<f32> {
  if (v.color.a < 0.003) { discard; }
  let f = fog_factor_at(v.world);
  return vec4<f32>(v.color.rgb * f, v.color.a * f);
}
"#;

pub struct SerpentPass {
    layout: wgpu::BindGroupLayout,
    body: wgpu::RenderPipeline,
    flat: wgpu::RenderPipeline,
    drawn: Option<Drawn>,
}

fn attrs(sizes: &[u32]) -> Vec<wgpu::VertexAttribute> {
    let mut off = 0;
    (sizes.iter().enumerate())
        .map(|(i, &n)| {
            let format = match n {
                1 => wgpu::VertexFormat::Float32,
                3 => wgpu::VertexFormat::Float32x3,
                _ => wgpu::VertexFormat::Float32x4,
            };
            let a = wgpu::VertexAttribute { format, offset: off, shader_location: i as u32 };
            off += u64::from(n) * 4;
            a
        })
        .collect()
}

impl SerpentPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::FRAGMENT);
        let module = shader(device, "serpent", SERPENT_WGSL);
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("serpent"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let make = |vs: &str, fs: &str, sizes: &[u32], blend: Option<wgpu::BlendState>, write: bool| {
            let attributes = attrs(sizes);
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("serpent"),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: u64::from(sizes.iter().sum::<u32>()) * 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &attributes,
                    })],
                },
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let body = make("vs_body", "fs_body", &[3, 3, 3, 1], None, true);
        let flat = make("vs_flat", "fs_flat", &[3, 4], Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), false);
        SerpentPass { layout, body, flat, drawn: None }
    }

    /// The frame's serpent (None: nothing drawn). Answers the vertices of the body and of the marks.
    pub fn set(&mut self, device: &wgpu::Device, f: Option<&SerpentFrame>, seg_len: f64) -> (usize, usize) {
        let Some(f) = f else {
            self.drawn = None;
            return (0, 0);
        };
        let up = |v: &[f32], stride: usize| {
            (!v.is_empty()).then(|| {
                (buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX), (v.len() / stride) as u32)
            })
        };
        let (body, marks) = (body_mesh(f, seg_len), marks_mesh(f));
        let block = [f.sea_y as f32, 0.0, 0.0, 0.0];
        let g = uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1;
        let counts = (body.len() / MESH_STRIDE, marks.len() / FLAT_STRIDE);
        self.drawn = Some((g, up(&body, MESH_STRIDE), up(&marks, FLAT_STRIDE)));
        counts
    }

    /// The body, with the opaque world.
    pub fn draw_body(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((g, Some((b, n)), _)) = &self.drawn {
            pass.set_pipeline(&self.body);
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }

    /// The marks, over the sea's top.
    pub fn draw_sea(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((g, _, Some((b, n)))) = &self.drawn {
            pass.set_pipeline(&self.flat);
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(n: usize) -> Vec<SpinePoint> {
        (0..n).map(|i| SpinePoint { p: [0.0, 0.0, i as f64 * 7.0], r: 2.0 }).collect()
    }

    #[test]
    fn the_spine_is_ringed_and_framed_with_its_back_to_the_sky() {
        let r = spine_rings(&line(25), 7.0);
        assert_eq!(r.len(), 24 * BODY_SUB + 1);
        assert_eq!((r[4].s, r[96].s), (7.0, 168.0));
        for g in &r {
            assert!((g.n[1] - 1.0).abs() < 1e-9 && (g.t[2] - 1.0).abs() < 1e-9, "{g:?}");
        }
        assert!(spine_rings(&line(1), 7.0).is_empty());
    }

    #[test]
    fn the_hide_is_banded_on_the_back_and_pale_below() {
        assert_eq!(hide_at(11.5, 0.0), hide::BELLY);
        assert_eq!(hide_at(11.5, 1.0), hide::BACK);
        assert_eq!(hide_at(10.0, 1.0), hide::BAND, "every other 2.8 m a band");
        assert_eq!(hide_at(3.0, 1.0), hide::BAND.map(|c| c * 0.75), "the skull darker");
    }

    #[test]
    fn the_body_lays_its_tube_cap_sail_horns_eyes_and_glob() {
        let f = SerpentFrame { points: line(25), glob: Some([0.0, 5.0, 0.0]), ..SerpentFrame::default() };
        let v = body_mesh(&f, 7.0).len() / MESH_STRIDE;
        let rings = 24 * BODY_SUB + 1;
        let tube = (rings - 1) * RING_SIDES * 6 + RING_SIDES * 3;
        assert!(v > tube + 2 * 9 + 2 * 6 + 24, "{v}");
        let plain = body_mesh(&SerpentFrame { points: line(25), ..SerpentFrame::default() }, 7.0).len() / MESH_STRIDE;
        assert_eq!(v - plain, 24, "the glob's octahedron");
        assert!(body_mesh(&SerpentFrame::default(), 7.0).is_empty());
    }

    #[test]
    fn the_marks_lay_each_shape_and_the_maelstrom_grows_in() {
        let disc = Tele { shape: "disc".into(), key: "slam".into(), r: 10.0, k: 0.5, ..Tele::default() };
        let f = SerpentFrame { tele: vec![disc], ..SerpentFrame::default() };
        let v = marks_mesh(&f);
        assert!(!v.is_empty() && v.len() % FLAT_STRIDE == 0);
        // premultiplied: rgb = colour x alpha
        assert!((v[3] - (mark::WARN[0] * f64::from(v[6])) as f32).abs() < 1e-6);
        let m = Mael { c: [0.0, 0.0], r: 120.0, at: 0.0, fade: 1.0 };
        assert!(marks_mesh(&SerpentFrame { mael: Some(m.clone()), t: 0.0, ..SerpentFrame::default() }).is_empty());
        assert!(!marks_mesh(&SerpentFrame { mael: Some(m), t: 2000.0, ..SerpentFrame::default() }).is_empty());
    }

    #[test]
    fn the_wgsl_validates() {
        let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), SERPENT_WGSL].join("\n");
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("serpent parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("serpent validates");
    }
}

/// A drawn serpent's bind group and its two optional buffers with their counts.
type Drawn = (wgpu::BindGroup, Option<(wgpu::Buffer, u32)>, Option<(wgpu::Buffer, u32)>);
