//! The captain's ledger's rules against the JS: conformance/fixtures/sysb/naval_ledger.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::captain_ledger::*;
use serde_json::{json, Value};

fn rank_json(r: CrownRank) -> Value {
    json!({ "rank": r.rank, "at": num(r.at), "key": r.key, "title": r.title })
}

#[test]
fn naval_ledger_matches_js() {
    check("naval_ledger.json", 300, |name, a| match name {
        "crownRankOf" => rank_json(crown_rank_of(f(&a[0]))),
        "nextRankOf" => {
            next_rank_of(f(&a[0])).map_or(Value::Null, |(r, w)| json!({ "rank": rank_json(r), "wanting": num(w) }))
        }
        "perksOf" => {
            let p = perks_of(f(&a[0]), f(&a[1]));
            json!({ "yard": p.yard, "pay": p.pay, "offers": p.offers, "marque": p.marque, "admiralty": p.admiralty, "seasoned": p.seasoned, "relief": p.relief })
        }
        "standingFor" => {
            num(standing_for(a[0].as_str().unwrap(), a[1].as_str(), a[2].as_f64(), a[3].as_bool().unwrap()))
        }
        "restoreSeason" => restore_season(&a[0]).unwrap_or(Value::Null),
        "wayOutOf" => {
            way_out_of(f(&a[0]), f(&a[1])).map_or(Value::Null, |(x, y)| json!({ "px": num(x), "py": num(y) }))
        }
        "restoreDeparted" => restore_departed(&a[0], f(&a[1])).unwrap_or(Value::Null),
        "newLog" => new_log(),
        "newEther" => new_ether(),
        "leagueWords" => json!(league_words(f(&a[0]))),
        "logLines" => json!(log_lines(&a[0]).into_iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>()),
        _ => panic!("unknown case {name}"),
    });
}
