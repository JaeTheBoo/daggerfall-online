//! `cargo run -p dfo-ui --example hud -- <out.png>`: the classic HUD with sample state, drawn offscreen over a plain
//! 3D frame (dfo-render's empty scene: its fallback sky), written as a PNG. Needs ARENA2 (`sh tools/fetch-data.sh`).
use dfo_assets::fnt::FntFile;
use dfo_assets::palette::DfPalette;
use dfo_render::{Camera, Gpu, Lighting, Renderer, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::hud::{draw_hud, HudArt, HudState, HudText};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::Quads;

struct Sample;

impl HudState for Sample {
    fn health(&self) -> (f64, f64) {
        (70.0, 100.0)
    }
    fn fatigue(&self) -> (f64, f64) {
        (40.0, 100.0)
    }
    fn magicka(&self) -> (f64, f64) {
        (90.0, 120.0)
    }
    fn heading01(&self) -> f64 {
        0.3
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: hud <out.png>")?;
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
    let read = |name: &str| -> Option<Vec<u8>> {
        let hit = std::fs::read_dir(&arena2)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
        std::fs::read(hit.path()).ok()
    };
    let (w, h) = (960u32, 600u32);
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let palette = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let art = HudArt::load(&gpu, &mut ui, read, &palette)?;
    let fnt = FntFile::load(&read("FONT0003.FNT").ok_or("no FONT0003.FNT")?)?;
    let (aw, ah, atlas) = build_font_atlas(&fnt);
    let font = Font { tex: ui.upload(&gpu, aw, ah, &atlas), fnt };

    let mut popup = HudText::default();
    popup.say("Your Long Blade skill has improved.");
    popup.say("You are hit by an arrow!");
    popup.say("Caf\u{e9} signs fold to a question mark.");

    let target = offscreen_target(&gpu, w, h);
    let view = target.create_view(&Default::default());
    Renderer::new(&gpu, OFFSCREEN_FORMAT).render(
        &gpu,
        &view,
        w,
        h,
        &Camera::new(w as f32 / h as f32),
        &Lighting::default(),
    );
    let mut quads = Quads::new();
    draw_hud(&mut quads, &art, &Sample, w as f64, h as f64);
    popup.draw(&mut quads, w as f64, h as f64, &font);
    ui.draw(&gpu, &view, w, h, &quads, None);

    let rgba = read_rgba(&gpu, &target);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out} ({w}x{h}, {} quads) on {}", quads.len(), gpu.adapter.get_info().name);
    Ok(())
}
