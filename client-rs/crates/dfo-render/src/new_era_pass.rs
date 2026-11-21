//! The New Era, drawn (src/render/newEraPass.js NewEraPassRenderer.draw): the world's part of the show, after the
//! world's passes. The sky at the far plane (its burning, each blast's glow, its cracks), each shock's dome, and the
//! mushroom clouds' puffs far to near. The show is the New Era host's (dfo-app hosts/exterior/new_era.rs, from
//! src/scenes/newEraHost.js draw); the colours are src/world/newEraEvent.js's.
//!
//! The ground's cracks (NEWERA_GROUND_VS/FS) are cut from a grid the host lays (newEraHost.js layGrid).
//!
//! Not drawn (flag-back): the gunship and its bombs (newEraPass.js gunshipMesh, bombMesh, NEWERA_MESH_VS/FS). The
//! white canvas is the HUD's
//! (src/ui/newEraCanvas.js), not this pass's.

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

/// What the host hands the pass a frame (newEraPass.js draw's `show`, less the plane and the bombs).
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
        }
    }

    /// The frame's show (None: nothing), seen from `eye`. Answers how many draws it will make.
    pub fn set(&mut self, device: &wgpu::Device, show: Option<&NewEraShow>, eye: [f32; 3]) -> usize {
        self.sky_on = false;
        self.domes = None;
        self.puffs = None;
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
        usize::from(self.sky_on)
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
