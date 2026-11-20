//! The staff's `/glow` (src/systems/staffGlow.js): a glow word written on the weapon or Hand Wraps in the staff
//! member's own hands. Only the wire's thirteen words, so peers wear it as any glow.

use std::sync::LazyLock;

use regex::Regex;

use super::re;
use crate::js::{number, trim};

/// `GLOW_SET_COLOURS`: the colours `/glow` takes and the look each one is (`crimson` is the Gilded rung's).
pub const GLOW_SET_COLOURS: [(&str, &str); 7] = [
    ("fire", "fire"),
    ("frost", "frost"),
    ("shock", "shock"),
    ("arcane", "arcane"),
    ("crimson", "gilded"),
    ("brand", "brand"),
    ("edge", "edge"),
];
/// The looks with three strengths; the rest have one, 2.
const BANDED: [&str; 3] = ["fire", "frost", "shock"];

/// `GLOW_HELP_LINE`: the `/staff` line.
pub const GLOW_HELP_LINE: &str =
    "/glow <fire|frost|shock|arcane|crimson|brand|edge> [1-3] | off - set the glow of the weapon or wraps in your hands";
const USAGE: &str = "Usage: /glow <fire|frost|shock|arcane|crimson|brand|edge> [1-3], or /glow off.";

/// A `/glow` line, parsed (`parseGlowCommand`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum GlowCommand {
    /// The word to write (`fire3`, `gilded2`), or `None` to take the glow off.
    Set(Option<String>),
    /// A line its command refuses, in words.
    Error(String),
}

static LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^/[Gg][Ll][Oo][Ww](?:\s+((?s:.)*))?$"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(r"\s+"));

/// `parseGlowCommand(text)`: a `/glow` line, or `None` for another line. A banded colour is 3 unless a strength is
/// given.
pub fn parse_glow_command(text: &str) -> Option<GlowCommand> {
    let m = LINE.captures(trim(text))?;
    let lower = m.get(1).map_or("", |g| g.as_str()).to_lowercase();
    let words: Vec<&str> = SPACES.split(&lower).filter(|w| !w.is_empty()).collect();
    if words.len() == 1 && (words[0] == "off" || words[0] == "none") {
        return Some(GlowCommand::Set(None));
    }
    let look = if (1..=2).contains(&words.len()) {
        GLOW_SET_COLOURS.iter().find(|(c, _)| *c == words[0]).map(|(_, l)| *l)
    } else {
        None
    };
    let Some(look) = look else { return Some(GlowCommand::Error(USAGE.into())) };
    let banded = BANDED.contains(&look);
    if words.len() == 2 && !banded {
        return Some(GlowCommand::Error(format!("{} has one strength.", words[0])));
    }
    let level = match words.get(1) {
        None if banded => 3.0,
        None => 2.0,
        Some(w) => number(w),
    };
    if ![1.0, 2.0, 3.0].contains(&level) {
        return Some(GlowCommand::Error(USAGE.into()));
    }
    Some(GlowCommand::Set(Some(format!("{look}{level}"))))
}

/// A piece in the hands, as `/glow` reads and writes it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HeldItem {
    pub name: Option<String>,
    pub short_name: Option<String>,
    /// The item's group; only `Weapons` take a glow.
    pub group: String,
    /// The glow word set on it (src/systems/weaponGlow.js `GLOW_SET_FIELD`).
    pub glow_set: Option<String>,
}

/// `runGlowCommand(entity, c, changed)` on the pieces in the right hand, then the left (`None` for an empty hand):
/// writes the word on (or takes it off) each weapon there. Answers the line to show and whether a piece changed, so
/// the host saves.
pub fn run_glow_command(hands: [Option<&mut HeldItem>; 2], word: Option<&str>) -> (String, bool) {
    let mut names = Vec::new();
    for it in hands.into_iter().flatten().filter(|it| it.group == "Weapons") {
        it.glow_set = word.map(str::to_string);
        names.push(it.short_name.clone().or_else(|| it.name.clone()).unwrap_or_else(|| "weapon".into()));
    }
    if names.is_empty() {
        return ("Hold a weapon or wear Hand Wraps first.".into(), false);
    }
    let names = names.join(" and ");
    let line = if word.is_some() { format!("{names}: glow set.") } else { format!("{names}: set glow removed.") };
    (line, true)
}
