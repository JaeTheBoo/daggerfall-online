//! The client's clock against the relay's, ported from `src/net/eliteGates/egClock.js`: bursts of pings, each answer's
//! offset and round trip, the medians of the last few.

use std::collections::BTreeMap;

/// Samples a burst takes, and the medians keep.
pub const EG_CLOCK_SAMPLES: usize = 5;
/// The gap between a burst's pings.
pub const EG_CLOCK_SPACING_MS: f64 = 250.0;
/// The gap between bursts.
pub const EG_CLOCK_EVERY_MS: f64 = 30_000.0;
/// A ping older than this is forgotten, its answer ignored.
pub const EG_CLOCK_RTT_MAX_MS: f64 = 5000.0;

/// The clock's state (`egClockNew`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EgClock {
    /// The last ping's number.
    pub seq: u32,
    /// Pings in flight: number to the wall time sent.
    pub sent: BTreeMap<u32, f64>,
    /// The last offsets (relay time minus the wall's midpoint).
    pub samples: Vec<f64>,
    /// The last round trips.
    pub rtts: Vec<f64>,
    /// Pings sent in this burst.
    pub burst: usize,
    /// When the next ping is due.
    pub next_at: f64,
}

impl EgClock {
    /// `egClockNew`.
    pub fn new() -> EgClock {
        EgClock::default()
    }

    /// `egClockDue`: the ping to send now, if one is due (stale pings dropped first).
    pub fn due(&mut self, wall: f64) -> Option<u32> {
        self.sent.retain(|_, at| !(wall - *at > EG_CLOCK_RTT_MAX_MS));
        if wall < self.next_at {
            return None;
        }
        self.seq = self.seq.wrapping_add(1) & 0x7fff_ffff;
        self.sent.insert(self.seq, wall);
        self.burst += 1;
        if self.burst >= EG_CLOCK_SAMPLES {
            self.burst = 0;
            self.next_at = wall + EG_CLOCK_EVERY_MS;
        } else {
            self.next_at = wall + EG_CLOCK_SPACING_MS;
        }
        Some(self.seq)
    }

    /// `egClockHeard`: the relay answered ping `c` with its time `now`; false when the answer is unknown or too late.
    pub fn heard(&mut self, c: u32, now: f64, wall: f64) -> bool {
        let Some(&at) = self.sent.get(&c) else { return false };
        if !now.is_finite() {
            return false;
        }
        self.sent.remove(&c);
        let rtt = wall - at;
        if !(rtt >= 0.0) || rtt > EG_CLOCK_RTT_MAX_MS {
            return false;
        }
        self.samples.push(now - (at + wall) / 2.0);
        self.rtts.push(rtt);
        if self.samples.len() > EG_CLOCK_SAMPLES {
            self.samples.remove(0);
        }
        if self.rtts.len() > EG_CLOCK_SAMPLES {
            self.rtts.remove(0);
        }
        true
    }

    /// `egClockOffset`: the median offset, `None` before any answer.
    pub fn offset(&self) -> Option<f64> {
        (!self.samples.is_empty()).then(|| median(&self.samples))
    }

    /// `egClockHalfRtt`: half the median round trip, rounded.
    pub fn half_rtt(&self) -> f64 {
        if self.rtts.is_empty() {
            0.0
        } else {
            crate::js::round(median(&self.rtts) / 2.0)
        }
    }
}

fn median(a: &[f64]) -> f64 {
    let mut s = a.to_vec();
    s.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let n = s.len();
    if n % 2 == 1 {
        s[n >> 1]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}
