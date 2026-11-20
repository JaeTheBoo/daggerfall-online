//! The small net laws held to the JS: every case of `conformance/fixtures/netrest/side_small.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::side::{aurum_cache, boat, cache_proof, canon, crew_sign, foes_quiet, gift, led_stand, misc};
use serde_json::{json, Value};

const MIN_CASES: usize = 400;

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}
fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
/// A fixture argument as the JS value it was: -0 and the infinities as numbers where JSON can hold them.
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}
fn gift_v(g: &gift::Gift) -> Value {
    json!({"aurum": g.aurum, "armory": g.armory})
}
fn crew_v(c: Option<crew_sign::CrewSign>) -> Value {
    c.map_or(Value::Null, |c| json!({"town": num(c.town), "day": num(c.day), "slot": num(c.slot)}))
}

#[test]
fn side_small() {
    check("side_small.json", MIN_CASES, |name, args| match name {
        "canon" => {
            // a tagged non-finite number is JSON's null to canon, as JSON.stringify writes it
            let a = untag(&args[0]);
            let a = if common::tagged(&a).is_some_and(|x| !x.is_finite()) { Value::Null } else { a };
            json!(canon::canon(&a))
        }
        "led.consts" => json!([led_stand::LED_STAND_M]),
        "led.off" => {
            let o = led_stand::led_stand_off(v3(&args[0]), v3(&args[1]));
            json!({"off": num(o.off), "up": num(o.up), "far": o.far})
        }
        "gift.table" => Value::Object(gift::GIFTS.iter().map(|g| (g.key.to_string(), gift_v(g))).collect()),
        "gift.of" => json!([gift::gifts_of(Some(&args[0])), gift::gift_pieces_of(Some(&args[0]))]),
        "gift.key" => gift::gift_of(Some(&args[0])).map_or(Value::Null, gift_v),
        "quiet.consts" => json!(foes_quiet::FOES_FRAME_OWN),
        "quiet.frame" => json!(foes_quiet::quiet_foes_frame(Some(&args[0]))),
        "quiet.gate" => {
            let mut g = foes_quiet::QuietFoesGate::new();
            Value::Array(
                args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| {
                        let (frame, full, cell, room, ok) = (
                            &s[0],
                            s[1].as_bool().unwrap(),
                            s[2].as_bool().unwrap(),
                            s[3].as_str(),
                            s[4].as_bool().unwrap(),
                        );
                        let skip = g.skip(Some(frame), full, cell, room);
                        if !skip {
                            g.sent(Some(frame), full, room, ok);
                        }
                        json!(skip)
                    })
                    .collect(),
            )
        }
        "cache.consts" => json!([
            aurum_cache::AURUM_CACHE_AURUM_MIN,
            aurum_cache::AURUM_CACHE_AURUM_MAX,
            aurum_cache::AURUM_CACHE_DUNGEON_MAX
        ]),
        "cache.key" => json!(aurum_cache::aurum_cache_dungeon_key_of(Some(&untag(&args[0])))
            .or_else(|| common::tagged(&args[0]).and_then(aurum_cache::aurum_cache_dungeon_key))),
        "cache.idOk" => json!(aurum_cache::aurum_cache_id_ok(Some(&args[0]))),
        "cache.of" => {
            let id = args[0].as_str().unwrap();
            let (pile, bearing) = aurum_cache::aurum_cache_spot_of(id);
            json!([num(aurum_cache::aurum_cache_unit(id)), num(aurum_cache::aurum_cache_aurum_of(id)),
                {"pile": num(pile), "bearing": num(bearing)}])
        }
        "proof.consts" => json!([
            cache_proof::CACHE_PROOF_V,
            cache_proof::CACHE_PROOF_TTL_S,
            cache_proof::CACHE_PROOF_MAX,
            cache_proof::CACHE_BAY_IDS
        ]),
        "proof.room" => cache_proof::cache_proof_room_map(args[0].as_str().unwrap()).map_or(Value::Null, num),
        "proof.place" => json!(cache_proof::cache_proof_place(opt_f(&args[0]))),
        "proof.valid" => json!(cache_proof::cache_proof_valid(&args[0])),
        "proof.read" => cache_proof::read_cache_proof(Some(&args[0])).unwrap_or(Value::Null),
        "proof.keep" => {
            let mut k = cache_proof::CacheProofKeep::new();
            Value::Array(
                args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|op| {
                        k.keep(Some(&op[0]), Some(&op[1]));
                        json!(["d5", "d7", "d3000000", "d6"].map(|id| k.proof_for(id)))
                    })
                    .collect(),
            )
        }
        "crew.consts" => json!([
            crew_sign::CREW_SIGN_SLOTS,
            crew_sign::CREW_SIGN_DAY_SPAN,
            crew_sign::CREW_SIGN_DAY_MAX,
            crew_sign::CREW_SIGN_KEEP_DAYS
        ]),
        "crew.of" => crew_v(crew_sign::crew_sign_of(Some(&args[0]))),
        "crew.day" => num(crew_sign::crew_day_at(f(&args[0]))),
        "crew.ok" => json!(crew_sign::crew_day_ok(f(&args[0]), f(&args[1]))),
        "boat.cabin" => boat::read_sailing_cabin(Some(&untag(&args[0]))).unwrap_or(Value::Null),
        "boat.uid" => json!(boat::boat_uid(Some(&args[0]))),
        "boat.link" => boat::read_bank_cabin_link(Some(&untag(&args[0]))).unwrap_or(Value::Null),
        "delve.layer" => num(misc::delve_layer(Some(&args[0]))),
        "conduct.text" => json!([
            misc::CONDUCT_VERSION,
            misc::CONDUCT_TITLE,
            misc::CONDUCT_RULES,
            misc::CONDUCT_CONSEQUENCE,
            misc::CONDUCT_AGREE,
            misc::CONDUCT_LATER
        ]),
        "conduct.ver" => json!(misc::conduct_version_ok(args[0].as_str().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
