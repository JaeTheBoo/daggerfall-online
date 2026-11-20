//! Snapshots of the gate's drawing: `gate OUT.png` the Oblivion gate in its own pictures, `court OUT.png` the
//! Burning Court on a plain night (the court's law as the JS records it, from the conformance fixture), `sheet OUT.png`
//! every picture of the gate and the ketch side by side (albedo over emission). Images go outside the repo.

use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey};
use dfo_scene::gate::arena::{self, CourtLaw, CourtPlan};
use dfo_scene::gate::{art, model};
use dfo_scene::ketch::art::ketch_art;
use dfo_scene::makers::meshkit::Model;
use dfo_scene::makers::paint::Picture;

fn mesh(m: &Model) -> MeshData {
    let draws = m
        .sub_meshes
        .iter()
        .map(|s| MeshDraw {
            first_index: s.start_index,
            index_count: s.primitive_count * 3,
            texture: TexKey::new(s.tex[0] as u16, s.tex[1] as u16, 0),
        })
        .collect();
    MeshData {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
        draws,
        model: dfo_render::IDENTITY,
    }
}

fn write(out: &str, w: u32, h: u32, rgba: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    println!("wrote {out}");
    Ok(())
}

/// Every picture 256 texels wide, albedo over emission, eight across; clear texels shown on grey.
fn sheet(out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut pics: Vec<(Picture, Picture)> = Vec::new();
    for (_, a) in [art::gate_art(), art::arch_art(), art::rite_art(), art::court_art()].into_iter().flatten() {
        pics.push((a.albedo, a.emission));
    }
    for (_, a) in ketch_art() {
        pics.push((a.albedo, a.emission));
    }
    let (cell, across) = (264, 8usize);
    let rows = pics.len().div_ceil(across);
    let (w, h) = (cell * across, (cell * 2) * rows);
    let mut px = vec![60u8; w * h * 4];
    for (i, (a, e)) in pics.iter().enumerate() {
        let (cx, cy) = ((i % across) * cell, (i / across) * cell * 2);
        for (k, p) in [a, e].into_iter().enumerate() {
            let s = 256 / p.width as usize;
            for y in 0..p.height as usize * s {
                for x in 0..p.width as usize * s {
                    let src = ((y / s) * p.width as usize + x / s) * 4;
                    let dst = ((cy + k * cell + y) * w + cx + x) * 4;
                    let al = p.rgba[src + 3] as u32;
                    for c in 0..3 {
                        px[dst + c] = ((p.rgba[src + c] as u32 * al + 60 * (255 - al)) / 255) as u8;
                    }
                    px[dst + 3] = 255;
                }
            }
        }
    }
    write(out, w as u32, h as u32, &px)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.get(1).ok_or("gate gate|court|sheet OUT.png")?.clone();
    if args[0] == "sheet" {
        return sheet(&out);
    }
    let mut scene = SceneData::default();
    let (eye, yaw, pitch);
    match args[0].as_str() {
        "gate" => {
            scene.meshes.push(mesh(&model::build_gate_model().model));
            eye = [-9.0, 6.0, -24.0];
            yaw = 0.35f32;
            pitch = 0.08f32;
        }
        "court" => {
            let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../conformance/fixtures/assets/gate.json");
            let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p)?)?;
            let law: CourtLaw = serde_json::from_value(fx["law"].clone())?;
            let plan: CourtPlan = serde_json::from_value(fx["nights"][2]["plan"].clone())?;
            scene.meshes.push(mesh(&arena::build_court_model(&law, &plan)));
            // every walkway risen: its crossing word long past
            let slab = arena::build_walk_slab_model(&law);
            let xa = vec![0.0; law.walks.len()];
            for s in arena::walk_slabs(&law, &plan) {
                scene.meshes.push(MeshData { model: arena::slab_matrix(&law, &s, &xa, 1e9), ..mesh(&slab) });
            }
            eye = [-20.0, 110.0, -170.0];
            yaw = 0.15f32;
            pitch = -0.55f32;
        }
        _ => return Err("gate | court | sheet".into()),
    }
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let sky = [0.32, 0.08, 0.04];
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });
    for (rec, a) in art::gate_art() {
        let key = TexKey::new(model::GATE_ARCHIVE as u16, rec as u16, 0);
        renderer.add_texture(&gpu, key, a.albedo.width, a.albedo.height, &a.albedo.rgba, Some(&a.emission.rgba));
    }
    for (rec, a) in art::court_art() {
        let key = TexKey::new(arena::COURT_ARCHIVE as u16, rec as u16, 0);
        renderer.add_texture(&gpu, key, a.albedo.width, a.albedo.height, &a.albedo.rgba, Some(&a.emission.rgba));
    }
    renderer.load_scene(&gpu, &scene)?;
    let (w, h) = (1200, 800);
    let cam = Camera { eye, yaw, pitch, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    write(&out, w, h, &rgba)
}
