//! Renders one frame of a dungeon, a lair or an interior offscreen, for proof shots (needs ARENA2 and a GPU or
//! lavapipe):
//!   snap dungeon "Region/Location" [online] OUT.png
//!   snap lair PX,PY,KIND,CLIMATE OUT.png
//!   snap interior BLOCK.RMB RECORD OUT.png
//!   snap place PX,PY OUT.png (a town on its world pixel, past the Bay off the places bake)
//! and optionally `--pose x,y,z,yaw,pitch` (metres, degrees) in place of the start, `--bright` for an unlit overview.
use dfo_render::{Camera, Gpu, Lighting, PointLight, Renderer, SkyPanorama};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let pose = args.iter().position(|a| a == "--pose").map(|i| {
        let p = args.remove(i + 1);
        args.remove(i);
        p.split(',').map(|v| v.trim().parse::<f32>().unwrap()).collect::<Vec<f32>>()
    });
    let bright = args.iter().position(|a| a == "--bright").map(|i| args.remove(i)).is_some();
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2")?;
    let out = args.last().ok_or("no output path")?.clone();
    let built = match args[0].as_str() {
        "dungeon" => {
            let (r, l) = args[1].split_once('/').ok_or("Region/Location")?;
            dfo_scene::load_dungeon(&arena2, r, l, args.get(2).is_some_and(|a| a == "online"))?
        }
        "lair" => {
            let v: Vec<i32> = args[1].split(',').map(|v| v.parse().unwrap()).collect();
            dfo_scene::build::load_lair(&arena2, v[0], v[1], v[2] as u32, v[3])?
        }
        "interior" => dfo_scene::load_interior(&arena2, &args[1], args[2].parse()?)?,
        "place" => {
            let v: Vec<i32> = args[1].split(',').map(|v| v.parse().unwrap()).collect();
            let bake = dfo_scene::places::PlacesBake::load_default()?;
            dfo_scene::load_place(&arena2, &bake, v[0], v[1])?.ok_or("no town stands there")?
        }
        _ => return Err("dungeon | lair | interior | place".into()),
    };
    let (eye, yaw, pitch) = match pose {
        Some(p) => ([p[0], p[1], p[2]], p[3].to_radians(), p[4].to_radians()),
        None => (built.eye, built.yaw, built.pitch),
    };
    // The 16 lights nearest the eye, as the JS hands the nearest to setPointLights; flats lit by the ambient.
    let mut lights = built.lights.clone();
    let d2 = |p: &[f64; 3]| (0..3).map(|i| (p[i] - eye[i] as f64).powi(2)).sum::<f64>();
    lights.sort_by(|a, b| d2(&a.pos).total_cmp(&d2(&b.pos)));
    let lighting = Lighting {
        ambient: built.ambient,
        points: lights
            .iter()
            .take(16)
            .map(|l| PointLight { pos: l.pos.map(|v| v as f32), range: l.range as f32, color: l.color })
            .collect(),
        flat_tint: built.ambient,
        ..Lighting::default()
    };
    let lighting = if bright { Lighting::default() } else { lighting };
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    // Indoors clears to black: no sky in the gaps; a town clears to a plain day sky.
    let sky = if built.place == dfo_scene::Place::Exterior { [0.62, 0.72, 0.86] } else { [0.0; 3] };
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });
    for t in &built.textures {
        renderer.add_texture(&gpu, t.key, t.width, t.height, &t.rgba, None);
    }
    renderer.load_scene(&gpu, &built.scene)?;
    let (w, h) = (960, 540);
    let cam = Camera { eye, yaw, pitch, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &lighting);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out}: eye {eye:?}, {} meshes, {} lights", built.scene.meshes.len(), built.lights.len());
    Ok(())
}
