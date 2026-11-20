//! Shots of the `cards` modules, each pinned as its `conformance/shots/uib/panesc-*.js` mount pins the JS.
use dfo_ui::hud::Art;
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::sheet::Sheet;
use dfo_ui_panes::cards::guild_ranks::{GuildRanksPage, RanksView};
use dfo_ui_panes::cards::skin::{SkinCard, SkinSet, SkinSets, SkinWorn, HORSE};
use dfo_ui_panes::flow::{shift, Flow};

use crate::Ctx;

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    if ctx.wants("guildranks") {
        guild_ranks(ctx, false)?;
        guild_ranks(ctx, true)?;
    }
    if ctx.wants("coven") {
        use dfo_ui_panes::cards::coven::{CovenWindow, COVEN_IMG};
        let mut w = CovenWindow { art: Some(ctx.img(COVEN_IMG)), ..CovenWindow::default() };
        let mut q = Quads::new();
        w.draw(&mut q, crate::W as f64, crate::H as f64, &ctx.f3);
        ctx.save("coven", &q)?;
    }
    if ctx.wants("skin") {
        skin(ctx, false)?;
        skin(ctx, true)?;
    }
    Ok(())
}

/// The guild window's page column (`.dfguild-main`) at 960x600, as the JS mount logs it.
const MAIN: Rect = Rect { x: 247.0, y: 208.0, w: 698.0, h: 329.0 };

/// The same guild as conformance/shots/uib/panesc-guildranks.js: four default ranks, the guildmaster reading.
fn guild_ranks(ctx: &mut Ctx, grid: bool) -> R {
    let held = |r: &[usize]| r.to_vec();
    let powers = [
        ("invite", held(&[1])),
        ("remove", held(&[1])),
        ("promote", held(&[1])),
        ("deposit", held(&[1, 2, 3])),
        ("withdraw", held(&[])),
        ("vaultGrant", held(&[])),
        ("shop", held(&[])),
        ("logo", held(&[])),
        ("hallEntry", held(&[1])),
        ("decorate", held(&[1])),
        ("notes", held(&[1])),
    ];
    let v = RanksView {
        id: "g0123456789".into(),
        names: ["Guildmaster", "Officer", "Member", "Recruit"].map(String::from).to_vec(),
        counts: vec![1, 0, 0, 1],
        powers: powers.into_iter().map(|(p, r)| (p.to_string(), r)).collect(),
        master: true,
        busy: false,
    };
    let view = ctx.view();
    let mut page = GuildRanksPage::default();
    let mut s = Sheet::new();
    let mut f = Flow::new(&mut s, &view, MAIN.x + 18.0, MAIN.w - 36.0, MAIN.y + 14.0);
    let cards = page.draw(&mut f, &v, &|n: &[String]| n.iter().all(|x| !x.is_empty()));
    let dy = if grid { MAIN.y - cards[1].y } else { 0.0 };
    let mut out = Sheet::new();
    out.clip(MAIN);
    out.extend(shift(s, 0.0, dy));
    out.unclip();
    let mut q = Quads::new();
    out.draw(&ctx.kit, &ctx.fonts, &mut q);
    ctx.save(if grid { "guildranks-grid" } else { "guildranks" }, &q)
}

/// A repo picture (the vendored mods' sprites, not ARENA2's), uploaded.
fn repo_png(ctx: &mut Ctx, path: &str) -> Option<Art> {
    let file = std::fs::File::open(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).ok()?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        _ => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
    };
    let tex = ctx.ui.upload(&ctx.gpu, info.width, info.height, &rgba);
    Some(Art { tex, w: info.width as f64, h: info.height as f64 })
}

/// The same card as conformance/shots/uib/panesc-skin.js: Layered Gearing in the own (male) body, or Skins with the
/// Mounted panel open.
fn skin(ctx: &mut Ctx, mounted: bool) -> R {
    let eotb = |a: u32| format!("vendor/eye-of-the-beholder/Textures/{a}/{a}_0-0.png");
    let riders = [
        "Light Fighter (female)",
        "Medium Fighter (male)",
        "Medium Fighter (female)",
        "Heavy Fighter (male)",
        "Heavy Fighter (female)",
    ];
    let set = |ctx: &mut Ctx, index: usize, name: &str, path: &str| SkinSet {
        index,
        name: name.into(),
        art: repo_png(ctx, path),
    };
    let sets = SkinSets {
        foot: vec![set(ctx, 0, "Light Fighter (female)", &eotb(112364))],
        horse: riders.iter().enumerate().map(|(i, n)| set(ctx, i, n, &eotb(112382 + i as u32))).collect(),
        layered: vec![
            set(ctx, 1, "Female", "vendor/layered-armor/female/leather_leather_leather/15-0.png"),
            set(ctx, 2, "Male", "vendor/layered-armor/male/leather_leather_leather/15-0.png"),
        ],
    };
    let worn = SkinWorn { on: true, layered: if mounted { 0 } else { 3 }, ..SkinWorn::default() };
    let mut card = SkinCard { open: if mounted { Some(HORSE) } else { None }, last_body: 0 };
    let view = ctx.view();
    let mut s = Sheet::new();
    card.draw(&mut Flow::new(&mut s, &view, 40.0, 420.0, 20.0), &sets, &worn);
    let mut q = Quads::new();
    s.draw(&ctx.kit, &ctx.fonts, &mut q);
    ctx.save(if mounted { "skin-mounted" } else { "skin" }, &q)
}
