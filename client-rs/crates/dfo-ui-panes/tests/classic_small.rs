use dfo_ui_panes::classic::loadclassic::*;
use dfo_ui_panes::classic::teleport::*;

#[test]
fn teleport_answers_yes_no_and_swallows_the_rest() {
    let w = TeleportPopUp { art: None, name: "Daggerfall".into() };
    assert_eq!(w.key_down("Enter"), TeleportIntent::Teleport);
    assert_eq!(w.key_down("KeyE"), TeleportIntent::Exit);
    assert_eq!(w.click(75.0 + 5.0, 72.0 + 40.0), TeleportIntent::Teleport);
    assert_eq!(w.click(75.0 + 120.0, 72.0 + 40.0), TeleportIntent::Exit);
    assert_eq!(w.click(10.0, 10.0), TeleportIntent::None);
}

#[test]
fn load_selects_loads_and_skips_empty_slots() {
    let slot = Some(SaveSlot::default());
    let mut w = LoadClassicWindow::new(None, vec![None, slot.clone(), None, slot, None, None]);
    assert_eq!(w.selected, Some(1), "the first mounted slot");
    let px = |x: f64, y: f64| (x * 3.0, y * 3.0);
    let (x, y) = px(41.0, 5.0);
    assert_eq!(w.click(960.0, 600.0, x, y, false), None, "slot 0 is unmounted");
    let (x, y) = px(201.0, 5.0);
    assert_eq!(w.click(960.0, 600.0, x, y, false), Some(LoadIntent::Select(3)));
    let (x, y) = px(127.0, 6.0);
    assert_eq!(w.click(960.0, 600.0, x, y, false), Some(LoadIntent::Load(3)));
    let (x, y) = px(201.0, 5.0);
    assert_eq!(w.click(960.0, 600.0, x, y, true), Some(LoadIntent::Load(3)));
    let (x, y) = px(134.0, 151.0);
    assert_eq!(w.click(960.0, 600.0, x, y, false), Some(LoadIntent::Exit));
}
