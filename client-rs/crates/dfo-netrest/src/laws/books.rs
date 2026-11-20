//! The books' fixed words and clocks the page shows: `src/net/motherlodeBook.js`, `src/net/playClock.js`, `src/net/noticeBook.js`,
//! `src/net/writBook.js`, `src/net/townEconBook.js`, `src/net/npcHallBook.js`. Each book's loop over the account client is the host's.
//!
//! Full paths of the JS this module ports: `src/net/motherlodeBook.js`, `src/net/noticeBook.js`,
//! `src/net/npcHallBook.js`, `src/net/townEconBook.js`, `src/net/writBook.js`.

use crate::js::num_str;

/// `src/net/motherlodeBook.js` MOTHERLODE_READ_MS.
pub const MOTHERLODE_READ_MS: f64 = 5.0 * 60_000.0;
/// `src/net/motherlodeBook.js` MOTHERLODE_RETRY_MS.
pub const MOTHERLODE_RETRY_MS: f64 = 60_000.0;
/// `src/net/motherlodeBook.js` MOTHERLODE_WATCH_KEPT.
pub const MOTHERLODE_WATCH_KEPT: usize = 8;
/// `src/net/motherlodeBook.js` MOTHERLODE_ACT_S.
pub const MOTHERLODE_ACT_S: f64 = 120.0;
/// `src/net/motherlodeBook.js` MOTHERLODE_TURN_SPREAD_MS.
pub const MOTHERLODE_TURN_SPREAD_MS: f64 = 90_000.0;
/// `src/net/motherlodeBook.js` MOTHERLODE_ME_MS.
pub const MOTHERLODE_ME_MS: f64 = 1000.0;

/// `src/net/motherlodeBook.js` MOTHERLODE_TEXT.warn.
pub fn motherlode_warn_text(ore: &str, place: &str, minutes: f64) -> String {
    format!(
        "The surveyors report a Motherlode of {ore} will break ground in {place} in {} minutes. Look for it on your compass.",
        num_str(minutes)
    )
}
/// `src/net/motherlodeBook.js` MOTHERLODE_TEXT.risen.
pub fn motherlode_risen_text(ore: &str, place: &str) -> String {
    format!("A Motherlode of {ore} has broken ground in {place}. The first 20 miners to strike it each find 10 silver.")
}
/// `src/net/motherlodeBook.js` MOTHERLODE_TEXT.watch.
pub const MOTHERLODE_WATCH_TEXT: &str =
    "The Watch has not seen you on the Motherlode lately. Keep moving on its ground: the Watch checks every 2 minutes.";
/// `src/net/motherlodeBook.js` MOTHERLODE_TEXT.found.
pub const MOTHERLODE_FOUND_TEXT: &str = "You have found your Motherlode today. Another breaks ground tomorrow.";
/// `src/net/motherlodeBook.js` MOTHERLODE_TEXT.full.
pub const MOTHERLODE_FULL_TEXT: &str = "Its twenty miners have struck it. The Motherlode is spent.";

/// `src/net/playClock.js` PLAY_BEAT_S: how often a visible tab knocks (a beat with no number in it).
pub const PLAY_BEAT_S: f64 = 300.0;
/// `src/net/playClock.js` PLAY_GRACE_S: the widest gap one beat may credit.
pub const PLAY_GRACE_S: f64 = 2.0 * PLAY_BEAT_S;

/// `src/net/noticeBook.js` NOTICE_SEEN_KEY.
pub const NOTICE_SEEN_KEY: &str = "notice1.seen";
/// `src/net/noticeBook.js` NOTICE_SEEN_MAX.
pub const NOTICE_SEEN_MAX: usize = 200;
/// `src/net/noticeBook.js` NOTICE_TRIES.
pub const NOTICE_TRIES: usize = 3;
/// `src/net/noticeBook.js` NOTICE_RETRY_MS.
pub const NOTICE_RETRY_MS: [f64; 2] = [400.0, 1500.0];
/// `src/net/noticeBook.js` NOTE_LETTER_START: a letter's first words, by the note's button.
pub const NOTE_LETTER_START: [(&str, &str); 3] = [
    ("party", "I would like to join your party."),
    ("guild", "I would like to join your guild."),
    ("duel", "I accept your challenge. Where shall we meet?"),
];
/// `src/net/noticeBook.js` NOTE_LETTER_LOST.
pub const NOTE_LETTER_LOST: &str = "Your letters could not be opened. The note is still on the board.";

/// `src/net/writBook.js` WRIT_KEPT_KEY.
pub const WRIT_KEPT_KEY: &str = "prof6.kept";
/// `src/net/writBook.js` WRIT_TRIES.
pub const WRIT_TRIES: usize = 3;
/// `src/net/writBook.js` WRIT_RETRY_MS.
pub const WRIT_RETRY_MS: [f64; 2] = [400.0, 1500.0];
/// `src/net/writBook.js` WRIT_ID_MS.
pub const WRIT_ID_MS: f64 = 10.0 * 60_000.0;
/// `src/net/writBook.js` WRIT_MOVED: the answers that say the board a press was made from has moved.
pub const WRIT_MOVED: [&str; 4] = ["writ-gone", "writ-short", "writ-moved", "no-writ"];
/// `src/net/writBook.js` WRIT_KEPT_TEXT.
pub const WRIT_KEPT_TEXT: &str = "The counting-house has your piece and will settle the commission when it answers.";

/// `src/net/townEconBook.js` TOWN_ECON_WATCH_KEY.
pub const TOWN_ECON_WATCH_KEY: &str = "townecon.watch";
/// `src/net/townEconBook.js` TOWN_ECON_WATCH_HELD_MAX.
pub const TOWN_ECON_WATCH_HELD_MAX: usize = 60;
/// `src/net/townEconBook.js` TOWN_ECON_CLAIM_EVERY_MS.
pub const TOWN_ECON_CLAIM_EVERY_MS: f64 = 10.0 * 60_000.0;
/// `src/net/townEconBook.js` TOWN_ECON_RETRY_MS.
pub const TOWN_ECON_RETRY_MS: f64 = 30_000.0;
/// `src/net/townEconBook.js` TOWN_ECON_REPORTED_KEY.
pub const TOWN_ECON_REPORTED_KEY: &str = "townecon.towns";
/// `src/net/townEconBook.js` TOWN_ECON_REPORTED_MAX.
pub const TOWN_ECON_REPORTED_MAX: usize = 200;
/// `src/net/townEconBook.js` TOWN_ECON_DONE.
pub const TOWN_ECON_DONE: f64 = 1_000_000.0;
/// `src/net/townEconBook.js` TOWN_ECON_STOPS.
pub const TOWN_ECON_STOPS: [&str; 4] = ["towns-need-account", "no-session", "auth", "towns-closed"];
/// `src/net/townEconBook.js` TOWN_ECON_DUE_LOOK_MS.
pub const TOWN_ECON_DUE_LOOK_MS: f64 = 30_000.0;
/// `src/net/townEconBook.js` TOWN_SEA_SEEN_MAX.
pub const TOWN_SEA_SEEN_MAX: usize = 8;

/// `src/net/npcHallBook.js` HALL_REPORTED_KEY.
pub const HALL_REPORTED_KEY: &str = "chap2.halls";
/// `src/net/npcHallBook.js` HALL_DONE.
pub const HALL_DONE: f64 = 1_000_000.0;
/// `src/net/npcHallBook.js` HALL_REPORTED_MAX.
pub const HALL_REPORTED_MAX: usize = 200;
/// `src/net/npcHallBook.js` HALL_STOPS.
pub const HALL_STOPS: [&str; 4] = ["chapters-closed", "halls-need-account", "no-session", "auth"];
