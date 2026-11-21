//! Renown's curve and earnings, and the town economy, held to the JS: every case of
//! `conformance/fixtures/netrest/laws_b.json`.

mod common;
use common::{check, f, num, tagged};

use dfo_netrest::laws::{renown as rn, town_econ as te};
use serde_json::{json, Value};

const MIN_CASES: usize = 3000;

fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn nvs(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|x| num(*x)).collect())
}
/// `renown ?? 1` then `Number()`: null is None.
fn renown(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn report_v(t: Option<te::TownReport>) -> Value {
    t.map_or(Value::Null, |t| {
        json!({"map": num(t.map), "px": num(t.px), "py": num(t.py), "region": num(t.region), "location": num(t.location)})
    })
}

#[test]
fn laws_b() {
    check("laws_b.json", MIN_CASES, |name, a| match name {
        "rn.consts" => nvs(&[
            rn::RENOWN_MAX,
            rn::renown_xp_max(),
            rn::RENOWN_KILL_XP_PER_LEVEL,
            rn::RENOWN_KILL_LEVEL_MAX,
            rn::RENOWN_QUEST_XP_BASE,
            rn::RENOWN_QUEST_XP_PER_LEVEL,
            rn::RENOWN_QUEST_LEVEL_MAX,
            rn::RENOWN_OVER_MAX,
            rn::RENOWN_PARTY_BONUS_PCT,
            rn::RENOWN_PARTY_COUNT_MAX,
            rn::RENOWN_RATE_PCT,
            rn::RENOWN_RAID_QUESTS,
            rn::RENOWN_SERPENT_QUESTS,
            rn::RENOWN_HP_PER_LEVEL,
            rn::RENOWN_MP_PER_LEVEL,
            rn::RENOWN_XP_REPORT_MAX,
            rn::RENOWN_XP_HOUR_MAX,
            rn::RENOWN_TRACKS_MAX,
            rn::RENOWN_NAME_MAX,
            rn::RENOWN_REPORT_MS,
            rn::RENOWN_COALESCE_MS,
        ]),
        "rn.xpFor" => num(rn::renown_xp_for(f(&a[0]))),
        "rn.forXp" => num(rn::renown_for_xp(jn(&a[0]))),
        "rn.progress" => {
            let p = rn::renown_progress(jn(&a[0]));
            json!({"level": num(p.level), "xp": num(p.xp), "into": num(p.into), "need": num(p.need), "frac": num(p.frac)})
        }
        "rn.progressText" => json!(rn::renown_progress_text(jn(&a[0]))),
        "rn.killXp" => num(rn::renown_kill_xp(f(&a[0]), renown(&a[1]))),
        "rn.questXp" => num(rn::renown_quest_xp(f(&a[0]), renown(&a[1]))),
        "rn.ceiling" => num(rn::renown_ceiling(renown(&a[0]))),
        "rn.raidXp" => num(rn::renown_raid_xp(renown(&a[0]))),
        "rn.serpentXp" => num(rn::renown_serpent_xp(renown(&a[0]))),
        "rn.partyXp" => num(rn::renown_party_xp(f(&a[0]), f(&a[1]))),
        "rn.ridOf" => json!(rn::renown_rid_of(a[0].as_str())),
        "rn.text" => json!(rn::renown_text(jn(&a[0]))),
        "rn.grouped" => json!(rn::grouped_xp(jn(&a[0]))),
        "te.consts" => json!([
            te::TOWN_BASE,
            te::TOWN_PROSPERITY_MAX,
            te::TOWN_STANDING_DIV,
            te::TOWN_RAID_TERM,
            te::TOWN_PLAYERS_MAX,
            te::TOWN_SEA_LANE,
            te::TOWN_SEA_LANES_MAX,
            te::TOWN_PRICE_SWING,
            te::TOWN_FACTOR_FLOOR,
            te::TOWN_DAY_MS,
            te::TOWN_SEA_REACH_PX,
            te::TOWN_SEA_TICK_S,
            te::TOWN_ECON_DECAY,
            te::TOWN_ECON_DAYS,
            te::TOWN_ECON_HALF,
            te::TOWN_ECON_KEPT_S,
            te::TOWN_ECON_SHARE_LEAST,
            te::TOWN_WATCH_CLAIM_MAX,
            te::TOWN_WITNESS_KIND,
            te::TOWN_WITNESS_HOUR,
            te::TOWN_PLACE_ID_MIN,
            te::TOWN_AUDIT_PAGE,
            te::TOWN_AUDIT_CAPITAL_LANE,
            te::TOWN_TIP_PATRONS_MAX,
            te::TOWN_TIP_PATRONS_ROOM,
            te::TOWN_CYCLE.iter().map(|(a, d)| json!([a, d])).collect::<Vec<_>>(),
            te::TOWN_EDICT_TERMS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            te::TOWN_BANDS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            te::TOWN_ECON_WEIGHTS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            te::TOWN_ECON_CAPS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            te::TOWN_SALE_MODES,
            te::TOWN_ECON_TYPES
        ]),
        "te.isTown" => json!(te::is_econ_town(jn(&a[0]))),
        "te.seaTerm" => num(te::town_sea_term(jn(&a[0]))),
        "te.dayOf" => num(te::town_day_of(jn(&a[0]))),
        "te.cycle" => num(te::town_cycle(jn(&a[0]), jn(&a[1]))),
        "te.seatTerm" => num(te::town_seat_term(&a[0])),
        "te.prosperity" => {
            let t = &a[0];
            num(te::town_prosperity(&te::TownState {
                key: jn(&t["key"]),
                kind: jn(&t["type"]),
                day: jn(&t["day"]),
                seat: &t["seat"],
                raided: t["raided"].as_bool().unwrap_or(false),
                players: f(&t["players"]),
                lanes: jn(&t["lanes"]),
                regional: f(&t["regional"]),
            }))
        }
        "te.band" => json!(te::town_band_of(jn(&a[0]))),
        "te.buy" => num(te::town_buy_factor(jn(&a[0]))),
        "te.sale" => num(te::town_sale_factor(jn(&a[0]))),
        "te.exchange" => {
            let (ask, pay) = te::town_exchange_factors(jn(&a[0]));
            json!({"ask": num(ask), "pay": num(pay)})
        }
        "te.shop" => num(te::town_shop_factor(jn(&a[0]), a[1].as_str().unwrap_or(""), jn(&a[2]))),
        "te.econLine" => json!(te::town_economy_line(jn(&a[0]), jn(&a[1]))),
        "te.priceLine" => json!(te::town_price_line(jn(&a[0]), jn(&a[1]))),
        "te.activity" => num(te::town_activity(&a[0], jn(&a[1]))),
        "te.share" => num(te::town_players_share(jn(&a[0]))),
        "te.shown" => num(te::town_share_shown(jn(&a[0]))),
        "te.pixelId" => num(te::town_pixel_id_of(jn(&a[0]))),
        "te.reportOf" => report_v(te::town_report_of(&a[0])),
        "te.reportText" => {
            let t = te::town_report_of(&a[0]).expect("a kept report");
            json!(te::town_report_text(&t))
        }
        "te.parseReport" => report_v(te::parse_town_report(a[0].as_str().unwrap_or(""))),
        "te.auditRank" => num(te::town_audit_rank(jn(&a[0]), jn(&a[1]))),
        "te.trend" => json!(te::town_trend_word(jn(&a[0]), jn(&a[1]))),
        "te.reasonLine" => {
            json!(te::town_reason_line(a[0].as_bool().unwrap_or(false), a[1].as_str(), jn(&a[2]), jn(&a[3])))
        }
        "te.areaLine" => json!(te::town_area_line(&a[0])),
        "te.patronsLine" => json!(te::town_patrons_line(a[0].as_array().map_or(&[][..], |v| v.as_slice()))),
        "te.key" => num(te::town_key_of(jn(&a[0]), jn(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
