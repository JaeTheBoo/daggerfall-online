//! The aura ring pass offscreen: Dagon's Fire adds its light about the feet, an aura not yet kindled adds none, and a
//! look this pass does not draw is skipped. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::aura_ring::*;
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

struct Ring<'a>(&'a AuraRingPass);

impl WorldPasses for Ring<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Flats) {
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

fn red_sum(img: &[u8]) -> u64 {
    img.chunks_exact(4).map(|p| u64::from(p[0])).sum()
}

#[test]
fn dagons_fire_burns_about_the_feet_once_kindled() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = AuraRingPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 1.5, 0.0], pitch: -0.35, ..Camera::new(1.0) };
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let wearer = |kindle: f32, look: u8| AuraDraw { at: [0.0, 0.0, 4.0], seed: 0.3, kindle, look };
    pass.set(&g.device, &[wearer(1.0, 0)], 12.5);
    assert_eq!(pass.drawn(), 1);
    let lit = shot(&g, &mut r, &Ring(&pass), &cam);
    assert!(red_sum(&lit) > red_sum(&plain) + 2000, "the fire adds light: {} -> {}", red_sum(&plain), red_sum(&lit));
    assert_eq!(&lit[..W as usize * 4], &plain[..W as usize * 4], "the sky's top row is untouched");
    pass.set(&g.device, &[wearer(0.0, 0)], 12.5);
    assert_eq!(shot(&g, &mut r, &Ring(&pass), &cam), plain, "not yet kindled: nothing");
    pass.set(&g.device, &[wearer(1.0, 3), AuraDraw { at: [f32::NAN, 0.0, 0.0], ..wearer(1.0, 0) }], 12.5);
    assert_eq!(pass.drawn(), 0, "another look and a lost foot are skipped");
}
