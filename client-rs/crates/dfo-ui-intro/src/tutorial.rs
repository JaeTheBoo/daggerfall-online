//! The tutorial popup, ported from `src/ui/tutorialPopup.js`: a catalogue page offered on the live host's slot the
//! first time the player reaches its system, as a notice box (dfo-ui's message box draws it). The line offers one page
//! (or a tour's pages) at a time, a beat after the trigger; a box replaced before it was read goes back to the front;
//! a box takes no input until it has stood [`INPUT_GRACE_MS`] and a fresh press has come since; a box no host still
//! holds (asked every [`WATCH_MS`], twice no) is offered again.
//!
//! The JS runs on timers; here the app calls [`TutorialLine::tick`] each frame with its clock. Whether a page is due
//! (`tutorialDue`), its rows (`tutorialRows`) and marking it read (`markTutorialsSeen`) are the catalogue's, behind
//! [`Catalogue`].

/// `SHOW_DELAY_MS`.
pub const SHOW_DELAY_MS: f64 = 350.0;
/// `SCENE_CHANGE_TUTORIAL_MS`.
pub const SCENE_CHANGE_TUTORIAL_MS: f64 = 4000.0;
pub const RETRY_MS: f64 = 1500.0;
pub const MAX_RETRIES: u32 = 40;
pub const INPUT_GRACE_MS: f64 = 400.0;
pub const WATCH_MS: f64 = 1000.0;
/// `TUTORIAL_HINT`: the box's foot.
pub const TUTORIAL_HINT: &str = "click or press any key";

/// `keyWord`: a key code as it is printed on the keyboard; anything else is the Controls page's word (`fallback`).
pub fn key_word(code: &str, fallback: &dyn Fn(&str) -> String) -> String {
    let named = match code {
        "Backspace" => "BACKSPACE",
        "Escape" => "ESC",
        "Enter" => "ENTER",
        "Space" => "SPACE",
        "Tab" => "TAB",
        "Backquote" => "`",
        "Quote" => "'",
        "Semicolon" => ";",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        "Backslash" => "\\",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "ShiftLeft" => "SHIFT",
        "ShiftRight" => "RIGHT SHIFT",
        "ControlLeft" => "CTRL",
        "ControlRight" => "RIGHT CTRL",
        "AltLeft" => "ALT",
        "AltRight" => "RIGHT ALT",
        "ArrowUp" => "UP",
        "ArrowDown" => "DOWN",
        "ArrowLeft" => "LEFT",
        "ArrowRight" => "RIGHT",
        "PageUp" => "PAGE UP",
        "PageDown" => "PAGE DOWN",
        "Home" => "HOME",
        "End" => "END",
        "Insert" => "INSERT",
        "Delete" => "DELETE",
        "NumpadAdd" => "NUMPAD +",
        "NumpadSubtract" => "NUMPAD -",
        "NumpadMultiply" => "NUMPAD *",
        "NumpadDivide" => "NUMPAD /",
        "NumpadEnter" => "NUMPAD ENTER",
        "NumpadDecimal" => "NUMPAD .",
        "Mouse3" => "MOUSE BACK",
        "Mouse4" => "MOUSE FORWARD",
        _ => "",
    };
    if !named.is_empty() {
        return named.into();
    }
    let rest = |p: &str| code.strip_prefix(p).filter(|r| !r.is_empty());
    if let Some(r) = rest("Key").filter(|r| r.len() == 1 && r.chars().all(|c| c.is_ascii_uppercase())) {
        return r.into();
    }
    if let Some(r) = rest("Digit").filter(|r| r.len() == 1 && r.chars().all(|c| c.is_ascii_digit())) {
        return r.into();
    }
    if let Some(r) = rest("Numpad").filter(|r| r.len() == 1 && r.chars().all(|c| c.is_ascii_digit())) {
        return format!("NUMPAD {r}");
    }
    if let Some(r) = rest("F").filter(|r| (1..=2).contains(&r.len()) && r.chars().all(|c| c.is_ascii_digit())) {
        return format!("F{r}");
    }
    fallback(code)
}

/// `boundKeyName`: the key bound to an action, unless it is a pad's.
pub fn bound_key_name(code: Option<&str>, fallback: &dyn Fn(&str) -> String) -> Option<String> {
    code.filter(|c| !c.is_empty() && !c.starts_with("Joystick")).map(|c| key_word(c, fallback))
}

/// The catalogue (src/systems/tutorialCatalogue.js and its seen record).
pub trait Catalogue {
    /// `tutorialDue(id)`: popups on and the page never read.
    fn due(&self, id: &str) -> bool;
    /// `tutorialById(id)` exists.
    fn exists(&self, id: &str) -> bool;
    /// `tutorialRows(page, { page, pages })`: one page's rows.
    fn rows(&self, id: &str, page: usize, pages: usize) -> Vec<String>;
    /// `markTutorialsSeen(ids)`.
    fn mark_seen(&mut self, ids: &[String]);
}

/// A page's box: its pages of rows (a tour's turn over), when it was first drawn and the last fresh press.
#[derive(Debug, Clone, PartialEq)]
pub struct TutorialBox {
    pub pages: Vec<Vec<String>>,
    pub page: usize,
    pub shown_at: Option<f64>,
    pub done: bool,
}

impl TutorialBox {
    /// The host drew it: from now it is on screen.
    pub fn mark_shown(&mut self, now: f64) {
        self.shown_at.get_or_insert(now);
    }

    /// Seen long enough, and a fresh press (`last_press`, not a repeat) since the grace ran out. `last_press` None:
    /// the app does not watch presses, and the grace alone counts.
    pub fn ready(&self, now: f64, last_press: Option<f64>) -> bool {
        let Some(at) = self.shown_at else { return false };
        now - at >= INPUT_GRACE_MS && last_press.is_none_or(|p| p >= at + INPUT_GRACE_MS)
    }

    /// A key or click: the next page, or done. Answers whether it was taken (a press it is not ready for is
    /// still its own).
    pub fn press(&mut self, now: f64, last_press: Option<f64>) -> bool {
        if !self.ready(now, last_press) {
            return false;
        }
        if self.page + 1 < self.pages.len() {
            self.page += 1;
            self.shown_at = Some(now);
        } else {
            self.done = true;
        }
        true
    }

    pub fn rows(&self) -> &[String] {
        &self.pages[self.page]
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Entry {
    ids: Vec<String>,
    forced: bool,
    at: f64,
}

/// What a tick asks of the app.
#[derive(Debug, Clone, PartialEq)]
pub enum TutorialAsk {
    /// Mount this box on the live host's slot (pushed over what stands); answer with [`TutorialLine::mounted`].
    Mount(TutorialBox),
}

/// The line: what waits, what stands, and the clock it is offered on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TutorialLine {
    line: Vec<Entry>,
    current: Option<Vec<String>>,
    next_at: Option<f64>,
    retries: u32,
    watch_at: Option<f64>,
    watch_misses: u32,
}

impl TutorialLine {
    fn queued(&self, id: &str) -> bool {
        self.line.iter().any(|e| e.ids.iter().any(|i| i == id))
            || self.current.as_ref().is_some_and(|c| c.iter().any(|i| i == id))
    }

    fn schedule(&mut self, at: f64) {
        self.next_at = Some(self.next_at.map_or(at, |n| n.min(at)));
    }

    /// `tutorialFirstUse(id, { after })`: queued when due and not already waiting.
    pub fn first_use(&mut self, cat: &dyn Catalogue, id: &str, after: f64, now: f64) -> bool {
        if !cat.due(id) || self.queued(id) {
            return false;
        }
        let wait = SHOW_DELAY_MS.max(if after.is_finite() { after } else { 0.0 });
        self.line.push(Entry { ids: vec![id.into()], forced: false, at: now + wait });
        self.schedule(now + wait);
        true
    }

    /// `startTutorialTour`: the tour's unread pages in one box, first in line.
    pub fn start_tour(&mut self, cat: &dyn Catalogue, tour: &[&str], now: f64) -> bool {
        let ids: Vec<String> =
            tour.iter().filter(|id| cat.due(id) && !self.queued(id)).map(|s| s.to_string()).collect();
        if ids.is_empty() {
            return false;
        }
        self.line.insert(0, Entry { ids, forced: false, at: now + SHOW_DELAY_MS });
        self.schedule(now + SHOW_DELAY_MS);
        true
    }

    /// `showTutorialNow`: a page whether or not it was read.
    pub fn show_now(&mut self, cat: &dyn Catalogue, id: &str, now: f64) -> bool {
        if !cat.exists(id) || self.queued(id) {
            return false;
        }
        self.line.push(Entry { ids: vec![id.into()], forced: true, at: now + SHOW_DELAY_MS });
        self.schedule(now + SHOW_DELAY_MS);
        true
    }

    /// `tutorialLine()`: the ids waiting and the ids on screen.
    pub fn snapshot(&self) -> (Vec<Vec<String>>, Option<Vec<String>>) {
        (self.line.iter().map(|e| e.ids.clone()).collect(), self.current.clone())
    }

    /// `clearTutorialLine`: a box on screen stays.
    pub fn clear(&mut self) {
        self.line.clear();
        self.next_at = None;
        self.watch_at = None;
        self.retries = 0;
        self.watch_misses = 0;
    }

    /// One frame: an offer when one is owed. `held` is the menu or the loading screen up.
    pub fn tick(&mut self, cat: &dyn Catalogue, now: f64, held: bool) -> Option<TutorialAsk> {
        if self.next_at.is_none_or(|t| now < t) {
            return None;
        }
        self.next_at = None;
        loop {
            if self.current.is_some() || self.line.is_empty() {
                return None;
            }
            let Some(i) = self.line.iter().position(|e| e.at <= now) else {
                let first = self.line.iter().map(|e| e.at).fold(f64::INFINITY, f64::min);
                self.schedule(first);
                return None;
            };
            if i > 0 {
                let e = self.line.remove(i);
                self.line.insert(0, e);
            }
            if held {
                self.schedule(now + RETRY_MS);
                return None;
            }
            let forced = self.line[0].forced;
            self.line[0].ids.retain(|id| forced || cat.due(id));
            if self.line[0].ids.is_empty() {
                self.line.remove(0);
                continue;
            }
            let e = self.line.remove(0);
            let pages: Vec<Vec<String>> =
                e.ids.iter().enumerate().map(|(k, id)| cat.rows(id, k + 1, e.ids.len())).collect();
            self.current = Some(e.ids);
            return Some(TutorialAsk::Mount(TutorialBox { pages, page: 0, shown_at: None, done: false }));
        }
    }

    /// The host's answer to a [`TutorialAsk::Mount`]: taken, or the page waits its turn again.
    pub fn mounted(&mut self, taken: bool, now: f64) {
        if taken {
            self.watch_at = Some(now + WATCH_MS);
            return;
        }
        if let Some(ids) = self.current.take() {
            self.line.insert(0, Entry { ids, forced: false, at: now });
        }
        self.retries += 1;
        if self.retries <= MAX_RETRIES {
            self.schedule(now + RETRY_MS);
        }
    }

    /// The box was read (its own close): the pages are marked seen, the next is offered a beat later.
    pub fn closed(&mut self, cat: &mut dyn Catalogue, now: f64) {
        if let Some(ids) = self.current.take() {
            cat.mark_seen(&ids);
        }
        self.retries = 0;
        self.watch_at = None;
        self.schedule(now + SHOW_DELAY_MS);
    }

    /// The box was replaced before it was read: back to the front of the line.
    pub fn replaced(&mut self, now: f64) {
        if let Some(ids) = self.current.take() {
            self.line.insert(0, Entry { ids, forced: false, at: now });
        }
        self.watch_at = None;
        self.schedule(now + RETRY_MS);
    }

    /// The watchdog: every [`WATCH_MS`] while a box stands, `held` is whether any host still holds it (None: none can
    /// say). Twice no and it is treated as replaced; answers true then.
    pub fn watch(&mut self, now: f64, held: Option<bool>) -> bool {
        if self.current.is_none() || self.watch_at.is_none_or(|t| now < t) {
            return false;
        }
        if held == Some(false) {
            self.watch_misses += 1;
            if self.watch_misses >= 2 {
                self.watch_misses = 0;
                self.replaced(now);
                return true;
            }
        } else {
            self.watch_misses = 0;
        }
        self.watch_at = Some(now + WATCH_MS);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Cat {
        seen: Vec<String>,
    }
    impl Catalogue for Cat {
        fn due(&self, id: &str) -> bool {
            !self.seen.iter().any(|s| s == id)
        }
        fn exists(&self, _: &str) -> bool {
            true
        }
        fn rows(&self, id: &str, page: usize, pages: usize) -> Vec<String> {
            vec![format!("{id} {page}/{pages}")]
        }
        fn mark_seen(&mut self, ids: &[String]) {
            self.seen.extend(ids.iter().cloned());
        }
    }

    #[test]
    fn key_words() {
        let f = |c: &str| format!("<{c}>");
        assert_eq!(key_word("KeyM", &f), "M");
        assert_eq!(key_word("Numpad7", &f), "NUMPAD 7");
        assert_eq!(key_word("F12", &f), "F12");
        assert_eq!(key_word("ShiftRight", &f), "RIGHT SHIFT");
        assert_eq!(key_word("Mouse0", &f), "<Mouse0>");
        assert_eq!(bound_key_name(Some("JoystickButton0"), &f), None);
    }

    #[test]
    fn offered_a_beat_late_once_read_never_again() {
        let mut cat = Cat::default();
        let mut l = TutorialLine::default();
        assert!(l.first_use(&cat, "map", 0.0, 0.0));
        assert!(!l.first_use(&cat, "map", 0.0, 1.0), "already waiting");
        assert_eq!(l.tick(&cat, 100.0, false), None);
        let Some(TutorialAsk::Mount(mut b)) = l.tick(&cat, 350.0, false) else { panic!("owed") };
        l.mounted(true, 350.0);
        b.mark_shown(360.0);
        assert!(!b.press(500.0, None), "grace");
        assert!(!b.press(800.0, Some(700.0)), "the press is older than the grace");
        assert!(b.press(800.0, Some(790.0)));
        assert!(b.done);
        l.closed(&mut cat, 800.0);
        assert!(!l.first_use(&cat, "map", 0.0, 900.0));
    }

    #[test]
    fn a_replaced_box_comes_back() {
        let cat = Cat::default();
        let mut l = TutorialLine::default();
        l.first_use(&cat, "pack", 0.0, 0.0);
        assert!(l.tick(&cat, 350.0, true).is_none(), "the menu holds it");
        assert!(l.tick(&cat, 1850.0, false).is_some());
        l.mounted(true, 1850.0);
        assert!(!l.watch(2850.0, Some(false)));
        assert!(l.watch(3850.0, Some(false)));
        assert_eq!(l.snapshot().0, vec![vec!["pack".to_string()]]);
        assert!(l.tick(&cat, 3850.0 + RETRY_MS, false).is_some());
    }
}
