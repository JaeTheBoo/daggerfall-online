//! `cargo run -p dfo-ui-systems --example restgrim -- <out-dir> [version]`: the rest window's pages (selection, running,
//! the hours prompt, the illegal-camping question, the act's channel as text), the drawn icons as one sheet and the
//! Grimoire dress's pieces cut from the GrimoireUI pack (`public/art/grimoire-ui`), each written as
//! `sysui-rest-<screen>-<version>.png` (v1 by default). Needs ARENA2 (`sh tools/fetch-data.sh`).
mod common;

use std::collections::BTreeMap;

use common::{read_arena2, Shots, H, W};
use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, native_metrics};
use dfo_ui::text::{shadow_text, Label};
use dfo_ui::{Quad, Quads, FULL_UV, WHITE};
use dfo_ui_systems::grimoire::art::build_grimoire_art;
use dfo_ui_systems::icons;
use dfo_ui_systems::rest::{RestArt, RestMode, RestState, RestVitals, RestWindow};

struct Sample;
impl RestState for Sample {
    fn hours(&self) -> i64 {
        6
    }
    fn vitals(&self) -> Option<RestVitals> {
        Some(RestVitals { health: 54.0, max_health: 80.0, fatigue: 61.0, magicka: 33.0 })
    }
    fn world_clock(&self) -> Option<(u32, u32)> {
        Some((22, 40))
    }
    fn channel_fraction(&self) -> f64 {
        0.35
    }
}

fn decode_png(path: &std::path::Path) -> Option<UiImage> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(UiImage { width: info.width, height: info.height, rgba })
}

fn quad(t: dfo_ui::TexId, x: f64, y: f64, w: f64, h: f64) -> Quad {
    Quad { tex: Some(t), x, y, w, h, uv: FULL_UV, color: WHITE }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let version = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let pal = DfPalette::from_file(&read_arena2("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let img = |s: &mut Shots, name: &str| -> Result<Art, String> {
        load_img_art(&read_arena2, &pal, name, &mut |p: &UiImage| s.upload(p))
    };
    let art = RestArt {
        base: img(&mut shots, "REST00I0.IMG")?,
        hours_past: img(&mut shots, "REST01I0.IMG")?,
        hours_remaining: img(&mut shots, "REST02I0.IMG")?,
    };
    let boxes = MsgBoxArt {
        slices: load_cif_arts(&read_arena2, &pal, "SPOP.RCI", &mut |p: &UiImage| shots.upload(p))?,
        buttons: load_cif_arts(&read_arena2, &pal, "BUTTONS.RCI", &mut |p: &UiImage| shots.upload(p))?,
    };
    let (w, h) = (W as f64, H as f64);
    let s = Sample;
    let mut pages: Vec<(&str, RestWindow, bool)> = Vec::new();
    pages.push(("selection", RestWindow::new(None), true));
    let mut running = RestWindow::new(None);
    running.start(RestMode::Full);
    pages.push(("running", running, true));
    let mut hours = RestWindow::new(None);
    hours.ask_hours(RestMode::Timed);
    hours.value = "12".into();
    pages.push(("hours", hours, true));
    let mut confirm = RestWindow::new(None);
    confirm.page = dfo_ui_systems::rest::RestPage::Confirm(dfo_ui_systems::rest::RestButton::While);
    pages.push(("confirm", confirm, true));
    let mut channel = RestWindow::new(None);
    channel.channel("Resting by the fire...".into(), false);
    pages.push(("channel-text", channel, false));
    for (name, mut win, with_art) in pages {
        let mut q = Quads::new();
        let (a, b) = if with_art { (Some(&art), Some(&boxes)) } else { (None, None) };
        win.draw(&mut q, &s, a, b, &shots.f3, w, h, false);
        shots.save(&format!("sysui-rest-{name}-{version}"), &q)?;
    }

    // the icon sheet: every drawn key at 96 px, its key under it
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, [0.12, 0.12, 0.14, 1.0]);
    let m = native_metrics(w, h);
    for (i, key) in icons::icon_keys().into_iter().enumerate() {
        let pic = icons::draw(key, 96).ok_or(key)?;
        let t = shots.upload(&pic);
        let (cx, cy) = ((i % 9) as f64 * 106.0 + 4.0, (i / 9) as f64 * 150.0 + 6.0);
        q.push(quad(t, cx, cy, 96.0, 96.0));
        let short = key.rsplit(':').next().unwrap_or(key);
        let l = Label { scale: 0.5, ..Label::default() };
        shadow_text(&mut q, &shots.f3, short, m, (cx - m.ox) / m.s, (cy + 100.0 - m.oy) / m.s, l);
    }
    shots.save(&format!("sysui-rest-icons-{version}"), &q)?;

    // the Grimoire pieces
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art");
    let pack = |name: &str| decode_png(&root.join(format!("grimoire-ui/Img/{name}.IMG.png")));
    let file = |name: &str| decode_png(&root.join(name));
    let pieces: BTreeMap<String, UiImage> = build_grimoire_art(&pack, &file, 1.0)?;
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, [0.2, 0.2, 0.22, 1.0]);
    let show = [
        ("frame", 1.0),
        ("page", 1.0),
        ("bookL", 1.0),
        ("bookR", 1.0),
        ("sideScroll", 1.0),
        ("rodL", 1.0),
        ("plate", 1.0),
        ("plateOn", 1.0),
        ("vialHealth", 2.0),
        ("vialHealthEmpty", 2.0),
        ("vialMagickaBody", 1.0),
        ("vialFatigueUp", 1.0),
        ("dialMagic", 1.0),
        ("dialSkills", 1.0),
        ("dialMap", 1.0),
        ("dialItems", 1.0),
        ("cubby", 2.0),
        ("exit", 2.0),
    ];
    let (mut x, mut y, mut row_h) = (4.0, 4.0, 0.0f64);
    for (name, k) in show {
        let p = pieces.get(name).ok_or(name)?;
        let (pw, ph) = (p.width as f64 * k, p.height as f64 * k);
        if x + pw > w {
            x = 4.0;
            y += row_h + 6.0;
            row_h = 0.0;
        }
        let t = shots.upload(p);
        q.push(quad(t, x, y, pw, ph));
        x += pw + 6.0;
        row_h = row_h.max(ph);
    }
    shots.save(&format!("sysui-rest-grimoire-{version}"), &q)?;
    println!("grimoire pieces: {}", pieces.keys().cloned().collect::<Vec<_>>().join(" "));
    Ok(())
}
