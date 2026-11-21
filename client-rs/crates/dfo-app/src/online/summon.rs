//! The summoning online (scenes/summonAsk.js summonOnline): the hall's Summon asks the home's `summon` act; the answer
//! the home kept in the reward book (`rewardBook.a.s`, serviceActs.js summonRule) is worded here, and a prince who
//! offers a task opens the daedra door on the rows it carries.

use dfo_intent::UiAsk;
use dfo_sysa::daedra_summoning::{princes_by_name, summoning_cost, Daedra, DAEDRA, GLENMORIL_WITCHES, HIRCINE_INDEX};
use serde_json::{json, Value};

use super::NetWorld;

/// The question's door: its Yes asks the home.
pub const SUMMON_DOOR: &str = "summon";

/// The prince a summoner calls (summonAsk.js summonerPrince): Hircine at Glenmoril, else the one the player names.
// shortcut: the named prince is the first of the list (no prince picker yet) and a coven's draw of the day is not
// read; upgrade with the picker (daedraSummoning.js summonByNameRows).
pub fn prince_of(t: f64) -> &'static Daedra {
    if t == GLENMORIL_WITCHES {
        return &DAEDRA[HIRCINE_INDEX];
    }
    princes_by_name().first().copied().unwrap_or(&DAEDRA[HIRCINE_INDEX])
}

/// The question box: the prince and the price at the summoner's regard (summoningCost).
pub fn ask(save: Option<&Value>, t: f64, world: &mut NetWorld) -> (f64, usize) {
    let p = prince_of(t);
    let d = DAEDRA.iter().position(|x| std::ptr::eq(x, p)).unwrap_or(HIRCINE_INDEX);
    let rep = save.map_or(0.0, |s| dfo_rulesd::systems::service_acts::faction_standing(s, t).0);
    let cost = summoning_cost(rep);
    if let Some(p) = world.player_mut() {
        p.door_rows = vec![format!("Summon {}?", DAEDRA[d].name), format!("The summoning costs {cost} gold.")];
    }
    world.set_door(Some(SUMMON_DOOR.into()));
    (t, d)
}

/// The act's arguments (actKinds.js summon `{ t, d, q }`): `q` the quests the page can make, the prince's and
/// Sheogorath's.
// shortcut: both quests are offered as makeable (the quest packs are not asked); upgrade when the quest host reads them.
pub fn act_args(t: f64, d: usize) -> Value {
    json!({ "t": t, "d": d, "q": 3 })
}

/// The box's press: Some((t, d)) on Yes for the act, the door shut either way.
pub fn pressed(ask: &UiAsk, asked: Option<(f64, usize)>, world: &mut NetWorld) -> Option<Option<(f64, usize)>> {
    if ask.screen != SUMMON_DOOR {
        return None;
    }
    world.set_door(None);
    Some(asked.filter(|_| ask.verb == "Yes"))
}

/// worldModes.js outcome on the book's answer: a failure's and a greeting's words said, a task's prince on the daedra
/// door. `said` gets the line.
pub fn answered(save: &Value, world: &mut NetWorld, said: &mut Vec<String>) {
    let s = &save["rewardBook"]["a"]["s"];
    let (Some(kind), Some(who)) = (s[0].as_u64(), s[1].as_u64()) else { return };
    let Some(daedra) = DAEDRA.get(who as usize) else { return };
    match dfo_rulesd::systems::service_acts::SUMMON_ANSWERS.get(kind as usize) {
        Some(&"failed") => said.push("The daedra does not answer.".into()),
        Some(&"greeting") => said.push(format!("{} has met you before.", daedra.name)),
        Some(&"quest") => {
            // shortcut: the offer's own words are the prince's quest message (questBridge.offerBoxes); the prince's
            // name stands in until the quest host makes the offer.
            if let Some(p) = world.player_mut() {
                p.door_rows = vec![format!("{} answers your summons.", daedra.name)];
            }
            world.set_door(Some(crate::screens::mounted::DAEDRA_DOOR.into()));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::WorldSource;

    fn world() -> NetWorld {
        let mut w = NetWorld::default();
        w.set_player(Some(dfo_intent::Player::default()));
        w
    }

    #[test]
    fn glenmoril_calls_hircine_at_the_summoners_price() {
        let mut w = world();
        let save = json!({ "factionRep": { "ids": [GLENMORIL_WITCHES], "rep": [10], "flags": [0] } });
        assert_eq!(ask(Some(&save), GLENMORIL_WITCHES, &mut w), (GLENMORIL_WITCHES, HIRCINE_INDEX));
        let p = w.player().unwrap();
        assert_eq!(p.door.as_deref(), Some(SUMMON_DOOR));
        assert_eq!(p.door_rows, ["Summon Hircine?", "The summoning costs 190000 gold."]);
    }

    #[test]
    fn a_task_opens_the_daedra_door_and_a_failure_is_said() {
        let (mut w, mut said) = (world(), Vec::new());
        answered(&json!({ "rewardBook": { "a": { "s": [2, 8] } } }), &mut w, &mut said);
        assert_eq!(w.player().unwrap().door.as_deref(), Some(crate::screens::mounted::DAEDRA_DOOR));
        assert_eq!(w.player().unwrap().door_rows, ["Sheogorath answers your summons."]);
        answered(&json!({ "rewardBook": { "a": { "s": [0, 8] } } }), &mut w, &mut said);
        assert_eq!(said, ["The daedra does not answer."]);
    }
}
