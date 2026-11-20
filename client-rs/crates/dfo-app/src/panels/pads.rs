//! The gamepad and touch layers: dfo-ui-systems' mappers, fed this client's bindings, answering the same requests
//! the keyboard and mouse make ([`dfo_ui_systems::input::InputRequest`]).
//!
//! The app has no platform pad backend yet (no gamepad crate in the workspace), so `snapshots` is the pad list the
//! host would read each frame; touch comes from winit's touch events.

use dfo_ui_systems::gamepad::{pick_pad, ControllerSettings, GamepadMapper, PadFrame, PadSnapshot};
use dfo_ui_systems::input::{Bindings as PadBindings, InputRequest};
use dfo_ui_systems::touch::{TouchConfig, TouchFrame, TouchMapper};

use crate::bindings::Bindings;

/// The two layers.
#[derive(Default)]
pub struct Pads {
    pub gamepad: GamepadMapper,
    /// The touch layer, made at the first touch (a desktop with no touch screen never has one).
    pub touch: Option<TouchMapper>,
    /// The pads connected now, as the host reads them each frame.
    pub snapshots: Vec<PadSnapshot>,
}

/// `getBinding`'s reads over this client's two dicts.
struct Binds<'a>(&'a Bindings);

impl PadBindings for Binds<'_> {
    fn binding(&self, action: &str) -> Option<String> {
        self.0.dicts.iter().find_map(|d| d.keys.get(action).cloned())
    }
    fn secondary_binding(&self, action: &str) -> Option<String> {
        self.0.dicts[1].keys.get(action).cloned()
    }
    // shortcut: this client's bindings keep no axis or pad-UI rows yet, so the pad reads its own defaults.
    fn axis_binding(&self, _axis_action: &str) -> Option<String> {
        None
    }
    fn joystick_ui(&self, _ui: &str) -> Option<String> {
        None
    }
}

impl Pads {
    /// One frame of the pad: what it asks for.
    pub fn tick(&mut self, dt: f64, binds: &Bindings, overlay: bool, (w, h): (u32, u32)) -> Vec<InputRequest> {
        let mut out = Vec::new();
        let pad = pick_pad(&self.snapshots);
        if pad.is_none() && self.snapshots.is_empty() {
            return out;
        }
        let frame = PadFrame {
            settings: ControllerSettings::default(),
            overlay,
            canvas: [0.0, 0.0, w as f64, h as f64],
            ..PadFrame::default()
        };
        self.gamepad.tick(dt, pad, &frame, &Binds(binds), &mut out);
        out
    }

    /// A finger: `phase` 0 start, 1 move, 2 end, 3 cancel; `t` in ms.
    #[allow(clippy::too_many_arguments)]
    pub fn touch(
        &mut self,
        binds: &Bindings,
        phase: u8,
        id: i64,
        (x, y): (f64, f64),
        t: f64,
        paused: bool,
        (w, h): (u32, u32),
    ) -> Vec<InputRequest> {
        let f = TouchFrame { width: w as f64, height: h as f64, paused, stick_runs: true, ..TouchFrame::default() };
        let b = Binds(binds);
        let m = self.touch.get_or_insert_with(|| TouchMapper::new(TouchConfig::default()));
        match phase {
            0 => m.touch_start(&b, &f, id, x, y, t),
            1 => m.touch_move(&b, &f, id, x, y, t),
            _ => m.touch_end(&b, &f, id, t, phase == 3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pads_read_the_clients_bindings() {
        let b = Bindings::defaults();
        let pb = Binds(&b);
        assert_eq!(pb.binding("MoveForwards").as_deref(), Some("KeyW"));
        assert_eq!(pb.secondary_binding("MoveForwards"), None);
        // No pad connected: no requests.
        assert!(Pads::default().tick(0.016, &b, false, (960, 600)).is_empty());
    }
}
