//! A loiter told to the character's home (`src/systems/loiterHome.js`): only whole hours go, and only through the
//! session that is still the home's.

/// `loiterDone(hours)`'s ask: the whole hours to tell the home, or None where nothing is told (no whole hour).
/// `hours` is read as `Math.floor(Number(hours) || 0)`.
pub fn loiter_hours(hours: f64) -> Option<f64> {
    let n = if hours.is_nan() || hours == 0.0 { 0.0 } else { hours.floor() };
    (n >= 1.0).then_some(n)
}

/// The module's state: which session a loiter is told through (its id), or none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoiterHome {
    home: Option<u64>,
}

impl LoiterHome {
    /// `setLoiterHome(session)`: `Some(id)` for a session that can loiter, None for any other.
    pub fn set(&mut self, session: Option<u64>) {
        self.home = session;
    }

    /// `loiterLeft(session)`: that session has gone.
    pub fn left(&mut self, session: u64) {
        if self.home == Some(session) {
            self.home = None;
        }
    }

    /// The session `loiterDone(hours)` would tell and the hours it tells, or None (the answer is then null).
    pub fn done(&self, hours: f64) -> Option<(u64, f64)> {
        Some((self.home?, loiter_hours(hours)?))
    }
}
