//! Small page laws: `src/net/delve/delveLink.js` `delveLayer` (the session's wiring itself is the host's) and
//! `src/net/safety/conduct.js` (the Code of Conduct's version and its English lines - the `t()` defaults).

use serde_json::Value;

use crate::peer::util::get;

/// src/net/delve/delveLink.js `delveLayer`: the layer of the room the session stands in - a whole number over 0, else 0.
pub fn delve_layer(session: Option<&Value>) -> f64 {
    get(session, "layer").and_then(Value::as_f64).filter(|l| crate::js::is_integer(*l) && *l > 0.0).unwrap_or(0.0)
}

/// src/net/safety/conduct.js `CONDUCT_VERSION`: the code's version, its date.
pub const CONDUCT_VERSION: &str = "2026-10-17";

/// src/net/safety/conduct.js `CONDUCT_VERSION_RE`: `^\d{4}-\d{2}-\d{2}$`.
pub fn conduct_version_ok(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

/// src/net/safety/conduct.js `conductTitle` (English).
pub const CONDUCT_TITLE: &str = "Code of Conduct";
/// src/net/safety/conduct.js `conductRules` (English): each a line of its own.
pub const CONDUCT_RULES: [&str; 6] = [
    "Treat everyone with respect. No harassment, bullying or threats, whether in chat, in names, in notes or anywhere else.",
    "No hate. Never attack anyone for their race, ethnicity, nationality, religion, sex, gender identity, sexual orientation (asexuality included), disability or age, not even as a joke.",
    "No sexual remarks aimed at other players, and nothing sexual involving minors, ever.",
    "Never share anyone's personal information, or ask for it.",
    "No spam, no scams, and no pretending to be staff.",
    "Trash talk about the game is fine. Attacking people is not.",
];
/// src/net/safety/conduct.js `conductConsequence` (English).
pub const CONDUCT_CONSEQUENCE: &str = "Breaking these rules leads to a mute, then longer mutes, then a ban. Moderators read every report, and an automated reviewer helps them sort what comes in. /block hides a player from you; /report sends their lines to the moderators.";
/// src/net/safety/conduct.js `conductAgreeLabel` (English).
pub const CONDUCT_AGREE: &str = "I agree";
/// src/net/safety/conduct.js `conductLaterLabel` (English).
pub const CONDUCT_LATER: &str = "Not now";
