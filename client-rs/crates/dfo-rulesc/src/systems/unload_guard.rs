//! `src/systems/unloadGuard.js`: whether leaving the game now would lose something. Each part at risk arms the guard with
//! its own question; the guard asks before the window closes while any says yes. The browser's `beforeunload` hook
//! is the page's; a native client asks the same question before it quits.

/// The armed questions, by the id `arm` returns.
#[derive(Default)]
pub struct UnloadGuard {
    arms: Vec<(u64, Box<dyn Fn() -> bool>)>,
    next: u64,
}

impl UnloadGuard {
    /// Arms the guard with a question (`armUnloadGuard`); the id disarms it.
    pub fn arm(&mut self, at_risk: Box<dyn Fn() -> bool>) -> u64 {
        self.next += 1;
        self.arms.push((self.next, at_risk));
        self.next
    }

    /// Disarms one question (the function `armUnloadGuard` returns).
    pub fn disarm(&mut self, id: u64) {
        self.arms.retain(|a| a.0 != id);
    }

    /// Drops every question (`releaseUnloadGuard`).
    pub fn release(&mut self) {
        self.arms.clear();
    }

    /// Whether any question is armed (`unloadGuardArmed`).
    pub fn armed(&self) -> bool {
        !self.arms.is_empty()
    }

    /// Whether leaving now would ask (`unloadGuardWouldAsk`): any armed question says yes.
    pub fn would_ask(&self) -> bool {
        self.arms.iter().any(|a| (a.1)())
    }
}
