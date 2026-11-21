//! `cargo run -p dfo-ui-enhanced --example enh -- <out-dir> <prefix> [filter]`: every screen with sample state, drawn
//! offscreen in Enhanced and in Enhanced Plus, written as `<prefix>-<screen>-<skin>.png`. Needs ARENA2 for the faces.
use dfo_assets::fnt::FntFile;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::kit::{frame_rgba, Kit, KitArt, FRAME_N};
use dfo_ui_enhanced::sheet::{Fonts, Sheet, View};
use dfo_ui_enhanced::skin::{Dress, Skin};
use dfo_ui_enhanced::webfont::WebFaces;

mod goods;
mod menu;
mod play;
mod talk;

/// One snapshot: its name and the built screen.
pub type Shot = (String, Sheet<()>);

/// Pictures a snapshot may draw: a checker standing in for a world behind the HUD, and a plain swatch.
pub struct ShotArt {
    pub world: TexId,
    pub swatch: TexId,
}

const W: u32 = 960;
const H: u32 = 600;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let out_dir = args.get(1).cloned().unwrap_or_else(|| ".".into());
    let prefix = args.get(2).cloned().unwrap_or_else(|| "enh".into());
    let filter = args.get(3).cloned().unwrap_or_default();
    let arena2 = std::env::var("ARENA2_PATH").unwrap_or_else(|_| "/home/claude/dfdata/arena2".into());
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let mut font = |name: &str, scale: f64| -> Result<(Font, f64), Box<dyn std::error::Error>> {
        let fnt = FntFile::load(&std::fs::read(format!("{arena2}/{name}"))?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        let tex = ui.upload(&gpu, w, h, &rgba);
        Ok((Font { fnt, tex }, scale))
    };
    let mut fonts_with = |web: Option<WebFaces>| -> Result<Fonts, Box<dyn std::error::Error>> {
        Ok(Fonts {
            title: font("FONT0000.FNT", 2.0)?,
            body: font("FONT0003.FNT", 2.0)?,
            small: font("FONT0003.FNT", 1.0)?,
            web,
        })
    };
    let plain_fonts = fonts_with(None)?;
    let mut plus_fonts = fonts_with(None)?;
    plus_fonts.web = Some(WebFaces::load(&mut |i| ui.upload(&gpu, i.width, i.height, &i.rgba)));
    let n = FRAME_N as u32;
    let frame = ui.upload(&gpu, n, n, &frame_rgba());
    let art = KitArt { frame };
    let world: Vec<u8> = (0..64 * 64)
        .flat_map(|i| {
            let (x, y) = (i % 64, i / 64);
            let sky = y < 30;
            let v = if (x / 8 + y / 8) % 2 == 0 { 10 } else { 0 };
            if sky {
                [70 + v, 96 + v, 128 + v, 255]
            } else {
                [58 + v, 70 + v, 40 + v, 255]
            }
        })
        .collect();
    let shot_art =
        ShotArt { world: ui.upload(&gpu, 64, 64, &world), swatch: ui.upload(&gpu, 1, 1, &[200, 160, 90, 255]) };
    for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
        let theme = std::env::var("PLUS_THEME").ok();
        let dress = Dress::new(skin, theme.as_deref());
        let fonts = if skin == Skin::EnhancedPlus { &plus_fonts } else { &plain_fonts };
        let view = View::new(W as f64, H as f64, dress, fonts);
        let kit = Kit::new(dress, Some(art));
        let tag = if skin == Skin::EnhancedPlus { "plus" } else { "enh" };
        let mut shots: Vec<Shot> = vec![("kit".into(), kit_gallery(&view))];
        shots.extend(play::shots(&view, &shot_art));
        shots.extend(menu::shots(&view, &shot_art));
        shots.extend(goods::shots(&view, &shot_art));
        shots.extend(talk::shots(&view, &shot_art));
        for (name, sheet) in shots.into_iter().filter(|(n, _)| n.contains(&filter)) {
            let mut quads = Quads::new();
            sheet.draw(&kit, fonts, &mut quads);
            let target = offscreen_target(&gpu, W, H);
            let view_tex = target.create_view(&Default::default());
            ui.draw(&gpu, &view_tex, W, H, &quads, Some(dfo_render::wgpu::Color { r: 0.05, g: 0.05, b: 0.06, a: 1.0 }));
            // an opaque window, as the swapchain shows it
            let mut rgba = read_rgba(&gpu, &target);
            rgba.chunks_mut(4).for_each(|p| p[3] = 255);
            let path = format!("{out_dir}/{prefix}-{name}-{tag}.png");
            let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), W, H);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()?.write_image_data(&rgba)?;
            println!("{path}");
        }
    }
    Ok(())
}

/// Every role in each state, on a window, so the kit itself can be looked at.
fn kit_gallery(v: &View) -> Sheet<()> {
    use dfo_ui_enhanced::kit::{Look, Rect, Role};
    use dfo_ui_enhanced::sheet::{Align, Face};
    let mut s = Sheet::new();
    s.backdrop(v.screen());
    let win = Rect::new(40.0, 40.0, 880.0, 520.0);
    s.boxed(win, Role::Window, Look::REST);
    let (head, body) = win.cut_top(44.0);
    s.boxed(head, Role::Header, Look::REST);
    let k = v.kit();
    s.label(v, head, "The Kit", Face::Title, k.brass());
    let looks = [
        ("rest", Look::REST),
        ("hover", Look { hover: true, ..Look::REST }),
        ("pressed", Look { pressed: true, ..Look::REST }),
        ("on", Look::on(true)),
        ("disabled", Look::disabled(true)),
    ];
    let roles = [
        Role::Button,
        Role::Primary,
        Role::Warn,
        Role::Tile,
        Role::Chip,
        Role::Well,
        Role::Input,
        Role::Panel,
        Role::ListRow,
        Role::Tab,
        Role::Chosen,
    ];
    for (j, (name, _)) in looks.iter().enumerate() {
        s.text(200.0 + j as f64 * 140.0 + 55.0, body.y + 14.0, *name, Face::Small, k.dim(), Align::Centre);
    }
    for (i, role) in roles.iter().enumerate() {
        let y = body.y + 34.0 + i as f64 * 38.0;
        s.text(60.0, y + 6.0, format!("{role:?}"), Face::Body, k.body(), Align::Left);
        for (j, (_, look)) in looks.iter().enumerate() {
            let r = Rect::new(200.0 + j as f64 * 140.0, y, 110.0, 28.0);
            s.boxed(r, *role, *look);
            s.label(v, r, "Press", Face::Body, k.ink(*role, *look));
        }
    }
    s.meter(Rect::new(560.0, 524.0, 300.0, 14.0), 0.6, [0.75, 0.2, 0.15, 1.0]);
    s
}
