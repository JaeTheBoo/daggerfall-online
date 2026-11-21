//! Shots of the `classic` modules, each pinned as its `conformance/shots/uib/panesb-*.js` mount pins the JS.
use dfo_ui::controls::{ControlsState, KeyTint};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::Quads;
use dfo_ui_panes::classic::mouse::*;

use crate::{Ctx, H, W};

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    mouse(ctx)?;
    joystick(ctx)?;
    bank(ctx)?;
    potion(ctx)?;
    teleport(ctx)?;
    loadclassic(ctx)?;
    howmany(ctx)?;
    Ok(())
}

fn box_art(ctx: &mut Ctx) -> MsgBoxArt {
    let mut cif = |name: &str| {
        let bytes = ctx.read(name);
        let pal = ctx.palette.clone();
        let (gpu, ui) = (&ctx.gpu, &mut ctx.ui);
        dfo_ui::image::load_cif_arts(&|_| bytes.clone(), &pal, name, &mut |p| {
            ui.upload(gpu, p.width, p.height, &p.rgba)
        })
        .unwrap_or_default()
    };
    MsgBoxArt { slices: cif("SPOP.RCI"), buttons: cif("BUTTONS.RCI") }
}

/// The mount's KEYS through `buttonText`, F9 drawn as a clash.
struct Keys;

impl ControlsState for Keys {
    fn label(&self, action: &str) -> String {
        match action {
            "Escape" => "ESCAPE",
            "AutoRun" => "Q",
            "PrintScreen" => "F12",
            "QuickSave" => "F9",
            "QuickLoad" => "F10",
            _ => "NONE",
        }
        .into()
    }
    fn tint(&self, action: &str) -> KeyTint {
        if action == "QuickSave" {
            KeyTint::Internal
        } else {
            KeyTint::Plain
        }
    }
    fn is_bound(&self, _: &str) -> bool {
        true
    }
    fn using_primary(&self) -> bool {
        true
    }
    fn dupes_ok(&self) -> bool {
        true
    }
    fn internal_dupes(&self) -> bool {
        false
    }
    fn remove_rows(&self, _: &str) -> Vec<String> {
        vec!["Are you sure you want to remove the keybind".into(), "for Quick Save ('F9')?".into()]
    }
}

fn mouse(ctx: &mut Ctx) -> R {
    for layer in ["main", "remove"] {
        let name = format!("mouse-{layer}");
        if !ctx.wants(&name) {
            continue;
        }
        let boxes = box_art(ctx);
        let mut w = MouseControlsWindow::new(&MouseSettings {
            smoothing_factor: 0.5,
            sensitivity: 2.0,
            swing_mode: 1,
            melee_detection: 1,
            checks: [true, false, true, false, true],
            threshold: 0.1,
        });
        if layer == "remove" {
            let at = |x: f64, y: f64| (1.0 + x + 50.0, 15.0 + y + 5.0);
            let (vx, vy) = at(210.0, 20.0);
            w.click(&Keys, vx, vy, true, "");
        }
        let mut q = Quads::new();
        w.draw(&mut q, &Keys, W as f64, H as f64, &ctx.f3, &boxes);
        ctx.save(&name, &q)?;
    }
    Ok(())
}

struct Joy;

impl dfo_ui_panes::classic::joystick::JoyState for Joy {
    fn label(&self, action: &str) -> String {
        match action {
            "LeftClick" | "Back" => "J",
            "MiddleClick" => "NONE",
            "RightClick" => "K",
            "MovementHorizontal" => "Axis1",
            "MovementVertical" => "Axis2",
            "CameraHorizontal" => "Axis4",
            _ => "",
        }
        .into()
    }
    fn dupe(&self, action: &str) -> bool {
        matches!(action, "LeftClick" | "Back")
    }
    fn dupes_ok(&self) -> bool {
        false
    }
}

fn joystick(ctx: &mut Ctx) -> R {
    use dfo_ui_panes::classic::joystick::*;
    for layer in ["main", "multiple"] {
        let name = format!("joystick-{layer}");
        if !ctx.wants(&name) {
            continue;
        }
        let boxes = box_art(ctx);
        let mut w = JoystickControlsWindow::new(&JoySettings {
            enable: true,
            sliders: [1.5, 2.0, 0.8, 0.2],
            invert: [false, true, false, true],
        });
        if layer == "multiple" {
            w.key_down(&Joy, "Escape");
        }
        let mut q = Quads::new();
        w.draw(&mut q, &Joy, W as f64, H as f64, &ctx.f3, &boxes);
        ctx.save(&name, &q)?;
    }
    Ok(())
}

fn bank(ctx: &mut Ctx) -> R {
    use dfo_ui::msgbox::BoxRow;
    use dfo_ui_panes::classic::bank::*;
    for layer in ["main", "box"] {
        let name = format!("bank-{layer}");
        if !ctx.wants(&name) {
            continue;
        }
        let boxes = box_art(ctx);
        let mut w = BankWindow::new(Some(ctx.img(BANK_IMG)));
        let v = BankView {
            account: "1250".into(),
            inventory: "300 (+40)".into(),
            loan_due: "200".into(),
            loan_by: "3 Rain's Hand".into(),
            has_loan: true,
            marks: None,
        };
        if layer == "main" {
            w.open_input(Txn::DepositGold);
            w.value = "150".into();
        } else {
            let rows = vec![BoxRow::centred("We will buy your house"), BoxRow::centred("for 52000 gold. Agreed?")];
            w.show_box(rows, true, false);
        }
        let mut q = Quads::new();
        w.draw(&mut q, W as f64, H as f64, &ctx.f3, &v, &boxes);
        ctx.save(&name, &q)?;
    }
    Ok(())
}

fn potion(ctx: &mut Ctx) -> R {
    use dfo_ui::inventory::ItemCell;
    use dfo_ui_panes::classic::potion::*;
    const RECIPES: [&str; 13] = [
        "Potion of Healing",
        "Potion of Stamina",
        "Orc Strength",
        "Water Walking",
        "Free Action",
        "Resist Fire",
        "Cure Disease",
        "Cure Poison",
        "Shadow Form",
        "Purification",
        "Invisibility",
        "Levitation",
        "Slow Falling",
    ];
    for layer in ["main", "box", "picker"] {
        let name = format!("potion-{layer}");
        if !ctx.wants(&name) {
            continue;
        }
        let boxes = box_art(ctx);
        let small = ctx.font("FONT0002.FNT");
        let picker = Some(ctx.img(dfo_ui_panes::listpicker::PICKER_IMG));
        let mut w = PotionMakerWindow::new(Some(ctx.img(POTION_IMG)), picker);
        let cell = |stack| ItemCell { stack, ..ItemCell::default() };
        let v = PotionView {
            ingredients: [3, 1, 12, 2, 1, 5, 1].map(cell).to_vec(),
            cauldron: vec![cell(1); 3],
            name: "Potion of Healing".into(),
            gold: 850,
        };
        match layer {
            "box" => w.show_box(&[POTION_MIXED]),
            "picker" => w.open_recipes(RECIPES.map(String::from).to_vec()),
            _ => {}
        }
        let mut q = Quads::new();
        w.draw(&mut q, W as f64, H as f64, (&ctx.f3, &small), &v, &boxes);
        ctx.save(&name, &q)?;
    }
    Ok(())
}

fn teleport(ctx: &mut Ctx) -> R {
    use dfo_ui_panes::classic::teleport::*;
    for layer in ["main", "bare"] {
        let name = format!("teleport-{layer}");
        if !ctx.wants(&name) {
            continue;
        }
        let art = (layer == "main").then(|| ctx.img(TELEPORT_IMG));
        let w = TeleportPopUp { art, name: "Daggerfall".into() };
        let mut q = Quads::new();
        w.draw(&mut q, W as f64, H as f64, &ctx.f3);
        ctx.save(&name, &q)?;
    }
    Ok(())
}

fn loadclassic(ctx: &mut Ctx) -> R {
    use dfo_ui_panes::classic::loadclassic::*;
    if !ctx.wants("loadclassic") {
        return Ok(());
    }
    let slot = |n: &str| Some(SaveSlot { picture: None, name: n.into() });
    let slots = vec![slot("Before the Mages Guild"), None, slot("Wayrest"), None, slot("Privateer's Hold"), None];
    let mut w = LoadClassicWindow::new(Some(ctx.img(LOAD_CLASSIC_IMG)), slots);
    w.selected = Some(2);
    let mut q = Quads::new();
    w.draw(&mut q, W as f64, H as f64, Some(&ctx.f3));
    ctx.save("loadclassic", &q)
}

fn howmany(ctx: &mut Ctx) -> R {
    use dfo_ui_enhanced::sheet::Sheet;
    if !ctx.wants("howmany") {
        return Ok(());
    }
    let mut q = Quads::new();
    let v = ctx.view();
    let mut s: Sheet<()> = Sheet::new();
    dfo_ui_panes::classic::howmany::draw(&mut s, &v, (40.0, 40.0), 12, "3", false, ());
    s.draw(&ctx.kit, &ctx.fonts, &mut q);
    ctx.save("howmany", &q)
}
