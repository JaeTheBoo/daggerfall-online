use dfo_ui::inventory::ItemCell;
use dfo_ui_panes::classic::potion::*;

fn view(n: usize, in_pot: usize) -> PotionView {
    PotionView {
        ingredients: vec![ItemCell::default(); n],
        cauldron: vec![ItemCell::default(); in_pot],
        ..PotionView::default()
    }
}

#[test]
fn grid_presses_add_and_remove() {
    let mut w = PotionMakerWindow::new(None, None);
    let v = view(20, 2);
    // the second ingredient button: list x 5 + 11 + 56, y 30
    assert_eq!(w.click(&v, 5.0 + 11.0 + 56.0 + 1.0, 31.0, 0.0), PotionIntent::Add(1));
    assert_eq!(w.click(&v, 221.0 + 56.0 + 1.0, 31.0, 0.0), PotionIntent::Remove(1));
    assert_eq!(w.click(&v, 221.0 + 1.0, 30.0 + 38.0 + 1.0, 0.0), PotionIntent::None, "slot 2 is empty");
    assert_eq!(w.click(&view(20, 8), 5.0 + 11.0 + 1.0, 31.0, 0.0), PotionIntent::None, "a full cauldron refuses");
}

#[test]
fn scroll_stops_at_the_last_full_page() {
    let mut w = PotionMakerWindow::new(None, None);
    let v = view(20, 0); // seven rows, four shown
    for _ in 0..5 {
        assert_eq!(w.click(&v, 6.0, 30.0 + 142.0 - 2.0, 0.0), PotionIntent::Click);
    }
    assert_eq!(w.scroll, 3);
    assert_eq!(w.click(&v, 5.0 + 11.0 + 1.0, 31.0, 0.0), PotionIntent::Add(9));
    w.click(&v, 6.0, 31.0, 0.0);
    assert_eq!(w.scroll, 2);
}

#[test]
fn keys_boxes_and_the_picker() {
    let mut w = PotionMakerWindow::new(None, None);
    assert_eq!(w.key_down("KeyM"), PotionIntent::Mix);
    w.show_box(&[POTION_MIXED]);
    assert_eq!(w.key_down("KeyE"), PotionIntent::None, "the box takes the key");
    assert_eq!(w.key_down("KeyE"), PotionIntent::Close);
    w.open_recipes(vec!["A".into(), "B".into()]);
    w.key_down("ArrowDown");
    assert_eq!(w.key_down("Enter"), PotionIntent::Pick(1));
    assert!(w.picker().is_none());
}
