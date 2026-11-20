//! The graphics preparing bar, ported from `src/ui/gfxPrepBar.js`: over the menu, a small bar fills while the
//! renderer builds its pipelines and says ready once full. The app counts its pipelines (`done`, `total`) and whether
//! the boot's set is queued (`settled`).
//!
//! The JS's "Fix stutter" button and its panel tell a Chrome or Edge player how to delete the browser's shader cache:
//! the native client has no browser cache, so that half is not ported.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, fill, rgb, text};

pub const GFX_POLL_MS: f64 = 250.0;
/// Full this long before "ready".
pub const GFX_HOLD_MS: f64 = 1500.0;
/// A build that never says done: the bar goes after this long.
pub const GFX_GIVE_UP_MS: f64 = 90_000.0;

/// The bar's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GfxPhase {
    #[default]
    Idle,
    Filling,
    Ready,
    Gone,
}

/// `GfxState`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GfxState {
    pub phase: GfxPhase,
    pub done: u32,
    pub total: u32,
    pub full_at: Option<f64>,
    pub since: f64,
}

/// `gfxStep`: idle until the first count; filling; ready once full for `GFX_HOLD_MS` and the set is queued; gone after
/// `GFX_GIVE_UP_MS`. A warm cache shows ready at once.
pub fn gfx_step(s: GfxState, done: u32, total: u32, now: f64, settled: bool) -> GfxState {
    if matches!(s.phase, GfxPhase::Gone | GfxPhase::Ready) {
        return s;
    }
    if s.phase == GfxPhase::Filling && now - s.since >= GFX_GIVE_UP_MS {
        return GfxState { phase: GfxPhase::Gone, since: now, ..s };
    }
    let full = total > 0 && done >= total;
    if s.phase == GfxPhase::Idle {
        if !settled && total == 0 {
            return s;
        }
        if settled && (full || total == 0) {
            return GfxState { phase: GfxPhase::Ready, done, total, full_at: Some(now), since: now };
        }
        return GfxState { phase: GfxPhase::Filling, done, total, since: now, ..s };
    }
    if !full {
        return GfxState { done, total, full_at: None, ..s };
    }
    let full_at = s.full_at.unwrap_or(now);
    if settled && now - full_at >= GFX_HOLD_MS {
        GfxState { phase: GfxPhase::Ready, done, total, full_at: Some(full_at), since: now }
    } else {
        GfxState { done, total, full_at: Some(full_at), ..s }
    }
}

/// Draws the bar at the bottom-left of `view` (16 px in): the words, then a 140x6 track. A gone bar fades over 0.6 s
/// from `s.since`.
pub fn draw_gfx_bar(out: &mut Quads, font: &Font, s: &GfxState, view: (f64, f64), now: f64) {
    let alpha = match s.phase {
        GfxPhase::Idle => return,
        GfxPhase::Gone => (1.0 - (now - s.since) / 600.0).clamp(0.0, 1.0),
        _ => 1.0,
    };
    if alpha <= 0.0 {
        return;
    }
    let words = if s.phase == GfxPhase::Filling { "Preparing graphics" } else { "Graphics ready" };
    let pct = if s.phase == GfxPhase::Filling && s.total > 0 { f64::from(s.done) / f64::from(s.total) } else { 1.0 };
    let y = view.1 - 16.0 - 17.0;
    let mut ink = rgb(0xd8cdb6, alpha);
    let w = text(out, font, words, 16.0, y + 2.0, 13.0, ink);
    let track = [16.0 + w + 8.0, y + 5.5, 140.0, 6.0];
    ink = rgb(0x14171b, alpha);
    fill(out, track, ink);
    fill(out, [track[0] + 1.0, track[1] + 1.0, (track[2] - 2.0) * pct, track[3] - 2.0], rgb(0xc08a3e, alpha));
    border(out, track, 1.0, rgb(0x5a4d36, alpha));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_then_holds_then_ready() {
        let mut s = GfxState::default();
        s = gfx_step(s, 0, 0, 0.0, false);
        assert_eq!(s.phase, GfxPhase::Idle);
        s = gfx_step(s, 2, 10, 100.0, false);
        assert_eq!(s.phase, GfxPhase::Filling);
        s = gfx_step(s, 10, 10, 200.0, true);
        assert_eq!((s.phase, s.full_at), (GfxPhase::Filling, Some(200.0)));
        s = gfx_step(s, 10, 10, 1700.0, true);
        assert_eq!(s.phase, GfxPhase::Ready);
        assert_eq!(
            gfx_step(GfxState::default(), 0, 0, 5.0, true).phase,
            GfxPhase::Ready,
            "a warm cache is ready at once"
        );
        let f = GfxState { phase: GfxPhase::Filling, since: 0.0, ..GfxState::default() };
        assert_eq!(gfx_step(f, 1, 9, GFX_GIVE_UP_MS, true).phase, GfxPhase::Gone);
    }
}
