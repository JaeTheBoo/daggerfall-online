//! The moderator's chat commands, `/mute` and `/unmute` (src/net/moderation.js). This side decides nothing about
//! authority: it parses, finds the one account a name belongs to, and asks the account service, which decides and
//! signs the order the relay checks.

use std::sync::LazyLock;

use dfo_wire::relay::law::core::sanitize_name_str;
use regex::Regex;

use super::re;
use crate::js::{is_safe_integer, number, trim};

/// `MUTE_MAX_MIN`: the longest one mute may run, in minutes (a week).
pub const MUTE_MAX_MIN: f64 = 7.0 * 24.0 * 60.0;
/// `MUTE_DEFAULT_MIN`: a mute with no minutes given.
pub const MUTE_DEFAULT_MIN: f64 = 30.0;
/// `MUTE_USAGE`.
pub const MUTE_USAGE: &str = "Usage: /mute <name> [minutes], or /unmute <name>.";

/// `muteRangeText()`: the command's refusal and the service's `bad-minutes`, from the bound.
pub fn mute_range_text() -> String {
    "A mute is 1 to 10080 minutes (one week).".into()
}

/// A moderation line, parsed (`parseModCommand`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum ModCommand {
    Mute {
        name: String,
        minutes: f64,
    },
    Unmute {
        name: String,
    },
    /// A command typed wrong: said, not sent as chat.
    Error(String),
}

static LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^/((?i:mute|unmute))(?:\s+((?s:.)*))?$"));
// `.` as JS reads it: anything but a line terminator.
static TAIL: LazyLock<Regex> = LazyLock::new(|| re(r"^([^\n\r\u{2028}\u{2029}]*[^\s])\s+([0-9]+)$"));

/// `parseModCommand(text)`: a moderation line, or `None` when it is not one. A name may hold spaces, so the minutes
/// are the last word, and only when that word is a number.
pub fn parse_mod_command(text: &str) -> Option<ModCommand> {
    let m = LINE.captures(trim(text))?;
    let op = m[1].to_ascii_lowercase();
    let rest = trim(m.get(2).map_or("", |g| g.as_str()));
    if op == "unmute" {
        return Some(if rest.is_empty() {
            ModCommand::Error(MUTE_USAGE.into())
        } else {
            ModCommand::Unmute { name: rest.into() }
        });
    }
    let tail = TAIL.captures(rest);
    let name = tail.as_ref().map_or(rest, |t| t.get(1).map_or("", |g| g.as_str()));
    if name.is_empty() {
        return Some(ModCommand::Error(MUTE_USAGE.into()));
    }
    let minutes = tail.as_ref().map_or(MUTE_DEFAULT_MIN, |t| number(&t[2]));
    if !is_safe_integer(minutes) || !(1.0..=MUTE_MAX_MIN).contains(&minutes) {
        return Some(ModCommand::Error(mute_range_text()));
    }
    Some(ModCommand::Mute { name: name.into(), minutes })
}

/// A peer the session holds, as a mute reads it: its shown name and the verified account the relay read off its
/// token (`None` until the relay has named it).
#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    pub name: String,
    pub sub: Option<String>,
}

/// The one account a name belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub sub: String,
    pub name: String,
}

/// `resolveTarget(session, name)`: the ONE account a typed name belongs to among `peers`, or the line refusing it.
/// Two accounts by one name is a refusal, never a guess.
pub fn resolve_target(peers: &[Peer], name: &str) -> Result<Target, String> {
    let want = sanitize_name_str(name).to_lowercase();
    // sub -> shown name, in first-seen order: one account on two tabs is still one player
    let mut found: Vec<(String, String)> = Vec::new();
    let mut unaccounted = false;
    for p in peers {
        if sanitize_name_str(&p.name).to_lowercase() != want {
            continue;
        }
        match p.sub.as_deref().filter(|s| !s.is_empty()) {
            Some(sub) => match found.iter_mut().find(|(s, _)| s == sub) {
                Some(row) => row.1 = p.name.clone(),
                None => found.push((sub.into(), p.name.clone())),
            },
            None => unaccounted = true,
        }
    }
    match found.len() {
        1 => {
            let (sub, name) = found.remove(0);
            Ok(Target { sub, name })
        }
        n if n > 1 => Err(format!("{n} players are called {name}. Nobody was muted.")),
        _ if unaccounted => Err(format!("{name} cannot be muted from here yet. Try again in a moment.")),
        _ => Err(format!("Nobody called {name} is online.")),
    }
}

/// The account service's answer to a mute (`muteAccount`): its refusal word, or the signed order and the name it
/// knows the account by.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MuteAnswer {
    pub ok: bool,
    pub error: Option<String>,
    pub order: Option<String>,
    pub name: Option<String>,
}

impl MuteAnswer {
    /// The signed order to carry into every room the client holds, if the service sent one.
    pub fn order(&self) -> Option<&str> {
        self.order.as_deref().filter(|o| self.ok && !o.is_empty())
    }
}

/// `muteNamed`'s line, after the ask: `carried` is how many rooms took the order (`sendMuteOrder`); `refusal` the
/// host's words for a refusal (src/net/accountClient.js). `minutes` 0 lifts the mute.
pub fn mute_named_line(
    who: &Target,
    minutes: f64,
    answer: &MuteAnswer,
    carried: usize,
    refusal: impl Fn(&str) -> String,
) -> String {
    if !answer.ok {
        return refusal(answer.error.as_deref().unwrap_or("server"));
    }
    let shown = answer.name.as_deref().unwrap_or(&who.name);
    if minutes == 0.0 || minutes.is_nan() {
        return format!("{shown} can chat again.");
    }
    let count = format!("{} {}", crate::js::num_str(minutes), if minutes == 1.0 { "minute" } else { "minutes" });
    if carried > 0 {
        format!("{shown} is muted for {count}.")
    } else {
        format!("{shown} is muted for {count}. It takes effect when they next connect.")
    }
}

/// `mutedText(until, nowS)`: the line a muted player reads. `until` is epoch seconds, 0 lifted; minutes round up.
pub fn muted_text(until: f64, now_s: f64) -> String {
    if until == 0.0 || until.is_nan() || until <= now_s {
        return "You can chat again.".into();
    }
    let left = crate::js::jsmath::ceil((until - now_s) / 60.0);
    let unit = if left == 1.0 { "more minute" } else { "more minutes" };
    format!("You are muted for {} {unit}.", crate::js::num_str(left))
}

/// `mutedNotices()`: one notice per event. An order arrives once per room within a breath; a later try to talk is a
/// new event and is said again.
#[derive(Clone, Debug)]
pub struct MutedNotices {
    window_ms: f64,
    last: Option<(f64, f64)>,
}

impl Default for MutedNotices {
    fn default() -> Self {
        Self::new(2000.0)
    }
}

impl MutedNotices {
    /// A notice keeper with its own window, ms.
    pub fn new(window_ms: f64) -> Self {
        Self { window_ms, last: None }
    }
    /// Whether the mute until `until`, heard at `now_ms`, is said.
    pub fn say(&mut self, until: f64, now_ms: f64) -> bool {
        if let Some((u, at)) = self.last {
            if u == until && now_ms - at < self.window_ms {
                return false;
            }
        }
        self.last = Some((until, now_ms));
        true
    }
}
