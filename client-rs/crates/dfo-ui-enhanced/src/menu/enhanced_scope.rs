//! Ports `src/ui/enhanced/enhancedScope.js`: the classic scope, where the enhanced skin must not reach. A classic
//! window a player chose (DFU's own travel map) draws inside `scope`, and the shared hooks that would give a box or a
//! list its enhanced face ask `in_scope` first.
//!
//! Departure: the JS keeps one module-wide depth; here the app owns a `ClassicScope` and hands it where it is asked.
//! Not a screen: it draws nothing.

use std::cell::Cell;

/// How deep in classic-by-choice windows the draw is.
#[derive(Debug, Default)]
pub struct ClassicScope {
    depth: Cell<u32>,
}

/// Lowers the depth again when the scope's work ends, a panic included (the JS's `finally`).
struct Leave<'a>(&'a Cell<u32>);

impl Drop for Leave<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

impl ClassicScope {
    pub fn new() -> ClassicScope {
        ClassicScope::default()
    }
    /// `inClassicScope`: is a classic-by-choice window drawing right now?
    pub fn in_scope(&self) -> bool {
        self.depth.get() > 0
    }
    /// `classicScope(fn)`: run `f` with the enhanced hooks stood down.
    pub fn scope<T>(&self, f: impl FnOnce() -> T) -> T {
        self.depth.set(self.depth.get() + 1);
        let _leave = Leave(&self.depth);
        f()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_and_unwinds() {
        let s = ClassicScope::new();
        assert!(!s.in_scope());
        let inner = s.scope(|| s.scope(|| s.in_scope()));
        assert!(inner);
        assert!(!s.in_scope());
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.scope(|| panic!("x"))));
        assert!(r.is_err());
        assert!(!s.in_scope());
    }
}
