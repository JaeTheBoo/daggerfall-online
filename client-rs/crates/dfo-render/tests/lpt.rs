//! The low-poly trees' fragment chunk (src/render/lowPolyTreesGlsl.js's WGSL) on the GPU: a flat keeps its texel, the
//! crossfade's screen-door keeps its share of a far picture's and a handed-over tree's fragments, a tree's shade lies
//! on its texel and the canopy veil thins a tree between the eye and the traveller. Skips without an adapter unless
//! `DFO_REQUIRE_GPU`.

use dfo_render::low_poly_trees::LPT_WGSL;
use dfo_render::{wgpu, Gpu};

const N: u32 = 16;

const HARNESS: &str = r#"
fn bayer4(p: vec2<f32>) -> f32 {
  let x = u32(p.x) & 3u;
  let y = u32(p.y) & 3u;
  let z = x ^ y;
  return f32(((z & 1u) << 3u) | ((y & 1u) << 2u) | (z & 2u) | ((y >> 1u) & 1u)) / 16.0;
}
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
const CLEARED: vec4<f32> = vec4<f32>(1.0, 0.0, 0.0, 0.0);
const KEPT: vec4<f32> = vec4<f32>(0.0, 1.0, 0.0, 0.4);
const NO_FOCUS: vec4<f32> = vec4<f32>(0.0);
fn run(pos: vec4<f32>, fade: f32, focus: vec4<f32>) -> vec4<f32> {
  return lpt_texel(CLEARED, KEPT, vec3<f32>(0.5), 0.0, fade, pos.xy, vec3<f32>(0.0, 19.0, 30.0), vec3<f32>(0.0, 40.0, 0.0), focus);
}
@fragment fn fs_flat(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return run(p, 1.0, NO_FOCUS); }
@fragment fn fs_far(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return run(p, 0.5, NO_FOCUS); }
@fragment fn fs_tree(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return run(p, 3.0, NO_FOCUS); }
@fragment fn fs_handed(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return run(p, 2.25, NO_FOCUS); }
// the traveller 40 m past the tree on the eye's line: the tree stands in the veil's open core
@fragment fn fs_veiled(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
  return run(p, 3.0, vec4<f32>(0.0, -30.0, 100.0, 1.0));
}
"#;

fn shot(g: &Gpu, entry: &str) -> Vec<[u8; 4]> {
    let d = &g.device;
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("lpt test"),
        source: wgpu::ShaderSource::Wgsl([LPT_WGSL, HARNESS].join("\n").into()),
    });
    let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let size = wgpu::Extent3d { width: N, height: N, depth_or_array_layers: 1 };
    let target = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let row = 256u32;
    let buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * N),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = d.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(N) },
        },
        size,
    );
    g.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    d.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let data = slice.get_mapped_range().unwrap();
    (0..N * N)
        .map(|k| {
            let i = ((k / N) * row + (k % N) * 4) as usize;
            [data[i], data[i + 1], data[i + 2], data[i + 3]]
        })
        .collect()
}

#[test]
fn the_crossfade_and_the_veil_keep_their_shares() {
    let g = match Gpu::headless() {
        Ok(g) => g,
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => return eprintln!("skip: {e}"),
    };
    let kept = |img: &[[u8; 4]]| img.iter().filter(|p| p[3] > 0).count();
    let all = (N * N) as usize;
    let flat = shot(&g, "fs_flat");
    assert_eq!(kept(&flat), all, "a flat keeps every fragment");
    // a flat's texel is the cleared one, shaded, its alpha whole (an opaque card: alpha 0 is never cut)
    assert_eq!(flat[0], [128, 0, 0, 255]);
    assert_eq!(kept(&shot(&g, "fs_far")), all / 2, "a far picture at half its share");
    let tree = shot(&g, "fs_tree");
    assert_eq!(kept(&tree), all, "a tree inside the radius keeps every fragment");
    assert_eq!(tree[0], [0, 128, 0, 255], "a tree's texel is the kept one, shaded");
    assert_eq!(kept(&shot(&g, "fs_handed")), all / 4, "a tree a quarter through the handover");
    assert_eq!(kept(&shot(&g, "fs_veiled")), all / 4, "a veiled tree keeps a quarter of its fragments");
}
