//! The far ring's landmarks offscreen: a tower past the camera's own far plane stands on the horizon, hazed no further
//! than the hold, and one gone from the list is let go. Skips without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::far_landmarks::*;
use dfo_render::far_ring::*;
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

struct Ring<'a>(&'a FarRingPass);

impl WorldPasses for Ring<'_> {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        if matches!(stage, Stage::Sky) {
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
fn a_landmark_stands_on_the_horizon_past_the_far_plane() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let mut pass = FarRingPass::new(&g.device, OFFSCREEN_FORMAT, r.frame_layout());
    let cam = Camera { eye: [0.0, 0.0, 0.0], ..Camera::new(1.0) };
    let plain = shot(&g, &mut r, &NoPasses, &cam);
    // a dark tower 9 km out, 2 km wide and tall: well past the camera's far plane
    let b = LandmarkBox { x: 0.0, z: 0.0, w: 2000.0, d: 200.0, y: -1000.0, h: 2000.0, color: [20, 20, 20] };
    let mut mesh = LandmarkMesh::new(0, 0, landmark_box(b), None);
    assert!(mesh.reorder(0, 12));
    let lm = FarLandmark { mesh: &mesh, origin: [0.0, 0.0, 9000.0], distance: 11.0 };
    pass.set(&g.device, &g.queue, &[lm]);
    assert_eq!(pass.drawn(), 1);
    let shown = shot(&g, &mut r, &Ring(&pass), &cam);
    let mid = (((H / 2) * W + W / 2) * 4) as usize;
    assert_ne!(&shown[mid..mid + 3], &plain[mid..mid + 3], "the tower stands before the sky");
    assert_eq!(&shown[..16], &plain[..16], "the sky's corner untouched");
    pass.set(&g.device, &g.queue, &[]);
    assert_eq!(pass.drawn(), 0);
    assert_eq!(shot(&g, &mut r, &Ring(&pass), &cam), plain);
}
