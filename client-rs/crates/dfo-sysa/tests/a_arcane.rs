//! Holds part a's arcane path powers to the JS: each `arc.run` case in conformance/fixtures/sysa/a_arcane.json is one
//! caster's steps, written by conformance/sysa/a_arcane.mjs, with what the world answered the JS at each.

mod common;

use common::{f, same};
use serde_json::{json, Value};

use dfo_sysa::arcane_powers::{ArcaneActs, ArcanePowers, ArcaneWorld, Hurt, Landed};

/// The world as the JS saw it at one step.
struct World<'a>(&'a Value);

impl ArcaneWorld for World<'_> {
    fn dueling(&self) -> bool {
        false
    }
    fn concealed(&self, _: &Value) -> bool {
        self.0["concealed"] == json!(true)
    }
    fn foe_group(&self, _: &Value) -> Option<String> {
        self.0["group"].as_str().map(str::to_string)
    }
    fn effect_school(&self, e: &Value) -> f64 {
        // the fixture lists the schools in the spell's effect order; each effect carries its place
        e.get("#i").map_or(f64::NAN, |i| f(&self.0["schools"][i.as_u64().unwrap_or(0) as usize]))
    }
    fn guard_room(&mut self, less: f64) -> f64 {
        less
    }
    fn pending_blow(&self) -> bool {
        false
    }
    fn roll(&mut self) -> f64 {
        1.0
    }
    fn health_share(&self, _: &Value) -> f64 {
        f(&self.0["share"])
    }
    fn element_share(&self, foe: &Value, _: &str) -> f64 {
        f(&self.0["element"][foe["#key"].as_u64().unwrap_or(0) as usize])
    }
    fn regen_share(&mut self, x: f64, _: &Value) -> f64 {
        x
    }
}

/// The acts, recorded as the JS fixture records them.
struct Acts<'a> {
    foes: &'a [(u64, Value)],
    calls: Vec<Value>,
    said: Vec<String>,
}

impl ArcaneActs for Acts<'_> {
    fn near(&mut self, foe: u64, _: f64) -> Vec<(u64, Value)> {
        self.foes.iter().filter(|x| x.0 != foe).take(3).cloned().collect()
    }
    fn hurt(&mut self, foe: u64, amount: f64) {
        self.calls.push(json!(["hurt", foe, amount]));
    }
    fn on_me(&mut self, id: &str, magnitude: f64) {
        self.calls.push(json!(["onMe", id, magnitude]));
    }
    fn heal(&mut self, amount: f64) {
        self.calls.push(json!(["heal", amount]));
    }
    fn mana(&mut self, amount: f64) {
        self.calls.push(json!(["mana", amount]));
    }
    fn cast_on_me(&mut self, _: Value) {}
    fn say(&mut self, line: &str) {
        self.said.push(line.to_string());
    }
}

#[test]
fn arcane_powers_match_the_js() {
    let runs = common::cases("a_arcane.json");
    assert!(runs.len() >= 150);
    let mut riders = 0;
    for c in &runs {
        let (me, steps) = (&c[1][0], c[2].as_array().cloned().unwrap_or_default());
        let foes: Vec<(u64, Value)> = c[1][1]
            .as_array()
            .into_iter()
            .flatten()
            .map(|x| {
                let key = x[0].as_u64().unwrap_or(0);
                let mut e = x[1].clone();
                e["#key"] = json!(key);
                (key, e)
            })
            .collect();
        let hostile = |k: u64| c[1][1][k as usize][2] == json!(true);
        let mut ap = ArcanePowers::new();
        for s in &steps {
            let (op, a, world, want, now) = (s[0].as_str().unwrap_or(""), &s[1], &s[2], &s[3], f(&s[6]));
            let mut w = World(world);
            let mut acts = Acts { foes: &foes, calls: Vec::new(), said: Vec::new() };
            let foe_of = |k: &Value| k.as_u64().map(|k| &foes[k as usize].1);
            let got = match op {
                "power" => json!(ap.spell_power(&w, now, me, foe_of(&a[0]))),
                "pierce" => json!(ap.spell_pierce(&w, now, me, a[0].as_u64())),
                "cost" => {
                    let mut sp = a[1].clone();
                    if let Some(fx) = sp["effects"].as_array_mut() {
                        for (i, e) in fx.iter_mut().enumerate() {
                            e["#i"] = json!(i);
                        }
                    }
                    json!(ap.cast_cost(&w, me, f(&a[0]), Some(&sp)))
                }
                "speed" => json!(ap.cast_speed(&w, me)),
                "fold" => ap.fold(&w, me).map_or(Value::Null, |g| json!([g.personality, g.etiquette, g.streetwise])),
                "absorb" => json!(ap.absorb_chance(&w, now, me)),
                "hurt" => {
                    ap.hurt(
                        &w,
                        &mut acts,
                        now,
                        me,
                        Hurt { before: f(&a[0]), after: f(&a[1]), saved: a[2] == json!(true) },
                    );
                    // the JS heals through the player's door, which the fixture has not: its line is what is held
                    acts.calls.clear();
                    Value::Null
                }
                "ward" => ap.signature_self_ward(&w, me, &a[0]).unwrap_or(Value::Null),
                "damage" => json!(ap.damage_mod(&mut w, now, me, 12.0)),
                "landed" | "self" => {
                    let key = a[0].as_u64().unwrap_or(0);
                    let self_cast = a[3] == json!(true);
                    let target = if self_cast { (u64::MAX, me) } else { (key, &foes[key as usize].1) };
                    let l = Landed {
                        caster: Some(me),
                        target: Some(target),
                        foe: Some(key),
                        foe_ai_hostile: Some(hostile(key)),
                        spell: Some(&a[1]),
                        r: Some(&a[2]),
                        self_cast,
                        reflected: a[4] == json!(true),
                        took: a[5].as_f64(),
                        cast: a[6].as_object().map(|c| (c["key"].as_u64().unwrap_or(0), f(&c["cost"]))),
                    };
                    ap.landed(&w, &mut acts, now, &l);
                    riders += usize::from(!acts.calls.is_empty());
                    Value::Null
                }
                _ => Value::Null,
            };
            let said = json!(acts.said);
            let calls = Value::from(acts.calls);
            assert!(
                same(&got, want) && same(&said, &s[4]) && same(&calls, &s[5]),
                "{op}({a}) at {now}\n  js:   {want} {} {}\n  rust: {got} {said} {calls}",
                s[4],
                s[5]
            );
        }
    }
    assert!(riders > 20, "too few riders laid to prove them: {riders}");
}
