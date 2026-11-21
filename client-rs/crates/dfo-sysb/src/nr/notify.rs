//! The notice door (src/systems/notify.js): a window or a HUD line offered to the hosts that can show it, in their
//! asking order, and a line said before any host stands kept until one can. The window itself (ActionTextBox) and
//! its drawing are the UI crates'; the presenters here are the host's.

use serde_json::Value;

/// A host's slot, as the door asks it.
pub trait Presenter<W> {
    /// Take the window; false passes it on. None: this host has no slot.
    fn mount(&mut self, _win: &W, _push: bool) -> Option<bool> {
        None
    }
    /// Queue a HUD line; false when it could not. None: this host has no HUD line.
    fn hud_text(&mut self, _text: &str, _delay: Option<f64>) -> Option<bool> {
        None
    }
    /// Whether this host's stack still holds `win`. None: this host cannot say.
    fn holds(&self, _win: &W) -> Option<bool> {
        None
    }
    /// False while the host is torn down or dormant.
    fn active(&self) -> bool {
        true
    }
    /// Higher is asked first; ties go to the latest registered.
    fn priority(&self) -> f64 {
        0.0
    }
}

/// `toRows(text)`: a string is its lines; an array is rows as given (an empty one a blank row); nothing a blank row.
pub fn to_rows(text: &Value) -> Vec<Value> {
    match text {
        Value::Array(a) if a.is_empty() => vec![Value::from("")],
        Value::Array(a) => a.clone(),
        Value::Null => vec![Value::from("")],
        v => crate::js::value_to_string(v).split('\n').map(Value::from).collect(),
    }
}

/// A row's words, for the HUD line a box falls back to.
pub fn row_text(r: &Value) -> String {
    if let Some(s) = r.as_str() {
        return s.into();
    }
    if let Some(cells) = r.get("cells").and_then(Value::as_array) {
        return cells
            .iter()
            .map(|c| c.get("text").and_then(Value::as_str).unwrap_or("").to_string())
            .collect::<Vec<_>>()
            .join("  ");
    }
    r.get("text").and_then(Value::as_str).unwrap_or("").into()
}

/// The presenters and the lines waiting for one.
pub struct Notify<W> {
    presenters: Vec<(u64, Box<dyn Presenter<W>>)>,
    next_id: u64,
    waiting: Vec<(String, Option<f64>)>,
}

impl<W> Default for Notify<W> {
    fn default() -> Self {
        Notify { presenters: Vec::new(), next_id: 0, waiting: Vec::new() }
    }
}

impl<W> Notify<W> {
    /// `registerPresenter(p)`: answers the id its teardown unregisters; lines waiting are said if they can be.
    pub fn register(&mut self, p: Box<dyn Presenter<W>>) -> u64 {
        self.next_id += 1;
        self.presenters.push((self.next_id, p));
        self.flush_waiting();
        self.next_id
    }
    /// The unregister a registration answered.
    pub fn unregister(&mut self, id: u64) {
        self.presenters.retain(|(i, _)| *i != id);
    }
    /// The live presenters' indices, in asking order.
    fn order(&self) -> Vec<usize> {
        let mut o: Vec<usize> = (0..self.presenters.len()).filter(|&i| self.presenters[i].1.active()).collect();
        dfo_js::sort_by(&mut o, |&a, &b| {
            let d = self.presenters[b].1.priority() - self.presenters[a].1.priority();
            if d != 0.0 && !d.is_nan() {
                d
            } else {
                b as f64 - a as f64
            }
        });
        o
    }
    /// `notifyPresenters()`: the live presenters' priorities, in asking order.
    pub fn priorities(&self) -> Vec<f64> {
        self.order().into_iter().map(|i| self.presenters[i].1.priority()).collect()
    }
    /// `windowHeld(win)`: whether a live host holds `win`; None when no host can say.
    pub fn window_held(&self, win: &W) -> Option<bool> {
        let mut asked = false;
        for i in self.order() {
            match self.presenters[i].1.holds(win) {
                Some(true) => return Some(true),
                Some(false) => asked = true,
                None => {}
            }
        }
        asked.then_some(false)
    }
    /// `mountWindow(win, { push })`: whether a host took it.
    pub fn mount_window(&mut self, win: &W, push: bool) -> bool {
        for i in self.order() {
            if self.presenters[i].1.mount(win, push) == Some(true) {
                return true;
            }
        }
        false
    }
    fn speak(&mut self, text: &str, delay: Option<f64>) -> bool {
        for i in self.order() {
            if self.presenters[i].1.hud_text(text, delay) == Some(true) {
                return true;
            }
        }
        false
    }
    fn flush_waiting(&mut self) {
        while let Some((t, d)) = self.waiting.first().cloned() {
            if !self.speak(&t, d) {
                return;
            }
            self.waiting.remove(0);
        }
    }
    /// `hudText(text, delay)`: a waiting line goes first; whether a host queued this one.
    pub fn hud_text(&mut self, text: &str, delay: Option<f64>) -> bool {
        self.flush_waiting();
        self.speak(text, delay)
    }
    /// `hudTextWhenShown(text, delay)`: said now, or kept in order until a host can say it.
    pub fn hud_text_when_shown(&mut self, text: &str, delay: Option<f64>) {
        self.flush_waiting();
        if !self.waiting.is_empty() || !self.speak(text, delay) {
            self.waiting.push((text.into(), delay));
        }
    }
    /// `messageBox(text)`'s ladder: the window offered to the hosts; none took it, its rows are said on the HUD line.
    /// Answers whether a host mounted it.
    pub fn message_box(&mut self, win: &W, rows: &[Value], push: bool) -> bool {
        if self.mount_window(win, push) {
            return true;
        }
        let line = rows.iter().map(row_text).collect::<Vec<_>>().join(" ");
        self.hud_text(&line, None);
        false
    }
}
