//! `src/net/oneSeat.js`: one tab of a browser online at a time. The channel every tab hears is the host's; this is the lock's
//! law - every claim stamped, the newer claim holds, a tie to the page's nonce.
//!
//! Full paths of the JS this module ports: `src/net/oneSeat.js`.

/// `src/net/oneSeat.js` SEAT_CHANNEL.
pub const SEAT_CHANNEL: &str = "dagger.online.seat";
/// `src/net/oneSeat.js` SEAT_NOTICE.
pub const SEAT_NOTICE: &str = "You went online in another tab, window or device, so this one is now offline. Click \"Play online here\" to play here instead.";
/// `src/net/oneSeat.js` SEAT_MID_TEXT.
pub const SEAT_MID_TEXT: &str = "Online in another tab or device. This one is offline.";
/// `src/net/oneSeat.js` PLAY_HERE_LABEL.
pub const PLAY_HERE_LABEL: &str = "Play online here";

/// A claim on the channel: `{ t: 'seat', n, at }`.
#[derive(Clone, Debug, PartialEq)]
pub struct SeatClaim {
    /// The claiming page's nonce.
    pub n: String,
    /// Its stamp.
    pub at: f64,
}

/// What a heard claim does to this tab.
#[derive(Clone, Debug, PartialEq)]
pub enum SeatHeard {
    /// Nothing.
    Nothing,
    /// The other claim is older: say this tab's own again.
    SayAgain(SeatClaim),
    /// This tab gives the seat up (`onLost`).
    Lost,
}

/// `src/net/oneSeat.js` `createSeatLock`: the browser's arm of the seat.
#[derive(Clone, Debug)]
pub struct SeatLock {
    nonce: String,
    held: bool,
    at: f64,
    seen: f64,
}

impl SeatLock {
    /// A lock for a page's nonce.
    pub fn new(nonce: &str) -> Self {
        Self { nonce: nonce.into(), held: false, at: 0.0, seen: 0.0 }
    }

    /// `claim()`: this tab goes online; answers the claim to post, stamped after every claim heard.
    pub fn claim(&mut self, now: f64) -> SeatClaim {
        self.held = true;
        self.at = crate::js::jsmath::max(now, self.seen + 1.0);
        self.seen = self.at;
        SeatClaim { n: self.nonce.clone(), at: self.at }
    }

    /// `release()`: this tab holds nothing.
    pub fn release(&mut self) {
        self.held = false;
    }

    /// Whether this tab holds the seat as far as this browser knows.
    pub fn held(&self) -> bool {
        self.held
    }

    /// A message heard on the channel: `t` its kind, `n` its nonce, `at` its stamp (None when not a finite number).
    pub fn heard(&mut self, t: Option<&str>, n: &str, at: Option<f64>) -> SeatHeard {
        let Some(at) = at.filter(|a| a.is_finite()) else { return SeatHeard::Nothing };
        if t != Some("seat") || n == self.nonce {
            return SeatHeard::Nothing;
        }
        if at > self.seen {
            self.seen = at;
        }
        if !self.held {
            return SeatHeard::Nothing;
        }
        if at < self.at || (at == self.at && n < self.nonce.as_str()) {
            return SeatHeard::SayAgain(SeatClaim { n: self.nonce.clone(), at: self.at });
        }
        self.held = false;
        SeatHeard::Lost
    }
}
