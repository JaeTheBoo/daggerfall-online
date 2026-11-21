//! Holds src/follow.rs to the JS: each case in conformance/fixtures/travel/follow.json is a createTravelOptions run
//! over stub deps (conformance/travel_follow.fixture.mjs), every step's state and host calls written down.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_travel::autopilot::Rect;
use dfo_travel::follow::{Arrival, Follow, FollowEvent, FollowHost, FollowWalk, LocationTile};
use dfo_travel::options::TileRect;

struct Host<'a> {
    cells: &'a [Value],
    no_net: bool,
    junction_map: bool,
    at: &'a Value,
}

impl Host<'_> {
    fn cell(&self, x: f64, y: f64) -> Option<&Value> {
        self.cells.iter().find(|c| f(&c["x"]) == x && f(&c["y"]) == y)
    }
    fn byte(&self, x: f64, y: f64, kind: &str) -> i32 {
        if self.no_net {
            return 0;
        }
        self.cell(x, y).map_or(0, |c| f(&c[kind]) as i32)
    }
}

impl FollowHost for Host<'_> {
    fn world_pos(&self) -> (f64, f64) {
        (f(&self.at["x"]), f(&self.at["z"]))
    }
    fn map_pixel(&self) -> (f64, f64) {
        (f(&self.at["px"]), f(&self.at["py"]))
    }
    fn yaw(&self) -> f64 {
        f(&self.at["yaw"])
    }
    fn paths_data_point(&self, x: f64, y: f64) -> i32 {
        (self.byte(x, y, "roads") | self.byte(x, y, "tracks")) & 0xff
    }
    fn roads_data_point(&self, x: f64, y: f64) -> i32 {
        self.byte(x, y, "roads")
    }
    fn location_tile_rect(&self, x: f64, y: f64) -> Option<LocationTile> {
        let l = &self.cell(x, y)?["loc"];
        if l.is_null() {
            return None;
        }
        let t = &l["tileRect"];
        Some(LocationTile {
            tile_rect: TileRect { x: f(&t["x"]), y: f(&t["y"]), width: f(&t["width"]), height: f(&t["height"]) },
            is_city: l["city"].as_bool().unwrap(),
            has_custom_position: l["custom"].as_bool().unwrap(),
        })
    }
    fn has_current_location(&self) -> bool {
        self.at["inLoc"].as_bool().unwrap()
    }
    fn current_location_name(&self) -> String {
        self.at["name"].as_str().unwrap().into()
    }
    fn has_junction_map(&self) -> bool {
        self.junction_map
    }
}

fn rect(r: &Option<Rect>) -> Value {
    r.map_or(
        Value::Null,
        |r| json!({"xMin": num(r.x_min), "zMin": num(r.z_min), "xMax": num(r.x_max), "zMax": num(r.z_max)}),
    )
}

fn event(e: &FollowEvent) -> Value {
    match e {
        FollowEvent::Say(s) => json!(["say", s]),
        FollowEvent::SetDestinationName(n) => json!(["name", n]),
        FollowEvent::DrawJunctionMap { x, y, dir } => json!(["draw", num(*x), num(*y), dir]),
        FollowEvent::CloseWindow => json!(["close"]),
        FollowEvent::InitTravelUi => json!(["init"]),
        FollowEvent::Interrupt { facing: None } => json!(["interrupt", null]),
        FollowEvent::Interrupt { facing: Some((y, p)) } => json!(["interrupt", num(*y), num(*p)]),
    }
}

fn snapshot(s: &mut Follow) -> Value {
    let ap = s.autopilot.as_ref().map_or(Value::Null, |a| {
        json!({
            "px": [num(a.destination_map_pixel.0), num(a.destination_map_pixel.1)],
            "rect": rect(&Some(a.destination_world_rect)),
            "speed": num(a.speed_multiplier),
            "yaw": num(a.yaw),
            "arrival": match s.arrival { Some(Arrival::NextPath) => "next", _ => "ring" },
        })
    });
    let corners = s.corners.map_or(
        Value::Null,
        |c| json!({"ne": rect(&Some(c.ne)), "se": rect(&Some(c.se)), "sw": rect(&Some(c.sw)), "nw": rect(&Some(c.nw))}),
    );
    json!({
        "road": s.road,
        "destinationName": s.destination_name,
        "destinationCautious": s.destination_cautious,
        "lastCrossed": s.last_crossed,
        "walk": match s.walk { Some(FollowWalk::Path) => json!("path"), Some(FollowWalk::Ring) => json!("ring"), None => Value::Null },
        "junctionMapOn": s.junction_map_on,
        "lastPlayerFacing": s.last_player_facing,
        "circ": s.circumnavigate_paths_data_pt,
        "detached": s.enter_rect_detached,
        "steered": s.autopilot.is_some() && s.steered,
        "loc": rect(&s.location_rect),
        "border": rect(&s.location_border_rect),
        "corners": corners,
        "ap": ap,
        "events": std::mem::take(&mut s.events).iter().map(event).collect::<Vec<_>>(),
    })
}

#[test]
fn follow_journey() {
    check("follow.json", 200, |name, a| {
        assert_eq!(name, "follow");
        let cells = a[1].as_array().unwrap();
        let mut s = Follow::new(a[0].as_object().unwrap().clone());
        s.destination_name = a[4].as_str().map(String::from);
        let mut steps = Vec::new();
        for op in a[5].as_array().unwrap() {
            let host =
                Host { cells, no_net: a[2].as_bool().unwrap(), junction_map: a[3].as_bool().unwrap(), at: &op["host"] };
            let (px, py) = host.map_pixel();
            match op["op"].as_str().unwrap() {
                "follow" => {
                    s.follow_path(&host);
                }
                "enter" => {
                    s.set_location_rects(&host, px, py);
                    s.follow_path(&host);
                }
                "next" => s.select_next_path(&host),
                "ring" => s.circumnavigate_location(&host),
                "arrive" => s.on_arrival(&host),
                "updateJ" => s.update_junction_map(&host, px, py),
                "disableJ" => s.disable_junction_map(op["force"].as_bool().unwrap()),
                "begin" => s.begin_path_travel(&host, (f(&op["target"][0]), f(&op["target"][1]))),
                "rects" => {
                    s.set_location_rects(&host, px, py);
                }
                "steer" => {
                    if let Some(ap) = &mut s.autopilot {
                        ap.yaw = f(&op["yaw"]);
                        s.steered = true;
                    }
                }
                o => panic!("unknown op {o}"),
            }
            steps.push(snapshot(&mut s));
        }
        Value::Array(steps)
    });
}
