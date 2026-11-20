//! The foes' health bound, the Aura Armory and the Aurum held to the JS: every case of
//! `conformance/fixtures/netrest/side_shop.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::side::{armory, aurum, foe_bounds};
use serde_json::{json, Map, Value};

const MIN_CASES: usize = 450;

fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}

#[test]
fn side_shop() {
    check("side_shop.json", MIN_CASES, |name, args| match name {
        "foe.consts" => {
            use foe_bounds::bound::*;
            let rows: Vec<Value> = foe_bounds::FOE_BOUND_ROWS.iter().map(|(t, r)| json!([t, r])).collect();
            json!([{
                "classBase": CLASS_BASE, "classHpPerLevel": CLASS_HP_PER_LEVEL, "elite": ELITE, "superFoe": SUPER_FOE,
                "champion": CHAMPION, "championTraits": CHAMPION_TRAITS, "championMinLevel": CHAMPION_MIN_LEVEL,
                "revenantPerRank": REVENANT_PER_RANK, "revenantRankMax": REVENANT_RANK_MAX, "festerHealth": FESTER_HEALTH,
                "wrathMax": WRATH_MAX, "dread": DREAD, "wild": WILD, "wildRingTop": WILD_RING_TOP, "giant": GIANT,
                "giantType": GIANT_TYPE, "zoneWatch": ZONE_WATCH, "rite": RITE, "star": STAR, "watch": WATCH,
                "hero": {"level": {"from": 10, "to": 30, "health": 1.04}, "renown": {"from": 15, "to": 50, "health": 1.005}},
            }, foe_bounds::FOE_HERO_HEALTH_MAX, rows])
        }
        "foe.bound" => {
            let r = untag(&args[0]);
            let lane = match args[1].as_str() {
                Some("dungeon") => foe_bounds::Lane::Dungeon,
                Some("any") => foe_bounds::Lane::Any,
                _ => foe_bounds::Lane::Street,
            };
            let (wild, camp) = (args[2].as_bool().unwrap_or(true), args[3].as_bool().unwrap_or(true));
            json!([
                foe_bounds::foe_health_bound(&r, lane, wild, camp).map(num),
                foe_bounds::foe_stats_refusal(&r, lane, wild, camp)
            ])
        }
        "armory.consts" => {
            let names: Map<String, Value> = armory::ARMORY_PIECES
                .iter()
                .map(|p| p.key)
                .chain(["eternalset"])
                .map(|k| (k.to_string(), json!(armory::armory_name(k))))
                .collect();
            let sources: Map<String, Value> =
                armory::ARMORY_LINES.iter().map(|l| (l.to_string(), json!(armory::armory_source(l)))).collect();
            json!([armory::ARMORY_SLOTS, armory::ARMORY_EMPTY.to_string(), armory::ARMORY_LINES, sources,
                armory::armory_pieces_value(), armory::ARMORY_PIECES.iter().map(|p| p.key).collect::<Vec<_>>(),
                {"eternalset": "eternal"}, names])
        }
        "armory.line" => {
            let l = args[0].as_str().unwrap();
            json!([armory::armory_line_pieces(l).iter().map(|p| p.key).collect::<Vec<_>>(), armory::armory_line_kit(l)])
        }
        "armory.ware" => {
            json!([armory::armory_ware_pieces(Some(&args[0])), armory::armory_piece_of(Some(&args[0])).map(|p| p.key)])
        }
        "armory.kit" => {
            let k = Some(&args[0]);
            let pieces: Map<String, Value> =
                armory::armory_kit_pieces(k).into_iter().map(|(s, p)| (s.to_string(), json!(p))).collect();
            json!([
                armory::armory_kit_ok(k),
                pieces,
                armory::armory_kit_held(k, &["burningcrown", "eternaledge", "crystalspurs"])
            ])
        }
        "armory.of" => json!(armory::armory_kit_of(Some(&args[0]))),
        "armory.with" => json!(armory::armory_kit_with(Some(&args[0]), args[1].as_str().unwrap(), Some(&args[2]))),
        "aurum.consts" => {
            let deeds: Map<String, Value> = aurum::AURUM_DEEDS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            let daily: Vec<Value> =
                aurum::AURUM_DAILY.iter().map(|(id, a, s)| json!({"id": id, "aurum": a, "slot": s})).collect();
            let slots: Map<String, Value> =
                aurum::AURUM_DAILY_SLOTS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            json!([
                aurum::AURUM_MAX,
                deeds,
                aurum::AURUM_PACKS.iter().map(|p| json!([p.0, p.1, p.2])).collect::<Vec<_>>(),
                aurum::AURUM_DEAL,
                daily,
                slots,
                aurum::AURUM_DAILY_FROM
            ])
        }
        "aurum.switch" => json!(aurum::aurum_switch_of(Some(&args[0]))),
        "aurum.week" => {
            let w = aurum::aurum_week_of(f(&args[0]));
            json!([num(w), num(aurum::aurum_week_end_ms(w))])
        }
        "aurum.bonus" => num(aurum::aurum_bonus_of(Some(&args[0]))),
        "aurum.deal" => num(aurum::aurum_deal_of(f(&args[0]))),
        "aurum.price" => json!([aurum::aurum_price_of(Some(&args[0])), aurum::aurum_day_end_ms(20727.0)]),
        "aurum.daily" => {
            let e = f(&args[0]) as i32;
            let elig = move |id: &str, d: f64| match e {
                0 => true,
                1 => (d + id.encode_utf16().count() as f64) % 3.0 != 0.0,
                2 => !id.starts_with("icon:"),
                _ => id == "kill:ashen" || id.starts_with("title"),
            };
            let mut cache = aurum::AurumDailyCache::new();
            Value::Array(
                args[1]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| json!(aurum::aurum_daily_of(f(d), &elig, &mut cache)))
                    .collect(),
            )
        }
        "aurum.card" => aurum::aurum_card_of(Some(&args[0])).unwrap_or(Value::Null),
        _ => panic!("unknown case {name}"),
    });
}
