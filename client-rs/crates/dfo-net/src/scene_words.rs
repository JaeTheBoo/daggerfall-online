//! The scene words the window hosts read off the wire (pkg-winrows-wsscene): a region room's travellers read whole on
//! its welcome (src/net/online.js `_receive` welcome's `tr` -> `onTravellerRoom`, src/scenes/regionChaseHost.js `room`)
//! and a dungeon room's foe records carrying the traits' wire (src/scenes/dungeonContext.js applyFoeRecord ->
//! foeTraitsHost.js `readTraitWire`). Taken once a frame by the window rows.

use dfo_wire::relay::limits::{TRAV_STALE_MS, TRAV_WELCOME_MAX};
use serde_json::Value;

/// One foe record's traits wire, by its owner and record number.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeWire {
    pub owner: String,
    pub id: u64,
    /// The record's species (`t`), when it says one.
    pub kind: Option<i64>,
    /// The record as sent (its `z`, `bt`, `bw`, `bv`).
    pub wire: Value,
}

/// The scene's wire words, held until the next take.
#[derive(Debug, Default)]
pub struct SceneWords {
    /// The last region welcome's travellers, each `(id, frame, age seconds)`.
    room: Option<Vec<(String, Value, f64)>>,
    wires: Vec<FoeWire>,
    /// The owners' tamed dragons said on their foes frames (`dk`, exteriorFoes.js onDragonKeep): owner and record
    /// (null: none stands), oldest first.
    keeps: Vec<(String, Value)>,
}

impl SceneWords {
    /// src/net/online.js welcome: a region room's `tr`, each row through validTravellerFrame, its `ag` clamped to
    /// [0, TRAV_STALE_MS/1000] and floored, mine (`me`) left out. An other room's welcome says nothing here.
    pub fn welcomed(&mut self, room: &str, frame: &Value, me: &str) {
        if !crate::rooms::is_region_room(room) {
            return;
        }
        let rows = frame.get("tr").and_then(Value::as_array).cloned().unwrap_or_default();
        let list = rows
            .iter()
            .take(TRAV_WELCOME_MAX as usize)
            .filter_map(|r| {
                let mut t = r.clone();
                t.as_object_mut()?.insert("t".into(), Value::from("trav"));
                let f = dfo_wire::relay::law::by_name("validTravellerFrame").map_or(Value::Null, |law| law(&t));
                let id = f.get("id").and_then(Value::as_str)?.to_string();
                if f.get("p").is_none_or(Value::is_null) || id == me {
                    return None;
                }
                let ag = r.get("ag").and_then(Value::as_f64).filter(|a| a.is_finite());
                let ag = ag.map_or(0.0, |a| a.floor().clamp(0.0, (TRAV_STALE_MS / 1000) as f64));
                Some((id, f, ag))
            })
            .collect();
        self.room = Some(list);
    }

    /// A foes frame (`onFoes`/`onOwnFoes`: owner, `{f: [records]}`): each record that carries a trait's wire
    /// (`bw`, `bv`, `bt` or `z`) kept for the traits host.
    pub fn foes(&mut self, on: &str, args: &[Value]) {
        if on != "onFoes" && on != "onOwnFoes" {
            return;
        }
        if let (Some(owner), Some(dk)) = (args.first().and_then(Value::as_str), args.get(1).and_then(|d| d.get("dk"))) {
            if on == "onFoes" {
                self.keeps.push((owner.to_string(), dk.clone()));
            }
        }
        let (Some(owner), Some(list)) =
            (args.first().and_then(Value::as_str), args.get(1).and_then(|d| d.get("f")).and_then(Value::as_array))
        else {
            return;
        };
        for r in list {
            let Some(id) = r.get("i").and_then(Value::as_u64) else { continue };
            if !["bw", "bv", "bt", "z"].iter().any(|k| r.get(*k).is_some()) {
                continue;
            }
            self.wires.push(FoeWire {
                owner: owner.to_string(),
                id,
                kind: r.get("t").and_then(Value::as_i64),
                wire: r.clone(),
            });
        }
    }

    /// The region welcome's travellers, once.
    pub fn take_room(&mut self) -> Option<Vec<(String, Value, f64)>> {
        self.room.take()
    }

    /// The tamed dragons' words heard since the last take, oldest first.
    pub fn take_keeps(&mut self) -> Vec<(String, Value)> {
        std::mem::take(&mut self.keeps)
    }

    /// The trait wires heard since the last take, oldest first.
    pub fn take_wires(&mut self) -> Vec<FoeWire> {
        std::mem::take(&mut self.wires)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn foe_wires_are_kept_only_with_trait_fields() {
        let mut s = SceneWords::default();
        s.foes("onFoes", &[json!("o1"), json!({ "f": [{ "i": 3, "t": 5, "bw": 1 }, { "i": 4, "h": 9 }] })]);
        s.foes("onFoes", &[json!("o2"), json!({ "f": [], "dk": null })]);
        assert_eq!(s.take_keeps(), vec![("o2".to_string(), Value::Null)], "a dragon's word, even none");
        assert!(s.take_keeps().is_empty());
        s.foes("onChat", &[json!("o1"), json!({ "f": [{ "i": 5, "bw": 1 }] })]);
        let w = s.take_wires();
        assert_eq!(w.len(), 1);
        assert_eq!((w[0].owner.as_str(), w[0].id, w[0].kind), ("o1", 3, Some(5)));
        assert!(s.take_wires().is_empty());
    }

    #[test]
    fn a_non_region_welcome_says_no_room() {
        let mut s = SceneWords::default();
        s.welcomed("cell:0:0", &json!({ "tr": [] }), "me");
        assert_eq!(s.take_room(), None);
    }
}
