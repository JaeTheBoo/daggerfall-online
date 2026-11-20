//! src/systems/serviceActs.js: the standing, the coven's draw, the summoner's way, the tavern seat and the rooms held, against
//! the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::service_acts::{coven_draw, faction_standing, live_rooms, summon_way, tavern_seat};
use dfo_sysa::daedra_summoning::CovenRoll;
use netkit::{f, st};
use serde_json::{json, Value};

#[test]
fn service_acts() {
    common::check("sys_service_acts.json", 100, |name, args| match name {
        "factionStanding" => {
            let (rep, flags) = faction_standing(&args[0], f(args, 1));
            json!([common::num(rep), common::num(flags)])
        }
        "covenDraw" => {
            let s =
                coven_draw(Some(&args[0]), f(args, 1), CovenRoll { day: args[2].as_f64(), index: args[3].as_f64() });
            json!([s.day, s.index])
        }
        "summonWay" => json!(summon_way(f(args, 0), Some(&args[1]).filter(|p| !p.is_null()))),
        "tavernSeat" => match tavern_seat(st(args, 0)) {
            Some((m, k)) => json!({ "mapId": m, "buildingKey": k }),
            None => Value::Null,
        },
        "liveRooms" => json!(live_rooms(&args[0], f(args, 1), f(args, 2))),
        _ => panic!("unknown case {name}"),
    });
}
