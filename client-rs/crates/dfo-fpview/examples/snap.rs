//! Snapshots of every classic weapon mid-swing on real ARENA2 data, offscreen:
//! `cargo run -p dfo-fpview --example snap -- <out-dir> [tag]`. Writes fpview-<type>-<state><frame>-<tag>.png
//! (960x540): the swing machine is stepped at Speed 50 until it stands on its hit frame, and that frame is drawn
//! with the material's dye where the view places it. A last shot draws the longsword left-handed.
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::palette::DfPalette;
use dfo_fpview::kind::{self, Kind};
use dfo_fpview::machine::{melee_anim_time, state_name, Machine, CLASSIC_UPDATE_INTERVAL};
use dfo_fpview::view::{weapon_view, ArtShape, ViewOpts};
use dfo_render::fp_weapon::{weapon_tex_key, WeaponState, WeaponType};
use dfo_render::fx::FxFrame;
use dfo_render::*;
use std::path::{Path, PathBuf};

const W: u32 = 960;
const H: u32 = 540;

fn read(arena2: &Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

/// Every record's frames uploaded with the metal's dye; answers the art's shape.
fn load_art(r: &mut Renderer, g: &Gpu, arena2: &Path, pal: &DfPalette, t: WeaponType, material: i32) -> ArtShape {
    let file = t.file_name();
    let bytes = read(arena2, file);
    let c = CifRciFile::load(&bytes, file, Some(pal.clone())).unwrap();
    let dye = kind::weapon_dye(material);
    let mut art = ArtShape::default();
    for rec in 0..c.record_count() as i32 {
        let n = c.frame_count(rec);
        let (w, h) = c.size(rec);
        for f in 0..n {
            let b = c.bitmap(rec, f).unwrap().unwrap();
            let (bw, bh) = (b.width as usize, b.height as usize);
            let px = kind::frame_rgba(bw, bh, &b.data, pal, dye);
            r.add_texture(g, weapon_tex_key(t, rec as u16, f as u16), bw as u32, bh as u32, &px, None);
        }
        art.records.push(([w as f32, h as f32], n as u16));
    }
    art
}

fn save(dir: &Path, name: &str, rgba: &[u8]) {
    let p = dir.join(name);
    let f = std::fs::File::create(&p).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
    println!("{}", p.display());
}

/// The machine stepped from a fresh strike until it stands on `stop` (a bow from its drawn rest).
fn mid_swing(k: Kind, state: WeaponState, stop: i32) -> Machine {
    let mut m = Machine::new(k.is_bow(), k.is_unarmed());
    m.bow_idle_drawn = k.is_bow();
    if m.is_bow {
        m.frame = 3;
    }
    assert!(m.attack(state));
    let tick = if m.is_bow { CLASSIC_UPDATE_INTERVAL } else { melee_anim_time(50.0, None) };
    for _ in 0..64 {
        if m.frame == stop {
            return m;
        }
        m.step(tick, 50.0, None);
    }
    panic!("{k:?} never reached frame {stop}");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("out dir"));
    let tag = args.next().unwrap_or_else(|| "v1".into());
    let arena2 = dfo_assets::arena2_path().expect("ARENA2");
    let pal = DfPalette::from_file(&read(&arena2, "ART_PAL.COL"), "ART_PAL.COL").unwrap();
    let g = Gpu::headless().unwrap();
    let cam = Camera::new(W as f32 / H as f32);
    let light = Lighting::default();
    let mut r = Renderer::new(&g, OFFSCREEN_FORMAT);
    // Metals by WeaponMaterialTypes: Iron 0, Steel 1, Silver 2, Elven 3, Dwarven 4, Mithril 5, Adamantium 6, Ebony 7,
    // Orcish 8, Daedric 9; bare hands and claws take none.
    let metals = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    for (n, k) in Kind::all().filter(|k| k.file_name().is_some()).enumerate() {
        let Kind::Cif(t) = k else { continue };
        let material = if k.is_unarmed() { -1 } else { metals[n % metals.len()] };
        let art = load_art(&mut r, &g, &arena2, &pal, t, material);
        // The bow's release from full draw stands on its loose; every other strike on its hit frame.
        let (state, stop) = if k.is_bow() { (WeaponState::StrikeDown, 5) } else { (WeaponState::StrikeDown, 2) };
        let m = mid_swing(k, state, stop);
        let s = weapon_view([W as f32, H as f32], k, &m, &art, &ViewOpts::default()).expect("a drawn weapon");
        r.set_fx(&g, &FxFrame { sprites: vec![s], ..Default::default() });
        let name = format!("fpview-{t:?}-m{material}-{}{}-{tag}.png", state_name(m.state), m.frame);
        save(&dir, &name, &r.render_to_rgba(&g, W, H, &cam, &light));
    }
    // Left-handed: the longsword's idle mirrored to the left, and its strike to the right keeping its side.
    let k = Kind::Cif(WeaponType::LongBlade);
    let art = load_art(&mut r, &g, &arena2, &pal, WeaponType::LongBlade, 1);
    let left = ViewOpts { flip: true, ..Default::default() };
    let idle = weapon_view([W as f32, H as f32], k, &Machine::new(false, false), &art, &left).unwrap();
    let strike = mid_swing(k, WeaponState::StrikeRight, 2);
    let strike = weapon_view([W as f32, H as f32], k, &strike, &art, &left).unwrap();
    for (s, what) in [(idle, "Idle0"), (strike, "StrikeRight2")] {
        r.set_fx(&g, &FxFrame { sprites: vec![s], ..Default::default() });
        save(&dir, &format!("fpview-LongBlade-left-{what}-{tag}.png"), &r.render_to_rgba(&g, W, H, &cam, &light));
    }
}
