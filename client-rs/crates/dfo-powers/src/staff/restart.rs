//! A restart the realm's servers say is coming (src/net/restartSoon.js): the hub's `{ t: 'restart', s }`. The save it
//! starts is the host's; this is the law and the line.

/// `RESTART_SECONDS_MIN`: the fewest seconds a restart is told ahead.
pub const RESTART_SECONDS_MIN: f64 = 5.0;
/// `RESTART_SECONDS_MAX`: the most seconds a restart is told ahead.
pub const RESTART_SECONDS_MAX: f64 = 900.0;

/// `restartSecondsOk(s)`: whether `s` is a count of seconds a restart may be told ahead.
pub fn restart_seconds_ok(s: f64) -> bool {
    crate::js::is_safe_integer(s) && (RESTART_SECONDS_MIN..=RESTART_SECONDS_MAX).contains(&s)
}

/// `restartSoonText(s)`: the line a player reads.
pub fn restart_soon_text(s: f64) -> String {
    let m = dfo_motor::jsmath::max(1.0, crate::js::round(s / 60.0));
    let unit = if m == 1.0 { "minute" } else { "minutes" };
    format!(
        "The server restarts in about {} {unit}. Your game is saved now. You can sign in again after the restart.",
        crate::js::num_str(m)
    )
}
