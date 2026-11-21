//! src/scenes/hostCombat.js's EnemySounds seam against the JS (conformance/dfo-rulesw/c_sounds.mjs).
mod common;

use common::{check, f, num};
use dfo_actors::enemy::sounds::EnemySoundSource;
use dfo_rulesw::sounds::*;
use dfo_rulesw::Play3d;
use serde_json::{json, Value};

fn pt(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([f(&a[0]), f(&a[1]), f(&a[2])])
}

fn play(p: &Play3d) -> Value {
    json!([p.clip, p.at.map(num), num(p.volume), num(p.max_distance), if p.linear { "linear" } else { "" }])
}

#[test]
fn c_sounds() {
    check("c_sounds.json", 300, |name, a| match name {
        "enemySoundOccluded" => {
            let feet = pt(&a[0]).unwrap();
            let mut asked = Vec::new();
            let hit = &a[2];
            let mut ray = |o: [f64; 3], d: [f64; 3], m: f64| {
                asked.push(json!([o.map(num), d.map(num), num(m)]));
                f(hit)
            };
            let has = !hit.is_string() || common::tagged(hit).is_some();
            let got = enemy_sound_occluded(if has { Some(&mut ray) } else { None }, feet, pt(&a[1]));
            json!([got, asked])
        }
        "tickEnemySound" => {
            let drawn: Vec<f64> = a[7].as_array().unwrap().iter().map(f).collect();
            let mut i = 0;
            let rolls = move || {
                i += 1;
                drawn[i - 1]
            };
            let mut source = EnemySoundSource::new(a[0].as_i64().unwrap(), rolls);
            let (companion, hearing) = (a[1] == true, f(&a[2]));
            let vol = Volumes { monster: f(&a[3]), companion: f(&a[4]) };
            let feet = pt(&a[5]).unwrap();
            let out: Vec<Value> = a[6]
                .as_array()
                .unwrap()
                .iter()
                .map(|fr| {
                    let hit = fr[2].clone();
                    let mut ray = |_: [f64; 3], _: [f64; 3], _: f64| f(&hit);
                    let has = fr[2] != "nocollider";
                    let (out, p) = tick_enemy_sound(
                        &mut source,
                        feet,
                        pt(&fr[1]),
                        f(&fr[0]),
                        hearing,
                        companion,
                        vol,
                        if has { Some(&mut ray) } else { None },
                    );
                    json!([
                        out.map(|s| json!({ "clip": s.clip, "volume": num(s.volume) })),
                        p.iter().map(play).collect::<Vec<_>>()
                    ])
                })
                .collect();
            json!(out)
        }
        "tickEnemySound:none" => json!([null, null]),
        _ => panic!("unknown case {name}"),
    });
}
