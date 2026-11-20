//! Snapshots of the frame's effects on real ARENA2 data: `cargo run -p dfo-render --example fx -- <out-dir> [tag]`.
//! Writes fx-{weapon,swing,hands,rain,snow,kill,missile,flash}-<tag>.png (960x540, offscreen).

use dfo_assets::baseimage;
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_render::fp_weapon::*;
use dfo_render::kill_fx::{KillFx, KillLook};
use dfo_render::precip::PrecipMode;
use dfo_render::screen::{DamageFlash, Fade};
use dfo_render::*;
use std::path::{Path, PathBuf};

const W: u32 = 960;
const H: u32 = 540;
const CANVAS: [f32; 2] = [W as f32, H as f32];

fn read(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

/// A TEXTURE record's RGBA (bottom-up) and size.
fn texture(arena2: &Path, pal: &DfPalette, archive: u32, record: i32, frame: i32) -> (u32, u32, Vec<u8>) {
    let name = format!("TEXTURE.{archive:03}");
    let bytes = read(arena2, &name);
    let t = TextureFile::load(&bytes, &name, Some(pal.clone())).unwrap();
    let b = t.bitmap(record, frame).unwrap().unwrap();
    let c = baseimage::get_color32(&b, &t.palette, Some(0), 0, None, 255).unwrap();
    (c.width as u32, c.height as u32, c.colors)
}

/// Upload every frame of a CIF's record under `key(record, frame)`; answers the record's size and frame count.
fn cif(
    r: &mut Renderer,
    g: &Gpu,
    arena2: &Path,
    pal: &DfPalette,
    file: &str,
    record: i32,
    key: impl Fn(u16, u16) -> TexKey,
) -> ([f32; 2], u16) {
    let bytes = read(arena2, file);
    let c = CifRciFile::load(&bytes, file, Some(pal.clone())).unwrap();
    let n = c.frame_count(record);
    let mut size = [0.0; 2];
    for f in 0..n {
        let b = c.bitmap(record, f).unwrap().unwrap();
        let (w, h) = (b.width as usize, b.height as usize);
        r.add_texture(g, key(record as u16, f as u16), w as u32, h as u32, &cif_frame_rgba(w, h, &b.data, pal), None);
        size = [w as f32, h as f32];
    }
    (size, n as u16)
}

fn save(dir: &Path, name: &str, tag: &str, rgba: &[u8]) {
    let p = dir.join(format!("fx-{name}-{tag}.png"));
    let f = std::fs::File::create(&p).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
    println!("{}", p.display());
}

/// A ground of city paving, a wall of stone ahead.
fn street(r: &mut Renderer, g: &Gpu, arena2: &Path, pal: &DfPalette) {
    let ground = TexKey::new(302, 2, 0);
    let (w, h, px) = texture(arena2, pal, 302, 2, 0);
    r.add_texture(g, ground, w, h, &px, None);
    let wall = TexKey::new(19, 0, 0);
    let (w, h, px) = texture(arena2, pal, 19, 0, 0);
    r.add_texture(g, wall, w, h, &px, None);
    let m = |p: [f32; 12], n: [f32; 3], uv: [f32; 8], tex| MeshData {
        positions: p.to_vec(),
        normals: n.repeat(4),
        uvs: uv.to_vec(),
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: tex }],
        model: IDENTITY,
    };
    let scene = SceneData {
        meshes: vec![
            m(
                [-40.0, 0.0, -40.0, 40.0, 0.0, -40.0, 40.0, 0.0, 40.0, -40.0, 0.0, 40.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 25.0, 0.0, 25.0, 25.0, 0.0, 25.0],
                ground,
            ),
            m(
                [-12.0, 0.0, 14.0, 12.0, 0.0, 14.0, 12.0, 8.0, 14.0, -12.0, 8.0, 14.0],
                [0.0, 0.0, -1.0],
                [0.0, 0.0, 9.0, 0.0, 9.0, 3.0, 0.0, 3.0],
                wall,
            ),
        ],
        billboards: vec![],
    };
    r.load_scene(g, &scene).unwrap();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("out dir"));
    let tag = args.next().unwrap_or_else(|| "v1".into());
    let arena2 = dfo_assets::arena2_path().expect("ARENA2");
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL"), "ART_PAL.COL").unwrap();
    let g = Gpu::headless().unwrap();
    let mut cam = Camera::new(W as f32 / H as f32);
    cam.eye = [0.0, 1.7, 0.0];
    let light = Lighting { flat_tint: [0.9; 3], ..Default::default() };
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    street(&mut r, &g, &arena2, &pal);
    let shot = |r: &mut Renderer, name: &str, fx: &FxFrame| {
        r.set_fx(&g, fx);
        save(&dir, name, &tag, &r.render_to_rgba(&g, W, H, &cam, &light));
    };

    // 1. The longsword at rest (WEAPON04.CIF record 0), then mid-swing down (record 1, frame 2).
    let t = WeaponType::LongBlade;
    let (idle, idle_n) = cif(&mut r, &g, &arena2, &pal, t.file_name(), 0, |rec, f| weapon_tex_key(t, rec, f));
    let (down, down_n) = cif(&mut r, &g, &arena2, &pal, t.file_name(), 1, |rec, f| weapon_tex_key(t, rec, f));
    let s = weapon_sprite(CANVAS, t, WeaponState::Idle, 0, idle, idle_n, false, 0.0, None);
    shot(&mut r, "weapon", &FxFrame { sprites: vec![s], ..Default::default() });
    let s = weapon_sprite(CANVAS, t, WeaponState::StrikeDown, 2, down, down_n, false, 0.0, None);
    shot(&mut r, "swing", &FxFrame { sprites: vec![s], ..Default::default() });

    // 2. The fire hands, frame 3 of the cast (FIRE00C6.CIF), a missile flying off (centre)
    // and one bursting on the wall (left).
    let e = Element::Fire;
    let (hand, _) = cif(&mut r, &g, &arena2, &pal, e.hands_file(), 3, |rec, _| spell_tex_key(e, rec));
    let hands = spell_hand_sprites(CANVAS, e, 3, hand, 0.0, None).to_vec();
    let mut flats = Vec::new();
    for rec in 0..2 {
        let (mw, mh, _) = texture(&arena2, &pal, 375, rec, 0);
        let name = "TEXTURE.375".to_string();
        let bytes = read(&arena2, &name);
        let tf = TextureFile::load(&bytes, &name, Some(pal.clone())).unwrap();
        for f in 0..tf.frame_count(rec) {
            let (w, h, px) = texture(&arena2, &pal, 375, rec, f);
            r.add_texture(&g, TexKey::new(375, rec as u16, f as u16), w, h, &px, None);
        }
        // scaledBillboardSize: the record's size grown by its scale fields (/256), in metres.
        let (sx, sy) = tf.scale(rec);
        let grow = |n: u32, k: i16| n as f32 + (n as f32 * k as f32 / 256.0).trunc();
        let size = [grow(mw, sx) * 0.025, grow(mh, sy) * 0.025];
        let (kind, at, secs) = if rec == 0 {
            (SpellFlat::Missile, [0.3, 1.5, 4.0], 0.3)
        } else {
            (SpellFlat::Impact, [-3.5, 2.0, 13.8], 0.1)
        };
        flats.extend(spell_flat(e, kind, at, size, secs, tf.frame_count(rec) as u16));
    }
    shot(&mut r, "hands", &FxFrame { sprites: hands, flats, ..Default::default() });

    // 3. Rain and snow over the street, the longsword in hand.
    let s = weapon_sprite(CANVAS, t, WeaponState::Idle, 0, idle, idle_n, false, 0.0, None);
    shot(&mut r, "rain", &FxFrame { precip: Some((PrecipMode::Rain, 4.0)), sprites: vec![s], ..Default::default() });
    shot(&mut r, "snow", &FxFrame { precip: Some((PrecipMode::Snow, 4.0)), sprites: vec![s], ..Default::default() });

    // 4. The four kill looks side by side, 0.5 s into each.
    let mut k = KillFx::new(1234, false);
    for (i, look) in [KillLook::Ashen, KillLook::Voidrend, KillLook::Pyre, KillLook::Tonal].into_iter().enumerate() {
        k.start(look, [-4.5 + 3.0 * i as f32, 0.0, 8.0], 1.8, 0.8, Some(cam.eye));
    }
    for _ in 0..10 {
        k.step(0.05);
    }
    shot(&mut r, "kill", &FxFrame { kill: k.build(), ..Default::default() });

    // 5. A blow's flash 0.1 s in over the swing, then a fade to black a quarter of the way.
    let mut flash = DamageFlash::default();
    flash.flash();
    flash.tick(0.1);
    let mut fade = Fade::default();
    fade.to_black(0.5);
    for _ in 0..6 {
        fade.tick(0.021);
    }
    let s = weapon_sprite(CANVAS, t, WeaponState::StrikeDown, 2, down, down_n, false, 0.0, None);
    let sprites =
        vec![s, ScreenSprite::fill(CANVAS, flash.tint().unwrap()), ScreenSprite::fill(CANVAS, fade.tint().unwrap())];
    shot(&mut r, "flash", &FxFrame { sprites, ..Default::default() });
}
