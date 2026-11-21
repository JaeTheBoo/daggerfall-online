//! The armory pass offscreen: a kit's pieces add their light on a body at rest, a kit not yet kindled and an empty one
//! add none. `DFO_ARMORY_SHOT=<dir>` writes each kit's picture for the eye. Skips without an adapter unless
//! `DFO_REQUIRE_GPU`.

use dfo_render::armory_pass::*;
use dfo_render::armory_pose::{pose_at_rest, Pose};
use dfo_render::*;

const W: u32 = 160;
const H: u32 = 200;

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

struct Armory<'a>(&'a ArmoryPass);

impl WorldPasses for Armory<'_> {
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

fn lit(img: &[u8], plain: &[u8]) -> usize {
    img.chunks_exact(4).zip(plain.chunks_exact(4)).filter(|(a, b)| a[..3] != b[..3]).count()
}

fn wearer(kit: &str, kindle: f64) -> ArmoryWearer {
    let mut pose = Pose::default();
    pose_at_rest(&mut pose, 1.0, false);
    // facing the camera at the origin
    ArmoryWearer {
        at: [0.0, 0.0, 2.6],
        yaw: std::f64::consts::PI,
        kit: kit.into(),
        pose,
        seed: 0.3,
        kindle,
        ..ArmoryWearer::default()
    }
}

#[test]
fn a_kits_pieces_light_the_body_they_are_worn_on() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    // indoors under a black ceiling: the pieces' own light alone
    r.set_inside(Some([0.0; 3]));
    let mut pass = ArmoryPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 1.0, 0.0], ..Camera::new(W as f32 / H as f32) };
    let (view, eye) = (cam.view(), cam.eye.map(f64::from));
    let vp = camera::multiply(&cam.proj(), &view);
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    let dump = |name: &str, img: &[u8]| {
        if let Some(dir) = std::env::var_os("DFO_ARMORY_SHOT") {
            let mut e = png::Encoder::new(std::fs::File::create(std::path::Path::new(&dir).join(name)).unwrap(), W, H);
            e.set_color(png::ColorType::Rgba);
            e.write_header().unwrap().write_image_data(img).unwrap();
        }
    };
    dump("v1_armory_plain.png", &plain);
    for (i, kit) in ["aaaa0", "bbbb0", "00c00", "00d00"].iter().enumerate() {
        pass.set(&g.device, &[wearer(kit, 1.0)], eye, &vp, &view, 12.5);
        let img = shot(&g, &mut r, &Armory(&pass), &cam);
        assert!(lit(&img, &plain) > 20, "{kit}: its pieces drawn ({} px)", lit(&img, &plain));
        dump(&format!("v1_armory_{i}.png"), &img);
    }
    pass.set(&g.device, &[wearer("aaaa0", 0.0), wearer("00000", 1.0)], eye, &vp, &view, 12.5);
    assert_eq!(shot(&g, &mut r, &Armory(&pass), &cam), plain, "unkindled and empty: nothing");
}
