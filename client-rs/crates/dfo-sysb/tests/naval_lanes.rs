//! The shot field's box tests, the fishing boats and the packet lanes against the JS:
//! conformance/fixtures/sysb/naval_lanes.json.

mod common;

use common::{check, f, num};
use dfo_sea::ballistics::OrientedBox;
use dfo_sysb::naval::fishing_boats::*;
use dfo_sysb::naval::naval_shots::*;
use dfo_sysb::naval::sea_lanes::*;
use serde_json::{json, Value};

fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn v2(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}

fn boxes() -> [OrientedBox; 2] {
    [
        OrientedBox { c: [0.0; 3], ax: [1.0, 0.0, 0.0], ay: [0.0, 1.0, 0.0], az: [0.0, 0.0, 1.0], h: [2.0, 1.0, 5.0] },
        OrientedBox {
            c: [10.0, 2.0, -4.0],
            ax: [0.6, 0.0, 0.8],
            ay: [0.0, 1.0, 0.0],
            az: [-0.8, 0.0, 0.6],
            h: [3.0, 2.0, 9.0],
        },
    ]
}

fn water(x: f64, z: f64, _hull: i64) -> bool {
    ((x / 7.0).floor() + (z / 5.0).floor()) % 9.0 != 0.0 && x < 400.0
}

fn berth(pos: [f64; 2], yaw: f64, normal: [f64; 2], approach: [f64; 2]) -> FishBerth {
    FishBerth { pos, yaw, normal, approach }
}

fn harbours() -> Vec<FishHarbour> {
    vec![
        FishHarbour {
            mouth: Some([0.0, 0.0]),
            hull: Some(4),
            berths: vec![
                berth([-60.0, -40.0], 0.2, [0.0, 1.0], [-60.0, -10.0]),
                berth([-20.0, -60.0], 1.4, [0.3, 0.95], [-20.0, -20.0]),
            ],
        },
        FishHarbour {
            mouth: Some([100.0, 100.0]),
            hull: None,
            berths: vec![berth([100.0, 100.5], -2.0, [-1.0, 0.0], [130.0, 100.0])],
        },
        FishHarbour {
            mouth: Some([5000.0, -9000.0]),
            hull: Some(2),
            berths: vec![berth([4950.0, -9100.0], 3.0, [0.0, 1.0], [4950.0, -9050.0])],
        },
    ]
}

fn open(x: i64, y: i64) -> bool {
    (x * 7 + y * 3) % 5 == 0 || x > 2000
}

fn ports() -> Vec<LanePort> {
    let p = |id: f64, name: &str, px, py, region: Option<f64>| LanePort {
        id,
        name: name.into(),
        px,
        py,
        region,
        reach: None,
        neighbours: None,
        road: None,
    };
    let mut e = p(21.0, "E", 3020, 1210, Some(60.0));
    e.reach = Some(50.0);
    e.neighbours = Some(3);
    vec![
        p(7.0, "A", 10, 10, Some(17.0)),
        p(3.0, "B", 30, 22, None),
        p(12.0, "C", 14, 40, Some(5.0)),
        p(20.0, "D", 3000, 1200, Some(60.0)),
        e,
        p(22.0, "F", 3300, 1500, None),
        p(4.0, "G", 90, 90, None),
    ]
}

fn road(r: Option<(i64, i64)>) -> Value {
    r.map_or(Value::Null, |(x, y)| json!({ "x": x, "y": y }))
}

fn ways() -> [LaneWay; 3] {
    [
        LaneWay { pts: vec![[0.0, 0.0], [32768.0, 0.0], [32768.0, 65536.0]], len: 2457.6 },
        LaneWay { pts: vec![[5.0, 5.0]], len: 0.0 },
        LaneWay { pts: vec![[1e8, 3e7], [1e8 + 4e5, 3e7 - 2e5]], len: 11000.0 },
    ]
}

fn legs() -> [Vec<[f64; 2]>; 5] {
    [
        vec![],
        vec![[1.0, 2.0]],
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
        vec![[0.0, 0.0], [0.0, 0.0], [5.0, 5.0]],
        vec![[3000.0, 1200.0], [3010.0, 1190.0], [3050.0, 1250.0]],
    ]
}

#[test]
fn naval_lanes_matches_js() {
    let bx = boxes();
    let hb = harbours();
    let grid = FishGrid { clear: &|_a, b| b[0] + b[1] > -400.0, path: &|_a, b| b[1] > -300.0 };
    let keys = ["", "Daggerfall", "207,213", "Sentinel", "3001,1200"];
    let ports = ports();
    let lanes = lane_network(&ports, &open, 30.0, false, 400.0);
    let lane = |key: &str| lanes.iter().find(|l| l.key == key).unwrap();
    let id_of = |l: &Lane, b: bool| json!(if b { l.b.id } else { l.a.id });
    check("naval_lanes.json", 800, |name, a| match name {
        "boxGap" => num(box_gap(&bx[f(&a[0]) as usize], p3(&a[1]))),
        "insideGrown" => json!(inside_grown(&bx[f(&a[0]) as usize], p3(&a[1]), f(&a[2]))),
        "segmentNearBox" => {
            let (u, gap, p) = segment_near_box(p3(&a[1]), p3(&a[2]), &bx[f(&a[0]) as usize], f(&a[3]));
            json!([num(u), num(gap), p.map(num).to_vec()])
        }
        "fishersOf" => json!(fishers_of(a[0].as_str().unwrap(), f(&a[1]))
            .into_iter()
            .map(|x| json!({ "i": x.i, "seed": x.seed, "classId": x.class_id }))
            .collect::<Vec<_>>()),
        "fisherCatch" => json!({ "count": num(fisher_catch(a[0].as_str().unwrap(), f(&a[1]))) }),
        "fisherPlace" => fisher_place(f(&a[0]), &keys, &[0.0, 1.0, 100.0])
            .map_or(Value::Null, |(key, i, c, day)| json!({ "key": key, "i": i, "classId": c, "day": num(day) })),
        "harbourOutwardOf" => v2(harbour_outward_of(&hb[f(&a[0]) as usize]).unwrap()),
        "berthSpan" => {
            let h = &hb[f(&a[0]) as usize];
            let n = harbour_outward_of(h).unwrap();
            let (lo, hi, depth) = berth_span(h, n, [n[1], -n[0]], f(&a[1]));
            json!({ "lo": num(lo), "hi": num(hi), "depth": num(depth) })
        }
        "clearOfBerths" => json!(clear_of_berths([f(&a[1][0]), f(&a[1][1])], &hb[f(&a[0]) as usize], 30.0)),
        "fishingWaters" => {
            let empty = FishHarbour { mouth: Some([0.0, 0.0]), berths: vec![], hull: None };
            let w = if f(&a[0]) < 0.0 {
                fishing_waters(&empty, 0, 1.0, 0, &water, &grid)
            } else {
                fishing_waters(&hb[f(&a[0]) as usize], f(&a[1]) as usize, f(&a[2]), f(&a[3]) as i64, &water, &grid)
            };
            w.map_or(Value::Null, |w| json!({ "anchor": v2(w.anchor), "yaw": num(w.yaw), "ground": v2(w.ground) }))
        }
        "fishingErrand" => {
            let h = &hb[f(&a[0]) as usize];
            let w = fishing_waters(h, f(&a[1]) as usize, f(&a[2]), f(&a[3]) as i64, &water, &grid).unwrap();
            let (kind, pos, yaw) = fishing_errand(&w, a[4].as_bool().unwrap());
            json!([kind, v2(pos), num(yaw)])
        }
        "roadsteadOf" => {
            let (px, py) = (f(&a[0]) as i64, f(&a[1]) as i64);
            if px == 5 {
                road(roadstead_of(px, py, &|_, _| false, false))
            } else {
                road(roadstead_of(px, py, &open, a[2].as_bool().unwrap()))
            }
        }
        "laneNetwork" => {
            let max_px = a.first().map_or(LANE_MAX_PX, f);
            let roomy = a.get(1).is_some_and(|v| v.as_bool().unwrap());
            let far = a.get(2).map_or(0.0, f);
            json!(lane_network(&ports, &open, max_px, roomy, far)
                .into_iter()
                .map(|l| json!([l.key, l.a.id, l.b.id, road(l.a.road), road(l.b.road)]))
                .collect::<Vec<_>>())
        }
        "packetOf" => {
            let p = packet_of(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
            json!([p.seed, p.cls.map(|c| c.id), num(p.speed), num(p.phase)])
        }
        "packetAt" => {
            let l = lane(a[0].as_str().unwrap());
            let p = packet_at(l, &ways()[f(&a[1]) as usize], f(&a[2]), f(&a[3]), f(&a[4])).unwrap();
            let (from, to, port) = if p.sailing {
                (id_of(l, !p.outward), id_of(l, p.outward), Value::Null)
            } else {
                let at_b = p.port_is_b.unwrap();
                (id_of(l, !at_b), id_of(l, !at_b), id_of(l, at_b))
            };
            json!([
                p.id,
                num(p.k),
                num(p.voyage),
                p.seeds,
                p.packet.cls.map(|c| c.id),
                num(p.region),
                if p.sailing { "sail" } else { "dwell" },
                from,
                to,
                port,
                v2(p.at),
                v2(p.dir),
                p.until.map_or(Value::Null, num)
            ])
        }
        "packetsAt" => {
            let l = lane(a[0].as_str().unwrap());
            num(packets_count(l.a.id, l.b.id, ways()[f(&a[1]) as usize].len))
        }
        "pursue" => {
            let leg = &legs()[f(&a[0]) as usize];
            pursue(leg, f(&a[1]), f(&a[2]), f(&a[3]))
                .map_or(Value::Null, |(x, z, left)| json!({ "x": num(x), "z": num(z), "left": num(left) }))
        }
        _ => panic!("unknown case {name}"),
    });
}
