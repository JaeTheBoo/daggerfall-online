//! The town sheet's own inputs on the held map (src/ui/town/townSheet.js, as src/ui/map's window drives a sheet):
//! the wheel zooms round the pointer, a left drag pans, the pointer names what is under it (`hoverLabel`), and F
//! (Find me) centres the player at street zoom (`findMe`).

use dfo_ui::text::{shadow_text, Label};
use dfo_ui::Quads;
use dfo_ui_world::heldmap::Stage;
use dfo_ui_world::town::sheet::{TownSheet, TownState, SCALE_MAX};
use dfo_ui_world::town::SheetView;

use super::{PCtx, PEv};

/// One wheel notch's zoom (inkMap.js's wheel step).
// CLIENT-DECIDES: 1.2 a notch; the JS zooms by the window's own wheel factor.
const ZOOM_STEP: f64 = 1.2;
/// The farthest out the sheet goes, against its fit.
const FIT_SHARE: f64 = 0.5;

#[derive(Default)]
pub struct SheetInput {
    /// The last pointer while the left button drags, window pixels.
    drag: Option<(f64, f64)>,
    /// `hoverLabel`'s answer at the pointer.
    pub hover: String,
}

impl SheetInput {
    /// The event on the sheet's paper; true when the sheet took it (the window then does not see it).
    pub fn input(
        &mut self,
        ev: &PEv,
        paper: Stage,
        sheet: &TownSheet,
        view: &mut SheetView,
        town: &dyn TownState,
    ) -> bool {
        let inside = |x: f64, y: f64| x >= paper.x && y >= paper.y && x < paper.x + paper.w && y < paper.y + paper.h;
        match *ev {
            PEv::Wheel { dy, x, y } if inside(x, y) && dy != 0.0 => {
                let (w, h) = sheet.size();
                let fit = (paper.w / w.max(1.0)).min(paper.h / h.max(1.0)) * FIT_SHARE;
                let k = if dy < 0.0 { ZOOM_STEP } else { 1.0 / ZOOM_STEP };
                let (px, py) = (x - paper.x, y - paper.y);
                let (mx, my) = view.to_map(px, py);
                let scale = (view.scale * k).clamp(fit, SCALE_MAX);
                *view = SheetView { ox: mx - px / scale, oy: my - py / scale, scale };
                true
            }
            PEv::Down { x, y, right: false, .. } if inside(x, y) => {
                self.drag = Some((x, y));
                false
            }
            PEv::Move { x, y, .. } => {
                if let Some((lx, ly)) = self.drag {
                    view.ox -= (x - lx) / view.scale;
                    view.oy -= (y - ly) / view.scale;
                    self.drag = Some((x, y));
                }
                self.hover =
                    if inside(x, y) { sheet.hover_label(x - paper.x, y - paper.y, town) } else { String::new() };
                self.drag.is_some()
            }
            PEv::Up { .. } | PEv::Lost => {
                self.drag = None;
                false
            }
            PEv::Key { code: "KeyF", .. } => {
                if let Some(v) = sheet.find_me((paper.w, paper.h), Some(view), town) {
                    *view = v;
                }
                true
            }
            _ => false,
        }
    }

    /// The hover line along the paper's foot.
    pub fn draw(&self, q: &mut Quads, c: &PCtx, paper: Stage) {
        if self.hover.is_empty() {
            return;
        }
        let at = dfo_ui::native::Metrics { s: 1.0, ox: paper.x, oy: paper.y };
        let y = paper.h - c.font.fnt.fixed_height as f64 - 4.0;
        shadow_text(q, c.font, &self.hover, at, 4.0, y, Label::default());
    }
}
