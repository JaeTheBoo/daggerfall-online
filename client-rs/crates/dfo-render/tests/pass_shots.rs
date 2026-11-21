//! Shots of the world's extra passes for a side-by-side check against the JS game's (shotdiff): with `DFO_SHOT_DIR`
//! set, a flag and Dagon's Fire are drawn on black at 256 x 256 and written there as PPM. Without it, nothing runs.

use dfo_render::aura_ring::*;
use dfo_render::flag_cloth::*;
use dfo_render::*;

const W: u32 = 256;
const H: u32 = 256;

struct Both<'a>(&'a FlagClothPass, &'a AuraRingPass);

impl WorldPasses for Both<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        match stage {
            Stage::Opaque => self.0.draw(pass),
            Stage::Flats => self.1.draw(pass),
            _ => {}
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

fn ppm(path: String, rgba: &[u8]) {
    let mut out = format!("P6\n{W} {H}\n255\n").into_bytes();
    out.extend(rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(path, out).unwrap();
}

/// The flag's test picture: 12-pixel squares of red and yellow (the JS page paints the same).
fn checker() -> FlagPicture {
    let (w, h) = (FLAG_TEX_W, FLAG_TEX_W * 2 / 3);
    let rgba = (0..w * h)
        .flat_map(|i| if ((i % w) / 12 + (i / w) / 12) % 2 == 0 { [200, 20, 20, 255] } else { [230, 200, 40, 255] })
        .collect();
    FlagPicture { width: w, height: h, rgba }
}

#[test]
fn shots_for_the_side_by_side() {
    let Ok(dir) = std::env::var("DFO_SHOT_DIR") else { return };
    let g = Gpu::headless().expect("a GPU for the shots");
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.set_inside(Some([0.0; 3]));
    let mut flag = FlagClothPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let mut aura = AuraRingPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let f =
        FlagInstance { key: "c", top: [-1.5, 2.5, 6.0], fly: [1.0, 0.0, 0.0], size: [3.0, 2.0], phase: 0.0, fade: 1.0 };
    flag.set(&g.device, &g.queue, &[f], 10.0, 1.0, &mut |_| Some(checker()));
    let cam = Camera { eye: [0.0, 1.5, 0.0], ..Camera::new(1.0) };
    let empty = AuraRingPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    ppm(format!("{dir}/rs-flag.ppm"), &shot(&g, &mut r, &Both(&flag, &empty), &cam));
    flag.set(&g.device, &g.queue, &[], 10.0, 1.0, &mut |_| None);
    aura.set(&g.device, &[AuraDraw { at: [0.0, 0.0, 4.0], seed: 0.3, kindle: 1.0, look: 0 }], 12.5);
    let cam = Camera { pitch: -0.35, ..cam };
    ppm(format!("{dir}/rs-aura.ppm"), &shot(&g, &mut r, &Both(&flag, &aura), &cam));
}
