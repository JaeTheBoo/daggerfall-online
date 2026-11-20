//! `src/net/safety/safetyLaw.js`: the block list's bound, a report's shape (both ends read it), the strikes'
//! ladder and bans, an order's kind, and the safety commands as a typed line reads. The texts are the English
//! defaults of the JS's `t()`. `untilText`/`bannedText` print a date in the player's locale and are not ported.

use serde_json::{json, Map, Value};

use super::chat::{stamp_ok, stampable_line};
use super::util::{b64url_decode, js_len, js_space, js_trim, text_decode};
use crate::js::is_safe_integer;
use crate::peer::util::get;

/// src/net/safety/safetyLaw.js `BLOCKS_MAX`: the most accounts one account may block.
pub const BLOCKS_MAX: usize = 200;
/// src/net/safety/safetyLaw.js `REPORT_REASONS`.
pub const REPORT_REASONS: [&str; 6] = ["harassment", "hate", "sexual", "threat", "spam", "other"];
/// src/net/safety/safetyLaw.js `REPORT_LINES_MAX`.
pub const REPORT_LINES_MAX: usize = 16;
/// src/net/safety/safetyLaw.js `REPORT_LINE_AGE_MS`.
pub const REPORT_LINE_AGE_MS: f64 = 24.0 * 3600.0 * 1000.0;
/// src/net/safety/safetyLaw.js `REPORT_LINE_AHEAD_MS`.
pub const REPORT_LINE_AHEAD_MS: f64 = 60_000.0;
/// src/net/safety/safetyLaw.js `REPORT_PICK_AGE_MS`: the page's own bound, an hour under the service's.
pub const REPORT_PICK_AGE_MS: f64 = REPORT_LINE_AGE_MS - 3600.0 * 1000.0;
/// src/net/safety/safetyLaw.js `REPORT_NOTE_MAX`.
pub const REPORT_NOTE_MAX: usize = 200;
/// src/net/safety/safetyLaw.js `LADDER_MIN`: the mute each strike earns, minutes.
pub const LADDER_MIN: [f64; 3] = [30.0, 24.0 * 60.0, 7.0 * 24.0 * 60.0];
/// src/net/safety/safetyLaw.js `LADDER_BAN_AT`.
pub const LADDER_BAN_AT: usize = 3;
/// src/net/safety/safetyLaw.js `STRIKE_WINDOW_S`: ninety days.
pub const STRIKE_WINDOW_S: f64 = 90.0 * 24.0 * 3600.0;
/// src/net/safety/safetyLaw.js `BAN_DAYS_MAX`.
pub const BAN_DAYS_MAX: f64 = 365.0;
/// src/net/safety/safetyLaw.js `BAN_DAYS_DEFAULT`.
pub const BAN_DAYS_DEFAULT: f64 = 30.0;
/// src/net/safety/safetyLaw.js `BAN_FOREVER`: the last second of 9999.
pub const BAN_FOREVER: f64 = 253_402_300_799.0;
/// src/net/safety/safetyLaw.js `SAFETY_COMMANDS`.
pub const SAFETY_COMMANDS: [&str; 13] = [
    "block", "unblock", "blocked", "report", "conduct", "rules", "ban", "unban", "strikes", "cases", "case", "dismiss",
    "modhelp",
];

/// src/net/safety/safetyLaw.js `reportReasonLabel` (English): a reason's label, or the word itself.
pub fn report_reason_label(r: &str) -> &str {
    match r {
        "harassment" => "Harassment or bullying",
        "hate" => "Hate or slurs",
        "sexual" => "Sexual remarks",
        "threat" => "Threats",
        "spam" => "Spam or scams",
        "other" => "Something else",
        _ => r,
    }
}

/// src/net/identityToken.js `ID_RE`: an account id.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// src/net/safety/safetyLaw.js `reportShape`: `{ target, reason, note, lines }` - lines out of their day dropped, the same line
/// twice once, in the order said - or `{ error }` in the service's refusal words.
pub fn report_shape(body: &Value, now_ms: f64) -> Value {
    let err = |e: &str| json!({ "error": e });
    let Some(b) = body.as_object() else { return err("report-shape") };
    let Some(target) = b.get("target").and_then(Value::as_str).filter(|t| id_ok(t)) else { return err("no-player") };
    let Some(reason) = b.get("reason").and_then(Value::as_str).filter(|r| REPORT_REASONS.contains(r)) else {
        return err("report-reason");
    };
    let note = match b.get("note") {
        None | Some(Value::Null) => "",
        Some(Value::String(s)) if js_len(s) <= REPORT_NOTE_MAX => s.as_str(),
        _ => return err("report-shape"),
    };
    let Some(lines) = b.get("lines").and_then(Value::as_array).filter(|l| !l.is_empty() && l.len() <= REPORT_LINES_MAX)
    else {
        return err("report-shape");
    };
    let mut out: Vec<(f64, Value)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut theirs_out = false;
    for l in lines {
        let sg = l.get("sg").and_then(Value::as_str);
        if !stampable_line(Some(l)) || !sg.is_some_and(stamp_ok) {
            return err("report-shape");
        }
        let s = |k: &str| l.get(k).and_then(Value::as_str).unwrap_or("");
        let at = l.get("at").and_then(Value::as_f64).unwrap_or(f64::NAN);
        if now_ms - at > REPORT_LINE_AGE_MS || at - now_ms > REPORT_LINE_AHEAD_MS {
            if s("sub") == target {
                theirs_out = true;
            }
            continue;
        }
        if !seen.insert(format!("{}|{}", at as i64, s("sub"))) {
            continue;
        }
        let line = json!({ "tab": s("tab"), "sub": s("sub"), "name": s("name"), "at": l["at"], "text": s("text"), "sg": s("sg") });
        out.push((at, line));
    }
    let theirs = out.iter().any(|(_, l)| l["sub"] == target);
    if theirs_out && !theirs {
        return err("report-stale");
    }
    if !theirs {
        return err("report-no-line");
    }
    dfo_js::sort_by(&mut out, |a, b| a.0 - b.0);
    json!({ "target": target, "reason": reason, "note": js_trim(note), "lines": out.into_iter().map(|(_, l)| l).collect::<Vec<_>>() })
}

/// src/net/safety/safetyLaw.js `ladderMinutes`: the mute the next strike earns, given the strikes standing.
pub fn ladder_minutes(strikes: f64) -> f64 {
    let s = if strikes.is_nan() { 0.0 } else { strikes.trunc() };
    LADDER_MIN[s.clamp(0.0, (LADDER_MIN.len() - 1) as f64) as usize]
}

/// src/net/safety/safetyLaw.js `banUntil`: when a ban of `days` (0 for good) ends, epoch seconds.
pub fn ban_until(days: f64, now_s: f64) -> f64 {
    if days == 0.0 {
        BAN_FOREVER
    } else {
        now_s + days * 86400.0
    }
}

/// src/net/safety/safetyLaw.js `banRangeText` (English).
pub fn ban_range_text() -> String {
    format!("A ban is 1 to {} days, or perm.", BAN_DAYS_MAX)
}

/// src/net/safety/safetyLaw.js `orderKindOf`: "mute", "ban" or "staffcut", read off an order's body (never verified here), or None.
pub fn order_kind_of(order: Option<&Value>) -> Option<&'static str> {
    let body = order?.as_str()?.split('.').nth(1)?;
    let raw = b64url_decode(body)?;
    let o: Value = serde_json::from_str(&text_decode(&raw)).ok()?;
    match get(Some(&o), "o").and_then(Value::as_str) {
        Some("mute") => Some("mute"),
        Some("ban") => Some("ban"),
        Some("staffcut") => Some("staffcut"),
        _ => None,
    }
}

/// src/net/safety/safetyLaw.js `modHelpLines` (English).
pub const MOD_HELP_LINES: [&str; 7] = [
    "Moderators' commands:",
    "/mute <name> [minutes], /unmute <name> - stop a player chatting for a while, or allow it again",
    "/ban <name> [days|perm][: reason], /unban <name> - ban an account (the reason is shown to them), or lift it",
    "/strikes <name> - their strikes, the next penalty, any current mute or ban, and their recent history",
    "/cases - the open reports, the most credible first",
    "/case <name> - one case: its lines (theirs marked >), reasons, notes and the reviewer's verdict (its line marked !)",
    "/dismiss <name> - close a case with no action; an automatic mute it caused is lifted",
];

/// A command's usage line (src/net/safety/safetyLaw.js `USAGE`, English); None for the commands that take no name.
fn usage(op: &str) -> Option<&'static str> {
    Some(match op {
        "block" => "Usage: /block <name> - hides their messages. /unblock <name> undoes it; /blocked lists them.",
        "unblock" => "Usage: /unblock <name>.",
        "report" => "Usage: /report <name> [harassment|hate|sexual|threat|spam][: note] - sends their recent lines, and your note, to the moderators.",
        "ban" => "Usage: /ban <name> [days|perm][: reason], or /unban <name>.",
        "unban" => "Usage: /unban <name>.",
        "strikes" => "Usage: /strikes <name>.",
        "case" => "Usage: /case <name> - the open case on that player.",
        "dismiss" => "Usage: /dismiss <name> - closes their open case with no action.",
        _ => return None,
    })
}

/// JS `.` does not match these.
fn line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `/^(.*\S)\s+(\S+)$/`: the text before the last word, and the last word.
fn last_word(s: &str) -> Option<(&str, &str)> {
    let cut = s.char_indices().rev().find(|(_, c)| js_space(*c)).map(|(i, c)| i + c.len_utf8())?;
    let word = &s[cut..];
    let head = s[..cut].trim_end_matches(js_space);
    // `.` takes no line end: the head before the last gap holds none
    (!word.is_empty() && !head.is_empty() && !head.chars().any(line_end)).then_some((head, word))
}

/// src/net/safety/safetyLaw.js `parseSafetyCommand`: a line read as a safety command (`{ op, name?, reason?, note?, days? }`, or
/// `{ error }` for one typed wrong), or None when it is not one. A name may hold spaces: a report's reason and a
/// ban's length are the last word; the words after the first colon are the note or the reason.
pub fn parse_safety_command(text: &str) -> Option<Value> {
    let t = js_trim(text);
    let after = t.strip_prefix('/')?;
    let (op, tail) = SAFETY_COMMANDS.iter().find_map(|c| {
        let head = after.get(..c.len())?;
        let tail = &after[c.len()..];
        (head.eq_ignore_ascii_case(c) && (tail.is_empty() || tail.starts_with(js_space))).then_some((*c, tail))
    })?;
    let whole = js_trim(tail);
    if matches!(op, "blocked" | "conduct" | "rules" | "cases" | "modhelp") {
        return Some(json!({ "op": if op == "rules" { "conduct" } else { op } }));
    }
    let colon = if op == "report" || op == "ban" { whole.find(':') } else { None };
    let rest = colon.map_or(whole, |c| js_trim(&whole[..c]));
    let words = colon.map_or(String::new(), |c| {
        let mut w = String::new();
        let mut gap = false;
        for ch in whole[c + 1..].chars() {
            if js_space(ch) {
                gap = true;
            } else {
                if gap {
                    w.push(' ');
                }
                gap = false;
                w.push(ch);
            }
        }
        if gap {
            w.push(' ');
        }
        js_trim(&w).to_string()
    });
    if rest.is_empty() {
        return Some(json!({ "error": usage(op) }));
    }
    let mut out = Map::new();
    out.insert("op".into(), json!(op));
    if op == "report" {
        if js_len(&words) > REPORT_NOTE_MAX {
            return Some(json!({ "error": format!("A note is at most {REPORT_NOTE_MAX} characters.") }));
        }
        let said = last_word(rest).map(|(h, w)| (h, w.to_lowercase()));
        match said {
            Some((head, w)) if REPORT_REASONS.contains(&w.as_str()) => {
                out.insert("name".into(), json!(head));
                out.insert("reason".into(), json!(w));
            }
            _ => {
                out.insert("name".into(), json!(rest));
                out.insert("reason".into(), json!("other"));
            }
        }
        if !words.is_empty() {
            out.insert("note".into(), json!(words));
        }
        return Some(Value::Object(out));
    }
    if op == "ban" {
        let tail = last_word(rest).filter(|(_, w)| {
            w.bytes().all(|b| b.is_ascii_digit()) || w.eq_ignore_ascii_case("perm") || w.eq_ignore_ascii_case("forever")
        });
        let counted = tail.is_some_and(|(_, w)| w.bytes().all(|b| b.is_ascii_digit()));
        let days = match tail {
            None => BAN_DAYS_DEFAULT,
            Some((_, w)) if counted => w.parse::<f64>().unwrap_or(f64::INFINITY),
            Some(_) => 0.0,
        };
        if counted && (!is_safe_integer(days) || !(1.0..=BAN_DAYS_MAX).contains(&days)) {
            return Some(json!({ "error": ban_range_text() }));
        }
        out.insert("name".into(), json!(tail.map_or(rest, |(h, _)| h)));
        out.insert("days".into(), json!(days));
        if !words.is_empty() {
            out.insert("reason".into(), json!(words));
        }
        return Some(Value::Object(out));
    }
    out.insert("name".into(), json!(rest));
    Some(Value::Object(out))
}
