//! The sun map (sun_shadow.rs, shadowPass.js's sun cascades) on an offscreen frame: a caster above and out of view
//! darkens the ground where the sun puts its shadow, and nothing else; a scene mesh marked `set_no_cast`, a sun too
//! low, or the map off, darkens nothing. Skips without an adapter, as offscreen.rs does.

use dfo_render::*;

const W: u32 = 64;
const H: u32 = 64;
const GREY: TexKey = TexKey::new(1, 0, 0);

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

fn px(img: &[u8], x: u32, y: u32) -> u8 {
    img[((y * W + x) * 4) as usize]
}

/// A horizontal square at height `y`, both windings (seen from above and below).
fn floor(cx: f32, y: f32, cz: f32, half: f32) -> MeshData {
    let (l, r, n, f) = (cx - half, cx + half, cz - half, cz + half);
    MeshData {
        positions: vec![l, y, n, r, y, n, r, y, f, l, y, f],
        normals: [0.0, 1.0, 0.0].repeat(4),
        uvs: vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0],
        indices: vec![0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 12, texture: GREY }],
        model: IDENTITY,
    }
}

/// The camera at the origin looking at the ground at (0, -1, 6); the sun's shadow of a thing about (0, 3, 2) lands
/// there (the light comes down at 45 degrees from +y -z).
fn cam() -> Camera {
    Camera { pitch: -(1.0f32 / 6.0).atan(), ..Camera::new(W as f32 / H as f32) }
}

fn sun(y: f32) -> Lighting {
    let l = [0.0f32, y, -1.0];
    let n = (l[1] * l[1] + 1.0).sqrt();
    Lighting {
        light_dir: [0.0, l[1] / n, -1.0 / n],
        sun_scale: 1.0,
        sun_color: [1.0; 3],
        ambient: [0.2; 3],
        flat_tint: [0.2; 3],
        flat_sun: [0.8; 3],
        ..Lighting::default()
    }
}

/// With DFO_SHOT_DIR set, the frame is kept there as a PNG (for a look; nothing is committed).
fn keep(name: &str, img: &[u8]) {
    let Some(dir) = std::env::var_os("DFO_SHOT_DIR") else { return };
    let f = std::fs::File::create(std::path::Path::new(&dir).join(name)).expect("shot file");
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.write_header().and_then(|mut w| w.write_image_data(img)).expect("shot png");
}

fn frame(r: &mut Renderer, g: &Gpu, light: &Lighting) -> Vec<u8> {
    r.render_to_rgba(g, W, H, &cam(), light)
}

fn setup(g: &Gpu, caster: bool) -> Renderer {
    let mut r = Renderer::new(g, OFFSCREEN_FORMAT);
    r.add_texture(g, GREY, 2, 2, &[200, 200, 200, 255].repeat(4), None);
    let mut meshes = vec![floor(0.0, -1.0, 10.0, 20.0)];
    if caster {
        meshes.push(floor(0.0, 3.0, 2.0, 1.0));
    }
    r.load_scene(g, &SceneData { meshes, billboards: vec![] }).unwrap();
    r
}

#[test]
fn a_caster_out_of_view_shades_the_ground_under_its_sun() {
    let Some(g) = gpu() else { return };
    let mut r = setup(&g, true);
    let off = frame(&mut r, &g, &sun(1.0));
    r.set_sun_shadows(true);
    let on = frame(&mut r, &g, &sun(1.0));
    keep("v1_caster_off.png", &off);
    keep("v1_caster_on.png", &on);
    let (cx, cy) = (W / 2, H / 2);
    // off: lit at 200 * (0.2 + 0.707); on: the ambient's 200 * 0.2 where the shadow falls
    assert!(px(&off, cx, cy) > 150, "lit {}", px(&off, cx, cy));
    assert!(px(&on, cx, cy) < 60, "shadowed {}", px(&on, cx, cy));
    // the ground near the eye, out of the shadow, is as lit as without the map
    assert!(px(&on, cx, H - 2).abs_diff(px(&off, cx, H - 2)) <= 2);
    // a sun under SHADOW_MIN_SUN_Y casts nothing
    let low = sun(0.03);
    assert_eq!(frame(&mut r, &g, &low), {
        r.set_sun_shadows(false);
        frame(&mut r, &g, &low)
    });
}

#[test]
fn a_mesh_marked_no_cast_casts_nothing_and_an_empty_scene_casts_nothing() {
    let Some(g) = gpu() else { return };
    let mut r = setup(&g, true);
    r.set_sun_shadows(true);
    r.set_no_cast([1]);
    let marked = frame(&mut r, &g, &sun(1.0));
    let mut bare = setup(&g, false);
    bare.set_sun_shadows(true);
    let plain = frame(&mut bare, &g, &sun(1.0));
    let (cx, cy) = (W / 2, H / 2);
    assert!(px(&marked, cx, cy) > 150, "{}", px(&marked, cx, cy));
    assert!(px(&marked, cx, cy).abs_diff(px(&plain, cx, cy)) <= 2);
}

#[test]
fn a_standing_flat_casts_its_card_and_a_flat_in_shadow_loses_its_sun() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, GREY, 2, 2, &[200, 200, 200, 255].repeat(4), None);
    // a 2 m card standing at (0, 2, 2): its shadow reaches the ground about (0, -1, 6)
    let card = BillboardBatch { crack: None, texture: GREY, size: [2.0, 2.0], bases: vec![[0.0, 2.0, 2.0]] };
    // a flat on the ground in that shadow, and one beside it in the sun
    let shaded = BillboardBatch {
        crack: None,
        texture: GREY,
        size: [0.4, 0.6],
        bases: vec![[0.0, -1.0, 6.0], [3.0, -1.0, 6.0]],
    };
    let scene = SceneData { meshes: vec![floor(0.0, -1.0, 10.0, 20.0)], billboards: vec![card, shaded] };
    r.load_scene(&g, &scene).unwrap();
    let off = frame(&mut r, &g, &sun(1.0));
    r.set_sun_shadows(true);
    let on = frame(&mut r, &g, &sun(1.0));
    keep("v1_card_off.png", &off);
    keep("v1_card_on.png", &on);
    let (cx, cy) = (W / 2, H / 2);
    // the small flat in the card's shadow: tint 0.2 + sun 0.8 off, the sun gone on
    let fy = cy - 2;
    assert!(px(&off, cx, fy) > 150 && px(&on, cx, fy) < 60, "{} {}", px(&off, cx, fy), px(&on, cx, fy));
    // the ground beside the flat is shaded by the card too
    assert!(px(&on, cx - 6, cy + 1) < 60, "{}", px(&on, cx - 6, cy + 1));
}
