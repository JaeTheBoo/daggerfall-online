//! Windfall's particles offscreen (windfall_pass.rs + shaders/windfall.wgsl): a leaf from a sheet's tile and a flake,
//! drawn in the world pass at the flats' stage. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::windfall_pass::*;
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

struct Flats<'a>(&'a WindfallPass);

impl WorldPasses for Flats<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Flats) {
            self.0.draw(pass);
        }
    }
}

fn frame(g: &Gpu, r: &mut Renderer, wf: &WindfallPass) -> Vec<u8> {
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
    let cam = Camera::new(1.0);
    r.render_with(g, &tex.create_view(&Default::default()), W, H, &cam, &Lighting::default(), &Flats(wf));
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

fn px(img: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2]]
}

#[test]
fn a_leaf_wears_its_tile_and_the_snow_its_flake_cut_out() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut wf = WindfallPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    // An 8 x 8 sheet of 1-pixel tiles: tile 0 (top left) red, every other tile cut out.
    let mut sheet = vec![0u8; 8 * 8 * 4];
    sheet[..4].copy_from_slice(&[255, 0, 0, 255]);
    wf.set_image(&g.device, &g.queue, WindfallSheet::Fall, 8, 8, &sheet);
    wf.set_image(&g.device, &g.queue, WindfallSheet::Snow, 1, 1, &[0, 0, 255, 255]);
    let leaf = WindfallParticle { at: [-1.0, 0.0, 5.0], size: 1.5, rot: 0.0, tile: 0.0 };
    let flake = WindfallParticle { at: [1.0, 0.0, 5.0], size: 1.5, rot: 0.3, tile: -1.0 };
    let cut = WindfallParticle { at: [0.0, 1.5, 5.0], size: 1.5, rot: 0.0, tile: 9.0 };
    let f = WindfallFrame {
        sheet: WindfallSheet::Fall,
        leaves: &[leaf, cut],
        snow: &[flake],
        right: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        light: [1.0, 1.0, 1.0],
    };
    assert_eq!(wf.set(&g.device, &f), 3);
    let img = frame(&g, &mut r, &wf);
    let empty = WindfallPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let sky = frame(&g, &mut r, &empty);
    // the projection is mirrored in x (world +x on the screen's right), the quads 1 m either side of the middle
    let (red, blue) = (px(&img, 20, 32), px(&img, 44, 32));
    assert!(red[0] > 200 && red[1] < 40 && red[2] < 40, "the leaf's tile: {red:?}");
    assert!(blue[2] > 200 && blue[0] < 40, "the flake: {blue:?}");
    assert_eq!(px(&img, 32, 18), px(&sky, 32, 18), "a cut-out tile leaves the sky");
    // no picture up: nothing draws
    let mut bare = WindfallPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    assert_eq!(bare.set(&g.device, &f), 0);
}
