//! The capitals' shape kit (`src/world/capitalShapes.js`): tapers, rings, ledges, walls and their merlons, towers,
//! roofs, domes, blobs, limbs and robed figures, grown on a [`MeshBuilder`] in the JS's order and arithmetic.

use super::js::{cos, hypot, sin, PI};
use super::meshkit::{translated, MeshBuilder, Tex, Uv, V3};
use super::paint::{art, CAPITAL_ARCHIVE};

/// src/world/capitalShapes.js art: a capital picture's [archive, record].
pub const fn cap_art(record: u32) -> Tex {
    [CAPITAL_ARCHIVE, record]
}
pub const STONE: Tex = cap_art(art::WALL_STONE);
pub const ROOF: Tex = cap_art(art::ROOF);

/// An n-gon's corner at angle index i, radius r, height y.
pub fn corner(n: u32, i: u32, r: f64, y: f64, phase: f64) -> V3 {
    let a = phase + (i as f64 / n as f64) * PI * 2.0;
    [cos(a) * r, y, sin(a) * r]
}

/// The unit normal of (a, b, c), turned to point away from `from`.
pub fn outward(a: V3, b: V3, c: V3, from: V3) -> V3 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = match hypot(&n) {
        0.0 => 1.0,
        l => l,
    };
    let n = [n[0] / l, n[1] / l, n[2] / l];
    let m = [
        (a[0] + b[0] + c[0]) / 3.0 - from[0],
        (a[1] + b[1] + c[1]) / 3.0 - from[1],
        (a[2] + b[2] + c[2]) / 3.0 - from[2],
    ];
    if n[0] * m[0] + n[1] * m[1] + n[2] * m[2] < 0.0 {
        [-n[0], -n[1], -n[2]]
    } else {
        n
    }
}

/// taper's options.
#[derive(Clone, Copy)]
pub struct Taper<'a> {
    pub phase: f64,
    pub v_repeat: f64,
    pub u_repeat: f64,
    pub skip: Option<&'a dyn Fn(u32) -> bool>,
}

impl Default for Taper<'_> {
    fn default() -> Self {
        Taper { phase: 0.0, v_repeat: 8.0, u_repeat: 1.0, skip: None }
    }
}

/// A taper's `vRepeat` alone.
pub fn vr(v_repeat: f64) -> Taper<'static> {
    Taper { v_repeat, ..Taper::default() }
}
/// A taper's `vRepeat` and `uRepeat`.
pub fn vru(v_repeat: f64, u_repeat: f64) -> Taper<'static> {
    Taper { v_repeat, u_repeat, ..Taper::default() }
}

/// A frustum of n sides from (r0, y0) to (r1, y1), its sides only.
#[allow(clippy::too_many_arguments)]
pub fn taper(mb: &mut MeshBuilder, tex: Tex, n: u32, r0: f64, y0: f64, r1: f64, y1: f64, o: Taper) {
    for i in 0..n {
        if o.skip.is_some_and(|s| s(i)) {
            continue;
        }
        let a = corner(n, i, r0, y0, o.phase);
        let b = corner(n, i + 1, r0, y0, o.phase);
        let c = corner(n, i + 1, r1, y1, o.phase);
        let d = corner(n, i, r1, y1, o.phase);
        let am = o.phase + ((i as f64 + 0.5) / n as f64) * PI * 2.0;
        let slope = (r0 - r1) / 1e-6f64.max(y1 - y0);
        let nl = hypot(&[1.0, slope]);
        let nrm = [cos(am) / nl, slope / nl, sin(am) / nl];
        let v = -(y1 - y0) / o.v_repeat;
        mb.quad_uv(tex, a, b, c, d, nrm, [[0.0, 0.0], [o.u_repeat, 0.0], [o.u_repeat, v], [0.0, v]]);
    }
}

/// A flat n-gon cap at height y, facing `up` (1) or down (-1).
#[allow(clippy::too_many_arguments)]
pub fn cap(mb: &mut MeshBuilder, tex: Tex, n: u32, r: f64, y: f64, up: f64, phase: f64) {
    for i in 0..n {
        let a = corner(n, i, r, y, phase);
        let b = corner(n, i + 1, r, y, phase);
        mb.tri_uv(
            tex,
            [0.0, y, 0.0],
            a,
            b,
            [0.0, up, 0.0],
            [0.5, -0.5],
            [0.5 + a[0] / (2.0 * r), -0.5 - a[2] / (2.0 * r)],
            [0.5 + b[0] / (2.0 * r), -0.5 - b[2] / (2.0 * r)],
        );
    }
}

/// An annulus at height y between radii r_in and r_out.
#[allow(clippy::too_many_arguments)]
pub fn ring(
    mb: &mut MeshBuilder,
    tex: Tex,
    n: u32,
    r_in: f64,
    r_out: f64,
    y: f64,
    phase: f64,
    skip: Option<&dyn Fn(u32) -> bool>,
) {
    for i in 0..n {
        if skip.is_some_and(|s| s(i)) {
            continue;
        }
        mb.quad(
            tex,
            corner(n, i, r_in, y, phase),
            corner(n, i + 1, r_in, y, phase),
            corner(n, i + 1, r_out, y, phase),
            corner(n, i, r_out, y, phase),
            [0.0, 1.0, 0.0],
        );
    }
}

/// A ledge: a short n-gon band between y0 and y1 at radius r, its top and bottom rings back to r_in.
#[allow(clippy::too_many_arguments)]
pub fn ledge(
    mb: &mut MeshBuilder,
    tex: Tex,
    n: u32,
    r: f64,
    r_in: f64,
    y0: f64,
    y1: f64,
    phase: f64,
    skip: Option<&dyn Fn(u32) -> bool>,
) {
    taper(mb, tex, n, r, y0, r, y1, Taper { phase, v_repeat: 0.5f64.max(y1 - y0), skip, ..Taper::default() });
    ring(mb, tex, n, r_in, r, y1, phase, skip);
    ring(mb, tex, n, r_in, r, y0, phase, skip);
}

/// ledge without a phase or skipped sides.
#[allow(clippy::too_many_arguments)]
pub fn ledge0(mb: &mut MeshBuilder, tex: Tex, n: u32, r: f64, r_in: f64, y0: f64, y1: f64) {
    ledge(mb, tex, n, r, r_in, y0, y1, 0.0, None);
}

/// A straight wall from p to q on the ground (xz), `thick` across and `h` high, its foot sunk `sink`.
#[allow(clippy::too_many_arguments)]
pub fn wall_run(
    mb: &mut MeshBuilder,
    tex: Tex,
    p: [f64; 2],
    q: [f64; 2],
    thick: f64,
    h: f64,
    sink: f64,
    v_repeat: f64,
) {
    let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
    let len = hypot(&[dx, dz]);
    if len < 1e-3 {
        return;
    }
    let (ux, uz) = (dx / len, dz / len);
    let (nx, nz, t) = (-uz, ux, thick / 2.0);
    let pt = |s: f64, side: f64, y: f64| [p[0] + ux * s + nx * t * side, y, p[1] + uz * s + nz * t * side];
    let (u, v) = (len / v_repeat, -(h + sink) / v_repeat);
    for side in [1.0, -1.0] {
        mb.quad_uv(
            tex,
            pt(0.0, side, -sink),
            pt(len, side, -sink),
            pt(len, side, h),
            pt(0.0, side, h),
            [nx * side, 0.0, nz * side],
            [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]],
        );
    }
    mb.quad_uv(
        tex,
        pt(0.0, 1.0, h),
        pt(len, 1.0, h),
        pt(len, -1.0, h),
        pt(0.0, -1.0, h),
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [u, 0.0], [u, -thick / v_repeat], [0.0, -thick / v_repeat]],
    );
    for (s, sign) in [(0.0, -1.0), (len, 1.0)] {
        mb.quad_uv(
            tex,
            pt(s, 1.0, -sink),
            pt(s, -1.0, -sink),
            pt(s, -1.0, h),
            pt(s, 1.0, h),
            [ux * sign, 0.0, uz * sign],
            [[0.0, 0.0], [thick / v_repeat, 0.0], [thick / v_repeat, v], [0.0, v]],
        );
    }
}

/// wallRun with its default sink (3) and picture (6 m).
pub fn wall_run0(mb: &mut MeshBuilder, tex: Tex, p: [f64; 2], q: [f64; 2], thick: f64, h: f64) {
    wall_run(mb, tex, p, q, thick, h, 3.0, 6.0);
}

/// The merlons along a run on its outer edge.
#[allow(clippy::too_many_arguments)]
pub fn merlons(
    mb: &mut MeshBuilder,
    tex: Tex,
    p: [f64; 2],
    q: [f64; 2],
    thick: f64,
    h: f64,
    w: f64,
    pitch: f64,
    mh: f64,
) {
    let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
    let len = hypot(&[dx, dz]);
    if len < pitch {
        return;
    }
    let (ux, uz) = (dx / len, dz / len);
    let (nx, nz) = (-uz, ux);
    let mut s = pitch / 2.0;
    while s + w / 2.0 < len {
        let cx = p[0] + ux * s + nx * (thick / 2.0 - 0.4);
        let cz = p[1] + uz * s + nz * (thick / 2.0 - 0.4);
        mb.box_(
            tex,
            [cx, h + mh / 2.0, cz],
            [ux.abs() * w + nx.abs() * 0.8 + 0.01, mh, uz.abs() * w + nz.abs() * 0.8 + 0.01],
            0.4,
        );
        s += pitch;
    }
}

/// merlons with their defaults (1.6 wide every 3.6, 1.6 high).
pub fn merlons0(mb: &mut MeshBuilder, tex: Tex, p: [f64; 2], q: [f64; 2], thick: f64, h: f64) {
    merlons(mb, tex, p, q, thick, h, 1.6, 3.6, 1.6);
}

/// A wall's run with a gate `gate` wide about `at` metres along it, a lintel from `gate_h` to its top.
#[allow(clippy::too_many_arguments)]
pub fn gated_run(
    mb: &mut MeshBuilder,
    tex: Tex,
    p: [f64; 2],
    q: [f64; 2],
    thick: f64,
    h: f64,
    at: f64,
    gate: f64,
    gate_h: f64,
    sink: f64,
) {
    let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
    let (ux, uz) = ((q[0] - p[0]) / len, (q[1] - p[1]) / len);
    let pt = |s: f64| [p[0] + ux * s, p[1] + uz * s];
    let (a, b) = (pt(at - gate / 2.0), pt(at + gate / 2.0));
    wall_run(mb, tex, p, a, thick, h, sink, 6.0);
    merlons0(mb, tex, p, a, thick, h);
    wall_run(mb, tex, b, q, thick, h, sink, 6.0);
    merlons0(mb, tex, b, q, thick, h);
    translated(mb, 0.0, gate_h, 0.0, |mb| wall_run(mb, tex, a, b, thick, h - gate_h, 0.0, 6.0));
}

/// roundTower's options.
#[derive(Clone, Copy)]
pub struct RoundTower {
    pub roof_h: Option<f64>,
    pub sides: u32,
    pub wall: Tex,
    pub roof: Tex,
    pub y: f64,
}

impl Default for RoundTower {
    fn default() -> Self {
        RoundTower { roof_h: None, sides: 16, wall: STONE, roof: ROOF, y: 0.0 }
    }
}

/// A round tower at (x, z): its drum, its crenel band, its conical roof.
pub fn round_tower(mb: &mut MeshBuilder, x: f64, z: f64, r: f64, h: f64, o: RoundTower) {
    let roof_h = o.roof_h.unwrap_or(r * 1.4);
    translated(mb, x, o.y, z, |mb| {
        taper(mb, o.wall, o.sides, r, -3.0, r, h, vru(6.0, 2.0));
        ledge0(mb, o.wall, o.sides, r + 0.6, r - 0.2, h, h + 1.8);
        taper(mb, o.roof, o.sides, r + 0.4, h + 1.8, 0.01, h + 1.8 + roof_h, vru(4.0, 2.0));
    });
}

/// A four-sided pyramid over the rectangle centred (cx, cz), its eaves at y0, its apex h above.
#[allow(clippy::too_many_arguments)]
pub fn pyramid(mb: &mut MeshBuilder, tex: Tex, cx: f64, cz: f64, w: f64, d: f64, y0: f64, h: f64) {
    let c = [
        [cx - w / 2.0, y0, cz - d / 2.0],
        [cx + w / 2.0, y0, cz - d / 2.0],
        [cx + w / 2.0, y0, cz + d / 2.0],
        [cx - w / 2.0, y0, cz + d / 2.0],
    ];
    let top = [cx, y0 + h, cz];
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let len = hypot(&[b[0] - a[0], b[2] - a[2]]);
        mb.tri_uv(
            tex,
            a,
            b,
            top,
            outward(a, b, top, [cx, y0, cz]),
            [0.0, 0.0],
            [len / 4.0, 0.0],
            [len / 8.0, -h / 3.0],
        );
    }
}

/// A gabled roof over the rectangle centred (cx, cz), `w` along its ridge (x, or z where `along_x` is false).
#[allow(clippy::too_many_arguments)]
pub fn gable_roof(
    mb: &mut MeshBuilder,
    tex: Tex,
    end_tex: Tex,
    cx: f64,
    cz: f64,
    w: f64,
    d: f64,
    y0: f64,
    h: f64,
    along_x: bool,
    over: f64,
) {
    let pt = |u: f64, y: f64, v: f64| if along_x { [cx + u, y, cz + v] } else { [cx + v, y, cz + u] };
    let (ww, dd) = (w / 2.0 + over, d / 2.0);
    let mid = [cx, y0, cz];
    let slant = hypot(&[dd, h]);
    for side in [1.0, -1.0] {
        let a = pt(-ww, y0, side * dd);
        let b = pt(ww, y0, side * dd);
        let c = pt(ww, y0 + h, 0.0);
        let e = pt(-ww, y0 + h, 0.0);
        let uv = [[0.0, 0.0], [w / 4.0, 0.0], [w / 4.0, -slant / 4.0], [0.0, -slant / 4.0]];
        mb.quad_uv(tex, a, b, c, e, outward(a, b, c, mid), uv);
    }
    for end in [1.0, -1.0] {
        let a = pt((end * w) / 2.0, y0, -dd);
        let b = pt((end * w) / 2.0, y0, dd);
        let top = pt((end * w) / 2.0, y0 + h, 0.0);
        mb.tri_uv(end_tex, a, b, top, outward(a, b, top, mid), [0.0, 0.0], [d / 6.0, 0.0], [d / 12.0, -h / 6.0]);
    }
}

/// A block's walls: a box from y0 to y1 over the rectangle centred (cx, cz).
#[allow(clippy::too_many_arguments)]
pub fn hall(mb: &mut MeshBuilder, tex: Tex, cx: f64, cz: f64, w: f64, d: f64, y0: f64, y1: f64, uv: f64) {
    mb.box_(tex, [cx, (y0 + y1) / 2.0, cz], [w, y1 - y0, d], uv);
}

/// Merlons round the top of a rectangle at height y.
#[allow(clippy::too_many_arguments)]
pub fn crenels(mb: &mut MeshBuilder, tex: Tex, cx: f64, cz: f64, w: f64, d: f64, y: f64, pitch: f64, mw: f64, mh: f64) {
    for (len, fixed, along_x, sign) in
        [(w, d / 2.0, true, -1.0), (w, d / 2.0, true, 1.0), (d, w / 2.0, false, -1.0), (d, w / 2.0, false, 1.0)]
    {
        let mut s = -len / 2.0 + pitch / 2.0;
        while s <= len / 2.0 - pitch / 2.0 + 1e-6 {
            let at = if along_x {
                [cx + s, y + mh / 2.0, cz + sign * (fixed - 0.3)]
            } else {
                [cx + sign * (fixed - 0.3), y + mh / 2.0, cz + s]
            };
            mb.box_(tex, at, if along_x { [mw, mh, 0.6] } else { [0.6, mh, mw] }, 0.4);
            s += pitch;
        }
    }
}

/// crenels with their defaults.
#[allow(clippy::too_many_arguments)]
pub fn crenels0(mb: &mut MeshBuilder, tex: Tex, cx: f64, cz: f64, w: f64, d: f64, y: f64) {
    crenels(mb, tex, cx, cz, w, d, y, 2.6, 1.3, 1.4);
}

/// squareTower's options (`roof_h` None: s * 0.9).
#[derive(Clone, Copy)]
pub struct SquareTower {
    pub roof_h: Option<f64>,
    pub wall: Tex,
    pub roof: Tex,
    pub foot: f64,
}

impl Default for SquareTower {
    fn default() -> Self {
        SquareTower { roof_h: None, wall: STONE, roof: ROOF, foot: -3.0 }
    }
}

/// A square tower at (x, z), side `s`: its shaft, its crenels and a pyramid roof (none at roof_h 0).
pub fn square_tower(mb: &mut MeshBuilder, x: f64, z: f64, s: f64, h: f64, o: SquareTower) {
    let roof_h = o.roof_h.unwrap_or(s * 0.9);
    hall(mb, o.wall, x, z, s, s, o.foot, h, 0.25);
    crenels0(mb, o.wall, x, z, s, s, h);
    if roof_h > 0.0 {
        pyramid(mb, o.roof, x, z, s + 0.8, s + 0.8, h + 1.4, roof_h);
    }
}

/// A dark door's face `w` x `h` at (x, z) on the plane facing `n` ([nx, nz]), a hair proud.
#[allow(clippy::too_many_arguments)]
pub fn dark_door(mb: &mut MeshBuilder, tex: Tex, x: f64, z: f64, w: f64, h: f64, n: [f64; 2], y: f64) {
    let [nx, nz] = n;
    let (tx, tz, e) = (-nz, nx, 0.05);
    let pt = |s: f64, yy: f64| [x + nx * e + tx * s, y + yy, z + nz * e + tz * s];
    mb.quad(tex, pt(-w / 2.0, 0.0), pt(w / 2.0, 0.0), pt(w / 2.0, h), pt(-w / 2.0, h), [nx, 0.0, nz]);
}

/// src/world/capitalShapes.js entranceDoor: a castle's way into its halls, a face `w` x `h` at (x, z) from `y` on the plane facing
/// `n` ([nx, nz]), a hair proud: a dungeon entrance as the model door's doors carry one.
#[allow(clippy::too_many_arguments)]
pub fn entrance_door(x: f64, z: f64, w: f64, h: f64, n: [f64; 2], y: f64) -> crate::mesh::ModelDoor {
    let [nx, nz] = n;
    let (tx, tz, e) = (-nz, nx, 0.05);
    let pt = |s: f64, yy: f64| [x + nx * e + tx * s, y + yy, z + nz * e + tz * s];
    crate::mesh::ModelDoor {
        index: 0,
        door_type: crate::mesh::DoorType::DungeonEntrance,
        vert0: pt(-w / 2.0, 0.0),
        vert1: pt(w / 2.0, 0.0),
        vert2: pt(w / 2.0, h),
        normal: [nx, 0.0, nz],
    }
}

/// A hash in [0, 1) of integers (jitter).
pub fn jitter(k: &[i32]) -> f64 {
    let mut h: u32 = 0x9e3779b9;
    for &v in k {
        h = (h ^ v as u32).wrapping_mul(0x85ebca6b);
        h ^= h >> 13;
        h = h.wrapping_mul(0xc2b2ae35);
        h ^= h >> 16;
    }
    h as f64 / 4294967296.0
}

/// A rock column at (x, z): `n` sides through `levels` ([y, r] up), each corner off by up to `rough`.
#[allow(clippy::too_many_arguments)]
pub fn rock_column(
    mb: &mut MeshBuilder,
    tex: Tex,
    top_tex: Tex,
    x: f64,
    z: f64,
    n: u32,
    levels: &[[f64; 2]],
    rough: f64,
    seed: i32,
) {
    let pt = |i: u32, l: usize| {
        let [y, r] = levels[l];
        let a = ((i % n) as f64 / n as f64) * PI * 2.0;
        let rr = r + (jitter(&[seed, (i % n) as i32, l as i32]) - 0.5) * 2.0 * rough;
        [x + cos(a) * rr, y, z + sin(a) * rr]
    };
    for l in 0..levels.len().saturating_sub(1) {
        let y_mid = (levels[l][0] + levels[l + 1][0]) / 2.0;
        for i in 0..n {
            let (a, b, c, d) = (pt(i, l), pt(i + 1, l), pt(i + 1, l + 1), pt(i, l + 1));
            let h = levels[l + 1][0] - levels[l][0];
            let nrm = outward(a, b, c, [x, y_mid, z]);
            mb.quad_uv(tex, a, b, c, d, nrm, [[0.0, 0.0], [2.0, 0.0], [2.0, -h / 8.0], [0.0, -h / 8.0]]);
        }
    }
    let top = levels.len() - 1;
    let ty = levels[top][0];
    for i in 0..n {
        let (a, b) = (pt(i, top), pt(i + 1, top));
        mb.tri_uv(
            top_tex,
            [x, ty, z],
            a,
            b,
            [0.0, 1.0, 0.0],
            [0.0, 0.0],
            [(a[0] - x) / 8.0, (a[2] - z) / 8.0],
            [(b[0] - x) / 8.0, (b[2] - z) / 8.0],
        );
    }
}

/// A dome at (x, y, z): `n` sides and `rings` bands from radius r to its crown h above; `onion` swells it.
#[allow(clippy::too_many_arguments)]
pub fn dome(mb: &mut MeshBuilder, tex: Tex, x: f64, y: f64, z: f64, r: f64, h: f64, n: u32, rings: u32, onion: f64) {
    let prof = |t: f64| {
        let a = (t * PI) / 2.0;
        let swell = onion * sin(t * PI) * (1.0 - t);
        let k = if onion != 0.0 { 1.0 - t * t * 0.35 } else { 1.0 };
        [0.01f64.max(r * cos(a) * (1.0 + swell)) * k, h * sin(a)]
    };
    for k in 0..rings {
        let [r0, y0] = prof(k as f64 / rings as f64);
        let [r1, y1] = prof((k + 1) as f64 / rings as f64);
        translated(mb, x, y, z, |mb| taper(mb, tex, n, r0, y0, r1, y1, vr(1f64.max(h / 3.0))));
    }
}

/// blob's options.
#[derive(Clone, Copy)]
pub struct Blob {
    pub n: u32,
    pub rings: u32,
    pub rough: f64,
    pub seed: i32,
}

impl Default for Blob {
    fn default() -> Self {
        Blob { n: 10, rings: 6, rough: 0.18, seed: 1 }
    }
}

/// A blob at (x, y, z): an `n`-sided ball of `rings` bands, radii (rx, ry, rz), each corner jittered.
#[allow(clippy::too_many_arguments)]
pub fn blob(mb: &mut MeshBuilder, tex: Tex, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, o: Blob) {
    let (n, rings) = (o.n, o.rings);
    let pt = |i: u32, k: u32| {
        let lat = -PI / 2.0 + (k as f64 / rings as f64) * PI;
        let lon = ((i % n) as f64 / n as f64) * PI * 2.0;
        let j = if k == 0 || k == rings {
            1.0
        } else {
            1.0 + (jitter(&[o.seed, (i % n) as i32, k as i32]) - 0.5) * 2.0 * o.rough
        };
        [x + cos(lat) * cos(lon) * rx * j, y + sin(lat) * ry * j, z + cos(lat) * sin(lon) * rz * j]
    };
    for k in 0..rings {
        for i in 0..n {
            let (a, b, c, d) = (pt(i, k), pt(i + 1, k), pt(i + 1, k + 1), pt(i, k + 1));
            if k == 0 {
                mb.tri_uv(tex, a, c, d, outward(a, c, d, [x, y, z]), [0.0, 0.0], [1.0, -1.0], [0.0, -1.0]);
            } else if k == rings - 1 {
                mb.tri_uv(tex, a, b, c, outward(a, b, c, [x, y, z]), [0.0, 0.0], [1.0, 0.0], [1.0, -1.0]);
            } else {
                mb.quad(tex, a, b, c, d, outward(a, b, c, [x, y, z]));
            }
        }
    }
}

/// A limb from p to q: an `n`-sided tube from radius r0 to r1.
#[allow(clippy::too_many_arguments)]
pub fn limb(mb: &mut MeshBuilder, tex: Tex, p: V3, q: V3, r0: f64, r1: f64, n: u32, v_repeat: f64) {
    let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let len = match hypot(&d) {
        0.0 => 1.0,
        l => l,
    };
    let u = [d[0] / len, d[1] / len, d[2] / len];
    let rf = if u[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let a = [u[1] * rf[2] - u[2] * rf[1], u[2] * rf[0] - u[0] * rf[2], u[0] * rf[1] - u[1] * rf[0]];
    let al = hypot(&a);
    let a = [a[0] / al, a[1] / al, a[2] / al];
    let b = [u[1] * a[2] - u[2] * a[1], u[2] * a[0] - u[0] * a[2], u[0] * a[1] - u[1] * a[0]];
    let at = |c: V3, r: f64, i: u32| {
        let t = (i as f64 / n as f64) * PI * 2.0;
        let (cs, sn) = (cos(t), sin(t));
        [c[0] + (a[0] * cs + b[0] * sn) * r, c[1] + (a[1] * cs + b[1] * sn) * r, c[2] + (a[2] * cs + b[2] * sn) * r]
    };
    for i in 0..n {
        let t = ((i as f64 + 0.5) / n as f64) * PI * 2.0;
        let nrm = [a[0] * cos(t) + b[0] * sin(t), a[1] * cos(t) + b[1] * sin(t), a[2] * cos(t) + b[2] * sin(t)];
        let (u0, u1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let uv: [Uv; 4] = [[u0, 0.0], [u1, 0.0], [u1, -len / v_repeat], [u0, -len / v_repeat]];
        mb.quad_uv(tex, at(p, r0, i), at(p, r0, i + 1), at(q, r1, i + 1), at(q, r1, i), nrm, uv);
    }
}

/// limb with `n` sides and its default picture (6 m).
#[allow(clippy::too_many_arguments)]
pub fn limb_n(mb: &mut MeshBuilder, tex: Tex, p: V3, q: V3, r0: f64, r1: f64, n: u32) {
    limb(mb, tex, p, q, r0, r1, n, 6.0);
}

/// A figure's local frame at (x, z) facing `face`: a point `f` forward, `s` to its right, `y` up.
pub fn framed(x: f64, z: f64, face: [f64; 2]) -> impl Fn(f64, f64, f64) -> V3 {
    move |f, s, y| [x + face[0] * f - face[1] * s, y, z + face[1] * f + face[0] * s]
}

/// A robed figure `h` tall from `y` at (x, z) facing `face`, its arms by its `pose` (0..=3).
#[allow(clippy::too_many_arguments)]
pub fn robed_figure(mb: &mut MeshBuilder, tex: Tex, x: f64, z: f64, y: f64, h: f64, face: [f64; 2], pose: i32) {
    let p = framed(x, z, face);
    let k = h / 6.5;
    translated(mb, x, y, z, |mb| {
        taper(mb, tex, 10, 1.15 * k, 0.0, 0.62 * k, 3.9 * k, vr(3.0));
        taper(mb, tex, 10, 0.62 * k, 3.9 * k, 0.78 * k, 4.9 * k, vr(2.0));
        taper(mb, tex, 10, 0.78 * k, 4.9 * k, 0.3 * k, 5.25 * k, vr(1.0));
    });
    let o = Blob { n: 8, rings: 5, rough: 0.0, seed: 0xd1 + pose };
    blob(mb, tex, x, y + 5.75 * k, z, 0.42 * k, 0.52 * k, 0.42 * k, o);
    let sh = |side: f64| p(0.0, side * 0.78 * k, y + 4.75 * k);
    let hand = |side: f64| match pose {
        0 => p(0.75 * k, side * 0.35 * k, y + 3.6 * k),
        1 if side > 0.0 => p(0.2 * k, 1.0 * k, y + 7.4 * k),
        1 => p(0.25 * k, -0.9 * k, y + 3.2 * k),
        2 => p(0.6 * k, side * 1.6 * k, y + 6.6 * k),
        _ if side > 0.0 => p(0.55 * k, 0.95 * k, y + 3.9 * k),
        _ => p(0.7 * k, -0.4 * k, y + 3.7 * k),
    };
    for side in [1.0, -1.0] {
        limb_n(mb, tex, sh(side), hand(side), 0.26 * k, 0.18 * k, 6);
    }
    if pose == 3 {
        limb_n(mb, tex, p(0.55 * k, 0.95 * k, y), p(0.55 * k, 0.95 * k, y + 7.2 * k), 0.12 * k, 0.12 * k, 6);
    }
}
