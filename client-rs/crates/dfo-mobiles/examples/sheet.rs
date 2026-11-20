//! A contact sheet of mobile sprites drawn by dfo-render offscreen: one row per mobile, one column per orientation
//! 0..7 (front, SW, W, NW, back, NE, E, SE), each standing in its Move state's first frame, the townsperson walking.
//! `cargo run -p dfo-mobiles --example sheet -- <out.png>`; needs ARENA2 (ARENA2_PATH) and a GPU or lavapipe.
use dfo_assets::baseimage::{get_color32, set_spectral, SPECTRAL_ALPHA, SPECTRAL_EYES_PATCHED};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{is_spectral_archive, tex_name, TextureFile};
use dfo_mobiles::unit::{portrayed_yaw, Intent, MobileUnit};
use dfo_mobiles::{basics, PersonSprite, RecordSizes, SpriteFrame};
use dfo_render::{BillboardBatch, Camera, Gpu, Lighting, Renderer, TexKey, OFFSCREEN_FORMAT};
use std::path::Path;

/// Rat, Imp, Orc, Skeletal Warrior, Giant Scorpion (inverted flips), Ghost (its own flips), a female Knight.
const MOBILES: [(u16, bool); 7] = [
    (0, false),
    (1, false),
    (7, false),
    (15, false),
    (20, false),
    (18, false),
    (145, true),
];
/// A Breton townsman.
const PERSON: u16 = 385;
const ROW_H: f64 = 3.0;
/// Columns are the widest record 0 on the sheet plus a gap, so no sprite overlaps its neighbour.
const GAP: f64 = 0.4;
const W: u32 = 2000;
const H: u32 = 1000;

fn read(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .expect("ARENA2 folder")
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).expect("readable")
}

fn main() {
    let out = std::env::args().nth(1).expect("usage: sheet <out.png>");
    let arena2 =
        dfo_assets::arena2_path().expect("no ARENA2: set ARENA2_PATH (sh tools/fetch-data.sh)");
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL"), "ART_PAL.COL").expect("palette");
    let gpu =
        Gpu::headless().expect("a GPU adapter (lavapipe: apt-get install mesa-vulkan-drivers)");
    let mut r = Renderer::new(&gpu, OFFSCREEN_FORMAT);

    let rows = MOBILES.len() + 1;
    let archives: Vec<u16> = (0..rows)
        .map(|row| {
            MOBILES
                .get(row)
                .map_or(PERSON, |&(id, f)| basics(id).expect("a row").archive(f))
        })
        .collect();
    let files: Vec<(String, Vec<u8>)> = archives
        .iter()
        .map(|&a| {
            let name = tex_name(a as u32);
            let bytes = read(&arena2, &name);
            (name, bytes)
        })
        .collect();
    let texs: Vec<TextureFile> = files
        .iter()
        .map(|(n, b)| TextureFile::load(b, n, Some(pal.clone())).expect("texture"))
        .collect();
    let col_w = texs
        .iter()
        .flat_map(|t| RecordSizes::from_texture(t).0)
        .map(|r| r.w)
        .fold(0.0, f64::max)
        + GAP;
    // Far enough back that the grid's height fits the 65-degree view with half a row to spare.
    let span = rows as f64 * ROW_H + ROW_H / 2.0;
    let dist = (span / 2.0) / (65f64.to_radians() / 2.0).tan();
    let eye = [0.0, (rows as f64 - 1.0) * ROW_H / 2.0 + ROW_H / 2.0, -dist];
    let mut frames = Vec::new();
    for row in 0..rows {
        let (archive, tex) = (archives[row], &texs[row]);
        let sizes = RecordSizes::from_texture(tex);
        for o in 0..8 {
            let feet = [
                (o as f64 - 3.5) * col_w,
                (rows - 1 - row) as f64 * ROW_H,
                0.0,
            ];
            let yaw = portrayed_yaw(o, feet, eye);
            let f = match MOBILES.get(row) {
                Some(&(id, female)) => {
                    let b = basics(id).expect("a row").clone();
                    let behaviour = b.behaviour;
                    let mut unit = MobileUnit::new(id, b, sizes.clone(), female);
                    let pick = unit.update(
                        0.0,
                        Intent {
                            moving: true,
                            ..Default::default()
                        },
                        yaw,
                        feet,
                        eye,
                    );
                    SpriteFrame::mobile(archive, pick, &sizes, behaviour, feet)
                }
                None => {
                    let pick = PersonSprite::new(archive, sizes.clone())
                        .update(0.0, false, yaw, feet, eye);
                    SpriteFrame::person(archive, pick, &sizes, feet)
                }
            };
            let key = TexKey::new(f.archive, f.record, f.frame);
            if !r.has_texture(key) {
                let mut bmp = tex
                    .bitmap(f.record as i32, f.frame as i32)
                    .expect("decodes")
                    .expect("a frame");
                // dataPipeline.js uploadRecordFrame: a ghost's or wraith's frame takes the spectral remap and alpha.
                let rgba = if is_spectral_archive(archive as u32) {
                    set_spectral(&mut bmp);
                    get_color32(
                        &bmp,
                        &tex.palette,
                        Some(0),
                        0,
                        Some(SPECTRAL_EYES_PATCHED),
                        SPECTRAL_ALPHA,
                    )
                } else {
                    get_color32(&bmp, &tex.palette, Some(0), 0, None, 255)
                }
                .expect("colours");
                r.add_texture(
                    &gpu,
                    key,
                    rgba.width as u32,
                    rgba.height as u32,
                    &rgba.colors,
                    None,
                );
            }
            frames.push(f);
        }
    }
    for f in &frames {
        let b = f.base;
        r.add_billboards(
            &gpu,
            &BillboardBatch {
                texture: TexKey::new(f.archive, f.record, f.frame),
                size: f.signed_size(),
                bases: vec![[b[0] as f32, b[1] as f32, b[2] as f32]],
            },
        );
    }
    let mut cam = Camera::new(W as f32 / H as f32);
    cam.eye = [eye[0] as f32, eye[1] as f32, eye[2] as f32];
    let rgba = r.render_to_rgba(&gpu, W, H, &cam, &Lighting::default());
    let mut enc = png::Encoder::new(
        std::io::BufWriter::new(std::fs::File::create(&out).expect("out file")),
        W,
        H,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .expect("png")
        .write_image_data(&rgba)
        .expect("png");
    for f in &frames {
        println!(
            "{:>3} #{:<2} f{} {}  {:.2}x{:.2}",
            f.archive,
            f.record,
            f.frame,
            if f.mirror { "mirror" } else { "      " },
            f.size[0],
            f.size[1]
        );
    }
}
