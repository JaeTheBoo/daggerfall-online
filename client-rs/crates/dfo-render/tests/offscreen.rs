//! Offscreen frames on whatever adapter wgpu finds (lavapipe in a container: `apt-get install mesa-vulkan-drivers`),
//! checked pixel by pixel. Without any adapter they skip, as the data tests skip without ARENA2, unless
//! `DFO_REQUIRE_GPU` is set.

use dfo_render::*;

const W: u32 = 64;
const H: u32 = 64;

fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        // DFO_REQUIRE_GPU=1 (CI with lavapipe) makes a missing adapter a failure, not a skip.
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => {
            eprintln!("skip: {e}");
            None
        }
    }
}

fn px(img: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2], img[i + 3]]
}

fn near(a: [u8; 4], b: [u8; 3], tol: u8) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= tol)
}

fn solid(key: TexKey, rgba: [u8; 4], r: &mut Renderer, g: &Gpu) {
    r.add_texture(g, key, 2, 2, &rgba.repeat(4), None);
}

/// A square facing -z (toward a camera at the origin looking down +z), `half` metres each way about (cx, cy, z).
fn wall(cx: f32, cy: f32, z: f32, half: f32, tex: TexKey) -> MeshData {
    let (l, r, b, t) = (cx - half, cx + half, cy - half, cy + half);
    MeshData {
        positions: vec![l, b, z, r, b, z, r, t, z, l, t, z],
        normals: [0.0, 0.0, -1.0].repeat(4),
        uvs: vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0],
        // Clockwise on screen once mirrored: the world's front faces (frontFace CW).
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    }
}

fn cam() -> Camera {
    Camera::new(W as f32 / H as f32)
}

const RED: TexKey = TexKey::new(1, 0, 0);
const BLUE: TexKey = TexKey::new(2, 0, 0);
const GREEN: TexKey = TexKey::new(3, 0, 0);

#[test]
fn empty_frame_is_the_fallback_sky() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    // Just above the horizon at the centre the strip's bottom row: (196, 205, 224).
    assert!(near(px(&img, W / 2, H / 2 - 1), [196, 205, 224], 2), "{:?}", px(&img, W / 2, H / 2 - 1));
    // Partway up the strip: the sky pass's own colour, neither the clear nor the fill.
    let mid = px(&img, W / 2, H / 2 - 20);
    assert!(!near(mid, [196, 205, 224], 8) && !near(mid, [86, 116, 170], 8), "{mid:?}");
    // Looking straight up, past the strip: the fill colour (86, 116, 170).
    let up = Camera { pitch: 1.5, ..cam() };
    let img = r.render_to_rgba(&g, W, H, &up, &Lighting::default());
    assert!(near(px(&img, W / 2, H / 2), [86, 116, 170], 2), "{:?}", px(&img, W / 2, H / 2));
}

#[test]
fn mesh_draws_its_texture_lit_by_the_ambient() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(RED, [255, 0, 0, 255], &mut r, &g);
    r.load_scene(&g, &SceneData { meshes: vec![wall(0.0, 0.0, 5.0, 1.0, RED)], billboards: vec![] }).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    assert!(near(px(&img, W / 2, H / 2), [255, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
    let half = Lighting { ambient: [0.5; 3], ..Lighting::default() };
    let img = r.render_to_rgba(&g, W, H, &cam(), &half);
    assert!(near(px(&img, W / 2, H / 2), [128, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
    // Sun straight at the wall (toward -z, the way its normal faces): ambient 0.5 + sun 0.5 = full.
    let sun = Lighting { light_dir: [0.0, 0.0, -1.0], sun_scale: 0.5, ..half };
    let img = r.render_to_rgba(&g, W, H, &cam(), &sun);
    assert!(near(px(&img, W / 2, H / 2), [255, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
}

#[test]
fn world_plus_x_is_on_the_right_and_back_faces_cull() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(RED, [255, 0, 0, 255], &mut r, &g);
    r.load_scene(&g, &SceneData { meshes: vec![wall(1.0, 0.0, 5.0, 0.8, RED)], billboards: vec![] }).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    assert!(near(px(&img, W * 3 / 4, H / 2), [255, 0, 0], 1), "right: {:?}", px(&img, W * 3 / 4, H / 2));
    assert!(!near(px(&img, W / 4, H / 2), [255, 0, 0], 40), "left: {:?}", px(&img, W / 4, H / 2));
    // From behind (yaw pi, standing at z 10) the wall shows its back face: culled, so the sky shows.
    let behind = Camera { eye: [0.0, 0.0, 10.0], yaw: std::f32::consts::PI, ..cam() };
    let img = r.render_to_rgba(&g, W, H, &behind, &Lighting::default());
    for x in 0..W {
        assert!(!near(px(&img, x, H / 2), [255, 0, 0], 40), "back face drawn at x {x}");
    }
}

#[test]
fn nearer_mesh_wins_whatever_the_draw_order() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(RED, [255, 0, 0, 255], &mut r, &g);
    solid(BLUE, [0, 0, 255, 255], &mut r, &g);
    for meshes in [
        vec![wall(0.0, 0.0, 4.0, 1.0, RED), wall(0.0, 0.0, 8.0, 3.0, BLUE)],
        vec![wall(0.0, 0.0, 8.0, 3.0, BLUE), wall(0.0, 0.0, 4.0, 1.0, RED)],
    ] {
        r.load_scene(&g, &SceneData { meshes, billboards: vec![] }).unwrap();
        let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
        assert!(near(px(&img, W / 2, H / 2), [255, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
        assert!(near(px(&img, W / 2, 16), [0, 0, 255], 1), "{:?}", px(&img, W / 2, 16));
    }
}

#[test]
fn flat_is_cut_where_its_alpha_is_under_half() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(BLUE, [0, 0, 255, 255], &mut r, &g);
    // 2x1: left texel alpha 100 (cut), right texel green and opaque.
    r.add_texture(&g, GREEN, 2, 1, &[0, 255, 0, 100, 0, 255, 0, 255], None);
    let flats = BillboardBatch { crack: None, texture: GREEN, size: [2.0, 2.0], bases: vec![[0.0, -1.0, 4.0]] };
    r.load_scene(&g, &SceneData { meshes: vec![wall(0.0, 0.0, 8.0, 4.0, BLUE)], billboards: vec![flats] }).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    // The flat spans the centre; its uv u runs with world +x, which is screen right.
    assert!(near(px(&img, W / 2 + 4, H / 2), [0, 255, 0], 1), "opaque half: {:?}", px(&img, W / 2 + 4, H / 2));
    assert!(near(px(&img, W / 2 - 4, H / 2), [0, 0, 255], 1), "cut half: {:?}", px(&img, W / 2 - 4, H / 2));
}

#[test]
fn flat_takes_its_tint_and_the_fog() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, GREEN, 1, 1, &[0, 255, 0, 255], None);
    let flats = BillboardBatch { crack: None, texture: GREEN, size: [2.0, 2.0], bases: vec![[0.0, -1.0, 4.0]] };
    r.load_scene(&g, &SceneData { meshes: vec![], billboards: vec![flats] }).unwrap();
    let tinted = Lighting { flat_tint: [0.25; 3], flat_sun: [0.25; 3], ..Lighting::default() };
    let img = r.render_to_rgba(&g, W, H, &cam(), &tinted);
    assert!(near(px(&img, W / 2, H / 2), [0, 128, 0], 1), "{:?}", px(&img, W / 2, H / 2));
    // Linear fog that has closed before 4 m: all fog colour.
    let fogged =
        Lighting { fog: Fog::Linear { start: 0.0, end: 2.0 }, fog_color: [1.0, 0.0, 1.0], ..Lighting::default() };
    let img = r.render_to_rgba(&g, W, H, &cam(), &fogged);
    assert!(near(px(&img, W / 2, H / 2), [255, 0, 255], 1), "{:?}", px(&img, W / 2, H / 2));
}

#[test]
fn emission_cancels_the_other_lights() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    // An auto-emissive record: its mask is its albedo, so it draws at exactly its albedo in the dark.
    r.add_texture(&g, RED, 1, 1, &[200, 0, 0, 255], Some(&[200, 0, 0, 255]));
    r.load_scene(&g, &SceneData { meshes: vec![wall(0.0, 0.0, 5.0, 1.0, RED)], billboards: vec![] }).unwrap();
    let dark = Lighting { ambient: [0.0; 3], ..Lighting::default() };
    let img = r.render_to_rgba(&g, W, H, &cam(), &dark);
    assert!(near(px(&img, W / 2, H / 2), [200, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
}

#[test]
fn point_light_lights_a_mesh_by_falloff() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(RED, [255, 0, 0, 255], &mut r, &g);
    r.load_scene(&g, &SceneData { meshes: vec![wall(0.0, 0.0, 5.0, 1.0, RED)], billboards: vec![] }).unwrap();
    // A light 2 m in front of the wall's centre, range 4: att = (1 - 2/4)^2 = 0.25, N.L 1.
    let lamp = Lighting {
        ambient: [0.0; 3],
        points: vec![PointLight { pos: [0.0, 0.0, 3.0], range: 4.0, color: [1.0; 3] }],
        ..Lighting::default()
    };
    let img = r.render_to_rgba(&g, W, H, &cam(), &lamp);
    let c = px(&img, W / 2, H / 2);
    assert!(near(c, [64, 0, 0], 3), "{c:?}");
}

#[test]
fn a_bad_mesh_is_refused() {
    let m = MeshData {
        positions: vec![0.0; 9],
        normals: vec![0.0; 9],
        uvs: vec![0.0; 6],
        indices: vec![0, 1, 3],
        draws: vec![],
        model: IDENTITY,
    };
    assert!(m.check().is_err());
}

#[test]
fn readback_strips_the_row_padding() {
    // 50 px is 200 bytes a row, padded to 256 in the copy.
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    solid(RED, [255, 0, 0, 255], &mut r, &g);
    r.load_scene(&g, &SceneData { meshes: vec![wall(1.0, 0.0, 5.0, 0.8, RED)], billboards: vec![] }).unwrap();
    let (w, h) = (50u32, 50u32);
    let img = r.render_to_rgba(&g, w, h, &Camera::new(1.0), &Lighting::default());
    assert_eq!(img.len(), (w * h * 4) as usize);
    let at = |x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    };
    assert!(near(at(37, 25), [255, 0, 0], 1), "right: {:?}", at(37, 25));
    assert!(!near(at(12, 25), [255, 0, 0], 40), "left: {:?}", at(12, 25));
}

#[test]
fn a_struck_flat_flashes_red_and_an_elites_rim_rings_its_silhouette() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    // 8x8: a green body in the middle 4x4, its margin cut.
    let mut rgba = vec![0u8; 8 * 8 * 4];
    for y in 2..6 {
        for x in 2..6 {
            rgba[(y * 8 + x) * 4..][..4].copy_from_slice(&[0, 200, 0, 255]);
        }
    }
    r.add_texture(&g, GREEN, 8, 8, &rgba, None);
    let flats = BillboardBatch { crack: None, texture: GREEN, size: [2.0, 2.0], bases: vec![[0.0, -1.0, 4.0]] };
    r.load_scene(&g, &SceneData { meshes: vec![], billboards: vec![flats] }).unwrap();
    let light = Lighting { flat_tint: [0.5; 3], flat_sun: [0.5; 3], ..Lighting::default() };
    let plain = r.render_to_rgba(&g, W, H, &cam(), &light);
    let centre = px(&plain, W / 2, H / 2);
    assert!(near(centre, [0, 200, 0], 2), "{centre:?}");
    let margin = px(&plain, W / 2 + 7, H / 2);
    r.set_batch_fx(&g, 0, FlatFx { hit_flash: 1.0, ..FlatFx::default() });
    let struck = r.render_to_rgba(&g, W, H, &cam(), &light);
    let c = px(&struck, W / 2, H / 2);
    assert!(c[0] > 200 && c[1] < 60, "the struck red: {c:?}");
    assert_eq!(px(&struck, W / 2 + 7, H / 2), margin, "the flash keeps to the body");
    r.set_batch_fx(&g, 0, FlatFx { elite_glow: 1.0, ..FlatFx::default() });
    let elite = r.render_to_rgba(&g, W, H, &cam(), &light);
    // The texel beside the body (x 6 of 8) is the rim's bright blue; the body is warmed, still green.
    let rim = px(&elite, W / 2 + 7, H / 2);
    assert!(near(rim, [179, 255, 255], 2), "the rim: {rim:?}");
    let body = px(&elite, W / 2, H / 2);
    assert!(body[1] > 190 && body[2] < 40, "the body: {body:?}");
    r.set_batch_fx(&g, 3, FlatFx { hit_flash: 1.0, ..FlatFx::default() });
}
