//! src/systems/item/craftAsk.js against the JS: conformance/fixtures/rulese/files_craft_ask.json. The realm's refusal
//! words (src/systems/realmActs.js) are taken from the fixture: they are the act queue's, not the press's.

mod common;

use dfo_rulese::files::craft_ask::{self as c, Press, SalvageAsk, SalvagePiece};
use serde_json::{json, Value};

fn opt_f(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn press(a: &[Value]) -> Value {
    let (kind, why, uid) = (a[0].as_str().unwrap(), a[1].as_str(), &a[2]);
    let gate = c::press_gate(why, Some(uid));
    let line = common::f(&a[3]);
    let p = match kind {
        "reforge" => Press::Reforge(line),
        "hone" => Press::Hone(line),
        "imbue" => Press::Imbue,
        "setGem" => Press::SetGem(a[5].as_str().unwrap(), opt_f(&a[4])),
        "unsetGem" => Press::UnsetGem(opt_f(&a[4])),
        "extractGem" => Press::ExtractGem(opt_f(&a[4])),
        "lift" => Press::Lift,
        _ => Press::Imprint(a[6].as_str().unwrap()),
    };
    // the act queue's own refusal (src/systems/realmActs.js ACT_REFUSALS) sends nothing: the fixture says when
    let sent = if gate.is_some() || a[7] == json!(true) {
        Value::Null
    } else {
        let (k, args) = c::press_act(&p, uid.as_str().unwrap());
        json!([k, args])
    };
    json!({ "gate": gate, "sent": sent })
}

fn salvage(a: &[Value], want: &Value, one: bool) -> Value {
    let pieces: Vec<SalvagePiece> = a[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| SalvagePiece {
            uid: p[0].clone(),
            refusal: p[1].as_str().map(str::to_owned),
            shards: common::f(&p[2]),
        })
        .collect();
    let refuse_at = a[2].as_i64().unwrap();
    let mut ask = SalvageAsk::new(pieces);
    let realm_text = want["out"]["text"].as_str().unwrap_or("");
    let mut sent = Vec::new();
    for p in 0..ask.parts.len() {
        let args = ask.part_args(p);
        sent.push(args.clone());
        if p as i64 == refuse_at {
            ask.answered(p, false, realm_text, &[]);
        } else {
            let u = args["u"].as_array().unwrap();
            ask.answered(p, true, "", &u[1..]);
        }
    }
    json!({ "out": if one { ask.one_out() } else { ask.out() }, "sent": sent })
}

#[test]
fn craft_ask() {
    let all = common::cases("files_craft_ask.json");
    let mut wants = all.iter().map(|c| c[2].clone());
    common::check("files_craft_ask.json", 150, |name, a| {
        let want = wants.next().unwrap();
        match name {
            "press" => press(a),
            "salvageAll" => salvage(a, &want, false),
            "salvageOne" => salvage(a, &want, true),
            "mix" => {
                let units: Vec<(Value, Value)> =
                    a[0].as_array().unwrap().iter().map(|u| (u[0].clone(), u[1].clone())).collect();
                json!({ "wait": "Asking the realm...", "sent": ["potionMix", c::mix_args(&units)] })
            }
            "cook" => json!(["cook", c::cook_args(&a[0], &a[1], common::f(&a[2]), a[3].as_str().unwrap())]),
            "enchant" => {
                let r = match a[0].as_str() {
                    Some("u") => Some(c::EnchantRef::Uid(a[1].as_str().unwrap())),
                    Some("k") => Some(c::EnchantRef::Stack(a[1].as_str().unwrap())),
                    _ => None,
                };
                match c::enchant_args(r, &a[2], a[3].as_str(), common::f(&a[4]), common::f(&a[5])) {
                    Ok(args) => json!({ "gate": null, "sent": ["enchant", args] }),
                    Err(gate) => json!({ "gate": gate, "sent": null }),
                }
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
