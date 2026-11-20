//! The chat safety host's wire half (`scenes/chatSafetyHost.js`): a spoken line's menu (`lineActions`: Report with a
//! reason each, or a staff member's rows, then Block or Unblock) and where each of its presses goes, by the line's
//! account (`sub`), never by the name it showed.
//!
//! Nothing here decides: a report, a block, a mute and a ban are the account service's, which checks the staff role
//! again. A staff row is offered and routed only for the acts the player's glyphs give (`staffLineActs`); any other
//! staff press is refused, so no press widens a power.

use std::collections::HashSet;

use dfo_ui_social::chat::{ChatLine, LineAct};
use dfo_ui_social::chat_safety::{line_acts, staff_line_acts, staff_rows, STAFF_BAN_DAYS, STAFF_MUTE_MINUTES};
use serde_json::{json, Value};

use crate::account_routes as ar;
use crate::chat_log::ChatLog;
use crate::ui::args::Args;
use crate::ui::UiRoute;

/// safetyLaw.js `REPORT_REASONS`, with `reportReasonLabel`'s words.
pub const REPORT_REASONS: [(&str, &str); 6] = [
    ("harassment", "Harassment or bullying"),
    ("hate", "Hate or slurs"),
    ("sexual", "Sexual remarks"),
    ("threat", "Threats"),
    ("spam", "Spam or scams"),
    ("other", "Something else"),
];
/// safetyLaw.js `REPORT_LINES_MAX`: the most lines one report carries.
pub const REPORT_LINES_MAX: usize = 16;
/// safetyLaw.js `REPORT_PICK_AGE_MS`: a line heard longer ago than this (the log's clock) is not carried.
pub const REPORT_PICK_AGE_MS: f64 = 24.0 * 3600.0 * 1000.0 - 3600.0 * 1000.0;
/// net/chat.js reportLines' `before`: the stamped lines ahead of each that go with it.
pub const REPORT_LINES_BEFORE: usize = 3;
/// identityToken.js `ID_RE`: an account id, 4 to 40 of `[A-Za-z0-9_-]`.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The acts a staff row hands to the Staff Panel extension (`hand`).
const HANDED: [&str; 4] = ["message", "freeze", "notes", "watch"];

/// The player's staff seat as the host reads it: the glyphs the service last issued (`glyphs`), and whether the page
/// has a staff follow (`follow`) and a teleport (`teleport`). Default: a player, no staff rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SafetySeat {
    pub glyphs: Vec<String>,
    pub can_follow: bool,
    pub can_tp: bool,
}

impl SafetySeat {
    /// `staffLineActs(glyphs())`.
    pub fn acts(&self) -> Vec<&'static str> {
        let g: Vec<&str> = self.glyphs.iter().map(String::as_str).collect();
        staff_line_acts(&g)
    }

    /// `staff()`: an Admin or a Moderator, whose line menu carries their rows in place of Report.
    pub fn staff(&self) -> bool {
        !self.acts().is_empty()
    }
}

/// `lineActions(line)` for a line said by account `sub` (the log's record of it): none for no account, my own line or a
/// notice.
pub fn line_actions(seat: &SafetySeat, line: &ChatLine, sub: Option<&str>, blocked: &HashSet<String>) -> Vec<LineAct> {
    let Some(sub) = sub.filter(|s| !s.is_empty()) else { return Vec::new() };
    if line.mine || line.system {
        return Vec::new();
    }
    let acts = seat.acts();
    let staff = (!acts.is_empty())
        .then(|| staff_rows(&acts, sub, id_ok(sub), &line.id, &line.name, seat.can_follow, seat.can_tp));
    line_acts(sub, staff, &REPORT_REASONS, blocked.contains(sub))
}

/// Where a line menu's press (screen `chatSafety`, the verbs as dfo-ui-social's `LinePress` and `StaffPress` print
/// them) goes, as the host's `run` sends it.
pub fn route(verb: &str, a: &Args, seat: &SafetySeat, log: &ChatLog) -> UiRoute {
    let sub = a.field("sub", 0).filter(|s| !s.is_empty());
    let acts = seat.acts();
    // a staff row is the staff's alone, and only for an account the relay named (`ID_RE`)
    let may = |act: &str| acts.contains(&act) && sub.is_some_and(id_ok);
    let account = |r: Result<crate::ui::Ask, _>| r.map_or(UiRoute::Refused, UiRoute::Account);
    match verb {
        "Report" => {
            let (Some(sub), Some(reason)) = (sub, a.field("reason", 1)) else { return UiRoute::Refused };
            if !REPORT_REASONS.iter().any(|(r, _)| *r == reason) {
                return UiRoute::Refused;
            }
            // shortcut: the press carries no line number (LinePress::Report), so this carries the account's recent
            // lines as /report does, not the one line and the lines before it; add `seq` to the press to narrow it
            let lines = log.report_lines(sub, None, REPORT_LINES_MAX, REPORT_LINES_BEFORE);
            if lines.is_empty() {
                return UiRoute::Local(
                    "chatSafetyHost.js report: no stamped line to carry; the refusal is said on the tab",
                );
            }
            account(ar::safety_report(&json!({"target": sub, "reason": reason, "note": "", "lines": lines})))
        }
        "Block" => sub.map_or(UiRoute::Refused, |s| account(ar::safety_block(&json!(s)))),
        "Unblock" => sub.map_or(UiRoute::Refused, |s| account(ar::safety_unblock(&json!(s)))),
        "Follow" if may("follow") && seat.can_follow => {
            UiRoute::Local("staffFollowHost.js follow, then the Staff Panel's card (chatSafetyHost.js post)")
        }
        "Tp" if acts.contains(&"tp") && seat.can_tp && a.field("socket", 0).is_some_and(|s| !s.is_empty()) => {
            UiRoute::Local("world.js runStaffCommand tp: the staff teleport client's ask (net/staffTeleport.js)")
        }
        "Mute" if may("mute") => match a.u32("minutes", 1).filter(|m| STAFF_MUTE_MINUTES.contains(m)) {
            Some(m) => account(ar::mute_account(&json!(sub), &json!(m))),
            None => UiRoute::Refused,
        },
        // the host's `/ban #sub days` (modTarget names the account), no reason
        "Ban" if may("ban") => match a.u32("days", 1).filter(|d| STAFF_BAN_DAYS.contains(d)) {
            Some(d) => account(ar::mod_ban(&json!({"target": sub}), &json!(d), &json!(""))),
            None => UiRoute::Refused,
        },
        "Hand" if a.field("act", 0).is_some_and(|act| HANDED.contains(&act) && acts.contains(&act)) => {
            match a.field("sub", 1).filter(|s| id_ok(s)) {
                Some(_) => UiRoute::Local("chatSafetyHost.js post: handed to the Staff Panel extension"),
                None => UiRoute::Refused,
            }
        }
        _ => UiRoute::Refused,
    }
}

/// `adoptList(data.blocks)` off a block, an unblock or a read of the list: the log's blocked accounts replaced, and the
/// lines of an account newly blocked taken off every tab. Whether the answer carried a list.
pub fn adopt_blocks(log: &mut ChatLog, data: &Value) -> bool {
    let Some(list) = data.get("blocks").and_then(Value::as_array) else { return false };
    let was = std::mem::take(&mut log.blocked);
    for b in list {
        if let Some(sub) = b.get("sub").and_then(Value::as_str) {
            log.blocked.insert(sub.to_string());
        }
    }
    let fresh: Vec<String> = log.blocked.iter().filter(|s| !was.contains(*s)).cloned().collect();
    for sub in fresh {
        log.forget_speaker(&sub);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_log::Said;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn heard(log: &mut ChatLog) -> ChatLine {
        let said = Said {
            id: "sockBob1".into(),
            name: "Bob".into(),
            text: "hi".into(),
            at: Some(5.0),
            sub: Some("acctBob".into()),
            sg: Some("stamp".into()),
            ..Said::default()
        };
        log.push("local", &said, false).unwrap()
    }

    #[test]
    fn a_player_reports_and_blocks_and_staff_rows_are_the_staffs_alone() {
        let mut log = ChatLog::default();
        let line = heard(&mut log);
        let acts = log_actions(&log, &line);
        assert_eq!(acts.len(), 7, "six reasons and Block");
        let player = SafetySeat::default();
        let mute = args(&["sub=acctBob", "minutes=30"]);
        assert_eq!(route("Mute", &Args::new(&mute), &player, &log), UiRoute::Refused, "no power widened");
        let r = route("Report", &Args::new(&args(&["sub=acctBob", "reason=spam"])), &player, &log);
        let UiRoute::Account(a) = r else { panic!("a report") };
        assert_eq!(a.path, "/v1/safety/report");
        assert_eq!(a.body.unwrap()["lines"][0]["sg"], json!("stamp"));
        let moder = SafetySeat { glyphs: vec!["mod".into()], ..SafetySeat::default() };
        assert!(matches!(route("Mute", &Args::new(&mute), &moder, &log), UiRoute::Account(_)));
        let freeze = args(&["act=freeze", "sub=acctBob"]);
        assert_eq!(route("Hand", &Args::new(&freeze), &moder, &log), UiRoute::Refused, "Freeze is the Admin's");
        let tp = args(&["socket=sockBob1"]);
        assert_eq!(route("Tp", &Args::new(&tp), &moder, &log), UiRoute::Refused, "TP is not a Moderator's");
    }

    fn log_actions(log: &ChatLog, line: &ChatLine) -> Vec<LineAct> {
        use dfo_ui_social::chat::ChatState;
        log.line_actions(line)
    }

    #[test]
    fn a_block_list_answer_takes_the_newly_blocked_off_the_tabs() {
        let mut log = ChatLog::default();
        heard(&mut log);
        assert!(adopt_blocks(&mut log, &json!({"blocks": [{"sub": "acctBob", "name": "Bob"}]})));
        assert!(log.kept("local").is_empty());
        assert!(!adopt_blocks(&mut log, &json!({})));
    }
}
