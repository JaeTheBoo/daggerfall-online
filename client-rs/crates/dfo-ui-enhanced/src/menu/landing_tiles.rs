//! Ports `src/ui/enhanced/landingTiles.js`: a picture into its tile, not a repaint. A tile drawn on its initials waits
//! with the spec it was drawn from; a picture landing asks for ONE pass on the next frame, and the pass redraws each
//! waiting tile whose picture is now made.
//!
//! Departures: the JS swaps DOM nodes; here a tile is the caller's id, and `pass` answers the ids to redraw. The
//! next-frame scheduling is the caller's: `landed` answers true when a pass must be queued. Not a screen.

/// Tiles waiting for their pictures.
#[derive(Debug, Clone)]
pub struct LandingTiles<S> {
    waiting: Vec<(u64, S)>,
    queued: bool,
    /// The passes run (`landings`) and the tiles they painted (`painted`) since the last `reset`.
    pub landings: u32,
    pub painted: u32,
}

impl<S> Default for LandingTiles<S> {
    fn default() -> Self {
        LandingTiles { waiting: Vec::new(), queued: false, landings: 0, painted: 0 }
    }
}

impl<S> LandingTiles<S> {
    pub fn new() -> Self {
        Self::default()
    }
    /// `tile(spec)`: a tile drawn now; it waits when it has no picture yet.
    pub fn tile(&mut self, id: u64, spec: S, has_icon: bool) {
        if !has_icon {
            self.waiting.push((id, spec));
        }
    }
    /// A picture landed: true when this is the first landing since the last pass (queue one pass).
    pub fn landed(&mut self) -> bool {
        !std::mem::replace(&mut self.queued, true)
    }
    /// The pass: each waiting tile still `alive` is drawn again by `has_icon`; those whose picture is made stop waiting
    /// and are answered for a redraw. A tile no longer shown (`shown(id)` false) is dropped.
    pub fn pass(&mut self, alive: bool, shown: impl Fn(u64) -> bool, has_icon: impl Fn(&S) -> bool) -> Vec<u64> {
        self.queued = false;
        self.landings += 1;
        let mut out = Vec::new();
        self.waiting.retain(|(id, spec)| {
            if !alive || !shown(*id) {
                return false;
            }
            if has_icon(spec) {
                out.push(*id);
                return false;
            }
            true
        });
        self.painted += out.len() as u32;
        out
    }
    /// `clear`: forget every waiting tile (a repaint, an unmount).
    pub fn clear(&mut self) {
        self.waiting.clear();
    }
    pub fn reset(&mut self) {
        self.landings = 0;
        self.painted = 0;
    }
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pass_paints_every_landed_tile() {
        let mut t: LandingTiles<&str> = LandingTiles::new();
        t.tile(1, "a", false);
        t.tile(2, "b", false);
        t.tile(3, "c", true);
        assert_eq!(t.waiting(), 2);
        assert!(t.landed());
        assert!(!t.landed());
        let got = t.pass(true, |_| true, |s| *s == "a");
        assert_eq!(got, vec![1]);
        assert_eq!((t.landings, t.painted, t.waiting()), (1, 1, 1));
        assert!(t.landed());
        assert!(t.pass(true, |id| id != 2, |_| true).is_empty());
        assert_eq!(t.waiting(), 0);
    }
}
