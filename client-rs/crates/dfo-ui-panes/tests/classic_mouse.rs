use dfo_ui::controls::{ControlsIntent, ControlsState, KeyTint};
use dfo_ui_panes::classic::mouse::*;
use dfo_ui_panes::classic::popup::{row_button_rect, to_native, trough_rect, CONTINUE_RECT};

struct S;
impl ControlsState for S {
    fn label(&self, _: &str) -> String {
        "F9".into()
    }
    fn tint(&self, _: &str) -> KeyTint {
        KeyTint::Plain
    }
    fn is_bound(&self, a: &str) -> bool {
        a != "AutoRun"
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
        vec!["Remove?".into()]
    }
}

fn settings() -> MouseSettings {
    MouseSettings {
        smoothing_factor: 0.45,
        sensitivity: 2.0,
        swing_mode: 2,
        melee_detection: 0,
        checks: [false; 5],
        threshold: 0.1,
    }
}

fn centre(r: [f64; 4]) -> (f64, f64) {
    let [x, y, w, h] = to_native(r);
    (x + w / 2.0, y + h / 2.0)
}

#[test]
fn a_row_captures_and_binds() {
    let mut w = MouseControlsWindow::new(&settings());
    let (x, y) = centre(row_button_rect(210.0, 20.0));
    assert_eq!(w.click(&S, x, y, false, ""), ControlsIntent::Click);
    assert_eq!(w.capturing(), Some("QuickSave"));
    assert_eq!(
        w.key_down(&S, "KeyK", 0, Some('k'), false),
        ControlsIntent::Bind { action: "QuickSave", code: "KeyK".into() }
    );
}

#[test]
fn right_click_asks_and_y_removes_but_not_on_an_unbound_row() {
    let mut w = MouseControlsWindow::new(&settings());
    let (x, y) = centre(row_button_rect(20.0, 40.0));
    assert_eq!(w.click(&S, x, y, true, ""), ControlsIntent::Click);
    assert_eq!(w.key_down(&S, "KeyY", 0, None, false), ControlsIntent::None, "AutoRun is unbound: no prompt");
    let (x, y) = centre(row_button_rect(20.0, 20.0));
    w.click(&S, x, y, true, "");
    assert_eq!(w.key_down(&S, "KeyY", 0, None, true), ControlsIntent::None, "a repeat never answers");
    assert_eq!(w.key_down(&S, "KeyY", 0, None, false), ControlsIntent::Remove("Escape"));
}

#[test]
fn replace_offers_b_to_share() {
    let mut w = MouseControlsWindow::new(&settings());
    w.ask_replace("QuickLoad", "F9".into(), vec!["F9 is held".into()], true);
    assert_eq!(
        w.key_down(&S, "KeyB", 0, None, false),
        ControlsIntent::Share { action: "QuickLoad", code: "F9".into() }
    );
    assert_eq!(w.key_down(&S, "Escape", 0, None, false), ControlsIntent::Close, "the prompt is gone");
}

#[test]
fn threshold_field_types_and_values_read_back() {
    let mut w = MouseControlsWindow::new(&settings());
    assert_eq!(w.threshold_default, "0.1");
    assert_eq!(w.values().threshold, None, "an untouched field writes nothing");
    let (x, y) = centre([20.0, 100.0, 30.0, 6.0]);
    w.click(&S, x, y, false, "");
    for c in "2.5000".chars() {
        w.key_down(&S, "Digit", 0, Some(c), false);
    }
    assert_eq!(w.threshold, "2.500", "five characters at most");
    assert_eq!(w.key_down(&S, "Escape", 0, None, false), ControlsIntent::None, "Escape leaves the field");
    let v = w.values();
    assert_eq!(v.threshold, Some(1.0), "clamped to the range");
    assert_eq!(v.smoothing_factor, 0.0, "0.45 is no strength: None");
    assert_eq!((v.sensitivity, v.swing_mode), (2.0, 2));
    let (x, y) = centre(CONTINUE_RECT);
    assert_eq!(w.click(&S, x, y, false, ""), ControlsIntent::Close);
}

#[test]
fn slider_pages_drags_and_scrolls() {
    let mut w = MouseControlsWindow::new(&settings());
    let [x, y, _, h] = to_native(trough_rect(20.0, 70.0));
    w.click(&S, x + 69.0, y + h / 2.0, false, "");
    assert_eq!(w.sliders[1].index, 39);
    w.hover(x + 1.0, y + 1.0);
    w.wheel(-1);
    assert_eq!(w.sliders[1].index, 38);
    assert_eq!(try_parse_float(".5e1"), Some(5.0));
    assert_eq!(try_parse_float("1."), Some(1.0));
    assert_eq!(try_parse_float("."), None);
    assert_eq!(try_parse_float("1e"), None);
}
