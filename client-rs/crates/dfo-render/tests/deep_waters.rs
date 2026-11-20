//! Offscreen checks of the Deep Waters pass: the seafloor's ramp, the surface's top over it, the sky's fog and the
//! look under the sea. They skip without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::deep_waters::*;
use dfo_render::*;

const W: u32 = 32;
const H: u32 = 32;

fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => {
            eprintln!("skip: {e}");
            None
        }
    }
}

/// One frame into a cleared target: `draw` records into the pass; the centre pixel back.
fn shot(g: &Gpu, clear: [f64; 3], draw: impl FnOnce(&mut wgpu::RenderPass<'_>)) -> [u8; 4] {
    let d = &g.device;
    let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
    let target = |format, usage| {
        d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let color = target(OFFSCREEN_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
    let depth = target(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::RENDER_ATTACHMENT);
    let (cv, dv) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
    let mut enc = d.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cv,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: clear[0], g: clear[1], b: clear[2], a: 1.0 }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &dv,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        draw(&mut pass);
    }
    let padded = (W * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = d.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        color.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(H) },
        },
        size,
    );
    g.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    d.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("poll");
    let data = slice.get_mapped_range().expect("range");
    let i = ((H / 2) * padded + (W / 2) * 4) as usize;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}

fn near(a: [u8; 4], b: [u8; 3]) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 2)
}

fn frame() -> DeepFrame {
    let cam = Camera::new(1.0);
    DeepFrame { view: cam.view(), proj: cam.proj(), cam_pos: cam.eye, ..DeepFrame::default() }
}

const PALETTE: Palette =
    Palette { sand: [1.0, 0.5, 0.0], mid: [0.0, 1.0, 0.0], deep: [0.0, 0.0, 1.0], swamp: [0.3, 0.27, 0.18] };

/// A quad across the view at z = 5, its depth band `color` (Seafloor's vertex colour).
fn quad(color: [f32; 4]) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<u32>) {
    let (h, z) = (3.0, 5.0);
    (vec![-h, -h, z, h, -h, z, h, h, z, -h, h, z], color.repeat(4), vec![0.0; 8], vec![0, 2, 1, 0, 3, 2])
}

#[test]
fn a_shallow_floor_shades_sand_and_a_deep_one_its_deep_colour() {
    let Some(g) = gpu() else { return };
    let mut p = DeepWatersPass::new(&g, OFFSCREEN_FORMAT);
    p.set_frame(&g, &frame(), None);
    // x the depth band, w the texture's share, z the coast's shelf, y the swamp's
    // a deep band off the coast's shelf: sand 0.55 and deep 0.725 of the ramp (the shader's sum, worked by hand)
    let cases = [
        ([0.0, 0.7, 1.0, 0.0], [255, 128, 0]),
        ([1.0, 0.7, 1.0, 0.0], [0, 0, 255]),
        ([1.0, 0.7, 0.0, 0.0], [140, 70, 185]),
    ];
    for (color, want) in cases {
        let (pos, col, uv, idx) = quad(color);
        let h = p.create(&g, Some(&DeepMesh { positions: &pos, colors: Some(&col), uvs: &uv, indices: &idx }), None);
        let draw = FloorDraw {
            pixel: &h,
            model: IDENTITY,
            origin: [0.0; 3],
            texture: None,
            strength: 0.45,
            palette: PALETTE,
            ambient_boost: 1.0,
        };
        let px = shot(&g, [0.0; 3], |pass| p.draw_floors(&g, pass, &[draw]));
        assert!(near(px, want), "{px:?} want {want:?}");
    }
}

#[test]
fn the_top_blends_its_tint_over_what_is_under_it_and_hides_from_below() {
    let Some(g) = gpu() else { return };
    let mut p = DeepWatersPass::new(&g, OFFSCREEN_FORMAT);
    let white = p.texture(&g, 2, 2, &[255; 16]);
    let (pos, _, _, idx) = quad([0.0; 4]);
    let uv = vec![0.0; 8];
    let h = p.create(&g, None, Some(&DeepMesh { positions: &pos, colors: None, uvs: &uv, indices: &idx }));
    // the top shows only to an eye over it: the shader's eye stands a metre up (the view is the camera's)
    let f = DeepFrame { top_color: [0.0, 0.0, 1.0, 0.5], cam_pos: [0.0, 1.0, 0.0], ..frame() };
    p.set_frame(&g, &f, Some(&white));
    // texel 1 x blue = blue, then 22% toward a third of it: 0.78 + 0.22 * 0.32 = 0.8504. Nothing stands behind it
    // (the cleared far plane), so the far arm lands too and the top is opaque there
    let px = shot(&g, [0.0; 3], |pass| p.draw_surfaces(&g, pass, &[(&h, IDENTITY)]));
    assert!(near(px, [0, 0, 217]), "{px:?}");
    // over a floor the far arm is depth-tested away: the top alone, at alpha 0.5 over a floor of black sand
    let (fp, fc, fu, fi) = quad([0.0, 0.7, 1.0, 0.0]);
    let fl = p.create(&g, Some(&DeepMesh { positions: &fp, colors: Some(&fc), uvs: &fu, indices: &fi }), None);
    let black = Palette { sand: [0.0; 3], ..PALETTE };
    let floor = FloorDraw {
        pixel: &fl,
        model: IDENTITY,
        origin: [0.0; 3],
        texture: None,
        strength: 0.0,
        palette: black,
        ambient_boost: 1.0,
    };
    let deeper = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0];
    let px = shot(&g, [0.0; 3], |pass| {
        p.draw_floors(&g, pass, &[FloorDraw { model: deeper, ..floor }]);
        p.draw_surfaces(&g, pass, &[(&h, IDENTITY)]);
    });
    assert!(near(px, [0, 0, 108]), "{px:?}");
    p.set_frame(&g, &DeepFrame { underwater: true, ..f }, Some(&white));
    // under the sea the top is not drawn; the underside fades by distance from its start (0 here: whole) to the horizon
    let px = shot(&g, [0.0; 3], |pass| p.draw_surfaces(&g, pass, &[(&h, IDENTITY)]));
    assert_ne!(px[..3], [0, 0, 217]);
}

#[test]
fn the_sky_fog_closes_to_its_colour_and_the_look_keeps_and_adds() {
    let Some(g) = gpu() else { return };
    let mut p = DeepWatersPass::new(&g, OFFSCREEN_FORMAT);
    // off: nothing drawn
    p.set_frame(&g, &frame(), None);
    assert!(near(shot(&g, [0.5; 3], |pass| p.draw_sky_fog(pass)), [128, 128, 128]));
    // on, the sea below the eye: the sky's ray is the band's reach, past the vision, so wholly the fog's colour
    let dw = [[1.0, -100.0, 10.0, 1.0], [0.0; 4], [0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 100.0, 0.0]];
    p.set_frame(&g, &DeepFrame { dw_fog: dw, ..frame() }, None);
    assert!(near(shot(&g, [0.5; 3], |pass| p.draw_sky_fog(pass)), [255, 0, 0]));
    // the look: c * keep + body, no shafts
    let look = UnderLook { keep: [0.5; 3], body: [0.1, 0.2, 0.3], ..UnderLook::default() };
    p.set_frame(&g, &DeepFrame { look: Some(look), ..frame() }, None);
    let px = shot(&g, [0.5; 3], |pass| p.draw_underwater_look(pass));
    assert!(near(px, [89, 115, 140]), "{px:?}");
}

#[test]
fn a_decoration_draws_its_frame_cut_out_and_a_record_array_stops_at_another_size() {
    let Some(g) = gpu() else { return };
    let mut p = DeepWatersPass::new(&g, OFFSCREEN_FORMAT);
    let red = [255u8, 0, 0, 255].repeat(4);
    let green = [0u8, 255, 0, 255].repeat(4);
    let odd = [0u8; 4 * 9];
    let frames = [
        DecorFrame { width: 2, height: 2, data: &red },
        DecorFrame { width: 2, height: 2, data: &green },
        DecorFrame { width: 3, height: 3, data: &odd },
    ];
    let tex = p.decoration_texture(&g, &frames).expect("frames");
    assert_eq!(tex.frames, 2);
    let bb = [Billboard { centre: [0.0, 0.0, 5.0], width: 4.0, height: 4.0, start: 1.0 }];
    let h = p.create_decorations(
        &g,
        &[DecorGroup { texture: &tex, fps: 0.0, born: 0.0, facing: 1, cutoff: DECORATION_CUTOFF, billboards: &bb }],
    );
    p.set_frame(&g, &frame(), None);
    let draw = DecorDraw { handle: &h, model: IDENTITY, origin: [0.0; 3] };
    // the start frame (1, green) times 1.12, clamped
    assert!(near(shot(&g, [0.0; 3], |pass| p.draw_decorations(&g, pass, &[draw], 0.0)), [0, 255, 0]));
}
