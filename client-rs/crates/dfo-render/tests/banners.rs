//! Offscreen checks of the banner pass, the window glass's emission colour and the carried mask. They skip without an
//! adapter unless `DFO_REQUIRE_GPU`.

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

fn px(img: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2]]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 2)
}

fn solid(rgba: [u8; 4], n: usize) -> Vec<u8> {
    rgba.repeat(n)
}

const GLASS: TexKey = TexKey::new(20, 0, 0);
const CLOTH: TexKey = TexKey::new(21, 0, 0);

fn wall(tex: TexKey) -> MeshData {
    let (h, z) = (3.0, 5.0);
    MeshData {
        positions: vec![-h, -h, z, h, -h, z, h, h, z, -h, h, z],
        normals: [0.0, 0.0, -1.0].repeat(4),
        uvs: vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    }
}

#[test]
fn a_window_textures_glass_wears_the_window_style_and_others_stay_white() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.set_inside(Some([0.0; 3]));
    // A grey pane whose every texel is glass: the emission map is white.
    r.add_texture(&g, GLASS, 4, 4, &solid([90, 90, 90, 255], 16), Some(&solid([255, 255, 255, 255], 16)));
    r.load_scene(&g, &SceneData { meshes: vec![wall(GLASS)], billboards: vec![] }).unwrap();
    let dark = Lighting { ambient: [0.0; 3], ..Lighting::default() };
    let cam = Camera::new(1.0);
    assert!(near(px(&r.render_to_rgba(&g, W, H, &cam, &dark), 32, 32), [255, 255, 255]), "a record's own glow");
    r.set_window_texture(GLASS, true);
    assert!(near(px(&r.render_to_rgba(&g, W, H, &cam, &dark), 32, 32), [0, 0, 0]), "the style starts black");
    r.set_window_emission([0.5, 0.25, 0.0]);
    assert!(near(px(&r.render_to_rgba(&g, W, H, &cam, &dark), 32, 32), [128, 64, 0]));
    r.set_window_texture(GLASS, false);
    assert!(near(px(&r.render_to_rgba(&g, W, H, &cam, &dark), 32, 32), [255, 255, 255]));
}

#[test]
fn a_banner_hangs_its_picture_top_up_and_cuts_its_swallowtail() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.set_inside(Some([0.0; 3]));
    // 4 x 8, rows bottom-up: the foot's two rows cut (alpha 0), then red, then the top half blue.
    let mut pic = Vec::new();
    for row in 0..8 {
        let c = match row {
            0..=1 => [0, 255, 0, 0],
            2..=3 => [255, 0, 0, 255],
            _ => [0, 0, 255, 255],
        };
        pic.extend(solid(c, 4));
    }
    r.add_texture(&g, CLOTH, 4, 8, &pic, None);
    r.load_scene(&g, &SceneData::default()).unwrap();
    let b = Banner { texture: CLOTH, top: [0.0, 1.35, 4.0], right: [1.0, 0.0, 0.0], out: [0.0, 0.0, -1.0], phase: 0.0 };
    r.set_banners(&g, &[b], 0.0, 0.0);
    let cam = Camera::new(1.0);
    let img = r.render_to_rgba(&g, W, H, &cam, &Lighting::default());
    let column: Vec<[u8; 3]> = (0..H).map(|y| px(&img, 32, y)).collect();
    let first = |c: [u8; 3]| column.iter().position(|&p| near(p, c));
    let (blue, red) = (first([0, 0, 255]).expect("blue"), first([255, 0, 0]).expect("red"));
    assert!(blue < red, "the picture's top hangs at the top: blue row {blue}, red row {red}");
    assert!(column.iter().all(|&p| !near(p, [0, 255, 0])), "the cut is discarded");
    assert!(near(column[H as usize - 2], [0, 0, 0]), "nothing under the cut foot");
    // A new scene takes the banners down.
    r.load_scene(&g, &SceneData::default()).unwrap();
    let img = r.render_to_rgba(&g, W, H, &cam, &Lighting::default());
    assert!(near(px(&img, 32, 32), [0, 0, 0]));
}

#[test]
fn the_carried_mask_is_kept_as_handed() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    assert_eq!(r.carried(), 0);
    r.set_carried(0b11);
    assert_eq!(r.carried(), 0b11);
}
