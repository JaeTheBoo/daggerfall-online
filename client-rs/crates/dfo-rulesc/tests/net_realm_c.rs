//! The realm's small page laws, third part, against the JS: conformance/fixtures/rulesc/net_realm_c.json.

mod common;
mod netkit;

use dfo_rulesc::net::raise_word::{raise_word, RaiseWord};
use dfo_rulesc::net::realm::{gift_book as gb, made_book as mb, served_piece_law as sp, spoil_book as sb};
use dfo_rulesc::net::sea::season as ss;
use dfo_rulesc::net::step_say::{self as sl, StepSay};
use netkit::{a, f};
use serde_json::{json, Value};

fn rows(v: &Value) -> Vec<sb::KillRow> {
    v.as_array().map(|a| a.iter().map(|r| [0, 1, 2, 3].map(|i| common::f(&r[i]))).collect()).unwrap_or_default()
}

fn gifts() -> Value {
    let t: serde_json::Map<String, Value> = gb::GIFT_TEMPLATES.iter().map(|(k, v)| ((*k).into(), json!(v))).collect();
    let g: serde_json::Map<String, Value> = gb::GIFTS
        .iter()
        .map(|g| {
            let mut o = json!({ "mark": g.mark, "at": g.at });
            if g.picks {
                o["picks"] = json!(true);
            }
            (g.name.into(), o)
        })
        .collect();
    json!([gb::GIFT_KIND, gb::GIFT_GROUP, t, g])
}

#[test]
fn realm_c() {
    common::check("net_realm_c.json", 2500, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!({
                "gift": gifts(),
                "made": mb::MADE_SPENT_MAX,
                "served": [sp::SERVED_PIECE_KINDS, sp::IDENTIFY_PIECES_MOST, sp::SOUL_KIND_MAX],
                "spoil": [sb::SPOIL_ROLL_KIND, sb::SPOIL_POOLS, sb::SPOIL_EARNED, sb::SPOIL_RECEIPT_MAX, sb::SPOIL_OPEN_MAX,
                    sb::SPOIL_DONE_MAX, sb::SPOIL_SLOTS_MAX, sb::SPOIL_LEVEL_MOST, sb::SPOIL_KILL_MARK, sb::SPOIL_KILL_ROWS_MAX,
                    sb::ERRAND_ROWS_MAX],
                "kills": [sb::EARNED_DAYS_BACK, sb::EARNED_DAYS_AHEAD, sb::game_days_per_week()],
                "sea": [ss::SEA_DEEPEST_MAX, ss::SEA_SEASON_ROWS, ss::SEA_SEASON_LAST_ROWS],
                "step": [sl::STEP_PACE_MAX, sl::STEP_UNITS_PER_M, sl::STEP_PLACED_MAX, sl::STEP_SAY_MS],
            }),
            "madeBookOf" => json!(mb::made_book_of(a(args, 0))),
            "madeSpentIn" => {
                let b = a(args, 0)
                    .filter(|b| b.get("s").and_then(Value::as_array).is_some_and(|s| s.iter().all(Value::is_array)));
                json!(mb::made_spent_in(b, &args[1]))
            }
            "madeUnderFloor" => json!(mb::made_under_floor(a(args, 0), f(args, 1))),
            "madeSpent" => mb::made_spent(a(args, 0).filter(|v| !v.is_null()), &args[1], &args[2]),
            "servedPieceValid" => json!(sp::served_piece_valid(a(args, 0))),
            "servedPiecesAdded" => {
                let mut t = args[0].clone();
                let n = sp::served_pieces_added(&mut t, a(args, 1).filter(|v| !v.is_null()));
                json!({ "n": n, "target": t })
            }
            "spoilBookOf" => json!(sb::spoil_book_of(a(args, 0))),
            "killDayAt" => common::num(sb::kill_day_at(f(args, 0))),
            "killRowsLive" => json!(sb::kill_rows_live(&rows(&args[0]), f(args, 1))),
            "killRowsHeard" => {
                let kills = args[1].as_array().cloned().unwrap_or_default();
                json!(sb::kill_rows_heard(&rows(&args[0]), &kills, f(args, 2)))
            }
            "killRowsSpent" => json!(sb::kill_rows_spent(&rows(&args[0]), a(args, 1))),
            "seaSeasonOfDay" => common::num(ss::sea_season_of_day(a(args, 0))),
            "readSeaSeasonBoard" => json!(ss::read_sea_season_board(a(args, 0))),
            "stepSaidOf" => sl::step_said_of(a(args, 0), a(args, 1)),
            "stepScript" => {
                let mut s = StepSay::default();
                let outs: Vec<Value> = args[0]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|op| {
                        let now = common::f(&op[1]);
                        if op[0] == "placed" {
                            s.body_placed(now);
                            Value::Null
                        } else {
                            // setTimeScale holds the scale to 100 at most, the pace's own bound, so a raw scale says the same
                            s.step_words(now, common::f(&op[2]))
                        }
                    })
                    .collect();
                json!(outs)
            }
            "raiseWord" => {
                let room = args[0].as_str();
                let said = args[1].as_str().and_then(|to| raise_word(room, to)).map(|w| match w {
                    RaiseWord::Sd(to) => json!(["sd", to]),
                    RaiseWord::Eg(to) => json!(["eg", "rz", { "to": to }]),
                    RaiseWord::Ketch(to) => json!(["ketch", "rz", { "to": to }]),
                });
                json!({ "ok": said.is_some(), "said": said })
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
