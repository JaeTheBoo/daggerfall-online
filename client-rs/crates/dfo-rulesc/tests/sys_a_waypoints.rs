//! src/systems/map/mapWaypoints.js against the JS: conformance/fixtures/rulesc/a_waypoints.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::map::waypoints::{self as w, Waypoints, WireWord};
use serde_json::{json, Value};

fn word(d: Option<WireWord>) -> Value {
    match d {
        None => Value::Null,
        Some(WireWord::Add { id, mx, my, color, name }) => {
            json!({ "op": "add", "id": id, "mx": num(mx), "my": num(my), "color": color, "name": name })
        }
        Some(WireWord::Ren { id, name }) => json!({ "op": "ren", "id": id, "name": name }),
        Some(WireWord::Col { id, color }) => json!({ "op": "col", "id": id, "color": color }),
        Some(WireWord::Del { id }) => json!({ "op": "del", "id": id }),
    }
}

fn scenario(a: &[Value], want: &Value) -> Value {
    let s0 = a[0].as_str();
    let show0 = a[1].as_str();
    let mut wp = Waypoints::read(s0, show0);
    let (mut stored, mut shown) = (s0.map(String::from), show0.map(String::from));
    let mut sender_on = false;
    let mut clock = 1000.0;
    let mut last_new: Option<String> = None;
    let mut out = Vec::new();
    for (k, step) in a[2].as_array().unwrap().iter().enumerate() {
        clock += 7.0;
        let mut sent: Vec<Value> = Vec::new();
        let mut send = |ch: &str, text: &str| {
            sent.push(json!([ch, text]));
            ch == "party"
        };
        let say: w::Say = if sender_on { Some(&mut send) } else { None };
        let op = step[0].as_str().unwrap();
        let arg = step.get(1).cloned().unwrap_or(Value::Null);
        let got = match op {
            "shown" => {
                let ids = |v: Vec<&w::Waypoint>| v.into_iter().map(|w| w.id.clone()).collect::<Vec<_>>();
                json!([
                    ids(wp.shown()),
                    ids(wp.list.iter().collect()),
                    wp.follow,
                    { "personal": wp.show[0], "party": wp.show[1], "guild": wp.show[2] },
                    wp.next_name()
                ])
            }
            "add" => {
                let id = want[k][0]["waypoint"]["id"].as_str().unwrap_or("").to_string();
                let r = wp.add(
                    arg.get("kind").and_then(Value::as_str),
                    f(&arg["mx"]),
                    f(&arg["my"]),
                    arg.get("name"),
                    arg.get("color"),
                    arg.get("by").and_then(Value::as_str).unwrap_or(""),
                    id,
                    clock,
                    say,
                );
                match r {
                    None => Value::Null,
                    Some((x, shared)) => {
                        last_new = Some(x.id.clone());
                        json!({ "waypoint": x.to_json(), "shared": shared })
                    }
                }
            }
            "sender" => {
                sender_on = arg.as_bool().unwrap();
                json!(sender_on)
            }
            "rename" => json!(wp.rename(last_new.as_deref().unwrap_or(""), &step[2], say)),
            "recolor" => json!(wp.recolor(last_new.as_deref().unwrap_or(""), &step[2], say)),
            "follow" => {
                let id = arg.as_str().unwrap();
                let r = wp.set_followed(id, step[2].as_bool().unwrap());
                json!([r, wp.is_followed(id)])
            }
            "toggle" => json!(wp.toggle_kind(arg.as_str().unwrap())),
            "receive" => json!(wp.receive(&arg, clock)),
            "share" => {
                let id = if arg == "NEW" { last_new.clone().unwrap_or_default() } else { arg.as_str().unwrap().into() };
                json!(wp.share(&id, say))
            }
            "sync" => {
                let side = |k: &str| arg.get(k).map(|v| v.as_str());
                json!(wp.sync_groups(side("party"), side("guild")))
            }
            "remove" => json!(wp.remove(last_new.as_deref().unwrap_or(""), false, say)),
            _ => panic!("{op}"),
        };
        if let Some(why) = wp.changed.take() {
            if why == "show" {
                shown = Some(wp.show_word());
            } else {
                stored = Some(wp.state_word());
            }
        }
        out.push(json!([got, stored, shown, sent, clock]));
    }
    Value::Array(out)
}

#[test]
fn waypoints() {
    let all = common::cases("a_waypoints.json");
    common::check("a_waypoints.json", 25, |name, a| match name {
        "cleanWaypointName" => json!(w::clean_waypoint_name(a[0].as_str().unwrap_or(""), "Fb")),
        "decodeWaypointLine" => {
            let t = a[0].as_str().unwrap();
            json!([word(w::decode_waypoint_line(t)), w::is_waypoint_line(t)])
        }
        "consts" => {
            let colors: Vec<Value> =
                w::WAYPOINT_COLORS.iter().map(|(id, css, n)| json!({ "id": id, "css": css, "name": n })).collect();
            let (mx, my) = w::native_to_map_point(32768.0 * 3.0, 32768.0 * 495.0);
            let (x, z) = w::map_point_to_native(1400.5, 700.25);
            let text: Vec<&str> = ["title", "personal", "party", "guild", "follow", "following", "none"]
                .iter()
                .map(|k| w::waypoint_text(k).unwrap())
                .collect();
            json!([
                w::WAYPOINT_KINDS,
                w::WAYPOINT_STORE_KEY,
                w::WAYPOINT_SHOW_KEY,
                colors,
                { "personal": w::waypoint_kind_color("personal"), "party": w::waypoint_kind_color("party"),
                  "guild": w::waypoint_kind_color("guild") },
                w::WAYPOINT_NAME_MAX,
                w::WAYPOINT_MAX_PER_KIND,
                w::WP_WIRE_PREFIX,
                text,
                w::default_name(3.0),
                w::waypoint_tip("Party", true),
                { "personal": w::kind_word("personal"), "party": w::kind_word("party"), "guild": w::kind_word("guild") },
                w::waypoint_css("teal"),
                w::waypoint_css("zzz"),
                { "mx": num(mx), "my": num(my) },
                { "x": num(x), "z": num(z) },
                w::encode_waypoint_line(&["a", "b"])
            ])
        }
        "scenario" => {
            let want = all.iter().find(|c| c[0] == "scenario" && c[1].as_array().unwrap() == a).unwrap()[2].clone();
            scenario(a, &want)
        }
        "cap" => {
            let mut wp = Waypoints::read(None, None);
            for i in 0..66 {
                wp.add(Some("personal"), f64::from(i), 1.0, None, None, "", format!("id{i}"), 0.0, None);
            }
            json!([wp.list.len(), wp.list[0].name, wp.list[63].name, wp.next_name()])
        }
        _ => panic!("unknown case {name}"),
    });
}
