//! src/scenes/world.js `worldPublish` held to the JS: `conformance/net6/publish.mjs` ran its body over a fake session
//! (fixtures/net6/publish/steps.json); the same steps through [`WorldPublish`] over the same fake give the same
//! answers and sends.

use dfo_net::world_publish::{WorldLink, WorldPublish};
use serde_json::{json, Value};
use std::path::PathBuf;

/// The JS fixture's fake session.
struct Fake {
    host: String,
    id: String,
    status: String,
    room: String,
    welcomes: u64,
    goes: bool,
    sent: Vec<Value>,
}

impl WorldLink for Fake {
    fn is_host(&self) -> bool {
        self.host == self.id
    }
    fn is_open(&self) -> bool {
        self.status == "open"
    }
    fn room(&self) -> Option<&str> {
        Some(&self.room)
    }
    fn welcomes(&self) -> u64 {
        self.welcomes
    }
    fn host(&self) -> Option<&str> {
        Some(&self.host)
    }
    fn send_world(&mut self, data: &Value, fin: bool, _now: f64) -> bool {
        self.sent.push(json!({"data": data, "final": fin}));
        self.goes
    }
}

#[test]
fn the_rooms_memory_goes_out_as_the_js_publishes_it() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/publish/steps.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net6"))
        .expect("JSON");
    let steps = f["steps"].as_array().expect("steps");
    assert!(steps.len() >= 12);
    let mut link = Fake {
        host: "me".into(),
        id: "me".into(),
        status: "open".into(),
        room: "dungeon:m7".into(),
        welcomes: 1,
        goes: true,
        sent: Vec::new(),
    };
    let mut publisher = WorldPublish::default();
    for (i, s) in steps.iter().enumerate() {
        for (k, v) in s["set"].as_object().unwrap() {
            match k.as_str() {
                "host" => link.host = v.as_str().unwrap().into(),
                "status" => link.status = v.as_str().unwrap().into(),
                "room" => link.room = v.as_str().unwrap().into(),
                "welcomes" => link.welcomes = v.as_u64().unwrap(),
                "goes" => link.goes = v.as_bool().unwrap(),
                o => panic!("unknown set {o}"),
            }
        }
        link.sent.clear();
        let shared = Some(&s["shared"]).filter(|v| !v.is_null());
        let ok = publisher.publish(&mut link, shared, s["now"].as_f64().unwrap(), s["force"].as_bool().unwrap());
        assert_eq!(
            (ok, Value::Array(link.sent.clone())),
            (s["ok"].as_bool().unwrap(), s["sent"].clone()),
            "step {i}: {s}"
        );
    }
}
