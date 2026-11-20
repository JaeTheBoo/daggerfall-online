//! The Elite hall's fragment plans against the JS (`conformance/loot/hall-frag.mjs`): each plan and its draw count.

mod common;

use common::{check, f};
use dfo_loot::left::eg_hall::frag::{eg_frag_chamber, eg_frag_passage, eg_frag_shaft, eg_set_piece, eg_set_piece_of};
use dfo_loot::shared::seeded_rolls;
use serde_json::{json, Value};

fn law(v: &Value) -> Option<f64> {
    v.as_f64()
}

#[test]
fn hall_frag_matches_js() {
    check("hall-frag.json", 6000, |name, a| {
        let s = |k: usize| a[k].as_str().unwrap_or("");
        if name == "egSetPieceOf" {
            return eg_set_piece_of(f(&a[0]), s(1), f(&a[2]) as usize, f(&a[3])).map_or(Value::Null, Value::from);
        }
        let mut base = seeded_rolls(s(0));
        let mut n = 0u32;
        let mut r = || {
            n += 1;
            base()
        };
        let plan = match name {
            "egFragPassage" => eg_frag_passage(s(1), &mut r, f(&a[2]), law(&a[3])),
            "egFragChamber" => eg_frag_chamber(s(1), &mut r, f(&a[2]), law(&a[3])),
            "egFragShaft" => eg_frag_shaft(s(1), &mut r),
            "egSetPiece" => eg_set_piece(s(1), &mut r, a[2].as_bool().unwrap_or(false), law(&a[3])),
            _ => Value::Null,
        };
        json!({ "plan": plan, "n": n })
    });
}
