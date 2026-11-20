//! src/scenes/gate/gateLanes.js groundIn against the JS, over the fixture's stand-in registry and scanner:
//! conformance/fixtures/rulese/scenes_ground_in.json.

mod common;

use std::cell::Cell;

use dfo_events::gate::site::TheatrePlace;
use dfo_rulese::scenes::ground_in::{Square, SquareGround, SquareHost};
use serde_json::{json, Value};

const PROBE: fn() -> Vec<(i64, i64)> = || {
    let mut v = Vec::new();
    for y in (-2..14).step_by(3) {
        for x in (-2..14).step_by(3) {
            v.push((x, y));
        }
    }
    v
};

struct Host {
    gen: f64,
    land: f64,
    country: bool,
    units: Cell<usize>,
}
struct Scanner {
    towns: Vec<TheatrePlace>,
    sq: Square,
    done: usize,
}
impl SquareHost for Host {
    type Scan = Value;
    type Scanner = Scanner;
    fn generation(&self) -> f64 {
        self.gen
    }
    fn land(&self) -> f64 {
        self.land
    }
    fn country(&self) -> bool {
        self.country
    }
    fn place_at(&self, x: i64, y: i64) -> Option<TheatrePlace> {
        ((x * 7 + y * 13).rem_euclid(11) == 0).then(|| TheatrePlace {
            name: format!("t{x}_{y}"),
            px: if (x + y).rem_euclid(3) == 0 { x + 1 } else { x },
            py: y,
            area: 0,
            kind: 0.0,
        })
    }
    fn in_bay(&self, x: i64, y: i64) -> bool {
        x < 0 && y < 0
    }
    fn theatre_at(&self, x: i64, y: i64) -> i64 {
        ((x >> 2) + (y >> 2)).rem_euclid(12)
    }
    fn open(&self, t: i64) -> bool {
        t != 5
    }
    fn town_max_px(&self) -> i64 {
        3
    }
    fn scanner(&self, towns: Vec<TheatrePlace>, sq: Square) -> Scanner {
        Scanner { towns, sq, done: 0 }
    }
    fn step(&self, s: &mut Scanner, more: &mut dyn FnMut() -> bool) -> Option<Value> {
        let cost = s.towns.len() % 3 + 1;
        loop {
            s.done += 1;
            self.units.set(self.units.get() + 1);
            if s.done >= cost {
                let inside: Vec<bool> =
                    PROBE().iter().map(|&(x, y)| SquareGround::<Host>::inside(self, s.sq, x, y)).collect();
                let towns: Vec<&str> = s.towns.iter().map(|p| p.name.as_str()).collect();
                return Some(json!({"theatre": -1, "towns": towns, "inside": inside}));
            }
            if !more() {
                return None;
            }
        }
    }
}

#[test]
fn ground_in() {
    common::check("scenes_ground_in.json", 3, |name, a| {
        if name == "GATE_LANES" {
            return json!(dfo_events::gate::law::GATE_LANES);
        }
        let idle = a[0].as_bool().unwrap();
        let mut h = Host { gen: 1.0, land: 0.0, country: false, units: Cell::new(0) };
        let mut g: SquareGround<Host> = SquareGround::new(idle);
        let mut outs = Vec::new();
        for op in a[1].as_array().unwrap() {
            let f = |i: usize| common::f(&op[i]);
            h.units.set(0);
            let r = match op[0].as_str().unwrap() {
                "env" => {
                    h.gen = f(1);
                    h.land = f(2);
                    h.country = op[3].as_bool().unwrap();
                    outs.push(Value::Null);
                    continue;
                }
                "groundIn" => g.ground_in(&h, Square { x0: f(1) as i64, y0: f(2) as i64, side: f(3) as i64 }),
                "idle" => {
                    let mut budget = f(1);
                    if g.warming {
                        g.warm_slice(&h, &mut || {
                            budget -= 1.0;
                            budget + 1.0 > 2.0
                        });
                    }
                    None
                }
                o => panic!("unknown op {o}"),
            };
            outs.push(json!([r, h.units.get(), usize::from(g.warming)]));
        }
        Value::Array(outs)
    });
}
