//! src/systems/town/townPopulation.js's pool against the JS: conformance/fixtures/rulesf/b_town_population.json.

mod common;

use dfo_rulesf::systems::town::town_population::{self as tp, Host, Nav, TownPopulation, Walker, NAV_CELL};
use serde_json::{json, Value};

struct StubNav(f64, f64);
impl Nav for StubNav {
    fn size(&self) -> (f64, f64) {
        (self.0, self.1)
    }
    fn random_spawn(&mut self, gx: f64, gy: f64, radius: f64, rand: &mut dyn FnMut() -> f64) -> Option<(f64, f64)> {
        let r = rand();
        (r >= 0.2).then_some((gx * NAV_CELL + r * radius - 40.0, gy * NAV_CELL - r * 30.0))
    }
}

#[derive(Clone, Debug)]
struct Person {
    pos: [f64; 3],
    seek: f64,
    released: u32,
    kind: f64,
}
impl Walker for Person {
    fn pos(&self) -> [f64; 3] {
        self.pos
    }
    fn seek_count(&self) -> f64 {
        self.seek
    }
    fn place(&mut self, x: f64, z: f64) {
        self.pos = [x, 0.0, z];
    }
    fn release(&mut self) {
        self.released += 1;
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [common::f(&v[0]), common::f(&v[1]), common::f(&v[2])]
}

fn pool(a: &[Value]) -> Value {
    let rolls: Vec<f64> = a[4].as_array().unwrap().iter().map(common::f).collect();
    let mut at = 0;
    let mut rand = move || {
        at += 1;
        rolls[at - 1]
    };
    let mut nav = StubNav(common::f(&a[1]), common::f(&a[2]));
    let mut make = || Person { pos: [0.0; 3], seek: 0.0, released: 0, kind: -1.0 };
    let mut randomise = |p: &mut Person, r: &mut dyn FnMut() -> f64| {
        p.kind = (r() * 32.0).floor() * 10.0 + (r() * 2.0).floor();
    };
    let suppress = std::cell::Cell::new(false);
    let sup = || suppress.get();
    let mut pop: TownPopulation<Person> = TownPopulation::new(common::f(&a[0]));
    let mut log = Vec::new();
    for s in a[3].as_array().unwrap() {
        let mut h = Host {
            nav: &mut nav,
            make_person: &mut make,
            randomise: &mut randomise,
            rand: &mut rand,
            suppress_spawns: &sup,
        };
        let mut out = Value::Null;
        let i = || s[1].as_u64().unwrap() as usize;
        match s[0].as_str().unwrap() {
            "seek" => pop.pool[i()].person.seek = common::f(&s[2]),
            "move" => pop.pool[i()].person.pos = v3(&s[2]),
            "retire" => out = json!(pop.retire(i())),
            "suppress" => suppress.set(s[1] == json!(true)),
            _ => {
                pop.step(&mut h, common::f(&s[1]), v3(&s[2]), common::f(&s[3]), s[4] == json!(true));
            }
        }
        let snap: Vec<Value> = pop
            .pool
            .iter()
            .map(|it| {
                json!([
                    it.active,
                    it.schedule_enable,
                    it.schedule_recycle,
                    it.visible,
                    it.person.pos,
                    it.person.released,
                    it.person.kind
                ])
            })
            .collect();
        log.push(json!([out, snap]));
    }
    json!([pop.max_population, log])
}

#[test]
fn town_population_matches_js() {
    common::check("b_town_population.json", 5, |name, a| match name {
        "consts" => json!([
            tp::POP_TICKS_PER_SECOND,
            tp::POP_SPAWN_RADIUS,
            tp::POP_MAX_SEEKS,
            tp::POP_SPAWN_RANGE_OUTSIDE_RECT,
            tp::GUARD_CHANCE_DENOM,
            NAV_CELL
        ]),
        "pool" => pool(a),
        _ => panic!("{name}"),
    });
}
