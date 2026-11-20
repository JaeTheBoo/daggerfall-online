//! The window stack (`src/ui/windowStack.js`, DFU's UserInterfaceManager): every open window on one stack, the top
//! one the only one that takes input, the HUD at the bottom when there is one, the pause latch and the message queue.
//!
//! The JS calls each window's `onPush`, `onPop` and `onReturn` and the host's `onTop` and `onWindowChange`; here the
//! stack keeps what happened as [`StackEvent`]s for the host to drain ([`WindowStack::take_events`]), in the same
//! order. A window is any `Copy + Eq` key the host chooses; its flags come with it ([`WinFlags`]).

/// DFU's `maxMessageCount`.
pub const MAX_MESSAGE_COUNT: usize = 10;

/// What a window says about itself (`pauseWhileOpen`, `previousWindow`, `hidesHud`, `holdsTop`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinFlags {
    /// Opening it pauses the game (the default).
    pub pause_while_open: bool,
    /// It paints the window under it (DFU's `PreviousWindow`).
    pub previous_window: bool,
    pub hides_hud: bool,
    /// A window pushed over it slides in under it instead.
    pub holds_top: bool,
}

impl Default for WinFlags {
    fn default() -> Self {
        WinFlags { pause_while_open: true, previous_window: false, hides_hud: false, holds_top: false }
    }
}

/// One thing the stack did, in the order the JS calls its hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackEvent<W> {
    Push(W),
    Pop(W),
    /// The window that is top again after the one over it popped.
    Return(W),
    /// The top changed (`onTop`); `None` is an empty stack.
    Top(Option<W>),
    /// Any change to what is open (`onWindowChange`).
    Changed,
    /// The host clears its pressed actions (`clearActions`, a push that takes the top).
    ClearActions,
    /// `keepOnly` and `clear` hand each dropped window to the caller.
    Dropped(W),
}

#[derive(Debug, Clone)]
pub struct WindowStack<W: Copy + Eq> {
    hud: Option<W>,
    windows: Vec<(W, WinFlags)>,
    messages: Vec<String>,
    paused: bool,
    last_top: Option<W>,
    events: Vec<StackEvent<W>>,
}

impl<W: Copy + Eq> WindowStack<W> {
    /// `makeWindowStack({ hud })`: the HUD, when there is one, is the stack's floor and never pops.
    pub fn new(hud: Option<W>) -> Self {
        let windows = hud.map(|h| vec![(h, WinFlags { pause_while_open: false, ..WinFlags::default() })]);
        WindowStack {
            hud,
            windows: windows.unwrap_or_default(),
            messages: Vec::new(),
            paused: false,
            last_top: hud,
            events: Vec::new(),
        }
    }

    fn is_hud(&self, w: W) -> bool {
        self.hud == Some(w)
    }

    pub fn top_window(&self) -> Option<W> {
        self.windows.last().map(|&(w, _)| w)
    }

    fn top_flags(&self) -> Option<WinFlags> {
        self.windows.last().map(|&(_, f)| f)
    }

    /// The windows open over the HUD.
    pub fn window_count(&self) -> usize {
        self.windows.len() - usize::from(self.hud.is_some())
    }

    pub fn message_count(&self) -> usize {
        self.messages.len()
    }

    /// `windowCovered`: open here, and not the top.
    pub fn covered(&self, w: W) -> bool {
        self.contains(w) && self.top_window() != Some(w)
    }

    pub fn contains(&self, w: W) -> bool {
        self.windows.iter().any(|&(x, _)| x == w)
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    /// The hooks' calls since the last take.
    pub fn take_events(&mut self) -> Vec<StackEvent<W>> {
        std::mem::take(&mut self.events)
    }

    fn publish_top(&mut self) {
        let t = self.top_window();
        if t != self.last_top {
            self.last_top = t;
            self.events.push(StackEvent::Top(t));
        }
    }

    fn add(&mut self, w: W, f: WinFlags, at: usize) {
        self.windows.insert(at, (w, f));
        self.events.push(StackEvent::Push(w));
        if f.pause_while_open {
            self.paused = true;
        }
    }

    fn remove(&mut self) {
        if let Some((old, _)) = self.windows.last().copied() {
            if !self.is_hud(old) {
                self.windows.pop();
                self.events.push(StackEvent::Pop(old));
                if let Some(t) = self.top_window() {
                    self.events.push(StackEvent::Return(t));
                }
            }
        }
        if self.windows.len() <= usize::from(self.hud.is_some()) {
            self.paused = false;
        }
    }

    fn drain(&mut self) {
        while !self.windows.is_empty() {
            let before = self.windows.len();
            self.remove();
            if self.windows.len() == before {
                break;
            }
        }
    }

    /// `pushWindow`: over the top, or under a top that holds it.
    pub fn push(&mut self, w: W, f: WinFlags) {
        if let Some(t) = self.top_window() {
            if self.top_flags().is_some_and(|tf| tf.holds_top) && !self.is_hud(t) {
                let at = self.windows.len() - 1;
                self.add(w, f, at);
                self.events.push(StackEvent::Changed);
                return;
            }
        }
        let at = self.windows.len();
        self.add(w, f, at);
        self.events.push(StackEvent::ClearActions);
        self.publish_top();
        self.events.push(StackEvent::Changed);
    }

    pub fn pop(&mut self) {
        self.remove();
        self.publish_top();
        self.events.push(StackEvent::Changed);
    }

    /// The covered windows, bottom up, the HUD left out.
    pub fn covered_windows(&self) -> Vec<W> {
        let n = self.windows.len().saturating_sub(1);
        self.windows[..n].iter().map(|&(w, _)| w).filter(|&w| !self.is_hud(w)).collect()
    }

    /// `eachPaintedBeneath`: the covered windows a frame paints, none under a top that holds the stack.
    pub fn painted_beneath(&self) -> Vec<W> {
        if self.top_flags().is_some_and(|f| f.holds_top) {
            return Vec::new();
        }
        self.covered_windows()
    }

    /// `hudCovered(slot)`: some open window (or the overlay slot's) does not paint the world under it.
    pub fn hud_covered(&self, slot: Option<(W, WinFlags)>) -> bool {
        let mut open: Vec<WinFlags> = self.windows.iter().filter(|&&(w, _)| !self.is_hud(w)).map(|&(_, f)| f).collect();
        if let Some((w, f)) = slot {
            if !self.windows.iter().any(|&(x, _)| x == w && !self.is_hud(x)) {
                open.push(f);
            }
        }
        open.iter().any(|f| !f.previous_window)
    }

    /// `changeWindow`: every window off, then this one.
    pub fn change(&mut self, w: Option<(W, WinFlags)>) {
        self.drain();
        if let Some((w, f)) = w {
            let at = self.windows.len();
            self.add(w, f, at);
        }
        self.publish_top();
        self.events.push(StackEvent::Changed);
    }

    /// `clear(onDrop)`: every window but the HUD, each handed back top first.
    pub fn clear(&mut self) {
        for i in (0..self.windows.len()).rev() {
            let w = self.windows[i].0;
            if !self.is_hud(w) {
                self.events.push(StackEvent::Dropped(w));
            }
        }
        self.drain();
        self.publish_top();
    }

    /// `keepOnly(keep, onDrop)`: every window but the HUD and `keep` goes.
    pub fn keep_only(&mut self, keep: Option<W>) {
        for i in (0..self.windows.len()).rev() {
            let w = self.windows[i].0;
            if self.is_hud(w) || Some(w) == keep {
                continue;
            }
            self.windows.remove(i);
            self.events.push(StackEvent::Dropped(w));
            self.events.push(StackEvent::Pop(w));
        }
        if self.windows.len() <= usize::from(self.hud.is_some()) {
            self.paused = false;
        }
        self.publish_top();
        self.events.push(StackEvent::Changed);
    }

    /// `postMessage`: a full queue empties first.
    pub fn post_message(&mut self, m: &str) {
        if self.messages.len() >= MAX_MESSAGE_COUNT {
            self.messages.clear();
        }
        self.messages.push(m.to_string());
    }

    pub fn get_message(&mut self) -> String {
        if self.messages.is_empty() {
            String::new()
        } else {
            self.messages.remove(0)
        }
    }

    pub fn peek_message(&self) -> String {
        self.messages.first().cloned().unwrap_or_default()
    }

    /// `reconcile(live)`: the stack's top made the window the host shows now. Answers whether anything moved.
    pub fn reconcile(&mut self, live: Option<(W, WinFlags)>) -> bool {
        let t = self.top_window();
        if live.map(|(w, _)| w) == t {
            return false;
        }
        let Some((lw, lf)) = live else {
            if self.windows.is_empty() {
                return false;
            }
            self.pop();
            return true;
        };
        if self.windows.is_empty() || t.is_some_and(|t| self.is_hud(t)) {
            let at = self.windows.len();
            self.add(lw, lf, at);
            self.publish_top();
            self.events.push(StackEvent::Changed);
            return true;
        }
        let n = self.windows.len();
        self.windows[n - 1] = (lw, lf);
        if lf.pause_while_open {
            self.paused = true;
        }
        self.last_top = Some(lw);
        self.events.push(StackEvent::Changed);
        true
    }
}

/// `buildParamDict`: a message's `?key=value` parts; a part without exactly one `=` is skipped.
pub fn build_param_dict(message: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for part in message.split('?') {
        let bits: Vec<&str> = part.split('=').collect();
        if part.is_empty() || bits.len() != 2 {
            continue;
        }
        let (k, v) = (bits[0].trim().to_string(), bits[1].trim().to_string());
        match out.iter_mut().find(|(x, _)| *x == k) {
            Some(e) => e.1 = v,
            None => out.push((k, v)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_pause_and_hooks_follow_the_js_order() {
        let mut s = WindowStack::new(Some(0u32));
        assert_eq!(s.window_count(), 0);
        s.push(1, WinFlags::default());
        assert!(s.paused());
        s.push(2, WinFlags { pause_while_open: false, ..WinFlags::default() });
        assert!(s.covered(1) && !s.covered(2));
        s.take_events();
        s.pop();
        assert_eq!(
            s.take_events(),
            vec![StackEvent::Pop(2), StackEvent::Return(1), StackEvent::Top(Some(1)), StackEvent::Changed]
        );
        s.pop();
        assert!(!s.paused());
        s.pop(); // the HUD never pops
        assert_eq!(s.top_window(), Some(0));
    }

    #[test]
    fn a_top_that_holds_takes_new_windows_under_it() {
        let mut s = WindowStack::new(None);
        s.push(1, WinFlags { holds_top: true, ..WinFlags::default() });
        s.push(2, WinFlags::default());
        assert_eq!(s.top_window(), Some(1));
        assert_eq!(s.covered_windows(), vec![2]);
        assert!(s.painted_beneath().is_empty());
    }

    #[test]
    fn messages_and_params() {
        let mut s = WindowStack::<u8>::new(None);
        for i in 0..11 {
            s.post_message(&i.to_string());
        }
        assert_eq!(s.message_count(), 1);
        assert_eq!(s.get_message(), "10");
        assert_eq!(build_param_dict("?a=1?b = 2?c?d=1=2"), vec![("a".into(), "1".into()), ("b".into(), "2".into())]);
    }

    #[test]
    fn reconcile_and_keep_only() {
        let mut s = WindowStack::new(Some(0u8));
        assert!(s.reconcile(Some((5, WinFlags::default()))));
        assert!(!s.reconcile(Some((5, WinFlags::default()))));
        assert!(s.reconcile(Some((6, WinFlags::default()))));
        assert_eq!(s.top_window(), Some(6));
        s.push(7, WinFlags::default());
        s.keep_only(Some(6));
        assert_eq!(s.top_window(), Some(6));
        assert!(s.hud_covered(None));
        assert!(s.reconcile(None));
        assert!(!s.paused());
    }
}
