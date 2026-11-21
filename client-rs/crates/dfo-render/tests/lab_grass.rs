//! The grass field offscreen (lab_grass.rs + shaders/lab_grass.wgsl): a field grown round the eye on level ground,
//! drawn in each style from a camera looking down the field. Skips without an adapter unless `DFO_REQUIRE_GPU`.
//! The picture is written to $DFO_GRASS_SHOT (a PNG) when that is set, for the screenshot diff.

use dfo_render::lab_grass::*;
use dfo_render::*;

const W: u32 = 160;
const H: u32 = 100;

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

fn grown(pass: &mut LabGrassPass) -> GrassField {
    let o = FieldOptions { range: 60.0, span: 75.0, ..Default::default() };
    let mut field = GrassField::new(pass, o, Box::new(|| 0.0));
    let mut keep = |_x: f64, _z: f64| Some(0.0);
    let mut ground = |_x: f64, _z: f64| Some([0.20, 0.30, 0.16]);
    let mut ask = GrassAsk { keep: &mut keep, ground: Some(&mut ground as AtFn), slope: None, height: 38.0 };
    for _ in 0..400 {
        if field.update(0.0, 0.0, &mut ask, pass) == 0 {
            break;
        }
    }
    field
}

fn render(g: &Gpu, pass: &mut LabGrassPass, style: GrassStyle) -> Vec<u8> {
    let device = &g.device;
    let cam = Camera { eye: [0.0, 1.6, -5.0], pitch: -0.25, ..Camera::new(W as f32 / H as f32) };
    let frame = GrassFrame {
        vp: camera::multiply(&cam.proj(), &cam.view()),
        eye: cam.eye,
        range: 60.0,
        style,
        sun_dir: [0.3, 0.8, 0.2],
        amb: [0.55, 0.55, 0.6],
        sun_col: [1.0, 0.95, 0.85],
        sun_scale: 0.6,
        target_height: H as f32,
        ..Default::default()
    };
    pass.set(device, &g.queue, &frame);
    if let Some(path) = std::env::var_os("DFO_GRASS_SHOT") {
        // the GL matrices the JS draw takes, for the JS side of the screenshot diff
        let proj = camera::mirror_projection_x(camera::perspective(cam.fov_y_rad, cam.aspect, cam.near, cam.far));
        let json = format!("{{\"proj\":{:?},\"view\":{:?},\"eye\":{:?}}}", proj, cam.view(), cam.eye);
        std::fs::write(std::path::Path::new(&path).with_extension("json"), json).unwrap();
    }
    let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
    let target = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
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
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cv,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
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
        pass.draw(&mut rp);
    }
    let row = W * 4;
    let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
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
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let data = slice.get_mapped_range().unwrap();
    (0..H).flat_map(|y| data[(y * padded) as usize..(y * padded + row) as usize].to_vec()).collect()
}

fn green(img: &[u8]) -> usize {
    img.chunks(4).filter(|p| p[1] > 20 && p[1] >= p[0] && p[1] >= p[2]).count()
}

#[test]
fn the_field_draws_in_every_style() {
    let Some(g) = gpu() else { return };
    let mut pass = LabGrassPass::new(&g.device, &g.queue, OFFSCREEN_FORMAT);
    let field = grown(&mut pass);
    assert!(field.live() > 0);
    for style in [GrassStyle::Meadow, GrassStyle::Pixel, GrassStyle::Smooth] {
        let img = render(&g, &mut pass, style);
        assert!(pass.drawn.slots > 0, "{style:?}: no cell in view");
        let n = green(&img);
        assert!(n > (W * H / 20) as usize, "{style:?}: {n} green pixels");
        // the sky half above the horizon stays clear: nothing stands over a blade's height
        assert!(img[..(W * 4 * 4) as usize].chunks(4).all(|p| p[..3] == [0, 0, 0]), "{style:?}: grass in the sky");
        if style == GrassStyle::Meadow {
            if let Some(path) = std::env::var_os("DFO_GRASS_SHOT") {
                let f = std::fs::File::create(path).unwrap();
                let mut e = png::Encoder::new(f, W, H);
                e.set_color(png::ColorType::Rgba);
                e.write_header().unwrap().write_image_data(&img).unwrap();
            }
        }
    }
}

/// A made picture for archive 500's record `r` (no game bytes): a green plant on air, its size the record's own.
fn made(r: u32) -> grass_art::SheetLevel {
    let (w, h) = (16 + r as usize * 3, 24 + (r as usize * 5) % 40);
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let on = (x as f64 - w as f64 / 2.0).abs() < (y as f64 + 2.0) * w as f64 / (2.0 * h as f64);
            data[i..i + 4].copy_from_slice(&[
                40 + (r * 5) as u8,
                120 + (x % 7 * 10) as u8,
                30,
                if on { 255 } else { 0 },
            ]);
        }
    }
    grass_art::SheetLevel { width: w, height: h, data }
}

#[test]
fn the_jungle_floor_draws_its_own_plants() {
    let Some(g) = gpu() else { return };
    let art = jungle_floor_art::jungle_floor_art(|r| Some(made(r))).expect("art");
    let mut pass = LabGrassPass::with_art(&g.device, &g.queue, OFFSCREEN_FORMAT, &art);
    let field = grown(&mut pass);
    assert!(field.live() > 0);
    let img = render(&g, &mut pass, GrassStyle::Meadow);
    assert!(pass.drawn.slots > 0, "no cell in view");
    let n = green(&img);
    assert!(n > (W * H / 20) as usize, "{n} green pixels");
    // the floor's ferns stand taller than the meadow's tufts, but a field of them still leaves the sky clear
    assert!(img[..(W * 4 * 4) as usize].chunks(4).all(|p| p[..3] == [0, 0, 0]), "plants in the sky");
    if let Some(path) = std::env::var_os("DFO_FLOOR_SHOT") {
        let f = std::fs::File::create(path).unwrap();
        let mut e = png::Encoder::new(f, W, H);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&img).unwrap();
    }
}
