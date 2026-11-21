//! The overlay stack (`src/ui/enhanced/enhancedOverlays.js`) as a small model: the windows up now, newest last; the
//! Quick Dial key (Tab) puts the topmost away; a press on a window's scrim outside what counts as inside closes it;
//! and a window closed by its press eats the release's click for `TAP_CLICK_MS`, so the face drawn again under the
//! finger never takes it.
//!
//! The JS's capture-phase key listener is the app's input; `key` answers the request it makes.

use crate::kit::Rect;
use crate::sheet::{Sheet, View};

/// How long a closed window's tap may still click (ms).
pub const TAP_CLICK_MS: f64 = 700.0;

/// An open overlay's handle.
pub type OverlayId = u64;

/// The windows up now, in the order they opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayStack {
    stack: Vec<OverlayId>,
    next: OverlayId,
}

impl OverlayStack {
    /// Register an open overlay; its handle is what its teardown unregisters.
    pub fn register(&mut self) -> OverlayId {
        self.next += 1;
        self.stack.push(self.next);
        self.next
    }
    /// The teardown's half: a handle unregistered twice changes nothing.
    pub fn unregister(&mut self, id: OverlayId) {
        self.stack.retain(|i| *i != id);
    }
    /// Is anything up?
    pub fn open(&self) -> bool {
        !self.stack.is_empty()
    }
    /// The topmost taken off, for the app to close: None with nothing up.
    pub fn close_top(&mut self) -> Option<OverlayId> {
        self.stack.pop()
    }
    /// A host tearing down entirely.
    pub fn clear(&mut self) {
        self.stack.clear();
    }
    pub fn top(&self) -> Option<OverlayId> {
        self.stack.last().copied()
    }
}

/// What the stack asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayRequest {
    /// Close the topmost window (Tab, or a tap on its scrim).
    CloseTop,
}

/// The Quick Dial key: the topmost goes, unless the press is in a text field, a held key's repeat, or nothing is up.
pub fn key(stack: &OverlayStack, quick_dial: bool, in_text: bool, repeat: bool) -> Option<OverlayRequest> {
    (quick_dial && !in_text && stack.open() && !repeat).then_some(OverlayRequest::CloseTop)
}

/// A press on the scrim closes the window: only the primary button, and only outside what counts as inside.
pub fn outside_tap(button: u8, inside: bool) -> bool {
    button == 0 && !inside
}

/// The scrim's hit under a window: a press anywhere closes the topmost. Extend the window's own sheet (and a `keep`
/// box's blocker, `keep`) over this one, so what counts as inside stands over the scrim.
pub fn sheet(v: &View, stack: &OverlayStack) -> Sheet<OverlayRequest> {
    let mut s = Sheet::new();
    if stack.open() {
        s.hit(v.screen(), OverlayRequest::CloseTop);
    }
    s
}

/// The boxes that count as inside, as hits that answer nothing the scrim would (`None`).
pub fn keep(rects: &[Rect]) -> Sheet<Option<OverlayRequest>> {
    let mut s = Sheet::new();
    for r in rects {
        s.hit(*r, None);
    }
    s
}

/// After a window closed by its press: the next click within `TAP_CLICK_MS` is eaten, a new press ends the watch.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TapSwallow {
    until: Option<f64>,
}

impl TapSwallow {
    pub fn arm(&mut self, now_ms: f64) {
        self.until = Some(now_ms + TAP_CLICK_MS);
    }
    /// A click at `now_ms`: answers whether it is eaten (once).
    pub fn click(&mut self, now_ms: f64) -> bool {
        let eat = self.until.is_some_and(|u| now_ms <= u);
        self.until = None;
        eat
    }
    /// A new press ends the watch.
    pub fn press(&mut self) {
        self.until = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::view;
    use crate::skin::Skin;

    #[test]
    fn the_stack_closes_newest_first() {
        let mut st = OverlayStack::default();
        let a = st.register();
        let b = st.register();
        let c = st.register();
        assert!(st.open());
        assert_eq!(st.close_top(), Some(c));
        st.unregister(b);
        assert_eq!(st.close_top(), Some(a));
        assert!(!st.open());
        assert_eq!(st.close_top(), None);
        assert_eq!(key(&st, true, false, false), None);
        st.register();
        assert_eq!(key(&st, true, false, false), Some(OverlayRequest::CloseTop));
        assert_eq!(key(&st, true, true, false), None);
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut s = sheet(&v, &st).map(Some);
        s.extend(keep(&[Rect::new(100.0, 100.0, 50.0, 50.0)]));
        assert_eq!(s.hit_at(1.0, 1.0), Some(Some(OverlayRequest::CloseTop)));
        assert_eq!(s.hit_at(120.0, 120.0), Some(None));
        let mut sw = TapSwallow::default();
        sw.arm(0.0);
        assert!(sw.click(500.0));
        assert!(!sw.click(510.0));
        assert!(outside_tap(0, false) && !outside_tap(2, false) && !outside_tap(0, true));
    }
}
