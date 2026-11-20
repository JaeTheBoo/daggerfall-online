//! src/combat/weapon/weaponRig.js against the JS: conformance/fixtures/rulesd/combat_weapon_rig.json.

mod common;

use dfo_rulesd::combat::weapon_rig::{self as w, Aabb, EnvObject, EnvWorld};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [common::f(&v[0]), common::f(&v[1]), common::f(&v[2])]
}

/// The fixture's fake world: walls as a plane `wall` metres out, and the first box the ray meets.
struct Fake {
    objs: Vec<EnvObject>,
    wall: Option<f64>,
    mesh_hit: bool,
    log: Vec<Value>,
}

impl EnvWorld for Fake {
    fn objects(&self) -> &[EnvObject] {
        &self.objs
    }
    fn raycast_hit(&self, eye: [f64; 3], dir: [f64; 3], _max: f64) -> Option<Option<String>> {
        if !self.mesh_hit {
            return None;
        }
        let (mut k, mut bd) = (None, f64::INFINITY);
        for o in &self.objs {
            if let Some(d) = o.aabb.as_ref().and_then(|b| w::ray_aabb(eye, dir, b)) {
                if d < bd {
                    bd = d;
                    k = Some(o.key.clone());
                }
            }
        }
        Some(if self.wall.is_some_and(|x| x < bd) { None } else { k })
    }
    fn raycast(&self, _eye: [f64; 3], _dir: [f64; 3], max: f64) -> f64 {
        self.wall.filter(|x| *x <= max).unwrap_or(f64::INFINITY)
    }
    fn receive_attack(&mut self, key: &str) {
        self.log.push(json!(["receive", key, "Attack"]));
    }
    fn attempt_bash(&mut self, key: &str, roll: f64) {
        self.log.push(json!(["bash", key, roll]));
    }
}

fn env_object(o: &Value) -> EnvObject {
    let aabb: Option<Aabb> = o["aabb"].as_object().map(|b| (v3(&b["min"]), v3(&b["max"])));
    EnvObject {
        key: o["key"].as_str().unwrap().into(),
        kind: o["kind"].as_str().unwrap().into(),
        special: o["special"] == json!(true),
        model: !o["modelIdNum"].is_null(),
        aabb,
    }
}

fn drawn(d: &Value) -> Option<w::Drawn> {
    let o = d.as_object()?;
    let m = o.get("muzzle")?;
    let rect = |r: &Value| w::Rect {
        x: common::f(&r["x"]),
        y: common::f(&r["y"]),
        w: common::f(&r["w"]),
        h: common::f(&r["h"]),
    };
    Some(w::Drawn {
        rect: rect(&d["rect"]),
        canvas_w: common::f(&d["canvasW"]),
        canvas_h: common::f(&d["canvasH"]),
        muzzle: (common::f(&m["x"]), common::f(&m["y"])),
        flip: d["flip"] == json!(true),
        viewport: o.get("viewport").filter(|v| !v.is_null()).map(rect),
        aspect: o.get("aspect").and_then(Value::as_f64),
    })
}

#[test]
fn weapon_rig() {
    common::check("combat_weapon_rig.json", 260, |name, args| {
        let f = |i: usize| common::f(&args[i]);
        match name {
            "envAttack" => {
                let mut world = Fake {
                    objs: args[0].as_array().unwrap().iter().map(env_object).collect(),
                    wall: args[1].as_f64(),
                    mesh_hit: args[2] == json!(true),
                    log: Vec::new(),
                };
                let out = w::env_attack(&mut world, [0.0; 3], v3(&args[3]), &mut || 0.25);
                json!([out, world.log])
            }
            "muzzleRay" => match w::muzzle_ray(drawn(&args[0]).as_ref(), f(1), w::MUZZLE_FORWARD) {
                Some([r, u, fw]) => json!({ "right": common::num(r), "up": common::num(u), "forward": fw }),
                None => Value::Null,
            },
            "climbLowerStep" => common::num(w::climb_lower_step(f(0), args[1] == json!(true), f(2))),
            "climbDrop" => common::num(w::climb_drop(f(0), f(1))),
            "techniqueDipRect" => common::num(w::technique_dip_y(common::f(&args[0]["y"]), f(1), f(2))),
            "toggleSheath" => {
                let (now, sound) = w::toggle_sheath(args[1] == json!(true), f(0) as i64, false, false);
                json!([now, sound != w::DrawSound::Silent])
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}

#[test]
fn arrow_guard() {
    let mut said = false;
    // a drawn bow with no arrows sheathes with the bow's line; a gun with the pellets' line
    assert_eq!(w::bow_arrow_guard(false, false, true, 14, false, &mut said), w::ArrowGuard::Sheathe { bow: true });
    assert_eq!(w::bow_arrow_guard(false, false, true, 17, false, &mut said), w::ArrowGuard::Sheathe { bow: false });
    assert_eq!(w::bow_arrow_guard(false, false, true, 14, true, &mut said), w::ArrowGuard::Keep);
    assert_eq!(w::bow_arrow_guard(false, false, true, 0, false, &mut said), w::ArrowGuard::Keep);
    assert_eq!(w::bow_arrow_guard(true, false, true, 14, false, &mut said), w::ArrowGuard::Keep);
    // a mixed pair's dry gun is said once, then again only after it had pellets
    assert_eq!(w::bow_arrow_guard(false, true, false, 0, false, &mut said), w::ArrowGuard::SayDry);
    assert_eq!(w::bow_arrow_guard(false, true, false, 0, false, &mut said), w::ArrowGuard::Keep);
    assert_eq!(w::bow_arrow_guard(false, true, true, 0, false, &mut said), w::ArrowGuard::Keep);
    assert_eq!(w::bow_arrow_guard(false, true, false, 0, false, &mut said), w::ArrowGuard::SayDry);
    // the claws draw silently, the Thunderlock with its breech
    assert_eq!(w::toggle_sheath(true, 16, true, false), (false, w::DrawSound::Silent));
    assert_eq!(w::toggle_sheath(true, 17, false, true), (false, w::DrawSound::GunClose));
    assert!(w::pellets_owed(true, 2.0, 1.0, true));
    assert!(!w::pellets_owed(true, 3.0, 1.0, true));
    assert!(!w::pellets_owed(false, 0.0, 0.0, false));
}
