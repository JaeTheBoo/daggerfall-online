//! The wardrobe against the JS: conformance/fixtures/rulesc/characters_wardrobe.json.

mod common;
mod netkit;

use dfo_rulesc::characters::wardrobe::{self as w, Cut, NpcHint, Silhouette};
use serde_json::{json, Map, Value};

fn sil(s: &Silhouette) -> Value {
    let mut m = Map::new();
    m.insert("w".into(), json!(s.w));
    for (k, v) in [("top", s.top), ("legs", s.legs), ("robe", s.robe)] {
        if let Some(v) = v {
            m.insert(k.into(), json!(v));
        }
    }
    m.insert("feet".into(), json!(s.feet));
    Value::Object(m)
}

fn cut(c: &Cut) -> Value {
    let mut m = Map::new();
    for (k, v) in [("pants", &c.pants), ("skirt", &c.skirt), ("robe", &c.robe)] {
        if let Some(s) = v {
            m.insert(k.into(), sil(s));
        }
    }
    Value::Object(m)
}

fn consts() -> Value {
    let roles: Map<String, Value> = w::WARDROBE_ROLES
        .iter()
        .map(|r| {
            let mut v = json!({ "tiers": r.tiers, "dyes": r.dyes, "match": r.match_odds, "cloak": r.cloak, "formal": r.formal, "male": cut(&r.male), "female": cut(&r.female) });
            if let Some(a) = r.armor {
                v["armor"] = json!(a);
            }
            (r.name.into(), v)
        })
        .collect();
    let kits: Map<String, Value> = w::ARMOR_KITS
        .iter()
        .map(|k| {
            let pieces: Vec<Value> = k.pieces.iter().map(|p| json!([p.0, p.2, p.3])).collect();
            let metals: Vec<Value> =
                k.metals.iter().map(|t| json!(t.iter().map(|m| json!([m.0, m.1])).collect::<Vec<_>>())).collect();
            (k.name.into(), json!({ "one": k.one, "pieces": pieces, "metals": metals }))
        })
        .collect();
    json!({
        "roles": roles, "kits": kits, "tiers": w::CLOTHING_TIERS, "sil": w::SILHOUETTES, "beast": w::WARDROBE_BEAST_RACES,
        "cloaks": [w::MENS_CLOAKS[0], w::MENS_CLOAKS[1], w::WOMENS_CLOAKS[0], w::WOMENS_CLOAKS[1]],
    })
}

fn hint(v: &Value) -> NpcHint {
    let f = |k: &str| common::f(&v[k]);
    NpcHint { seed: f("seed") as u32, tier: f("tier"), lo: f("lo"), hi: f("hi") }
}

#[test]
fn wardrobe() {
    common::check("characters_wardrobe.json", 2000, |name, args| {
        let args = &netkit::untag(args);
        let a = |i: usize| netkit::a(args, i).filter(|v| !v.is_null());
        match name {
            "consts" => consts(),
            "wmix" => json!(w::wmix(common::f(&args[0]))),
            "weighted" => {
                let ws: Vec<f64> = args[0].as_array().into_iter().flatten().map(common::f).collect();
                json!(w::weighted(&ws, common::f(&args[1]) as u32))
            }
            "dressPerson" => json!(w::dress_person(
                a(0).and_then(Value::as_str),
                a(1).and_then(Value::as_str),
                common::f(&args[2]),
                a(3).and_then(Value::as_str),
            )),
            "armorKit" => {
                json!(w::armor_kit(args[0].as_str().unwrap_or(""), common::f(&args[1]), common::f(&args[2])))
            }
            "npcHint" => {
                json!(w::npc_hint(common::f(&args[0]), common::f(&args[1]), common::f(&args[2]), common::f(&args[3])))
            }
            "npcHintOf" => json!(w::npc_hint_of(a(0))),
            "npcKeyOf" => json!(w::npc_key_of(a(0))),
            "withNpcPicks" => {
                json!(w::with_npc_picks(args[0].as_array().map_or(&[][..], Vec::as_slice), &hint(&args[1])))
            }
            "npcFaceOf" => {
                let (head, hair) = w::npc_face_of(common::f(&args[0]) as u32);
                json!({ "head": head, "hair": hair })
            }
            "wornByRole" => json!(w::worn_by_role(a(0), args[1].as_str().unwrap_or(""))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
