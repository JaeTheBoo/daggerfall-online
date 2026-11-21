//! The rest's warning (restWarning.js restAilmentLines): a rest begun while a poison or a plain disease works on the
//! player asks first in a decision box; its Yes opens the rest window, its No leaves the player where they were.

use dfo_intent::{UiAsk, WorldSource};
use serde_json::Value;

use super::NetWorld;

/// The warning box's door; the rest window's own door, which opens the Rest panel (panels::PanelId::Rest).
pub const REST_WARN_DOOR: &str = "restWarn";
pub const REST_DOOR: &str = "rest";

/// The warning's lines for the save's `activeEffects`, none when nothing ails the player.
pub fn lines_of(save: &Value) -> Option<Vec<String>> {
    let effects: Vec<dfo_travel::rest_session::Ailment> = save["activeEffects"]
        .as_array()?
        .iter()
        .map(|e| dfo_travel::rest_session::Ailment {
            kind: e["kind"].as_str().unwrap_or_default().into(),
            ended: e["ended"].as_bool().unwrap_or(false),
            infection: e["infection"].as_bool().unwrap_or(false),
        })
        .collect();
    let l = dfo_travel::rest_session::rest_ailment_lines(&effects)?;
    Some(l.iter().map(|s| s.to_string()).collect())
}

/// world.js toggleRest: the Rest key with an ailment opens the box instead of the window; true when it did.
pub fn warned(save: Option<&Value>, world: &mut NetWorld) -> bool {
    let Some(rows) = save.and_then(lines_of) else { return false };
    if let Some(p) = world.player_mut() {
        p.door_rows = rows;
    }
    world.set_door(Some(REST_WARN_DOOR.into()));
    true
}

/// The box's answer and the rest window's close; true when the ask was one of these.
pub fn answered(ask: &UiAsk, world: &mut NetWorld) -> bool {
    match (ask.screen.as_str(), ask.verb.as_str()) {
        (REST_WARN_DOOR, "Yes") => world.set_door(Some(REST_DOOR.into())),
        (REST_WARN_DOOR, _) => world.set_door(None),
        (REST_DOOR, "Close" | "Finished") if world.player().is_some_and(|p| p.door.as_deref() == Some(REST_DOOR)) => {
            world.set_door(None);
            return false;
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_poison_warns_and_an_infection_does_not() {
        let save = json!({ "activeEffects": [{ "kind": "poison" }] });
        assert_eq!(lines_of(&save).unwrap()[0], "You are poisoned.");
        let save =
            json!({ "activeEffects": [{ "kind": "disease", "infection": true }, { "kind": "poison", "ended": true }] });
        assert!(lines_of(&save).is_none());
        assert!(lines_of(&json!({})).is_none());
    }

    #[test]
    fn the_box_yes_opens_the_rest_door_and_its_no_shuts_it() {
        let mut w = NetWorld::default();
        w.set_player(Some(dfo_intent::Player::default()));
        let save = json!({ "activeEffects": [{ "kind": "disease" }] });
        assert!(warned(Some(&save), &mut w));
        assert_eq!(w.player().unwrap().door.as_deref(), Some(REST_WARN_DOOR));
        assert_eq!(w.player().unwrap().door_rows[0], "You are diseased.");
        let ask = |s: &str, v: &str| UiAsk { screen: s.into(), verb: v.into(), ..Default::default() };
        assert!(answered(&ask(REST_WARN_DOOR, "Yes"), &mut w));
        assert_eq!(w.player().unwrap().door.as_deref(), Some(REST_DOOR));
        assert!(!answered(&ask(REST_DOOR, "Close"), &mut w));
        assert_eq!(w.player().unwrap().door, None);
        assert!(!warned(Some(&json!({})), &mut w));
    }
}
