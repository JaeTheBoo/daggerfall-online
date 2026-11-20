//! `cargo run -p dfo-ui-world --example portal_book -- <out.png>`: the Portal Book's window with sample spots, drawn
//! offscreen at 960x540 and text scale 3, as client-rs/conformance/shots/itemart.html's `portalbook` screen draws the
//! JS. Needs ARENA2 (`sh tools/fetch-data.sh`).
use dfo_assets::fnt::FntFile;
use dfo_render::{Camera, Gpu, Lighting, Renderer, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::image::UiImage;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_world::portal_book::{book_window, PortalSpot, SpotKind};

const W: u32 = 960;
const H: u32 = 540;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: portal_book <out.png>")?;
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
    let hit = std::fs::read_dir(&arena2)?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("FONT0003.FNT"))
        .ok_or("no FONT0003.FNT")?;
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let fnt = FntFile::load(&std::fs::read(hit.path())?).map_err(|e| e.to_string())?;
    let (w, h, rgba) = build_font_atlas(&fnt);
    let atlas = UiImage { width: w, height: h, rgba };
    let font = Font { tex: ui.upload(&gpu, atlas.width, atlas.height, &atlas.rgba), fnt };
    let spot = |k, n: &str, t: &str| PortalSpot { k, n: n.into(), t: t.into() };
    let spots = [
        spot(SpotKind::Home, "", "Daggerfall"),
        spot(SpotKind::Friend, "Ana", "Wayrest"),
        spot(SpotKind::Hall, "", "Sentinel"),
    ];
    // The JS page's empty frame is its renderer's flat clear colour; the same backdrop here, so the shot compares the
    // window and not the two renderers' empty skies.
    let sky = [135.0 / 255.0, 179.0 / 255.0, 235.0 / 255.0, 1.0];
    let mut q: Quads = vec![Quad { tex: None, x: 0.0, y: 0.0, w: W as f64, h: H as f64, uv: FULL_UV, color: sky }];
    book_window(&spots, 3, true, true).draw(&mut q, &font, W as f64, H as f64, 3.0, None);
    let mut renderer = Renderer::new(&gpu, OFFSCREEN_FORMAT);
    let target = offscreen_target(&gpu, W, H);
    let view = target.create_view(&Default::default());
    renderer.render(&gpu, &view, W, H, &Camera::new(W as f32 / H as f32), &Lighting::default());
    ui.draw(&gpu, &view, W, H, &q, None);
    let mut rgba = read_rgba(&gpu, &target);
    // the screen shows the frame opaque, whatever alpha the panel wrote
    rgba.chunks_mut(4).for_each(|p| p[3] = 255);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&out)?), W, H);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out} ({} quads)", q.len());
    Ok(())
}
