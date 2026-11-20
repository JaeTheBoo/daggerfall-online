//! src/net/sailingCabinLink.js against the JS: conformance/fixtures/rulese/files_sailing_cabin.json, the lane's ticks.

mod common;

use dfo_rulese::files::sailing_cabin_link::{CabinLane, LaneDo, Link, Main};
use serde_json::{json, Value};

fn ticks(a: &[Value]) -> Value {
    let cabin = &a[1];
    let origin = [common::f(&cabin["origin"][0]), common::f(&cabin["origin"][1]), common::f(&cabin["origin"][2])];
    let yaw = common::f(&cabin["yaw"]);
    let mut lane: CabinLane<u8> = CabinLane::default();
    let mut out = Vec::new();
    let none = |_: &str| false;
    let in_23 = |k: &str| k == "world:2,3";
    // the lane's session's own room, as the fake session keeps it: a join sets it, a reconnect resets it
    let mut room_now: Option<String> = None;
    for t in a[0].as_array().unwrap() {
        if t.get(8) == Some(&json!(true)) {
            room_now = None;
        }
        let (id, room, ids, terminal): (u8, &str, &str, bool) = match t[0].as_str().unwrap() {
            "A" => (1, "interior:x", "p1", false),
            "B" => (2, "interior:y", "p2", false),
            "inroom" => (3, "interior:x", "p1", false),
            _ => (4, "interior:y", "p2", true),
        };
        let main = Main { id, room: Some(room), in_room: if id == 3 { &in_23 } else { &none }, terminal };
        let cab = (t[1] == json!(1)).then_some((origin, yaw));
        let pixel = t[2].as_object().map(|p| (common::f(&p["x"]), common::f(&p["y"])));
        let link = Link {
            open: t[7] == "open",
            others_here: common::f(&t[4]),
            welcomes: common::f(&t[5]),
            room: room_now.clone(),
        };
        let ok = t[6] == json!(true);
        let did = lane.tick(Some(&main), cab, pixel, common::f(&t[3]), link, &mut |_| ok);
        for d in &did {
            match d {
                LaneDo::New => room_now = None,
                LaneDo::Join(r, _) => room_now = Some(r.clone()),
                _ => {}
            }
        }
        out.push(Value::Array(
            did.into_iter()
                .map(|d| match d {
                    LaneDo::New => json!(["new", ids]),
                    LaneDo::Join(r, p) => json!(["join", r, p]),
                    LaneDo::Pose(p) => json!(["pose", p]),
                    LaneDo::Foes(r) => json!(["foes", r, 7]),
                    LaneDo::Leave => json!(["leave"]),
                })
                .collect(),
        ));
    }
    Value::Array(out)
}

#[test]
fn sailing_cabin() {
    common::check("files_sailing_cabin.json", 1, |n, a| match n {
        "ticks" => ticks(a),
        _ => Value::String(format!("unported {n}")),
    });
}
