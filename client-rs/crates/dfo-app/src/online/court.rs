//! The held court (src/scenes/courtHeld.js runHeldCourt, plead): the home's `arrest` act opens the plea box, the
//! plea box asks the home's `plea` act, and the answer frees the player, sends them to the prison door or ends the
//! trial. The client rolls nothing: it asks and shows what the home answers.

use dfo_net::intent::NetWorld;
use serde_json::{json, Value};

/// The plea box's door: Yes is guilty, No is not guilty.
pub const COURT_DOOR: &str = "court";
/// The defence box's door: Yes is the debate, No is the lie.
pub const DEFENCE_DOOR: &str = "courtDefence";
/// The screen a guard's arrest or a surrender asks ([`arrest_args`]).
pub const ARREST_SCREEN: &str = "court";

/// courtActs.js PLEAS.
pub const GUILTY: i64 = 0;
pub const DEBATE: i64 = 1;
pub const LIE: i64 = 2;

// CLIENT-DECIDES: the JS box's G and N keys, and D and L under N, ride the decision box's Yes and No.
const PLEA_HINT: &str = "Yes: guilty. No: not guilty.";
const DEFENCE_HINT: &str = "Yes: debate (Etiquette). No: lie (Streetwise).";

/// courtHeld.js runHeldCourt: the `arrest` act's args, `{ v: 1 }` for a surrender.
pub fn arrest_args(voluntary: bool) -> Value {
    if voluntary {
        json!({ "v": 1 })
    } else {
        json!({})
    }
}

/// The plea an answer on a court door asks, or None when the answer opens the defence box (or is not one).
pub fn plea_of(door: &str, verb: &str) -> Option<i64> {
    match (door, verb) {
        (COURT_DOOR, "Yes") => Some(GUILTY),
        (DEFENCE_DOOR, "Yes") => Some(DEBATE),
        (DEFENCE_DOOR, "No") => Some(LIE),
        _ => None,
    }
}

fn open(world: &mut NetWorld, door: &str, rows: Vec<String>) {
    if let Some(p) = world.player_mut() {
        p.door_rows = rows;
    }
    world.set_door(Some(door.into()));
}

/// The plea box's N: the defence box.
pub fn defence(world: &mut NetWorld) {
    open(world, DEFENCE_DOOR, vec!["How will you convince the court?".into(), DEFENCE_HINT.into()]);
}

/// courtHeld.js runHeldCourt's answer: a rescue releases the player, any other record opens the plea box.
pub fn arrested(cr: Option<&Value>, world: &mut NetWorld, said: &mut Vec<String>) {
    // heldCourtOf: a court record is a punishment type of 0 or 2 and whole fine, days and crime
    let whole = |v: &Value| v.as_i64().is_some_and(|n| n >= 0);
    let held = |c: &&Value| (c["y"] == 0 || c["y"] == 2) && whole(&c["f"]) && whole(&c["d"]) && whole(&c["c"]);
    let Some(cr) = cr.filter(held) else {
        said.push("The court could not hear your case.".into());
        return;
    };
    if cr["o"] == "rescued" {
        // shortcut: the rescue's own lines (`cr.x`) are not read; upgrade when the court's texts are ported
        said.push("Your guild has arranged your release.".into());
        return;
    }
    open(world, COURT_DOOR, vec!["You stand accused. How do you plead?".into(), PLEA_HINT.into()]);
}

/// courtHeld.js plead's answer. The prison door is the driver's (act_answered); the other outcomes close the box.
// shortcut: the plea's skill tally and its deed are not sent; upgrade when the client counts skills online
pub fn sentenced(cr: Option<&Value>, p: i64, world: &mut NetWorld, said: &mut Vec<String>) {
    let o = cr.and_then(|c| c["o"].as_str()).unwrap_or("");
    if o != "prison" {
        world.set_door(None);
    }
    match o {
        "free" => said.push("The court finds you not guilty. You are free to go.".into()),
        "" => said.push("The court could not hear your case.".into()),
        _ if p != GUILTY => said.push("The court finds you guilty.".into()),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plea_keys_ride_yes_and_no() {
        assert_eq!(plea_of(COURT_DOOR, "Yes"), Some(GUILTY));
        assert_eq!(plea_of(COURT_DOOR, "No"), None);
        assert_eq!(plea_of(DEFENCE_DOOR, "Yes"), Some(DEBATE));
        assert_eq!(plea_of(DEFENCE_DOOR, "No"), Some(LIE));
        assert_eq!(arrest_args(true), json!({ "v": 1 }));
    }

    #[test]
    fn an_arrest_opens_the_plea_box_and_a_verdict_closes_it() {
        let mut w = NetWorld::default();
        w.set_player(Some(dfo_intent::Player::default()));
        let mut said = Vec::new();
        arrested(Some(&json!({ "c": 7, "y": 2, "f": 10, "d": 2 })), &mut w, &mut said);
        let p = w.player_mut().cloned();
        assert_eq!(p.as_ref().and_then(|p| p.door.as_deref()), Some(COURT_DOOR));
        let mut m = crate::screens::mounted::Mounted::default();
        m.watch(&dfo_intent::Hud::default(), p.as_ref(), false);
        assert!(m.key("KeyN", None));
        w.set_player(Some(dfo_intent::Player::default()));
        assert_eq!(w.player_mut().map(|p| p.door_rows.len()), Some(2), "the rows stay while the door stands");
        defence(&mut w);
        assert_eq!(w.player_mut().and_then(|p| p.door.clone()).as_deref(), Some(DEFENCE_DOOR));
        sentenced(Some(&json!({ "o": "free", "f": 0, "d": 0 })), DEBATE, &mut w, &mut said);
        assert_eq!(w.player_mut().and_then(|p| p.door.clone()), None);
        assert_eq!(said.last().map(String::as_str), Some("The court finds you not guilty. You are free to go."));
        arrested(Some(&json!({ "o": "rescued", "c": 7, "y": 2, "f": 0, "d": 0 })), &mut w, &mut said);
        assert_eq!(w.player_mut().and_then(|p| p.door.clone()), None);
    }
}
