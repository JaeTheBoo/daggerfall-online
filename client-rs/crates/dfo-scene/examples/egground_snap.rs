//! Renders one hall's ground (dfo_scene::elite::ground and room) offscreen, for proof shots (a GPU or lavapipe):
//!   egground_snap HALL OUT.png [--pose x,y,z,yaw,pitch]
//! HALL indexes the halls of conformance/fixtures/assets/egground.json (the law's specs: `node conformance/run-all.mjs`).
//! The band's pictures are not painted in Rust yet, so each record wears a plain checker of its own colour.
use dfo_render::{Camera, Gpu, Lighting, MeshData, MeshDraw, Renderer, SceneData, SkyPanorama, TexKey, IDENTITY};
use dfo_scene::elite::ground::{self, Cut, Deco, Disc, HallSpec, Passage, Vignette, EG_DOOR};
use dfo_scene::elite::kit::{bounds, MeshKit};
use dfo_scene::elite::room::{room_model_into, Room, RoomRecs};
use serde_json::Value;

fn de<T: serde::de::DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).expect("fixture field")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let pose = args.iter().position(|a| a == "--pose").map(|i| {
        let p = args.remove(i + 1);
        args.remove(i);
        p.split(',').map(|v| v.trim().parse::<f32>().unwrap()).collect::<Vec<f32>>()
    });
    let idx: usize = args.first().ok_or("no hall")?.parse()?;
    let out = args.get(1).ok_or("no output path")?.clone();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/egground.json");
    let fx: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let hall = &fx[idx];
    let spec: HallSpec = de(&hall["spec"]);
    let band = hall["band"].as_i64().unwrap() as i32;
    let mut kit = MeshKit::new();
    for it in hall["items"].as_array().unwrap() {
        let mut piece = |b: &mut dyn FnMut(&mut MeshKit)| b(&mut kit);
        match it["k"].as_str().unwrap() {
            "floor" => {
                let rec = it["rec"].as_u64().unwrap() as u32;
                ground::eg_disc_floor(&mut kit, &spec, &de::<Disc>(&it["disc"]), rec, band);
            }
            "door" => ground::eg_doorway(&spec, &de::<Disc>(&it["disc"]), EG_DOOR, band, &mut piece),
            "cave" => {
                let runs: [Vec<[f64; 2]>; 2] = de(&it["runs"]);
                let cuts: [Vec<Cut>; 2] = de(&it["cuts"]);
                let q: Passage = de(&it["cave"]);
                ground::eg_passage(&spec, &q, &runs, &cuts, it["foot"].as_f64().unwrap(), band, &mut piece);
            }
            "deco" => {
                let d: Deco = de(&it["deco"]);
                match d.t.as_str() {
                    "wall" => ground::eg_ring_arcade(&spec, &d, band, &mut piece),
                    "tiers" => ground::eg_tier_benches(&spec, &d, &mut piece),
                    "hall" => ground::eg_long_walls(&spec, &d, band, &mut piece),
                    _ => ground::eg_choke_arch(&spec, &d, &mut piece),
                }
            }
            "rooms" => {
                let rooms: Vec<Room> = de(&it["rooms"]);
                let recs = RoomRecs { floor: 0, root: 2, wall: 56, rail: 1 };
                room_model_into(&mut kit, spec.x0, &rooms, recs, &mut |f, b| b(f));
            }
            _ => ground::eg_vignette(&mut kit, &spec, &de::<Vignette>(&it["vig"])),
        }
    }
    let m = kit.pack(dfo_scene::elite::band_archive(band));
    let (_, c, r) = bounds(&m.positions);
    let key = |rec: u32, archive: u32| TexKey::new(archive as u16, rec as u16, 0);
    let mesh = MeshData {
        positions: m.positions.clone(),
        normals: m.normals.clone(),
        uvs: m.uvs.clone(),
        indices: m.indices.clone(),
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
    let colours = [[150, 140, 120], [190, 150, 60], [120, 90, 70], [170, 170, 180], [90, 110, 140], [160, 80, 60]];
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
        None => ([c[0] as f32, (c[1] + r * 0.35) as f32, (c[2] - r * 1.1) as f32], 0.0, -0.3),
    };
    let (w, h) = (960, 540);
    let cam = Camera { eye, yaw, pitch, ..Camera::new(w as f32 / h as f32) };
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &Lighting::default());
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!(
        "wrote {out}: hall {}, band {band}, {} triangles, centre {c:?} r {r:.1}",
        hall["spec"]["h"],
        m.indices.len() / 3
    );
    Ok(())
}
