//! The gate's telegraph pass offscreen: a fire disc under a camera looking straight down lights the ground it covers and
//! leaves the ground past it alone. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::gate_telegraph::*;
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

struct Tele<'a>(&'a TelegraphPass);

impl WorldPasses for Tele<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Water) {
            self.0.draw(pass);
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

#[test]
fn a_fire_disc_lights_the_ground_it_covers() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = TelegraphPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let disc = TelegraphDraw {
        kind: kind::DISC,
        origin: [0.0, 0.0],
        yaw: 0.0,
        r: 3.0,
        half_arc: 0.0,
        body: 1.0,
        end: [0.0, 0.0],
        half_w: 0.0,
        r0: 0.0,
        r1: 0.0,
        points: vec![],
        n: 0.0,
        t: 1.0,
        flash: 0.0,
        alpha: 1.0,
        color: [1.0, 0.4, 0.1],
        edge: TELEGRAPH_EDGE,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: 1,
        since: 1.0,
        span: 1.0,
        after: -1.0,
    };
    let courts = [[0.0, 0.0]];
    let floor = TelegraphFloor { centre: [0.0, 0.0, 0.0], courts: &courts, r: 24.0, ks: None };
    assert_eq!(pass.set(&g.device, &[disc], &floor, &[], H as f32), 1);
    let cam = Camera { eye: [0.0, 12.0, 0.0], pitch: -1.55, ..Camera::new(1.0) };
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let lit = shot(&g, &mut r, &Tele(&pass), &cam);
    let at = |img: &[u8], x: u32, y: u32| {
        let i = ((y * W + x) * 4) as usize;
        [img[i] as i32, img[i + 1] as i32, img[i + 2] as i32]
    };
    let (p, l) = (at(&plain, W / 2, H / 2), at(&lit, W / 2, H / 2));
    assert!(l[0] > p[0] + 20, "the fill's fire at the heart: {p:?} -> {l:?}");
    assert_eq!(at(&plain, 1, 1), at(&lit, 1, 1), "the ground past the disc and its glow untouched");
}
