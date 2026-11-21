//! Offscreen checks of the optional passes: mip chains, the dungeon light model and emissive flats, the blended
//! flats, the classic sky's panoramas and the water sheet. They skip without an adapter unless `DFO_REQUIRE_GPU`.

use dfo_render::lights::*;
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

fn px(img: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2], img[i + 3]]
}

fn near(a: [u8; 4], b: [u8; 3], tol: u8) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= tol)
}

/// A square facing the camera at the origin, `half` metres each way about (0, 0, z), its UVs repeating `rep` times.
fn wall(z: f32, half: f32, rep: f32, tex: TexKey) -> MeshData {
    MeshData {
        positions: vec![-half, -half, z, half, -half, z, half, half, z, -half, half, z],
        normals: [0.0, 0.0, -1.0].repeat(4),
        uvs: vec![0.0, 0.0, rep, 0.0, rep, rep, 0.0, rep],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    }
}

fn cam() -> Camera {
    Camera::new(W as f32 / H as f32)
}

fn scene(meshes: Vec<MeshData>, billboards: Vec<BillboardBatch>) -> SceneData {
    SceneData { meshes, billboards }
}

const CHECK: TexKey = TexKey::new(10, 0, 0);
const GREY: TexKey = TexKey::new(11, 0, 0);
const RED: TexKey = TexKey::new(12, 0, 0);
const BLUE: TexKey = TexKey::new(13, 0, 0);

#[test]
fn far_texels_read_their_mip_not_one_texel() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    // 64x64 one-texel black and white checks, repeated 64 times over a wall 80 m off: dozens of texels a pixel.
    let mut check = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let v = if (x + y) % 2 == 0 { 255 } else { 0 };
            check.extend_from_slice(&[v, v, v, 255]);
        }
    }
    r.add_texture(&g, CHECK, 64, 64, &check, None);
    r.load_scene(&g, &scene(vec![wall(80.0, 40.0, 64.0, CHECK)], vec![])).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    for (x, y) in [(20, 20), (32, 32), (40, 45), (10, 50)] {
        let p = px(&img, x, y);
        // The chain's mean grey (128), never a single texel's black or white (the moire).
        assert!(near(p, [128, 128, 128], 2), "({x}, {y}): {p:?}");
    }
    assert_eq!(textures::mip_chain(64, 64, &check).len(), 7);
    assert_eq!(
        textures::mip_chain(5, 2, &[0; 40]).iter().map(|l| (l.0, l.1)).collect::<Vec<_>>(),
        [(5, 2), (2, 1), (1, 1)]
    );
}

#[test]
fn a_dungeon_is_dark_but_the_torch_and_lamps_light_it() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, GREY, 1, 1, &[200, 200, 200, 255], None);
    r.load_scene(&g, &scene(vec![wall(5.0, 4.0, 1.0, GREY)], vec![])).unwrap();
    let c = cam();
    // Ambient alone: 0.12 of the wall, darkened a little more by the black exponential fog.
    let dark = dungeon_lighting(DUNGEON_AMBIENT, &[], c.eye, &[]);
    let img = r.render_to_rgba(&g, W, H, &c, &dark);
    let p = px(&img, W / 2, H / 2);
    assert!(near(p, [23, 23, 23], 2), "ambient: {p:?}");
    // The torch: 1.2 up and 0.3 left of the feet at the eye's height minus 1.2, range 8: the wall is lit.
    let torch = player_torch_light([c.eye[0], c.eye[1] - 1.2, c.eye[2]], c.yaw, 8.0, TORCH_OFFSET, [0.8; 3]);
    let lit = dungeon_lighting(DUNGEON_AMBIENT, &[], c.eye, &[torch.unwrap()]);
    let img = r.render_to_rgba(&g, W, H, &c, &lit);
    let q = px(&img, W / 2, H / 2);
    // att = 1 - 5/8: 0.14 x 0.8 of the texel over the ambient, about twice as bright.
    assert!(q[0] >= 2 * p[0], "torch: {q:?}");
    // A block light past the block range on XZ is off; one in range lights the wall.
    let far = dungeon_light([0.0; 3], 0, 0, 3000, 400.0);
    let img = r.render_to_rgba(&g, W, H, &c, &dungeon_lighting(DUNGEON_AMBIENT, &[far], c.eye, &[]));
    assert!(near(px(&img, W / 2, H / 2), [23, 23, 23], 2));
    let lamp = dungeon_light([0.0; 3], 0, 0, 120, 100.0);
    let img = r.render_to_rgba(&g, W, H, &c, &dungeon_lighting(DUNGEON_AMBIENT, &[lamp], c.eye, &[]));
    assert!(px(&img, W / 2, H / 2)[0] >= 2 * p[0], "{:?}", px(&img, W / 2, H / 2));
}

#[test]
fn an_emissive_flat_is_its_own_colour_in_the_dark() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let flame = [250, 160, 40, 255];
    // The auto-emissive arm: the emission map is the albedo itself.
    r.add_texture(&g, RED, 1, 1, &flame, Some(&flame));
    r.add_texture(&g, BLUE, 1, 1, &[250, 160, 40, 255], None);
    let at = |x: f32, tex| BillboardBatch { crack: None, texture: tex, size: [1.0, 2.0], bases: vec![[x, -1.0, 4.0]] };
    r.load_scene(&g, &scene(vec![], vec![at(-0.8, RED), at(0.8, BLUE)])).unwrap();
    let mut dark = dungeon_lighting(DUNGEON_AMBIENT, &[], [0.0; 3], &[]);
    dark.fog = Fog::Off;
    let img = r.render_to_rgba(&g, W, H, &cam(), &dark);
    let (lit, plain) = (px(&img, W / 2 - 7, H / 2), px(&img, W / 2 + 7, H / 2));
    assert!(near(lit, [250, 160, 40], 1), "emissive: {lit:?}");
    assert!(near(plain, [30, 19, 5], 2), "plain: {plain:?}");
}

#[test]
fn spectral_and_concealed_flats_blend_over_what_is_behind() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, BLUE, 1, 1, &[0, 0, 255, 255], None);
    // The spectral albedo's 180 alpha.
    r.add_texture(&g, RED, 1, 1, &[255, 0, 0, 180], None);
    let flat = |x: f32| BillboardBatch { crack: None, texture: RED, size: [1.0, 2.0], bases: vec![[x, -1.0, 4.0]] };
    r.load_scene(&g, &scene(vec![wall(8.0, 6.0, 1.0, BLUE)], vec![flat(0.0)])).unwrap();
    let ghost = BlendedBatch { batch: flat(-1.2), blend: FlatBlend::Spectral };
    let shade = BlendedBatch {
        batch: flat(1.2),
        blend: FlatBlend::Conceal { mode: ConcealMode::Black, opacity: 0.5, seconds: 0.0, phase: 0.0 },
    };
    r.load_passes(&g, &ScenePasses { blended: vec![ghost, shade], water: vec![] }).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    // Opaque: 180 alpha passes the 0.5 cut and draws whole.
    assert!(near(px(&img, W / 2, H / 2), [255, 0, 0], 1), "{:?}", px(&img, W / 2, H / 2));
    // Spectral: 180/255 red over the blue wall.
    let s = px(&img, W / 2 - 10, H / 2);
    assert!(near(s, [180, 0, 75], 2), "spectral: {s:?}");
    // Concealed black at half of 180/255: the blue wall darkened by 0.353.
    let c = px(&img, W / 2 + 10, H / 2);
    assert!(near(c, [0, 0, 165], 2), "conceal: {c:?}");
    // Without passes the frame has no blended flats.
    r.load_passes(&g, &ScenePasses::default()).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    assert!(near(px(&img, W / 2 - 10, H / 2), [0, 0, 255], 1));
}

#[test]
fn the_night_sky_replaces_the_fallback() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let (w, h) = (512u32, 219u32);
    let rgba: Vec<u8> = (0..h).flat_map(|y| (0..w).flat_map(move |_| [10, 10, (y / 2) as u8, 255])).collect();
    let pano = SkyPanorama::night(w, h, &rgba);
    r.set_sky(&g, &pano);
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    // Just above the horizon: the night IMG's bottom rows, its clear colour below the horizon line.
    let p = px(&img, W / 2, H / 2 - 1);
    assert!(near(p, [10, 10, 0], 2), "{p:?}");
    assert!(near(px(&img, W / 2, H - 2), [10, 10, 0], 1), "clear colour");
}

/// A 2 x 2 tile water sheet on y = 0 at z 3.2 .. 16, x -6.4 .. 6.4: tiles (0, 0) water, (1, 0) dry, (0, 1) a puddle
/// record whose art is water on its left half, (1, 1) water.
fn sheet() -> WaterSheet {
    let (x0, z0, t) = (-6.4f32, 3.2f32, 6.4f32);
    let mut positions = Vec::new();
    for z in 0..3 {
        for x in 0..3 {
            positions.extend_from_slice(&[x0 + x as f32 * t, 0.0, z0 + z as f32 * t]);
        }
    }
    let mut indices = Vec::new();
    for z in 0..2u32 {
        for x in 0..2u32 {
            let i0 = z * 3 + x;
            indices.extend_from_slice(&[i0, i0 + 3, i0 + 4, i0, i0 + 4, i0 + 1]);
        }
    }
    let mut model = IDENTITY;
    // Local x and z start at 0 for the tilemap: the model moves the grid into place.
    let local: Vec<f32> = positions.chunks(3).flat_map(|p| [p[0] - x0, p[1], p[2] - z0]).collect();
    model[12] = x0;
    model[14] = z0;
    let mut corners = vec![0u8; 256];
    corners[0] = 0xf; // record 0: water
    corners[8 << 2] = 0xf; // record 8: a puddle, whole by the table, cut by its art
    let mask: Vec<u8> = (0..16 * 16).map(|i| if i % 16 < 8 { 255 } else { 0 }).collect();
    WaterSheet {
        positions: local,
        depths: vec![2.0; 9],
        indices,
        model,
        tile_size: t,
        tile_dim: 2,
        tilemap: vec![0, 1 << 2, 8 << 2, 0],
        corners,
        body_color: [0.2, 0.4, 0.5],
        puddles: vec![PuddleMask { record: 8, size: 16, alpha: mask }],
        open: false,
    }
}

#[test]
fn water_lies_on_its_tiles_and_puddles_on_their_art() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, GREY, 1, 1, &[200, 200, 200, 255], None);
    // The ground under the sheet, 2 m down, facing up.
    let ground = MeshData {
        positions: vec![-20.0, -2.0, 0.0, 20.0, -2.0, 0.0, 20.0, -2.0, 40.0, -20.0, -2.0, 40.0],
        normals: [0.0, 1.0, 0.0].repeat(4),
        uvs: vec![0.0; 8],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: GREY }],
        model: IDENTITY,
    };
    r.load_scene(&g, &scene(vec![ground.clone()], vec![])).unwrap();
    let c = Camera { eye: [0.0, 12.0, 9.6], pitch: -std::f32::consts::FRAC_PI_2 + 0.001, ..cam() };
    let light = Lighting { ambient: [0.6; 3], ..Lighting::default() };
    let dry = r.render_to_rgba(&g, W, H, &c, &light);
    r.load_passes(&g, &ScenePasses { blended: vec![], water: vec![sheet()] }).unwrap();
    r.set_water_frame(&g, &WaterFrame::default());
    let wet = r.render_to_rgba(&g, W, H, &c, &light);
    let ground_px = px(&dry, W / 2, H / 2);
    assert!(near(ground_px, [120, 120, 120], 1), "{ground_px:?}");
    let differs = |x, y| !near(px(&wet, x, y), [120, 120, 120], 6);
    // Find the tiles on screen by their centres.
    let screen = |x: f32, z: f32| -> (u32, u32) {
        let (proj, view) = (c.proj(), c.view());
        let p = [x, 0.0, z, 1.0];
        let mul = |m: &[f32; 16], v: [f32; 4]| -> [f32; 4] {
            std::array::from_fn(|i| (0..4).map(|k| m[k * 4 + i] * v[k]).sum())
        };
        let clip = mul(&proj, mul(&view, p));
        let (sx, sy) = ((clip[0] / clip[3] * 0.5 + 0.5) * W as f32, (0.5 - clip[1] / clip[3] * 0.5) * H as f32);
        ((sx as u32).min(W - 1), (sy as u32).min(H - 1))
    };
    let (wx, wy) = screen(-3.2, 6.4);
    let (dx, dy) = screen(3.2, 6.4);
    let (pl, pyl) = screen(-4.8, 12.8);
    let (pr, pyr) = screen(-1.6, 12.8);
    assert!(differs(wx, wy), "water tile: {:?}", px(&wet, wx, wy));
    assert!(!differs(dx, dy), "dry tile: {:?}", px(&wet, dx, dy));
    assert!(differs(pl, pyl), "the puddle art's water half: {:?}", px(&wet, pl, pyl));
    assert!(!differs(pr, pyr), "the puddle art's dry half: {:?}", px(&wet, pr, pyr));
    // A sheet whose arrays disagree is refused, and the last passes stay.
    let mut bad = sheet();
    bad.depths.pop();
    assert!(r.load_passes(&g, &ScenePasses { blended: vec![], water: vec![bad.clone()] }).is_err());
    assert!(r.set_water(&g, &[bad]).is_err());
    let still = |r: &mut Renderer| differs_in(&r.render_to_rgba(&g, W, H, &c, &light), wx, wy);
    assert!(still(&mut r), "a refused sheet keeps the last water");
    // The scene reloaded for its moving flats, and new blended flats, keep the water; set_water replaces it.
    r.load_scene(&g, &scene(vec![ground.clone()], vec![])).unwrap();
    r.set_blended(&g, &[]);
    assert!(still(&mut r), "load_scene and set_blended keep the water");
    r.set_water(&g, &[]).unwrap();
    assert!(!still(&mut r), "set_water(&[]) takes it away");
    r.set_water(&g, &[sheet()]).unwrap();
    assert!(still(&mut r));
}

fn differs_in(img: &[u8], x: u32, y: u32) -> bool {
    !near(px(img, x, y), [120, 120, 120], 6)
}

#[test]
fn blended_flats_draw_farthest_first_and_a_new_scene_drops_them() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let green = TexKey::new(14, 0, 0);
    r.add_texture(&g, BLUE, 1, 1, &[0, 0, 255, 255], None);
    r.add_texture(&g, RED, 1, 1, &[255, 0, 0, 180], None);
    r.add_texture(&g, green, 1, 1, &[0, 255, 0, 180], None);
    r.load_scene(&g, &scene(vec![wall(8.0, 6.0, 1.0, BLUE)], vec![])).unwrap();
    let at = |tex, z: f32| BlendedBatch {
        batch: BillboardBatch { crack: None, texture: tex, size: [2.0, 2.0], bases: vec![[0.0, -1.0, z]] },
        blend: FlatBlend::Spectral,
    };
    // Handed nearest first: the draw must still put the far red under the near green.
    r.load_passes(&g, &ScenePasses { blended: vec![at(green, 3.0), at(RED, 5.0)], water: vec![] }).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    let p = px(&img, W / 2, H / 2);
    assert!(near(p, [53, 180, 22], 3), "{p:?}");
    r.load_scene(&g, &scene(vec![wall(8.0, 6.0, 1.0, BLUE)], vec![])).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam(), &Lighting::default());
    assert!(near(px(&img, W / 2, H / 2), [0, 0, 255], 1), "{:?}", px(&img, W / 2, H / 2));
}
