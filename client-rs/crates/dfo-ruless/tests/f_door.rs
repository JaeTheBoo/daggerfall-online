//! playerEntity.js hurtPlayer and its registries against conformance/fixtures/dfo-ruless/f_door.json: each blow's
//! answer, what its hearers were told, the entity after it and the door's trace.

mod common;

use dfo_ruless::player_entity::{
    force_player_death, present_heard_death, present_player_death, DamageDoor, DoorEvent, Seen,
};
use serde_json::{json, Map, Value};

fn mod_of(name: &str) -> Box<dfo_ruless::player_entity::DamageMod> {
    match name {
        "halve" => Box::new(|_: &Value, d: f64| d / 2.0),
        "minus3" => Box::new(|_: &Value, d: f64| d - 3.0),
        "floor" => Box::new(|_: &Value, d: f64| d.floor()),
        "nan" => Box::new(|_: &Value, _: f64| f64::NAN),
        "wipe" => Box::new(|_: &Value, _: f64| -4.0),
        _ => unreachable!("{name}"),
    }
}

fn door(cfg: &Value) -> DamageDoor {
    let mut d = DamageDoor::default();
    let (veto, foe, mercy) = (cfg["veto"] == true, cfg["foe"] == true, cfg["mercy"] == true);
    d.veto = Some(Box::new(move || veto));
    d.god = cfg["god"] == true;
    d.set_staff_frozen(common::f(&cfg["frozen"]));
    d.foe_blow = Some(Box::new(move || foe));
    for n in ["first", "second"] {
        let ev = cfg["evade"] == n;
        d.evasions.register(n, Some(Box::new(move |_: &Value| ev)));
    }
    for m in cfg["mods"].as_array().unwrap().iter().chain(cfg["mods"].as_array().unwrap()) {
        d.mods.register(m.as_str().unwrap(), Some(mod_of(m.as_str().unwrap())));
    }
    for n in ["first", "second"] {
        let s = cfg["saves"] == n;
        d.saves.register(n, Some(Box::new(move |_: &Value, _: f64| s)));
    }
    if !cfg["soak"].is_null() {
        let k = common::f(&cfg["soak"]);
        d.soaks.register("soak", Some(Box::new(move |_: &Value, _: &Value| k)));
    }
    d.avoid_death = Some(Box::new(move |_: &Value| mercy));
    d
}

fn told(ev: &[DoorEvent]) -> Vec<Value> {
    let mut out = vec![];
    for e in ev {
        match e {
            DoorEvent::DoorOpen => out.push(json!("open")),
            DoorEvent::Hurt { dmg, before, after, saved } => {
                let mut h =
                    json!({"dmg": common::num(*dmg), "before": common::num(*before), "after": common::num(*after)});
                if *saved {
                    h["saved"] = json!(true);
                }
                out.push(json!(["hurt", h]));
            }
            DoorEvent::Spared => out.push(json!("spare")),
            DoorEvent::Death => out.extend([json!("death"), json!("present")]),
            DoorEvent::Presented => out.push(json!("present")),
        }
    }
    out
}

fn seen(s: &Seen) -> Value {
    let mut m = Map::new();
    m.insert("kept".into(), json!(s.kept.iter().map(|(n, k)| json!([n, common::num(*k)])).collect::<Vec<_>>()));
    if let Some(x) = s.shield {
        m.insert("shield".into(), common::num(x));
    }
    if let Some(x) = &s.evade {
        m.insert("evade".into(), json!(x));
    }
    if let Some(x) = &s.save {
        m.insert("save".into(), json!(x));
    }
    if s.mercy {
        m.insert("mercy".into(), json!(true));
    }
    Value::Object(m)
}

#[test]
fn damage_door() {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    common::check("f_door.json", 240, |_, a| {
        let cfg = &a[0];
        let mut d = door(cfg);
        let mut entity = a[1].clone();
        if cfg["trace"] == true {
            d.open_trace();
        }
        let out: Vec<Value> = a[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|op| {
                let (ret, ev) = match op[0].as_str().unwrap() {
                    "force" => {
                        let e = force_player_death(&mut entity);
                        (e.is_some(), e.into_iter().collect())
                    }
                    "heard" => {
                        let e = present_heard_death(&mut entity);
                        (e.is_some(), e.into_iter().collect())
                    }
                    "present" => {
                        let e = present_player_death(&entity);
                        (e.is_some(), e.into_iter().collect())
                    }
                    _ => {
                        let (dmg, bypass, spare) = (common::f(&op[1]), op[2] == true, op[3] == true);
                        if op[4] == true {
                            d.with_served_hurt(|d| d.hurt_player(&mut entity, dmg, bypass, spare, now))
                        } else {
                            d.hurt_player(&mut entity, dmg, bypass, spare, now)
                        }
                    }
                };
                json!([ret, told(&ev), entity.clone()])
            })
            .collect();
        let trace = (cfg["trace"] == true).then(|| d.close_trace().iter().map(seen).collect::<Vec<_>>());
        json!([out, trace])
    });
}
