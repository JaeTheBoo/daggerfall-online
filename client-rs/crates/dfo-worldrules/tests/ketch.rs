//! The Sky Ketch's kept record and its PVS against the JS: conformance/fixtures/wrules/ketch.json
//! (src/world/ketch/ketchStates.js).

mod common;

use common::{check, f, num};
use dfo_worldrules::ketch::{
    hammer_phase, hazard_state, ketch_states_of, lift_y_at, pvs_groups_at, pvs_view_of, KetchStates, KT_PVS_DOORS,
};
use serde_json::{json, Value};

fn nums(xs: &[f64]) -> Vec<Value> {
    xs.iter().map(|x| num(*x)).collect()
}

fn record(r: &KetchStates) -> Value {
    json!({
        "ship": r.ship, "sg": num(r.sg), "sga": num(r.sga), "n": num(r.n),
        "cradles": nums(&r.cradles), "bcradles": nums(&r.bcradles), "sockets": r.sockets,
        "loose": nums(&r.loose), "looseN": r.loose_n, "carried": num(r.carried), "banked": num(r.banked),
        "need": num(r.need), "appetite": num(r.appetite), "wakeAge": num(r.wake_age),
        "lift": { "y": num(r.lift.y), "phase": num(r.lift.phase), "part": r.lift.part, "runs": r.lift.runs,
            "gateHold": r.lift.gate_hold, "gateTop": r.lift.gate_top },
        "hammers": nums(&r.hammers), "steam": nums(&r.steam), "arcs": nums(&r.arcs), "pourAt": num(r.pour_at),
        "wave": num(r.wave), "waveAt": num(r.wave_at), "waveGap": num(r.wave_gap),
        "secWarn": nums(&r.sec_warn), "secGone": r.sec_gone, "secBack": nums(&r.sec_back),
        "resonators": r.resonators, "discordAt": num(r.discord_at), "songAt": num(r.song_at),
        "forks": nums(&r.forks), "forksN": r.forks_n, "stunFrom": num(r.stun_from), "stunUntil": num(r.stun_until),
        "turnUntil": num(r.turn_until), "ends": num(r.ends), "fellAt": num(r.fell_at), "lostAt": num(r.lost_at),
        "crew": num(r.crew), "chest": num(r.chest),
    })
}

#[test]
fn ketch_matches_js() {
    check("ketch.json", 250, |name, a| match name {
        "liftYAt" => json!([num(lift_y_at(f(&a[0]), true)), num(lift_y_at(f(&a[0]), false))]),
        "hammerPhase" => num(hammer_phase(f(&a[0]), f(&a[1]))),
        "hazardState" => {
            let s = hazard_state(a[0].as_bool().unwrap(), f(&a[1]), f(&a[2]));
            json!({ "live": s.live, "warn": s.warn, "k": num(s.k) })
        }
        "ketchStatesOf" => {
            let mut rec = KetchStates::default();
            let owed = (!a[1].is_null()).then(|| f(&a[1]));
            let frames: Vec<Value> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|fr| {
                    let v = (!fr[0].is_null()).then_some(&fr[0]);
                    ketch_states_of(v, f(&fr[1]), f(&fr[2]), owed, &mut rec);
                    record(&rec)
                })
                .collect();
            json!(frames)
        }
        "doors" => json!(KT_PVS_DOORS
            .iter()
            .map(|d| json!({ "at": nums(&d.at), "join": d.join, "r": num(d.r) }))
            .collect::<Vec<_>>()),
        "pvsViewOf" => json!(pvs_view_of(a[0].as_str())),
        "pvsGroupsAt" => {
            let zones: Vec<(f64, f64, f64, Option<String>)> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|z| (f(&z[0]), f(&z[1]), f(&z[2]), z[3].as_str().map(String::from)))
                .collect();
            let zone_at = |x: f64, y: f64, z: f64| {
                zones
                    .iter()
                    .find(|q| q.0 == x && q.1 == y && q.2 == z)
                    .map(|q| q.3.clone())
                    .unwrap_or_else(|| panic!("no zone asked at {x},{y},{z}"))
            };
            let p = [f(&a[0][0]), f(&a[0][1]), f(&a[0][2])];
            let (view, groups) = pvs_groups_at(p, a[1].as_str(), &zone_at);
            json!({ "view": view, "groups": groups })
        }
        _ => panic!("unknown case {name}"),
    });
}
