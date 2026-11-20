//! src/net/marksBook.js's pure half: the silver book's words, and its request id.
//! The book itself (createMarksBook, an async machine over the account door, the store and the realm) is not here.
//!
//! Full paths of the JS this module ports: `src/net/marksBook.js`.

use crate::js::{grouped, is_safe_integer};
use dfo_events::siege::link::marks_text;

/// src/net/marksBook.js `MARKS_PENDING_KEY`.
pub const MARKS_PENDING_KEY: &str = "marks1.pendingSale";
/// src/net/marksBook.js `FIND_DROPS`: refusals that strike no find and owe none.
pub const FIND_DROPS: [&str; 3] = ["marks-young", "progress-seat", "trade-held"];
/// src/net/marksBook.js `MARKS_FINAL`: refusals after which a kept sale may go.
pub const MARKS_FINAL: [&str; 7] =
    ["bad-marks", "marks-short", "marks-bank-cap", "marks-rate", "marks-rid", "marks-closed", "bad-region"];
/// src/net/marksBook.js `MARKS_TRIES`.
pub const MARKS_TRIES: u32 = 3;
/// src/net/marksBook.js `MARKS_RETRY_MS`.
pub const MARKS_RETRY_MS: [f64; 2] = [400.0, 1500.0];
/// src/net/marksBook.js `FIND_WORDS`: where a find was found.
pub const FIND_WORDS: [(&str, &str); 4] = [
    ("corpse", "on the body"),
    ("pile", "among the treasure"),
    ("search", "tucked in with the find"),
    ("gather", "while gathering"),
];
/// src/net/marksBook.js `FINDS_OWED_MAX`.
pub const FINDS_OWED_MAX: usize = 20;
/// src/net/marksBook.js `MARKS_OWED_KEY`.
pub const MARKS_OWED_KEY: &str = "marks1.owedFinds";
/// src/net/marksLaw.js `MARKS_COMBAT.perDay`: the day's combat silver.
pub const MARKS_COMBAT_PER_DAY: f64 = 150.0;
const CAP_TAIL: &str = "a day from breaches, town defenses, serpents, Redoubts and fallen stars.";

/// src/net/marksBook.js `mintMarksRid`: `m` and fifteen of base 36, from fifteen random bytes.
pub fn mint_marks_rid(bytes: &[u8; 15]) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    std::iter::once('m').chain(bytes.iter().map(|b| digits[usize::from(b % 36)] as char)).collect()
}

/// src/net/marksBook.js `MARKS_TEXT.struck`.
pub fn text_struck(n: f64, balance: f64) -> String {
    format!("{} added to your account. You now hold {}.", marks_text(n), marks_text(balance))
}

/// src/net/marksBook.js `MARKS_TEXT.capped` and its kin (`cappedRaid`, `cappedSerpent`, `cappedEg`): `what` is "breach",
/// "town", "serpent" or "Redoubt".
pub fn text_capped(what: &str) -> String {
    format!("No silver for this {what}. You can earn at most {} {CAP_TAIL}", marks_text(MARKS_COMBAT_PER_DAY))
}

/// src/net/marksBook.js `MARKS_TEXT.deed`: a guild deed this claim completed.
pub fn text_deed(n: f64, guild: Option<&str>) -> String {
    format!(
        "A deed for {}: three of its members fought together. {} added to its treasury.",
        guild.unwrap_or("your guild"),
        marks_text(n)
    )
}

/// src/net/marksBook.js `MARKS_TEXT.contract`: a guild contract's pay.
pub fn text_contract(pay: f64, guild: Option<&str>) -> String {
    format!("{} pays you {} under its contract.", guild.unwrap_or("A guild"), marks_text(pay))
}

/// src/net/marksBook.js `MARKS_TEXT.sold`.
pub fn text_sold(marks: f64, gold: f64) -> String {
    format!("The Bank buys {} for {} gold, paid into your account here.", marks_text(marks), grouped(gold))
}

/// src/net/marksBook.js `MARKS_TEXT.kept`.
pub const TEXT_KEPT: &str = "The Bank has your silver and will pay when the counting-house answers.";

/// src/net/marksBook.js `MARKS_TEXT.settled`.
pub fn text_settled(marks: f64, gold: f64) -> String {
    format!(
        "The Bank has finished counting: {} bought for {} gold, paid into your account.",
        marks_text(marks),
        grouped(gold)
    )
}

/// src/net/marksBook.js `MARKS_TEXT.movedIn`.
pub fn text_moved_in(marks: f64) -> String {
    format!("{} put in.", marks_text(marks))
}

/// src/net/marksBook.js `MARKS_TEXT.movedOut`.
pub fn text_moved_out(marks: f64) -> String {
    format!("{} taken out.", marks_text(marks))
}

/// src/net/marksBook.js `MARKS_TEXT.found`: a find struck, and the balance after it when it is a whole number.
pub fn text_found(n: f64, balance: Option<f64>, kind: &str) -> String {
    let wher = FIND_WORDS.iter().find(|(k, _)| *k == kind).map_or("among the treasure", |(_, w)| w);
    let held =
        balance.filter(|b| is_safe_integer(*b)).map_or(String::new(), |b| format!(" You hold {}.", marks_text(b)));
    format!("You find {} {wher}.{held}", marks_text(n))
}
