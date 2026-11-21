//! gsWire.js hitHand and gsFoeCasts.js against the JS (conformance/rulesg/h_gs_casts.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesg::gs_foe_casts::{
    hit_hand, own_companion, stock_index, Blade, Caster, Companion, GsFoeCasts, HeldFoe, COMPANION_ASKED_MS,
    SELF_CAST_TAKEN_MS,
};
use dfo_wire::gs::up::Up;

/// A JS value's `!= null`, and its truthiness.
fn set(v: &Value) -> bool {
    !v.is_null()
}
fn truthy(v: &Value) -> bool {
    dfo_items::js::truthy(Some(v))
}
/// A field where it is a number (a string is not).
fn number(v: &Value) -> Option<f64> {
    v.is_number().then(|| f(v))
}
/// JS `Number.isInteger`-style fields read as numbers: a missing or non-number field is NaN.
fn nan_unless_number(v: &Value) -> f64 {
    number(v).unwrap_or(f64::NAN)
}

fn blade(v: &Value) -> Option<Blade> {
    (!v.is_null()).then(|| Blade {
        template_index: nan_unless_number(&v["templateIndex"]),
        material: if v["material"].is_null() { None } else { Some(nan_unless_number(&v["material"])) },
        uid: v["uid"].as_str().map(str::to_string),
    })
}

/// The fixture's room: off by a fraction, out of it past y 900.
fn in_room(p: &Value) -> Option<[f64; 3]> {
    let p = p.as_array()?;
    let (x, y, z) = (f(&p[0]), f(&p[1]), f(&p[2]));
    (y <= 900.0).then_some([x + 0.123456, y - 1.5, z * 1.0001])
}

fn companion(v: &Value) -> Companion {
    Companion {
        key: v["key"].as_u64().unwrap(),
        companion: set(&v["companion"]),
        puppet: truthy(&v["puppet"]),
        own_from: set(&v["_ownFrom"]),
        dead: truthy(&v["dead"]),
        seq: number(&v["seq"]),
        own_seq: number(&v["_ownSeq"]),
        mobile_type: number(&v["mobileType"]),
        at: if v["feet"].is_null() { None } else { in_room(&v["feet"]) },
    }
}

fn foe(v: &Value) -> HeldFoe {
    HeldFoe {
        gs: v["_gs"].as_u64().unwrap(),
        dead: truthy(&v["dead"]),
        held: v["held"] == true,
        gs_own: v["_gsOwn"] == true,
    }
}

fn sp(v: &Value) -> Option<u32> {
    stock_index(number(&v["index"]), truthy(&v["custom"]))
}

/// A frame as JSON.stringify leaves it: -0 is 0.
fn wire(up: Up) -> Value {
    fn zero(v: Value) -> Value {
        match v {
            Value::Number(n) if n.as_f64() == Some(0.0) => json!(0),
            Value::Array(a) => Value::Array(a.into_iter().map(zero).collect()),
            Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, zero(v))).collect()),
            v => v,
        }
    }
    zero(serde_json::to_value(up).unwrap())
}

fn casts(ents: &[Value], ops: &[Value]) -> Value {
    let comps: Vec<Option<Companion>> = ents.iter().map(|e| (e["kind"] == "companion").then(|| companion(e))).collect();
    let foes: Vec<Option<HeldFoe>> = ents.iter().map(|e| (e["kind"] == "foe").then(|| foe(e))).collect();
    let mut c = GsFoeCasts::new();
    let (mut t, mut up) = (1000.0, true);
    let mut frames = vec![];
    let mut answers = vec![];
    for op in ops {
        let a = op.as_array().unwrap();
        let ix = |k: usize| a[k].as_i64().unwrap();
        let fo = |k: usize| foes[ix(k) as usize].unwrap();
        let co = |k: usize| (ix(k) >= 0).then(|| comps[ix(k) as usize].clone().unwrap());
        let mut send = |u: Up| {
            frames.push(wire(u));
            up
        };
        let ans = match a[0].as_str().unwrap() {
            "spell" => {
                let k = ix(1);
                let caster = if k < 0 {
                    Caster::Other
                } else if let Some(cp) = &comps[k as usize] {
                    Caster::Companion(cp)
                } else {
                    Caster::Foe(foes[k as usize].as_ref().unwrap())
                };
                json!(c.spell(caster, &fo(2), sp(&a[3]), &mut send))
            }
            "self" => {
                let effects = a[2]["effects"].as_array().cloned().unwrap_or_default();
                let s = c.self_cast(&fo(1), sp(&a[2]), &effects, t, &mut send);
                json!([s.lands_nothing, s.healed_until])
            }
            "absorbed" => json!(c.absorbed(&fo(1), sp(&a[2]))),
            "turned" => json!(c.turned(&fo(1), sp(&a[2]), &mut send)),
            "companion" => json!(c.companion(&co(1).unwrap(), &fo(2), a[3] == true, t, &mut send)),
            "asked" => json!(c.asked(co(1).as_ref(), &fo(2), t)),
            "flush" => {
                c.flush(&mut send);
                Value::Null
            }
            "tick" => {
                t += f(&a[1]);
                Value::Null
            }
            "up" => {
                up = a[1] == true;
                Value::Null
            }
            o => panic!("op {o}"),
        };
        answers.push(ans);
    }
    json!({ "answers": answers, "frames": frames })
}

#[test]
fn the_hand_and_the_foes_casts_are_the_js_ones() {
    check("h_gs_casts.json", 780, |name, a| {
        match name {
        "consts" => json!({ "COMPANION_ASKED_MS": COMPANION_ASKED_MS, "SELF_CAST_TAKEN_MS": SELF_CAST_TAKEN_MS }),
        "hitHand" => serde_json::to_value(hit_hand(blade(&a[0]).as_ref())).unwrap(),
        "ownCompanion" => json!(own_companion((!a[0].is_null()).then(|| companion(&json!({ "key": 0, "feet": null, "companion": a[0]["companion"], "puppet": a[0]["puppet"], "_ownFrom": a[0]["_ownFrom"], "dead": a[0]["dead"] }))).as_ref())),
        "casts" => casts(a[0].as_array().unwrap(), a[1].as_array().unwrap()),
        n => panic!("unknown case {n}"),
    }
    });
}
