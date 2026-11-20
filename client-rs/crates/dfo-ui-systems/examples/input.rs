//! `cargo run -p dfo-ui-systems --example input -- <out-dir>`: the touch layer over an empty frame, with the stick
//! thrown, the lock dot, the corner and the nav row of a classic window, written as `sysui-input-touch-v<N>.png`.
mod common;
use dfo_ui::Quads;
use dfo_ui_systems::input::Bindings;
use dfo_ui_systems::touch::{TouchConfig, TouchFrame, TouchMapper};

struct Keys;
impl Bindings for Keys {
    fn binding(&self, a: &str) -> Option<String> {
        Some(format!("Key{}", a.chars().next()?))
    }
    fn secondary_binding(&self, _: &str) -> Option<String> {
        None
    }
    fn axis_binding(&self, _: &str) -> Option<String> {
        None
    }
    fn joystick_ui(&self, _: &str) -> Option<String> {
        None
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = common::Shots::new()?;
    let tag = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let f = TouchFrame {
        width: common::W as f64,
        height: common::H as f64,
        classic_overlay: true,
        stick_runs: true,
        ..Default::default()
    };
    let mut m = TouchMapper::new(TouchConfig::default());
    m.touch_start(&Keys, &f, 1, 160.0, 420.0, 0.0);
    m.touch_move(&Keys, &f, 1, 200.0, 380.0, 40.0);
    m.set_lock_dot(Some((620.0, 260.0)));
    let mut q = Quads::new();
    m.draw(&mut q, &f, &shots.f3);
    shots.save(&format!("sysui-input-touch-{tag}"), &q)?;
    Ok(())
}
