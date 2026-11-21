//! Immersive Travel's gate blocks (src/world/immersiveTravelGates.js), the rule half: which served files are the mod's
//! four gates (IT_GATE_FILE), whether a town stands a carriage at its gate, each gate block's frame, the records a
//! patch appends and the served file with them laid. installImmersiveTravelGates (the world-data layer's registration)
//! and carriageRecordsOf (its live table) are WIRING.

use dfo_scene::makers::townwall::is_wall_carrier;
use serde_json::{Map, Value};

/// The two arrays the mod appends to.
pub const GATE_ARRAYS: [&str; 2] = ["Misc3dObjectRecords", "MiscFlatObjectRecords"];

/// IT_GATE_FILE: the gate a served file is (`WALLAA08` .. `WALLAA11`, alone or under a composite's name), or none.
pub fn it_gate_file(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".RMB.json")?;
    let gate = stem.get(..8).filter(|g| matches!(*g, "WALLAA08" | "WALLAA09" | "WALLAA10" | "WALLAA11"))?;
    let rest = &stem[8..];
    let ok = rest.is_empty()
        || rest
            .strip_prefix('.')
            .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()));
    ok.then_some(gate)
}

/// hasCarriageGate: one of a town's exterior blocks is a gate the mod edits, or a wall's carrier on its outline.
pub fn has_carriage_gate(block_names: &[Option<String>]) -> bool {
    block_names.iter().any(|n| {
        let n = n.as_deref().unwrap_or("");
        it_gate_file(&format!("{}.json", n.to_uppercase())).is_some() || is_wall_carrier(n)
    })
}

/// IT_GATE_FRAMES: each gate block's gate model's origin (the block's metres, x east, z north) and outward normal.
pub const IT_GATE_FRAMES: [(&str, [f64; 2], [f64; 2]); 4] = [
    ("WALLAA08", [38.4, 11.2], [0.0, 1.0]),
    ("WALLAA09", [11.2, 64.0], [1.0, 0.0]),
    ("WALLAA10", [38.4, 91.2], [0.0, -1.0]),
    ("WALLAA11", [91.2, 38.4], [-1.0, 0.0]),
];

/// A patch's appended records, per array.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateAppends {
    pub misc3d: Vec<Value>,
    pub misc_flat: Vec<Value>,
}

impl GateAppends {
    fn of(&self, k: &str) -> &Vec<Value> {
        if k == GATE_ARRAYS[0] {
            &self.misc3d
        } else {
            &self.misc_flat
        }
    }
}

/// gateAppends: the patch's `i` ops into the block's two misc arrays at or past the classic counts (`counts`, by array,
/// none read as 0); every other op is passed over.
pub fn gate_appends(ops: &[Value], counts: Option<&Map<String, Value>>) -> GateAppends {
    let mut out = GateAppends::default();
    for op in ops {
        let (kind, path) = (&op[0], op[1].as_array());
        let Some(path) = path.filter(|p| p.len() == 3) else { continue };
        let Some(arr) = path[1].as_str().filter(|a| GATE_ARRAYS.contains(a)) else { continue };
        if kind != "i" || path[0] != "RmbBlock" {
            continue;
        }
        if let Some(c) = counts {
            let at = path[2].as_f64().unwrap_or(f64::NAN);
            let floor = c.get(arr).and_then(Value::as_f64).unwrap_or(0.0);
            if !(at >= floor) {
                continue;
            }
        }
        let v = op.get(2).cloned().unwrap_or(Value::Null);
        if arr == GATE_ARRAYS[0] {
            out.misc3d.push(v);
        } else {
            out.misc_flat.push(v);
        }
    }
    out
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// layGateRecords: the served file with the mod's records appended to its block's arrays; a file with no block as is.
pub fn lay_gate_records(json: &Value, appends: &GateAppends) -> Value {
    let Some(rmb) = json.get("RmbBlock").filter(|r| truthy(r)) else { return json.clone() };
    let mut next = rmb.as_object().cloned().unwrap_or_default();
    for k in GATE_ARRAYS {
        let add = appends.of(k);
        if add.is_empty() {
            continue;
        }
        let mut list = rmb.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        list.extend(add.iter().cloned());
        next.insert(k.into(), Value::Array(list));
    }
    let mut out = json.as_object().cloned().unwrap_or_default();
    out.insert("RmbBlock".into(), Value::Object(next));
    Value::Object(out)
}
