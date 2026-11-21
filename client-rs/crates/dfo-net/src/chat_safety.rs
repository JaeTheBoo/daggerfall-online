//! The chat safety host's wire half (`src/scenes/chatSafetyHost.js`): a spoken line's menu (`lineActions`: Report with a
//! reason each, or a staff member's rows, then Block or Unblock) and where each of its presses goes, by the line's
//! account (`sub`), never by the name it showed.
//!
//! Nothing here decides: a report, a block, a mute and a ban are the account service's, which checks the staff role
//! again. A staff row is offered and routed only for the acts the player's glyphs give (`staffLineActs`); any other
//! staff press is refused, so no press widens a power.

use std::collections::HashSet;

use dfo_powers::staff::teleport::staff_tp_error_text;
use dfo_ui_social::chat::{ChatLine, LineAct};
use dfo_ui_social::chat_safety::{line_acts, staff_line_acts, staff_rows, STAFF_BAN_DAYS, STAFF_MUTE_MINUTES};
use serde_json::{json, Value};

use crate::account_routes as ar;
use crate::chat_log::ChatLog;
use crate::relay::RelaySession;
use crate::ui::args::Args;
use crate::ui::UiRoute;

/// src/net/safety/safetyLaw.js `REPORT_REASONS`, with `reportReasonLabel`'s words.
pub const REPORT_REASONS: [(&str, &str); 6] = [
    ("harassment", "Harassment or bullying"),
    ("hate", "Hate or slurs"),
    ("sexual", "Sexual remarks"),
    ("threat", "Threats"),
    ("spam", "Spam or scams"),
    ("other", "Something else"),
];
/// src/net/safety/safetyLaw.js `REPORT_LINES_MAX`: the most lines one report carries.
pub const REPORT_LINES_MAX: usize = 16;
/// src/net/safety/safetyLaw.js `REPORT_PICK_AGE_MS`: a line heard longer ago than this (the log's clock) is not carried.
pub const REPORT_PICK_AGE_MS: f64 = 24.0 * 3600.0 * 1000.0 - 3600.0 * 1000.0;
/// src/net/chat.js reportLines' `before`: the stamped lines ahead of each that go with it.
pub const REPORT_LINES_BEFORE: usize = 3;
/// src/net/identityToken.js `ID_RE`: an account id, 4 to 40 of `[A-Za-z0-9_-]`.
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
/// them) goes, as the host's `run` sends it. `signed_in`: a stored session stands (the host's `io()`); `links`: the
/// rooms this page holds (`allLinks`), whose peers a TP reads. `Err` is the line the host says on the front tab
/// (`sayActive`) in place of a request.
///
/// A Report press names its line (`seq=`, the log's number) and a TP press the line's account (`sub=`) beside its
/// socket: the JS reads both off the line pressed. A press without them is refused.
pub fn route(verb: &str, a: &Args, log: &ChatLog, signed_in: bool, links: &[&RelaySession]) -> Result<UiRoute, String> {
    let seat = &log.safety;
    let sub = a.field("sub", 0).filter(|s| !s.is_empty());
    let acts = seat.acts();
    // a staff row is the staff's alone, and only for an account the relay named (`ID_RE`)
    let may = |act: &str| acts.contains(&act) && sub.is_some_and(id_ok);
    let account = |r: Result<crate::ui::Ask, _>| Ok(r.map_or(UiRoute::Refused, UiRoute::Account));
    let auth = || Err(crate::account::account_refusal_text("auth").to_string());
    match verb {
        "Report" => {
            let (Some(sub), Some(reason), Some(seq)) = (sub, a.field("reason", 1), a.usize("seq", 2)) else {
                return Ok(UiRoute::Refused);
            };
            if !REPORT_REASONS.iter().any(|(r, _)| *r == reason) {
                return Ok(UiRoute::Refused);
            }
            // `reportLines(line.sub, { seq: line.seq })`: the pressed line and the stamped lines before it on its tab
            let lines = log.report_lines(sub, Some(seq as u64), REPORT_LINES_MAX, REPORT_LINES_BEFORE);
            if lines.is_empty() {
                let heard = log.heard_stamped(sub);
                return Err(crate::account::account_refusal_text(if heard {
                    "report-stale"
                } else {
                    "report-no-line"
                })
                .to_string());
            }
            if !signed_in {
                return auth();
            }
            account(ar::safety_report(&json!({"target": sub, "reason": reason, "note": "", "lines": lines})))
        }
        "Block" | "Unblock" if !signed_in => sub.map_or(Ok(UiRoute::Refused), |_| auth()),
        "Block" => sub.map_or(Ok(UiRoute::Refused), |s| account(ar::safety_block(&json!(s)))),
        "Unblock" => sub.map_or(Ok(UiRoute::Refused), |s| account(ar::safety_unblock(&json!(s)))),
        "Follow" if may("follow") && seat.can_follow => {
            Ok(UiRoute::Local("staffFollowHost.js follow, then the Staff Panel's card (chatSafetyHost.js post)"))
        }
        "Tp" if may("tp") && seat.can_tp => {
            let (Some(socket), Some(sub)) = (a.named("socket").filter(|s| !s.is_empty()), sub) else {
                return Ok(UiRoute::Refused);
            };
            // `tpTo`: refused, as /tp refuses a player who is not there, when a room holds the socket under another
            // account
            let other =
                links.iter().any(|l| l.peers.get(socket).and_then(|p| p.sub.as_deref()).is_some_and(|s| s != sub));
            if other {
                return Err(staff_tp_error_text("offline").unwrap_or_default().to_string());
            }
            Ok(UiRoute::Local("world.js runStaffCommand tp: the staff teleport client's ask (net/staffTeleport.js)"))
        }
        "Mute" if may("mute") => match a.u32("minutes", 1).filter(|m| STAFF_MUTE_MINUTES.contains(m)) {
            Some(m) => account(ar::mute_account(&json!(sub), &json!(m))),
            None => Ok(UiRoute::Refused),
        },
        // the host's `/ban #sub days` (modTarget names the account), no reason
        "Ban" if may("ban") => match a.u32("days", 1).filter(|d| STAFF_BAN_DAYS.contains(d)) {
            Some(d) => account(ar::mod_ban(&json!({"target": sub}), &json!(d), &json!(""))),
            None => Ok(UiRoute::Refused),
        },
        "Hand" if a.field("act", 0).is_some_and(|act| HANDED.contains(&act) && acts.contains(&act)) => {
            match a.field("sub", 1).filter(|s| id_ok(s)) {
                Some(_) => Ok(UiRoute::Local("chatSafetyHost.js post: handed to the Staff Panel extension")),
                None => Ok(UiRoute::Refused),
            }
        }
        _ => Ok(UiRoute::Refused),
    }
}

/// src/net/safety/safetyLaw.js `orderKindOf`: "mute", "ban" or "staffcut", read off an order's body (never verified here), or None.
pub fn order_kind_of(order: &str) -> Option<&'static str> {
    let raw = dfo_events::gate::receipt::b64url_decode(order.split('.').nth(1)?)?;
    let o: Value = serde_json::from_str(&String::from_utf8_lossy(&raw)).ok()?;
    ["mute", "ban", "staffcut"].into_iter().find(|k| o.get("o").and_then(Value::as_str) == Some(k))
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
        let go = |verb: &str, a: &[&str], log: &ChatLog| route(verb, &Args::new(&args(a)), log, true, &[]);
        let mute = ["sub=acctBob", "minutes=30"];
        assert_eq!(go("Mute", &mute, &log), Ok(UiRoute::Refused), "no power widened");
        let seq = format!("seq={}", line.seq);
        let Ok(UiRoute::Account(a)) = go("Report", &["sub=acctBob", "reason=spam", &seq], &log) else {
            panic!("a report")
        };
        assert_eq!(a.path, "/v1/safety/report");
        assert_eq!(a.body.unwrap()["lines"][0]["sg"], json!("stamp"));
        assert_eq!(go("Report", &["sub=acctBob", "reason=spam"], &log), Ok(UiRoute::Refused), "no line named");
        log.safety = SafetySeat { glyphs: vec!["mod".into()], ..SafetySeat::default() };
        assert!(matches!(go("Mute", &mute, &log), Ok(UiRoute::Account(_))));
        assert_eq!(go("Hand", &["act=freeze", "sub=acctBob"], &log), Ok(UiRoute::Refused), "Freeze is the Admin's");
        let tp = ["socket=sockBob1", "sub=acctBob"];
        assert_eq!(go("Tp", &tp, &log), Ok(UiRoute::Refused), "TP is not a Moderator's");
    }

    #[test]
    fn an_order_reads_its_kind_off_its_body() {
        // "x.<base64url of {"o":"staffcut"}>.y"
        assert_eq!(order_kind_of("x.eyJvIjoic3RhZmZjdXQifQ.y"), Some("staffcut"));
        assert_eq!(order_kind_of("x.eyJvIjoibXV0ZSJ9.y"), Some("mute"));
        assert_eq!(order_kind_of("x.eyJvIjoib3RoZXIifQ.y"), None);
        assert_eq!(order_kind_of("nodot"), None);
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
