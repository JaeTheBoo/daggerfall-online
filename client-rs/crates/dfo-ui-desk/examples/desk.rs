//! The desk-* shots, matching client-rs/conformance/shots/uia/desk-*.js, each with the JS mount's own data.
//! `cargo run -p dfo-ui-desk --example desk -- <out-dir> <suffix>` writes `uia-rs-desk-<name>-<suffix>.png`.
mod common;

use common::{read_arena2, Shots, H, W};
use dfo_assets::palette::DfPalette;
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::inventory::ItemCell;
use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::Quads;
use dfo_ui_desk::bank::{price_row, BankPurchaseWindow, PurchaseArt, PurchaseRow};
use dfo_ui_desk::iconpicker::{panel_origin, SpellIconPicker, CLASSIC_ICONS_HEADER};
use dfo_ui_desk::itemmaker::{EnchantRow, ItemMakerArt, ItemMakerState, ItemMakerWindow, MakerLabels, MakerTab};
use dfo_ui_desk::social::{PeerActions, SocialMenu};
use dfo_ui_desk::spyglass::{tube_image, GlassCard, GlassKeys, GlassModel, GlassTone, SpyglassView};
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::upload_image;

/// The JS renderer's clear colour behind a canvas window (the sky), read off the JS shot.
const SKY: [f64; 4] = [135.0 / 255.0, 179.0 / 255.0, 235.0 / 255.0, 1.0];

fn sky(out: &mut Quads) {
    draw_rect(out, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, W as f64, H as f64, SKY);
}

/// The item maker's JS mount: an empty pack and 1500 gold.
struct EmptyPack;

impl ItemMakerState for EmptyPack {
    fn items(&self, _: MakerTab) -> Vec<ItemCell> {
        Vec::new()
    }
    fn selected(&self) -> Option<ItemCell> {
        None
    }
    fn powers(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn side_effects(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn labels(&self) -> MakerLabels {
        MakerLabels { available_gold: "1500".into(), ..MakerLabels::default() }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Shots::new()?;
    let suffix = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let only = std::env::args().nth(3);
    let read = |n: &str| read_arena2(n);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let (gpu, ui) = (&s.gpu, &mut s.ui);
    let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
    let bank = PurchaseArt {
        base: load_img_art(&read, &pal, "BANK01I0.IMG", &mut up)?,
        arrows: Some((
            load_img_art(&read, &pal, "BANK01I1.IMG", &mut up)?,
            load_img_art(&read, &pal, "BANK01I2.IMG", &mut up)?,
        )),
    };
    let maker = ItemMakerArt {
        base: load_img_art(&read, &pal, "ITEM00I0.IMG", &mut up)?,
        tabs: load_img_art(&read, &pal, "ITEM01I0.IMG", &mut up)?,
        boxes: None,
    };
    let icons = load_img_art(&read, &pal, "ICON00I0.IMG", &mut up)?;
    let (w, h) = (W as f64, H as f64);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    let mut q = Quads::new();
    sky(&mut q);
    let rows: Vec<PurchaseRow> = [10, 14, 20]
        .iter()
        .map(|r| PurchaseRow { text: price_row("Price : %s gold", &(r * 1280).to_string()), model: None })
        .collect();
    let mut win = BankPurchaseWindow::new(false);
    win.selected = Some(1);
    win.draw(&mut q, &bank, &s.f3, &rows, w, h, 0.0);
    shots.push(("bank", q));

    let mut q = Quads::new();
    sky(&mut q);
    let mut picker = SpellIconPicker::new(CLASSIC_ICONS_HEADER);
    let [px, py] = panel_origin();
    picker.hover(px + 2.0 + 25.0, py + 2.0 + 47.0, false);
    picker.draw(&mut q, Some(&s.f3), Some(icons), w, h);
    shots.push(("iconpicker", q));

    let mut q = Quads::new();
    sky(&mut q);
    ItemMakerWindow::default().draw(&mut q, &maker, &EmptyPack, w, h, &s.f3, &s.f4);
    shots.push(("itemmaker", q));

    let hud = Hud::new(w, h);
    let mut q = Quads::new();
    draw_rect(&mut q, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, w, h, [0.0, 0.0, 0.0, 1.0]);
    let acts = PeerActions {
        can_invite: true,
        why_not_friend: Some("already friends".into()),
        can_inspect: Some(true),
        can_trade: Some(false),
        why_not_trade: Some("too far".into()),
        ..PeerActions::default()
    };
    let mut menu = SocialMenu::default();
    menu.show("Ada", "p1", &acts, true);
    menu.draw(&mut q, &s.f3, hud);
    shots.push(("social", q));

    let mut q = Quads::new();
    draw_rect(
        &mut q,
        Metrics { s: 1.0, ox: 0.0, oy: 0.0 },
        0.0,
        0.0,
        w,
        h,
        [58.0 / 255.0, 111.0 / 255.0, 154.0 / 255.0, 1.0],
    );
    let tube = {
        let (gpu, ui) = (&s.gpu, &mut s.ui);
        upload_image(&tube_image(W, H, true), &mut |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba))
    };
    let card = GlassCard {
        title: "The Gull".into(),
        tone: GlassTone::Pirate,
        sub: "A sloop, flying no flag".into(),
        study: 0.5,
        rows: vec![("Crew".into(), "about a dozen".into()), ("Cargo".into(), "low in the water".into())],
        hint: "Hold the glass on her to learn more".into(),
    };
    let keys = GlassKeys { glass: Some("G".into()), zoom: None };
    SpyglassView::default().draw(
        &mut q,
        &s.f3,
        hud,
        [0.0, 0.0, w, h],
        Some(tube),
        &GlassModel { card: Some(card), zoom: 4.0 },
        &keys,
        false,
        false,
    );
    shots.push(("spyglass", q));

    for (name, q) in shots {
        if only.as_deref().is_none_or(|o| o == name) {
            s.save(&format!("uia-rs-desk-{name}-{suffix}"), &q)?;
        }
    }
    Ok(())
}
