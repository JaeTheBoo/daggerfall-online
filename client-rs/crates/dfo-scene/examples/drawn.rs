//! Proof shots of the round-2 drawing (no ARENA2):
//!   drawn places OUT.png     offscreen render (needs a GPU or lavapipe): the lighthouse, the shipyard, a quay, the
//!                            broker's cage, the rite circle, a stone and a timber bridge and a Deadlands shard
//!   drawn pictures OUT.png   a contact sheet of the pictures made in code: the port's, the stand-in sprites, LeFay's
//! The port's and LeFay's pictures are their own; every other record is a flat colour with a dark seam (the classic
//! pictures are the player's ARENA2's).
use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey};
use dfo_scene::bridge::{build_bridge_mesh, Bridge, Crossing};
use dfo_scene::gate::{cage, deadlands, rite};
use dfo_scene::lefay::{lefay_art, LEFAY_PLAQUE};
use dfo_scene::makers::meshkit::Model;
use dfo_scene::makers::paint::Picture;
use dfo_scene::makers::townwall::model_of;
use dfo_scene::port::art::port_art;
use dfo_scene::port::quay::{build_quay_model, Cargo, Crane, QuayPlan, Rect};
use dfo_scene::port::{lighthouse, shipyard, PORT_ARCHIVE};
use dfo_scene::townstand::sprites::{stand_in_sprite, STAND_IN_SPRITE_NAMES};
use std::collections::BTreeMap;

fn mesh(m: &Model, at: [f32; 3]) -> MeshData {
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
    MeshData {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
        draws,
        model,
    }
}

/// A flat colour for a record no picture is made for, a dark seam at its tile's edge.
fn flat(tex: [u32; 2]) -> Picture {
    let h = tex[0].wrapping_mul(2654435761) ^ tex[1].wrapping_mul(40503);
    let c = [90 + (h & 0x7f) as u8, 80 + ((h >> 8) & 0x7f) as u8, 70 + ((h >> 16) & 0x7f) as u8];
    let mut rgba = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16 {
        for x in 0..16 {
            let k = if x == 0 || y == 0 { 0.55 } else { 1.0 };
            rgba.extend(c.map(|v| (v as f32 * k) as u8));
            rgba.push(255);
        }
    }
    Picture { width: 16, height: 16, rgba }
}

/// A small quay plan: its deck, a jetty, piles, bollards, lanterns, cargo, the dress and a crane.
fn quay_plan() -> QuayPlan {
    let piles =
        (0..8).flat_map(|k| [[0.2, -14.0 + k as f64 * 4.0, -5.0], [4.3, -14.0 + k as f64 * 4.0, -5.0]]).collect();
    QuayPlan {
        deck: 1.6,
        quay: Rect { x0: 0.0, x1: 4.5, z0: -15.0, z1: 15.0 },
        jetty: Some(Rect { x0: 4.5, x1: 14.0, z0: -1.5, z1: 1.5 }),
        ramp: None,
        piles,
        bollards: vec![[0.45, -10.0], [0.45, 0.0], [0.45, 10.0]],
        lanterns: vec![[4.1, -14.4], [4.1, 14.4]],
        cargo: vec![
            Cargo { kind: "crate".into(), x: 3.0, z: 6.0, s: 1.0, stack: 2 },
            Cargo { kind: "barrel".into(), x: 3.2, z: -6.0, s: 0.35, stack: 0 },
        ],
        braces: vec![],
        fenders: (0..6).map(|k| [-12.5 + k as f64 * 5.0, -0.9]).collect(),
        ladders: vec![[-4.0, -1.8]],
        cleats: vec![[0.35, -5.0], [0.35, 5.0]],
        coils: vec![[1.1, -9.0, 0.3]],
        crane: Some(Crane { x: 3.75, z: -13.0, dir: 1.0, up: 5.4, jib: 3.2, hook: 2.9 }),
        jetty_lanterns: vec![],
    }
}

fn places(scene: &mut SceneData) -> [f32; 3] {
    let mut put = |m: &Model, at: [f32; 3]| scene.meshes.push(mesh(m, at));
    put(&model_of(&lighthouse::build_lighthouse_model().mesh), [0.0, 0.0, 0.0]);
    put(&model_of(&lighthouse::build_lighthouse_fire().mesh), [0.0, 0.0, 0.0]);
    put(&model_of(&shipyard::build_shipyard_model().mesh), [26.0, 0.0, 0.0]);
    put(&build_quay_model(&quay_plan()).model, [46.0, 0.0, 0.0]);
    put(&cage::build_cage_model(cage::CAGE_FOOT), [-12.0, 0.0, -4.0]);
    put(&cage::build_cage_door(cage::CAGE_SILL), [-12.0 - 0.45, 0.0, -2.9]);
    put(&rite::build_rite_model(0.0, &|x, z| 0.02 * x + 0.01 * z, true, true), [-30.0, 0.0, 6.0]);
    let road =
        Bridge::new(Crossing { road: true, x: 0.5, y: 0.5, ux: 1.0, uy: 0.0, sin: 1.0, width: 30.0, level: 0.0 });
    let track =
        Bridge::new(Crossing { road: false, x: 0.5, y: 0.5, ux: 1.0, uy: 0.0, sin: 1.0, width: 14.0, level: 0.0 });
    // the pixel's frame puts the line's middle at (409.6, 409.6): moved back to the row
    put(&build_bridge_mesh(&road, 0.0, 0.0).0, [-409.6 + 20.0, 0.0, -409.6 + 40.0]);
    put(&build_bridge_mesh(&track, 0.0, 0.0).0, [-409.6 + 20.0, 0.0, -409.6 + 62.0]);
    let mut shard = deadlands::build_shard_model();
    shard.positions.iter_mut().for_each(|v| *v *= 3.0);
    put(&shard, [-22.0, 9.0, 30.0]);
    [8.0, 34.0, -58.0]
}

fn shoot(out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = SceneData::default();
    let eye = places(&mut scene);
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    let sky = [0.62, 0.72, 0.86];
    let rgba = sky.iter().map(|c| (c * 255.0) as u8).chain([255]).collect();
    renderer.set_sky(&gpu, &SkyPanorama { width: 1, height: 1, rgba, clear_color: sky, fill_color: sky });
    let own: BTreeMap<[u32; 2], Picture> = port_art()
        .into_iter()
        .map(|(r, p)| ([PORT_ARCHIVE, r], p))
        .chain(
            lefay_art(LEFAY_PLAQUE, &["JULIAN LEFAY"])
                .into_iter()
                .map(|(r, p)| ([dfo_scene::lefay::LEFAY_ARCHIVE, r], p)),
        )
        .collect();
    let keys: std::collections::BTreeSet<[u32; 2]> = scene
        .meshes
        .iter()
        .flat_map(|m| m.draws.iter().map(|d| [d.texture.archive as u32, d.texture.record as u32]))
        .collect();
    for k in keys {
        let p = own.get(&k).cloned().unwrap_or_else(|| flat(k));
        renderer.add_texture(&gpu, TexKey::new(k[0] as u16, k[1] as u16, 0), p.width, p.height, &p.rgba, None);
    }
    renderer.load_scene(&gpu, &scene)?;
    let (w, h) = (1600, 800);
    let cam = Camera { eye, yaw: 0.0, pitch: -0.42, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    write_png(out, w, h, &rgba)?;
    println!("wrote {out}: {} meshes", scene.meshes.len());
    Ok(())
}

/// The pictures in rows of eight, each scaled to fit a 136 px cell.
fn sheet(out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut pics: Vec<Picture> = port_art().into_iter().map(|(_, p)| p).collect();
    pics.extend(STAND_IN_SPRITE_NAMES.iter().filter_map(|n| stand_in_sprite(n)));
    pics.extend(
        lefay_art(LEFAY_PLAQUE, &["JULIAN LEFAY", "1965 - 2025", "FATHER OF", "THE ELDER SCROLLS"])
            .into_iter()
            .map(|(_, p)| p),
    );
    let (cell, cols) = (136u32, 8u32);
    let rows = (pics.len() as u32).div_ceil(cols);
    let (w, h) = (cell * cols, cell * rows);
    let mut rgba = vec![40u8; (w * h * 4) as usize];
    for (i, p) in pics.iter().enumerate() {
        let (cx, cy) = ((i as u32 % cols) * cell, (i as u32 / cols) * cell);
        // nearest-texel scaling, up or down, to fit the cell
        let f = (cell - 8) as f32 / p.width.max(p.height) as f32;
        let (dw, dh) = ((p.width as f32 * f) as u32, (p.height as f32 * f) as u32);
        for y in 0..dh {
            for x in 0..dw {
                let (sx, sy) = (((x as f32 / f) as u32).min(p.width - 1), ((y as f32 / f) as u32).min(p.height - 1));
                let s = ((sy * p.width + sx) * 4) as usize;
                if p.rgba[s + 3] == 0 {
                    continue;
                }
                let d = (((cy + 4 + y) * w + cx + 4 + x) * 4) as usize;
                rgba[d..d + 4].copy_from_slice(&p.rgba[s..s + 4]);
            }
        }
    }
    write_png(out, w, h, &rgba)?;
    println!("wrote {out}: {} pictures", pics.len());
    Ok(())
}

fn write_png(out: &str, w: u32, h: u32, rgba: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.get(1).ok_or("drawn places|pictures OUT.png")?;
    match args[0].as_str() {
        "places" => shoot(out),
        "pictures" => sheet(out),
        _ => Err("places | pictures".into()),
    }
}
