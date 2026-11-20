//! A stamped quest's questlines state (`qlState.js`): the quest saves and restores it, the layer reads and writes it.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// The one stamp this law knows (`QL_STAMP`). A save carrying another reads as unstamped.
pub const QL_STAMP: i64 = 1;

/// A stamped quest's state (`freshState`). The fields serialise in the JS order; the maps are sorted, which the
/// canonical save digests read the same as the JS insertion order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QlState {
    /// Always [`QL_STAMP`].
    pub stamp: i64,
    /// The quest's tier, 1 to 4.
    pub tier: i64,
    /// The objectives shown, by id, first shown first.
    pub opened: Vec<String>,
    /// The objectives done.
    pub done: Vec<String>,
    /// The objectives failed.
    pub failed: Vec<String>,
    /// Each branch's choice: branch id to choice id.
    pub choices: BTreeMap<String, String>,
    /// The outcome reached.
    pub outcome: Option<String>,
    /// The script paid (GivePc's moment).
    pub paid: bool,
    /// The outcome was settled at the end.
    pub moved: bool,
    /// The acts heard since the quest began, by kind.
    pub acts: BTreeMap<String, i64>,
    /// A copy received from a party member.
    pub received: bool,
    /// The binding mends this state has taken.
    pub reread: Vec<String>,
}

impl Default for QlState {
    fn default() -> Self {
        QlState {
            stamp: QL_STAMP,
            tier: 1,
            opened: Vec::new(),
            done: Vec::new(),
            failed: Vec::new(),
            choices: BTreeMap::new(),
            outcome: None,
            paid: false,
            moved: false,
            acts: BTreeMap::new(),
            received: false,
            reread: Vec::new(),
        }
    }
}

/// `Number.isSafeInteger`.
pub(crate) fn safe_int(v: Option<&Value>) -> Option<i64> {
    let f = v?.as_f64()?;
    (f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_991.0).then_some(f as i64)
}

fn id_list(v: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in v.and_then(Value::as_array).into_iter().flatten() {
        if let Some(s) = x.as_str().filter(|s| !s.is_empty()) {
            if !out.iter().any(|o| o == s) {
                out.push(s.to_string());
            }
        }
    }
    out
}

fn union(a: &[String], b: &[String]) -> Vec<String> {
    let mut out = a.to_vec();
    for x in b {
        if !out.contains(x) {
            out.push(x.clone());
        }
    }
    out
}

impl QlState {
    /// `readState`: a save's `ql` read back - a stamp this law knows and each field of its own kind - else `None`.
    pub fn read(data: &Value) -> Option<QlState> {
        if !data.is_object() || data.get("stamp").and_then(Value::as_f64) != Some(QL_STAMP as f64) {
            return None;
        }
        let map = |k: &str| data.get(k).and_then(Value::as_object);
        Some(QlState {
            stamp: QL_STAMP,
            tier: safe_int(data.get("tier")).map_or(1, |t| t.clamp(1, 4)),
            opened: id_list(data.get("opened")),
            done: id_list(data.get("done")),
            failed: id_list(data.get("failed")),
            choices: map("choices")
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| {
                    Some((k.clone(), v.as_str().filter(|s| !s.is_empty())?.to_string()))
                })
                .collect(),
            outcome: data
                .get("outcome")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            paid: data.get("paid") == Some(&Value::Bool(true)),
            moved: data.get("moved") == Some(&Value::Bool(true)),
            acts: map("acts")
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), safe_int(Some(v)).filter(|&n| n > 0)?)))
                .collect(),
            received: data.get("received") == Some(&Value::Bool(true)),
            reread: id_list(data.get("reread")),
        })
    }

    /// The state as a save writes it (`writeState`).
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// `receivedState`: a shared copy's state - the party's progress; the tier at the floor, the reward unpaid, the
    /// standing unmoved, no acts heard, and marked received.
    pub fn received(data: &Value) -> Option<QlState> {
        QlState::read(data).map(|st| QlState {
            tier: 1,
            paid: false,
            moved: false,
            acts: BTreeMap::new(),
            received: true,
            ..st
        })
    }

    /// `mergeSharedState`: a resync's state, monotonic; what is the holder's own stays.
    pub fn merge(local: Option<&QlState>, incoming: &Value) -> Option<QlState> {
        let local = local?;
        let Some(inc) = QlState::read(incoming) else {
            return Some(local.clone());
        };
        let done = union(&local.done, &inc.done);
        let mut choices = inc.choices.clone();
        choices.extend(local.choices.clone());
        Some(QlState {
            opened: union(&local.opened, &inc.opened),
            failed: union(&local.failed, &inc.failed)
                .into_iter()
                .filter(|x| !done.contains(x))
                .collect(),
            done,
            choices,
            outcome: local.outcome.clone().or(inc.outcome),
            ..local.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn read_refuses_another_stamp_and_cleans_fields() {
        assert!(QlState::read(&json!({"stamp": 2})).is_none());
        let st = QlState::read(
            &json!({"stamp": 1, "tier": 9, "done": ["a", "a", 3, ""], "acts": {"x": 0, "y": 2}}),
        )
        .unwrap_or_default();
        assert_eq!(
            (st.tier, st.done.clone(), st.acts.len()),
            (4, vec!["a".to_string()], 1)
        );
        let merged = QlState::merge(
            Some(&st),
            &json!({"stamp": 1, "failed": ["a", "b"], "outcome": "x"}),
        );
        assert_eq!(
            merged.map(|m| (m.failed, m.outcome)),
            Some((vec!["b".into()], Some("x".into())))
        );
    }
}
