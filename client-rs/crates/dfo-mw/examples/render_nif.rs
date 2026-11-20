//! Renders a Morrowind-format NIF offscreen with dfo-render:
//! `cargo run -p dfo-mw --example render_nif -- <file.nif | archive.bsa:path> <out.png> [anim.kf] [time] [yaw-deg]`.
//! The mesh is flattened, skinned on its own skeleton (posed by the .kf, or its own keys, at `time`), fitted to the
//! frame and lit by a sun. Textures come from the same folder or archive (`textures/<name>.dds`); a batch whose
//! texture is missing is drawn in its material's diffuse colour.
use dfo_mw::anim::extract_tracks;
use dfo_mw::bsa::MwBsaFile;
use dfo_mw::dds::decode_dds;
use dfo_mw::mesh::{flatten_nif, FlattenOpts};
use dfo_mw::nif::parse_nif;
use dfo_mw::skin::{accum_root_ref, build_skeleton, pose_skeleton, skeleton_space_matrices, skin_batch};
use dfo_render::*;
use std::path::{Path, PathBuf};

const W: u32 = 640;
const H: u32 = 640;

/// A file on disk, or `archive.bsa:inner/path`; answers its bytes and where its siblings are looked up.
enum Source {
    Loose(PathBuf),
    Bsa(MwBsaFile),
}

impl Source {
    fn texture(&self, name: &str) -> Option<Vec<u8>> {
        let base = name.rsplit(['\\', '/']).next()?.to_lowercase();
        let dds = match base.rsplit_once('.') {
            Some((stem, _)) => format!("{stem}.dds"),
            None => format!("{base}.dds"),
        };
        match self {
            // A meshes/ folder keeps its textures beside it, as src/assets/mw does.
            Source::Loose(dir) => {
                std::fs::read(dir.join(&dds)).or_else(|_| std::fs::read(dir.join("../textures").join(&dds))).ok()
            }
            Source::Bsa(a) => a.get(&format!("textures/{dds}")).ok().map(<[u8]>::to_vec),
        }
    }
}

fn open(arg: &str) -> (Vec<u8>, Source) {
    if let Some((archive, inner)) = arg.split_once(".bsa:") {
        let a = MwBsaFile::new(std::fs::read(format!("{archive}.bsa")).expect("archive")).expect("a Morrowind BSA");
        let bytes = a.get(inner).expect("entry").to_vec();
        return (bytes, Source::Bsa(a));
    }
    let p = Path::new(arg);
    (std::fs::read(p).expect("nif"), Source::Loose(p.parent().unwrap_or(Path::new(".")).to_path_buf()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [nif_arg, out] = [&args[0], &args[1]];
    let kf = args.get(2).filter(|s| s.ends_with(".kf")).map(|p| parse_nif(&std::fs::read(p).unwrap()).unwrap());
    let num = |i: usize, d: f64| args.get(i).and_then(|s| s.parse::<f64>().ok()).unwrap_or(d);
    let (time, yaw) = (num(3, 0.0), num(4, 30.0).to_radians());
    let (bytes, source) = open(nif_arg);
    let nif = parse_nif(&bytes).expect("a Morrowind NIF");
    let (batches, effects) = flatten_nif(&nif, &FlattenOpts::default()).expect("a scene NIF");
    let tracks = extract_tracks(kf.as_ref().unwrap_or(&nif));
    let sk = build_skeleton(&nif);
    let pose = pose_skeleton(&sk, &tracks, time, accum_root_ref(&sk, &tracks));
    println!(
        "{} batches, {} particle systems, {} tracks, {} bones",
        batches.len(),
        effects.len(),
        tracks.len(),
        sk.nodes.len()
    );

    // Morrowind is Z-up: (x, y, z) -> (x, z, -y) is a proper rotation into the renderer's Y-up frame, then a turn
    // about the up axis and a tilt toward the camera, so a shape lying flat (most fixtures) is not seen edge-on.
    let (sy, cy) = (yaw.sin() as f32, yaw.cos() as f32);
    let (st, ct) = (35f32.to_radians().sin(), 35f32.to_radians().cos());
    let to_world = |p: &[f32]| {
        let (x, y, z) = (p[0], p[2], -p[1]);
        let (x, z) = (x * cy + z * sy, -x * sy + z * cy);
        [x, y * ct - z * st, y * st + z * ct]
    };
    let mut meshes = vec![];
    let mut colours: Vec<(TexKey, [u8; 4])> = vec![];
    let mut textures: Vec<(TexKey, u32, u32, Vec<u8>)> = vec![];
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (i, b) in batches.iter().enumerate() {
        let (pos, nrm) = if b.skinned {
            let mats = skeleton_space_matrices(&sk, &pose, b.skin.as_ref().unwrap().skeleton_root);
            skin_batch(b, &sk, &pose, &mats)
        } else {
            (b.positions.clone(), b.normals.clone())
        };
        let n = pos.len() / 3;
        let positions: Vec<f32> = pos.chunks(3).flat_map(to_world).collect();
        for p in positions.chunks(3) {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let normals = nrm.map_or([0.0, 1.0, 0.0].repeat(n), |v| v.chunks(3).flat_map(to_world).collect());
        let key = TexKey::new(9000, i as u16, 0);
        let tex = b
            .material
            .texture_file
            .as_deref()
            .and_then(|t| source.texture(t))
            .and_then(|d| decode_dds(&d, Some(1)).ok());
        match tex {
            Some(d) => textures.push((key, d.width, d.height, d.mips[0].rgba.clone())),
            None => colours.push((
                key,
                b.material
                    .diffuse
                    .map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8)
                    .into_iter()
                    .chain([255])
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
            )),
        }
        // Both windings: a fixture's facing is the author's, and the frame should show the shape either way.
        let mut indices: Vec<u32> = b.indices.iter().map(|&i| i as u32).collect();
        let back: Vec<u32> = indices.chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        indices.extend(back);
        let count = indices.len() as u32;
        meshes.push(MeshData {
            positions,
            normals,
            uvs: b.uvs.clone().unwrap_or_else(|| vec![0.0; n * 2]),
            indices,
            draws: vec![MeshDraw { first_index: 0, index_count: count, texture: key }],
            model: IDENTITY,
        });
    }
    // Fit: centre the bounds 2.5 radii in front of the camera, one unit of radius.
    let c: Vec<f32> = (0..3).map(|k| (lo[k] + hi[k]) / 2.0).collect();
    let r = (0..3).map(|k| hi[k] - lo[k]).fold(0.0f32, f32::max).max(1e-3) / 2.0;
    for m in &mut meshes {
        for p in m.positions.chunks_mut(3) {
            for k in 0..3 {
                p[k] = (p[k] - c[k]) / r;
            }
            p[2] += 3.0;
        }
    }
    let gpu = Gpu::headless().expect("a GPU adapter (lavapipe: apt-get install mesa-vulkan-drivers)");
    let mut ren = Renderer::new(&gpu, OFFSCREEN_FORMAT);
    for (key, w, h, rgba) in &textures {
        ren.add_texture(&gpu, *key, *w, *h, rgba, None);
    }
    for (key, rgba) in &colours {
        ren.add_texture(&gpu, *key, 2, 2, &rgba.repeat(4), None);
    }
    ren.set_inside(Some([0.16, 0.17, 0.2]));
    ren.load_scene(&gpu, &SceneData { meshes, billboards: vec![] }).expect("scene");
    let light = Lighting { light_dir: [0.4, 0.8, -0.45], sun_scale: 0.8, ambient: [0.45; 3], ..Lighting::default() };
    let img = ren.render_to_rgba(&gpu, W, H, &Camera::new(1.0), &light);
    let f = std::fs::File::create(out).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&img).unwrap();
    println!("wrote {out}");
}
