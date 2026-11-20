//! The Elite hall's rooms against the JS (`conformance/loot/hall-room.mjs`): draws, builds, turns, boxes and hero records.

mod common;

use common::{check, f};
use dfo_loot::left::eg_hall::room::{eg_room_build, eg_room_draw, eg_room_hero, eg_room_turned, eg_turn_for, Room};
use dfo_loot::shared::seeded_rolls;
use serde_json::{json, Value};

const KINDS: [&str; 10] =
    ["stair", "tower", "gallery", "cloister", "broken", "undercroft", "crossing", "corridor", "switchback", "scarp"];

fn kind(s: &str) -> &'static str {
    KINDS.iter().copied().find(|k| *k == s).unwrap_or("")
}

fn way(r: &Room) -> Value {
    json!({
        "nodes": r.nodes,
        "links": r.links.iter().map(|l| {
            let mut o = json!({ "a": l.a, "b": l.b, "kind": l.kind, "road": l.road, "one": l.one });
            if let Some(c) = l.climb { o["climb"] = json!(c); }
            o
        }).collect::<Vec<_>>(),
        "climbs": r.climbs.iter().map(|c| json!({ "x0": c.x0, "z0": c.z0, "x1": c.x1, "z1": c.z1, "y0": c.y0, "y1": c.y1,
            "ledges": c.ledges, "face": c.face, "d": c.d, "road": c.road })).collect::<Vec<_>>(),
        "wells": r.wells.iter().map(|w| json!({ "poly": w.poly, "y0": w.y0, "y1": w.y1 })).collect::<Vec<_>>(),
        "walls": r.walls.len(),
        "socks": r.sockets.iter().map(|q| json!([q.n, q.ni, q.yaw])).collect::<Vec<_>>(),
    })
}

#[test]
fn hall_room_matches_js() {
    check("hall-room.json", 2000, |name, a| match name {
        "egRoomDraw" => {
            let mut base = seeded_rolls(a[0].as_str().unwrap_or(""));
            let mut n = 0u32;
            let mut r = || {
                n += 1;
                base()
            };
            let p = eg_room_draw(kind(a[1].as_str().unwrap_or("")), &mut r);
            json!({ "p": p, "n": n })
        }
        _ => {
            let k = kind(a[0].as_str().unwrap_or(""));
            let p: Vec<f64> = a[1].as_array().map(|v| v.iter().map(f).collect()).unwrap_or_default();
            let (i, o) = (f(&a[2]) as usize, f(&a[3]) as usize);
            let r1 = eg_room_build(k, &p, &[i, o], f(&a[4]), a[5].as_str().unwrap_or(""));
            let t = eg_turn_for(r1.sockets[i].yaw, f(&a[6]));
            let r = eg_room_turned(&r1, i, t);
            let mut v = way(&r);
            v["hero"] = eg_room_hero(&r, o, &[], &format!("room:{k}"));
            v
        }
    });
}
