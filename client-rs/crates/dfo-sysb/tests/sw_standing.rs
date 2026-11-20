//! The standing with the law against the JS: conformance/fixtures/sysb/sw_standing.json.

mod common;

use std::collections::BTreeMap;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::standing::{self as st, RegionCondition, Standing};
use dfo_travel::clock::SkyLaw;

fn script(sky_on: bool, ops: &[Value]) -> Value {
    let law = SkyLaw::default();
    let sky = sky_on.then_some(&law);
    let mut conds: Vec<Option<RegionCondition>> = vec![None; 70];
    for i in [0, 1, 17, 61, 69] {
        conds[i] = Some(RegionCondition { severe_punishment_flags: i32::from(i == 17), banished_until: None });
    }
    let mut rep: BTreeMap<String, f64> = [("1".to_string(), -30.0), ("61".to_string(), -12.0)].into();
    let mut s = Standing::default();
    let mut out = Vec::new();
    for o in ops {
        let (op, reg, own, world) = (o[0].as_str().unwrap(), f(&o[1]), f(&o[2]), f(&o[3]));
        let (v, crime, use_own) = (f(&o[4]), f(&o[5]), o[7] == json!(true));
        let from = (!o[6].is_null()).then(|| f(&o[6]));
        let k = (reg as usize).to_string();
        let r = rep.get(&k).copied().unwrap_or(0.0);
        let rc = conds.get_mut(reg as usize).and_then(Option::as_mut);
        let add = |p: f64, rep: &mut BTreeMap<String, f64>| {
            if p != 0.0 {
                *rep.entry(k.clone()).or_insert(0.0) += p;
            }
            num(p)
        };
        let a = match op {
            "banish" => json!(st::banish(rc, world, sky)),
            "lift" => {
                st::lift_banishment(rc);
                Value::Null
            }
            "isBanished" => json!(st::is_banished(rc, world, sky)),
            "left" => num(st::banishment_left(rc, world, sky)),
            "daysLeft" => num(st::banishment_days_left(rc, world, sky)),
            "pardonPrice" => num(s.pardon_price(reg)),
            "grantPardon" => {
                s.grant_pardon(rc, reg, own);
                Value::Null
            }
            "knownCriminal" => json!(st::known_criminal(r, rc, world, sky)),
            "challengeDue" => json!(s.challenge_due(r, rc, reg, own, world, sky)),
            "noteChallenge" => {
                s.note_challenge(reg, own);
                Value::Null
            }
            "grantGrace" => {
                s.grant_grace(reg, own);
                Value::Null
            }
            "patrolHalts" => json!(s.patrol_halts(r, rc, reg, own, world, sky)),
            "settle" => add(s.settle_challenge(r), &mut rep),
            "sentenceMends" => add(s.sentence_mends(r, reg, from, use_own.then_some(own)), &mut rep),
            "fine" => num(st::challenge_fine(r, rc, world, sky)),
            "warningDue" => json!(s.warning_due(r, rc, reg, crime, world, sky)),
            "noteWarning" => {
                s.note_warning(reg, own);
                Value::Null
            }
            "penancePrice" => num(s.penance_price(reg)),
            "penanceHelps" => json!(st::penance_helps(r)),
            "doPenance" => {
                let p = s.do_penance(r, reg);
                add(p, &mut rep)
            }
            "rewardContract" => add(st::reward_contract(r), &mut rep),
            _ => {
                rep.insert(k.clone(), v);
                Value::Null
            }
        };
        out.push(a);
    }
    let reps: serde_json::Map<String, Value> = rep.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
    let rcs: Vec<Value> = conds.iter().map(|c| c.map_or(Value::Null, |c| c.to_json())).collect();
    json!([out, s.snapshot(), reps, rcs])
}

#[test]
fn sw_standing_matches_js() {
    check("sw_standing.json", 9, |name, a| match name {
        "standingScript" => script(a[0] == json!(true), a[1].as_array().unwrap()),
        "restoreStanding" => Standing::restore(&a[0]).snapshot(),
        _ => panic!("unknown case {name}"),
    });
}
