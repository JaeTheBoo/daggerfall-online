//! dfo-render's road edge chunk (src/render/roadEdgeGlsl.js's WGSL) run on the GPU against the law in roadedge.rs, as
//! test/world/road/roadlook.test.js runs the GLSL against the JS: the wander, the stones' share and the picture a
//! texel draws, over a road's straight edges and its corner. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::road_edge::ROAD_EDGE_WGSL;
use dfo_render::{wgpu, Gpu};
use dfo_terrain::roadedge::*;
use wgpu::util::DeviceExt;

const W: u32 = 64;
const H: u32 = 64;
const X0: f64 = 58.0;
const Y0: f64 = 76.0;
const SPAN: f64 = 8.0;

fn ground_byte() -> u8 {
    (1u8..56).map(|r| r << 2).find(|&d| takes_road_edge(d) && !is_road_byte(d)).unwrap()
}

/// The test pixel's tile bytes: a road column x 60..63 and a road row y 80 (x 60..70), its kerb at (64, 79), the
/// ground's own turns varied.
fn byte_at(x: i32, y: i32) -> u8 {
    let (x, y) = (x.clamp(0, 127), y.clamp(0, 127));
    if (x, y) == (64, 79) {
        return (47 << 2) | 1;
    }
    if (60..=63).contains(&x) || (y == 80 && (60..=70).contains(&x)) {
        return (ROAD_PAVING << 2) | ((x + y) & 3) as u8;
    }
    ground_byte() | ((x * 3 + y) & 3) as u8
}

fn colour(r: u8) -> [u8; 4] {
    [r.wrapping_mul(4), r.wrapping_mul(28), r.wrapping_mul(52), 255]
}

const HARNESS: &str = r#"
@group(0) @binding(0) var t_tilemap: texture_2d<u32>;
@group(0) @binding(1) var t_tile_arr: texture_2d_array<f32>;
@group(0) @binding(2) var s_tile: sampler;
const TILE_ROT: array<mat2x2<f32>, 4> = array<mat2x2<f32>, 4>(
  mat2x2<f32>(1.0, 0.0, 0.0, 1.0), mat2x2<f32>(0.0, -1.0, 1.0, 0.0), mat2x2<f32>(-1.0, 0.0, 0.0, -1.0), mat2x2<f32>(0.0, 1.0, -1.0, 0.0));
const TILE_TRANS: array<vec2<f32>, 4> = array<vec2<f32>, 4>(vec2<f32>(0.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 0.0));
fn road_edge_switch() -> f32 { return 1.0; }
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
fn p_of(pos: vec4<f32>) -> vec2<f32> { return vec2<f32>(58.0, 76.0) + pos.xy / 64.0 * 8.0; }
@fragment fn fs_amt(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
  let p = p_of(pos);
  let data = re_cell(vec2<i32>(floor(p)));
  return vec4<f32>(road_amt(data, p), re_wander(p), 0.0, 1.0);
}
@fragment fn fs_edge(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
  let p = p_of(pos);
  let data = re_cell(vec2<i32>(floor(p)));
  let own = textureSampleLevel(t_tile_arr, s_tile, vec2<f32>(0.5), i32(data >> 2u), 0.0).rgb;
  return vec4<f32>(road_edge(own, data, p, vec2<f32>(0.01, 0.0), vec2<f32>(0.0, 0.01), i32(data & 3u)), 1.0);
}
"#;

fn run(g: &Gpu, entry: &str) -> Vec<[f32; 4]> {
    let d = &g.device;
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("road edge test"),
        source: wgpu::ShaderSource::Wgsl([ROAD_EDGE_WGSL, HARNESS].join("\n").into()),
    });
    let bytes: Vec<u8> = (0..128 * 128).flat_map(|i| u32::from(byte_at(i % 128, i / 128)).to_le_bytes()).collect();
    let tilemap = d.create_texture_with_data(
        &g.queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &bytes,
    );
    let layers: Vec<u8> = (0..64u8).flat_map(|r| colour(r).repeat(16)).collect();
    let tiles = d.create_texture_with_data(
        &g.queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 4, height: 4, depth_or_array_layers: 64 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &layers,
    );
    let sampler = d.create_sampler(&Default::default());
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
            targets: &[Some(wgpu::TextureFormat::Rgba32Float.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let views = [
        tilemap.create_view(&Default::default()),
        tiles.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        }),
    ];
    let bg = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        // the auto layout holds only what the entry point reads: the share and the wander read no picture
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&views[0]) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&views[1]) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
        ][..if entry == "fs_amt" { 1 } else { 3 }],
    });
    let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
    let target = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let row = W * 16;
    let buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * H),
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
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bg, &[]);
        pass.draw(0..3, 0..1);
    }
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(H) },
        },
        size,
    );
    g.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    d.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let data = slice.get_mapped_range().unwrap();
    data.chunks_exact(16)
        .map(|c| [0, 1, 2, 3].map(|k| f32::from_le_bytes([c[4 * k], c[4 * k + 1], c[4 * k + 2], c[4 * k + 3]])))
        .collect()
}

#[test]
fn the_wgsl_draws_the_laws_edge() {
    let g = match Gpu::headless() {
        Ok(g) => g,
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => return eprintln!("skip: {e}"),
    };
    let amt = run(&g, "fs_amt");
    let edge = run(&g, "fs_edge");
    let (mut off, mut blended) = (0, 0);
    for j in 0..H {
        for i in 0..W {
            let k = (j * W + i) as usize;
            let (x, y) =
                (X0 + (f64::from(i) + 0.5) / f64::from(W) * SPAN, Y0 + (f64::from(j) + 0.5) / f64::from(H) * SPAN);
            let w = road_edge_wander(x, y);
            assert!((f64::from(amt[k][1]) - w).abs() < 1e-5, "wander at ({x}, {y}): {} vs {w}", amt[k][1]);
            let e = road_edge_at(byte_at, x, y);
            let mut want = [0.0f64; 3];
            for &(tx, ty, wt) in &e.draw {
                let c = colour(byte_at(tx, ty) >> 2);
                for ch in 0..3 {
                    want[ch] += wt * f64::from(c[ch]) / 255.0;
                }
            }
            if e.draw.len() > 1 {
                blended += 1;
            }
            // the kerb's neighbourhood: the stones' share counts it, the paving's rho does not
            let near_kerb = (x - 64.5).abs() < 1.6 && (y - 79.5).abs() < 1.6;
            let amt_ok = near_kerb || (f64::from(amt[k][0]) - e.rho).abs() < 0.02;
            let edge_ok = (0..3).all(|ch| (f64::from(edge[k][ch]) - want[ch]).abs() < 0.02);
            if !(amt_ok && edge_ok) {
                off += 1;
            }
        }
    }
    eprintln!("blended {blended}, off the law {off} of {}", W * H);
    assert!(blended > 100, "the window crosses the road's edges ({blended} blended texels)");
    // f32 against f64 at the smoothstep's steepest can tip a texel; nearly none may
    assert!(off * 100 < (W * H) as usize, "{off} texels off the law");
}
