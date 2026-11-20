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
    if ctx.wants("tutorials") {
        tutorials(ctx)?;
    }
    if ctx.wants("hometransfer") {
        home_transfer(ctx)?;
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

/// The same book as conformance/shots/uib/panesc-tutorials.js: its first two groups, nothing read, popups on, the
/// window's frame at (30, 20) 900x560.
fn tutorials(ctx: &mut Ctx) -> R {
    use dfo_ui_enhanced::kit::{Look, Role};
    use dfo_ui_panes::cards::tutorials::{Page, TutorialsPane, TutorialsView};
    let rows = [
        ("welcome", "basics", "Welcome to DFO"),
        ("movement", "basics", "Moving Around"),
        ("interacting", "basics", "Using Things"),
        ("hud", "basics", "The Bars and the Compass"),
        ("menu", "basics", "The Menu and Saving"),
        ("combat", "combat", "Fighting"),
        ("death", "combat", "Dying"),
        ("spellbook", "combat", "Casting Spells"),
        ("spellmaker", "combat", "Making Spells"),
        ("magic-items", "combat", "Magic Items"),
    ];
    let mut pages: Vec<Page> = rows
        .iter()
        .map(|(id, g, t)| Page { id: id.to_string(), group: g.to_string(), title: t.to_string(), ..Page::default() })
        .collect();
    // the rest of the book's 74 pages, in groups past the two the rail shows
    pages.extend((pages.len()..74).map(|i| Page { id: format!("p{i}"), group: "later".into(), ..Page::default() }));
    pages[0].trigger = "Part of the welcome tour.".into();
    pages[0].body = vec![
        "Your story begins with the Emperor's sealed orders, your commission. When you hold them, open them from your \
         pack: they name the city where the main story begins."
            .into(),
        "When you meet something new, a short note like this one explains it. All of them can be read again under Menu \
         > Tutorials."
            .into(),
    ];
    let v = TutorialsView {
        pages,
        groups: vec![("basics".into(), "Getting Started".into()), ("combat".into(), "Combat & Magic".into())],
        seen: Default::default(),
        popups_on: true,
    };
    let view = ctx.view();
    let mut s = Sheet::new();
    s.boxed(Rect::new(30.0, 20.0, 900.0, 560.0), Role::Window, Look::REST);
    let mut pane = TutorialsPane::default();
    pane.draw(&mut s, &view, Rect::new(58.0, 40.0, 872.0, 520.0), &v);
    let mut q = Quads::new();
    s.draw(&ctx.kit, &ctx.fonts, &mut q);
    ctx.save("tutorials", &q)
}

/// The same walk as conformance/shots/uib/panesc-hometransfer.js: Aldric, 500 gold, then the furnishings question.
fn home_transfer(ctx: &mut Ctx) -> R {
    use dfo_ui::talk::ChoiceWindow;
    use dfo_ui_panes::cards::home_transfer::{HomeTransfer, Shown};
    let mut h = HomeTransfer::open(7, 42, None);
    h.submit("Aldric");
    h.submit("500");
    let Some(Shown::Choice { lines, options }) = h.shown() else { return Err("not a choice".into()) };
    let mut q = Quads::new();
    ChoiceWindow::new(lines, options).draw(&mut q, &ctx.f3, crate::W as f64, crate::H as f64, 3.0, None);
    ctx.save("hometransfer", &q)
}
