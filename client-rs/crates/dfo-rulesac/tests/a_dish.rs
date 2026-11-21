//! dishUse against the JS (conformance/dfo-rulesac/a_dish.mjs): arc on and off, refused, renewed, shared and not.
mod common;

use common::{check, s};
use dfo_rulesac::dish_use::{dish_use, DishDoor};
use serde_json::{json, Value};

/// The world a case ran in: the eat seam's recorded answer, the food's name, the bundle effects.js made, the share
/// door's names (and what it was sent).
struct Door {
    on: bool,
    eat: Value,
    name: String,
    bundle: Value,
    peers: Option<Vec<String>>,
    sent: Vec<Value>,
}

impl DishDoor for Door {
    fn survival_on(&self) -> bool {
        self.on
    }
    fn eat_food(&mut self, _item: &Value, collection: &mut Vec<Value>) -> Option<Value> {
        *collection = self.eat[1].as_array().cloned().unwrap_or_default();
        (!self.eat[0].is_null()).then(|| self.eat[0].clone())
    }
    fn food_name(&self, _item: &Value) -> String {
        self.name.clone()
    }
    fn bundle(&self, effects: &mut Vec<Value>, _: &str, _: &str, _: f64) -> Value {
        effects.push(self.bundle.clone());
        self.bundle.clone()
    }
    fn feast_entry(&self, _: &str, _: &str) -> bool {
        false
    }
    fn share(&mut self, spell: &Value, name: &str) -> Option<Vec<String>> {
        let peers = self.peers.clone()?;
        self.sent.push(json!([spell, name]));
        Some(peers)
    }
}

#[test]
fn dish_use_matches_js() {
    check("a_dish.json", 260, |name, a| match name {
        "dishUse" => {
            let mut door = Door {
                on: a[4].as_bool().unwrap(),
                eat: a[5].clone(),
                name: s(&a[6]).to_string(),
                bundle: a[7].clone(),
                peers: a[8].as_array().map(|l| l.iter().map(|n| s(n).to_string()).collect()),
                sent: Vec::new(),
            };
            let mut collection = a[1].as_array().cloned().unwrap();
            let at = a[2].as_i64().filter(|i| *i >= 0).map(|i| i as usize);
            let mut effects = a[3].as_array().cloned();
            let out = dish_use(&mut door, &a[0], &mut collection, at, effects.as_mut());
            json!([out, collection, effects, door.sent])
        }
        _ => panic!("unknown case {name}"),
    });
}
