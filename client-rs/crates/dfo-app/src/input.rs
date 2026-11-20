//! Keys and the mouse turned into [`Intent`]s, with the JS's default bindings (src/systems/inputActions.js
//! DEFAULT_BINDINGS). Held keys are read once a tick; a press is an intent once, on the tick it falls in.
//! The look is the client's own (it turns the camera at once) and is sent each tick as a request.

use std::collections::HashSet;

use dfo_intent::{Intent, MoveKeys};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// A key or a mouse button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    Key(KeyCode),
    Mouse(MouseButton),
}

/// What a held key does while it is down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    Run,
    TurnLeft,
    TurnRight,
    LookUp,
    LookDown,
}

/// What a binding does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Hold(Hold),
    Press(Intent),
    /// CenterView: level the look.
    CenterView,
}

use Button::{Key, Mouse};
use KeyCode as K;

/// DEFAULT_BINDINGS' actions this client sends. The keys that open a screen (Escape, F5, F6, Backspace, L, N, M, V)
/// are screens.rs's OPENERS: CastSpell's Backspace opens the spellbook, whose pick readies the spell.
pub const BINDINGS: &[(Button, Action)] = &[
    (Key(K::KeyW), Action::Hold(Hold::Forward)),
    (Key(K::KeyS), Action::Hold(Hold::Back)),
    (Key(K::KeyA), Action::Hold(Hold::Left)),
    (Key(K::KeyD), Action::Hold(Hold::Right)),
    (Key(K::ArrowLeft), Action::Hold(Hold::TurnLeft)),
    (Key(K::ArrowRight), Action::Hold(Hold::TurnRight)),
    (Key(K::PageUp), Action::Hold(Hold::Up)),
    (Key(K::PageDown), Action::Hold(Hold::Down)),
    (Key(K::ShiftLeft), Action::Hold(Hold::Run)),
    (Key(K::Insert), Action::Hold(Hold::LookUp)),
    (Key(K::Delete), Action::Hold(Hold::LookDown)),
    (Key(K::Home), Action::CenterView),
    (Key(K::Space), Action::Press(Intent::Jump)),
    (Key(K::KeyC), Action::Press(Intent::Crouch)),
    (Key(K::KeyR), Action::Press(Intent::Rest)),
    (Key(K::KeyT), Action::Press(Intent::Transport)),
    (Key(K::KeyQ), Action::Press(Intent::RecastSpell)),
    (Key(K::Backquote), Action::Press(Intent::AbortSpell)),
    (Key(K::KeyU), Action::Press(Intent::UseMagicItem)),
    (Key(K::KeyZ), Action::Press(Intent::ReadyWeapon)),
    (Mouse(MouseButton::Right), Action::Press(Intent::Attack)),
    (Key(K::KeyH), Action::Press(Intent::SwitchHand)),
    (Mouse(MouseButton::Left), Action::Press(Intent::Activate)),
    (Key(K::KeyE), Action::Press(Intent::Interact)),
    (Key(K::Digit1), Action::Press(Intent::Hotbar(1))),
    (Key(K::Digit2), Action::Press(Intent::Hotbar(2))),
    (Key(K::Digit3), Action::Press(Intent::Hotbar(3))),
    (Key(K::Digit4), Action::Press(Intent::Hotbar(4))),
    (Key(K::Digit5), Action::Press(Intent::Hotbar(5))),
    (Key(K::Digit6), Action::Press(Intent::Hotbar(6))),
    (Key(K::Digit7), Action::Press(Intent::Hotbar(7))),
    (Key(K::Digit8), Action::Press(Intent::Hotbar(8))),
    (Key(K::Digit9), Action::Press(Intent::Hotbar(9))),
    (Key(K::Digit0), Action::Press(Intent::Hotbar(10))),
];

/// Radians a pixel of mouse travel.
pub const TURN: f32 = 0.0025;
/// Radians a second a held look key turns.
// shortcut: a fixed rate, not the JS's keyboardLookRate (the look-speed setting); read it when settings are ported.
pub const KEY_TURN: f32 = 1.5;
/// The look's pitch stops short of straight up and down.
pub const PITCH_LIMIT: f32 = 1.55;

/// The input of the ticks so far.
pub struct Input {
    down: HashSet<Button>,
    held: HashSet<Hold>,
    presses: Vec<Intent>,
    pub yaw: f32,
    pub pitch: f32,
}

impl Input {
    pub fn new(yaw: f32, pitch: f32) -> Input {
        Input { down: HashSet::new(), held: HashSet::new(), presses: Vec::new(), yaw, pitch }
    }

    /// A key or button went down or up. A held key's repeats are no new press.
    pub fn button(&mut self, b: Button, down: bool) {
        let fresh = if down {
            self.down.insert(b)
        } else {
            self.down.remove(&b);
            false
        };
        let Some((_, action)) = BINDINGS.iter().find(|(k, _)| *k == b) else { return };
        match *action {
            Action::Hold(h) if down => {
                self.held.insert(h);
            }
            Action::Hold(h) => {
                self.held.remove(&h);
            }
            Action::Press(i) if fresh => self.presses.push(i),
            Action::CenterView if fresh => self.pitch = 0.0,
            _ => {}
        }
    }

    /// The mouse moved while captured: mat4.js's handedness law, yaw += dx turns right; the mouse up looks up.
    pub fn mouse(&mut self, dx: f64, dy: f64) {
        self.turn(dx as f32 * TURN, -dy as f32 * TURN);
    }

    fn turn(&mut self, yaw: f32, pitch: f32) {
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    /// Once a frame: the held look keys turn the view over `dt` seconds.
    pub fn frame(&mut self, dt: f32) {
        let axis = |plus: Hold, minus: Hold| {
            self.held.contains(&plus) as i32 as f32 - self.held.contains(&minus) as i32 as f32
        };
        let (yaw, pitch) = (axis(Hold::TurnRight, Hold::TurnLeft), axis(Hold::LookUp, Hold::LookDown));
        self.turn(yaw * KEY_TURN * dt, pitch * KEY_TURN * dt);
    }

    /// A request from a screen, sent with the next tick's presses.
    pub fn push(&mut self, i: Intent) {
        self.presses.push(i);
    }

    /// Everything up: the window lost focus.
    pub fn release_all(&mut self) {
        self.down.clear();
        self.held.clear();
    }

    /// This tick's intents: the presses in order, then the held movement keys and the look.
    pub fn take_tick(&mut self) -> Vec<Intent> {
        let h = |k: Hold| self.held.contains(&k);
        let keys = MoveKeys {
            forward: h(Hold::Forward),
            back: h(Hold::Back),
            left: h(Hold::Left),
            right: h(Hold::Right),
            up: h(Hold::Up),
            down: h(Hold::Down),
            run: h(Hold::Run),
        };
        let mut out = std::mem::take(&mut self.presses);
        out.push(Intent::Move(keys));
        out.push(Intent::Look { yaw: self.yaw, pitch: self.pitch });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moves(intents: &[Intent]) -> MoveKeys {
        intents
            .iter()
            .find_map(|i| match i {
                Intent::Move(m) => Some(*m),
                _ => None,
            })
            .expect("a Move each tick")
    }

    #[test]
    fn the_js_defaults_bind_wasd_space_e_and_the_mouse() {
        let find = |b| BINDINGS.iter().find(|(k, _)| *k == b).map(|(_, a)| *a);
        assert_eq!(find(Key(K::KeyW)), Some(Action::Hold(Hold::Forward)));
        assert_eq!(find(Key(K::Space)), Some(Action::Press(Intent::Jump)));
        assert_eq!(find(Key(K::KeyE)), Some(Action::Press(Intent::Interact)));
        assert_eq!(find(Mouse(MouseButton::Left)), Some(Action::Press(Intent::Activate)));
        assert_eq!(find(Mouse(MouseButton::Right)), Some(Action::Press(Intent::Attack)));
        assert_eq!(find(Key(K::Escape)), None, "Escape opens the pause window");
        let mut seen = HashSet::new();
        assert!(BINDINGS.iter().all(|(b, _)| seen.insert(*b)), "one action a button");
    }

    #[test]
    fn held_keys_last_while_down_and_presses_come_once() {
        let mut i = Input::new(0.0, 0.0);
        i.button(Key(K::KeyW), true);
        i.button(Key(K::Space), true);
        i.button(Key(K::Space), true); // the OS's key repeat
        let t = i.take_tick();
        assert!(moves(&t).forward);
        assert_eq!(t.iter().filter(|x| **x == Intent::Jump).count(), 1);
        // Still held next tick, but no second jump.
        let t = i.take_tick();
        assert!(moves(&t).forward);
        assert!(!t.contains(&Intent::Jump));
        // A tap inside one tick still reaches it.
        i.button(Key(K::KeyE), true);
        i.button(Key(K::KeyE), false);
        i.button(Key(K::KeyW), false);
        let t = i.take_tick();
        assert!(t.contains(&Intent::Interact) && !moves(&t).forward);
    }

    #[test]
    fn the_look_turns_at_once_and_is_sent_each_tick() {
        let mut i = Input::new(0.0, 0.0);
        i.mouse(400.0, -100.0);
        assert!((i.yaw - 1.0).abs() < 1e-6 && (i.pitch - 0.25).abs() < 1e-6);
        i.mouse(0.0, -10_000.0);
        assert_eq!(i.pitch, PITCH_LIMIT);
        i.button(Key(K::Home), true);
        assert_eq!(i.pitch, 0.0);
        i.button(Key(K::ArrowLeft), true);
        i.frame(1.0);
        assert!((i.yaw - (1.0 - KEY_TURN)).abs() < 1e-6);
        assert!(i.take_tick().contains(&Intent::Look { yaw: i.yaw, pitch: 0.0 }));
        i.release_all();
        i.frame(1.0);
        assert!((i.yaw - (1.0 - KEY_TURN)).abs() < 1e-6, "nothing held after focus is lost");
    }
}
