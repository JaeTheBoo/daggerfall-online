//! The npc mark pass offscreen: a mark in front of the eye draws its icon, a clear one draws nothing. Skips without an
//! adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::npc_mark::*;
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

struct Marks<'a>(&'a NpcMarkPass);

impl WorldPasses for Marks<'_> {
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

#[test]
fn a_mark_in_front_draws_its_icon_and_a_clear_one_nothing() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = NpcMarkPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 1.5, 0.0], ..Camera::new(1.0) };
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let at = |z: f32| [cam.forward()[0] * z, 1.3, cam.forward()[2] * z];
    pass.set(&g.device, &[MarkDraw { at: at(3.0), kind: 1, alpha: 1.0 }], [1.0, 0.0, 0.0]);
    assert_eq!(pass.drawn(), 1);
    assert_ne!(shot(&g, &mut r, &Marks(&pass), &cam), plain, "the coin is drawn");
    pass.set(&g.device, &[MarkDraw { at: at(3.0), kind: 1, alpha: 0.0 }], [1.0, 0.0, 0.0]);
    assert_eq!(pass.drawn(), 0, "a clear mark is skipped");
}
