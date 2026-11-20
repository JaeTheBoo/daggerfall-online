//! The swap's build (`src/scenes/eliteGates/egSwap.js`): the next circle's level built off the main thread while the
//! Court rests, one build at a time keyed by its circle; asking for another drops the one held. No builder (or one that
//! fails) offers no build, and the client steps into the new circle under the veil the old way. The builder is a trait
//! so dfo-app can hand it a thread; the built parts are whatever the builder answers.

/// EG_SWAP_WAIT_MS: how long the step into a new circle waits on its build in flight before it steps the old way.
pub const EG_SWAP_WAIT_MS: f64 = 1500.0;

/// egCircleKey: a circle's build key (the breach's seed, the circle, its ground).
pub fn eg_circle_key(seed: u32, c: i64, geo: i64) -> String {
    format!("{seed}:{c}:{geo}")
}

/// One build asked of the builder.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildAsk {
    pub id: u64,
    pub seed: u32,
    pub c: i64,
    pub geo: i64,
    /// The band whose dress it paints with it (-1 none).
    pub band: i64,
    /// Whether a breach's room gave the halls (handed over with the ask by the caller).
    pub given: bool,
    pub lite: bool,
}

/// What builds a circle off the main thread: `post` answers false when the ask could not be sent.
pub trait CircleBuilder {
    fn post(&mut self, ask: &BuildAsk) -> bool;
    /// Ends the builder (a next breach starts a new one).
    fn end(&mut self) {}
}

/// A build's state: asked and not back, or built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildState {
    Building,
    Ready,
}

struct Job<P> {
    key: String,
    id: u64,
    parts: Option<P>,
    given: bool,
}

/// createEgSwap.
pub struct Swap<B: CircleBuilder, P> {
    builder: Option<B>,
    dead: bool,
    next_id: u64,
    job: Option<Job<P>>,
}

impl<B: CircleBuilder, P> Swap<B, P> {
    /// None offers no build at all.
    pub fn new(builder: Option<B>) -> Self {
        Swap { dead: builder.is_none(), builder, next_id: 1, job: None }
    }

    fn fail(&mut self) {
        self.dead = true;
        self.job = None;
        if let Some(b) = self.builder.as_mut() {
            b.end();
        }
    }

    fn state_of(&self, key: &str) -> Option<BuildState> {
        let j = self.job.as_ref().filter(|j| j.key == key)?;
        Some(if j.parts.is_some() { BuildState::Ready } else { BuildState::Building })
    }

    /// Ask for circle `c`'s level; nothing if it is the one asked already. Answers its state (None: no build offered).
    pub fn want(&mut self, seed: u32, c: i64, geo: i64, band: i64, given: bool, lite: bool) -> Option<BuildState> {
        let key = eg_circle_key(seed, c, geo);
        if self.dead {
            return None;
        }
        if self.job.as_ref().is_some_and(|j| j.key == key && j.given == given) {
            return self.state_of(&key);
        }
        let id = self.next_id;
        self.next_id += 1;
        let ask = BuildAsk { id, seed, c, geo, band, given, lite };
        self.job = Some(Job { key: key.clone(), id, parts: None, given });
        if !self.builder.as_mut().is_some_and(|b| b.post(&ask)) {
            self.fail();
            return None;
        }
        self.state_of(&key)
    }

    /// The builder's answer for build `id`: the parts for circle `key`, or None (it failed: no build is offered again).
    pub fn answer(&mut self, id: u64, key: &str, parts: Option<P>) {
        let Some(j) = self.job.as_mut().filter(|j| j.id == id) else { return };
        match parts {
            Some(p) if j.key == key => j.parts = Some(p),
            _ => self.fail(),
        }
    }

    /// The built level for that circle, read while it waits to be handed over.
    pub fn peek(&self, seed: u32, c: i64, geo: i64) -> Option<&P> {
        let key = eg_circle_key(seed, c, geo);
        self.job.as_ref().filter(|j| j.key == key)?.parts.as_ref()
    }

    pub fn state(&self, seed: u32, c: i64, geo: i64) -> Option<BuildState> {
        self.state_of(&eg_circle_key(seed, c, geo))
    }

    /// The built level for that circle, handed over once.
    pub fn take(&mut self, seed: u32, c: i64, geo: i64) -> Option<P> {
        if self.state(seed, c, geo) != Some(BuildState::Ready) {
            return None;
        }
        self.job.take()?.parts
    }

    /// Forget the build and end the builder.
    pub fn drop_build(&mut self) {
        self.job = None;
        if let Some(b) = self.builder.as_mut() {
            b.end();
        }
        self.dead = self.builder.is_none();
    }

    /// Whether a build can be offered at all.
    pub fn offered(&self) -> bool {
        !self.dead
    }
}
