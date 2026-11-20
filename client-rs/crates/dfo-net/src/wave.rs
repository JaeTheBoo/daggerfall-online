//! `net/reconnectWave.js`: a relay deploy's reconnect, spread by the hub's own count. A page shares one wave between
//! every session it holds (the presence session and each chat link).

use crate::backoff::js_round;
use dfo_wire::relay::limits::CHAT_HELLO_HZ_MAX;

/// The mints a second a wave is spread to: the hub's own hello gate.
pub const WAVE_MINTS_PER_S: f64 = CHAT_HELLO_HZ_MAX as f64;
/// The longest spread, under the minter's token reuse minute.
pub const WAVE_SPREAD_MAX_MS: f64 = 40_000.0;
/// How close together two drops must be to read as one wave.
pub const WAVE_WINDOW_MS: f64 = 2_000.0;
/// How many drops make a wave.
pub const WAVE_DROPS: usize = 2;

/// `waveSpreadMs(online)`: the window a wave is spread over for `online` players.
pub fn wave_spread_ms(online: f64) -> f64 {
    if !online.is_finite() || online <= 1.0 {
        return 0.0;
    }
    WAVE_SPREAD_MAX_MS.min(js_round((online / WAVE_MINTS_PER_S) * 1000.0))
}

/// One page's view of the waves (`reconnectWave()`).
#[derive(Debug, Clone, Default)]
pub struct ReconnectWave {
    count: i64,
    drops: Vec<f64>,
    /// The wave in hand: its first drop and this page's one offset for it.
    wave: Option<(f64, f64)>,
    /// The browser's `navigator.onLine`: a page offline weighs no drop as a wave.
    pub offline: bool,
}

impl ReconnectWave {
    /// A page that has seen no drop and knows no count.
    pub fn new() -> Self {
        Self::default()
    }

    /// `noteOnline(n)`: the hub's count of everyone online.
    pub fn note_online(&mut self, n: i64) {
        if n >= 0 {
            self.count = n;
        }
    }

    /// The hub's count as last noted.
    pub fn online(&self) -> i64 {
        self.count
    }

    /// `dropped(t)`: an open socket of this page closed at `t`, not by us and not refused. `rand` is drawn only when
    /// a wave starts. Answers `t`.
    pub fn dropped(&mut self, t: f64, rand: &mut dyn FnMut() -> f64) -> f64 {
        if self.offline {
            return t;
        }
        while self.drops.first().is_some_and(|d| t - d > WAVE_WINDOW_MS) {
            self.drops.remove(0);
        }
        self.drops.push(t);
        if self.drops.len() >= WAVE_DROPS
            && !self.wave.is_some_and(|(at, _)| t - at <= WAVE_WINDOW_MS)
        {
            self.wave = Some((self.drops[0], rand() * wave_spread_ms(self.count as f64)));
        }
        t
    }

    /// `holdUntil(droppedAt, t)`: when a socket that dropped at `dropped_at` should retry instead of `t`, or None.
    pub fn hold_until(&self, dropped_at: Option<f64>, t: f64) -> Option<f64> {
        let (at, offset) = self.wave?;
        let d = dropped_at?;
        if (d - at).abs() > WAVE_WINDOW_MS {
            return None;
        }
        let at = at + offset;
        (at > t).then_some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_drops_together_are_a_wave() {
        let mut w = ReconnectWave::new();
        w.note_online(500);
        let mut r = || 0.5;
        w.dropped(1000.0, &mut r);
        assert_eq!(w.hold_until(Some(1000.0), 1500.0), None);
        w.dropped(1100.0, &mut r);
        assert_eq!(
            w.hold_until(Some(1000.0), 1500.0),
            Some(1000.0 + 0.5 * 10_000.0)
        );
    }
}
