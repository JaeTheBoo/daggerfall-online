//! `src/net/staffCommands.js`: the staff's chat commands read off a line, and the place or player a typed name means. The
//! relay's own settings (`/relay`) are `src/net/relayCfg.js`'s words: the line is handed on unread.

use serde_json::Value;

/// `src/net/staffCommands.js` STAFF_GLYPHS.
pub const STAFF_GLYPHS: [&str; 3] = ["dev", "dm", "shadowfang"];
/// `src/net/staffCommands.js` STAFF_COMMANDS.
pub const STAFF_COMMANDS: [&str; 8] = ["tp", "tpa", "god", "fly", "heal", "pos", "staff", "relay"];
/// `src/net/staffCommands.js` TP_MAP_W: the Bay's map's pixels across (a `/tp x y` is the Bay's own).
pub const TP_MAP_W: f64 = 1000.0;
/// `src/net/staffCommands.js` TP_MAP_H.
pub const TP_MAP_H: f64 = 500.0;
/// `src/net/staffCommands.js` STAFF_HELP_LINES.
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

/// `src/net/staffCommands.js` `isStaff(glyphs)`.
pub fn is_staff(glyphs: &Value) -> bool {
    glyphs.as_array().is_some_and(|g| g.iter().any(|x| x.as_str().is_some_and(|s| STAFF_GLYPHS.contains(&s))))
}

/// A staff line: `src/net/staffCommands.js` `parseStaffCommand`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum StaffCommand {
    /// `/tp <place>`, the name cut to 64 UTF-16 units.
    TpPlace(String),
    /// `/tp <x> <y>`.
    TpPixel(f64, f64),
    /// `/tp @<player>`.
    TpPlayer(String),
    /// `/tpa <player>`.
    Tpa(String),
    /// `/god` or `/fly`, and whether it is now on.
    Toggle(&'static str, bool),
    /// `/heal`, `/pos` or `/staff`.
    Plain(&'static str),
    /// `/relay` and the rest of its line, for `src/net/relayCfg.js parseRelayCfgCommand`.
    Relay(String),
    /// A line in a shape its command refuses: the words.
    Error(String),
}

use dfo_js::is_space as js_space;

/// `.replace(/\s+/g, ' ').trim()`.
fn squeeze(s: &str) -> String {
    s.split(js_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// `String.prototype.slice(0, n)` in UTF-16 units.
fn cut(s: &str, n: usize) -> String {
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<u16>>())
}

/// `src/net/staffCommands.js` `parseStaffCommand(text, now)`: a staff line, or None when it is not one; `god`/`fly` the
/// toggles' present state, so a bare one flips it.
pub fn parse_staff_command(text: &str, god: bool, fly: bool) -> Option<StaffCommand> {
    let t = text.trim_matches(js_space);
    let body = t.strip_prefix('/')?;
    let n = body.bytes().take_while(u8::is_ascii_alphabetic).count();
    let after = &body[n..];
    if n == 0 || !(after.is_empty() || after.starts_with(js_space)) {
        return None;
    }
    let name = body[..n].to_ascii_lowercase();
    let name: &'static str = STAFF_COMMANDS.iter().find(|c| **c == name)?;
    let rest = squeeze(after);
    let words: Vec<&str> = if rest.is_empty() { Vec::new() } else { rest.split(' ').collect() };
    let err = |s: String| Some(StaffCommand::Error(s));
    match name {
        "tp" => {
            if rest.is_empty() {
                return err("Usage: /tp <place>, /tp <x> <y>, or /tp @<player>.".into());
            }
            if let Some(p) = rest.strip_prefix('@') {
                let player = p.trim_matches(js_space);
                return if player.is_empty() {
                    err("Usage: /tp @<player>.".into())
                } else {
                    Some(StaffCommand::TpPlayer(player.into()))
                };
            }
            if words.len() == 2 && words.iter().all(|w| w.bytes().all(|b| b.is_ascii_digit())) {
                let (px, py) = (words[0].parse().unwrap_or(f64::NAN), words[1].parse().unwrap_or(f64::NAN));
                if px >= TP_MAP_W || py >= TP_MAP_H {
                    return err("A map pixel is x 0-999, y 0-499.".into());
                }
                return Some(StaffCommand::TpPixel(px, py));
            }
            Some(StaffCommand::TpPlace(cut(&rest, 64)))
        }
        "tpa" => {
            let player = cut(rest.strip_prefix('@').unwrap_or(&rest).trim_matches(js_space), 64);
            if player.is_empty() {
                err("Usage: /tpa <player>.".into())
            } else {
                Some(StaffCommand::Tpa(player))
            }
        }
        "god" | "fly" => {
            let usage = format!("Usage: /{name} [on|off].");
            if words.len() > 1 {
                return err(usage);
            }
            let was = if name == "god" { god } else { fly };
            match words.first().map(|w| w.to_lowercase()).as_deref() {
                Some("on") => Some(StaffCommand::Toggle(name, true)),
                Some("off") => Some(StaffCommand::Toggle(name, false)),
                None => Some(StaffCommand::Toggle(name, !was)),
                _ => err(usage),
            }
        }
        "relay" => Some(StaffCommand::Relay(rest)),
        _ if !words.is_empty() => err(format!("/{name} takes nothing after it.")),
        _ => Some(StaffCommand::Plain(name)),
    }
}

/// Folds a name for matching: lowercase, apostrophes dropped, a hyphen a space, spaces single.
fn fold(s: &str) -> String {
    let lower: String = s.to_lowercase().chars().filter(|c| *c != '\'' && *c != '\u{2019}').collect();
    lower.split(|c: char| js_space(c) || c == '-').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn name_of(p: &Value) -> String {
    match p.get("name") {
        Some(Value::String(s)) => fold(s),
        None | Some(Value::Null) => String::new(),
        v => fold(&super::util::text_of(v)),
    }
}

/// `src/net/staffCommands.js` `findPlace(places, typed)`: an exact name first, then one the name begins, then one it contains -
/// the shortest of the first rung that holds any. The index into `places`, or None.
pub fn find_place(places: &[Value], typed: &str) -> Option<usize> {
    let want = fold(typed);
    if want.is_empty() {
        return None;
    }
    let mut rungs: [Option<(usize, usize)>; 3] = [None, None, None];
    for (i, p) in places.iter().enumerate() {
        let n = name_of(p);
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
        let len = n.encode_utf16().count();
        if rungs[r].is_none_or(|(_, l)| len < l) {
            rungs[r] = Some((i, len));
        }
    }
    rungs.iter().flatten().next().map(|(i, _)| *i)
}

/// `src/net/staffCommands.js` `findPlayer(players, typed)`: exact (folded), else the first it begins. The index, or None.
pub fn find_player(players: &[Value], typed: &str) -> Option<usize> {
    let want = fold(typed);
    if want.is_empty() {
        return None;
    }
    let mut begins = None;
    for (i, p) in players.iter().enumerate() {
        let n = name_of(p);
        if n == want {
            return Some(i);
        }
        if begins.is_none() && n.starts_with(&want) {
            begins = Some(i);
        }
    }
    begins
}
