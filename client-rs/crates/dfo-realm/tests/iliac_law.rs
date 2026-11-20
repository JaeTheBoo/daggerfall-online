//! Iliac Hand's law held to the JS: `conformance/realm/iliac_law.mjs`.
mod common;

use common::{f, is_undef, n, Xs128};
use dfo_realm::iliac::cards::{self, Fx};
use dfo_realm::iliac::hand::{self, GameState};
use dfo_realm::iliac::patrons;
use dfo_realm::iliac::tanh::tanh;
use serde_json::{json, Value};

fn opt_str(s: Option<&str>) -> Value {
    s.map_or(Value::Null, |x| json!(x))
}

fn state_json(st: &GameState) -> Value {
    serde_json::to_value(st).unwrap()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// A whole game replayed from its seed and script, as the fixture traced it.
fn game(a: &[Value]) -> Value {
    let seed = f(&a[0]) as i32;
    let locations = (!is_undef(&a[2])).then_some(&a[2]);
    let script = a[3].as_array().cloned().unwrap_or_default();
    let mut r = Xs128::new(seed);
    let mut u = Xs128::new(seed.wrapping_add(7));
    let mut src = || r.next() * 4_294_967_296.0;
    let st = hand::new_game(&a[1], &mut src, locations);
    let mut trace = vec![st.as_ref().map_or(Value::Null, state_json)];
    let Some(mut st) = st else { return Value::Array(trace) };
    for step in &script {
        let p = step[1].as_u64().unwrap_or(0) as usize;
        match s(&step[0]) {
            "p" => {
                let plays = patrons::patron_plays(&st, p, s(&step[2]), f(&step[3]), &mut || u.next());
                let no = hand::commit_plays(&mut st, p, &plays);
                trace.push(json!([hand::plays_json(&plays), opt_str(no)]));
            }
            "j" => {
                let legal = hand::plays_json(&hand::legal_plays(&st, p));
                let no = hand::plays_refusal(Some(&st), p as f64, &step[2]);
                let c = hand::commit(&mut st, p as f64, &step[2]);
                trace.push(json!([legal, opt_str(no), opt_str(c)]));
            }
            "c" => {
                let legal = hand::plays_json(&hand::legal_plays(&st, p));
                let no = hand::plays_refusal(Some(&st), p as f64, &step[2]);
                let c = hand::commit(&mut st, p as f64, &step[2]);
                let again = hand::commit(&mut st, p as f64, &json!([]));
                trace.push(json!([legal, opt_str(no), opt_str(c), opt_str(again)]));
            }
            _ => {
                let order = hand::reveal_order(&st);
                let events = hand::reveal(&mut st);
                trace.push(json!([
                    order,
                    events,
                    hand::powers_json(&st),
                    hand::iliac_view(&st, f(&step[1])),
                    hand::iliac_view(&st, -1.0),
                    state_json(&st),
                ]));
                trace.push(Value::Array(hand::reveal(&mut st)));
            }
        }
    }
    trace.push(hand::result(&st));
    Value::Array(trace)
}

fn catalog() -> Value {
    let c = cards::catalog();
    json!({
        "tiers": c.tiers, "tags": c.tags, "emblems": c.emblems, "cards": c.cards,
        "locations": c.locations, "starter": c.starter, "words": c.words,
    })
}

#[test]
fn iliac_law_matches_js() {
    common::run("iliac_law", |func, a| {
        let out = match func {
            "catalog" => catalog(),
            "cardById" => a[0].as_str().and_then(cards::card_by_id).map_or(Value::Null, |c| json!(c)),
            "cardRules" => json!(cards::card_rules(&a[0])),
            "cardFlavor" => json!(cards::card_flavor(&a[0])),
            "fxText" => {
                let fx: Vec<Fx> = serde_json::from_value(a[0].clone()).expect("valid fx");
                json!(hand::fx_text(&fx, s(&a[1])))
            }
            "fxRefusal" => opt_str(hand::fx_refusal(&a[0], s(&a[1]))),
            "deckValid" => opt_str(hand::deck_valid(&a[0])),
            "game" => game(a),
            "newGameConst" => {
                let v = f(&a[1]);
                hand::new_game(&a[0], &mut || v, None).as_ref().map_or(Value::Null, state_json)
            }
            "iliacGrade" => json!(patrons::iliac_grade(if is_undef(&a[0]) { &Value::Null } else { &a[0] })),
            "seededUnit" => {
                let mut u = patrons::seeded_unit(f(&a[0]));
                Value::Array((0..20).map(|_| n(u())).collect())
            }
            "patronDeck" => json!(patrons::patron_deck(f(&a[0]), s(&a[1]), f(&a[2]))),
            "patronDeckSound" => json!(patrons::patron_deck_sound(&a[0], f(&a[1]))),
            "forfeitCard" => {
                let v = f(&a[1]);
                patrons::forfeit_card(&a[0], &mut || v)
            }
            "tanh" => n(tanh(f(&a[0]))),
            _ => return None,
        };
        Some(Ok(out))
    });
}

#[test]
fn tanh_edges() {
    assert!(tanh(-0.0).is_sign_negative());
    assert_eq!(tanh(30.0), 1.0);
    assert!(tanh(f64::NAN).is_nan());
}
