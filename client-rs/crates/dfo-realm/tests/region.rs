//! The regions held to the JS: `conformance/realm/region.mjs`.
mod common;

use common::{f, is_undef, n, Xs128};
use dfo_realm::js::to_number;
use dfo_realm::region::{clock, conditions as rc, hubs, market, power, relations as fr};
use dfo_sheet::dfrandom::DfRandom;
use serde_json::{json, Value};

/// Drops the `undefined` members the fixture writes as `{"$u": 1}` (JSON never carries them).
fn strip_undef(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            Value::Object(m.iter().filter(|(_, x)| !is_undef(x)).map(|(k, x)| (k.clone(), strip_undef(x))).collect())
        }
        Value::Array(a) => Value::Array(a.iter().map(strip_undef).collect()),
        _ => v.clone(),
    }
}

/// A fixture argument as the JS value it was: the encoded numbers back to numbers where JSON holds them.
fn num_arg(v: &Value) -> f64 {
    match v {
        Value::String(s) if ["NaN", "Inf", "-Inf", "-0"].contains(&s.as_str()) => f(v),
        _ if is_undef(v) => f64::NAN,
        _ => to_number(Some(v)),
    }
}

fn is_base(l: &Value) -> bool {
    l.get("base") != Some(&Value::Bool(false))
}

fn hubs_of(locs: &Value, named: bool) -> hubs::RegionHubs {
    let named_of = |x: i64| format!("R{x}");
    let name_of: &dyn Fn(i64) -> String = if named { &named_of } else { &hubs::region_name_of };
    hubs::pick_region_hubs(locs.as_array().map_or(&[][..], Vec::as_slice), name_of, &is_base)
}

fn hubs_json(h: &hubs::RegionHubs) -> Value {
    json!({
        "byRegion": h.by_region.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
        "byMapId": h.by_map_id.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
    })
}

fn seats_of(v: &Value) -> Option<market::SeatsBook> {
    if v.is_null() {
        return None;
    }
    let pairs = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    Some(market::SeatsBook {
        powers: pairs("powers").iter().map(|p| (f(&p[0]), f(&p[1]))).collect(),
        by_map_id: pairs("byMapId").iter().map(|p| (f(&p[0]), p[1].clone())).collect(),
        version: None,
    })
}

fn rows(v: &Value) -> Option<&[Value]> {
    v.as_array().map(Vec::as_slice)
}

fn conditions(a: &[Value]) -> Value {
    let mut store = rc::create_region_conditions(rc::REGION_COUNT);
    let mut trace = Vec::new();
    for op in a[0].as_array().into_iter().flatten() {
        let region = f(&op[1]);
        let flag = op[2].as_u64().unwrap_or(0) as usize;
        let roll = f(&op[3]);
        match op[0].as_str().unwrap_or_default() {
            "on" => rc::turn_on_condition_flag(&mut store, region, flag, &mut || roll),
            "off" => rc::turn_off_condition_flag(&mut store, region, flag),
            _ => rc::reset_war_data_for_region(&mut store, region, op[4].as_i64().unwrap_or(0), 7),
        }
        trace.push(json!([
            rc::condition_flag(&store, region, flag),
            rc::condition_value(&store, region, flag),
            rc::condition_group_flag(&store, region, rc::FLAGS_TO_FLAGS2[flag]),
        ]));
    }
    store[3].banished_until = Some(1234.5);
    store[64].banished_until = Some(99.0);
    trace.push(rc::snapshot_region_conditions(&store));
    Value::Array(trace)
}

fn dict_json(d: &fr::FactionDict) -> Value {
    serde_json::to_value(&d.list).unwrap()
}

fn power_walk(a: &[Value]) -> Value {
    let mut d = fr::FactionDict::from_list(serde_json::from_value(a[0].clone()).unwrap_or_default());
    let mut store = rc::create_region_conditions(rc::REGION_COUNT);
    for p in a[1].as_array().into_iter().flatten() {
        let roll = f(&p[2]);
        rc::turn_on_condition_flag(&mut store, f(&p[0]), p[1].as_u64().unwrap_or(0) as usize, &mut || roll);
    }
    let mut df = DfRandom::default();
    df.srand(a[2].as_i64().unwrap_or(0));
    let mut x = Xs128::new(f(&a[3]) as i32);
    let mut rolls = || x.next();
    let mut refreshes = 0;
    let mut trace = Vec::new();
    for op in a[4].as_array().into_iter().flatten() {
        let op = op.as_str().unwrap_or_default();
        let mut rumors = Vec::new();
        let mill = op != "nomill";
        let mut w = power::Walk {
            rolls: &mut rolls,
            dfrandom: &mut df,
            rumors: if mill { Some(&mut rumors) } else { None },
            refreshes: 0,
        };
        let out = match op {
            "boot" => {
                power::bootstrap_region_power(&mut d, &mut w, Some(&mut store));
                Value::Null
            }
            "false" => walked(power::region_power_update(&mut d, &mut w, false, None)),
            "nostore" => walked(power::region_power_update(&mut d, &mut w, true, None)),
            _ => walked(power::region_power_update(&mut d, &mut w, true, Some(&mut store))),
        };
        refreshes += w.refreshes;
        trace.push(json!([out, dict_json(&d), rc::snapshot_region_conditions(&store), rumors, refreshes]));
    }
    Value::Array(trace)
}

fn walked(w: power::Walked) -> Value {
    json!({ "walked": w.walked, "changed": w.changed })
}

fn relations(a: &[Value]) -> Value {
    let d = fr::FactionDict::from_list(serde_json::from_value(a[0].clone()).unwrap_or_default());
    let pairs = a[1].as_array().cloned().unwrap_or_default();
    Value::Array(
        pairs
            .iter()
            .map(|p| {
                let (x, y) = (p[0].as_i64().unwrap_or(0), p[1].as_i64().unwrap_or(0));
                json!([
                    fr::relation(&d, x, y),
                    fr::is_related(&d, x, y),
                    fr::common_allies_and_enemies(&d, x, y),
                    fr::is_potential_war_enemy(&d, x, y),
                    fr::is_ally(&d, x, y),
                    fr::is_enemy(&d, x, y),
                ])
            })
            .collect(),
    )
}

fn mutations(a: &[Value]) -> Value {
    let mut d = fr::FactionDict::from_list(serde_json::from_value(a[0].clone()).unwrap_or_default());
    let mut oks = Vec::new();
    for m in a[1].as_array().into_iter().flatten() {
        let (x, at, y) = (m[1].as_i64().unwrap_or(0), m[2].as_i64().unwrap_or(0), m[3].as_i64().unwrap_or(0));
        oks.push(match m[0].as_str().unwrap_or_default() {
            "sa" => fr::start_faction_allies(&mut d, x, at, y),
            "ea" => fr::end_faction_allies(&mut d, x, y),
            "se" => fr::start_faction_enemies(&mut d, x, at, y),
            _ => fr::end_faction_enemies(&mut d, x, y),
        });
    }
    json!([oks, dict_json(&d)])
}

fn tables() -> Value {
    let flags: serde_json::Map<String, Value> =
        rc::REGION_FLAGS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    json!({
        "flags": flags,
        "groups": rc::FLAGS_TO_FLAGS2,
        "min": rc::CONDITION_VALUE_MIN.iter().map(|x| n(*x)).collect::<Vec<_>>(),
        "max": rc::CONDITION_VALUE_MAX.iter().map(|x| n(*x)).collect::<Vec<_>>(),
        "count": rc::REGION_COUNT,
        "temples": dfo_assets::maps::REGION_TEMPLES.to_vec(),
        "names": dfo_assets::maps::REGION_NAMES.to_vec(),
    })
}

fn port(func: &str, a: &[Value]) -> Option<Result<Value, String>> {
    let out = match func {
        "tables" => tables(),
        "conditions" => conditions(a),
        "restoreRegionConditions" => {
            rc::snapshot_region_conditions(&rc::restore_region_conditions(&a[0], a[1].as_u64().unwrap_or(0) as usize))
        }
        "hubClaim" => hubs::hub_claim(&a[0], a[1].as_str().unwrap_or_default())
            .map_or(Value::Null, |c| Value::Array(c.iter().map(|x| n(*x)).collect())),
        "outranks" => {
            let v = |x: &Value| x.as_array().map(|a| a.iter().map(f).collect::<Vec<_>>()).unwrap_or_default();
            json!(hubs::outranks(&v(&a[0]), &v(&a[1])))
        }
        "settlementRank" => n(hubs::settlement_rank((!is_undef(&a[0])).then_some(&a[0]))),
        "pickRegionHubs" => hubs_json(&hubs_of(&a[0], a[1] == json!(true))),
        "hubTitle" => json!(hubs::hub_title(&a[0])),
        "hubMapWord" => json!(hubs::hub_map_word(&a[0])),
        "hubArrivalLine" => json!(hubs::hub_arrival_line(&a[0])),
        "hubLookups" => {
            let h = hubs_of(&a[0], false);
            let ids: Vec<Value> = a[1].as_array().cloned().unwrap_or_default();
            let at: Vec<Value> = ids
                .iter()
                .map(|m| {
                    // JSON has no Infinity; the JS answers null for it, as for undefined.
                    let m = match m {
                        Value::String(s) if s == "Inf" => Value::Null,
                        _ if is_undef(m) => Value::Null,
                        _ => m.clone(),
                    };
                    hubs::hub_at_map_id(&h, &m).cloned().unwrap_or(Value::Null)
                })
                .collect();
            let regs: Vec<Value> = a[2]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| hubs::hub_of_region(&h, r.as_i64().unwrap_or(-1)).cloned().unwrap_or(Value::Null))
                .collect();
            json!([at, regs])
        }
        "provinceHubRegions" => json!(market::province_hub_regions()),
        "provinceHubs" => {
            let all = a[0].as_array().cloned().unwrap_or_default();
            Value::Array(
                a[1].as_array()
                    .into_iter()
                    .flatten()
                    .map(|ask| {
                        let k = (ask[2].as_u64().unwrap_or(0) as usize).min(all.len());
                        market::province_hub_of(f(&ask[0]), seats_of(&ask[1]).as_ref(), Some(&all[..k]))
                            .unwrap_or(Value::Null)
                    })
                    .collect(),
            )
        }
        "provinceHubOf" => {
            market::province_hub_of(f(&a[0]), seats_of(&a[1]).as_ref(), rows(&a[2])).unwrap_or(Value::Null)
        }
        "marketHubsOf" => {
            let h = hubs_of(&a[0], false);
            market::market_hubs_of(Some(&h), seats_of(&a[1]).as_ref(), rows(&a[2]))
        }
        "regionClockOk" => json!(clock::region_clock_ok(a[0].as_f64())),
        "regionClockDue" => {
            let res: Vec<Option<f64>> = a[0].as_array().into_iter().flatten().map(Value::as_f64).collect();
            let (due, cursor) = clock::region_clock_due(&res, num_arg(&a[1]));
            json!([due.iter().map(|x| n(*x)).collect::<Vec<_>>(), n(cursor)])
        }
        "halvedToward0" => n(clock::halved_toward0(num_arg(&a[0]), num_arg(&a[1]))),
        "regionImpulse" => n(clock::region_impulse(num_arg(&a[0]))),
        "regionHalvings" => n(clock::region_halvings(f(&a[0]), f(&a[1]))),
        "regionProsperityAt" => n(clock::region_prosperity_at(num_arg(&a[0]), f(&a[1]), f(&a[2]))),
        "regionProsperityStep" => n(clock::region_prosperity_step(num_arg(&a[0]), f(&a[1]), num_arg(&a[2]))),
        "regionProsperityStepTo" => {
            let table: Option<Vec<f64>> = a[3].as_array().map(|t| t.iter().map(f).collect());
            let imp = table.map(|t| move |k: f64| t[((k % 7.0 + 7.0) % 7.0) as usize]);
            let imp_ref = imp.as_ref().map(|g| g as &dyn Fn(f64) -> f64);
            n(clock::region_prosperity_step_to(num_arg(&a[0]), f(&a[1]), f(&a[2]), imp_ref))
        }
        "regionTermOf" => n(clock::region_term_of(num_arg(&a[0]))),
        "power" => power_walk(a),
        "relations" => relations(a),
        "permanentWar" => {
            let fac = |v: &Value| fr::Faction {
                region: v["region"].as_i64().unwrap_or(-1),
                faction_type: v["type"].as_i64().unwrap_or(-1),
                ..Default::default()
            };
            json!(fr::is_enemy_state_permanent_until_war_over(&fac(&a[0]), &fac(&a[1])))
        }
        "mutations" => mutations(a),
        _ => return None,
    };
    Some(Ok(out))
}

fn first_diff(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| first_diff(&format!("{path}[{i}]"), p, q))
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().find_map(|(k, p)| first_diff(&format!("{path}.{k}"), p, y.get(k).unwrap_or(&Value::Null)))
        }
        _ if common::same(a, b) => None,
        _ => Some(format!("{path}: {} vs {}", short(a), short(b))),
    }
}

fn short(v: &Value) -> String {
    let s = v.to_string();
    if s.len() > 300 {
        format!("{}...", &s[..300])
    } else {
        s
    }
}

#[test]
fn region_matches_js() {
    let cases = common::load("region");
    let mut i = 0;
    common::run("region", |func, a| {
        let a: Vec<Value> = a.iter().map(strip_undef).collect();
        let got = port(func, &a);
        if let (Some(Ok(g)), Ok(w)) = (&got, &cases[i].out) {
            if let Some(d) = first_diff("", g, w) {
                eprintln!("DIFF #{i} {func}: {d}");
            }
        }
        i += 1;
        got
    });
}

#[test]
fn provinces_past_the_bay_have_hubs_and_borders() {
    assert_eq!(market::province_hub_regions(), (62..=70).collect::<Vec<_>>());
    assert!(fr::is_province_region(70) && !fr::is_province_region(61) && !fr::is_province_region(71));
    assert!(fr::province_regions_border(70, 63) && !fr::province_regions_border(66, 62));
    assert!(clock::region_clock_ok(Some(70.0)) && !clock::region_clock_ok(Some(71.0)));
}
