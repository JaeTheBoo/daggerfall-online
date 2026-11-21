//! The flag cloth pass offscreen: a flag before the eye draws its picture, a picture's cut draws nothing, a ship faded
//! out takes her flag with her, and a picture that will not paint is asked again only after FLAG_REPAINT_S. Skips
//! without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::flag_cloth::*;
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

struct Cloth<'a>(&'a FlagClothPass);

impl WorldPasses for Cloth<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Opaque) {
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

fn picture(alpha: u8) -> FlagPicture {
    let w = FLAG_TEX_W;
    let h = FLAG_TEX_W * 2 / 3;
    FlagPicture { width: w, height: h, rgba: [200, 20, 20, alpha].repeat((w * h) as usize) }
}

fn flag(key: &str, fade: f32) -> FlagInstance<'_> {
    FlagInstance { key, top: [-1.5, 2.5, 6.0], fly: [1.0, 0.0, 0.0], size: [3.0, 2.0], phase: 0.0, fade }
}

fn red(img: &[u8]) -> usize {
    img.chunks_exact(4).filter(|p| p[0] > 100 && p[1] < 60 && p[2] < 60).count()
}

#[test]
fn a_flag_flies_its_picture_and_its_cut_and_fade_hide_it() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = FlagClothPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 1.5, 0.0], ..Camera::new(1.0) };
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let mut painted = 0;
    let mut paint = |key: &str| {
        painted += 1;
        (key != "none").then(|| picture(if key == "cut" { 0 } else { 255 }))
    };
    pass.set(&g.device, &g.queue, &[flag("red", 1.0)], 10.0, 1.0, &mut paint);
    assert_eq!(pass.drawn(), 1);
    let flown = shot(&g, &mut r, &Cloth(&pass), &cam);
    assert!(red(&flown) > 200, "the flag's red shows: {} pixels", red(&flown));
    assert_eq!(red(&plain), 0);
    pass.set(&g.device, &g.queue, &[flag("cut", 1.0)], 10.0, 1.0, &mut paint);
    assert_eq!(shot(&g, &mut r, &Cloth(&pass), &cam), plain, "the shape's cut draws nothing");
    pass.set(&g.device, &g.queue, &[flag("red", 0.0)], 10.0, 1.0, &mut paint);
    assert_eq!(shot(&g, &mut r, &Cloth(&pass), &cam), plain, "a ship faded out takes her flag");
    pass.set(&g.device, &g.queue, &[flag("red", 1.0)], 10.0, 0.0, &mut paint);
    let calm = shot(&g, &mut r, &Cloth(&pass), &cam);
    assert_ne!(calm, flown, "a calm droops the fly");
    // a flag that would not paint is not asked every frame
    for s in [10.0, 11.0, 14.0] {
        pass.set(&g.device, &g.queue, &[flag("none", 1.0)], s, 1.0, &mut paint);
    }
    pass.set(&g.device, &g.queue, &[flag("none", 1.0)], 16.0, 1.0, &mut paint);
    assert_eq!(pass.drawn(), 0);
    assert_eq!(painted, 2 + 1 + 1);
}
