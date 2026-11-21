//! The jungle's air (src/scenes/jungleHost.js `haze`): the jungle field's depth under the eye, stepped through
//! dfo-hosts' JungleView each outdoor frame. The haze's and the canopy's laws are dfo-terrain's and dfo-scene's.

use dfo_hosts::land::jungle::{HazeIn, JungleView, Where};
use dfo_hosts::land::jungle_floor::Floor;
use dfo_terrain::jungle::region::{jungle_depth_at, jungle_nine, JungleField};

use super::{HostFrame, HostOut};

/// BAY-OWN: Bantha's jungle is the Bay map's own area (src/world/jungle/jungleRegion.js jungleFieldOf).
const BAY_W: i32 = 1000;
const BAY_H: i32 = 500;

/// The jungle host: its field, made at the first outdoor frame, and the view eased between frames.
#[derive(Default)]
pub struct JungleHost {
    field: Option<JungleField>,
    pub view: Option<JungleView>,
    /// The jungle's floor (src/scenes/jungleFloorHost.js): asked the first time the jungle comes near the eye.
    pub floor: Floor,
}

impl JungleHost {
    /// How deep in the jungle a placed point stands (jungleNine and jungleDepthAt), None outside its field.
    pub fn depth(&mut self, at: Where) -> Option<f64> {
        let field = self.field.get_or_insert_with(|| JungleField::bantha(BAY_W, BAY_H));
        let nine = jungle_nine(field, at.px, at.py)?;
        Some(jungle_depth_at(at.px, at.py, &nine, at.lx, at.lz))
    }

    /// world.js's `jungle.haze(...)`: off the enhanced lane, with the Bantha switch off, or indoors nothing stands.
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        // src/scenes/shared.js jungleOn (banthaJungle, initial on) and jungleHazeOn (only the page's door)
        if !f.enhanced || !f.pref("pref:banthaJungle", true) || !f.outside {
            return;
        }
        let Some(at) = f.where_at(f.eye[0], f.eye[2]) else { return };
        let depth = self.depth(at);
        // outhosts: jungleFloorHost.js update's gate, the eye within JUNGLE_FLOOR.near of the jungle's line
        if self.floor.should_make(depth.unwrap_or(f64::NEG_INFINITY)) {
            // shortcut: the grass pass (world/frame.rs) has no second field to pair, so the floor stands unpaired and
            // claims nothing; its archive 500 art and field wait on that pass.
            self.floor = Floor::Ready { paired: false };
        }
        let ground = f.ground_at(f.eye[0], f.eye[2]).unwrap_or(f.eye[1]);
        // shortcut: no canopy field (Valenwood's zoneAt is the Tamriel biomes', not ported), so canopy off
        let view = self.view.get_or_insert_with(|| JungleView::new(true, false));
        out.haze = Some(view.frame(&HazeIn {
            fog_color: f.fog,
            fog_factor: None,
            eye: f.eye,
            focus: f.eye,
            eye_at: at,
            focus_at: at,
            dt: f.dt,
            minute: f64::from(f.view.minute),
            weather: &f.view.weather,
            wind: None,
            depth,
            canopy_depth: None,
            over_ground: f.eye[1] - ground,
            ground_under: ground,
            cy: 0.0,
        }));
    }
}
