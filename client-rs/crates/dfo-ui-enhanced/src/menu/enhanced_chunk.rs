//! Ports `src/ui/enhanced/enhancedChunk.js`: the notice a door shows when its enhanced screen could not mount, and the
//! test that tells a fetch failure (fixed by a reload) from a screen that threw (a bug a reload repeats).
//!
//! Departures: the Rust client loads no chunks, so the loader, its retry and the idle warm-up are not ported; the app
//! shows this notice when a screen's data could not be read. The JS paints the card in inline style on purpose (the
//! error path must not lean on what broke); here it is drawn in the kit like every screen.

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{acts, acts_w, Act, ACT_H};
use crate::sheet::{Face, Sheet, View};

/// `RELOAD_TEXT`.
pub const RELOAD_TEXT: &str =
    "The game was updated while this tab was open, so this screen could not load. Reload the page to fix it.";
/// `BROKEN_TEXT`.
pub const BROKEN_TEXT: &str = "This screen could not be loaded.";

/// The notice's two presses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkRequest {
    Close,
    Reload,
}

/// `isChunkLoadError`: the shape Chromium, Firefox and WebKit agree on for a module that could not be fetched.
pub fn is_chunk_load_error(message: &str) -> bool {
    let m = message.to_lowercase();
    [
        "failed to fetch dynamically imported module",
        "error loading dynamically imported module",
        "importing a module script failed",
        "dynamically imported module",
    ]
    .iter()
    .any(|p| m.contains(p))
}

/// `paintChunkNotice`: a scrim, a card at most 420px wide with its words, Close, and Reload when a reload fixes it.
pub fn sheet(v: &View, message: &str) -> Sheet<ChunkRequest> {
    let mut s = Sheet::new();
    s.fill(v.screen(), crate::tones::c("rgba(8,9,11,.72)"));
    let reload = is_chunk_load_error(message);
    let text = if reload { RELOAD_TEXT } else { BROKEN_TEXT };
    let w = (v.w - 32.0).min(420.0);
    let inner = w - 36.0;
    let lines = v.measure.wrap(Face::Body, text, inner).len() as f64;
    let h = 18.0 + lines * v.measure.line_h(Face::Body) + 14.0 + ACT_H + 18.0;
    let card = v.screen().centre(w, h);
    s.boxed(card, Role::Panel, Look::REST);
    let k = v.kit();
    s.para(v, Rect::new(card.x + 18.0, card.y + 18.0, inner, h), text, Face::Body, k.body());
    let mut list = vec![Act::new("Close", ChunkRequest::Close)];
    if reload {
        list.push(Act::primary("Reload", ChunkRequest::Reload));
    }
    let aw = acts_w(v, &list);
    acts(&mut s, v, card.right() - 18.0 - aw, card.bottom() - 18.0 - ACT_H, aw, &list);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn a_fetch_failure_offers_reload() {
        assert!(is_chunk_load_error("TypeError: Failed to fetch dynamically imported module: x.js"));
        assert!(is_chunk_load_error("Importing a module script failed."));
        assert!(!is_chunk_load_error("x is not a function"));
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let s = sheet(&v, "Failed to fetch dynamically imported module");
            let reqs: Vec<_> = s
                .hits()
                .into_iter()
                .map(|(r, q)| {
                    assert!(r.x >= 0.0 && r.right() <= w && r.bottom() <= h);
                    q
                })
                .collect();
            assert_eq!(reqs, vec![ChunkRequest::Close, ChunkRequest::Reload]);
            assert_eq!(sheet(&v, "boom").hits().len(), 1);
        }
    }
}
