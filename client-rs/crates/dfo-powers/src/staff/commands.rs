//! The staff's chat commands (src/net/staffCommands.js) and `/relay`'s words (src/net/relayCfg.js
//! `parseRelayCfgCommand`). The client parses; the relay checks the staff claim on every ask it carries.

use std::sync::LazyLock;

use regex::Regex;

use super::re;
use crate::js::{js_len, js_slice, trim};

/// `STAFF_GLYPHS`: the glyphs that open the staff's commands.
pub const STAFF_GLYPHS: [&str; 3] = ["dev", "dm", "shadowfang"];

/// `isStaff`: whether a player wearing `glyphs` is staff.
pub fn is_staff<S: AsRef<str>>(glyphs: &[S]) -> bool {
    glyphs.iter().any(|g| STAFF_GLYPHS.contains(&g.as_ref()))
}

/// `STAFF_COMMANDS`: the command names, lowercase.
pub const STAFF_COMMANDS: [&str; 8] = ["tp", "tpa", "god", "fly", "heal", "pos", "staff", "relay"];

// BAY-OWN: `/tp <x> <y>` takes the Bay's own travel map grid (MapsFile 1000 x 500), as the JS command does;
// places past the Bay are reached by name.
/// `TP_MAP_W`: the travel map's width in pixels.
pub const TP_MAP_W: f64 = 1000.0;
/// `TP_MAP_H`: the travel map's height in pixels.
pub const TP_MAP_H: f64 = 500.0;

/// `STAFF_HELP_LINES`: the lines `/staff` shows.
pub const STAFF_HELP_LINES: [&str; 10] = [
    "Staff commands:",
    "/tp <place> - to a named place: any on the Bay, past it a city or town the map names",
    "/tp <x> <y> - to a map pixel (x 0-999, y 0-499)",
    "/tp @<player> - to their exact live position",
    "/tpa <player> - bring them to you (admins and Shadow Fang)",
    "/god [on|off] - take no damage",
    "/fly [on|off] - levitate",
    "/heal - restore health, fatigue and magicka",
    "/pos - show your position",
    "/relay [<setting> <value>|-] - server settings (developers only)",
];

/// src/net/relayCfg.js `RELAY_CFG_KEYS`: the relay settings `/relay` may name.
pub const RELAY_CFG_KEYS: [&str; 27] = [
    "bossBody",
    "gateRole",
    "serpentRole",
    "sdRole",
    "gateThread",
    "serpentThread",
    "sdThread",
    "egThread",
    "ktRole",
    "ktThread",
    "egDrain",
    "groundGate",
    "grantMode",
    "grantRoll",
    "grantStrip",
    "grantDoor",
    "cellSeed",
    "leaseDoor",
    "lootDoor",
    "sdCollapse",
    "ownMode",
    "claims",
    "moves",
    "eventKills",
    "arenaPvp",
    "stockLaw",
    "bossBlows",
];

/// src/net/relayCfg.js `RELAY_CFG_VALUE_MAX`: a setting's longest value, in UTF-16 units.
pub const RELAY_CFG_VALUE_MAX: usize = 512;

/// What a staff line is (`parseStaffCommand`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum StaffCommand {
    /// `/tp <place>`: the typed name, at most 64 UTF-16 units.
    TpPlace(String),
    /// `/tp <x> <y>`: a travel-map pixel.
    TpPixel {
        px: f64,
        py: f64,
    },
    /// `/tp @<player>`.
    TpPlayer(String),
    /// `/tpa <player>`: bring that player here.
    Tpa(String),
    /// `/god`, with the state it sets.
    God(bool),
    /// `/fly`, with the state it sets.
    Fly(bool),
    Heal,
    Pos,
    Staff,
    /// `/relay` alone: the settings listed.
    RelayList,
    /// `/relay <k> <v>`; `None` hands the setting back to the Worker's var (`-`).
    Relay {
        k: &'static str,
        v: Option<String>,
    },
    /// A line in a shape its command refuses, in words.
    Error(String),
}

static LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^/([A-Za-z]+)(?:\s+((?s:.)*))?$"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(r"\s+"));
static DIGITS: LazyLock<Regex> = LazyLock::new(|| re(r"^[0-9]+$"));
static RELAY_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^([^\s]+)\s*((?s:.)*)$"));

/// `onOff`: `on`, `off`, or nothing (a flip of `was`); anything else is `None`.
fn on_off(word: Option<&str>, was: bool) -> Option<bool> {
    match word {
        Some("on") => Some(true),
        Some("off") => Some(false),
        None => Some(!was),
        Some(_) => None,
    }
}

/// `parseStaffCommand(text, { god, fly })`: what a staff line is, or `None` when it is not one of the commands.
/// `god` and `fly` are the toggles' present state, so a bare `/god` flips it.
pub fn parse_staff_command(text: &str, god: bool, fly: bool) -> Option<StaffCommand> {
    use StaffCommand as C;
    let m = LINE.captures(trim(text))?;
    let name = m[1].to_lowercase();
    if !STAFF_COMMANDS.contains(&name.as_str()) {
        return None;
    }
    let collapsed = SPACES.replace_all(m.get(2).map_or("", |g| g.as_str()), " ");
    let rest = trim(&collapsed);
    let words: Vec<&str> = if rest.is_empty() { vec![] } else { rest.split(' ').collect() };
    let cmd = match name.as_str() {
        "tp" => {
            if rest.is_empty() {
                C::Error("Usage: /tp <place>, /tp <x> <y>, or /tp @<player>.".into())
            } else if let Some(p) = rest.strip_prefix('@') {
                let player = trim(p);
                if player.is_empty() {
                    C::Error("Usage: /tp @<player>.".into())
                } else {
                    C::TpPlayer(player.into())
                }
            } else if words.len() == 2 && words.iter().all(|w| DIGITS.is_match(w)) {
                let px: f64 = words[0].parse().unwrap_or(f64::INFINITY);
                let py: f64 = words[1].parse().unwrap_or(f64::INFINITY);
                if px >= TP_MAP_W || py >= TP_MAP_H {
                    C::Error("A map pixel is x 0-999, y 0-499.".into())
                } else {
                    C::TpPixel { px, py }
                }
            } else {
                C::TpPlace(js_slice(rest, 64))
            }
        }
        "tpa" => {
            let player = js_slice(trim(rest.strip_prefix('@').unwrap_or(rest)), 64);
            if player.is_empty() {
                C::Error("Usage: /tpa <player>.".into())
            } else {
                C::Tpa(player)
            }
        }
        "god" | "fly" => {
            let usage = || C::Error(format!("Usage: /{name} [on|off]."));
            if words.len() > 1 {
                usage()
            } else {
                let was = if name == "god" { god } else { fly };
                let lower = words.first().map(|w| w.to_lowercase());
                match on_off(lower.as_deref(), was) {
                    None => usage(),
                    Some(on) if name == "god" => C::God(on),
                    Some(on) => C::Fly(on),
                }
            }
        }
        "relay" => parse_relay_cfg_command(rest),
        _ if !words.is_empty() => C::Error(format!("/{name} takes nothing after it.")),
        "heal" => C::Heal,
        "pos" => C::Pos,
        _ => C::Staff,
    };
    Some(cmd)
}

/// src/net/relayCfg.js `parseRelayCfgCommand(rest)`: `/relay`'s words after the command.
pub fn parse_relay_cfg_command(rest: &str) -> StaffCommand {
    let text = trim(rest);
    if text.is_empty() {
        return StaffCommand::RelayList;
    }
    let m = RELAY_LINE.captures(text);
    let first = m.as_ref().map_or("", |m| m.get(1).map_or("", |g| g.as_str()));
    let Some(k) = RELAY_CFG_KEYS.iter().find(|x| x.to_lowercase() == first.to_lowercase()) else {
        return StaffCommand::Error(format!(
            "No relay setting called \"{}\" - {}.",
            js_slice(first, 24),
            RELAY_CFG_KEYS.join(", ")
        ));
    };
    let v = trim(m.as_ref().map_or("", |m| m.get(2).map_or("", |g| g.as_str())));
    if v.is_empty() {
        return StaffCommand::Error(format!(
            "Usage: /relay {k} <value>, or /relay {k} - to hand it back to the Worker's var."
        ));
    }
    if js_len(v) > RELAY_CFG_VALUE_MAX {
        return StaffCommand::Error(format!("A setting is {RELAY_CFG_VALUE_MAX} characters at most."));
    }
    StaffCommand::Relay { k, v: (v != "-").then(|| v.to_string()) }
}

static FOLD_DASH: LazyLock<Regex> = LazyLock::new(|| re(r"[\s-]+"));

/// `fold`: a name for matching - lowercase, apostrophes dropped, a hyphen a space, spaces single.
pub fn fold(s: &str) -> String {
    let lower = s.to_lowercase().replace(['\'', '\u{2019}'], "");
    trim(&FOLD_DASH.replace_all(&lower, " ")).to_string()
}

/// `findPlace(places, typed)`: the index of the place a typed name means among `names` - an exact name first, then
/// one the name begins, then one it contains; the shortest of the first rung that holds any.
pub fn find_place<S: AsRef<str>>(names: &[S], typed: &str) -> Option<usize> {
    let want = fold(typed);
    if want.is_empty() {
        return None;
    }
    let mut rungs: [Option<(usize, usize)>; 3] = [None; 3];
    for (i, name) in names.iter().enumerate() {
        let n = fold(name.as_ref());
        if n.is_empty() {
            continue;
        }
        let r = if n == want {
            0
        } else if n.starts_with(&want) {
            1
        } else if n.contains(&want) {
            2
        } else {
            continue;
        };
        let len = js_len(&n);
        if rungs[r].is_none_or(|(_, best)| len < best) {
            rungs[r] = Some((i, len));
        }
    }
    rungs.iter().flatten().next().map(|(i, _)| *i)
}

/// `findPlayer(players, typed)`: the index of the player a typed name means - exact (folded), else the first it begins.
pub fn find_player<S: AsRef<str>>(names: &[S], typed: &str) -> Option<usize> {
    let want = fold(typed);
    if want.is_empty() {
        return None;
    }
    let mut begins = None;
    for (i, name) in names.iter().enumerate() {
        let n = fold(name.as_ref());
        if n == want {
            return Some(i);
        }
        if begins.is_none() && n.starts_with(&want) {
            begins = Some(i);
        }
    }
    begins
}
