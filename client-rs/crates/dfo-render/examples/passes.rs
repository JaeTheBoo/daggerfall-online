//! Snapshots of the passes on real ARENA2 data: `cargo run -p dfo-render --example passes -- <out-dir> [tag]`.
//! Writes passes-{mips,dungeon,ghost,sky-day,sky-night,water}-<tag>.png (960x540, offscreen).

use dfo_assets::baseimage::{self, SPECTRAL_ALPHA, SPECTRAL_EYES_PATCHED};
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::sky::SkyFile;
use dfo_assets::texture::TextureFile;
use dfo_render::lights::*;
use dfo_render::sky::{apply_night_stars, night_sky_image_name, sky_index};
use dfo_render::*;
use std::path::{Path, PathBuf};

const W: u32 = 960;
const H: u32 = 540;

fn read(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

/// A record's RGBA (bottom-up), its size, and the remapped bitmap for a spectral archive.
fn texture(arena2: &Path, pal: &DfPalette, archive: u32, record: i32, frame: i32) -> (u32, u32, Vec<u8>) {
    let name = format!("TEXTURE.{archive:03}");
    let bytes = read(arena2, &name);
    let t = TextureFile::load(&bytes, &name, Some(pal.clone())).unwrap();
    let b = t.bitmap(record, frame).unwrap().unwrap();
    let c = baseimage::get_color32(&b, &t.palette, Some(0), 0, None, 255).unwrap();
    (c.width as u32, c.height as u32, c.colors)
}

fn save(dir: &Path, name: &str, tag: &str, rgba: &[u8]) {
    let p = dir.join(format!("passes-{name}-{tag}.png"));
    let f = std::fs::File::create(&p).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
    println!("{}", p.display());
}

/// A quad seen from the side its normal `n` faces (the other side is culled), its texture repeating every `m` metres.
fn quad(p: [[f32; 3]; 4], n: [f32; 3], m: f32, tex: TexKey) -> MeshData {
    let len = |q: [f32; 3]| (0..3).map(|i| (q[i] - p[0][i]).powi(2)).sum::<f32>().sqrt() / m;
    let (u, v) = (len(p[1]), len(p[3]));
    let (a, b) = ([0, 1, 2].map(|i| p[1][i] - p[0][i]), [0, 1, 2].map(|i| p[3][i] - p[0][i]));
    let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let front = c[0] * n[0] + c[1] * n[1] + c[2] * n[2] < 0.0;
    MeshData {
        positions: p.iter().flatten().copied().collect(),
        normals: n.repeat(4),
        uvs: vec![0.0, 0.0, u, 0.0, u, v, 0.0, v],
        indices: if front { vec![0, 2, 1, 0, 3, 2] } else { vec![0, 1, 2, 0, 2, 3] },
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("out dir"));
    let tag = args.next().unwrap_or_else(|| "v1".into());
    let arena2 = dfo_assets::arena2_path().expect("ARENA2");
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL"), "ART_PAL.COL").unwrap();
    let g = Gpu::headless().unwrap();
    let mut cam = Camera::new(W as f32 / H as f32);

    // 1. Mips: a long ground of a fine-detailed texture (Daggerfall's city paving, TEXTURE.302 record 2) to 300 m.
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let ground = TexKey::new(302, 2, 0);
    let (w, h, px) = texture(&arena2, &pal, 302, 2, 0);
    r.add_texture(&g, ground, w, h, &px, None);
    let floor = quad(
        [[-300.0, 0.0, -300.0], [300.0, 0.0, -300.0], [300.0, 0.0, 300.0], [-300.0, 0.0, 300.0]],
        [0.0, 1.0, 0.0],
        6.4,
        ground,
    );
    r.load_scene(&g, &SceneData { meshes: vec![floor.clone()], billboards: vec![] }).unwrap();
    cam.eye = [0.0, 1.7, 0.0];
    cam.pitch = -0.12;
    save(&dir, "mips", &tag, &r.render_to_rgba(&g, W, H, &cam, &Lighting::default()));

    // 2. A dungeon corridor: walls, floor and ceiling of TEXTURE.019, the dungeon ambient, two block lights and the
    // torch; a lit candle flat (TEXTURE.210 record 4, emissive) on the floor.
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let wall_k = TexKey::new(19, 0, 0);
    let (w, h, px) = texture(&arena2, &pal, 19, 0, 0);
    r.add_texture(&g, wall_k, w, h, &px, None);
    let candle = TexKey::new(210, 4, 0);
    let (cw, ch, cpx) = texture(&arena2, &pal, 210, 4, 0);
    r.add_texture(&g, candle, cw, ch, &cpx, Some(&cpx));
    let (x0, x1, y0, y1, z1) = (-2.0, 2.0, 0.0, 3.0, 30.0);
    let corridor = vec![
        quad([[x0, y0, z1], [x0, y0, 0.0], [x0, y1, 0.0], [x0, y1, z1]], [1.0, 0.0, 0.0], 2.5, wall_k),
        quad([[x1, y0, 0.0], [x1, y0, z1], [x1, y1, z1], [x1, y1, 0.0]], [-1.0, 0.0, 0.0], 2.5, wall_k),
        quad([[x0, y0, 0.0], [x1, y0, 0.0], [x1, y0, z1], [x0, y0, z1]], [0.0, 1.0, 0.0], 2.5, wall_k),
        quad([[x0, y1, z1], [x1, y1, z1], [x1, y1, 0.0], [x0, y1, 0.0]], [0.0, -1.0, 0.0], 2.5, wall_k),
        quad([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, -1.0], 2.5, wall_k),
    ];
    let candles = BillboardBatch { crack: None, texture: candle, size: [0.4, 0.6], bases: vec![[1.4, 0.0, 9.0]] };
    r.load_scene(&g, &SceneData { meshes: corridor, billboards: vec![candles] }).unwrap();
    r.set_inside(Some([0.0; 3]));
    cam.eye = [0.0, 1.6, 1.0];
    cam.pitch = 0.0;
    let lamps = [dungeon_light([0.0; 3], 60, -100, 600, 130.0), dungeon_light([0.0; 3], -60, -100, 1100, 130.0)];
    let torch = player_torch_light([0.0, 0.0, 1.0], 0.0, 4.0, TORCH_OFFSET, [DUNGEON_LIGHT_INTENSITY; 3]);
    let lit = dungeon_lighting(DUNGEON_AMBIENT, &lamps, cam.eye, &[torch.unwrap()]);
    save(&dir, "dungeon", &tag, &r.render_to_rgba(&g, W, H, &cam, &lit));

    // 3. Ghosts (TEXTURE.273, spectral) in the corridor: one opaque-cut for comparison, two blended.
    let ghost = TexKey::new(273, 0, 0);
    {
        let name = "TEXTURE.273";
        let bytes = read(&arena2, name);
        let t = TextureFile::load(&bytes, name, Some(pal.clone())).unwrap();
        let mut spec = t.bitmap(0, 0).unwrap().unwrap();
        baseimage::set_spectral(&mut spec);
        let albedo =
            baseimage::get_color32(&spec, &t.palette, Some(0), 0, Some(SPECTRAL_EYES_PATCHED), SPECTRAL_ALPHA).unwrap();
        let em = baseimage::get_spectral_emission_colors32(
            &spec,
            &albedo,
            0,
            SPECTRAL_EYES_PATCHED,
            [255, 0, 0],
            [0, 0, 0, 255],
        )
        .unwrap();
        r.add_texture(&g, ghost, albedo.width as u32, albedo.height as u32, &albedo.colors, Some(&em.colors));
    }
    let g_batch =
        |x: f32, z: f32| BillboardBatch { crack: None, texture: ghost, size: [1.2, 1.8], bases: vec![[x, 0.0, z]] };
    r.load_passes(
        &g,
        &ScenePasses {
            blended: vec![
                BlendedBatch { batch: g_batch(-0.9, 5.0), blend: FlatBlend::Spectral },
                BlendedBatch { batch: g_batch(0.9, 7.0), blend: FlatBlend::Spectral },
            ],
            water: vec![],
        },
    )
    .unwrap();
    save(&dir, "ghost", &tag, &r.render_to_rgba(&g, W, H, &cam, &lit));

    // 4. The classic sky: a temperate (sky base 16) summer day at 09:00 and the clear night with stars.
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let (gw, gh, gpx) = texture(&arena2, &pal, 302, 2, 0);
    r.add_texture(&g, ground, gw, gh, &gpx, None);
    r.load_scene(&g, &SceneData { meshes: vec![floor], billboards: vec![] }).unwrap();
    let index = sky_index(16, 0, 2);
    let name = SkyFile::index_to_file_name(index);
    let bytes = read(&arena2, &name);
    let sky = SkyFile::load(&bytes, &name).unwrap();
    let frame = sky::sky_frame_for_time(9 * 60, 0).unwrap();
    r.set_sky(&g, &SkyPanorama::day(&sky, frame).unwrap());
    cam.eye = [0.0, 1.7, 0.0];
    cam.pitch = 0.35;
    cam.yaw = 1.2;
    save(&dir, "sky-day", &tag, &r.render_to_rgba(&g, W, H, &cam, &Lighting::default()));
    let nite = night_sky_image_name(index);
    let img = ImgFile::load(&read(&arena2, &nite), &nite, None).unwrap();
    let ipal = DfPalette::from_file(&read(&arena2, img.palette_name()), img.palette_name()).unwrap();
    let mut bmp = img.bitmap(0, 0).unwrap().clone();
    apply_night_stars(&mut bmp.data, &mut NetRandom::new(0));
    let c = baseimage::get_color32(&bmp, &ipal, None, 0, None, 255).unwrap();
    r.set_sky(&g, &SkyPanorama::night(c.width as u32, c.height as u32, &c.colors));
    let night = Lighting { ambient: [0.15, 0.15, 0.2], ..Lighting::default() };
    save(&dir, "sky-night", &tag, &r.render_to_rgba(&g, W, H, &cam, &night));

    // 5. Water: a 16 x 16 tile pond in temperate grass (TEXTURE.302 record 2), its bed 1.5 m under the sheet, its body
    // the water record's (302/0) mean; a puddle-record ring of tiles round it whose art cuts the water.
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    let grass = TexKey::new(302, 2, 0);
    r.add_texture(&g, grass, gw, gh, &gpx, None);
    let (_, _, wpx) = texture(&arena2, &pal, 302, 0, 0);
    let n = (wpx.len() / 4) as f32;
    let body = [0, 1, 2].map(|c| wpx.iter().skip(c).step_by(4).map(|&v| v as f32).sum::<f32>() / n / 255.0);
    let (dim, t) = (16u32, 6.4f32);
    let side = dim as f32 * t;
    let bed =
        quad([[0.0, -1.5, 0.0], [side, -1.5, 0.0], [side, -1.5, side], [0.0, -1.5, side]], [0.0, 1.0, 0.0], 6.4, grass);
    let bank = |a: [f32; 2], b: [f32; 2]| {
        quad([[a[0], 0.0, a[1]], [b[0], 0.0, a[1]], [b[0], 0.0, b[1]], [a[0], 0.0, b[1]]], [0.0, 1.0, 0.0], 6.4, grass)
    };
    // The ground round the pond, level with the sheet.
    let banks = vec![
        bank([-200.0, -200.0], [300.0, 0.0]),
        bank([-200.0, side], [300.0, 300.0]),
        bank([-200.0, 0.0], [0.0, side]),
        bank([side, 0.0], [300.0, side]),
    ];
    let mut meshes = vec![bed];
    meshes.extend(banks);
    r.load_scene(&g, &SceneData { meshes, billboards: vec![] }).unwrap();
    let g1 = dim + 1;
    let mut positions = Vec::new();
    for z in 0..g1 {
        for x in 0..g1 {
            positions.extend_from_slice(&[x as f32 * t, 0.0, z as f32 * t]);
        }
    }
    let mut indices = Vec::new();
    for z in 0..dim {
        for x in 0..dim {
            let i0 = z * g1 + x;
            indices.extend_from_slice(&[i0, i0 + g1, i0 + g1 + 1, i0, i0 + g1 + 1, i0 + 1]);
        }
    }
    // Water, and a near row of a puddle record (8) whose art cuts it.
    let mut tilemap = vec![0u8; (dim * dim) as usize];
    for z in 0..dim {
        for x in 0..dim {
            tilemap[(z * dim + x) as usize] = if z == 0 { 8 << 2 } else { 0 };
        }
    }
    let mut corners = vec![0u8; 256];
    corners[0] = 0xf;
    corners[8 << 2] = 0xf;
    let (pw, _, ppx) = texture(&arena2, &pal, 302, 8, 0);
    let puddle =
        PuddleMask { record: 8, size: pw, alpha: ppx.chunks(4).map(|c| if c[2] > c[1] { 255 } else { 0 }).collect() };
    let sheet = WaterSheet {
        depths: vec![1.5; (g1 * g1) as usize],
        positions,
        indices,
        model: IDENTITY,
        tile_size: t,
        tile_dim: dim,
        tilemap,
        corners,
        body_color: body,
        puddles: vec![puddle],
        open: false,
    };
    r.load_passes(&g, &ScenePasses { blended: vec![], water: vec![sheet] }).unwrap();
    r.set_water_frame(&g, &WaterFrame { seconds: 4.0, wind_strength: 0.6, ..WaterFrame::default() });
    cam.eye = [side / 2.0, 5.0, -6.0];
    cam.yaw = 0.0;
    cam.pitch = -0.35;
    let day = Lighting {
        light_dir: [0.4, 0.8, 0.45],
        sun_scale: 1.0,
        sun_color: [1.0, 0.95, 0.85],
        ambient: [0.45, 0.47, 0.5],
        flat_tint: [0.45, 0.47, 0.5],
        ..Lighting::default()
    };
    save(&dir, "water", &tag, &r.render_to_rgba(&g, W, H, &cam, &day));
}
