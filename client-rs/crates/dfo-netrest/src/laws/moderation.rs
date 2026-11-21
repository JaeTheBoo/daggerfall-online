//! `src/net/moderation.js`: a moderator's /mute and /unmute read off the chat line, the lines a mute's answer and a muted
//! player read, and the one-notice-per-event gate. Finding the account a name belongs to reads the wire's name law
//! (`sanitizeName`, dfo-wire's) and the mute itself is the account service's call: not ported here.

use crate::js::{jsmath, num_str};

/// `src/net/moderation.js` MUTE_MAX_MIN: a week.
pub const MUTE_MAX_MIN: f64 = 7.0 * 24.0 * 60.0;
/// `src/net/moderation.js` MUTE_DEFAULT_MIN.
pub const MUTE_DEFAULT_MIN: f64 = 30.0;
/// `src/net/moderation.js` MUTE_USAGE.
pub const MUTE_USAGE: &str = "Usage: /mute <name> [minutes], or /unmute <name>.";

/// `src/net/moderation.js` `muteRangeText()` (the English).
pub fn mute_range_text() -> String {
    format!("A mute is 1 to {} minutes (one week).", num_str(MUTE_MAX_MIN))
}

/// A moderation command: `src/net/moderation.js` `parseModCommand`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum ModCommand {
    /// Mute `name` for `minutes`.
    Mute {
        /// The name typed.
        name: String,
        /// The minutes.
        minutes: f64,
    },
    /// Lift `name`'s mute.
    Unmute {
        /// The name typed.
        name: String,
    },
    /// A command typed wrong: the line to say.
    Error(String),
}

use dfo_js::is_space as js_space;
fn line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `src/net/moderation.js` `parseModCommand(text)`: a line as a moderation command, or None. A name may hold a space, so the
/// minutes are the last word, and only when that word is a number.
pub fn parse_mod_command(text: &str) -> Option<ModCommand> {
    let t = text.trim_matches(js_space);
    let rest = t.strip_prefix('/')?;
    let word_len = rest.find(js_space).unwrap_or(rest.len());
    let op = rest[..word_len].to_ascii_lowercase();
    if op != "mute" && op != "unmute" {
        return None;
    }
    let rest = rest[word_len..].trim_matches(js_space);
    if op == "unmute" {
        return Some(if rest.is_empty() {
            ModCommand::Error(MUTE_USAGE.into())
        } else {
            ModCommand::Unmute { name: rest.into() }
        });
    }
    // `^(.*\S)\s+(\d+)$`: the trailing digits, after white space, after a name with no line break in it
    let digits_at = rest.len() - rest.bytes().rev().take_while(u8::is_ascii_digit).count();
    let before = &rest[..digits_at];
    let name_part = before.trim_end_matches(js_space);
    let tail = digits_at < rest.len()
        && name_part.len() < before.len()
        && !name_part.is_empty()
        && !name_part.chars().any(line_break);
    let (name, minutes) =
        if tail { (name_part, rest[digits_at..].parse::<f64>().unwrap_or(f64::NAN)) } else { (rest, MUTE_DEFAULT_MIN) };
    if name.is_empty() {
        return Some(ModCommand::Error(MUTE_USAGE.into()));
    }
    if !crate::js::is_safe_integer(minutes) || !(1.0..=MUTE_MAX_MIN).contains(&minutes) {
        return Some(ModCommand::Error(mute_range_text()));
    }
    Some(ModCommand::Mute { name: name.into(), minutes })
}

fn minutes_words(n: f64, more: bool) -> String {
    let m = if more { " more" } else { "" };
    format!("{}{m} minute{}", num_str(n), if n == 1.0 { "" } else { "s" })
}

/// `src/net/moderation.js` `muteNamed`'s line for the moderator: `carried` whether the order reached a room now.
pub fn mute_answer_text(name: &str, minutes: f64, carried: bool) -> String {
    if minutes == 0.0 || minutes.is_nan() {
        return format!("{name} can chat again.");
    }
    if carried {
        format!("{name} is muted for {}.", minutes_words(minutes, false))
    } else {
        format!("{name} is muted for {}. It takes effect when they next connect.", minutes_words(minutes, false))
    }
}

/// `src/net/moderation.js` `mutedText(until, nowS)`: the line a muted player reads, minutes rounded up.
pub fn muted_text(until: f64, now_s: f64) -> String {
    if until == 0.0 || until.is_nan() || until <= now_s {
        return "You can chat again.".into();
    }
    let left = jsmath::ceil((until - now_s) / 60.0);
    format!("You are muted for {}.", minutes_words(left, true))
}

/// `src/net/moderation.js` `mutedNotices({ windowMs })`: says one notice per event.
#[derive(Clone, Debug)]
pub struct MutedNotices {
    window_ms: f64,
    last: Option<(f64, f64)>,
}

impl MutedNotices {
    /// A gate with its window (the JS's default is 2000 ms).
    pub fn new(window_ms: f64) -> Self {
        Self { window_ms, last: None }
    }

    /// Whether this `until` at `now_ms` is said.
    pub fn pass(&mut self, until: f64, now_ms: f64) -> bool {
        if let Some((u, at)) = self.last {
            if u == until && now_ms - at < self.window_ms {
                return false;
            }
        }
        self.last = Some((until, now_ms));
        true
    }
}
