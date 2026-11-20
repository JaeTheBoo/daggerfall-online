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
    Ok(())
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
