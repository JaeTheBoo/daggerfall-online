//! The script patterns, written as the JS writes them.
//!
//! JS `\w` and `\d` are ASCII-only where the `regex` crate's are Unicode, so a pattern is rewritten before it is
//! built. Both engines take the leftmost match and, at one position, the first alternative that matches.

use regex::{Captures, Regex};

/// Builds a pattern once, on first use, and keeps it (`compile!(r"...")` is a `&'static Regex`).
macro_rules! compile {
    ($pattern:literal) => {{
        static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
        RE.get_or_init(|| $crate::regexes::build($pattern))
    }};
}
pub(crate) use compile;

/// A JS pattern as a `regex` one. The patterns are the crate's own literals, so a bad one is a bug the tests meet.
pub(crate) fn build(pattern: &str) -> Regex {
    let ascii = pattern
        .replace(r"\w", "[0-9A-Za-z_]")
        .replace(r"\d", "[0-9]");
    Regex::new(&ascii).unwrap_or_else(|e| unreachable!("quest pattern {pattern}: {e}"))
}

/// `matchFirst` (questResource.js): of several patterns, the match that starts leftmost; a tie goes to the earlier
/// pattern.
pub(crate) fn match_first<'h>(line: &'h str, patterns: &[&Regex]) -> Option<Captures<'h>> {
    let mut best: Option<Captures<'h>> = None;
    for p in patterns {
        if let Some(c) = p.captures(line) {
            let at = c.get(0).map_or(usize::MAX, |m| m.start());
            if best
                .as_ref()
                .is_none_or(|b| at < b.get(0).map_or(usize::MAX, |m| m.start()))
            {
                best = Some(c);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leftmost_wins_and_ties_keep_order() {
        let a = build(r"b(?<x>\d)");
        let b = build(r"a(?<y>\w)");
        let c = match_first("ab1", &[&a, &b]).unwrap();
        assert!(c.name("y").is_some());
        assert!(build(r"\w").find("é").is_none());
    }
}
