//! The Ghostfence glow pass offscreen: a halo before the eye lights its middle in the ghost colour, a halo on no ring
//! is dropped, and a halo drawn at full day is dimmer. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::camera::multiply;
use dfo_render::ghostfence_glow::*;
use dfo_render::*;

const W: u32 = 64;
const H: u32 = 64;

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

struct Glow<'a>(&'a GhostfenceGlowPass);

impl WorldPasses for Glow<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Water) {
            self.0.draw(pass, 0);
        }
    }
}

fn shot(g: &Gpu, r: &mut Renderer, extra: &dyn WorldPasses, cam: &Camera) -> Vec<u8> {
    let device = &g.device;
    let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OFFSCREEN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    r.render_with(g, &tex.create_view(&Default::default()), W, H, cam, &Lighting::default(), extra);
    let row = W * 4;
    let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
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

fn halo_at(z: f32, kind: f32) -> (Vec<f32>, Vec<f32>) {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let halo = corners.iter().flat_map(|[cx, cy]| [0.0, z, *cx, *cy, 1.5]).collect();
    (halo, [0.0, 0.0, kind].repeat(6))
}

fn lens(cam: &Camera, light: f32) -> GlowLens {
    let view = cam.view();
    GlowLens {
        vp: multiply(&cam.proj(), &view),
        origin: [0.0; 3],
        morph: [0.0; 3],
        morph_from: [0.0; 3],
        eye: cam.eye,
        right: [view[0], view[4], view[8]],
        up: [view[1], view[5], view[9]],
        cone: None,
        depth: NO_DEPTH,
        fog_color: [0.0; 3],
        haze: [1e6, 2e6, 1e6, 2e6],
        hold: [1.0, 0.0, 0.0],
        fog_law: [0.0; 2],
        haze_from: cam.eye,
        phase: 0.25,
        light,
        px: glow_pixel_angle(f64::from(cam.fov_y_rad), f64::from(H)) as f32,
        split: 0.0,
        profile: [0.0; FIRE_PROFILE],
        crown: [1.0; FIRE_CROWN],
    }
}

#[test]
fn a_halo_glows_before_the_eye() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = GhostfenceGlowPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 1.5, 0.0], ..Camera::new(1.0) };
    let at = |img: &[u8], x: u32, y: u32| {
        let i = ((y * W + x) * 4) as usize;
        [img[i] as i32, img[i + 1] as i32, img[i + 2] as i32]
    };
    // the row through the halo's heart, its green summed: the sky behind it is bright, so its heart saturates
    let row_g = |img: &[u8]| (0..W).map(|x| at(img, x, H / 2)[1]).sum::<i32>();
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let mut glow_at = |kind: f32, light: f32| {
        let (halo, foot) = halo_at(20.0, kind);
        pass.set_mesh(&g.device, Some(([&[], &halo], [&[], &foot])));
        pass.set_lenses(&g.device, &[lens(&cam, light)]);
        shot(&g, &mut r, &Glow(&pass), &cam)
    };
    let (night, day, dropped) = (glow_at(0.0, 0.0), glow_at(0.0, 1.0), glow_at(2.0, 0.0));
    let (p, n, d) = (row_g(&plain), row_g(&night), row_g(&day));
    assert!(n > p + 200 && d > p && d < n, "the ghost's light, a share of it by day: {p} -> night {n}, day {d}");
    assert_eq!(at(&night, W / 2, H / 2), [255, 255, 255], "the heart burns");
    assert_eq!(dropped, plain, "a halo on no ring is dropped");
    assert_eq!(at(&night, 1, 1), at(&plain, 1, 1), "the corner past the halo untouched");
}
