//! Keys and the mouse turned into [`Intent`]s through the player's [`Bindings`] (the JS's DEFAULT_BINDINGS until
//! the controls window changes them). Held keys are read once a tick; a press is an intent once, on the tick it falls in.
//! The look is the client's own (it turns the camera at once) and is sent each tick as a request.

use std::collections::HashSet;

use dfo_intent::{Intent, MoveKeys};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use crate::bindings::Bindings;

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
    Sneak,
    TurnLeft,
    TurnRight,
    LookUp,
    LookDown,
}

/// What a binding does.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Hold(Hold),
    Press(Intent),
    /// CenterView: level the look.
    CenterView,
    /// StealMode, GrabMode, InfoMode, TalkMode: the interaction mode a press works in.
    Mode(Mode),
}

/// The interaction mode (src/player/interactionMode.js, default Grab): Steal picks a locked door; the others refuse it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Steal,
    #[default]
    Grab,
    Info,
    Talk,
}

impl Mode {
    /// interactionModeText: the HUD's line for the mode taken.
    pub fn line(self) -> String {
        let word = match self {
            Mode::Steal => "steal",
            Mode::Grab => "grab",
            Mode::Info => "info",
            Mode::Talk => "dialogue",
        };
        format!("Interaction is now in {word} mode.")
    }

    /// The motor's PlayerActivate mode (src/player/interactionMode.js) for the hosts that read it.
    pub fn motor(self) -> dfo_motor::camera::interaction::Mode {
        use dfo_motor::camera::interaction::Mode as M;
        match self {
            Mode::Steal => M::Steal,
            Mode::Grab => M::Grab,
            Mode::Info => M::Info,
            Mode::Talk => M::Dialogue,
        }
    }
}

/// What each of this client's actions does, by its src/systems/inputActions.js name; the keys are [`Bindings`]'. The actions
/// that open a screen (Escape, CharacterSheet, Inventory, CastSpell, LogBook, NoteBook, AutoMap, TravelMap,
/// SocialInteract) are screens.rs's: CastSpell opens the spellbook, whose pick readies the spell.
pub fn action_of(name: &str) -> Option<Action> {
    let hold = |h| Some(Action::Hold(h));
    let press = |i| Some(Action::Press(i));
    match name {
        "MoveForwards" => hold(Hold::Forward),
        "MoveBackwards" => hold(Hold::Back),
        "MoveLeft" => hold(Hold::Left),
        "MoveRight" => hold(Hold::Right),
        "TurnLeft" => hold(Hold::TurnLeft),
        "TurnRight" => hold(Hold::TurnRight),
        "FloatUp" => hold(Hold::Up),
        "FloatDown" => hold(Hold::Down),
        "Run" => hold(Hold::Run),
        "Sneak" => hold(Hold::Sneak),
        "LookUp" => hold(Hold::LookUp),
        "LookDown" => hold(Hold::LookDown),
        "CenterView" => Some(Action::CenterView),
        "StealMode" => Some(Action::Mode(Mode::Steal)),
        "GrabMode" => Some(Action::Mode(Mode::Grab)),
        "InfoMode" => Some(Action::Mode(Mode::Info)),
        "TalkMode" => Some(Action::Mode(Mode::Talk)),
        "Jump" => press(Intent::Jump),
        "Crouch" => press(Intent::Crouch),
        "Rest" => press(Intent::Rest),
        "Transport" => press(Intent::Transport),
        "RecastSpell" => press(Intent::RecastSpell),
        "AbortSpell" => press(Intent::AbortSpell),
        "UseMagicItem" => press(Intent::UseMagicItem),
        "ReadyWeapon" => press(Intent::ReadyWeapon),
        "SwingWeapon" => press(Intent::Attack),
        "SwitchHand" => press(Intent::SwitchHand),
        "ActivateCenterObject" => press(Intent::Activate),
        "Interact" => press(Intent::Interact),
        "QuickUse1" => press(Intent::Hotbar(1)),
        "QuickUse2" => press(Intent::Hotbar(2)),
        "QuickSpell" => press(Intent::Hotbar(3)),
        "QuickOffHand" => press(Intent::Hotbar(4)),
        _ => name.strip_prefix("Hotbar").and_then(|n| n.parse().ok()).and_then(|n| press(Intent::Hotbar(n))),
    }
}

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
    /// Walk mode latched (host/walk.rs): the motor walks as if Sneak were held.
    pub walk: bool,
    /// The interaction mode, and whether it changed since the HUD last said it.
    pub mode: Mode,
    pub mode_changed: bool,
}

impl Input {
    pub fn new(yaw: f32, pitch: f32) -> Input {
        Input {
            down: HashSet::new(),
            held: HashSet::new(),
            presses: Vec::new(),
            yaw,
            pitch,
            walk: false,
            mode: Mode::Grab,
            mode_changed: false,
        }
    }

    /// A key or button bound to action `name` is down now: a press action held (the gathering act's steady hand).
    // shortcut: a pad's or touch's synthetic key is not kept in `down`, so only keys and mouse buttons hold.
    pub fn action_down(&self, binds: &Bindings, name: &str) -> bool {
        self.down.iter().any(|b| binds.actions(*b).contains(&name))
    }

    /// A key or button went down or up. A held key's repeats are no new press.
    pub fn button(&mut self, binds: &Bindings, b: Button, down: bool) {
        let fresh = if down {
            self.down.insert(b)
        } else {
            self.down.remove(&b);
            false
        };
        for action in binds.actions(b).into_iter().filter_map(action_of) {
            match action {
                Action::Hold(h) if down => {
                    self.held.insert(h);
                }
                // Another key still down on the same action keeps it held.
                Action::Hold(h) => {
                    let still = self
                        .down
                        .iter()
                        .any(|d| binds.actions(*d).into_iter().filter_map(action_of).any(|a| a == Action::Hold(h)));
                    if !still {
                        self.held.remove(&h);
                    }
                }
                Action::Press(i) if fresh => self.presses.push(i),
                Action::CenterView if fresh => self.pitch = 0.0,
                Action::Mode(m) if fresh => (self.mode, self.mode_changed) = (m, true),
                _ => {}
            }
        }
    }

    /// A pad's or touch's synthetic key on a binding code: its actions, held while down. The pad pairs its downs and
    /// ups, so no down set is kept for these.
    pub fn code(&mut self, binds: &Bindings, code: &str, down: bool) {
        for action in binds.code_actions(code).into_iter().filter_map(action_of) {
            match action {
                Action::Hold(h) if down => {
                    self.held.insert(h);
                }
                Action::Hold(h) => {
                    self.held.remove(&h);
                }
                Action::Press(i) if down => self.presses.push(i),
                Action::CenterView if down => self.pitch = 0.0,
                _ => {}
            }
        }
    }

    /// The mouse moved while captured: src/world/mat4.js's handedness law, yaw += dx turns right; the mouse up looks up.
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
            sneak: h(Hold::Sneak) || self.walk,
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
    use Button::{Key, Mouse};
    use KeyCode as K;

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
        let b = Bindings::defaults();
        let find = |k| b.actions(k).into_iter().find_map(action_of);
        assert_eq!(find(Key(K::KeyW)), Some(Action::Hold(Hold::Forward)));
        assert_eq!(find(Key(K::Space)), Some(Action::Press(Intent::Jump)));
        assert_eq!(find(Key(K::KeyE)), Some(Action::Press(Intent::Interact)));
        assert_eq!(find(Key(K::Digit0)), Some(Action::Press(Intent::Hotbar(10))));
        assert_eq!(find(Mouse(MouseButton::Left)), Some(Action::Press(Intent::Activate)));
        assert_eq!(find(Mouse(MouseButton::Right)), Some(Action::Press(Intent::Attack)));
        assert_eq!(find(Key(K::Escape)), None, "Escape opens the pause window");
        let mut seen = HashSet::new();
        assert!(crate::bindings::DEFAULTS.iter().all(|(c, _)| seen.insert(*c)), "one action a button");
    }

    #[test]
    fn a_press_action_reads_as_held_while_its_key_is_down() {
        let (mut i, b) = (Input::new(0.0, 0.0), Bindings::defaults());
        i.button(&b, Key(K::KeyE), true);
        assert!(i.action_down(&b, "Interact") && !i.action_down(&b, "Jump"));
        i.button(&b, Key(K::KeyE), false);
        assert!(!i.action_down(&b, "Interact"));
    }

    #[test]
    fn held_keys_last_while_down_and_presses_come_once() {
        let (mut i, b) = (Input::new(0.0, 0.0), Bindings::defaults());
        i.button(&b, Key(K::KeyW), true);
        i.button(&b, Key(K::Space), true);
        i.button(&b, Key(K::Space), true); // the OS's key repeat
        let t = i.take_tick();
        assert!(moves(&t).forward);
        assert_eq!(t.iter().filter(|x| **x == Intent::Jump).count(), 1);
        // Still held next tick, but no second jump.
        let t = i.take_tick();
        assert!(moves(&t).forward);
        assert!(!t.contains(&Intent::Jump));
        // A tap inside one tick still reaches it.
        i.button(&b, Key(K::KeyE), true);
        i.button(&b, Key(K::KeyE), false);
        i.button(&b, Key(K::KeyW), false);
        let t = i.take_tick();
        assert!(t.contains(&Intent::Interact) && !moves(&t).forward);
        // Two keys on one action: letting go of one keeps the walk.
        let mut b = b;
        b.dicts[1].keys.insert("MoveForwards".into(), "ArrowUp".into());
        i.button(&b, Key(K::KeyW), true);
        i.button(&b, Key(K::ArrowUp), true);
        i.button(&b, Key(K::ArrowUp), false);
        assert!(moves(&i.take_tick()).forward);
    }

    #[test]
    fn the_look_turns_at_once_and_is_sent_each_tick() {
        let (mut i, b) = (Input::new(0.0, 0.0), Bindings::defaults());
        i.mouse(400.0, -100.0);
        assert!((i.yaw - 1.0).abs() < 1e-6 && (i.pitch - 0.25).abs() < 1e-6);
        i.mouse(0.0, -10_000.0);
        assert_eq!(i.pitch, PITCH_LIMIT);
        i.button(&b, Key(K::Home), true);
        assert_eq!(i.pitch, 0.0);
        i.button(&b, Key(K::ArrowLeft), true);
        i.frame(1.0);
        assert!((i.yaw - (1.0 - KEY_TURN)).abs() < 1e-6);
        assert!(i.take_tick().contains(&Intent::Look { yaw: i.yaw, pitch: 0.0 }));
        i.release_all();
        i.frame(1.0);
        assert!((i.yaw - (1.0 - KEY_TURN)).abs() < 1e-6, "nothing held after focus is lost");
    }
}
