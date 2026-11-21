//! The hosts' moving meshes and dithered views (movers.rs), offscreen: a put mesh drawn at a matrix, its vertices
//! moved, a scene mesh's own range drawn at a share through the ordered dither while the rest of it stays whole.

use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::*;

const W: u32 = 64;
const H: u32 = 64;
const RED: TexKey = TexKey::new(1, 0, 0);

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

/// Two squares side by side facing the camera at z = 5: the left one indices 0..6, the right one 6..12.
fn pair() -> MeshData {
    let sq = |l: f32, r: f32| vec![l, -1.0, 5.0, r, -1.0, 5.0, r, 1.0, 5.0, l, 1.0, 5.0];
    let mut positions = sq(-2.0, -0.2);
    positions.extend(sq(0.2, 2.0));
    MeshData {
        positions,
        normals: [0.0, 0.0, -1.0].repeat(8),
        uvs: [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0].repeat(2),
        indices: vec![0, 2, 1, 0, 3, 2, 4, 6, 5, 4, 7, 6],
        draws: vec![MeshDraw { first_index: 0, index_count: 12, texture: RED }],
        model: IDENTITY,
    }
}

/// How many red pixels in the left and the right half of the frame.
fn reds(img: &[u8]) -> (usize, usize) {
    let mut out = (0, 0);
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            if img[i] > 200 && img[i + 1] < 40 {
                // the mirrored projection: world +x is drawn on the screen's left
                if x < W / 2 {
                    out.0 += 1
                } else {
                    out.1 += 1
                }
            }
        }
    }
    out
}

#[test]
fn a_put_mesh_draws_where_its_view_stands_it_and_moves() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, RED, 2, 2, &[255, 0, 0, 255].repeat(4), None);
    r.put_mesh(&g, 7, &pair()).unwrap();
    let cam = Camera::new(1.0);
    let light = Lighting::default();
    assert_eq!(reds(&r.render_to_rgba(&g, W, H, &cam, &light)), (0, 0), "a put mesh without a view is not drawn");
    let view = |model: Option<[f32; 16]>| MeshView { mesh: ViewOf::Keyed(7), model, ranges: None, keep: 1.0 };
    r.set_views(&g, &[view(None)]);
    let (a, b) = reds(&r.render_to_rgba(&g, W, H, &cam, &light));
    assert!(a > 100 && b > 100, "both squares: {a} {b}");
    // pushed 100 m off to the side: gone from the frame
    let mut far = IDENTITY;
    far[12] = 100.0;
    r.set_views(&g, &[view(Some(far))]);
    assert_eq!(reds(&r.render_to_rgba(&g, W, H, &cam, &light)), (0, 0));
    // its vertices moved: only the left square stands in front, the right one behind the camera
    let mut p = pair().positions;
    for v in p.chunks_mut(3).skip(4) {
        v[2] = -5.0;
    }
    r.move_vertices(&g, 7, &p, &[0.0, 0.0, -1.0].repeat(8)).unwrap();
    assert!(r.move_vertices(&g, 7, &p[..9], &[0.0; 9]).is_err(), "a bake keeps the vertex count");
    r.set_views(&g, &[view(None)]);
    let (a, b) = reds(&r.render_to_rgba(&g, W, H, &cam, &light));
    assert!((a > 100) != (b > 100), "one square: {a} {b}");
    r.drop_mesh(7);
    assert!(!r.has_mesh(7));
    assert_eq!(reds(&r.render_to_rgba(&g, W, H, &cam, &light)), (0, 0));
}

#[test]
fn a_scene_meshs_range_dithers_to_its_share_and_the_rest_stays_whole() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, RED, 2, 2, &[255, 0, 0, 255].repeat(4), None);
    r.load_scene(&g, &SceneData { meshes: vec![pair()], billboards: vec![] }).unwrap();
    let cam = Camera::new(1.0);
    let light = Lighting::default();
    let (a0, b0) = reds(&r.render_to_rgba(&g, W, H, &cam, &light));
    let range = |first: u32| Some(vec![MeshDraw { first_index: first, index_count: 6, texture: RED }]);
    let view = |first, keep| MeshView { mesh: ViewOf::Scene(0), model: None, ranges: range(first), keep };
    // egOcclude's plan: the rest (the left square, indices 0..6) whole, the piece (6..12) at a quarter
    r.set_views(&g, &[view(0, 1.0), view(6, 0.25)]);
    let (a, b) = reds(&r.render_to_rgba(&g, W, H, &cam, &light));
    let whole = [a0, b0];
    let (kept, dithered) = if a == a0 { (a, b) } else { (b, a) };
    assert!(whole.contains(&kept), "the rest drawn whole: {a} {b} vs {a0} {b0}");
    let full = if a == a0 { b0 } else { a0 };
    let share = dithered as f64 / full as f64;
    assert!((share - 0.25).abs() < 0.06, "4 of bayer4's 16 kept: {share}");
    // keep 0 draws nothing of it; a new scene forgets the views
    r.set_views(&g, &[view(0, 1.0), view(6, 0.0)]);
    let (a, b) = reds(&r.render_to_rgba(&g, W, H, &cam, &light));
    assert!(a == 0 || b == 0);
    r.load_scene(&g, &SceneData { meshes: vec![pair()], billboards: vec![] }).unwrap();
    assert_eq!(reds(&r.render_to_rgba(&g, W, H, &cam, &light)), (a0, b0));
}

#[test]
fn mover_flats_draw_and_survive_a_scene_load() {
    let Some(g) = gpu() else { return };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, RED, 2, 2, &[255, 0, 0, 255].repeat(4), None);
    let flat = BillboardBatch { crack: None, texture: RED, size: [2.0, 2.0], bases: vec![[0.0, -1.0, 5.0]] };
    r.set_mover_flats(&g, &[flat]);
    let cam = Camera::new(1.0);
    let n = |r: &mut Renderer| {
        let (a, b) = reds(&r.render_to_rgba(&g, W, H, &cam, &Lighting::default()));
        a + b
    };
    assert!(n(&mut r) > 100);
    r.load_scene(&g, &SceneData::default()).unwrap();
    assert!(n(&mut r) > 100, "the movers' flats are the hosts', not the scene's");
    r.set_mover_flats(&g, &[]);
    assert_eq!(n(&mut r), 0);
}
