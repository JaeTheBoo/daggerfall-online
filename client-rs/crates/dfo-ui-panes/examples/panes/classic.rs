//! The classic (320x200 canvas) windows' shots.
use dfo_ui::Quads;
use dfo_ui_panes::tavern::*;

use crate::{Ctx, H, W};

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    if ctx.wants("tavern") {
        let w0 = TavernWindow { art: Some(ctx.img(TAVERN_IMG)), ..TavernWindow::default() };
        let mut w0 = w0;
        let mut q = Quads::new();
        w0.draw(&mut q, W as f64, H as f64, &ctx.f3);
        ctx.save("tavern", &q)?;
    }
    spellmaker(ctx)?;
    if ctx.wants("captain") {
        captain(ctx)?;
    }
    Ok(())
}

/// The same model as conformance/shots/uib/panes-captain.js.
fn captain(ctx: &mut Ctx) -> R {
    use dfo_ui_panes::captain::*;
    let m = CaptainModel {
        stars: Some(Stars { level: 4, xp: 2500.0, next: Some(4000.0), floor: 580.0, points: 3, set: 1 }),
        can_open: true,
        crowns: vec![
            Crown {
                crown: "Daggerfall".into(),
                ruler: "King Gothryd".into(),
                standing: 60.0,
                rank: 2,
                title: "Privateer".into(),
                floor: Some(50.0),
                next: Some((120.0, "Commodore".into())),
                refused: false,
                perks: Some(Perks { yard: 0.1, pay: 0.15, offers: 1, marque: true, ..Perks::default() }),
            },
            Crown {
                crown: "Sentinel".into(),
                ruler: "Queen Akorithi".into(),
                standing: -20.0,
                title: "Unsworn".into(),
                next: Some((15.0, "Sworn Captain".into())),
                refused: true,
                ..Crown::default()
            },
        ],
        contracts: vec![Entry {
            title: "Escort to Wayrest".into(),
            state: Some("2 days left".into()),
            line: Some("Keep the Fair Wind afloat.".into()),
        }],
        log: vec![("Ships sunk".into(), "4".into()), ("Distance sailed".into(), "212 leagues".into())],
        ..CaptainModel::default()
    };
    let mut q = Quads::new();
    CaptainPage::default().draw(&mut q, Some(&m), W as f64, H as f64, &ctx.f3);
    ctx.save("captain", &q)
}

fn box_art(ctx: &mut Ctx) -> dfo_ui::msgbox::MsgBoxArt {
    let mut cif = |name: &str| {
        let bytes = ctx.read(name);
        let pal = ctx.palette.clone();
        let (gpu, ui) = (&ctx.gpu, &mut ctx.ui);
        dfo_ui::image::load_cif_arts(&|_| bytes.clone(), &pal, name, &mut |p| {
            ui.upload(gpu, p.width, p.height, &p.rgba)
        })
        .unwrap_or_default()
    };
    dfo_ui::msgbox::MsgBoxArt { slices: cif("SPOP.RCI"), buttons: cif("BUTTONS.RCI") }
}

pub fn spellmaker(ctx: &mut Ctx) -> R {
    use dfo_ui_panes::spellmaker::*;
    if !ctx.wants("spellmaker") {
        return Ok(());
    }
    let art = MakerArt {
        main: ctx.img(MAIN_IMG),
        select: ctx.img(SELECT_IMG),
        editor: ctx.img(EDITOR_IMG),
        icons: Some(ctx.img(dfo_ui::spellbook::ICON_SHEET)),
        picker: Some(ctx.img(dfo_ui_panes::listpicker::PICKER_IMG)),
        boxes: box_art(ctx),
    };
    let big = ctx.font("FONT0000.FNT");
    let v = MakerView {
        slots: [Some("Heal Health".into()), None, None],
        range_type: 2,
        element: 4,
        icon: 12,
        max_spell_points: 120,
        gold: 850,
        gold_cost: 312,
        spell_point_cost: 24,
        name: "Mend".into(),
    };
    let ed = EditorView {
        duration: true,
        chance: false,
        magnitude: true,
        values: [3, 1, 2, 0, 0, 0, 5, 10, 1, 2, 1],
        cost: 42,
        description: vec![dfo_ui::msgbox::BoxRow::centred("Restores the health of the target.")],
    };
    for layer in ["main", "editor", "picker"] {
        let mut w = SpellMakerWindow::default();
        w.tip = "Add effect (KeyA)".into();
        match layer {
            "editor" => {
                w.open_editor();
            }
            "picker" => {
                let items = [
                    "Continuous Damage",
                    "Cure",
                    "Damage",
                    "Detect",
                    "Dispel",
                    "Drain",
                    "Elemental Resistance",
                    "Fortify Attribute",
                    "Heal",
                    "Invisibility",
                    "Levitate",
                    "Light",
                ];
                w.open_picker(items.iter().map(|s| s.to_string()).collect());
                if let dfo_ui_panes::spellmaker::Layer::Picker(p) = &mut w.layer {
                    *p = dfo_ui_panes::listpicker::ListPicker::new(p.items.clone(), 2);
                }
            }
            _ => {}
        }
        if layer != "main" {
            w.tip.clear();
        }
        let mut q = Quads::new();
        w.draw(&mut q, W as f64, H as f64, &v, Some(&ed), &art, &ctx.f3, Some(&big));
        ctx.save(&format!("spellmaker-layer-{layer}"), &q)?;
    }
    Ok(())
}
