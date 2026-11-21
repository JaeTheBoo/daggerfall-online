//! The classic screens' steps the JS takes on its own page, here on the online character's save (the driver's
//! `entity`, the realm's checkpoint carries it) and the sheet the windows read: the notebook's move, removal and new
//! note (src/ui/quest/questJournal.js moveEntry, removeEntry, _submitNote over src/systems/notebook.js) and the
//! spellbook's order and deletion (src/ui/spellbookWindow.js swap, confirmDelete, confirmSort).

use dfo_intent::UiAsk;
use dfo_sysb::nr::notebook::{convert_lines, PlayerNotebook};
use serde_json::Value;

/// The step `ask` takes, on `save` and the book `book`; whether it was one of these and changed anything.
pub fn apply(ask: &UiAsk, save: &mut Value, book: &mut Vec<Value>) -> bool {
    let n = |i: usize| ask.args.get(i).and_then(|a| a.parse::<i64>().ok());
    match (ask.screen.as_str(), ask.verb.as_str()) {
        ("journal", verb) => notebook(verb, n(0), n(1), ask.args.get(1).map(String::as_str), save),
        ("spellbook", "delete") => match n(0).and_then(|i| usize::try_from(i).ok()).filter(|i| *i < book.len()) {
            // confirmDelete: `list.splice(deleteSpellIndex, 1)`
            Some(i) => {
                book.remove(i);
                keep_book(save, book)
            }
            None => false,
        },
        // swap(dir): the selected spell trades places with its neighbour, the book's ends holding
        ("spellbook", "swap") => {
            let (Some(i), Some(d)) = (n(0), n(1)) else { return false };
            let j = i + d.signum();
            if d == 0 || i < 0 || j < 0 || i as usize >= book.len() || j as usize >= book.len() {
                return false;
            }
            book.swap(i as usize, j as usize);
            keep_book(save, book)
        }
        // confirmSort: by the shown name; where that changed nothing, by the point cost
        ("spellbook", "sort") => {
            let before = book.clone();
            let name = |v: &Value| v["name"].as_str().unwrap_or_default().to_string();
            book.sort_by_key(name);
            if *book == before {
                // rawSpellPointCost through the host's castCost (world.js: calculateCastCost(sp, playerEntity).sp)
                let me: dfo_sheet::character::Character = serde_json::from_value(save.clone()).unwrap_or_default();
                let cost = |v: &Value| raw_spell_point_cost(v, &me);
                book.sort_by(|a, b| cost(a).total_cmp(&cost(b)));
            }
            keep_book(save, book)
        }
        // pkg-panels-trade
        ("broker", "BuyOffer") => n(0).and_then(|i| usize::try_from(i).ok()).is_some_and(|i| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_millis() as f64);
            broker_buy(i, save, now)
        }),
        ("questlines", "Take") => dfo_net::ui::inbound_acct::ql_take(&ask.args, save), // pkg-panels-acct
        _ => false,
    }
}

/// spellbookWindow.js `rawSpellPointCost`: the spell's cast cost in spell points for the caster `me`.
// shortcut: dfo_magic's calculate_cast_cost leaves out the port's player modifiers (calculateCastCost's
// portMods); upgrade when those are ported.
fn raw_spell_point_cost(v: &Value, me: &dfo_sheet::character::Character) -> f64 {
    let rec = dfo_magic::record::SpellRecord::from_value(v);
    dfo_magic::cost::calculate_cast_cost(&rec, &|k| dfo_sheet::skills::skill_value(me, k), true).sp
}

/// The book back on the save as save.js reads it (`snap.spells`: a whole record loads whole).
fn keep_book(save: &mut Value, book: &[Value]) -> bool {
    save["spells"] = Value::Array(book.to_vec());
    true
}

/// The notebook's step on `save.quest.notebook` (questBridge's snapshot), as notebook.js PlayerNotebook takes it.
// shortcut: the journal's moves and removals act on the notebook's notes, not on the finished quests' list
// (questJournal.js moveEntry by mode); upgrade when the classic journal says its mode in the press.
fn notebook(verb: &str, a: Option<i64>, b: Option<i64>, text: Option<&str>, save: &mut Value) -> bool {
    let data = save["quest"]["notebook"].clone();
    let mut nb = PlayerNotebook::default();
    // the headers are kept as written (their render data rides along for the page that draws them again)
    nb.restore_save_data(&data, &|_| String::new());
    if data.get("notebookEntries").is_some() {
        nb.notes = data["notebookEntries"].as_array().into_iter().flatten().map(convert_lines).collect();
    }
    let len = nb.notes.len() as i64;
    let changed = match (verb, a, b) {
        ("move", Some(s), Some(d)) if (0..len).contains(&s) && (0..=len).contains(&d) => {
            nb.move_note(s as usize, d as usize);
            true
        }
        ("remove", Some(i), _) if (0..len).contains(&i) => {
            nb.remove_note(i as usize);
            true
        }
        // _submitNote: an empty note adds nothing; a note past the end is appended
        ("note", Some(at), _) => match text.filter(|t| !t.is_empty()) {
            Some(t) => nb.add_note(t, usize::try_from(at).ok().filter(|i| (*i as i64) < len)).is_ok(),
            None => false,
        },
        _ => false,
    };
    if changed {
        let mut out = nb.get_save_data();
        if let (Some(o), Some(old)) = (out.as_object_mut(), data.as_object()) {
            // what the notebook does not hold (the hidden quests' and others') stays as the save had it
            for (k, v) in old {
                o.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        if !save["quest"].is_object() {
            save["quest"] = serde_json::json!({});
        }
        save["quest"]["notebook"] = out;
    }
    changed
}

/// sigilBroker.js `makeBrokerSale` as world.js `brokerBuy` calls it: the day's ware `slot` sold off the pack's unlocked
/// stones (brokerSale: brokerOfferState, the offer the stock's own), the piece in, the offer marked bought for its day
/// in the save's `modData.SigilBroker` record (markBrokerBought). All of it or none of it.
// shortcut: no carry gate (planTake's dryRun), the piece pushed, not stacked (addItem); upgrade with the pack's planTake
pub fn broker_buy(slot: usize, save: &mut Value, now_ms: f64) -> bool {
    use dfo_tail::sigil::broker as sb;
    let day = sb::broker_day(now_ms);
    let Some(w) = crate::panels::trade_rules::broker::stock_of_day(day).into_iter().nth(slot) else { return false };
    let (rday, mut ids) = sb::valid_broker_record(save.pointer("/modData/SigilBroker"));
    if rday != day {
        ids.clear();
    }
    let Some(items) = save.get("items").cloned().filter(Value::is_array) else { return false };
    let spendable = sb::stones_locked(&items, false);
    let purse = Value::Array(spendable.iter().map(|&i| items[i].clone()).collect());
    if sb::broker_offer_state(Some(&w.offer()), &purse, &ids, Some(day))["ok"] != Value::Bool(true) {
        return false;
    }
    let Ok(give) = serde_json::to_value(&w.item) else { return false };
    let mut items = items;
    if !sb::spend_stones(&mut items, w.price) {
        return false;
    }
    if let Some(list) = items.as_array_mut() {
        list.push(give);
    }
    ids.push(w.id.clone());
    save["items"] = items;
    if !save.get("modData").is_some_and(Value::is_object) {
        save["modData"] = serde_json::json!({});
    }
    save["modData"]["SigilBroker"] = serde_json::json!({ "day": day, "ids": ids });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(screen: &str, verb: &str, args: &[&str]) -> UiAsk {
        UiAsk { screen: screen.into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn the_book_swaps_deletes_and_sorts() {
        let mut save = json!({});
        let mut book = vec![json!({"name": "b", "cost": 1}), json!({"name": "a", "cost": 2})];
        assert!(apply(&ask("spellbook", "swap", &["0", "1"]), &mut save, &mut book));
        assert_eq!(book[0]["name"], "a");
        assert!(!apply(&ask("spellbook", "swap", &["1", "1"]), &mut save, &mut book), "the end holds");
        assert!(apply(&ask("spellbook", "sort", &[]), &mut save, &mut book));
        assert_eq!(book[0]["name"], "a", "sorted by name changed nothing; by cost the even spells keep their places");
        assert!(apply(&ask("spellbook", "delete", &["0"]), &mut save, &mut book));
        assert_eq!(save["spells"], json!([{"name": "b", "cost": 1}]));
    }

    #[test]
    fn the_notebook_moves_removes_and_takes_a_note() {
        let mut save = json!({"quest": {"notebook": {"notebookEntries": [["one"], ["two"]], "hiddenQuestIds": ["7"]}}});
        let mut book = Vec::new();
        assert!(apply(&ask("journal", "move", &["0", "2"]), &mut save, &mut book));
        let first = |s: &Value| s["quest"]["notebook"]["notebookEntries"][0].clone();
        assert_eq!(first(&save), json!(["two"]));
        assert!(apply(&ask("journal", "remove", &["0"]), &mut save, &mut book));
        assert_eq!(first(&save), json!(["one"]));
        assert!(apply(&ask("journal", "note", &["9", "hello"]), &mut save, &mut book));
        assert_eq!(save["quest"]["notebook"]["notebookEntries"].as_array().unwrap().len(), 2);
        assert_eq!(save["quest"]["notebook"]["hiddenQuestIds"], json!(["7"]));
        assert!(!apply(&ask("journal", "note", &["0", ""]), &mut save, &mut book));
    }
}
