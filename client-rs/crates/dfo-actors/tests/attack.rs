//! Holds `dfo_actors::enemy::attack` to src/characters/enemy/enemyAttack.js and src/characters/enemy/enemyCasting.js: replays conformance/actors/attack.mjs.

mod common;
use common::*;
use dfo_actors::enemy::attack::*;

#[test]
fn attack_rules_match_js() {
    let mut spells_seen = 0;
    for c in load("attack") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "timer" => check("timer", reset_melee_timer(n(&a[0]), n(&a[1]), n(&a[2])), r),
            "roll" => assert_eq!(attack_roll_passes(n(&a[0]), n(&a[1]) as u32), r.as_bool().unwrap(), "roll {a}"),
            "spell" => {
                let magicka = (!a[0].is_null()).then(|| n(&a[0]));
                let kinds: Vec<f64> = a[1].as_array().unwrap().iter().map(n).collect();
                let on: Vec<bool> = a[2].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).collect();
                let veto = |i: usize| on[i];
                let roll = n(&a[3]);
                let idx = |v: &Value| v.as_u64().map(|i| i as usize);
                assert_eq!(pick_ranged_spell(magicka, &kinds, roll, &veto), idx(&r["ranged"]), "ranged {a}");
                assert_eq!(pick_touch_spell(magicka, &kinds, roll, &veto), idx(&r["touch"]), "touch {a}");
                assert_eq!(has_ranged_spell(magicka, &kinds), r["hasRanged"].as_bool().unwrap(), "hasRanged {a}");
                assert_eq!(has_magicka_to_cast(magicka), r["hasMagicka"].as_bool().unwrap(), "hasMagicka {a}");
                spells_seen += r["ranged"].is_number() as usize;
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(spells_seen > 50);
}
