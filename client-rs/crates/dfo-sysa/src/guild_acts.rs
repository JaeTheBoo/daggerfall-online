//! `src/systems/guildActs.js`: the judge's guild acts - the parts that stand without the faction book. With no book
//! (the page's own run) every rule answers ok and nothing moves; the joins, reviews and regard over a book are
//! guilds.js's and src/systems/faction/factionRep.js's, which this crate does not hold.

use serde_json::Value;

use crate::js::{is_safe_integer, truthy};

/// `ROLL_BOOK_RANK_MAX` (src/net/npcChapterLaw.js): the Roll's rank ceiling.
pub const ROLL_BOOK_RANK_MAX: f64 = 7.0;

pub const GUILD_ACT_NOT_TAKEN: &str = "The guild will not take you now.";
pub const GUILD_ACT_NOT_MEMBER: &str = "You are not a member of this guild.";

/// A rule's answer: ok, or refused with its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActAnswer {
    pub ok: bool,
    pub text: String,
}

/// `GUILD_RULES.guildJoin` / `.guildReview` with no faction book: ok, nothing moves.
pub fn no_book_answer() -> ActAnswer {
    ActAnswer { ok: true, text: String::new() }
}

/// The review's ceiling: `a.c` where it is a safe integer, never past the Roll's own.
pub fn rank_ceiling(c: &Value) -> f64 {
    match c.as_f64() {
        Some(x) if is_safe_integer(x) => x.min(ROLL_BOOK_RANK_MAX),
        _ => ROLL_BOOK_RANK_MAX,
    }
}
/// What the Roll still owes the guild (`a.o`), 0 for anything not a safe integer.
pub fn owed(o: &Value) -> f64 {
    o.as_f64().filter(|x| is_safe_integer(*x)).unwrap_or(0.0)
}
/// The classic minutes the character's own date is read from (`lastGameMinutes`, floored; 0 when not finite).
pub fn own_minutes(entity: &Value) -> f64 {
    entity.get("lastGameMinutes").and_then(Value::as_f64).filter(|m| m.is_finite()).map_or(0.0, f64::floor)
}
/// A vampire's guilds are the vampire's own set (`vampireOf`).
pub fn vampire_of(entity: &Value) -> bool {
    let r = entity.get("racialOverride").cloned().unwrap_or(Value::Null);
    truthy(&r) && !r.get("ended").is_some_and(truthy) && r.get("racial").and_then(Value::as_str) == Some("vampirism")
}
