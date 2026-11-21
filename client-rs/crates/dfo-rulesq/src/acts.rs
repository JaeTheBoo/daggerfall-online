//! A feature's word to the quests: src/systems/questlines/qlActs.js `noteAct`, `setActSink` and `hearActs` - the act's
//! count, the hearers told first (the Witches' Festival's finds), then the one sink (the questlines layer, dfo-quest
//! `Machine::questlines_act`). The act kinds are dfo-quest's (`questlines::acts::is_act`).

use dfo_quest::questlines::acts::is_act;

/// A hearer of every act (`hearActs(name, fn)`).
pub type Hearer = Box<dyn FnMut(&str, f64)>;
/// The sink (`setActSink(fn)`): answers how many running quests heard it.
pub type Sink = Box<dyn FnMut(&str, f64) -> f64>;

/// The acts' one door.
#[derive(Default)]
pub struct ActHub {
    hearers: Vec<(String, Hearer)>,
    sink: Option<Sink>,
}

impl ActHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// `setActSink(fn)`: None unregisters.
    pub fn set_sink(&mut self, sink: Option<Sink>) {
        self.sink = sink;
    }

    /// `hearActs(name, fn)`: a hearer by name (a new one for a name keeps its place); None unregisters.
    pub fn hear(&mut self, name: &str, f: Option<Hearer>) {
        match (self.hearers.iter().position(|(n, _)| n == name), f) {
            (Some(i), Some(f)) => self.hearers[i].1 = f,
            (None, Some(f)) => self.hearers.push((name.to_string(), f)),
            (Some(i), None) => drop(self.hearers.remove(i)),
            (None, None) => {}
        }
    }

    /// `noteAct(kind, n)`: the player did `kind` `n` times (`n` already Number(n)). Answers how many running quests
    /// heard it; a kind not named is refused (0).
    pub fn note_act(&mut self, kind: &str, n: f64) -> i32 {
        if !is_act(kind) {
            return 0;
        }
        let count = if n.is_nan() { 0.0 } else { n.floor() };
        if count > 0.0 {
            for (_, f) in self.hearers.iter_mut() {
                f(kind, count);
            }
        }
        if count <= 0.0 {
            return 0;
        }
        match self.sink.as_mut() {
            Some(sink) => dfo_js::to_int32(sink(kind, count)),
            None => 0,
        }
    }
}
