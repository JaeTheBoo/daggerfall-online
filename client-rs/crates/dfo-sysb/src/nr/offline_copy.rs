//! A copy between the lanes (src/systems/offlineCopy.js): a save's clock read sanely, and the calendar's stock days
//! a copy's stamps move by. The copies themselves (`offlineCopyOf`, `onlineCopyOf`) also walk the quest stamps in
//! their `legacy` mode and the sky calendar's laws, which no crate ports yet; they are not done here.

/// A save's clock: classic minutes below 2^31.
pub const SAVE_CLOCK_MAX: f64 = 2_147_483_648.0;
/// World Events - Raiding Parties' record.
pub const RAID_RECORD_VENDOR: &str = "world-events-raiding-parties";
/// The bounty board's record.
pub const BOUNTY_RECORD_VENDOR: &str = "bountyBoard";
/// The captain's ledger's record.
pub const CAPTAIN_RECORD_VENDOR: &str = "Captain";
const STOCK_DAYS_PER_YEAR: f64 = 360.0;

/// `saneSaveClock(v)`: a finite count from 0 below 2^31, else None.
pub fn sane_save_clock(v: Option<f64>) -> Option<f64> {
    v.filter(|v| v.is_finite() && *v >= 0.0 && *v < SAVE_CLOCK_MAX)
}

fn stock_day_index(d: f64) -> f64 {
    (d / 1000.0).floor() * STOCK_DAYS_PER_YEAR + (d % 1000.0) - 1.0
}

fn stock_date_of(i: f64) -> f64 {
    (i / STOCK_DAYS_PER_YEAR).floor() * 1000.0 + (i % STOCK_DAYS_PER_YEAR) + 1.0
}

/// A shelf's stock date (`year * 1000 + dayOfYear`) moved by whole days; 0 ("never") and an owned house's 1 stay.
pub fn shift_stock_date(d: f64, days: f64) -> f64 {
    if d.is_finite() && d > 1.0 {
        stock_date_of(stock_day_index(d.floor()) + days)
    } else {
        d
    }
}

/// `daysBetween(to, from)`: the calendar days between two clocks.
pub fn days_between(to: f64, from: f64) -> f64 {
    (to.floor() / 1440.0).floor() - (from.floor() / 1440.0).floor()
}
