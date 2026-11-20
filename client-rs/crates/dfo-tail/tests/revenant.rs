//! The revenant port held to the JS: every case `conformance/tail/revenant.mjs` lists, under the Rust function's
//! name, called here and matched exactly (numbers bit for bit, records key for key).
mod common;

use common::{dec, load};
use dfo_tail::revenant::*;
use serde_json::{json, Map, Value};

/// A case's arguments, read the way each Rust parameter takes them.
struct A<'a>(&'a [Value]);

impl<'a> A<'a> {
    /// A JSON argument: `null` and a missing one are `None` (the JS's `null` and `undefined` alike).
    fn v(&self, i: usize) -> Option<&'a Value> {
        self.0.get(i).filter(|v| !v.is_null())
    }
    fn f(&self, i: usize) -> f64 {
        self.v(i).map_or(f64::NAN, dec)
    }
    fn of(&self, i: usize) -> Option<f64> {
        self.v(i).map(dec)
    }
    fn i(&self, i: usize) -> i32 {
        self.f(i) as i32
    }
    fn t(&self, i: usize) -> i64 {
        self.f(i) as i64
    }
    fn s(&self, i: usize) -> Option<&'a str> {
        self.v(i).and_then(Value::as_str)
    }
    fn b(&self, i: usize) -> bool {
        self.v(i).and_then(Value::as_bool).unwrap_or(false)
    }
    fn strs(&self, i: usize) -> Vec<String> {
        self.v(i)
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect())
            .unwrap_or_default()
    }
}

/// A double as `enc` writes it: -0, NaN and the infinities as words; an integral one as an integer.
fn n(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else if x.trunc() == x && x.abs() < 9.007_199_254_740_992e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// Every number in its one form, so 3 and 3.0 match and a fraction matches only its own bits.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(x) => n(x.as_f64().unwrap_or(f64::NAN)),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        _ => v.clone(),
    }
}

fn o<T: Into<Value>>(x: Option<T>) -> Value {
    x.map_or(Value::Null, Into::into)
}

fn fields(f: Vec<(&str, Value)>) -> Value {
    Value::Object(f.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<Map<_, _>>())
}

/// `setItemFields` as the JS answered it for each item the fixture handed it.
fn item_fields(fx: &Value) -> impl Fn(&Value) -> Value + '_ {
    move |it: &Value| {
        fx["itemFields"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| &p[0] == it)
            .map_or_else(|| json!({ "missing": it }), |p| p[1].clone())
    }
}

fn vars(v: Option<&Value>) -> personality::VoiceVars {
    let s = |k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_str).map(str::to_string);
    personality::VoiceVars {
        p: s("p").unwrap_or_else(|| "stranger".into()),
        how: s("how"),
        item: s("item"),
        mv: s("move"),
        ally: s("ally"),
    }
}

/// The Rust function under `name` on the case's arguments, its answer as the JS writes it; `None` for a name this
/// file does not know.
fn call(fx: &Value, name: &str, a: &A, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    use feud as f;
    let sif = item_fields(fx);
    Some(match name {
        "feud_scars" => json!(f::feud_scars(a.v(0), a.s(1))),
        "with_scars" => f::with_scars(a.v(0), &a.strs(1), a.f(2)),
        "weapon_feud_class" => {
            let (cls, silver) = f::weapon_feud_class(a.v(0));
            json!({ "cls": cls, "silver": silver })
        }
        "metal_of" => o(f::metal_of(a.v(0))),
        "is_weakness" => json!(f::is_weakness(a.s(0).unwrap_or(""))),
        "weakness_kind" => o(f::weakness_kind(a.s(0).unwrap_or(""))),
        "weakness_pool" => Value::Array(f::weakness_pool(a.t(0)).into_iter().map(|(w, x)| json!([w, n(x)])).collect()),
        "draw_weakness" => json!(f::draw_weakness(a.s(0).unwrap_or(""), a.t(1), a.v(2))),
        "last_stand_health" => n(f::last_stand_health(a.i(0))),
        "phase_two" => f::phase_two(),
        "last_stand_glint" => o(f::last_stand_glint(a.v(0)).map(|g| json!(g))),
        "last_stand_size" => f::last_stand_size(a.v(0)),
        "is_weak_blow" => json!(f::is_weak_blow(a.s(0), a.s(1), a.s(2), a.b(3))),
        "will_broken" => json!(f::will_broken(a.v(0))),
        "will_matters" => json!(f::will_matters(a.i(0))),
        "flinch_line" => o(f::flinch_line(a.s(0).unwrap_or(""))),
        "weak_name" => o(f::weak_name(a.s(0).unwrap_or(""))),
        "weak_hint" => o(f::weak_hint(a.s(0).unwrap_or(""))),
        "weakness_shut" => json!(f::weakness_shut(a.s(0).unwrap_or(""), a.v(1))),
        "is_signature" => json!(f::is_signature(a.s(0).unwrap_or(""))),
        "signature_family" => o(f::signature_family(a.t(0))),
        "sig_nouns" => json!(f::sig_nouns(a.s(0).unwrap_or(""))),
        "pyre_element" => json!(f::pyre_element(a.t(0))),
        "signature_noun" => o(f::signature_noun(a.v(0))),
        "signature_name" => o(f::signature_name(a.v(0))),
        "signature_stamp" => o(f::signature_stamp(a.v(0))),
        "pyre_spell" => f::pyre_spell(a.s(0), a.of(1), a.f(2)),
        "draw_signature" => json!(f::draw_signature(a.s(0).unwrap_or(""), a.t(1))),
        "kin_pool" => json!(f::kin_pool(a.t(0))),
        "draw_kin" => json!(f::draw_kin(a.s(0).unwrap_or(""), a.t(1))),
        "retinue_count" => json!(f::retinue_count(a.i(0))),
        "band_word" => o(f::band_word(a.t(0))),
        "band_name" => o(f::band_name(a.v(0))),
        "band_members" => f::band_members(a.v(0), a.i(1), a.of(2).map(|x| x.max(0.0) as usize)),
        "loyalty_start" => n(f::loyalty_start(a.s(0))),
        "sanitize_loyalty" => n(f::sanitize_loyalty(a.v(0), a.s(1))),
        "loyalty_label" => json!(f::loyalty_label(a.v(0))),
        "moved_loyalty" => n(f::moved_loyalty(a.of(0), a.f(1))),
        "is_devoted" => json!(f::is_devoted(a.v(0))),
        "may_betray" => json!(f::may_betray(a.v(0))),
        "deserter_split" => {
            let value = |it: &Value| it.get("v").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let gold = |it: &Value| it.get("gold").is_some_and(|g| !g.is_null() && g != &json!(0));
            let (kept, back) = f::deserter_split(a.v(0), &value, &gold, dfo_tail::js::to_int32(a.f(1)));
            json!([kept, back])
        }
        "same_kin" => json!(f::same_kin(a.v(0), a.v(1))),
        "sanitize_lair" => o(f::sanitize_lair(a.v(0))),
        "rumor_hint" => o(f::rumor_hint(a.s(0).unwrap_or(""))),
        "pick_lair" => o(f::pick_lair(a.s(0).unwrap_or(""), a.v(1), a.v(2), a.v(3))),
        "lair_after" => {
            let h = a.v(1);
            let word = h.and_then(|h| h.get("enterable")).and_then(Value::as_str);
            let door = |_: f64, _: f64| Some(word == Some("open"));
            let here = h.map(|h| f::LairHere {
                px: h.get("px").cloned(),
                py: h.get("py").cloned(),
                dungeons: h.get("dungeons").cloned(),
                underground: h.get("underground").cloned(),
                enterable: word.map(|_| &door as &dyn Fn(f64, f64) -> Option<bool>),
            });
            o(f::lair_after(a.v(0), here.as_ref()))
        }
        "same_lair" => json!(f::same_lair(a.v(0), a.v(1))),
        "is_adaptation" => json!(f::is_adaptation(a.s(0).unwrap_or(""))),
        "lesson_of" => o(f::lesson_of(&a.strs(0), &a.strs(1), a.v(2), a.v(3))),
        "with_lesson" => json!(f::with_lesson(&a.strs(0), a.s(1).unwrap_or(""), a.i(2))),
        "adapt_mask" => json!(f::adapt_mask(&a.strs(0))),
        "mask_adapt" => json!(f::mask_adapt(a.v(0))),
        "weak_index" => json!(f::weak_index(a.s(0))),
        "weak_at" => o(f::weak_at(a.v(0))),
        "feud_wire" => f::feud_wire(a.v(0)),
        "feud_from_wire" => f::feud_from_wire(a.v(0), a.v(1)),
        "puppet_revenant_blows" => {
            let (scale, was) = (a.of(0), a.of(1));
            let p = f::puppet_revenant_blows(scale, was, a.v(2));
            json!([n(p.factor), o(p.damage_scale.or(scale).map(n)), o(p.rev_blows.or(was).map(n))])
        }
        "puppet_band_name" => o(f::puppet_band_name(a.v(0), a.t(1))),
        "adapt_how" => o(f::adapt_how(a.s(0).unwrap_or(""))),
        "adapt_edge" => f::adapt_edge(&a.strs(0), a.s(1)).to_value(),
        "adapt_blow_class" => json!(f::adapt_blow_class(a.b(0), a.t(1), a.v(2), a.s(3))),
        "new_feud_fields" => fields(f::new_feud_fields(a.s(0).unwrap_or(""), a.t(1), a.i(2), a.v(3))),
        "festers_on" => json!(f::festers_on(a.f(0), a.f(1))),
        "feud_fields" => fields(f::feud_fields(a.v(0)?, a.s(1).unwrap_or(""), a.t(2), a.i(3), &sif)),

        "is_personality" => json!(personality::is_personality(a.s(0).unwrap_or(""))),
        "personality_label" => o(personality::personality_label(a.s(0).unwrap_or(""))),
        "personality_for" => json!(personality::personality_for(a.s(0), a.i(1))),
        "possessive" => json!(personality::possessive(a.s(0).unwrap_or(""))),
        "voice_lines" => json!(personality::voice_lines(a.s(0).unwrap_or(""), a.s(1).unwrap_or(""))),
        "voice_line" => o(personality::voice_line(a.s(0).unwrap_or(""), a.s(1).unwrap_or(""), &vars(a.v(2)), rolls)),
        "beast_body" => json!(personality::beast_body(a.s(0).unwrap_or(""), a.s(1).unwrap_or(""))),
        "is_mute" => json!(personality::is_mute(a.t(0))),
        "is_class_enemy_id" => json!(kinds::is_class_enemy_id(a.t(0))),
        "faction_of" => o(kinds::faction_of(a.t(0))),
        "enemy_display_name" => o(kinds::enemy_display_name(a.t(0))),
        "unquiet_id" => json!(mark::unquiet_id(a.s(0))),
        "is_event_foe" => json!(mark::is_event_foe(a.v(0))),
        "is_unquiet" => json!(mark::is_unquiet(a.v(0))),
        _ => return more(fx, name, a, rolls),
    })
}

/// The later modules' cases.
fn more(_fx: &Value, _name: &str, _a: &A, _rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    None
}

/// The data the generator copied from the JS, as `genData` gives it.
fn data() -> Value {
    use data::*;
    json!({
        "lines": LINES.iter().map(|(p, ev)| json!([p, ev.iter().map(|(e, l)| json!([e, l])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
        "beast": BEAST.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "enemies": ENEMIES.iter().map(|e| json!([e.0, e.1, e.2, e.3, e.4])).collect::<Vec<_>>(),
        "fac": FACTIONS.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "cities": CITIES.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "goods": GOODS_TIERS.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "banks": NAME_BANKS,
        "races": FOLK_RACE_KEYS,
    })
}

#[test]
fn revenant_matches_the_js() {
    let fx = load("revenant.json");
    let mut fails: Vec<String> = Vec::new();
    let mut unknown: Vec<&str> = Vec::new();
    let mut count = 0;
    for (name, list) in fx.as_object().expect("cases") {
        if name == "itemFields" {
            continue;
        }
        for case in list.as_array().expect("case list") {
            let args = case["a"].as_array().cloned().unwrap_or_default();
            let draws: Vec<f64> = case["d"].as_array().map(|d| d.iter().map(dec).collect()).unwrap_or_default();
            let mut at = 0usize;
            let mut rolls = || {
                at += 1;
                draws.get(at - 1).copied().unwrap_or(0.5)
            };
            let got = if name == "data" { Some(data()) } else { call(&fx, name, &A(&args), &mut rolls) };
            let Some(got) = got else {
                unknown.push(name);
                break;
            };
            count += 1;
            let want = norm(case.get("r").unwrap_or(&Value::Null));
            let got = norm(&got);
            if got != want || at != draws.len() {
                if fails.len() < 40 {
                    let a = serde_json::to_string(&args).unwrap_or_default();
                    fails.push(format!(
                        "{name}({}) draws {at}/{}\n  js:   {want}\n  rust: {got}",
                        &a[..a.len().min(300)],
                        draws.len()
                    ));
                } else {
                    fails.push(String::new());
                }
            }
        }
    }
    assert!(unknown.is_empty(), "cases with no Rust call: {unknown:?}");
    assert!(fails.is_empty(), "{} of {count} cases differ:\n{}", fails.len(), fails.join("\n"));
    assert!(count > 1000, "only {count} cases");
}
