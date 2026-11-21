//! Renders an Elite Gates model offscreen, for proof shots (a GPU or lavapipe; no ARENA2):
//!   elite_snap BAND OUT.png [--wreck | --isle] [--pose x,y,z,yaw,pitch]
//! (the Spire's underside by default; `--isle` Grath's isle, 9 m in radius).
//! The band's pictures are not painted in Rust yet, so each record wears a plain checker of its own colour.
use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey, IDENTITY};
use dfo_scene::elite::underside::{self, FALL_DRESS, WRECK_DRESS};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let pose = args.iter().position(|a| a == "--pose").map(|i| {
        let p = args.remove(i + 1);
        args.remove(i);
        p.split(',').map(|v| v.trim().parse::<f32>().unwrap()).collect::<Vec<f32>>()
    });
    let wreck = args.iter().position(|a| a == "--wreck").map(|i| args.remove(i)).is_some();
    let isle = args.iter().position(|a| a == "--isle").map(|i| args.remove(i)).is_some();
    let band: i32 = args.first().ok_or("no band")?.parse()?;
    let out = args.get(1).ok_or("no output path")?.clone();
    let m = if isle {
        dfo_scene::elite::platform::isle_model(band, 9.0, 2.4, false)
    } else {
        underside::model(band, if wreck { WRECK_DRESS } else { FALL_DRESS })
    };
    let key = |rec: u32, archive: u32| TexKey::new(archive as u16, rec as u16, 0);
    let mesh = MeshData {
        positions: m.positions,
        normals: m.normals,
        uvs: m.uvs,
        indices: m.indices,
        draws: m
            .draws
            .iter()
            .map(|d| MeshDraw {
                first_index: d.start_index,
                index_count: d.index_count,
                texture: key(d.record, d.archive),
            })
            .collect(),
        model: IDENTITY,
    };
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let sky = [0.18, 0.12, 0.22];
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });
    let colours = [[150, 140, 120], [190, 150, 60], [120, 90, 70], [170, 170, 180], [90, 110, 140]];
    for (i, d) in m.draws.iter().enumerate() {
        let [r, g, b] = colours[i % colours.len()];
        let dark = [r / 2, g / 2, b / 2];
        let checker: Vec<u8> =
            [[r, g, b], dark, dark, [r, g, b]].iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect();
        renderer.add_texture(&gpu, key(d.record, d.archive), 2, 2, &checker, None);
    }
    renderer.load_scene(&gpu, &SceneData { meshes: vec![mesh], billboards: vec![] })?;
    let (eye, yaw, pitch) = match pose {
        Some(p) => ([p[0], p[1], p[2]], p[3].to_radians(), p[4].to_radians()),
        None => ([0.0, -32.0, -120.0], 0.0, 0.12),
    };
    let (w, h) = (960, 540);
    let cam = Camera { eye, yaw, pitch, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out}: band {band}, {} triangles", m.draws.iter().map(|d| d.index_count / 3).sum::<u32>());
    Ok(())
}
