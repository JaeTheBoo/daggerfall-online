//! The gamepad and touch layers: dfo-ui-systems' mappers, fed this client's bindings, answering the same requests
//! the keyboard and mouse make ([`dfo_ui_systems::input::InputRequest`]).
//!
//! The platform pads come through gilrs (feature `gamepad`, [`Backend`]): each frame their state is read into
//! `snapshots` in the standard layout the JS's Gamepad API gives; touch comes from winit's touch events. The pad's
//! cursor, its focus steps over a window's controls ([`focus_step`]), the crossbar and the haptics are the host's.

use dfo_ui_systems::gamepad::PadButton;
use dfo_ui_systems::gamepad::{pick_pad, ControllerSettings, GamepadMapper, PadFrame, PadSnapshot};
use dfo_ui_systems::input::{Bindings as PadBindings, Dir, InputRequest};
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
    /// The crossbar set the pad holds (0 LB, 1 RB), for the hotbar's draw.
    pub crossbar_set: Option<usize>,
    #[cfg(feature = "gamepad")]
    backend: Option<Backend>,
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
    /// Read the platform pads into `snapshots` (without the `gamepad` feature there are none to read).
    pub fn poll(&mut self) {
        #[cfg(feature = "gamepad")]
        {
            let b = self.backend.get_or_insert_with(Backend::new);
            self.snapshots = b.read();
        }
    }

    /// One frame of the pad: what it asks for. `plus` the Enhanced Plus controller layer (the crossbar); `targets`
    /// the window's controls the cursor is pulled toward.
    pub fn tick(
        &mut self,
        dt: f64,
        binds: &Bindings,
        overlay: bool,
        (w, h): (u32, u32),
        plus: bool,
        targets: Vec<[f64; 4]>,
    ) -> Vec<InputRequest> {
        let mut out = Vec::new();
        let pad = pick_pad(&self.snapshots);
        if pad.is_none() && self.snapshots.is_empty() {
            return out;
        }
        let frame = PadFrame {
            settings: ControllerSettings::default(),
            overlay,
            canvas: [0.0, 0.0, w as f64, h as f64],
            plus,
            crossbar: plus,
            pull_targets: targets,
            ..PadFrame::default()
        };
        self.gamepad.tick(dt, pad, &frame, &Binds(binds), &mut out);
        out
    }

    /// A short rumble on the pads that have one.
    pub fn haptic(&mut self, ms: u32) {
        #[cfg(feature = "gamepad")]
        if let Some(b) = self.backend.as_mut() {
            b.rumble(ms);
        }
        let _ = ms;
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

/// gilrs's buttons in the standard Gamepad layout's order (A, B, X, Y, LB, RB, LT, RT, Back, Start, the sticks'
/// presses, the d-pad, Guide).
#[cfg_attr(not(feature = "gamepad"), allow(dead_code))]
pub const STANDARD_BUTTONS: usize = 17;

/// One pad's reading in the standard layout: `buttons` pressed and value, `axes` the sticks x, y, x, y with up
/// positive as gilrs gives them (the standard layout's y runs down).
#[cfg_attr(not(feature = "gamepad"), allow(dead_code))]
pub fn snapshot_of(id: String, buttons: [(bool, f32); STANDARD_BUTTONS], axes: [f32; 4]) -> PadSnapshot {
    let [lx, ly, rx, ry] = axes.map(f64::from);
    PadSnapshot {
        id,
        mapping: "standard".into(),
        connected: true,
        axes: vec![lx, -ly, rx, -ry],
        buttons: buttons.iter().map(|&(pressed, value)| PadButton { pressed, value: value as f64 }).collect(),
    }
}

/// The pad's focus step: the nearest control's centre from `from` in direction `dir` (a cone of 45 degrees each
/// side, the distance along the way weighted less than across it), or None.
pub fn focus_step(targets: &[[f64; 4]], (x, y): (f64, f64), dir: Dir) -> Option<(f64, f64)> {
    let (ux, uy) = match dir {
        Dir::Up => (0.0, -1.0),
        Dir::Down => (0.0, 1.0),
        Dir::Left => (-1.0, 0.0),
        Dir::Right => (1.0, 0.0),
    };
    targets
        .iter()
        .map(|r| (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
        .filter_map(|(cx, cy)| {
            let (dx, dy) = (cx - x, cy - y);
            let along = dx * ux + dy * uy;
            let across = (dx * uy - dy * ux).abs();
            (along > 1.0 && across <= along).then_some((along + across * 2.0, (cx, cy)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

/// The platform pads through gilrs.
#[cfg(feature = "gamepad")]
pub struct Backend {
    gilrs: Option<gilrs::Gilrs>,
}

#[cfg(feature = "gamepad")]
impl Backend {
    fn new() -> Backend {
        let gilrs = gilrs::Gilrs::new().map_err(|e| eprintln!("dfo-app: no gamepads ({e})")).ok();
        Backend { gilrs }
    }

    /// The pads connected now, the events drained so the state is this frame's.
    fn read(&mut self) -> Vec<PadSnapshot> {
        use gilrs::{Axis, Button as B};
        const ORDER: [B; STANDARD_BUTTONS] = [
            B::South,
            B::East,
            B::West,
            B::North,
            B::LeftTrigger,
            B::RightTrigger,
            B::LeftTrigger2,
            B::RightTrigger2,
            B::Select,
            B::Start,
            B::LeftThumb,
            B::RightThumb,
            B::DPadUp,
            B::DPadDown,
            B::DPadLeft,
            B::DPadRight,
            B::Mode,
        ];
        let Some(g) = self.gilrs.as_mut() else { return Vec::new() };
        while g.next_event().is_some() {}
        g.gamepads()
            .map(|(id, pad)| {
                let buttons = ORDER.map(|b| (pad.is_pressed(b), pad.button_data(b).map_or(0.0, |d| d.value())));
                let axes =
                    [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY].map(|a| pad.value(a));
                snapshot_of(format!("{} ({id})", pad.name()), buttons, axes)
            })
            .collect()
    }

    /// Both motors for `ms` on every pad that rumbles.
    fn rumble(&mut self, ms: u32) {
        use gilrs::ff::{BaseEffect, BaseEffectType, EffectBuilder, Replay, Ticks};
        let Some(g) = self.gilrs.as_mut() else { return };
        let pads: Vec<_> = g.gamepads().filter(|(_, p)| p.is_ff_supported()).map(|(id, _)| id).collect();
        if pads.is_empty() {
            return;
        }
        let play = Replay { play_for: Ticks::from_ms(ms), ..Default::default() };
        let effect = EffectBuilder::new()
            .add_effect(BaseEffect {
                kind: BaseEffectType::Strong { magnitude: 40_000 },
                scheduling: play,
                ..Default::default()
            })
            .add_effect(BaseEffect {
                kind: BaseEffectType::Weak { magnitude: 40_000 },
                scheduling: play,
                ..Default::default()
            })
            .gamepads(&pads)
            .finish(g);
        if let Err(e) = effect.and_then(|e| e.play()) {
            eprintln!("dfo-app: the rumble did not play ({e})");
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
        assert!(Pads::default().tick(0.016, &b, false, (960, 600), false, Vec::new()).is_empty());
    }

    #[test]
    fn a_pad_reads_as_the_standard_layout_and_its_south_button_is_the_jump() {
        let mut buttons = [(false, 0.0); STANDARD_BUTTONS];
        buttons[0] = (true, 1.0);
        let snap = snapshot_of("pad".into(), buttons, [0.0, 1.0, 0.5, 0.0]);
        assert_eq!(snap.axes, [0.0, -1.0, 0.5, -0.0], "a stick pushed up reads up (negative) in the standard layout");
        let mut p = Pads { snapshots: vec![snap], ..Pads::default() };
        let b = Bindings::defaults();
        let out = p.tick(0.016, &b, false, (960, 600), false, Vec::new());
        assert!(!out.is_empty(), "the held stick and the pressed button ask for something");
    }

    #[test]
    fn a_focus_step_finds_the_next_control_that_way() {
        let t = [[100.0, 100.0, 20.0, 20.0], [300.0, 110.0, 20.0, 20.0], [100.0, 300.0, 20.0, 20.0]];
        assert_eq!(focus_step(&t, (110.0, 110.0), Dir::Right), Some((310.0, 120.0)));
        assert_eq!(focus_step(&t, (110.0, 110.0), Dir::Down), Some((110.0, 310.0)));
        assert_eq!(focus_step(&t, (110.0, 110.0), Dir::Left), None);
    }
}
