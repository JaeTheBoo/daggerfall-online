//! Shots of the `cards` modules, each pinned as its `conformance/shots/uib/panesc-*.js` mount pins the JS.
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::sheet::Sheet;
use dfo_ui_panes::cards::guild_ranks::{GuildRanksPage, RanksView};
use dfo_ui_panes::flow::{shift, Flow};

use crate::Ctx;

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    if ctx.wants("guildranks") {
        guild_ranks(ctx, false)?;
        guild_ranks(ctx, true)?;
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
