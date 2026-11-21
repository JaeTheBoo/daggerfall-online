//! A room's strays back to their owner against the JS (conformance/dfo-rulesj/h_decor.mjs): the stub room rebuilt and
//! its takes, the gives and the line compared.
mod common;

use common::check;
use serde_json::{json, Value};

use dfo_rulesj::decor_strays::{return_unstood, StrayRoom};

struct Room<'a> {
    ids: Option<Vec<String>>,
    held: &'a Value,
    unserved: Option<Vec<Value>>,
    taken: Vec<String>,
}
impl StrayRoom for Room<'_> {
    fn own_ids(&self) -> Option<Vec<String>> {
        self.ids.clone()
    }
    fn take_own(&mut self, id: &str) -> Option<Value> {
        self.taken.push(id.into());
        self.held.get(id).filter(|v| !v.is_null()).cloned()
    }
    fn take_unserved(&mut self, pieces: &[Value]) -> Option<Vec<Value>> {
        let u = self.unserved.clone()?;
        self.taken.push(format!("unserved:{}", pieces.len()));
        Some(u)
    }
}

#[test]
fn h_decor() {
    check("h_decor.json", 24, |name, a| {
        assert_eq!(name, "returnUnstood");
        let mut room = Room {
            ids: a[0].as_array().map(|l| l.iter().map(|v| v.as_str().unwrap().to_string()).collect()),
            held: &a[1],
            unserved: a[2].as_array().cloned(),
            taken: Vec::new(),
        };
        let (mut given, mut said) = (Vec::new(), Vec::new());
        let mut say = |l: String| said.push(l);
        let back = return_unstood(
            &mut room,
            a[3].as_array().unwrap(),
            |it| given.push(it["id"].clone()),
            if a[4] == true { Some(&mut say) } else { None },
        );
        let back: Vec<Value> = back.iter().map(|b| b["id"].clone()).collect();
        json!({ "back": back, "taken": room.taken, "given": given, "said": said })
    });
}
