//! The captain's ledger, against the JS (conformance/dfo-rulesn/l_ledger.mjs): each case is a script of the ledger's
//! doors, every answer compared, and the save compared at the end.
mod common;

use common::{cases, num, same, tagged};
use dfo_rulesn::ledger::{CaptainLedger, ContractMoves, JsMap, RankChange};
use dfo_sysb::naval::captain_ledger::CrownRank;
use serde_json::{json, Map, Value};

/// A number argument: a JSON number or a tagged one; anything else reads as no number (NaN).
fn n(v: Option<&Value>) -> f64 {
    v.and_then(|v| v.as_f64().or_else(|| tagged(v))).unwrap_or(f64::NAN)
}
fn rank(r: &CrownRank) -> Value {
    json!({ "rank": r.rank, "at": num(r.at), "key": r.key, "title": r.title })
}
fn change(c: &RankChange) -> Value {
    json!({ "crown": c.crown, "from": rank(&c.from), "to": rank(&c.to) })
}
fn changes(v: &[RankChange]) -> Value {
    Value::Array(v.iter().map(change).collect())
}
fn book(m: &JsMap<f64>) -> Value {
    Value::Object(m.list().into_iter().map(|(k, v)| (k, json!(v))).collect::<Map<_, _>>())
}
fn moves(m: &ContractMoves) -> Value {
    json!({ "done": m.done, "failed": m.failed, "moved": m.moved, "voided": m.voided })
}
fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, |x| json!(x))
}

fn run(led: &mut CaptainLedger, name: &str, a: &[Value]) -> Value {
    let arg = |i: usize| a.get(i).unwrap_or(&Value::Null);
    match name {
        "deed" => changes(&led.deed(arg(0).as_str().unwrap_or(""), arg(1), arg(2))),
        "regard" => led.regard(arg(0), n(a.get(1))).map_or(Value::Null, |c| change(&c)),
        "note" => {
            led.note(arg(0), a.get(1).map(|v| n(Some(v))));
            Value::Null
        }
        "sailed" => {
            led.sailed(n(a.first()));
            Value::Null
        }
        "deepest" => {
            led.deepest(n(a.first()), n(a.get(1)));
            Value::Null
        }
        "prize" => {
            led.prize(a.first(), n(a.get(1)));
            Value::Null
        }
        "takeRankChanges" => changes(&led.take_rank_changes()),
        "marque" => led.marque(n(a.first())).map_or(Value::Null, |(c, u)| json!({ "crown": c, "until": u })),
        "setMarque" => {
            led.set_marque(arg(0), n(a.get(1)));
            Value::Null
        }
        "tearMarque" => led.tear_marque().map_or(Value::Null, |(c, u)| json!({ "crown": c, "until": u })),
        "contracts" => json!(led.contracts()),
        "taken" => json!(led.taken()),
        "holdContract" => json!(led.hold_contract(arg(0))),
        "contractEvent" => moves(&led.contract_event(arg(0))),
        "expireContracts" => json!(led.expire_contracts(n(a.first()))),
        "abandonContract" => led.abandon_contract(a.first()).unwrap_or(Value::Null),
        "charts" => json!(led.charts()),
        "markChart" => json!(led.mark_chart(arg(0))),
        "raiseChart" => led.raise_chart(a.first()).unwrap_or(Value::Null),
        "wasRaised" => json!(led.was_raised(arg(0))),
        "dealtAt" => {
            let (b, s) = led.dealt_at(arg(0), n(a.get(1)));
            json!({ "bought": book(&b), "sold": book(&s) })
        }
        "deal" => {
            led.deal(arg(0), n(a.get(1)), arg(2), n(a.get(3)), arg(4));
            Value::Null
        }
        "chartIsle" => json!(led.chart_isle(arg(0))),
        "isCharted" => json!(led.is_charted(arg(0))),
        "charted" => json!(led.charted()),
        "chartedCount" => json!(led.charted_count()),
        "endLegend" => {
            led.end_legend(arg(0), n(a.get(1)));
            Value::Null
        }
        "legendDay" => opt(led.legend_day(arg(0))),
        "endFleet" => json!(led.end_fleet(n(a.first()))),
        "fleetEnded" => json!(led.fleet_ended(n(a.first()))),
        "haulWrack" => json!(led.haul_wrack(arg(0))),
        "wrackHauled" => json!(led.wrack_hauled(arg(0))),
        "gathered" => {
            led.gathered(arg(0), n(a.get(1)));
            Value::Null
        }
        "gatheredDay" => opt(led.gathered_day(arg(0))),
        "setCrossedFrom" => {
            led.set_crossed_from(arg(0));
            Value::Null
        }
        "crossedFrom" => led.crossed_from().map_or(Value::Null, |(px, py)| json!({ "px": px, "py": py })),
        "crossed" => {
            led.crossed();
            Value::Null
        }
        "hearLegend" => {
            led.hear_legend(arg(0));
            Value::Null
        }
        "heard" => json!(led.heard()),
        "crossings" => json!(led.crossings()),
        "season" => led.season().map_or(Value::Null, |[n, d, l]| json!({ "n": n, "deepest": d, "legends": l })),
        "captain" => {
            let c = led.captain();
            json!({ "xp": c.xp, "level": c.level, "points": c.points, "next": opt(c.next) })
        }
        "tree" => json!(led.tree()),
        "setTree" => json!(led.set_tree(arg(0))),
        "stats" => Value::Object(led.stats().into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "crowns" => Value::Array(
            led.crowns()
                .iter()
                .map(|c| {
                    json!({
                        "crown": c.crown, "ruler": c.ruler, "standing": c.standing, "rank": rank(&c.rank),
                        "next": c.next.map_or(Value::Null, |(r, w)| json!({ "rank": rank(&r), "wanting": w })),
                    })
                })
                .collect(),
        ),
        "log" => led.log().clone(),
        "standing" => json!(led.standing(arg(0))),
        "rank" => rank(&led.rank(arg(0))),
        "save" => led.get_save_data(),
        "newSave" => CaptainLedger::new_save_data(),
        "restore" => {
            led.restore_save_data(arg(0));
            Value::Null
        }
        other => panic!("no door {other}"),
    }
}

#[test]
fn ledger_matches_js() {
    let all = cases("l_ledger.json");
    assert!(all.len() >= 80, "{} scripts", all.len());
    let mut failed = Vec::new();
    for (k, case) in all.iter().enumerate() {
        let script = case[1].as_array().unwrap();
        let answers = case[2].as_array().unwrap();
        let mut led = CaptainLedger::new();
        for (i, op) in script.iter().enumerate() {
            let name = op[0].as_str().unwrap();
            let got = run(&mut led, name, op[1].as_array().unwrap());
            if !same(&got, &answers[i]) {
                failed.push(format!("script {k} op {i} {name} {}\n  js   {}\n  rust {got}", op[1], answers[i]));
                break;
            }
        }
        let save = led.get_save_data();
        if !same(&save, answers.last().unwrap()) && failed.len() < 5 {
            failed.push(format!("script {k} save\n  js   {}\n  rust {save}", answers.last().unwrap()));
        }
    }
    assert!(
        failed.is_empty(),
        "{} scripts differ:\n{}",
        failed.len(),
        failed.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
    );
}
