//! The New Era, drawn (src/render/newEraPass.js NewEraPassRenderer.draw): the world's part of the show, after the
//! world's passes. The sky at the far plane (its burning, each blast's glow, its cracks), each shock's dome, and the
//! mushroom clouds' puffs far to near. The show is the New Era host's (dfo-app hosts/exterior/new_era.rs, from
//! src/scenes/newEraHost.js draw); the colours are src/world/newEraEvent.js's.
//!
//! The ground's cracks (NEWERA_GROUND_VS/FS) are cut from a grid the host lays (newEraHost.js layGrid).
//!
//! The gunship and its bombs are meshes built once (gunshipMesh, bombMesh) and drawn at the host's models
//! (NEWERA_MESH_VS/FS). The white canvas is the HUD's (src/ui/newEraCanvas.js), not this pass's.

use crate::creature_pass::OVER_KEEP_ALPHA;
use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// src/world/newEraEvent.js NEWERA_DROPS.length (NEWERA_GLOWS_MAX) and NEWERA_SKY_CRACKS.
pub const NEWERA_GLOWS_MAX: usize = 5;
pub const NEWERA_SKY_CRACKS: usize = 3;
/// src/world/newEraEvent.js NEWERA_FIRE, NEWERA_SMOKE, NEWERA_BURN, NEWERA_WHITE.
pub const NEWERA_FIRE: [[f32; 3]; 3] = [[1.0, 0.98, 0.9], [1.0, 0.78, 0.35], [0.92, 0.36, 0.08]];
pub const NEWERA_SMOKE: [f32; 3] = [0.4, 0.34, 0.3];
pub const NEWERA_BURN: [f32; 3] = [0.95, 0.5, 0.2];
pub const NEWERA_WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// newEraPass.js domeMesh's defaults.
pub const DOME_RINGS: usize = 8;
pub const DOME_SEGS: usize = 24;

/// A mushroom cloud's puff, in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShowPuff {
    pub at: [f32; 3],
    pub size: f32,
    pub heat: f32,
    pub alpha: f32,
    pub seed: f32,
}

/// The ground's cracks (newEraPass.js draw's `show.ground`): how far they have run, the scene's origin against where
/// they were first seen, where they spread from, their reach and cell, and the grid (triangles, xyz) they are cut from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShowGround {
    pub crack: f32,
    pub anchor: [f32; 2],
    pub origin: [f32; 2],
    pub reach: f32,
    pub cell: f32,
    pub grid: Vec<f32>,
}

/// What the host hands the pass a frame (newEraPass.js draw's `show`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewEraShow {
    pub burn: f32,
    /// Each blast's glow: its unit way from the eye and its strength.
    pub glows: Vec<([f32; 3], f32)>,
    pub sky_crack: f32,
    pub sky_from: Vec<[f32; 3]>,
    pub sky_offset: [f32; 3],
    /// Each shock's dome: ground zero, radius, alpha.
    pub domes: Vec<([f32; 3], f32, f32)>,
    pub puffs: Vec<ShowPuff>,
    /// The show's seconds (any clock; wrapped to 600 s here).
    pub seconds: f64,
    /// newEraPass.js draw's `lum`: the light the smoke takes.
    pub lum: f32,
    pub ground: Option<ShowGround>,
    /// The gunship's model matrix (column major, newEraModel), and each falling bomb's.
    pub plane: Option<[f32; 16]>,
    pub bombs: Vec<[f32; 16]>,
}

/// src/world/newEraEvent.js NEWERA_HULL .. NEWERA_BOMB.
pub const NEWERA_HULL: [f32; 3] = [0.36, 0.38, 0.4];
pub const NEWERA_HULL_DARK: [f32; 3] = [0.22, 0.23, 0.25];
pub const NEWERA_GUN: [f32; 3] = [0.12, 0.12, 0.13];
pub const NEWERA_COAT: [f32; 3] = [0.45, 0.27, 0.13];
pub const NEWERA_MANE: [f32; 3] = [0.08, 0.06, 0.05];
pub const NEWERA_BLAZE: [f32; 3] = [0.93, 0.91, 0.87];
pub const NEWERA_EYE: [f32; 3] = [0.03, 0.03, 0.03];
pub const NEWERA_BOMB: [f32; 3] = [0.55, 0.52, 0.2];
/// newEraPass.js NEWERA_MESH_STRIDE: place, normal, colour, disc place.
pub const NEWERA_MESH_STRIDE: usize = 11;
const SOLID: [f32; 2] = [9.0, 9.0];

type P = [f32; 3];
fn vertex(out: &mut Vec<f32>, pos: P, nrm: P, rgb: P, uv: [f32; 2]) {
    out.extend_from_slice(&pos);
    out.extend_from_slice(&nrm);
    out.extend_from_slice(&rgb);
    out.extend_from_slice(&uv);
}
fn unit(v: P) -> P {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let l = if l == 0.0 { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn quad(out: &mut Vec<f32>, c: [P; 4], nrm: P, rgb: P) {
    for i in [0, 1, 2, 0, 2, 3] {
        vertex(out, c[i], nrm, rgb, SOLID);
    }
}
/// newEraPass.js box
fn mesh_box(out: &mut Vec<f32>, m: P, size: P, rgb: P) {
    let h = size.map(|s| s / 2.0);
    let c = |x: f32, y: f32, z: f32| [m[0] + x * h[0], m[1] + y * h[1], m[2] + z * h[2]];
    quad(out, [c(1., -1., -1.), c(1., 1., -1.), c(1., 1., 1.), c(1., -1., 1.)], [1., 0., 0.], rgb);
    quad(out, [c(-1., -1., 1.), c(-1., 1., 1.), c(-1., 1., -1.), c(-1., -1., -1.)], [-1., 0., 0.], rgb);
    quad(out, [c(-1., 1., -1.), c(-1., 1., 1.), c(1., 1., 1.), c(1., 1., -1.)], [0., 1., 0.], rgb);
    quad(out, [c(-1., -1., 1.), c(-1., -1., -1.), c(1., -1., -1.), c(1., -1., 1.)], [0., -1., 0.], rgb);
    quad(out, [c(-1., -1., 1.), c(1., -1., 1.), c(1., 1., 1.), c(-1., 1., 1.)], [0., 0., 1.], rgb);
    quad(out, [c(1., -1., -1.), c(-1., -1., -1.), c(-1., 1., -1.), c(1., 1., -1.)], [0., 0., -1.], rgb);
}
/// newEraPass.js tube
#[allow(clippy::too_many_arguments)]
fn tube(out: &mut Vec<f32>, a: P, b: P, r0: f32, r1: f32, rgb: P, segs: usize) {
    let axis = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let side = unit(cross(if axis[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }, axis));
    let other = cross(axis, side);
    let ring = |c: P, r: f32, ang: f32| {
        let (s, co) = ang.sin_cos();
        let w = [side[0] * co + other[0] * s, side[1] * co + other[1] * s, side[2] * co + other[2] * s];
        ([c[0] + w[0] * r, c[1] + w[1] * r, c[2] + w[2] * r], w)
    };
    let back = [-axis[0], -axis[1], -axis[2]];
    let tau = 2.0 * std::f32::consts::PI;
    for i in 0..segs {
        let (a0, a1) = (i as f32 / segs as f32 * tau, (i + 1) as f32 / segs as f32 * tau);
        let (p00, p01, p10, p11) = (ring(a, r0, a0), ring(a, r0, a1), ring(b, r1, a0), ring(b, r1, a1));
        for c in [p00, p10, p11, p00, p11, p01] {
            vertex(out, c.0, c.1, rgb, SOLID);
        }
        vertex(out, a, back, rgb, SOLID);
        vertex(out, p01.0, back, rgb, SOLID);
        vertex(out, p00.0, back, rgb, SOLID);
        vertex(out, b, axis, rgb, SOLID);
        vertex(out, p10.0, axis, rgb, SOLID);
        vertex(out, p11.0, axis, rgb, SOLID);
    }
}
/// newEraPass.js blob
fn blob(out: &mut Vec<f32>, c: P, r: P, rgb: P, rings: usize, segs: usize) {
    let spot = |ri: usize, si: usize| {
        let lat = ri as f32 / rings as f32 * std::f32::consts::PI - std::f32::consts::FRAC_PI_2;
        let lon = si as f32 / segs as f32 * 2.0 * std::f32::consts::PI;
        let s = [lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()];
        ([c[0] + s[0] * r[0], c[1] + s[1] * r[1], c[2] + s[2] * r[2]], unit([s[0] / r[0], s[1] / r[1], s[2] / r[2]]))
    };
    for ri in 0..rings {
        for si in 0..segs {
            let (p00, p01, p10, p11) = (spot(ri, si), spot(ri, si + 1), spot(ri + 1, si), spot(ri + 1, si + 1));
            for p in [p00, p10, p11, p00, p11, p01] {
                vertex(out, p.0, p.1, rgb, SOLID);
            }
        }
    }
}
/// newEraPass.js disc: a propeller's, facing +z.
fn disc(out: &mut Vec<f32>, c: P, radius: f32) {
    let corners = [[-1.0f32, -1.0], [1., -1.], [1., 1.], [-1., 1.]];
    for i in [0, 1, 2, 0, 2, 3] {
        let [x, y] = corners[i];
        vertex(out, [c[0] + x * radius, c[1] + y * radius, c[2]], [0., 0., 1.], NEWERA_GUN, [x, y]);
    }
}

/// newEraPass.js gunshipMesh: in a real gunship's metres, +z its nose, +y its roof, +x its port side.
pub fn gunship_mesh() -> Vec<f32> {
    let mut o = Vec::new();
    let dark = NEWERA_COAT.map(|p| p * 0.8);
    tube(&mut o, [0., 0., -12.], [0., 0., 12.], 2.2, 2.2, NEWERA_HULL, 16);
    tube(&mut o, [0., 0.3, -12.], [0., 1.6, -21.], 2.2, 0.5, NEWERA_HULL, 16);
    mesh_box(&mut o, [0., 2.3, 1.5], [40., 0.55, 4.4], NEWERA_HULL);
    for [x, y, z0, z1] in [[5.6, 1.7, -1., 4.6], [-5.6, 1.7, -1., 4.6], [10.8, 1.8, -0.8, 4.4], [-10.8, 1.8, -0.8, 4.4]]
    {
        tube(&mut o, [x, y, z0], [x, y, z1], 0.8, 0.65, NEWERA_HULL_DARK, 12);
        blob(&mut o, [x, y, z1 + 0.3], [0.35, 0.35, 0.6], NEWERA_GUN, 6, 8);
        disc(&mut o, [x, y, z1 + 0.45], 2.05);
    }
    mesh_box(&mut o, [0., 5.5, -18.2], [0.45, 7.5, 4.2], NEWERA_HULL);
    mesh_box(&mut o, [0., 1.6, -18.6], [15., 0.35, 3.], NEWERA_HULL);
    mesh_box(&mut o, [2.15, -1.3, 0.5], [1.1, 1.3, 7.], NEWERA_HULL_DARK);
    mesh_box(&mut o, [-2.15, -1.3, 0.5], [1.1, 1.3, 7.], NEWERA_HULL_DARK);
    tube(&mut o, [2.1, -0.4, -5.5], [4.8, -0.9, -5.5], 0.35, 0.3, NEWERA_GUN, 12);
    tube(&mut o, [2.1, -0.3, -1.8], [4., -0.6, -1.8], 0.25, 0.22, NEWERA_GUN, 12);
    tube(&mut o, [2.1, -0.5, 7.5], [3.6, -0.7, 7.5], 0.3, 0.3, NEWERA_GUN, 12);
    tube(&mut o, [0., 0.2, 11.5], [0., 1.2, 16.5], 2.1, 1.5, NEWERA_COAT, 16);
    blob(&mut o, [0., 1.6, 18.5], [1.55, 1.8, 2.8], NEWERA_COAT, 8, 12);
    blob(&mut o, [0., 0.6, 21.2], [1.25, 1.15, 1.7], dark, 8, 12);
    blob(&mut o, [0., 1.95, 20.2], [0.35, 0.9, 1.6], NEWERA_BLAZE, 6, 8);
    for side in [1.0f32, -1.0] {
        blob(&mut o, [side * 1.42, 2.2, 19.2], [0.32, 0.4, 0.4], NEWERA_EYE, 5, 8);
        blob(&mut o, [side * 0.55, 0.3, 22.75], [0.22, 0.22, 0.22], NEWERA_EYE, 4, 6);
        tube(&mut o, [side * 0.7, 3., 17.6], [side * 0.85, 4.6, 17.], 0.45, 0.05, NEWERA_COAT, 8);
    }
    for k in 0..7 {
        let k = k as f32;
        mesh_box(&mut o, [0., 2.25 + 0.1 * k, 11.5 + k], [0.5, 0.9, 0.95], NEWERA_MANE);
    }
    mesh_box(&mut o, [0., 3.3, 18.2], [0.5, 0.6, 1.], NEWERA_MANE);
    o
}

/// newEraPass.js bombMesh: about 3.3 m long, +z its nose.
pub fn bomb_mesh() -> Vec<f32> {
    let mut o = Vec::new();
    blob(&mut o, [0., 0., 0.35], [0.76, 0.76, 1.15], NEWERA_BOMB, 8, 14);
    tube(&mut o, [0., 0., -0.6], [0., 0., -1.2], 0.5, 0.25, NEWERA_BOMB, 12);
    for [x, y, w, t] in [[0., 0.62, 1.3, 0.06], [0., -0.62, 1.3, 0.06], [0.62, 0., 0.06, 1.3], [-0.62, 0., 0.06, 1.3]] {
        mesh_box(&mut o, [x, y, -1.25], [w, t, 0.7], NEWERA_BOMB);
    }
    o
}

/// newEraModel: column major, x along `left`, y along `up`, z along `forward`, scaled, at `pos`.
pub fn new_era_model(pos: [f64; 3], left: [f64; 3], up: [f64; 3], forward: [f64; 3], scale: f64) -> [f32; 16] {
    let s = |v: [f64; 3]| v.map(|c| (c * scale) as f32);
    let (l, u, f) = (s(left), s(up), s(forward));
    let p = pos.map(|c| c as f32);
    [l[0], l[1], l[2], 0., u[0], u[1], u[2], 0., f[0], f[1], f[2], 0., p[0], p[1], p[2], 1.]
}

/// newEraFrameOf: a thing flying along `dir`: (forward, left, up), the up as near the sky's as it can be.
pub fn new_era_frame_of(dir: [f64; 3]) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let u3 = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let l = if l == 0.0 { 1.0 } else { l };
        v.map(|c| c / l)
    };
    let c3 =
        |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let forward = u3(dir);
    let left = u3(c3(if forward[1].abs() > 0.98 { [0., 0., 1.] } else { [0., 1., 0.] }, forward));
    (forward, left, c3(forward, left))
}

/// newEraPass.js draw `lum`: max(0.35, mean ambient + 0.6 sun), 1 with no light.
pub fn show_lum(ambient: Option<[f32; 3]>, sun: f32) -> f32 {
    ambient.map_or(1.0, |a| (0.35f32).max((a[0] + a[1] + a[2]) / 3.0 + 0.6 * sun))
}

/// newEraPass.js domeMesh: a unit half-sphere, triangles, xyz a vertex.
pub fn dome_mesh(rings: usize, segs: usize) -> Vec<f32> {
    let spot = |r: usize, s: usize| {
        let lat = (r as f64 / rings as f64) * std::f64::consts::FRAC_PI_2;
        let lon = (s as f64 / segs as f64) * std::f64::consts::TAU;
        [(lat.cos() * lon.cos()) as f32, lat.sin() as f32, (lat.cos() * lon.sin()) as f32]
    };
    let mut out = Vec::with_capacity(rings * segs * 18);
    for r in 0..rings {
        for s in 0..segs {
            let (p00, p01, p10, p11) = (spot(r, s), spot(r, s + 1), spot(r + 1, s), spot(r + 1, s + 1));
            for p in [p00, p10, p11, p00, p11, p01] {
                out.extend_from_slice(&p);
            }
        }
    }
    out
}

fn v3(c: [f32; 3]) -> String {
    format!("vec3<f32>({:.4}, {:.4}, {:.4})", c[0], c[1], c[2])
}

/// The block every program of the pass reads, the colours and newEraPass.js HASH.
fn head() -> String {
    format!(
        "struct NewEra {{
  misc: vec4<f32>,                  // x = uBurn, y = uCrack, z = uTime, w = uLight
  offset: vec4<f32>,                // uOffset
  ways: array<vec4<f32>, {NEWERA_SKY_CRACKS}>,     // uFrom
  glows: array<vec4<f32>, {NEWERA_GLOWS_MAX}>,     // uGlowDir, w = uGlow
}};
@group(1) @binding(0) var<uniform> ne: NewEra;
const GLOWS: i32 = {NEWERA_GLOWS_MAX};
const CRACKS: i32 = {NEWERA_SKY_CRACKS};
const BURN: vec3<f32> = {};
const WHITE: vec3<f32> = {};
const SMOKE: vec3<f32> = {};
const FIRE0: vec3<f32> = {};
const FIRE1: vec3<f32> = {};
const FIRE2: vec3<f32> = {};
fn rh(n: f32) -> f32 {{ return fract(sin(n) * 43758.5453); }}
fn vn(p: vec2<f32>) -> f32 {{
  let i = floor(p);
  var q = fract(p);
  q = q * q * (3.0 - 2.0 * q);
  let a = rh(dot(i, vec2<f32>(1.0, 57.0)));
  let b = rh(dot(i + vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 57.0)));
  let c = rh(dot(i + vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 57.0)));
  let d = rh(dot(i + vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 57.0)));
  return mix(mix(a, b, q.x), mix(c, d, q.x), q.y);
}}
",
        v3(NEWERA_BURN),
        v3(NEWERA_WHITE),
        v3(NEWERA_SMOKE),
        v3(NEWERA_FIRE[0]),
        v3(NEWERA_FIRE[1]),
        v3(NEWERA_FIRE[2]),
    )
}

pub(crate) fn sources() -> [String; 3] {
    [
        head() + include_str!("shaders/new_era_sky.wgsl"),
        head() + include_str!("shaders/new_era_dome.wgsl"),
        head() + include_str!("shaders/new_era_puff.wgsl"),
    ]
}

pub(crate) fn ground_source() -> String {
    head() + include_str!("shaders/new_era_ground.wgsl")
}

pub(crate) fn mesh_source() -> String {
    head() + &format!("const GUN: vec3<f32> = {};\n", v3(NEWERA_GUN)) + include_str!("shaders/new_era_mesh.wgsl")
}

/// The uniform block of a show.
pub fn show_block(show: &NewEraShow) -> Vec<f32> {
    let time = show.seconds.rem_euclid(600.0) as f32;
    let mut b = vec![show.burn.clamp(0.0, 1.0), show.sky_crack.clamp(0.0, 1.0), time, show.lum];
    b.extend_from_slice(&[show.sky_offset[0], show.sky_offset[1], show.sky_offset[2], 0.0]);
    for j in 0..NEWERA_SKY_CRACKS {
        let f = show.sky_from.get(j).copied().unwrap_or([0.0; 3]);
        b.extend_from_slice(&[f[0], f[1], f[2], 0.0]);
    }
    let glows: Vec<_> = show.glows.iter().filter(|g| g.1 > 0.001).take(NEWERA_GLOWS_MAX).collect();
    for k in 0..NEWERA_GLOWS_MAX {
        let (d, s) = glows.get(k).map_or(([0.0; 3], 0.0), |g| (g.0, g.1));
        b.extend_from_slice(&[d[0], d[1], d[2], s]);
    }
    b
}

/// The puffs far to near from `eye`, as the instance stream (at, size | heat, alpha, seed, 0).
pub fn puff_stream(puffs: &[ShowPuff], eye: [f32; 3]) -> Vec<f32> {
    let far = |p: &ShowPuff| (0..3).map(|i| (p.at[i] - eye[i]).powi(2)).sum::<f32>();
    let mut list: Vec<_> =
        puffs.iter().filter(|p| p.at.iter().all(|v| v.is_finite()) && p.size > 0.0 && p.alpha > 0.001).collect();
    list.sort_by(|a, b| far(b).total_cmp(&far(a)));
    list.iter().flat_map(|p| [p.at[0], p.at[1], p.at[2], p.size, p.heat, p.alpha, p.seed, 0.0]).collect()
}

pub struct NewEraPass {
    sky: wgpu::RenderPipeline,
    dome: wgpu::RenderPipeline,
    puff: wgpu::RenderPipeline,
    dome_mesh: (wgpu::Buffer, u32),
    layout: wgpu::BindGroupLayout,
    group: Option<wgpu::BindGroup>,
    sky_on: bool,
    domes: Option<(wgpu::Buffer, u32)>,
    puffs: Option<(wgpu::Buffer, u32)>,
    ground: wgpu::RenderPipeline,
    ground_layout: wgpu::BindGroupLayout,
    /// The grid, its vertex count, the block it was drawn with and the grid it was made from (made again on a change).
    grid: Option<(wgpu::Buffer, u32, wgpu::BindGroup, Vec<f32>)>,
    mesh: wgpu::RenderPipeline,
    model_layout: wgpu::BindGroupLayout,
    plane_mesh: (wgpu::Buffer, u32),
    bomb_mesh: (wgpu::Buffer, u32),
    /// The frame's models: the plane's or a bomb's (true: the plane), each with its block.
    models: Vec<(bool, wgpu::BindGroup)>,
}

impl NewEraPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let [sky_src, dome_src, puff_src] = sources();
        let inst = |loc0: u32| wgpu::VertexBufferLayout {
            array_stride: 32,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: if loc0 == 0 {
                &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 1 },
                ]
            } else {
                &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 1 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
                ]
            },
        };
        let make = |label: &str, src: &str, buffers: &[Option<wgpu::VertexBufferLayout>], compare| {
            let module = shader(device, label, src);
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &[frame_layout, &layout],
                    buffers,
                    cull: None,
                    depth_write: false,
                    depth_compare: compare,
                    blend: Some(OVER_KEEP_ALPHA),
                },
            )
        };
        let sky = make("new era sky", &sky_src, &[], wgpu::CompareFunction::LessEqual);
        let dome_vb = wgpu::VertexBufferLayout {
            array_stride: 12,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        };
        let dome = make("new era dome", &dome_src, &[Some(dome_vb), Some(inst(1))], wgpu::CompareFunction::Less);
        let puff = make("new era puff", &puff_src, &[Some(inst(0))], wgpu::CompareFunction::Less);
        let ground_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let ground = {
            let module = shader(device, "new era ground", &ground_source());
            pipeline(
                device,
                format,
                PipeDesc {
                    label: "new era ground",
                    module: &module,
                    layouts: &[frame_layout, &layout, &ground_layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                    })],
                    cull: None,
                    depth_write: false,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    blend: Some(OVER_KEEP_ALPHA),
                },
            )
        };
        let model_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX);
        let mesh_pipe = {
            let module = shader(device, "new era mesh", &mesh_source());
            let f = NEWERA_MESH_STRIDE as u64 * 4;
            pipeline(
                device,
                format,
                PipeDesc {
                    label: "new era mesh",
                    module: &module,
                    layouts: &[frame_layout, &layout, &model_layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: f,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2],
                    })],
                    cull: None,
                    depth_write: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend: None,
                },
            )
        };
        let built = |v: Vec<f32>| {
            let n = (v.len() / NEWERA_MESH_STRIDE) as u32;
            (buffer(device, bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX), n)
        };
        let (plane_mesh, bomb_mesh) = (built(gunship_mesh()), built(bomb_mesh()));
        let mesh = dome_mesh(DOME_RINGS, DOME_SEGS);
        let dome_mesh =
            (buffer(device, bytemuck::cast_slice(&mesh), wgpu::BufferUsages::VERTEX), (mesh.len() / 3) as u32);
        NewEraPass {
            sky,
            dome,
            puff,
            dome_mesh,
            layout,
            group: None,
            sky_on: false,
            domes: None,
            puffs: None,
            ground,
            ground_layout,
            grid: None,
            mesh: mesh_pipe,
            model_layout,
            plane_mesh,
            bomb_mesh,
            models: Vec::new(),
        }
    }

    /// The frame's show (None: nothing), seen from `eye`. Answers how many draws it will make.
    pub fn set(&mut self, device: &wgpu::Device, show: Option<&NewEraShow>, eye: [f32; 3]) -> usize {
        self.sky_on = false;
        self.domes = None;
        self.puffs = None;
        self.models.clear();
        let Some(show) = show else {
            self.group = None;
            self.grid = None;
            return 0;
        };
        let block = show_block(show);
        self.sky_on = block[0] > 0.001 || block[1] > 0.001 || show.glows.iter().any(|g| g.1 > 0.001);
        self.group = Some(uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1);
        let vb = |v: &[f32]| buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX);
        let domes: Vec<f32> = show
            .domes
            .iter()
            .filter(|d| d.2 > 0.001 && d.1 > 0.0)
            .flat_map(|(at, r, a)| [at[0], at[1], at[2], *r, *a, 0.0, 0.0, 0.0])
            .collect();
        if !domes.is_empty() {
            self.domes = Some((vb(&domes), (domes.len() / 8) as u32));
        }
        let puffs = puff_stream(&show.puffs, eye);
        if !puffs.is_empty() {
            self.puffs = Some((vb(&puffs), (puffs.len() / 8) as u32));
        }
        // the ground's cracks: the grid made again only when the host lays another
        match show.ground.as_ref().filter(|g| g.crack > 0.001 && g.grid.len() >= 9) {
            None => self.grid = None,
            Some(g) => {
                let block = [g.anchor[0], g.anchor[1], g.origin[0], g.origin[1], g.crack, g.reach, g.cell, 0.0];
                let bg = uniform_group(device, &self.ground_layout, bytemuck::cast_slice(&block)).1;
                let same = self.grid.as_ref().is_some_and(|x| x.3 == g.grid);
                let (buf, n) = match self.grid.take() {
                    Some((b, n, _, _)) if same => (b, n),
                    _ => (vb(&g.grid), (g.grid.len() / 3) as u32),
                };
                self.grid = Some((buf, n, bg, g.grid.clone()));
            }
        }
        for (plane, m) in show.plane.iter().map(|m| (true, m)).chain(show.bombs.iter().map(|m| (false, m))) {
            self.models.push((plane, uniform_group(device, &self.model_layout, bytemuck::cast_slice(m)).1));
        }
        self.models.len()
            + usize::from(self.sky_on)
            + usize::from(self.domes.is_some())
            + usize::from(self.puffs.is_some())
            + usize::from(self.grid.is_some())
    }

    /// The sky, the domes and the puffs, after the world (the flats' stage, as the Rocket's). Bind group 0 bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(g) = &self.group else { return };
        if self.sky_on {
            pass.set_pipeline(&self.sky);
            pass.set_bind_group(1, g, &[]);
            pass.draw(0..3, 0..1);
        }
        // the gunship and its bombs: solid, depth written (newEraPass.js draw, depthMask(true))
        if !self.models.is_empty() {
            pass.set_pipeline(&self.mesh);
            pass.set_bind_group(1, g, &[]);
            for (plane, bg) in &self.models {
                let (b, n) = if *plane { &self.plane_mesh } else { &self.bomb_mesh };
                pass.set_bind_group(2, bg, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..*n, 0..1);
            }
        }
        if let Some((b, n, bg, _)) = &self.grid {
            pass.set_pipeline(&self.ground);
            pass.set_bind_group(1, g, &[]);
            pass.set_bind_group(2, bg, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
        if let Some((b, n)) = &self.domes {
            pass.set_pipeline(&self.dome);
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, self.dome_mesh.0.slice(..));
            pass.set_vertex_buffer(1, b.slice(..));
            pass.draw(0..self.dome_mesh.1, 0..*n);
        }
        if let Some((b, n)) = &self.puffs {
            pass.set_pipeline(&self.puff);
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..6, 0..*n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_validate() {
        for (i, s) in sources().iter().enumerate() {
            crate::creature_pass::tests::validate(&format!("new era {i}"), s);
        }
        crate::creature_pass::tests::validate("new era ground", &ground_source());
        crate::creature_pass::tests::validate("new era mesh", &mesh_source());
    }

    #[test]
    fn the_meshes_and_models_are_the_js() {
        let b = bomb_mesh();
        // blob 8x14x6, tube 12x12, four boxes of 36
        assert_eq!(b.len() / NEWERA_MESH_STRIDE, 8 * 14 * 6 + 12 * 12 + 4 * 36);
        let g = gunship_mesh();
        assert_eq!(g.len() % NEWERA_MESH_STRIDE, 0);
        // the propellers' discs carry their own place, the rest 9 9
        let discs = g.chunks(NEWERA_MESH_STRIDE).filter(|v| v[9] < 5.0).count();
        assert_eq!(discs, 4 * 6);
        let (f, l, u) = new_era_frame_of([0.0, 0.0, 2.0]);
        assert_eq!((f, l, u), ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        let m = new_era_model([1.0, 2.0, 3.0], l, u, f, 9.0);
        assert_eq!((m[0], m[5], m[10], m[12], m[15]), (9.0, 9.0, 9.0, 1.0, 1.0));
    }

    #[test]
    fn the_dome_is_the_js_half_sphere() {
        let m = dome_mesh(DOME_RINGS, DOME_SEGS);
        assert_eq!(m.len(), 8 * 24 * 6 * 3);
        assert_eq!(&m[..3], &[1.0, 0.0, 0.0]);
        // every vertex on the unit sphere, none under the ground
        for p in m.chunks(3) {
            assert!(((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - 1.0).abs() < 1e-5 && p[1] >= 0.0);
        }
    }

    #[test]
    fn puffs_go_far_to_near_and_the_block_wraps_the_clock() {
        let p = |z: f32| ShowPuff { at: [0.0, 0.0, z], size: 1.0, heat: 0.5, alpha: 1.0, seed: 0.0 };
        let s = puff_stream(&[p(1.0), p(9.0), p(4.0), ShowPuff { alpha: 0.0, ..p(5.0) }], [0.0; 3]);
        assert_eq!(s.len(), 24);
        assert_eq!((s[2], s[10], s[18]), (9.0, 4.0, 1.0));
        let show = NewEraShow { burn: 2.0, seconds: 610.0, glows: vec![([0.0, 1.0, 0.0], 0.5)], ..Default::default() };
        let b = show_block(&show);
        assert_eq!(b.len(), 4 + 4 + 12 + 20);
        assert_eq!((b[0], b[2]), (1.0, 10.0));
        assert_eq!(&b[20..24], &[0.0, 1.0, 0.0, 0.5]);
        assert_eq!(show_lum(None, 0.0), 1.0);
        assert!((show_lum(Some([0.0; 3]), 0.0) - 0.35).abs() < 1e-7);
    }
}
