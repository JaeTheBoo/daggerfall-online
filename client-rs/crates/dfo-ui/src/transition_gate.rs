//! The mode host's door builds, one at a time and cancellable (`src/scenes/transitionGate.js`).
//!
//! A door's build (an interior, a dungeon) takes time while the world keeps running. Only one build holds the gate;
//! a second request waits its turn rather than overlapping or being dropped. Anything that moves the world aborts
//! the pending builds: a build whose token went stale frees what it made instead of publishing it. A build that
//! publishes is itself a world move, so every request queued behind it goes stale too.
//!
//! Departure: the JS awaits promises. Here the caller polls: [`TransitionGate::request`] takes the token at the
//! request, and [`TransitionGate::begin`] answers whether that request may hold the gate now, must keep waiting, or
//! went stale while it waited.

/// A request's token: the world's generation when it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token(u64);

/// What [`TransitionGate::begin`] answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Begin {
    /// The request holds the gate; build, check [`TransitionGate::valid`], then call [`TransitionGate::end`].
    Hold(Token),
    /// Another build holds the gate: ask again next frame.
    Wait,
    /// The world moved while the request waited: it never holds the gate.
    Stale,
}

#[derive(Debug, Default, Clone)]
pub struct TransitionGate {
    gen: u64,
    held: bool,
}

impl TransitionGate {
    pub fn new() -> TransitionGate {
        TransitionGate::default()
    }

    /// A build asked now: its token, taken at the request.
    pub fn request(&self) -> Token {
        Token(self.gen)
    }

    /// The request's turn: hold the gate when it is free and the world has not moved since the request.
    pub fn begin(&mut self, token: Token) -> Begin {
        if token.0 != self.gen {
            return Begin::Stale;
        }
        if self.held {
            return Begin::Wait;
        }
        self.held = true;
        Begin::Hold(token)
    }

    /// False once the world moved since `token` was taken.
    pub fn valid(&self, token: Token) -> bool {
        token.0 == self.gen
    }

    /// The world moved: every pending build is stale.
    pub fn abort(&mut self) {
        self.gen += 1;
    }

    /// The build holding the gate has unwound. `published`: it showed its result, which moves the world for every
    /// request queued behind it.
    pub fn end(&mut self, published: bool) {
        if published {
            self.gen += 1;
        }
        self.held = false;
    }

    /// Whether no build holds the gate.
    pub fn settled(&self) -> bool {
        !self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_build_at_a_time_and_a_publish_stales_the_queue() {
        let mut g = TransitionGate::new();
        let a = g.request();
        let b = g.request();
        assert_eq!(g.begin(a), Begin::Hold(a));
        assert_eq!(g.begin(b), Begin::Wait);
        assert!(g.valid(a));
        g.end(true);
        assert!(g.settled());
        assert_eq!(g.begin(b), Begin::Stale);
    }

    #[test]
    fn abort_stales_the_build_in_flight_and_unpublished_end_keeps_the_queue() {
        let mut g = TransitionGate::new();
        let a = g.request();
        assert_eq!(g.begin(a), Begin::Hold(a));
        g.abort();
        assert!(!g.valid(a));
        g.end(false);
        let c = g.request();
        let d = g.request();
        assert_eq!(g.begin(c), Begin::Hold(c));
        g.end(false);
        assert_eq!(g.begin(d), Begin::Hold(d));
    }
}
