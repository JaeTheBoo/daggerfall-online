//! The relay's words the scene hosts hear themselves (dfo-net `NetWorld::host_words`), handed each to its host as
//! src/scenes/world.js wires them: the dungeon room's Delve word (`online.onDelve` through delveLink.js), the hub's
//! Hollow record (`link.onSd`, sdLanes.js heard), the realm's hall and fight words (`online.onSdHall`,
//! `online.onSdFight`), my Hour receipt (`onSdReceipt`, sdSpoilsReceipt) and a party mate's kept kills
//! (`link.onParty`, creditKeptKills).

use dfo_events::super_dungeon::fight::fold_sd_fight;
use dfo_events::super_dungeon::receipt::read_sd_receipt;
use dfo_scenerules::scenes::quest::KeptKillRow;
use serde_json::Value;

use super::DungeonHosts;
use crate::hosts::quest::QuestHost;
use crate::hosts::sd::SdHosts;

/// The Hour's slot while its place is shown (hour_hosts stands slot 1).
// shortcut: no Place names the realm's slot yet; read it from the place once the feed names the realm.
const HOUR_SLOT: f64 = 1.0;

/// The hosts that hear the words.
pub struct Hearers<'a> {
    pub dungeon: &'a mut DungeonHosts,
    pub sd: &'a mut SdHosts,
    pub quest: &'a mut QuestHost,
}

/// Each word to its host, at the wall clock `now` (ms); `in_party(acct)` answers whether a mate is in my party.
pub fn route(words: Vec<(&str, Vec<Value>)>, h: Hearers, in_party: &dyn Fn(&str) -> bool, now: f64) {
    for (on, args) in words {
        let w = args.first().unwrap_or(&Value::Null);
        match on {
            "onDelve" => h.dungeon.heard(on, &args),
            "onSd" => h.sd.hub.heard(w, now),
            // world.js sdHallHeard: the hall host reads the realm's own word, its slot judged there
            "onSdHall" => h.sd.hall_word = Some(w.clone()),
            // world.js sdFightHeard: a fall of me (`bd`) is the count's, a whole state of another slot is not mine
            "onSdFight" => {
                let Some(hour) = h.dungeon.hours.as_mut() else { continue };
                let k = w.get("k").and_then(Value::as_str);
                if k == Some("bd") || (k == Some("st") && w.get("s").and_then(Value::as_f64) != Some(HOUR_SLOT)) {
                    continue;
                }
                hour.fight = fold_sd_fight(&hour.fight, Some(w), now);
            }
            // sdSpoilsReceipt: a receipt for the Hour I stand in waits for its burst
            "onSdReceipt" => {
                let d = w.as_str().and_then(read_sd_receipt).and_then(|c| c.get("d").and_then(Value::as_f64));
                if h.dungeon.hours.is_some() && d == Some(HOUR_SLOT) {
                    h.sd.receipt = true;
                }
            }
            "onParty" => {
                let acct = w.as_str().unwrap_or("");
                let rows = args.get(1).and_then(|p| p.get("qk")).and_then(Value::as_array);
                if let (Some(rows), true) = (rows, !acct.is_empty() && in_party(acct)) {
                    h.quest.kept_kills(acct, &kept_rows(rows), now);
                }
            }
            _ => {}
        }
    }
}

/// A pose's `qk` rows: each a quest, a Foe's symbol and the foe's number; a row missing its names is none.
fn kept_rows(rows: &[Value]) -> Vec<KeptKillRow> {
    let text = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(str::to_owned);
    (rows.iter())
        .filter_map(|r| {
            let i = r.get("i").and_then(Value::as_f64).unwrap_or(f64::NAN);
            Some(KeptKillRow { q: text(r, "q")?, s: text(r, "s")?, i })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_word_reaches_its_host() {
        let (mut dungeon, mut sd, mut quest) = (DungeonHosts::default(), SdHosts::new(), QuestHost::new());
        dungeon.hours = Some(super::super::hour_hosts::Hour::new(1));
        let hall = json!({ "s": 1, "st": [0, 0, 0] });
        let words = vec![
            ("onSdHall", vec![hall.clone()]),
            ("onSdFight", vec![json!({ "k": "bd" })]),
            ("onSdReceipt", vec![json!("not a receipt")]),
            ("onParty", vec![json!("mate"), json!({ "qk": [{ "q": "S0000999", "s": "rat", "i": 4 }, { "q": 1 }] })]),
        ];
        let before = dungeon.hours.as_ref().map(|h| format!("{:?}", h.fight));
        let h = Hearers { dungeon: &mut dungeon, sd: &mut sd, quest: &mut quest };
        route(words, h, &|a| a == "mate", 0.0);
        assert_eq!(sd.hall_word, Some(hall));
        assert!(!sd.receipt, "a receipt that does not read is none");
        assert_eq!(dungeon.hours.as_ref().map(|h| format!("{:?}", h.fight)), before, "a fall of me is not the fight's");
    }

    #[test]
    fn a_row_needs_its_quest_and_its_foe() {
        let rows = kept_rows(&[json!({ "q": "Q", "s": "rat", "i": 4 }), json!({ "q": "Q" }), json!(3)]);
        assert_eq!(rows, vec![KeptKillRow { q: "Q".into(), s: "rat".into(), i: 4.0 }]);
    }
}
