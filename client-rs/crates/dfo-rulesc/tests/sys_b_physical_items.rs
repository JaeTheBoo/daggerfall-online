//! Physical Items' law against the JS: conformance/fixtures/rulesc/b_physical_items.json.

mod common;

use common::{f, num};
use dfo_rulesc::js::jsmath;
use dfo_rulesc::systems::physical_items as p;
use serde_json::{json, Value};

fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let x = list.get(i).copied().unwrap_or(f64::NAN);
        i += 1;
        x
    }
}

fn settings_map(i: i64) -> Value {
    let all = [
        json!({}),
        json!({ "Enemy Loot.Impulse Strength": 150, "Enemy Categories.Gold": false, "Enemy Categories.Books": true,
            "Item Sizes.Weapons": 3, "Item Sizes.Armor": 0.5, "Item Sizes.Gold": 0, "Weapon Sizes.Longsword": 1.2,
            "Weapon Sizes.Dagger": 0, "Armor Sizes.Pauldrons": 0.05, "Armor Sizes.Helm": "x",
            "Enemy Loot.Physical Enemy Drops": false }),
        json!({ "Enemy Loot.Impulse Strength": 900, "Item Sizes.Other Items": 0.7, "Item Sizes.Potions": "#nan",
            "Weapon Sizes.Arrow": 2 }),
        json!({ "Enemy Loot.Impulse Strength": -5, "Enemy Categories.Weapons": false, "Enemy Loot.Physical Enemy Drops": 0 }),
        json!({ "Enemy Loot.Impulse Strength": "#nan" }),
    ];
    all[i as usize].clone()
}

fn settings(i: i64) -> Option<p::PiSettings> {
    if i < 0 {
        return None;
    }
    let m = settings_map(i);
    // A NaN setting reads as a number that is NaN; JSON cannot hold one, so it is tagged here.
    Some(p::read_settings(&|k| match m.get(k) {
        Some(Value::String(s)) if s == "#nan" => Value::Null,
        Some(v) => v.clone(),
        None => Value::Null,
    }))
}

fn pairs(l: &[(String, f64)]) -> Value {
    Value::Array(l.iter().map(|(k, v)| json!([k, num(*v)])).collect())
}

fn ground(x: f64, _y: f64, z: f64) -> Option<f64> {
    if x.abs() > 6.0 {
        None
    } else {
        Some(jsmath::floor(z) * 0.1 + if x > 3.0 { 0.5 } else { 0.0 })
    }
}

fn wall(o: [f64; 3], dir: [f64; 3], len: f64) -> Option<f64> {
    if dir[1] == 1.0 {
        return (o[1] < 3.0 && o[1] + len >= 3.0).then(|| 3.0 - o[1]);
    }
    (dir[0] > 0.0 && o[0] < 2.0 && o[0] + dir[0] * len >= 2.0).then(|| (2.0 - o[0]) / dir[0])
}

fn ray(with_normal: bool) -> impl FnMut([f64; 3], [f64; 3], f64) -> Option<p::RayHit> {
    move |o, dir, len| {
        let mut hits = Vec::new();
        if dir[0] > 0.0 && o[0] < 1.0 && o[0] + dir[0] * len >= 1.0 {
            hits.push(p::RayHit { dist: (1.0 - o[0]) / dir[0], normal: with_normal.then_some([-1.0, 0.0, 0.0]) });
        }
        if dir[2] < 0.0 && o[2] > -1.0 && o[2] + dir[2] * len <= -1.0 {
            hits.push(p::RayHit { dist: (-1.0 - o[2]) / dir[2], normal: with_normal.then_some([0.0, 0.0, 1.0]) });
        }
        if dir[1] > 0.0 && o[1] < 5.0 && o[1] + dir[1] * len >= 5.0 {
            hits.push(p::RayHit { dist: (5.0 - o[1]) / dir[1], normal: Some([0.0, 1.0, 0.0]) });
        }
        hits.sort_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap());
        hits.first().copied()
    }
}

fn body_out(b: &p::Body) -> Value {
    json!([nums(&b.pos), nums(&b.vel), b.settled, num(b.quiet_for), num(b.t), num(b.acc), b.grounded, b.near_ground])
}

#[test]
fn physical_items() {
    common::check("b_physical_items.json", 400, |name, a| {
        let item = || Some(&a[0]);
        match name {
            "itemCategory" => json!(p::item_category(item())),
            "defaultWorldHeight" => num(p::default_world_height(item())),
            "readSettings" => {
                let s = settings(a[0].as_i64().unwrap()).unwrap();
                json!({ "enemyDrops": s.enemy_drops, "impulse": num(s.impulse), "disabled": s.disabled,
                    "heights": pairs(&s.heights), "overrides": pairs(&s.overrides) })
            }
            "worldHeight" => num(p::world_height(item(), settings(a[1].as_i64().unwrap()).as_ref())),
            "showsOnCorpse" => json!(p::shows_on_corpse(item(), settings(a[1].as_i64().unwrap()).as_ref())),
            "itemLook" => json!(p::item_look(item())),
            "artworkSize" => {
                let (w, h) = p::artwork_size(f(&a[0]), f(&a[1]), f(&a[2]));
                json!({ "w": num(w), "h": num(h) })
            }
            "colliderDepth" => num(p::collider_depth(f(&a[0]), f(&a[1]))),
            "scatterOffset" => nums(&p::scatter_offset(&mut roller(&a[0]))),
            "proxyLaunch" => {
                nums(&p::proxy_launch(v3(&a[1]), a[2].as_bool().unwrap(), f(&a[3]), &mut roller(&a[0])))
            }
            "dropRadius" => num(p::drop_radius(f(&a[0]))),
            "nearestFloor" => {
                let hits: Vec<(f64, f64)> =
                    a[0].as_array().unwrap().iter().map(|h| (f(&h[0]), f(&h[1]))).collect();
                p::nearest_floor(&hits, f(&a[1])).map_or(Value::Null, num)
            }
            "spiralPoint" => nums(&p::spiral_point(v3(&a[0]), f(&a[1]))),
            "spiralDrop" => {
                let placed: Vec<([f64; 3], f64)> =
                    a[0].as_array().unwrap().iter().map(|d| (v3(&d[0]), f(&d[1]))).collect();
                let mut next = 0.0;
                let mut floor_at = |q: [f64; 3]| (q[0].abs() <= 2.5).then(|| jsmath::floor(q[2]) * 0.1);
                let mut clear = |_: [f64; 3], at: [f64; 3]| !(at[0] < -1.0 && at[2] > 0.0);
                let mut out = Vec::new();
                for _ in 0..6 {
                    let at = p::spiral_drop([9.0; 3], [0.0; 3], f(&a[1]), &mut next, &placed, &mut floor_at, &mut clear);
                    out.push(nums(&at));
                    out.push(num(next));
                }
                Value::Array(out)
            }
            "flyBody" => {
                let mut b = p::Body::new(v3(&a[0]), v3(&a[1]), [0.15, 0.2], 0.3);
                let with_wall = a[2].as_bool().unwrap();
                let mut out = Vec::new();
                for dt in [
                    0.016, 0.05, 0.3, 0.016, 0.1, 0.25, 0.25, 0.25, 0.25, 0.25, 0.25, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
                    1.0, 1.0, 1.0, 1.0, 1.0,
                ] {
                    let mut g = ground;
                    let mut w = wall;
                    let r = b.fly(dt, &mut g, if with_wall { Some(&mut w) } else { None });
                    out.push(json!(r.word()));
                    out.push(body_out(&b));
                }
                Value::Array(out)
            }
            "shoulder" => {
                let mut bodies: Vec<p::Body> = a[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| {
                        let mut b = p::Body::new(v3(&c[0]), v3(&c[1]), [0.2, 0.2], 0.4);
                        b.near_ground = true;
                        b
                    })
                    .collect();
                bodies[5].settled = true;
                p::shoulder(&mut bodies, f(&a[1]));
                Value::Array(bodies.iter().map(|b| nums(&b.vel)).collect())
            }
            "constrainMove" => {
                let (from, to) = (v3(&a[0]), v3(&a[1]));
                let out = match a[2].as_i64().unwrap() {
                    0 => p::constrain_move(from, to, 0.2, 0.4, None),
                    m => p::constrain_move(from, to, 0.2, 0.4, Some(&mut ray(m == 1))),
                };
                nums(&out)
            }
            "rimStrength" => p::rim_strength(a[0].as_str().unwrap()).map_or(Value::Null, num),
            "diedRecently" => json!(p::died_recently(a[0].as_f64(), f(&a[1]))),
            _ => panic!("unknown case {name}"),
        }
    });
}
