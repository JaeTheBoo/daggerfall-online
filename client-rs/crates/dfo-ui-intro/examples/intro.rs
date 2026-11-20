//! `cargo run -p dfo-ui-intro --example intro -- <out-dir> <version>`: the classic-canvas front screens with the JS
//! shot's state (client-rs/conformance/shots/uia/intro-*.js), drawn offscreen as `<out-dir>/uia-rs-intro-<screen>-<version>.png`.
//! Needs ARENA2.
mod common;

use common::Shots;
use dfo_ui::Quads;
use dfo_ui_intro::leveling::*;
use dfo_ui_intro::virtue::*;

/// The mod's rules as the shot's settings make them: at most three rows opened, five a row, luck two a point.
struct Rules;
impl VirtueRules for Rules {
    fn can_raise(&self, key: usize, d: &[i32; 8], purse: i32) -> bool {
        let opened = d.iter().filter(|&&v| v > 0).count();
        d[key] < 5 && purse >= self.offset(key) && (d[key] > 0 || opened < 3)
    }
    fn offset(&self, key: usize) -> i32 {
        if key == 7 {
            2
        } else {
            1
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let (w, h) = (common::W as f64, common::H as f64);

    let mut q = Quads::new();
    let mut s = LevelingChoice::new(
        leveling_options(LevelingSettings { attribute_points: 12, max_updatable_attribute: 3 }, false),
        false,
        None,
    );
    s.cursor = 1;
    s.draw(&mut q, &shots.f3, w, h);
    shots.save(&format!("uia-rs-intro-leveling-{v}"), &q)?;

    let mut q = Quads::new();
    let mut s = VirtueLevelUp::new(VirtueSheet {
        level: 5,
        stats: [50; 8],
        bar: 0,
        roll_up: 7,
        purse: 12,
        max_updatable: 3,
    });
    for a in ["plus", "plus", "down", "down", "confirm"] {
        s.input(&Rules, a);
    }
    s.draw(&mut q, &Rules, &shots.f3, w, h);
    shots.save(&format!("uia-rs-intro-virtue-{v}"), &q)?;
    Ok(())
}
