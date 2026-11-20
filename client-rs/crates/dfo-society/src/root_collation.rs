//! `String.prototype.localeCompare` in Node's default locale (ICU's root collation, en-US) over the characters a
//! faction name holds. FACTION.TXT's names are printable ASCII, and ICU's root order over printable ASCII is a fixed
//! table: no contractions or expansions, punctuation not ignorable, accents absent. So a comparison is two levels:
//! each character's primary weight (case folded), then case (lower before upper). The table ships as a constant,
//! so the client needs no collation data at runtime.

use std::cmp::Ordering;

/// ICU root's primary order of printable ASCII, letters once (case is the tertiary level).
/// `conformance/society_guild.fixture.mjs` checks it against Node's sort of every printable ASCII character.
pub const ROOT_ASCII_ORDER: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";

/// A character's primary weight. Printable ASCII by the table; anything else after every ASCII letter by code
/// point.
// shortcut: non-ASCII is ordered by code point, not by ICU's table; a name with accents needs the real table.
fn primary(c: char) -> u32 {
    let folded = c.to_ascii_lowercase();
    match ROOT_ASCII_ORDER.find(folded) {
        Some(i) if c.is_ascii() => i as u32,
        _ => 0x100 + c as u32,
    }
}

/// `a.localeCompare(b)`'s sign as Node answers it for printable ASCII.
pub fn root_compare(a: &str, b: &str) -> Ordering {
    let p = a.chars().map(primary).cmp(b.chars().map(primary));
    if p != Ordering::Equal {
        return p;
    }
    let case = |c: char| u8::from(c.is_ascii_uppercase());
    a.chars().map(case).cmp(b.chars().map(case))
}
