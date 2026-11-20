use dfo_ui_panes::classic::joystick::*;
use dfo_ui_panes::classic::popup::{row_button_rect, to_native, CONTINUE_RECT};

struct S(bool);
impl JoyState for S {
    fn label(&self, _: &str) -> String {
        String::new()
    }
    fn dupe(&self, _: &str) -> bool {
        !self.0
    }
    fn dupes_ok(&self) -> bool {
        self.0
    }
}

fn centre(r: [f64; 4]) -> (f64, f64) {
    let [x, y, w, h] = to_native(r);
    (x + w / 2.0, y + h / 2.0)
}

fn win() -> JoystickControlsWindow {
    JoystickControlsWindow::new(&JoySettings { enable: false, sliders: [1.5, 2.0, 0.8, 0.2], invert: [false; 4] })
}

#[test]
fn rows_capture_an_axis_or_a_key() {
    let mut w = win();
    let (x, y) = centre(row_button_rect(115.0, 80.0));
    assert_eq!(w.click(&S(true), x, y), JoyIntent::Click);
    assert_eq!(w.capturing(), Some(("CameraVertical", true)));
    assert_eq!(
        w.key_down(&S(true), "Axis3"),
        JoyIntent::Bind { action: "CameraVertical", code: "Axis3".into(), axis: true }
    );
    let (x, y) = centre(row_button_rect(210.0, 100.0));
    w.click(&S(true), x, y);
    assert_eq!(w.key_down(&S(true), "Escape"), JoyIntent::Bind { action: "Back", code: "Escape".into(), axis: false });
}

#[test]
fn dupes_hold_the_window_until_any_key() {
    let mut w = win();
    let (x, y) = centre(CONTINUE_RECT);
    assert_eq!(w.click(&S(false), x, y), JoyIntent::Click, "the multiple box opens");
    assert_eq!(w.key_down(&S(false), "Escape"), JoyIntent::None, "any key closes the box only");
    assert_eq!(w.key_down(&S(true), "Escape"), JoyIntent::Close);
}

#[test]
fn boxes_and_values() {
    let mut w = win();
    let v = w.values();
    assert_eq!(v.sliders, [1.5, 2.0, 0.8, 0.2]);
    // the art-sized hit rect before a draw measured the label
    let (x, y) = centre([20.0, 20.0, 7.0, 7.0]);
    assert_eq!(w.click(&S(true), x, y), JoyIntent::Enable(true));
    let (x, y) = centre([63.0, 100.0, 7.0, 7.0]);
    w.click(&S(true), x, y);
    assert_eq!(w.values().invert, [false, true, false, false]);
}
