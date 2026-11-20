//! Renders a piece of the Shattered Hour offscreen with its painted pictures, for proof shots (a GPU or lavapipe;
//! no ARENA2):
//!   sd_snap hall|steps|rift|remnant|islands OUT.png [DISTANCE]
//! The camera frames the meshes' bounds from the south, a little above, DISTANCE (1.1 by default) times the bounds' size away. A draw whose record has no painting in
//! Rust is drawn in a magenta checker and listed.
use std::collections::HashMap;

use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey, IDENTITY};
use dfo_scene::mesh::ModelMesh;

type Mat4 = [f32; 16];
use dfo_scene::sd::pixel_kit::Img;
use dfo_scene::sd::{hall, hall_art, hang_art, island, realm_art, remnant, remnant_art, rift, rift_art, steps};
use dfo_scene::sd::{realm_to_dungeon, steps_art, steps_law, SD_REALM_ARCHIVE};

fn at([x, y, z]: [f64; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[12..15].copy_from_slice(&[x as f32, y as f32, z as f32]);
    m
}

fn scene(name: &str) -> Result<Vec<(ModelMesh, Mat4)>, String> {
    Ok(match name {
        "hall" => vec![(hall::build_hall_model(), IDENTITY)],
        "steps" => {
            // The checkpoints are built in the dungeon's frame, so the steps go there too.
            let c = steps_law::sd_course();
            let mut out: Vec<_> = c
                .steps
                .iter()
                .map(|s| (steps::build_step_model(s.kind), at(realm_to_dungeon(s.x, s.y, s.z))))
                .collect();
            out.push((steps::build_checks_model(&c), IDENTITY));
            out
        }
        "rift" => vec![(rift::build_rift_static(6.0, None), IDENTITY), (rift::build_rift_gear(6.0), IDENTITY)],
        "remnant" => vec![(remnant::build_remnant_model(remnant_art::Metal::Gold, None), IDENTITY)],
        "islands" => vec![(island::build_far_islands_model(), IDENTITY)],
        _ => return Err(format!("unknown scene {name}")),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().ok_or("no scene")?;
    let out = args.get(1).ok_or("no output path")?;
    let dist: f32 = args.get(2).map_or(Ok(1.1), |d| d.parse())?;
    let parts = scene(name)?;

    // Every painting the realm's archive holds, by record (the lists' own order; a later list wins a clash).
    let mut art: HashMap<u32, (Img, Img)> = HashMap::new();
    art.extend(realm_art::realm_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));
    art.extend(hall_art::hall_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));
    art.extend(hang_art::hang_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));
    art.extend(steps_art::steps_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));
    art.extend(rift_art::sd_rift_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));
    art.extend(remnant_art::remnant_art().into_iter().map(|(r, a)| (r, (a.albedo, a.emission))));

    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let sky = [0.05, 0.04, 0.03];
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });

    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    let mut missing: Vec<(u32, u32)> = Vec::new();
    let mut meshes = Vec::new();
    for (m, model) in parts {
        for p in m.positions.chunks_exact(3) {
            for k in 0..3 {
                let v = p[k] + model[12 + k];
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        for d in &m.draws {
            let key = TexKey::new(d.archive as u16, d.record as u16, 0);
            if renderer.has_texture(key) {
                continue;
            }
            match art.get(&d.record).filter(|_| d.archive == SD_REALM_ARCHIVE) {
                Some((a, e)) => {
                    let lit = e.colors.chunks_exact(4).any(|px| px[..3] != [0, 0, 0]);
                    renderer.add_texture(
                        &gpu,
                        key,
                        a.width as u32,
                        a.height as u32,
                        &a.colors,
                        lit.then_some(&e.colors[..]),
                    );
                }
                None => {
                    missing.push((d.archive, d.record));
                    let (p, q) = ([255, 0, 255, 255], [60, 0, 60, 255]);
                    renderer.add_texture(&gpu, key, 2, 2, &[p, q, q, p].concat(), None);
                }
            }
        }
        let draws = m
            .draws
            .iter()
            .map(|d| MeshDraw {
                first_index: d.start_index,
                index_count: d.index_count,
                texture: TexKey::new(d.archive as u16, d.record as u16, 0),
            })
            .collect();
        meshes.push(MeshData {
            positions: m.positions,
            normals: m.normals,
            uvs: m.uvs,
            indices: m.indices,
            draws,
            model,
        });
    }
    renderer.load_scene(&gpu, &SceneData { meshes, billboards: vec![] })?;

    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
    let r = (0..3).map(|k| hi[k] - lo[k]).fold(0f32, f32::max).max(1.0);
    let eye = [c[0], c[1] + r * 0.45 * dist / 1.1, c[2] - r * dist];
    let (w, h) = (960, 540);
    let cam = Camera { eye, yaw: 0.0, pitch: -(0.45f32 / 1.1).atan(), ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    missing.sort();
    missing.dedup();
    println!("wrote {out}: {name}, bounds {lo:?}..{hi:?}, unpainted (archive, record): {missing:?}");
    Ok(())
}
