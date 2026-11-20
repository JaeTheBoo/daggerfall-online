//! Renders the ships' bench-built parts offscreen, for proof shots (needs a GPU or lavapipe; no ARENA2):
//!   ships parts OUT.png   the galleon's and the carrack's parts in a row, each in its own frame
//!   ships rig OUT.png     the galleon's still rig (yards, gaff, standing rigging) in her frame
//! The pictures are flat colours from src/world/ships/galleonArt.js's palette with a dark seam at each tile's edge, not the painted
//! pictures (src/world/ships/galleonArt.js is not ported).
use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey};
use dfo_scene::ships::bench::Geometry;
use dfo_scene::ships::{carrack, galleon, rig};

fn mesh(g: &Option<Geometry>, at: [f32; 3]) -> Option<MeshData> {
    let m = &g.as_ref()?.model;
    let draws = m
        .sub_meshes
        .iter()
        .map(|s| MeshDraw {
            first_index: s.start_index,
            index_count: s.primitive_count * 3,
            texture: TexKey::new(s.tex[0] as u16, s.tex[1] as u16, 0),
        })
        .collect();
    let mut model = dfo_render::IDENTITY;
    model[12..15].copy_from_slice(&at);
    Some(MeshData {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
        draws,
        model,
    })
}

/// src/world/ships/galleonArt.js C: each record's main colour.
fn colour(rec: u32) -> [u8; 3] {
    match rec {
        3 => [148, 120, 86],  // deck: pine
        4 => [104, 72, 44],   // trim: oak
        7 => [128, 94, 58],   // spar
        8 => [44, 44, 48],    // iron
        10 => [152, 122, 78], // rope
        11 => [196, 152, 62], // gilt
        12 => [96, 76, 54],   // grate: pine dark
        13 => [118, 34, 27],  // lid: oxblood
        14 => [132, 96, 60],  // door: oak lit
        _ => [255, 0, 255],
    }
}

fn picture(rec: u32) -> Vec<u8> {
    let c = colour(rec);
    let mut px = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16 {
        for x in 0..16 {
            let k = if x == 0 || y == 0 { 0.55 } else { 1.0 };
            px.extend(c.map(|v| (v as f32 * k) as u8));
            px.push(255);
        }
    }
    px
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.get(1).ok_or("ships parts|rig OUT.png")?.clone();
    let mut scene = SceneData::default();
    let (eye, yaw, pitch);
    match args[0].as_str() {
        "parts" => {
            let mut parts: Vec<Option<Geometry>> = vec![
                galleon::gun_geometry(),
                galleon::chaser_geometry(galleon::GUN_CHASER_Y - galleon::measured::MAIN_DECK_Y),
                galleon::wheel_geometry(galleon::HELM_WHEEL_R),
                galleon::hatch_cover_geometry([1.071, 0.08, 1.4], 0.0),
                galleon::door_leaf_geometry(1.5, 2.5, galleon::DOOR_THICK),
                galleon::lid_geometry(1.0, &galleon::LID_FIT[4]).geometry,
                galleon::stove_flue_geometry([0.0; 3], 1.3),
            ];
            // each part stood on its row's place by its box's middle
            let framed: Vec<Option<Geometry>> = vec![
                galleon::helm_pedestal_geometry(),
                galleon::companion_default(galleon::measured::HATCH_AFT[1], -1.0).geometry,
                galleon::rope_ladder_geometry(1.0),
                carrack::platform_geometry(1.0, 0.0),
                carrack::rope_ladder_geometry(1.0),
            ];
            let mut x = 0.0f32;
            for g in parts.drain(..).chain(framed) {
                let c = g.as_ref().map(|g| g.center).unwrap_or_default();
                let at = [x - c[0] as f32, -(c[1] as f32) + 1.2, -(c[2] as f32)];
                if let Some(m) = mesh(&g, at) {
                    scene.meshes.push(m);
                }
                x += 3.4;
            }
            eye = [x / 2.0 - 1.7, 8.0, -15.0];
            yaw = 0.0f32;
            pitch = -0.38f32;
        }
        "rig" => {
            let st = rig::standing_rigging_geometry();
            for g in [&st.main_shrouds, &st.fore_shrouds, &st.stays, &st.backstays, &st.flagstaff] {
                scene.meshes.extend(mesh(g, [0.0; 3]));
            }
            for s in &rig::SQUARE_SAILS {
                let z = if s.mast == rig::Mast::Fore { rig::masts::FORE_Z } else { rig::masts::MAIN_Z };
                scene.meshes.extend(mesh(&rig::square_yard(s), [0.0, s.yard_y as f32, z as f32]));
            }
            let g = rig::MAIN_GAFF;
            let at = [0.0, g.boom_y as f32, rig::masts::MAIN_Z as f32];
            scene.meshes.extend(mesh(&rig::gaff_spars_geometry(&g, rig::masts::MAIN_R), at));
            eye = [-17.0, 15.0, -10.0];
            yaw = 50f32.to_radians();
            pitch = -0.3;
        }
        _ => return Err("parts | rig".into()),
    }
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let sky = [0.62, 0.72, 0.86];
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });
    for archive in [galleon::GALLEON_ARCHIVE, carrack::CARRACK_ARCHIVE] {
        for rec in [3, 4, 7, 8, 10, 11, 12, 13, 14] {
            renderer.add_texture(&gpu, TexKey::new(archive as u16, rec as u16, 0), 16, 16, &picture(rec), None);
        }
    }
    renderer.load_scene(&gpu, &scene)?;
    let (w, h) = (1600, 600);
    let cam = Camera { eye, yaw, pitch, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out}: {} meshes", scene.meshes.len());
    Ok(())
}
