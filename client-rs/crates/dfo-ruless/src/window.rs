//! The wizard's window: src/systems/chargenSession.js `createChargenWindow` and the stages `withLevelingChoice` asks
//! after the wizard (the leveling system, Project Legacy's model, where the story begins), with
//! `classicChargenWindow`'s fire-once door around [`crate::flow::ChargenFlow`].
//!
//! The three question screens (src/ui/levelingChoice.js, src/ui/legacy/legacyModelChoice.js, src/ui/startChoice.js)
//! and the enhanced skin's DOM wizard (enhancedChargenOverlay, chargenViewDeps) are drawn by the host; the window
//! only says which is asked and folds each answer into the result. `codeToKey` is the JS overlay's key seam: the Rust
//! screen maps keys itself (dfo-ui-social `ChargenScreen::key_down`).

use serde_json::{Map, Value};

/// A question asked after the wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// LevelingChoiceScreen: answers `levelingSystem`.
    Leveling { online: bool },
    /// legacyModelScreen: answers `legacyModel`.
    Legacy,
    /// StartChoiceScreen: answers `startKey`.
    Start,
}

impl Ask {
    /// The result field the answer fills.
    pub fn field(self) -> &'static str {
        match self {
            Ask::Leveling { .. } => "levelingSystem",
            Ask::Legacy => "legacyModel",
            Ask::Start => "startKey",
        }
    }
}

/// `withLevelingChoice`'s questions: the leveling system when Oblivion's leveling is on or the page is online,
/// Project Legacy's model when the mod is on, and the start when a start past the Bay is open to this page.
pub fn asks(oblivion_leveling: bool, online: bool, legacy_on: bool, start_open_past_bay: bool) -> Vec<Ask> {
    let mut out = vec![];
    if oblivion_leveling || online {
        out.push(Ask::Leveling { online });
    }
    if legacy_on {
        out.push(Ask::Legacy);
    }
    if start_open_past_bay {
        out.push(Ask::Start);
    }
    out
}

/// What the window tells its host.
#[derive(Debug, Clone, PartialEq)]
pub enum WindowEvent {
    /// onDone: the wizard's result with every answer folded on.
    Done(Value),
    /// onCancel: the race screen's back.
    Cancelled,
}

/// `createChargenWindow(flow, ...)`'s state.
#[derive(Debug, Clone, PartialEq)]
pub struct ChargenWindow {
    asks: Vec<Ask>,
    stage: usize,
    prompt: Option<Ask>,
    answers: Map<String, Value>,
    result: Option<Value>,
    /// The classic window's latch: the wizard has answered once.
    inner_fired: bool,
    fired: bool,
}

impl ChargenWindow {
    /// The window over the wizard; with no questions the result goes out as the wizard gives it, unasked leveling
    /// set to Daggerfall's.
    pub fn new(asks: Vec<Ask>) -> Self {
        let mut answers = Map::new();
        answers.insert("levelingSystem".into(), Value::from("classic"));
        ChargenWindow { asks, stage: 0, prompt: None, answers, result: None, inner_fired: false, fired: false }
    }

    /// The question on screen, None while the wizard is (input, clicks, the wheel and the tick go to the flow).
    pub fn prompt(&self) -> Option<Ask> {
        self.prompt
    }

    /// `get done`: the window has finished; with no questions it is the wizard's own done, which a cancel never sets.
    pub fn done(&self) -> bool {
        if self.asks.is_empty() {
            self.result.is_some()
        } else {
            self.fired
        }
    }

    /// Which question is on screen, counted from 1 (0 for none): a host tells a new question from the same one.
    pub fn stage(&self) -> usize {
        if self.prompt.is_some() {
            self.stage
        } else {
            0
        }
    }

    fn merged(&self) -> Value {
        let mut out = match &self.result {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        };
        out.extend(self.answers.clone());
        Value::Object(out)
    }

    fn next(&mut self) -> Option<WindowEvent> {
        let Some(&ask) = self.asks.get(self.stage) else {
            self.prompt = None;
            self.fired = true;
            return Some(WindowEvent::Done(self.merged()));
        };
        self.stage += 1;
        self.prompt = Some(ask);
        None
    }

    /// The classic window's check after each input or click on the wizard: `cancelled`, then `done` with
    /// `flow.result()`. Fires once.
    pub fn after_flow(&mut self, cancelled: bool, done: Option<Value>) -> Option<WindowEvent> {
        if self.inner_fired || self.prompt.is_some() {
            return None;
        }
        if cancelled {
            self.inner_fired = true;
            self.fired = true;
            return Some(WindowEvent::Cancelled);
        }
        let r = done?;
        self.inner_fired = true;
        if self.result.is_some() || self.fired {
            return None;
        }
        self.result = Some(r);
        self.next()
    }

    /// The question's answer (each screen answers once): its field set, then the next question or the end.
    pub fn answer(&mut self, value: Value) -> Option<WindowEvent> {
        let ask = self.prompt.take()?;
        self.answers.insert(ask.field().into(), value);
        self.next()
    }

    /// `dispose()`: a question torn down unanswered takes its screen's default, as many times as are left.
    pub fn dispose(&mut self, mut default_of: impl FnMut(Ask) -> Value) -> Option<WindowEvent> {
        let mut last = None;
        while let (Some(ask), false) = (self.prompt, self.fired) {
            last = self.answer(default_of(ask));
        }
        last
    }
}
