//! src/systems/passiveSpecials.js against the JS: conformance/fixtures/rulesf/c_passive_specials.json.

mod common;

use dfo_rulesf::systems::passive_specials::{self as p, PassiveHost, RoundIn};
use serde_json::{json, Value};

fn host(v: &Value) -> Option<PassiveHost> {
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    v.is_object().then(|| PassiveHost {
        now: v["now"].as_f64(),
        inside: b("inside"),
        in_prison: b("inPrison"),
        holy_place: b("holy"),
        swimming: b("swimming"),
        in_dungeon: b("dungeon"),
    })
}

#[test]
fn passive_specials_match_js() {
    common::check("c_passive_specials.json", 600, |name, a| match name {
        "flags" => {
            let h = host(&a[0]);
            let now = a[1].as_f64();
            json!([
                p::player_in_sunlight(h.as_ref(), now),
                p::player_in_darkness(h.as_ref(), now),
                p::player_in_holy_place(h.as_ref())
            ])
        }
        "bits" => {
            let b = common::f(&a[0]);
            json!([
                p::career_sun_damage(b),
                p::career_holy_damage(b),
                p::career_light_magery(b),
                p::career_darkness_magery(b)
            ])
        }
        "round" => {
            let h = host(&a[0]);
            let r = &a[1];
            let n = |k: &str| common::f(&r[k]);
            let input = RoundIn {
                now_minutes: n("nowMinutes"),
                clock_minutes: n("clockMinutes"),
                regeneration: n("regeneration"),
                bitfield: n("bitfield"),
                sun_averse: r["sunAverse"].as_bool().unwrap(),
                override_holy: r["overrideHoly"].as_bool().unwrap(),
                max_magicka_bare: n("bare"),
                online_mp: n("onlineMp"),
                enchant_max_magicka: n("enchant"),
            };
            let out = p::passive_specials_magic_round(&input, h.as_ref(), &mut |x| x);
            json!({
                "heal": out.heal,
                "heals": usize::from(out.heal > 0.0),
                "hurts": out.hurts,
                "modifier": common::num(out.max_magicka_modifier),
            })
        }
        other => panic!("unknown case {other}"),
    });
}
