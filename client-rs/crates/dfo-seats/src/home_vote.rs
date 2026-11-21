//! A town's word on a player's house (`src/net/homeVoteLaw.js`): the votes, the score, when a home is shunned and its
//! decor hidden from all but its insiders, and the plaque's words. The account service keeps the votes
//! (server-account/src/homeVotes.js); the door casts and shows them.

use serde_json::Value;

use crate::js::{is_safe_int, num_str};

pub const HOME_VOTE_DOWN: f64 = -1.0;
pub const HOME_VOTE_UP: f64 = 1.0;
pub const HOME_VOTES_MAX: f64 = 30.0;
pub const HOME_VOTES_WINDOW_S: f64 = 3600.0;
/// `HOME_VOTE_AGE_S`: an account a week registered (src/net/nodeLaw.js WITNESS.ageS).
pub const HOME_VOTE_AGE_S: f64 = 7.0 * 86_400.0;
pub const HOME_VOTE_OWNER_MAX: usize = 64;
/// `HOME_SHUN_AT`: five votes down, net.
pub const HOME_SHUN_AT: f64 = -5.0;
pub const HOME_SHUNNED_LINE: &str = "Its decorations are hidden: the town has voted it down.";
pub const HOME_VOTE_GONE_LINE: &str = "Nobody owns that home any more.";

/// `homeVoteOk`: -1, +1, or 0 (withdrawn).
pub fn home_vote_ok(v: &Value) -> bool {
    matches!(v.as_f64(), Some(x) if x == -1.0 || x == 1.0 || x == 0.0)
}
/// `homeVoteOwnerOk`.
pub fn home_vote_owner_ok(o: &Value) -> bool {
    o.as_str().is_some_and(|s| !s.is_empty() && crate::js::js_len(s) <= HOME_VOTE_OWNER_MAX)
}
/// `homeScoreOf`: a score as the service answers it, 0 for none.
pub fn home_score_of(raw: &Value) -> f64 {
    raw.as_f64().filter(|x| is_safe_int(*x)).unwrap_or(0.0)
}
/// `homeMyVoteOf`: an account's own vote, 0 for none.
pub fn home_my_vote_of(raw: &Value) -> f64 {
    raw.as_f64().filter(|x| *x == HOME_VOTE_DOWN || *x == HOME_VOTE_UP).unwrap_or(0.0)
}
/// `homeShunned`: votes down to HOME_SHUN_AT.
pub fn home_shunned(score: &Value) -> bool {
    home_score_of(score) <= HOME_SHUN_AT
}
/// The client's registry row as the decor law reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HomeSeen {
    pub mine: bool,
    pub member: bool,
    pub insider: bool,
    pub score: Value,
}
/// `homeDecorShown`: whether a home's decor stands for the player looking. None (not an online home) shows it.
pub fn home_decor_shown(home: Option<&HomeSeen>) -> bool {
    let Some(h) = home else { return true };
    h.mine || h.member || h.insider || !home_shunned(&h.score)
}
/// `decorStaysShunned`: a hired trader stands at a shunned home.
pub fn decor_stays_shunned(station: Option<&str>) -> bool {
    station == Some("vendor")
}
/// `homeScoreText`: +3, 0, -2.
pub fn home_score_text(score: &Value) -> String {
    let n = home_score_of(score);
    if n > 0.0 {
        format!("+{}", num_str(n))
    } else {
        num_str(n)
    }
}
/// `homeVotesLine`: the door's line under a voted home.
pub fn home_votes_line(score: &Value, mine: f64) -> String {
    let tail = if mine == HOME_VOTE_UP {
        " (you voted up)"
    } else if mine == HOME_VOTE_DOWN {
        " (you voted down)"
    } else {
        ""
    };
    format!("Votes: {}{tail}", home_score_text(score))
}
/// `homeShunnedInsiderLine`: what a shunned home's insiders are told at its door.
pub fn home_shunned_insider_line(score: &Value, hall: bool) -> String {
    format!(
        "Votes: {}. {} decorations are hidden from other players.",
        home_score_text(score),
        if hall { "Your hall's" } else { "Your home's" }
    )
}
/// `homeVoteRefusalLine`: a refusal in its own words, else None.
pub fn home_vote_refusal_line(error: &str) -> Option<&'static str> {
    match error {
        "homes-need-account" => {
            Some("Voting on homes needs a username and password. Add them to this account to vote.")
        }
        "no-home" => Some(HOME_VOTE_GONE_LINE),
        _ => None,
    }
}
/// `homeVotedLine`: a vote landed, in words.
pub fn home_voted_line(vote: f64, score: &Value) -> String {
    let s = home_score_text(score);
    if vote == HOME_VOTE_UP {
        format!("You voted this home up. Its votes: {s}.")
    } else if vote == HOME_VOTE_DOWN {
        format!("You voted this home down. Its votes: {s}.")
    } else {
        format!("You took your vote back. Its votes: {s}.")
    }
}
