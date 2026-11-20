//! A house's rooms against the JS: conformance/fixtures/rulesc/b_decor_rooms.json. The made houses and their ray are
//! the conformance part's, restated here.

#![allow(clippy::neg_cmp_op_on_partial_ord)]

mod common;

use common::{f, num};
use dfo_rulesc::systems::decor::rooms::{DecorRooms, Hit, Room};
use serde_json::{json, Value};

struct Flat {
    y: f64,
    x: [f64; 2],
    z: [f64; 2],
    n: f64,
}
struct Wall {
    axis: usize,
    at: f64,
    from: f64,
    to: f64,
    gap: Option<[f64; 2]>,
    y: [f64; 2],
}

fn house(h: i64) -> (Vec<Flat>, Vec<Wall>) {
    let fl = |y, x: [f64; 2], z: [f64; 2], n| Flat { y, x, z, n };
    if h == 0 {
        (
            vec![
                fl(0.0, [0.0, 10.0], [0.0, 8.0], 1.0),
                fl(3.0, [0.0, 10.0], [0.0, 8.0], -1.0),
                fl(3.2, [0.0, 4.0], [0.0, 8.0], 1.0),
                fl(6.0, [0.0, 4.0], [0.0, 8.0], -1.0),
                fl(6.2, [0.0, 10.0], [0.0, 8.0], 1.0),
                fl(0.8, [7.0, 9.0], [6.0, 8.0], 1.0),
                fl(1.0, [1.0, 2.0], [1.0, 2.0], -1.0),
                fl(2.5, [1.0, 2.0], [1.0, 2.0], 1.0),
            ],
            vec![
                Wall { axis: 0, at: 5.0, from: 0.0, to: 8.0, gap: Some([3.0, 4.0]), y: [0.0, 3.0] },
                Wall { axis: 2, at: 4.5, from: 5.0, to: 10.0, gap: None, y: [0.0, 3.0] },
            ],
        )
    } else {
        (
            vec![
                fl(0.0, [0.0, 30.0], [0.0, 30.0], 1.0),
                fl(2.5, [0.0, 30.0], [0.0, 30.0], -1.0),
                fl(0.5, [10.0, 20.0], [10.0, 20.0], 1.0),
            ],
            vec![],
        )
    }
}

fn ray(h: i64, nan_at: Option<f64>) -> impl FnMut([f64; 3], [f64; 3], f64) -> Option<Hit> {
    let (flats, walls) = house(h);
    move |o, d, max| {
        if nan_at.is_some_and(|n| (o[0] - n).abs() < 0.6) {
            return Some(Hit { dist: f64::NAN, back: false });
        }
        let mut best: Option<Hit> = None;
        if d[1] != 0.0 {
            for fl in &flats {
                let t = (fl.y - o[1]) / d[1];
                if !(t >= 0.0) || t > max {
                    continue;
                }
                if o[0] < fl.x[0] || o[0] > fl.x[1] || o[2] < fl.z[0] || o[2] > fl.z[1] {
                    continue;
                }
                if best.is_none_or(|b| t < b.dist) {
                    best = Some(Hit { dist: t, back: d[1].signum() == fl.n });
                }
            }
        } else {
            for w in &walls {
                let a = w.axis;
                let b = if a == 0 { 2 } else { 0 };
                if d[a] == 0.0 {
                    continue;
                }
                let t = (w.at - o[a]) / d[a];
                if !(t >= 0.0) || t > max {
                    continue;
                }
                let along = o[b] + d[b] * t;
                if along < w.from || along > w.to || o[1] < w.y[0] || o[1] > w.y[1] {
                    continue;
                }
                if w.gap.is_some_and(|g| along >= g[0] && along <= g[1]) {
                    continue;
                }
                if best.is_none_or(|b| t < b.dist) {
                    best = Some(Hit { dist: t, back: false });
                }
            }
        }
        best
    }
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}

fn room(r: Option<Room>) -> Value {
    r.map_or(Value::Null, |r| json!([r.id, r.name, r.cells, num(r.floor), nums(&r.eye)]))
}

#[test]
fn decor_rooms() {
    common::check("b_decor_rooms.json", 8, |_, a| {
        let h = a[0].as_i64().unwrap();
        let bx = a[1].as_array().map(|b| (v3(&b[0]), v3(&b[1])));
        let mut cast = ray(h, a[4].as_f64());
        let mut r = DecorRooms::new(bx, f(&a[2]));
        let mut trail = Vec::new();
        for b in a[3].as_array().unwrap() {
            trail.push(json!(r.step(b.as_u64().unwrap() as usize, &mut cast)));
            trail.push(num(r.progress()));
        }
        let rooms = r.rooms().map(|l| Value::Array(l.iter().map(|x| room(Some(x.clone()))).collect()));
        let mut at = Vec::new();
        for p in [
            [1.5, 0.5, 1.5],
            [8.0, 1.7, 2.0],
            [8.0, 1.7, 6.0],
            [2.0, 4.0, 4.0],
            [2.0, 9.0, 4.0],
            [-3.0, 0.0, 0.0],
            [15.0, 0.6, 15.0],
            [50.0, 0.0, 50.0],
        ] {
            at.push(room(r.room_of(p)));
        }
        at.push(Value::Null); // the JS's roomOf('x'): not a point
        let links =
            r.links().map(|l| Value::Array(l.iter().map(|k| json!([nums(&k.a), nums(&k.b), nums(&k.dir)])).collect()));
        json!({ "trail": trail, "rooms": rooms, "at": at, "links": links, "done": r.done() })
    });
}
