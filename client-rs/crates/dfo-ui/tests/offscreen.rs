//! The UI pass drawn offscreen and checked pixel by pixel. Without a GPU adapter it skips, unless `DFO_REQUIRE_GPU`
//! is set (lavapipe in a container: `apt-get install mesa-vulkan-drivers`).
use dfo_render::{wgpu, Gpu};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::{Quad, FULL_UV, WHITE};

const W: u32 = 32;
const H: u32 = 16;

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

fn rgb(p: [u8; 4]) -> [u8; 3] {
    [p[0], p[1], p[2]]
}

#[test]
fn quads_draw_with_the_classic_art_law() {
    let Some(g) = gpu() else { return };
    let mut ui = UiRenderer::new(&g, dfo_render::OFFSCREEN_FORMAT);
    // 2x2 texture, top row first: transparent (cut out), opaque red; bottom row: opaque grey 200, opaque grey 200
    #[rustfmt::skip]
    let tex = ui.upload(&g, 2, 2, &[0, 255, 0, 0, 255, 0, 0, 255, 200, 200, 200, 255, 200, 200, 200, 255]);
    let target = offscreen_target(&g, W, H);
    let view = target.create_view(&Default::default());
    let blue = wgpu::Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
    let quads = vec![
        // textured over 0..8 square: top-left texel cut out (blue shows), top-right red, bottom row tinted grey
        Quad { tex: Some(tex), x: 0.0, y: 0.0, w: 8.0, h: 8.0, uv: FULL_UV, color: [1.0, 0.5, 1.0, 0.2] },
        // a solid white quad at half alpha over x 16..24: blends with the blue
        Quad { tex: None, x: 16.0, y: 0.0, w: 8.0, h: 8.0, uv: FULL_UV, color: [1.0, 1.0, 1.0, 0.5] },
        // a solid opaque quad in the bottom-right corner: y is down from the top
        Quad { tex: None, x: 24.0, y: 8.0, w: 8.0, h: 8.0, uv: FULL_UV, color: WHITE },
    ];
    ui.draw(&g, &view, W, H, &quads, Some(blue));
    let img = read_rgba(&g, &target);
    assert_eq!(rgb(px(&img, 1, 1)), [0, 0, 255], "cut-out texel");
    // the textured quad is opaque whatever the tint's alpha
    assert_eq!(rgb(px(&img, 6, 1)), [255, 0, 0], "red texel");
    // the bottom row is the texture's second row (v down), tinted by (1, 0.5, 1)
    let grey = px(&img, 2, 6);
    assert!(grey[0] == 200 && grey[1].abs_diff(100) <= 1 && grey[2] == 200, "tinted grey: {grey:?}");
    let half = px(&img, 20, 4);
    assert!(
        half[0].abs_diff(128) <= 1 && half[1].abs_diff(128) <= 1 && half[2] == 255,
        "half white over blue: {half:?}"
    );
    assert_eq!(rgb(px(&img, 28, 12)), [255, 255, 255], "bottom-right");
    assert_eq!(rgb(px(&img, 28, 4)), [0, 0, 255], "above it");
    // drawing again with no clear keeps what the target holds
    ui.draw(&g, &view, W, H, &vec![], None);
    assert_eq!(rgb(px(&read_rgba(&g, &target), 28, 12)), [255, 255, 255], "Load keeps the frame");
}

#[test]
fn the_soft_arm_blends_a_texel_under_half_alpha() {
    let Some(g) = gpu() else { return };
    let mut ui = UiRenderer::new(&g, dfo_render::OFFSCREEN_FORMAT);
    // one white texel at alpha 64: the classic law cuts it, the soft arm blends it over the blue
    let tex = ui.upload(&g, 1, 1, &[255, 255, 255, 64]);
    let target = offscreen_target(&g, W, H);
    let view = target.create_view(&Default::default());
    let blue = wgpu::Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
    let quads = vec![
        Quad { tex: Some(tex), x: 0.0, y: 0.0, w: 8.0, h: 8.0, uv: FULL_UV, color: WHITE },
        Quad { tex: Some(tex), x: 8.0, y: 0.0, w: 8.0, h: 8.0, uv: FULL_UV, color: WHITE }.soft(),
    ];
    ui.draw(&g, &view, W, H, &quads, Some(blue));
    let img = read_rgba(&g, &target);
    assert_eq!(rgb(px(&img, 2, 2)), [0, 0, 255], "classic: cut out");
    let soft = px(&img, 12, 2);
    assert!(soft[0].abs_diff(64) <= 2 && soft[2] == 255, "soft: a quarter white over blue: {soft:?}");
}
