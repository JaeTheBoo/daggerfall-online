//! `src/player/pointerLock.js`'s rules without the DOM: the timings, the input-box refusal and the cursor's flag and
//! holds. The lock calls themselves (`requestLook`, `releaseLook`, the listeners) stay with the host.

pub const PAGE_RELEASE_MS: f64 = 500.0;
pub const ESCAPE_DELIVERY_MS: f64 = 60.0;
pub const REAL_ESCAPE_MS: f64 = 300.0;
pub const TOUCH_UNLOCK_MS: f64 = 500.0;
pub const INPUT_BOX_TOGGLE_REFUSAL_MS: f64 = 300.0;
pub const SHELL_RELOCK_MS: f64 = 1000.0;
pub const RELOCK_GRACE_MS: f64 = 150.0;
pub const FREE_MOUSE_ACTION: &str = "FreeMouse";

/// The module's state: when an input box last closed, the player's toggle, and the holds an act keeps.
#[derive(Debug, Clone)]
pub struct Cursor {
    closed_input_box_at: f64,
    active: bool,
    holds: Vec<u64>,
    next_hold: u64,
}

impl Default for Cursor {
    fn default() -> Self {
        Cursor { closed_input_box_at: f64::NEG_INFINITY, active: false, holds: Vec::new(), next_hold: 0 }
    }
}

/// What a toggle asks the host to do with the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookAsk {
    Release,
    Request,
    Nothing,
}

impl Cursor {
    pub fn note_input_box_closed(&mut self, now: f64) {
        self.closed_input_box_at = now;
    }
    /// C# allows only when strictly more than 0.3s passed, so `<=` refuses.
    pub fn toggle_refused(&self, now: f64) -> bool {
        now - self.closed_input_box_at <= INPUT_BOX_TOGGLE_REFUSAL_MS
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn set_active(&mut self, b: bool) {
        self.active = b;
    }
    /// `toggleCursorActive`: the new flag and the lock call it makes (a request only when the host has a canvas).
    pub fn toggle(&mut self, has_canvas: bool) -> (bool, LookAsk) {
        self.active = !self.active;
        let ask = if self.active {
            LookAsk::Release
        } else if has_canvas {
            LookAsk::Request
        } else {
            LookAsk::Nothing
        };
        (self.active, ask)
    }
    pub fn held(&self) -> bool {
        !self.holds.is_empty()
    }
    /// `holdCursor`: a hold id; the host releases the lock.
    pub fn hold(&mut self) -> u64 {
        self.next_hold += 1;
        self.holds.push(self.next_hold);
        self.next_hold
    }
    /// The hold's release: true only once, and only when it let go of the last hold.
    pub fn release(&mut self, id: u64) -> bool {
        match self.holds.iter().position(|&h| h == id) {
            Some(i) => {
                self.holds.remove(i);
                self.holds.is_empty()
            }
            None => false,
        }
    }
}
