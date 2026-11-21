//! More of the small files' rules against the JS (conformance/dfo-rulesj/j_more.mjs): the capitals' walks carved on a
//! seeded grid, the spawn law over the fixture's stub handles, dry ground over its stub WOODS, and the caravan room's
//! scene rules.
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesj::capital_walks::{capital_walk_shut, carve_capital_walks, CAPITAL_ANCHORS};
use dfo_rulesj::caravan_scene::{
    can_restore, caravan_descriptor_at, caravan_stands_at, caravan_turn_of, parked_caravan_at,
};
use dfo_rulesj::dry_ground::DryGround;
use dfo_rulesj::spawn_ground::{SpawnGround, SpawnGroundHost};
use dfo_scene::places::CAPITALS;
use dfo_sysa::caravan_room::CaravanRoom;
use dfo_terrain::HeightSource;

fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

fn fnv(a: &[u8]) -> u32 {
    a.iter().fold(0x811c_9dc5u32, |h, v| (h ^ u32::from(*v)).wrapping_mul(0x0100_0193))
}

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

/// The fixture's stub hash: ((x * 2654435761) ^ (y * 40503) ^ (s * 97)) >>> 0, mod 100.
fn hsh(x: i64, y: i64, s: i32) -> u32 {
    ((x as i32).wrapping_mul(2_654_435_761u32 as i32) ^ (y as i32).wrapping_mul(40503) ^ s.wrapping_mul(97)) as u32
        % 100
}

struct Stub {
    roads_in: bool,
    with_place: bool,
    free: Vec<((i64, i64), bool)>,
}
impl SpawnGroundHost for Stub {
    type Place = [i64; 2];
    fn climate_index(&self, px: i64, py: i64) -> i64 {
        if hsh(px, py, 1) < 10 {
            223
        } else {
            230
        }
    }
    fn in_open_zone(&self, _: i64, _: i64) -> bool {
        false
    }
    fn plateau_dry(&self, px: i64, py: i64) -> bool {
        hsh(px, py, 2) >= 10
    }
    fn spawn_gone(&self, px: i64, py: i64) -> bool {
        hsh(px, py, 3) < 15
    }
    fn path_free(&self, px: i64, py: i64) -> Option<bool> {
        if !self.roads_in {
            return None;
        }
        self.free.iter().find(|(p, _)| *p == (px, py)).map(|(_, b)| *b)
    }
    fn place_at(&self, px: i64, py: i64) -> bool {
        self.with_place && hsh(px, py, 4) < 20
    }
    fn clone_at(&mut self, px: i64, py: i64) -> Option<[i64; 2]> {
        Some([px, py])
    }
}

/// The fixture's stub WOODS.
struct Woods;
fn byte(x: i32, y: i32, s: i32) -> u8 {
    ((x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ s) as u32 % 256) as u8
}
impl HeightSource for Woods {
    fn small_window(&self, x0: i32, y0: i32, dim: usize) -> Vec<u8> {
        let mut d = vec![0u8; dim * dim];
        for y in 0..dim as i32 {
            for x in 0..dim as i32 {
                let b = byte(x0 + x, y0 + y, 1);
                d[(x + y * dim as i32) as usize] = if (x0 + x + y0 + y) % 3 != 0 { b % 4 } else { b >> 2 };
            }
        }
        d
    }
    fn large_window(&self, x0: i32, y0: i32, dim: usize) -> Vec<u8> {
        let side = dim * 3;
        (0..side * side).map(|i| byte(x0 * 31 + i as i32, y0, 7) % 16).collect()
    }
}

fn room_of(v: &Value) -> Option<CaravanRoom> {
    let o = v.get("origin")?;
    Some(CaravanRoom { origin: [f(&o[0]), f(&o[1]), f(&o[2])], turn: f(&v["turn"]), step: [0.0; 3], yaw: 0.0 })
}

/// An `at` as JS reads it: a null element is no number.
fn at_of(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(|x| if x.is_null() { f64::NAN } else { f(x) }).collect())
}

fn quat(v: &Value) -> [f64; 4] {
    [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])]
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn j_more() {
    let mut dry = DryGround::new(Woods, 3);
    check("j_more.json", 100, |name, a| match name {
        "capitalShut" => Value::Array(
            CAPITALS.iter().zip(CAPITAL_ANCHORS).map(|(c, an)| json!([c.key, an, capital_walk_shut(c.key)])).collect(),
        ),
        "carveCapitalWalks" => {
            let (w, h) = (f(&a[0]) as usize, f(&a[1]) as usize);
            let mut r = mulberry32(f(&a[2]) as u32);
            let mut grid: Vec<u8> =
                (0..w * h).map(|_| if r() < 0.8 { 1 + (r() * 255.0).floor() as u8 } else { 0 }).collect();
            let k = opt(&a[3]).map(|k| k as usize);
            // no capital in the location: no ext height either
            let n = carve_capital_walks(&mut grid, w, h, k, opt(&a[4]), k.and(opt(&a[5])));
            json!([n, fnv(&grid)])
        }
        "spawnGround" => {
            let g = SpawnGround { online: a[0] == true, ether_sea: a[1] == true };
            let px: Vec<(i64, i64)> =
                a[4].as_array().unwrap().iter().map(|p| (f(&p[0]) as i64, f(&p[1]) as i64)).collect();
            let free =
                px.iter().zip(a[5].as_array().unwrap()).filter_map(|(p, b)| b.as_bool().map(|b| (*p, b))).collect();
            let mut h = Stub { roads_in: a[2] == true, with_place: a[3] == true, free };
            Value::Array(
                px.iter()
                    .map(|&(x, y)| {
                        json!([
                            g.spawn_at(&mut h, x, y, true),
                            g.spawn_at(&mut h, x, y, false),
                            g.ground_location_at(&mut h, x, y, None),
                            { "s": 1 },
                        ])
                    })
                    .collect(),
            )
        }
        "dryGround" => Value::Array(
            a[0].as_array()
                .unwrap()
                .iter()
                .map(|q| json!(dry.dry(f(&q[0]) as i64, f(&q[1]) as i64, f(&q[2]), f(&q[3]))))
                .collect(),
        ),
        "parkedCaravanAt" => match parked_caravan_at(&a[0]) {
            None => Value::Null,
            Some(p) => json!(p.map(|v| v.map(num))),
        },
        "caravanStandsAt" => json!(caravan_stands_at(room_of(&a[0]).as_ref(), at_of(&a[1]).as_deref())),
        "caravanTurnOf" => num(caravan_turn_of(quat(&a[0]))),
        "caravanDescriptorAt" => {
            let at = &a[0];
            let to_native = |p: [f64; 3]| [p[0] * 39.0625 + 1000.0, p[1] * 39.0625, -p[2] * 39.0625 + 2000.0];
            match caravan_descriptor_at(
                v3(&at["position"]),
                quat(&at["rotation"]),
                v3(&at["step"]),
                &at["yaw"],
                to_native,
            ) {
                None => Value::Null,
                Some(r) => json!({ "v": 2, "kind": "caravan", "origin": r.origin.map(num), "turn": num(r.turn),
                    "step": r.step.map(num), "yaw": num(r.yaw) }),
            }
        }
        "canRestore" => {
            let at = if a[3] == "#undefined" { None } else { Some(at_of(&a[3])) };
            json!(can_restore(&a[0], a[1] == true, a[2] == true, at.as_ref().map(|o| o.as_deref())))
        }
        _ => panic!("{name}"),
    });
}
