//! The chat's safety as the player meets it, the display side of `src/scenes/chatSafetyHost.js`: the rows a staff
//! member's line menu offers in place of Report (`staffRows`), their labels, tooltips and nested lengths, and the words
//! the safety commands answer with (a name that names nobody or several, a record's act, a case's reasons and verdict).
//!
//! The rows decide nothing: a press is a [`StaffPress`] for the caller to send, and the account service, the relay and
//! the Staff Panel each check the role again. The block list, the reports, the mutes and the bans are the server's
//! (left to the rule crates: see the module's report).

use crate::chat::{LineAct, LinePress};

/// `staffLineActs`: the acts a staff member's line menu offers, by the glyphs the service last issued them. An Admin
/// (`dev`) gets every act; a Moderator (`mod`) or Shadow Fang (`shadowfang`) the same less Freeze, and less TP unless
/// Shadow Fang. Anyone else gets none, and keeps Report.
pub fn staff_line_acts(glyphs: &[&str]) -> Vec<&'static str> {
    let admin = glyphs.contains(&"dev");
    let fang = glyphs.contains(&"shadowfang");
    if !admin && !fang && !glyphs.contains(&"mod") {
        return Vec::new();
    }
    let mut out = vec!["follow"];
    if admin || fang {
        out.push("tp");
    }
    out.extend(["message", "mute"]);
    if admin {
        out.push("freeze");
    }
    out.extend(["ban", "notes", "watch"]);
    out
}

/// `STAFF_MUTE_MINUTES`: a line menu's mute lengths in minutes (30 min, 1 h, 1 day, 7 days).
pub const STAFF_MUTE_MINUTES: [u32; 4] = [30, 60, 24 * 60, 7 * 24 * 60];
/// `STAFF_BAN_DAYS`: its ban lengths in days, 0 for good.
pub const STAFF_BAN_DAYS: [u32; 4] = [1, 7, 30, 0];
/// `STAFF_SEEN`: the acts the player can see happen to them.
pub const STAFF_SEEN: [&str; 5] = ["tp", "message", "mute", "freeze", "ban"];

/// `STAFF_LABEL`: an act's row label.
pub fn staff_label(act: &str) -> &'static str {
    match act {
        "follow" => "Follow",
        "tp" => "TP",
        "message" => "Message on screen",
        "mute" => "Mute…",
        "freeze" => "Freeze",
        "ban" => "Ban…",
        "notes" => "Notes",
        "watch" => "Watch",
        _ => "",
    }
}

/// The tooltip a staff row carries: whether the player can see the act.
pub fn staff_seen_title(act: &str) -> &'static str {
    if STAFF_SEEN.contains(&act) {
        "The player can see this."
    } else {
        "The player does not see this."
    }
}

/// `spanText`: a mute's or a ban's length as a row reads it, from minutes (0 for good).
pub fn span_text(min: u32) -> String {
    let n = |v: u32, one: &str, many: &str| format!("{v} {}", if v == 1 { one } else { many });
    if min == 0 {
        "For good".into()
    } else if min.is_multiple_of(1440) {
        n(min / 1440, "day", "days")
    } else if min.is_multiple_of(60) {
        n(min / 60, "hour", "hours")
    } else {
        format!("{min} min")
    }
}

/// What a staff row's press asks for. `sub` is the line's account, never the name it showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StaffPress {
    /// Follow the account, then hand its card to the Staff Panel.
    Follow { sub: String },
    /// `/tp` to the socket the relay stamped on the line.
    Tp { socket: String },
    /// Mute the account for `minutes`.
    Mute { sub: String, minutes: u32 },
    /// Ban the account for `days` (0 for good), as it stands.
    Ban { sub: String, days: u32 },
    /// Put SAFE4's `/ban #sub days: ` in the chat field, the reason to be typed after it.
    BanWithReason { field: String },
    /// Hand the act to the Staff Panel extension (Message, Freeze, Notes, Watch).
    Hand { act: String, sub: String },
}

/// One row of a staff member's line menu: a press, or a menu of rows under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffRow {
    pub label: String,
    pub title: String,
    pub press: Option<StaffPress>,
    pub menu: Vec<StaffRow>,
}

/// The ban's last step for `name` (account `sub`) and `days`: confirm it, or type the reason in the chat field.
pub fn ban_level(sub: &str, name: &str, days: u32) -> Vec<StaffRow> {
    let label = if days > 0 {
        format!("Confirm: ban {name} for {}", span_text(days * 1440))
    } else {
        format!("Confirm: ban {name} for good")
    };
    let field = format!("/ban #{sub} {}: ", if days > 0 { days.to_string() } else { "perm".into() });
    vec![
        StaffRow {
            label,
            title: "The player can see this.".into(),
            press: Some(StaffPress::Ban { sub: sub.into(), days }),
            menu: Vec::new(),
        },
        StaffRow {
            label: "Ban with a reason (typed in chat)".into(),
            title: String::new(),
            press: Some(StaffPress::BanWithReason { field }),
            menu: Vec::new(),
        },
    ]
}

/// `staffRows`: a staff member's rows for one spoken line by account `sub` (empty when `sub_ok` is false: the relay
/// named no account), `socket` the line's stamped socket (empty: none). `can_follow` and `can_tp` say whether the page
/// has a follow and a teleport; without one, its row is not offered.
pub fn staff_rows(
    acts: &[&str],
    sub: &str,
    sub_ok: bool,
    socket: &str,
    name: &str,
    can_follow: bool,
    can_tp: bool,
) -> Vec<StaffRow> {
    if !sub_ok {
        return Vec::new();
    }
    acts.iter()
        .filter_map(|&act| {
            let title = staff_seen_title(act).to_string();
            let row = |press: Option<StaffPress>, menu: Vec<StaffRow>| StaffRow {
                label: staff_label(act).into(),
                title: title.clone(),
                press,
                menu,
            };
            match act {
                "follow" => can_follow.then(|| row(Some(StaffPress::Follow { sub: sub.into() }), Vec::new())),
                "tp" => (can_tp && !socket.is_empty())
                    .then(|| row(Some(StaffPress::Tp { socket: socket.into() }), Vec::new())),
                "mute" => Some(row(
                    None,
                    STAFF_MUTE_MINUTES
                        .iter()
                        .map(|&m| StaffRow {
                            label: span_text(m),
                            title: title.clone(),
                            press: Some(StaffPress::Mute { sub: sub.into(), minutes: m }),
                            menu: Vec::new(),
                        })
                        .collect(),
                )),
                "ban" => Some(row(
                    None,
                    STAFF_BAN_DAYS
                        .iter()
                        .map(|&d| StaffRow {
                            label: span_text(d * 1440),
                            title: title.clone(),
                            press: None,
                            menu: ban_level(sub, name, d),
                        })
                        .collect(),
                )),
                _ => Some(row(Some(StaffPress::Hand { act: act.into(), sub: sub.into() }), Vec::new())),
            }
        })
        .collect()
}

/// `lineActions`: a spoken line's menu for account `sub`. A player gets Report with each reason (`reasons`: the
/// reason and its label); a staff member (`staff` Some) gets their rows in its place. Block, or Unblock when the
/// account is `blocked`, comes last. An empty `sub` (the relay named no account) gets no menu.
pub fn line_acts(sub: &str, staff: Option<Vec<StaffRow>>, reasons: &[(&str, &str)], blocked: bool) -> Vec<LineAct> {
    if sub.is_empty() {
        return Vec::new();
    }
    fn of(r: StaffRow) -> LineAct {
        LineAct {
            label: r.label,
            title: r.title,
            press: r.press.map(LinePress::Staff),
            menu: r.menu.into_iter().map(of).collect(),
        }
    }
    let mut out: Vec<LineAct> = match staff {
        Some(rows) => rows.into_iter().map(of).collect(),
        None => reasons
            .iter()
            .map(|(reason, label)| LineAct {
                label: format!("Report: {label}"),
                press: Some(LinePress::Report { sub: sub.into(), reason: (*reason).into() }),
                ..LineAct::default()
            })
            .collect(),
    };
    let sub = sub.to_string();
    out.push(if blocked {
        LineAct { label: "Unblock".into(), press: Some(LinePress::Unblock { sub }), ..LineAct::default() }
    } else {
        LineAct { label: "Block".into(), press: Some(LinePress::Block { sub }), ..LineAct::default() }
    });
    out
}

/// The line said when an act is handed to the Staff Panel.
pub fn handed_text(act: &str, name: &str) -> String {
    format!("Staff Panel: {} {name}. Nothing opens without the Staff Panel extension.", staff_label(act))
}

/// The command a name was given to (`NAMED`'s keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    Block,
    Report,
    Mod,
}

/// `NAMED[cmd].many`: the words when `count` players are called `name`.
pub fn named_many(cmd: Named, count: usize, name: &str) -> String {
    match cmd {
        Named::Block => format!(
            "{count} players are called {name}. Nobody was blocked. Click the name on one of their chat lines to block that player."
        ),
        Named::Report => format!(
            "{count} players are called {name}. Nothing was reported. Click the name on one of their chat lines to report that player."
        ),
        Named::Mod => {
            format!("{count} players are called {name}. Nothing was done. Use the account id instead: #id (/cases shows it).")
        }
    }
}

/// `NAMED[cmd].none`: the words when nobody here is called `name` (a moderator's look falls through to the service).
pub fn named_none(cmd: Named, name: &str) -> String {
    match cmd {
        Named::Block => format!("Nobody called {name} is here or said anything in your chat. Nobody was blocked."),
        Named::Report => format!("Nobody called {name} said anything in your chat. Nothing was reported."),
        Named::Mod => String::new(),
    }
}

/// `actText`: a record's act in the player's words; `until` is the end already written as words (src/net/safety/safetyLaw.js
/// untilText, the caller's clock and language).
pub fn act_text(kind: &str, until: &str) -> String {
    match kind {
        "mute" => format!("muted {until}"),
        "unmute" => "unmuted".into(),
        "ban" => format!("banned {until}"),
        "unban" => "unbanned".into(),
        "dismiss" => "a case dismissed".into(),
        other => other.into(),
    }
}

/// `reasonsText`: a case's reasons (already labelled, src/net/safety/safetyLaw.js reportReasonLabel), or that the reviewer opened it.
pub fn reasons_text(labels: &[&str]) -> String {
    if labels.is_empty() {
        "opened by the reviewer".into()
    } else {
        labels.join(", ")
    }
}

/// `verdictText`: the reviewer's word on a case (`category` already labelled, `confidence` 0..1); `shadow` adds that
/// no action was taken.
pub fn verdict_text(category: &str, severity: f64, confidence: f64, shadow: bool) -> String {
    let mut s =
        format!("The reviewer says {category}, severity {severity}, confidence {}%.", (confidence * 100.0).round());
    if shadow {
        s.push_str(" (shadow mode: no action taken)");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_menu_is_report_or_the_staff_rows_then_block() {
        let reasons = [("spam", "Spam or scams"), ("other", "Something else")];
        let p = line_acts("acc1", None, &reasons, false);
        let labels: Vec<_> = p.iter().map(|a| a.label.as_str()).collect();
        assert_eq!(labels, ["Report: Spam or scams", "Report: Something else", "Block"]);
        assert_eq!(p[0].press, Some(LinePress::Report { sub: "acc1".into(), reason: "spam".into() }));
        let staff = staff_rows(&staff_line_acts(&["mod"]), "acc1", true, "", "Ada", true, false);
        let s = line_acts("acc1", Some(staff), &reasons, true);
        assert_eq!(s[0].label, "Follow");
        // the mute's lengths are a level under its row; the ban's confirm a level under each length
        let mute = s.iter().find(|a| a.label == "Mute…").unwrap();
        assert_eq!(mute.menu[0].press, Some(LinePress::Staff(StaffPress::Mute { sub: "acc1".into(), minutes: 30 })));
        assert_eq!(s.last().unwrap().press, Some(LinePress::Unblock { sub: "acc1".into() }));
        assert!(line_acts("", None, &reasons, false).is_empty());
    }

    #[test]
    fn rows_follow_the_glyphs() {
        assert!(staff_line_acts(&["gm"]).is_empty());
        let mod_acts = staff_line_acts(&["mod"]);
        assert_eq!(mod_acts, ["follow", "message", "mute", "ban", "notes", "watch"]);
        let rows = staff_rows(&mod_acts, "acc1", true, "", "Ada", false, true);
        assert_eq!(
            rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(),
            ["Message on screen", "Mute…", "Ban…", "Notes", "Watch"]
        );
        assert_eq!(rows[2].menu[3].menu[0].label, "Confirm: ban Ada for good");
        assert_eq!(
            rows[2].menu[3].menu[1].press,
            Some(StaffPress::BanWithReason { field: "/ban #acc1 perm: ".into() })
        );
        assert_eq!(span_text(90), "90 min");
    }
}
