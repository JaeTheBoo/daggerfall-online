//! Skyrim's aurora (src/scenes/auroraHost.js `use` and `draw`): dfo-hosts' AuroraView eased each frame and its dome
//! draw handed out. The place's want (src/world/tamriel/skyrimAurora.js auroraSky and auroraDark) is not ported, so
//! only the page's door (`?aurora=`, the offline `--host aurora`) shows one.

use dfo_hosts::land::aurora::{AuroraView, Door, Want, HANG_NORTH};

use super::{HostFrame, HostOut};

#[derive(Default)]
pub struct AuroraHost {
    /// The page's `?aurora=` word (None: the place and the hour decide).
    pub door: Option<Door>,
    view: Option<AuroraView>,
}

impl AuroraHost {
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        if !f.enhanced {
            return;
        }
        if self.view.as_ref().is_none_or(|v| v.fixed.is_none() && self.door.is_some()) {
            self.view = AuroraView::new(self.door, HANG_NORTH);
        }
        let Some(v) = &mut self.view else { return };
        // shortcut: no place's want and a dark of 0 (auroraSky/auroraDark not ported); a fixed door ignores both
        let minute = f64::from(f.view.minute);
        v.step(minute, Want { weight: 0.0, hang: HANG_NORTH }, 0.0, f.wall_ms, minute, HANG_NORTH);
        // shortcut: no aurora pass in dfo-render, so the draw is asked as if one stood and handed out held
        out.aurora = v.draw(if f.outside { 1.0 } else { 0.0 }, true);
    }
}
