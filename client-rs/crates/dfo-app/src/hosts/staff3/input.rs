//! The staff tools' inputs (pkg-staff part b): the chat command table's `/dragon` and `/tpa`, the Staff tab's line,
//! Shift+N's flat map and its pick, the tag menu's rows, the panel's pilot word, and the POI editor's keys and wheel.
//! Every one becomes a request the server checks; the glyph checks below are the JS's own courtesy lines, never the
//! gate (the relay refuses a non-staff `staff pull`, `staff-chat send`, `staff-act` ... on its own).

use dfo_intent::Intent;
use dfo_powers::staff::commands::{parse_staff_command, StaffCommand};
use serde_json::Value;

use crate::hosts::combat::staff::{StaffFeed, StaffHosts};
use crate::hosts::combat::Out;
use crate::hosts::staff3::poi_editor::PoiEditorHost;

/// The intents the staff tools' input claims: `chat Send` lines (the Staff tab, `/tpa`, `/dragon`), and the presses the
/// staff draw's hit regions push (`staff-view pick <id>`, `staff-flat pick <id>`, `staff-menu act <row>`,
/// `staff-pilot word <json>`). The rest pass on unchanged.
pub fn claim(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    intents: Vec<Intent>,
    now: f64,
    fly_was: bool,
    out: &mut Out,
) -> Vec<Intent> {
    intents.into_iter().filter(|i| !claim_one(staff, feed, i, now, fly_was, out)).collect()
}

fn claim_one(staff: &mut StaffHosts, feed: &StaffFeed, i: &Intent, now: f64, fly_was: bool, out: &mut Out) -> bool {
    let Intent::Ui(a) = i else { return false };
    let arg = |n: usize| a.args.get(n).map_or("", String::as_str);
    match (a.screen.as_str(), a.verb.as_str()) {
        ("chat", "Send") => chat_line(staff, feed, arg(0), arg(1), now, fly_was, out),
        // src/scenes/staffViewHost.js pick: a tag's click
        ("staff-view", "pick") => {
            staff.pick(now, arg(0), feed, out);
            true
        }
        // src/scenes/staffFlatMapHost.js choose: a dot's or a row's press
        ("staff-flat", "pick") => {
            staff.flat_pick(now, arg(0), feed, out);
            true
        }
        // src/scenes/staffFollowHost.js menu: a row of the tag menu
        ("staff-menu", "act") => {
            staff.menu_act(arg(0), feed, out);
            true
        }
        // src/scenes/staffFollowHost.js pilot -> staffPilotHost.js word
        ("staff-pilot", "word") => {
            let m: Value = serde_json::from_str(arg(0)).unwrap_or(Value::Null);
            staff.pilot_word(&m, now, out);
            true
        }
        _ => false,
    }
}

/// A typed line (src/scenes/world.js onSend): the Staff tab's (and a freeze's refusal) first, as
/// `staffHost.claims(tabId) -> staffHost.send`; then the command table's `/tpa` (net/staffCommands.js
/// parseStaffCommand -> staffPullHost.js command) and `/dragon` (systems/staffDragon.js parseDragonCommand ->
/// staffDragonHost.js command). True when claimed.
fn chat_line(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    tab: &str,
    text: &str,
    now: f64,
    fly_was: bool,
    out: &mut Out,
) -> bool {
    if staff.send(tab, text, now, out) {
        return true;
    }
    let t = text.trim();
    let word: String = t.strip_prefix('/').unwrap_or("").chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if word.eq_ignore_ascii_case("tpa") {
        match parse_staff_command(t, false, false) {
            Some(StaffCommand::Tpa(player)) => staff.pull_command(&player, &feed.glyphs, out),
            Some(StaffCommand::Error(e)) => out.talk.push(e),
            _ => return false,
        }
        return true;
    }
    if let Some(c) = dfo_events::dragon::staff_dragon::parse_dragon_command(t) {
        if let Some(e) = c.get("error").and_then(Value::as_str) {
            out.talk.push(e.to_owned());
            return true;
        }
        let on = c.get("on").and_then(Value::as_bool);
        let look = c.get("look").and_then(Value::as_f64);
        let glyphs = Value::from(feed.glyphs.clone());
        // CLIENT-DECIDES: the ride is the page's own pose (staffDragonHost.js command); the relay keeps the `rd` it is
        // sent and its cannons' casts are checked as any cast.
        let line = staff.dragon_command(on, look, &glyphs, fly_was);
        out.talk.push(line);
        return true;
    }
    false
}

/// A key for the staff tools, before the windows and the game: Shift+N (src/scenes/staffViewHost.js key, the flat map
/// toggled and its answer asked), then the POI editor's keys while it is open (src/scenes/poiEditorHost.js
/// keyDown/keyUp). True when taken.
#[allow(clippy::too_many_arguments)]
pub fn key(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    poi: &mut PoiEditorHost,
    code: &str,
    action: Option<&str>,
    (down, repeat, shift, ctrl): (bool, bool, bool, bool),
    out: &mut Out,
) -> bool {
    if code == "KeyN" && shift && !ctrl && down {
        // shortcut: the toggle's `ask()` of the flat answer rides the flat host's own toggle request.
        return repeat || staff.toggle_flat_map(feed, out);
    }
    if down {
        poi.key_down(code, action, ctrl, shift, &mut out.intents)
    } else {
        poi.key_up(code, action)
    }
}

/// The wheel over the world while the POI editor is open (poiEditorHost.js wheel).
pub fn wheel(poi: &mut PoiEditorHost, dy: f64) -> bool {
    poi.wheel(dy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::combat::ask;

    fn line(tab: &str, t: &str) -> Intent {
        ask("chat", "Send", vec![tab.into(), t.into()])
    }

    #[test]
    fn tpa_asks_the_relay_and_dragon_says_its_line() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let feed = StaffFeed { glyphs: vec!["dev".into()], ..Default::default() };
        let left =
            claim(&mut h, &feed, vec![line("local", "/tpa  someone"), line("local", "hi")], 0.0, false, &mut out);
        assert_eq!(left, vec![line("local", "hi")]);
        assert_eq!(out.intents, vec![ask("staff", "pull", vec!["someone".into()])]);
        let left = claim(&mut h, &feed, vec![line("local", "/tpa")], 0.0, false, &mut out);
        assert!(left.is_empty());
        assert_eq!(out.talk.last().map(String::as_str), Some("Usage: /tpa <player>."));
        claim(&mut h, &feed, vec![line("local", "/dragon")], 0.0, false, &mut out);
        assert!(out.talk.last().unwrap().starts_with("You mount"));
    }

    #[test]
    fn a_player_gets_the_courtesy_line_and_no_gate_hides_the_request_path() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let feed = StaffFeed::default();
        claim(&mut h, &feed, vec![line("local", "/tpa x")], 0.0, false, &mut out);
        assert!(out.intents.is_empty());
        assert!(out.talk[0].starts_with("Only an admin"));
    }

    #[test]
    fn staff_tab_line_goes_to_the_staff_chat() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let tab = dfo_ui_social::staff_hosts::STAFF_TAB;
        let left = claim(&mut h, &StaffFeed::default(), vec![line(tab, "hello")], 0.0, false, &mut out);
        assert!(left.is_empty());
    }

    #[test]
    fn shift_n_is_staffs_alone_and_poi_keys_wait_for_the_editor() {
        let (mut h, mut out, mut poi) = (StaffHosts::default(), Out::default(), PoiEditorHost::default());
        let feed = StaffFeed::default();
        assert!(!key(&mut h, &feed, &mut poi, "KeyN", None, (true, false, true, false), &mut out));
        assert!(!key(&mut h, &feed, &mut poi, "KeyW", None, (true, false, false, false), &mut out));
        assert!(!wheel(&mut poi, 1.0));
    }
}
