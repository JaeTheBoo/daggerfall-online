//! The King's Gambit panel's rules against the JS: conformance/fixtures/scenerules/ui_gambit.json.

mod common;

use common::{check, f};
use dfo_arena::gambit::law::GambitState;
use dfo_arena::gambit::patrons::GAMBIT_TIERS;
use dfo_scenerules::ui::top::gambit_table_hud::{
    board_cursor_step, gambit_board_key, grid_order, info_box, range_cells, stake_picks, tier_step, unit_card_id,
    InfoAsk, InfoBox, StakeWhy,
};
use serde_json::{json, Value};

fn state(v: &Value) -> GambitState {
    serde_json::from_value(v.clone()).unwrap()
}

fn boxed(b: Option<InfoBox>, crowns: &Value) -> Value {
    match b {
        None => Value::Null,
        Some(InfoBox::Piece { id, card, crown_side, .. }) => json!({
            "kind": "piece", "id": id, "card": card,
            "crown": crown_side.map(|s| crowns[s as usize].clone()),
        }),
        Some(InfoBox::Cell { col, row, .. }) => json!({ "kind": "cell", "col": col, "row": row }),
    }
}

#[test]
fn ui_gambit_matches_js() {
    check("ui_gambit.json", 140, |name, a| match name {
        "unitCardId" => json!(unit_card_id(f(&a[0]) as i64)),
        "tierStep" => json!(tier_step(a[0].as_str().unwrap())),
        "gridOrder" => {
            let names = a[0].clone();
            json!(grid_order(&|id| names[id.to_string()].as_str().unwrap().to_string()))
        }
        "stakePicks" => {
            let tier = &GAMBIT_TIERS[f(&a[0]) as usize];
            json!(stake_picks(tier, f(&a[1]), f(&a[2]), a[3].as_f64())
                .into_iter()
                .map(|p| json!({
                    "m": p.m, "gold": p.gold, "chosen": p.chosen, "enabled": p.why.is_none(),
                    "why": p.why.map(|w| if w == StakeWhy::Purse { "purse" } else { "night" }),
                }))
                .collect::<Vec<_>>())
        }
        "rangeCells" => {
            let st = state(&a[0]);
            let p = st.pieces.iter().find(|p| p.id == f(&a[1]) as i64).unwrap();
            json!(range_cells(&st, p))
        }
        "infoPiece" => boxed(info_box(&state(&a[0]), InfoAsk::Piece(f(&a[1]) as i64)), &a[2]),
        "infoCell" => boxed(info_box(&state(&a[0]), InfoAsk::Cell(f(&a[1][0]) as i64, f(&a[1][1]) as i64)), &a[2]),
        "boardKey" => json!(gambit_board_key(a[0].as_str().unwrap())),
        "cursorStep" => json!(board_cursor_step([f(&a[0][0]) as i64, f(&a[0][1]) as i64], a[1].as_str().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
