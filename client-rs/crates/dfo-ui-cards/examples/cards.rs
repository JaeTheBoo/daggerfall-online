//! The cards-* shots, matching client-rs/conformance/shots/uia/cards-*.js: the input box, the transport window, the
//! loot panel, the armour comparison, the set block and the staff flat map, each with the JS mount's own data.
//! `cargo run -p dfo-ui-cards --example cards -- <out-dir> <suffix>` writes `uia-rs-cards-<name>-<suffix>.png`.
mod common;

use common::{read_arena2, Shots, H, W};
use dfo_assets::palette::DfPalette;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::msgbox::{BoxRow, MsgBoxArt};
use dfo_ui::native::{draw_rect, native_metrics, Metrics};
use dfo_ui::Quads;
use dfo_ui_cards::armour::{compare_lines, Comparison, PartMove};
use dfo_ui_cards::boxes::{InputMessageBox, WaitWindow, YesNoBox};
use dfo_ui_cards::card::{card_frame, draw_block, CARD_INSET, PAD};
use dfo_ui_cards::loot_panel::{draw_loot_panel, LootFrame, LootRow};
use dfo_ui_cards::set_card::{draw_set_box, SetView, Tier};
use dfo_ui_cards::staff_flat_map::{draw_flat_map, flat_layout, land_image, FlatPlayer, FlatView, Land};
use dfo_ui_cards::transport::{Owned, TransportArt, TransportWindow};

/// The JS renderer's clear colour behind a canvas window (the sky), read off the JS shot.
const SKY: [f64; 4] = [135.0 / 255.0, 179.0 / 255.0, 235.0 / 255.0, 1.0];

fn sky(out: &mut Quads) {
    draw_rect(out, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, W as f64, H as f64, SKY);
}

/// The Plus page behind a DOM card (the JS shot's body).
fn page(out: &mut Quads) {
    let c = [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 1.0];
    draw_rect(out, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, W as f64, H as f64, c);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Shots::new()?;
    let suffix = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let read = |n: &str| read_arena2(n);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let (gpu, ui) = (&s.gpu, &mut s.ui);
    let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
    let boxes = MsgBoxArt {
        slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut up)?,
        buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut up)?,
    };
    let move_art = TransportArt {
        base: load_img_art(&read, &pal, "MOVE00I0.IMG", &mut up)?,
        disabled: load_img_art(&read, &pal, "MOVE01I0.IMG", &mut up)?,
    };
    let m = native_metrics(W as f64, H as f64);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    let mut q = Quads::new();
    sky(&mut q);
    let rows = vec![BoxRow::centred("Name your horse."), BoxRow::centred("It will answer to it.")];
    InputMessageBox::new(rows, "Name : ", "Brenna").draw(&mut q, Some(&boxes), m, &s.f3);
    shots.push(("inputbox", q));

    let mut q = Quads::new();
    sky(&mut q);
    let rows = vec!["Sell the horse for 120 gold?".to_string(), "It cannot be bought back.".to_string()];
    YesNoBox::new(rows, false).draw(&mut q, Some(&boxes), m, &s.f3);
    shots.push(("yesno", q));

    let mut q = Quads::new();
    sky(&mut q);
    WaitWindow::new("Time passes...", 4.0).draw(&mut q, Some(&boxes), m, &s.f3);
    shots.push(("wait", q));

    let mut q = Quads::new();
    sky(&mut q);
    TransportWindow::new(Owned { horse: true, cart: false, ship: true, dragon: true })
        .draw(&mut q, &move_art, m, &s.f3);
    shots.push(("transport", q));

    let mut q = Quads::new();
    sky(&mut q);
    let row = |name: &str, stack: u32, mine: bool| LootRow { name: name.into(), stack, mine };
    let frame = LootFrame {
        title: "Iron Chest".into(),
        rows: vec![
            row("Gold Pieces", 140, false),
            row("Steel Longsword", 1, false),
            row("Potion of Healing", 3, false),
            row("Ruby", 1, true),
        ],
        above: 2,
        rest: 3,
    };
    draw_loot_panel(&mut q, m, &s.f3, &frame, Some(1), None, None, None);
    shots.push(("loot", q));

    // The DOM cards: CSS pixels at twice the native grid, placed where the mounts put them.
    let card_m = Metrics { s: 2.0, ox: 0.0, oy: 0.0 };
    let mut q = Quads::new();
    let wear = Comparison {
        replaces: vec!["Leather Cuirass".into()],
        parts: vec![
            PartMove { part: 3, before: 6, after: 9 },
            PartMove { part: 1, before: 3, after: 2 },
            PartMove { part: 2, before: 3, after: 2 },
        ],
        overall: Some((4.25, 5.5)),
        ..Comparison::default()
    };
    let lines = compare_lines(&wear, true).ok_or("no comparison")?;
    page(&mut q);
    // the .card at CSS (320, 200), 320 wide; the .cmp's rule 8 CSS px under the card's padding
    let mut frame_q = Quads::new();
    let r = draw_block(
        &mut frame_q,
        card_m,
        &s.f3,
        160.0 + CARD_INSET,
        100.0 + CARD_INSET + 4.0 - PAD,
        160.0 - 2.0 * CARD_INSET,
        &lines,
        None,
    );
    card_frame(&mut q, card_m, [160.0, 100.0, 160.0, r[1] + r[3] - PAD + 4.0 + CARD_INSET - 100.0]);
    q.extend(frame_q);
    shots.push(("armour", q));

    let mut q = Quads::new();
    let tier = |at: u32, name: &str, recover: Option<u32>, text: &str, brief: &str| Tier {
        at,
        name: name.into(),
        recover,
        text: text.into(),
        brief: brief.into(),
        awake: false,
    };
    let set = SetView {
        name: "Malacath's Bulwark".into(),
        colour: "#a4b84e".into(),
        count: 0,
        of: 9,
        stage: -1,
        prince: "Malacath".into(),
        role: "The one who will not fall".into(),
        places: vec![false; 9],
        tiers: vec![
            tier(2, "Orc-Hide", None, "+2 armor on every part, +2 Endurance", "+2 armour, +2 Endurance"),
            tier(
                4,
                "Spite of the Spurned",
                None,
                "Enemies that hit you take 10% of the damage back. This never kills them",
                "Return 10% of hits taken",
            ),
            tier(
                6,
                "Unbroken",
                Some(300),
                "A hit that would kill you leaves you at 1 health, and you take half damage for 4 s. Recovers in 300 s",
                "Cheat death, then half damage 4s",
            ),
        ],
        sleep: Some("sets only work online".into()),
        ..SetView::default()
    };
    page(&mut q);
    // the .card at CSS (300, 150), 360 wide; the .setbox inside its padding
    let mut box_q = Quads::new();
    let r = draw_set_box(&mut box_q, card_m, &s.f3, 160.0, 88.0, 160.0, &set, false);
    card_frame(&mut q, card_m, [150.0, 75.0, 180.0, r[1] + r[3] + CARD_INSET - 75.0]);
    q.extend(box_q);
    shots.push(("set", q));

    let player = |id: &str, name: &str, line: &str, level: Option<&str>, px: f64, py: f64| FlatPlayer {
        id: id.into(),
        name: name.into(),
        line: (!line.is_empty()).then(|| line.into()),
        level: level.map(Into::into),
        px,
        py,
    };
    let view = FlatView {
        name: "Daggerfall".into(),
        hint: "Press a dot to open the player".into(),
        bbox: Some([100, 200, 139, 229]),
        players: vec![
            player("a", "Brenna", "gold for nothing", Some("high"), 120.0, 212.0),
            player("b", "Tor", "node farming", Some("low"), 128.0, 220.0),
            player("c", "Ysolde", "", None, 115.0, 208.0),
        ],
        me: Some((124.0, 216.0)),
    };
    let land_at = |x: i32, y: i32| {
        if x < 108 {
            Land::Sea
        } else if ((x - 122) as f64).hypot((y - 215) as f64) < 11.0 {
            Land::Own
        } else {
            Land::Other
        }
    };
    let (lw, lh, rgba) = land_image(view.bbox.unwrap_or_default(), &land_at);
    let land = s.upload(&UiImage { width: lw, height: lh, rgba });
    let layout = flat_layout(&view, W as f64, H as f64, &s.f3);
    let mut q = Quads::new();
    let land_art = dfo_ui::hud::Art { tex: land, w: lw as f64, h: lh as f64 };
    draw_flat_map(&mut q, &s.f3, &view, &layout, Some(land_art));
    shots.push(("flatmap", q));

    for (name, q) in shots {
        s.save(&format!("uia-rs-cards-{name}-{suffix}"), &q)?;
    }
    Ok(())
}
