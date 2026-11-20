//! The quest lens's words and news (`src/ui/quest/questLens.js`): where a journal entry's target is said to be, the
//! current objective, and the news a look turns up (a quest started, updated, an objective done, a clock turned
//! urgent, a quest completed or ended). Reading the target off a quest message needs the quest engine's message
//! objects (`entryTarget`, `quietText`): the host hands the target record in.

use dfo_items::locale::format_text;
use serde_json::{json, Value};

use crate::js::{t, truthy, value_to_string};

/// `QUEST_URGENT_SECONDS` (src/ui/quest/questRail.js): a clock under a day is urgent.
pub const QUEST_URGENT_SECONDS: f64 = 86_400.0;

/// `WHERE_TEXT.here`, `.offMap`, `.show`.
pub const WHERE_HERE: &str = "you are here";
pub const WHERE_OFF_MAP: &str = "Not on your map yet. Ask around for directions.";
pub const WHERE_SHOW: &str = "Show on map";

/// `WHERE_TEXT.offMapPastBay`.
pub fn where_off_map_past_bay() -> String {
    t("quest.where.offMapPastBay", "Beyond the Iliac Bay, past the edge of your map.", &json!({}))
}

/// `WHERE_TEXT.showLabel(place)`.
pub fn where_show_label(place: &str) -> String {
    format!("Show on map: {place}")
}

/// `locationInRegionText(locationName, regionName)`: "Daggerfall in Daggerfall province".
pub fn location_in_region_text(location: &str, region: &str) -> String {
    format_text("{0} in {1} province", &[location, region])
}

/// `targetWords(target)`'s answer: the entry's place line, the note under it, the map find, and the town.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetWords {
    pub where_: String,
    pub note: Option<String>,
    pub find: Value,
    pub town: Option<String>,
}

fn text_of(v: Option<&Value>) -> Option<String> {
    v.filter(|x| truthy(Some(x))).map(value_to_string)
}

/// `targetWords(target)`: a target record (`entryTarget`'s) in words; None where it names no place nor building.
pub fn target_words(target: &Value) -> Option<TargetWords> {
    if !truthy(Some(target)) {
        return None;
    }
    let loc = text_of(target.get("locationName"));
    let region = text_of(target.get("regionName"));
    let building = text_of(target.get("buildingName"));
    let place = match (&loc, &region) {
        (Some(l), Some(r)) => Some(location_in_region_text(l, r)),
        (Some(l), None) => Some(l.clone()),
        (None, Some(r)) => Some(format!("Somewhere in {r} province")),
        (None, None) => None,
    };
    if place.is_none() && building.is_none() {
        return None;
    }
    let where_ = [building, place.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
    let here = truthy(target.get("here"));
    let note = (loc.is_some() && target.get("onMap") == Some(&Value::Bool(false)) && !here).then(|| {
        if truthy(target.get("pastBay")) {
            where_off_map_past_bay()
        } else {
            WHERE_OFF_MAP.to_string()
        }
    });
    Some(TargetWords {
        where_: if here { format!("{where_} ({WHERE_HERE})") } else { where_ },
        note,
        find: match target.get("find") {
            None | Some(Value::Null) => Value::Null,
            Some(f) => f.clone(),
        },
        town: place,
    })
}

/// `currentObjective(ql)`: the first open objective that is not optional, else the first open one; its text.
pub fn current_objective(ql: &Value) -> Value {
    let open: Vec<&Value> =
        ql.get("objectives").and_then(Value::as_array).into_iter().flatten().filter(|o| o["state"] == "open").collect();
    let pick = open.iter().find(|o| !truthy(o.get("optional"))).or(open.first());
    match pick.and_then(|o| o.get("text")) {
        None | Some(Value::Null) => Value::Null,
        Some(x) => x.clone(),
    }
}

/// An entry as the news reads it: its key (`entryKey`) and its step and message ids.
#[derive(Clone, Debug, PartialEq)]
pub struct NewsEntry {
    pub key: String,
    pub step_id: Value,
    pub message_id: Value,
}

/// A quest of this look, as the news reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct NewsQuest {
    pub id: Value,
    pub title: Value,
    pub main: Value,
    pub clock_seconds: Option<f64>,
    pub urgent: bool,
    pub entries: Vec<NewsEntry>,
    /// The objectives done: (id, text).
    pub done: Vec<(Value, Value)>,
}

/// What the last look kept of a quest (`_last`'s row).
#[derive(Clone, Debug, PartialEq)]
struct Was {
    title: Value,
    main: Value,
    clock_seconds: Option<f64>,
    news_keys: Vec<String>,
    done: Vec<Value>,
}

/// `newsKey(id, e)`: an entry's identity across looks (its step's, else its message's).
pub fn news_key(id: &Value, e: &NewsEntry) -> String {
    let id = template(id);
    if e.step_id.is_null() {
        format!("{id}|m{}", template(&e.message_id))
    } else {
        format!("{id}|{}|{}", template(&e.step_id), template(&e.message_id))
    }
}

fn template(v: &Value) -> String {
    value_to_string(v)
}

/// The lens's memory between looks (`_last`, `_known`): quest ids compared as the JS Map compares them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestNews {
    last: Option<Vec<(Value, Was)>>,
    known: Vec<Value>,
}

impl QuestNews {
    /// `reset()`.
    pub fn reset(&mut self) {
        *self = QuestNews::default();
    }

    /// One look's news and memory: the events (none on the first look), then what the next look compares against.
    /// `ended` is the log's ended quests: (id, success); `shelved` the ids set aside, kept in memory while away.
    pub fn look(&mut self, quests: &[NewsQuest], ended: &[(Value, bool)], shelved: &[Value]) -> Vec<Value> {
        let events = if self.last.is_some() { self.diff(quests, ended) } else { Vec::new() };
        for q in quests {
            if !self.known.contains(&q.id) {
                self.known.push(q.id.clone());
            }
        }
        let mut last: Vec<(Value, Was)> = quests
            .iter()
            .map(|q| {
                let was = Was {
                    title: q.title.clone(),
                    main: q.main.clone(),
                    clock_seconds: q.clock_seconds,
                    news_keys: q.entries.iter().map(|e| news_key(&q.id, e)).collect(),
                    done: q.done.iter().map(|(id, _)| id.clone()).collect(),
                };
                (q.id.clone(), was)
            })
            .collect();
        for (id, was) in self.last.take().unwrap_or_default() {
            if shelved.contains(&id) && !last.iter().any(|(k, _)| *k == id) {
                last.push((id, was));
            }
        }
        self.last = Some(last);
        events
    }

    fn diff(&mut self, quests: &[NewsQuest], ended: &[(Value, bool)]) -> Vec<Value> {
        let mut events = Vec::new();
        let last = self.last.clone().unwrap_or_default();
        let was_of = |id: &Value| last.iter().find(|(k, _)| k == id).map(|(_, w)| w);
        for q in quests {
            let was = was_of(&q.id);
            let base = |ty: &str| json!({ "type": ty, "id": q.id, "title": q.title, "main": q.main });
            if was.is_none() && !self.known.contains(&q.id) {
                events.push(base("started"));
                continue;
            }
            let had: Vec<&String> = was.map(|w| w.news_keys.iter().collect()).unwrap_or_default();
            let fresh: Vec<&String> =
                q.entries.iter().filter(|e| !had.contains(&&news_key(&q.id, e))).map(|e| &e.key).collect();
            if !fresh.is_empty() {
                let mut ev = base("updated");
                ev["entries"] = json!(fresh);
                events.push(ev);
            }
            let done_now: Vec<&(Value, Value)> =
                q.done.iter().filter(|(id, _)| !was.is_some_and(|w| w.done.contains(id))).collect();
            if let (Some(_), Some(last_done)) = (was, done_now.last()) {
                let mut ev = base("objective");
                ev["text"] = last_done.1.clone();
                events.push(ev);
            }
            if was.and_then(|w| w.clock_seconds).is_some_and(|c| c >= QUEST_URGENT_SECONDS) && q.urgent {
                let mut ev = base("urgent");
                ev["clockSeconds"] = q.clock_seconds.map_or(Value::Null, crate::js::number);
                events.push(ev);
            }
        }
        for (id, was) in &last {
            if quests.iter().any(|q| q.id == *id) {
                continue;
            }
            let Some((_, success)) = ended.iter().find(|(e, _)| e == id) else { continue };
            let ty = if *success { "completed" } else { "ended" };
            events.push(json!({ "type": ty, "id": id, "title": was.title, "main": was.main }));
            self.known.retain(|k| k != id);
        }
        events
    }
}
