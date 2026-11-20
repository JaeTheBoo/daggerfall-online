//! A night's courts: `src/net/gate/gateCourts.js`. The client reads the counts and a seat's life (src/net/wire.js bounds
//! the frames by them); the book's placing, kills and night's word are the relay's alone and are not ported.

/// The fighters a court seats before the book opens the next.
pub const GATE_COURT_FIGHTERS: f64 = 50.0;
/// The most courts a night opens: court indices 0 to GATE_COURTS_MAX - 1.
pub const GATE_COURTS_MAX: f64 = 16.0;
/// How far over GATE_COURT_FIGHTERS a court seats a newcomer whose party fights there.
pub const GATE_PARTY_SLACK: f64 = 7.0;
/// How long a seat given but not joined is held.
pub const GATE_SEAT_PENDING_MS: f64 = 60_000.0;
/// How long the first court keeps an account's party as the hub said it.
pub const GATE_MATES_KEEP_MS: f64 = 60_000.0;
/// How long past the wrath the book waits before it says a night some court won.
pub const GATE_NIGHT_GRACE_MS: f64 = 3_000.0;

/// `courtOk`: is a court index a court's?
pub fn court_ok(c: f64) -> bool {
    crate::js::is_safe_integer(c) && (0.0..GATE_COURTS_MAX).contains(&c)
}

/// `seatLive`: does a seat `[court, given_at, joined]` still count - joined, or given within GATE_SEAT_PENDING_MS?
pub fn seat_live(seat: [f64; 3], now: f64) -> bool {
    seat[2] == 1.0 || now - seat[1] < GATE_SEAT_PENDING_MS
}
