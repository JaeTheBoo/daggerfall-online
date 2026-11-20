//! Snapshots of the banner pass and the window glass on real ARENA2 walls:
//! `cargo run -p dfo-render --example banners -- <out-dir> [tag]`. Writes hosts2-banners-<tag>.png (two banners on
//! a town wall in a breeze, by day) and hosts2-glass-{day,night}-<tag>.png (a wall whose window texels wear the
//! window style). The heraldry is painted here (a field, a border, a swallowtail cut), not read from the game.

use dfo_assets::baseimage;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_render::*;
use std::path::{Path, PathBuf};

const W: u32 = 960;
const H: u32 = 540;

fn read(arena2: &Path, name: &str) -> Option<Vec<u8>> {
    let hit = std::fs::read_dir(arena2)
        .ok()?
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
    std::fs::read(hit.path()).ok()
}

fn save(dir: &Path, name: &str, tag: &str, rgba: &[u8]) {
    let p = dir.join(format!("hosts2-{name}-{tag}.png"));
    let f = std::fs::File::create(&p).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
    println!("{}", p.display());
}

/// A wall facing -z at `z`, `w` wide and `h` tall from the ground, its texture repeating every `m` metres.
fn wall(z: f32, w: f32, h: f32, m: f32, tex: TexKey) -> MeshData {
    let (u, v) = (w / m, h / m);
    MeshData {
        positions: vec![-w / 2.0, 0.0, z, w / 2.0, 0.0, z, w / 2.0, h, z, -w / 2.0, h, z],
        normals: [0.0, 0.0, -1.0].repeat(4),
        uvs: vec![0.0, 0.0, u, 0.0, u, v, 0.0, v],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    }
}

/// A heraldry, 64 x 192, rows bottom-up: `field` with a `border` band, a pale stripe down the middle and the foot's
/// swallowtail cut away (alpha 0).
fn heraldry(field: [u8; 3], border: [u8; 3]) -> Vec<u8> {
    let (w, h) = (64i32, 192i32);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h {
        for x in 0..w {
            // The cut: a V up from the foot, 40 px deep at the middle.
            let cut = row < 40 - (x - w / 2).abs() * 40 / (w / 2);
            let edge = x < 6 || x >= w - 6 || row >= h - 6;
            let stripe = (x - w / 2).abs() < 6;
            let c = if edge {
                border
            } else if stripe {
                [235, 225, 200]
            } else {
                field
            };
            out.extend_from_slice(&[c[0], c[1], c[2], if cut { 0 } else { 255 }]);
        }
    }
    out
}

/// The first record of TEXTURE.`archive` with windows (index 0xff texels), its RGBA and window mask.
fn window_record(arena2: &Path, pal: &DfPalette, archive: u32) -> Option<(u32, u32, Vec<u8>, Vec<u8>)> {
    let name = format!("TEXTURE.{archive:03}");
    let bytes = read(arena2, &name)?;
    let t = TextureFile::load(&bytes, &name, Some(pal.clone())).ok()?;
    for record in 0..t.record_count() {
        let Ok(Some(b)) = t.bitmap(record, 0) else { continue };
        // A wall with windows in it, not a pane of glass: a twentieth to a third of its texels.
        let glass = b.data.iter().filter(|&&i| i == 0xff).count();
        if glass * 20 < b.data.len() || glass * 3 > b.data.len() {
            continue;
        }
        let c = baseimage::get_color32(&b, &t.palette, None, 0, None, 255).ok()?;
        let m = baseimage::get_window_colors32(&b, 0xff).ok()?;
        println!("window texels: {name} record {record}");
        return Some((c.width as u32, c.height as u32, c.colors, m.colors));
    }
    None
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("out dir"));
    let tag = args.next().unwrap_or_else(|| "v1".into());
    let arena2 = dfo_assets::arena2_path().expect("ARENA2");
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL").unwrap(), "ART_PAL.COL").unwrap();
    let g = Gpu::headless().unwrap();
    let mut cam = Camera::new(W as f32 / H as f32);
    cam.eye = [0.0, 1.7, 0.0];

    // A town wall with windows: the first temperate building archive that has window texels.
    let (ww, wh, wall_px, mask) =
        (0..512).find_map(|a| window_record(&arena2, &pal, a)).expect("no TEXTURE record with window texels");
    let wall_k = TexKey::new(1, 0, 0);
    let ground_k = TexKey::new(302, 2, 0);
    let ground = {
        let bytes = read(&arena2, "TEXTURE.302").unwrap();
        let t = TextureFile::load(&bytes, "TEXTURE.302", Some(pal.clone())).unwrap();
        baseimage::get_color32(&t.bitmap(2, 0).unwrap().unwrap(), &t.palette, None, 0, None, 255).unwrap()
    };
    let floor = MeshData {
        positions: vec![-40.0, 0.0, -5.0, 40.0, 0.0, -5.0, 40.0, 0.0, 60.0, -40.0, 0.0, 60.0],
        normals: [0.0, 1.0, 0.0].repeat(4),
        uvs: vec![0.0, 0.0, 12.5, 0.0, 12.5, 10.0, 0.0, 10.0],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: ground_k }],
        model: IDENTITY,
    };
    let scene = SceneData { meshes: vec![wall(9.0, 24.0, 8.0, 2.5, wall_k), floor], billboards: vec![] };
    let day = Lighting {
        light_dir: [0.3, 0.8, -0.5],
        sun_scale: 0.6,
        ambient: [0.55, 0.55, 0.6],
        flat_tint: [0.55, 0.55, 0.6],
        ..Lighting::default()
    };

    // 1. Banners: two beside a door, 0.15 m off the wall, hung 3.5 m up, in a breeze.
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    r.add_texture(&g, wall_k, ww, wh, &wall_px, Some(&mask));
    r.add_texture(&g, ground_k, ground.width as u32, ground.height as u32, &ground.colors, None);
    let (red, green) = (TexKey::new(9000, 0, 0), TexKey::new(9000, 1, 0));
    r.add_texture(&g, red, 64, 192, &heraldry([150, 20, 25], [220, 180, 40]), None);
    r.add_texture(&g, green, 64, 192, &heraldry([20, 90, 45], [200, 200, 210]), None);
    r.load_scene(&g, &scene).unwrap();
    r.set_window_texture(wall_k, true);
    r.set_window_emission([89.0 * 0.5 / 255.0, 154.0 * 0.5 / 255.0, 178.0 * 0.5 / 255.0]);
    let hang = |x: f32, texture, phase| Banner {
        texture,
        top: [x, 3.5, 8.85],
        right: [1.0, 0.0, 0.0],
        out: [0.0, 0.0, -1.0],
        phase,
    };
    r.set_banners(&g, &[hang(-1.6, red, 0.0), hang(1.6, green, 1.9)], 3.0, 0.7);
    cam.pitch = 0.08;
    save(&dir, "banners", &tag, &r.render_to_rgba(&g, W, H, &cam, &day));

    // 2. The glass: the same wall, no banners, by day (WindowStyle::Day) and by night (WindowStyle::Night).
    r.set_banners(&g, &[], 0.0, 0.0);
    cam.pitch = 0.15;
    save(&dir, "glass-day", &tag, &r.render_to_rgba(&g, W, H, &cam, &day));
    r.set_window_emission([255.0 * 0.8 / 255.0, 182.0 * 0.8 / 255.0, 56.0 * 0.8 / 255.0]);
    let night = Lighting { ambient: [0.12, 0.12, 0.16], flat_tint: [0.12, 0.12, 0.16], ..Lighting::default() };
    r.set_inside(Some([0.02, 0.02, 0.05]));
    save(&dir, "glass-night", &tag, &r.render_to_rgba(&g, W, H, &cam, &night));
}
