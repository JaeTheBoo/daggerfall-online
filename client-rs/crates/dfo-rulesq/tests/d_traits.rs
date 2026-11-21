//! src/scenes/foeTraitsHost.js strikeTraits and traitsFrame against the JS (conformance/dfo-rulesq/d_traits.mjs). The
//! cases share one clock and one taught list, as the JS module does: they run in order.
mod common;

use common::{check, f, num};
use dfo_items::rri::Rri;
use dfo_rulesf::systems::boss_traits::{BlowKind, BossClock, BossFoe, Taught};
use dfo_rulesq::foe_traits::{strike_traits, traits_frame, FrameFoe};
use serde_json::{json, Value};

fn blow_kind<'a>(kind: &'a str, element: &Value) -> BlowKind<'a> {
    match kind {
        "melee" => BlowKind::Melee,
        "arrow" => BlowKind::Arrow,
        "spell" => BlowKind::Spell(element.as_f64().filter(|x| x.fract() == 0.0).map(|x| x as i64)),
        other => BlowKind::Other(other),
    }
}

fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

#[test]
fn d_traits() {
    let rri = Rri::default();
    let mut clock = BossClock::default();
    let mut taught = Taught::default();
    check("d_traits.json", 30, |name, args| {
        assert_eq!(name, "script");
        let spec = args[0].as_array().unwrap();
        let mut foes: Vec<(bool, String, BossFoe)> = spec
            .iter()
            .map(|s| {
                let mut e = BossFoe { max_health: 100.0, ..BossFoe::default() };
                let traits: Vec<&str> = s[2].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
                e.boss_traits = traits
                    .iter()
                    .map(|t| *dfo_trades::hunt::mark::BOSS_TRAITS.iter().find(|x| *x == t).unwrap())
                    .collect();
                (s[0] == true, s[1].as_str().unwrap().to_string(), e)
            })
            .collect();
        let mut out = Vec::new();
        for op in args[1].as_array().unwrap() {
            if op[0] == "strike" {
                let i = op[1].as_u64().unwrap() as usize;
                let e = &mut foes[i].2;
                e.boss_wrath_from = op[7].as_f64();
                e.boss_fought_s = op[8].as_f64();
                let mut thorns = Vec::new();
                let s = strike_traits(
                    e,
                    f(&op[2]),
                    blow_kind(op[3].as_str().unwrap(), &op[5]),
                    (!op[4].is_null()).then_some(&op[4]),
                    op[6] == true,
                    &rri,
                    &mut taught,
                    &mut |n| thorns.push(num(n)),
                );
                out.push(json!([num(s.damage), thorns, s.lines]));
            } else {
                let mut ff: Vec<FrameFoe> = foes
                    .iter_mut()
                    .map(|(dead, name, e)| FrameFoe { dead: *dead, entity: e, name: name.as_str() })
                    .collect();
                let said = traits_frame(&mut clock, f(&op[1]), &mut ff, op[3] == true, f(&op[2]));
                let state: Vec<Value> =
                    foes.iter().map(|(_, _, e)| json!([e.boss_wrath, opt(e.boss_wrath_from)])).collect();
                out.push(json!([num(clock.s()), said, state]));
            }
        }
        Value::Array(out)
    });
}
