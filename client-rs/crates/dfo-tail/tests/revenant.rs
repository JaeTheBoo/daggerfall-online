//! The revenant port held to the JS: every case `conformance/tail/revenant.mjs` lists, under the Rust function's
//! name, called here and matched exactly (numbers bit for bit, records key for key).
mod common;

use common::{dec, load};
use dfo_items::ItemRules;
use dfo_tail::js;
use dfo_tail::revenant::*;
use serde_json::{json, Map, Value};

/// A case's arguments, read the way each Rust parameter takes them.
struct A<'a>(&'a [Value]);

impl<'a> A<'a> {
    /// A JSON argument: `null` and a missing one are `None` (the JS's `null` and `undefined` alike).
    fn v(&self, i: usize) -> Option<&'a Value> {
        self.0.get(i).filter(|v| !v.is_null())
    }
    /// A number argument as the JS's `Number(x)` reads it (`enc`'s words for the doubles JSON cannot hold).
    fn f(&self, i: usize) -> f64 {
        match self.0.get(i) {
            None => f64::NAN,
            Some(Value::Null) => 0.0,
            Some(v) => num(v),
        }
    }
    fn of(&self, i: usize) -> Option<f64> {
        self.v(i).map(num)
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

fn num(v: &Value) -> f64 {
    match v {
        Value::Number(_) => dec(v),
        Value::String(w) if ["NaN", "Inf", "-Inf", "-0"].contains(&w.as_str()) => dec(v),
        _ => dfo_tail::revenant::js::to_number(Some(v)),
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
            let (kept, back) = f::deserter_split(a.v(0), &value, &gold, js::to_int32(a.f(1)));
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

/// The later modules' cases: stars, sheet, gear, the unquiet, the trophy, errands, records and cards.
fn more(fx: &Value, name: &str, a: &A, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    use stars as s;
    static RULES: std::sync::OnceLock<ItemRules> = std::sync::OnceLock::new();
    let rules = RULES.get_or_init(ItemRules::default);
    let sif = item_fields(fx);
    let ss = |i: usize| a.s(i).unwrap_or("");
    let taken = |it: &Value| {
        let n = it.get("name").and_then(Value::as_str).unwrap_or("");
        n.strip_prefix("the ").or_else(|| n.strip_prefix("The ")).unwrap_or(n).to_string()
    };
    let words = |w: events::Words| json!({ "speech": w.speech, "body": w.body, "line": w.line });
    let place = |p: Option<&errands::Place>| {
        p.map(|p| json!({ "key": p.key, "name": p.name, "days": n(p.days), "danger": n(p.danger), "goods": p.goods }))
    };
    Some(match name {
        "xp_won" => n(s::xp_won(a.f(0))),
        "xp_errand" => n(s::xp_errand(a.of(0), a.of(1), a.b(2), a.f(3))),
        "xp_for_level" => n(s::xp_for_level(a.f(0))),
        "xp_most" => n(s::xp_most()),
        "xp_of" => n(s::xp_of(a.v(0))),
        "level_of" => json!(s::level_of(a.f(0))),
        "star_points" => json!(s::star_points(a.i(0), a.i(1))),
        "stars_of" => s::stars_of(a.v(0)),
        "star_most" => n(s::star_most(ss(0))),
        "star_least" => n(s::star_least(ss(0))),
        "star_of" => o(s::star_of(ss(0)).map(|x| x.to_value())),
        "star_edges" => json!(s::star_edges().into_iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>()),
        "neighbours_of" => json!(s::neighbours_of(ss(0))),
        "held_stars" => json!(s::held_stars(a.v(0), a.of(1).unwrap_or(f64::INFINITY))),
        "takes_back" => json!(s::takes_back(a.v(0), ss(1))),
        "way_to" => o(s::way_to(a.v(0), ss(1)).map(|w| json!(w))),
        "star_stats" => s::star_stats(a.v(0)).to_value(),
        "stats_of" => s::stats_of(a.v(0)).to_value(),
        "stat_scale" => n(s::stat_scale(&s::star_stats(a.v(0)), ss(1))),
        "awakened" => json!(s::awakened(a.v(0))),
        "loyalty_move" => {
            let r = a.v(0);
            let c = r.and_then(|r| r.get("companion")).map(|c| {
                let mut c = c.clone();
                if let Some(o) = c.as_object_mut() {
                    o.insert("lossCarry".into(), json!(0.3));
                }
                c
            });
            let (whole, carry) = s::loyalty_move(r, a.f(1), c.as_ref());
            json!([n(whole), o(carry.map(n))])
        }
        "rest_minutes" => n(s::rest_minutes(a.v(0), a.f(1))),
        "errand_sky" => s::errand_sky(a.v(0)).to_value(),
        "errand_sky_of" => o(s::errand_sky_of(a.v(0)).map(|x| x.to_value())),

        "stand_terms" => sheet::stand_terms(a.v(0)),
        "sheet_stamp" => sheet::sheet_stamp(&sheet::stand_terms(a.v(0))),
        "wear_revenant" => {
            let e = a.v(0)?;
            let r = a.v(1)?;
            let g = |k: &str| e.get(k).and_then(Value::as_f64);
            let mut b = sheet::Body {
                max_health: g("maxHealth").unwrap_or(f64::NAN),
                health: g("health").unwrap_or(f64::NAN),
                health_mult: g("healthMult"),
                damage_scale: g("damageScale"),
                speed: e.get("stats").map(|st| st.get("speed").and_then(Value::as_f64)),
            };
            let stamp = sheet::sheet_stamp(&sheet::stand_terms(Some(r)));
            let edge = |k: &str| stamp["edge"][k] == json!(true);
            let blows = sheet::wear_revenant(&mut b, r, edge("relentless"), edge("nightStalker"), a.b(2), a.b(3));
            let speed = match b.speed {
                None => json!("none"),
                Some(sp) => o(sp.map(n)),
            };
            json!([n(b.max_health), n(b.health), o(b.health_mult.map(n)), o(b.damage_scale.map(n)), speed, n(blows)])
        }
        "stood_revenant" => json!(sheet::stood_revenant(a.v(0), a.v(1))),
        "named_revenant" => json!(sheet::named_revenant(a.v(0), a.v(1))),
        "revenant_level" => json!(sheet::revenant_level(a.i(0), a.i(1))),
        "stands_most" => json!(sheet::stands_most(a.i(0), a.b(1))),
        "stand_share" => n(sheet::stand_share(a.i(0), a.i(1), a.b(2))),
        "stand_health" => n(sheet::stand_health(a.f(0), a.i(1), a.i(2), a.b(3))),
        "wound_mask" => json!(sheet::wound_mask(a.v(0))),
        "mask_wounds" => json!(sheet::mask_wounds(a.v(0))),
        "revenant_ask" => sheet::revenant_ask(a.v(0), a.v(1)),
        "ask_terms" => sheet::ask_terms(a.v(0), a.t(1)),
        "built_level" => json!(sheet::built_level(a.t(0), a.i(1), a.v(2))),
        "revenant_blow_taken" => n(sheet::revenant_blow_taken(a.v(0), a.b(1), a.s(2), a.v(3), a.b(4), a.t(5))),
        "revenant_fold_resist" => o(sheet::revenant_fold_resist(a.v(0)).filter(|m| !m.is_empty()).map(Value::Object)),
        "silver_double_veto" => json!(sheet::silver_double_veto(a.v(0))),

        "is_gear_key" => json!(gear::is_gear_key(ss(0))),
        "gear_label" => json!(gear::gear_label(ss(0))),
        "metal_name" => json!(gear::metal_name(a.i(0))),
        "tier_word" => json!(gear::tier_word(a.i(0))),
        "armed_kind" => json!(gear::armed_kind(a.v(0))),
        "melee_weapon" => json!(gear::melee_weapon(rules, a.v(0)?)),
        "needs_both_hands" => json!(gear::needs_both_hands(rules, a.v(0))),
        "gear_key_of" => o(gear::gear_key_of(rules, a.v(0))),
        "gear_metal" => json!(gear::gear_metal(a.v(0))),
        "gear_tier" => json!(gear::gear_tier(a.v(0))),
        "gear_rank_needed" => o(gear::gear_rank_needed(a.v(0))),
        "broken_piece" => json!(gear::broken_piece(a.v(0))),
        "gear_refusal" => o(gear::gear_refusal(rules, a.v(0), a.v(1), a.v(2), a.s(3))),
        "sanitize_gear" => gear::sanitize_gear(a.v(0)),
        "gear_items" => json!(gear::gear_items(a.v(0))),
        "worn_gear" => {
            json!(gear::worn_gear(rules, a.v(0)).into_iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
        }
        "gear_power" => n(gear::gear_power(rules, a.v(0))),

        "deed_ranks" => json!(unquiet::deed_ranks(ss(0), a.i(1), a.b(2), a.i(3))),
        "sanitize_blood" => n(unquiet::sanitize_blood(a.v(0))),
        "sanitize_tears" => n(unquiet::sanitize_tears(a.v(0))),
        "flee_craft_of" => json!(unquiet::flee_craft_of(a.of(0).map(|t| t as i64))),
        "revenant_craft" => o(unquiet::revenant_craft(a.of(0).map(|t| t as i64), a.i(1))),
        "craft_pace" => n(unquiet::craft_pace(a.s(0), a.f(1))),
        "craft_run" => {
            let mut f = unquiet::CraftFoe::default();
            unquiet::begin_craft(&mut f, ss(0), a.f(1), a.f(2), None, false);
            let craft = |f: &unquiet::CraftFoe| {
                o(f.craft
                    .as_ref()
                    .map(|c| json!({ "kind": c.kind, "at": n(c.at), "t": n(c.t), "hp": n(c.hp), "fired": n(c.fired) })))
            };
            let fx = |f: &unquiet::CraftFoe| {
                o(f.portal_fx.as_ref().map(|p| {
                    let dir = if p.dir_out { "out" } else { "in" };
                    json!({ "dir": dir, "at": n(p.at), "delay": n(p.delay), "ms": n(p.ms), "tint": p.tint })
                }))
            };
            let mut out = Vec::new();
            for step in a.v(3)?.as_array()? {
                let st = A(step.as_array()?);
                let r = unquiet::craft_step(&mut f, st.f(0), st.of(1), st.f(2), false, false);
                out.push(json!([r, craft(&f), fx(&f)]));
            }
            unquiet::end_craft(&mut f);
            out.push(json!([craft(&f), fx(&f)]));
            json!(out)
        }
        "heals_on" => json!(unquiet::heals_on(a.v(0), a.f(1))),
        "days_to_heal" => n(unquiet::days_to_heal(a.v(0), a.f(1), a.v(2))),
        "is_wound" => json!(unquiet::is_wound(ss(0))),
        "wound_of" => o(unquiet::wound_of(a.s(0))),
        "with_wound" => unquiet::with_wound(a.v(0), a.s(1)),
        "sanitize_wounds" => json!(unquiet::sanitize_wounds(a.v(0))),
        "wound_effects" => unquiet::wound_effects(a.v(0)).to_value(),
        "wounded_edge" => unquiet::wounded_edge(a.v(0), a.v(1)),
        "ambition_of" => json!(unquiet::ambition_of(a.s(0))),
        "mastery_festers_on" => json!(unquiet::mastery_festers_on(a.f(0), a.f(1))),
        "plunder_gold" => n(unquiet::plunder_gold(a.f(0))),
        "may_ascend" => json!(unquiet::may_ascend(a.v(0), a.i(1), a.i(2))),
        "hoard_of" => n(unquiet::hoard_of(a.b(0), a.f(1))),
        "dread_stand_health" => n(unquiet::dread_stand_health(a.i(0), a.f(1))),
        "train_lesson" => o(unquiet::train_lesson(a.v(0))),
        "trained_how" => o(unquiet::trained_how(a.s(0))),
        "nearest_lair" => o(unquiet::nearest_lair(a.v(0), a.v(1), a.v(2))),
        "trail_warm" => json!(unquiet::trail_warm(a.v(0), a.f(1))),
        "trail_hours" => n(unquiet::trail_hours(a.v(0), a.f(1))),
        "sanitize_trail" => n(unquiet::sanitize_trail(a.v(0))),
        "craft_words" => o(unquiet::craft_words(ss(0)).map(|w| w.to_value())),
        "craft_flee_words" => o(unquiet::craft_flee_words(ss(0), ss(1))),
        "wound_words" => o(unquiet::wound_words(a.s(0)).map(|w| w.to_value())),
        "ambition_words" => o(unquiet::ambition_words(ss(0)).map(|w| w.to_value())),
        "trained_words" => json!(unquiet::trained_words(ss(0), ss(1))),
        "heal_words" => json!(unquiet::heal_words(a.f(0))),
        "trail_words" => json!(unquiet::trail_words(ss(0))),
        "omen_words" => json!(unquiet::omen_words(ss(0), ss(1))),
        "ambition_rumor" => json!(unquiet::ambition_rumor(ss(0))),

        "kind_weapons" => o(trophy::kind_weapons(a.t(0)).map(|w| json!(w))),
        "trophy_nouns" => o(trophy::trophy_nouns(a.t(0)).map(|w| json!(w))),
        "carried_weapon_template" => o(trophy::carried_weapon_template(a.v(0)).map(n)),
        "trophy_template" => n(trophy::trophy_template(a.v(0), a.v(1))),
        "trophy_name" => json!(trophy::trophy_name(rules, a.v(0), a.f(1))),
        "trophy_rarity" => json!(trophy::trophy_rarity(a.i(0), rolls)),
        "trophy_kind_words" => json!(trophy::trophy_kind_words(rules, a.v(0))),

        "is_venture" => json!(errands::is_venture(a.s(0))),
        "errand_place" => o(place(errands::errand_place(a.s(0)))),
        "errand_road_minutes" => {
            let road = a.v(1).and_then(|s| s.get("road")).filter(|r| !r.is_null()).map(num);
            n(errands::errand_road_minutes(a.s(0), road))
        }
        "errand_power" => n(errands::errand_power(rules, a.v(0), a.v(1))),
        "errand_minutes" => n(errands::errand_minutes(a.v(0), errands::errand_place(a.s(1)))),
        "errand_odds" => n(errands::errand_odds(rules, a.v(0), errands::errand_place(a.s(1)), a.v(2))),
        "odds_kind" => json!(errands::odds_kind(a.f(0))),
        "odds_word" => json!(errands::odds_word(a.f(0))),
        "new_errand" => o(errands::new_errand(a.v(0), a.s(1), a.s(2), a.f(3), a.v(4), a.f(5))),
        "sanitize_errand" => o(errands::sanitize_errand(a.v(0))),
        "errand_until" => n(errands::errand_until(a.v(0), a.f(1))),
        "errand_step" => n(errands::errand_step(a.f(0), a.f(1), a.b(2))),
        "errand_on_world" => {
            let (due, until) = errands::errand_on_world(a.v(0), a.f(1), a.f(2));
            json!({ "due": n(due), "until": n(until) })
        }
        "goods_tier" => json!(errands::goods_tier(ss(0))),
        "errand_left_words" => json!(errands::errand_left_words(a.f(0), a.f(1), a.b(2))),
        "errand_words" => json!(errands::errand_words(a.v(0), a.f(1), a.b(2))),
        "haul_as_list" => errands::haul_as_list(a.v(0)),
        "list_as_haul" => errands::list_as_haul(a.v(0)),

        "revenant_speaks" => json!(record::revenant_speaks(a.v(0))),
        "epithets" => o(record::epithets(ss(0)).map(|e| json!(e))),
        "first_word" => json!(record::first_word(a.s(0))),
        "cap_first" => json!(record::cap_first(ss(0))),
        "fill" => json!(record::fill(ss(0), ss(1), ss(2), ss(3))),
        "join_name" => json!(record::join_name(ss(0), ss(1))),
        "ally_name" => o(record::ally_name(a.v(0))),
        "revenant_person" => n(record::revenant_person(a.v(0))),
        "revenant_stamp" => record::revenant_stamp(a.v(0)?),
        "revenant_given_name" => json!(record::revenant_given_name(ss(0), a.t(1), a.s(2) == Some("female"))),
        "revenant_epithet" => json!(record::revenant_epithet(ss(0), a.i(1), a.s(2), rolls, a.s(3), ss(4))),
        "risen_for" => json!(record::risen_for(ss(0))),
        "paid_of" => record::paid_of(a.v(0)),
        "sanitize_companion" => record::sanitize_companion(a.v(0), a.s(1), a.i(2)),
        "sanitize" => o(record::sanitize(a.v(0), &sif)),
        "merge_revenants" => {
            let list = |i: usize| a.v(i).and_then(Value::as_array).cloned().unwrap_or_default();
            json!(record::merge_revenants(&list(0), &list(1), &sif))
        }
        "sanitize_day" => o(record::sanitize_day(a.v(0)).map(n)),
        "rank_numeral" => json!(record::rank_numeral(a.i(0))),
        "revenant_portrait" => o(record::revenant_portrait(a.v(0), a.v(1), a.v(2))),

        "taunt_moment" => {
            let (event, v) = events::taunt_moment(a.v(0)?, &taken);
            let mut vars = Map::new();
            for (k, x) in [("ally", v.ally), ("item", v.item), ("how", v.how)] {
                if let Some(x) = x {
                    vars.insert(k.into(), json!(x));
                }
            }
            json!({ "event": event, "vars": vars })
        }
        "voice_parts" => words(events::voice_parts(a.v(0)?, ss(1), a.s(2), rolls, &personality::VoiceVars::default())),
        "revenant_taunt" => json!(events::revenant_taunt(a.v(0)?, a.s(1), rolls, &taken)),
        "revenant_taunt_event" => events::revenant_taunt_event(a.v(0)?, a.s(1), rolls, a.v(2), &taken),
        "revenant_event" => {
            let w = events::Words {
                speech: a.s(2).map(Into::into),
                body: a.s(3).map(Into::into),
                line: a.s(4).unwrap_or("").into(),
            };
            events::revenant_event(ss(0), a.v(1), &w, a.v(5))
        }
        "revenant_escape_line" => json!(events::revenant_escape_line(a.v(0)?)),
        "revenant_slain_line" => json!(events::revenant_slain_line(a.v(0)?)),
        "revenant_rise_line" => json!(events::revenant_rise_line(a.v(0)?)),
        "revenant_ascended" => json!(events::revenant_ascended(a.v(0)?)),
        "revenant_weakness_event" => events::revenant_weakness_event(a.v(0)?, a.b(1), None),
        "revenant_signature_event" => events::revenant_signature_event(a.v(0)?, a.s(1), a.s(2), rolls, None),
        "revenant_slain_event" => events::revenant_slain_event(a.v(0)?, a.s(1), rolls, None),
        "revenant_rise_event" => events::revenant_rise_event(a.v(0)?, a.s(1), rolls),
        "revenant_felled_event" => events::revenant_felled_event(a.v(0)?, a.v(1), None),
        "revenant_routed_event" => events::revenant_routed_event(a.v(0)?, None),
        "revenant_last_stand_event" => events::revenant_last_stand_event(a.v(0)?, a.s(1), rolls, None),
        "revenant_betray_event" => events::revenant_betray_event(a.v(0)?, a.s(1), rolls, None),
        "revenant_fester_event" => events::revenant_fester_event(a.v(0)?, None),
        "revenant_trained_event" => o(events::revenant_trained_event(a.v(0)?, None)),
        "revenant_omen_event" => events::revenant_omen_event(a.v(0)?, None),
        "revenant_wake_event" => events::revenant_wake_event(a.v(0)?, None),
        "revenant_warn_event" => events::revenant_warn_event(a.v(0)?, a.s(1), rolls),
        "blocks_place_entrance" => {
            let door = |id: Option<&Value>| match id.and_then(Value::as_i64) {
                Some(1) => Some(false),
                Some(2) | Some(4) => Some(true),
                _ => None,
            };
            o(lair::blocks_place_entrance(a.v(0), &door, a.b(1)))
        }
        "nearest_lair_door" => {
            let ds = a.v(2).and_then(Value::as_array).cloned().unwrap_or_default();
            let shut = a.v(3).and_then(Value::as_array).cloned().unwrap_or_default();
            let at = |x: f64, y: f64| ds.iter().find(|d| d[0].as_f64() == Some(x) && d[1].as_f64() == Some(y));
            let name = |x: f64, y: f64| at(x, y).and_then(|d| d[2].as_str()).map(str::to_string);
            let open = |x: f64, y: f64| !shut.iter().any(|p| p[0].as_f64() == Some(x) && p[1].as_f64() == Some(y));
            let region = |x: f64, y: f64| at(x, y).map_or(json!(-1), |d| d[3].clone());
            o(lair::nearest_lair_door(a.f(0), a.f(1), &name, &open, &region))
        }
        "revenant_trophy" => {
            let mut mint = |ti: f64, lv: i32, rolls: &mut dyn FnMut() -> f64| {
                let mut rm = || ((rolls() * 10.0).floor() as i64) % (i64::from(lv) + 1);
                let material = rm().max(rm());
                let value = (rolls() * 100.0).floor();
                (value != 0.0).then(
                    || json!({ "group": "Weapons", "templateIndex": n(ti), "material": material, "value": n(value) }),
                )
            };
            let mut rarity = |item: &mut Value, tier: &str, rolls: &mut dyn FnMut() -> f64| {
                item["rarity"] = json!(tier);
                item["roll"] = json!(rolls());
            };
            o(trophy::revenant_trophy(rules, a.v(0), a.v(1), a.i(2), rolls, &mut mint, &mut rarity))
        }
        "errand_haul" => {
            let mut gear = |level: i32, tier: &str, rolls: &mut dyn FnMut() -> f64| {
                (rolls() >= 0.1).then(|| json!({ "templateIndex": 113 + level % 18, "tier": tier, "v": rolls() }))
            };
            errands::errand_haul(rules, a.v(0), a.v(1), a.i(2), a.b(3), a.of(4), &mut gear).to_value()
        }
        "errand_haul_words" => {
            let h = a.v(0)?;
            let haul = errands::Haul {
                won: h["won"] == json!(true),
                gold: h["gold"].as_f64().unwrap_or(0.0),
                key: None,
                units: h["units"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|u| (u[0].as_str().unwrap_or("").to_string(), u[1].as_f64().unwrap_or(0.0)))
                    .collect(),
                items: h["items"].as_array().cloned().unwrap_or_default(),
            };
            let label = |k: &str, x: f64| format!("{k} x{}", dfo_tail::revenant::js::num_string(x));
            json!(errands::errand_haul_words(&haul, &label))
        }
        "live_source" => {
            let e = a.v(0)?;
            let rev = e.get("revenant").filter(|r| !r.is_null());
            let name = rev.and_then(|r| r["name"].as_str()).unwrap_or(ss(1));
            let rank = rev.and_then(|r| r["rank"].as_f64()).unwrap_or(0.0);
            let mt = e.get("mobileType");
            let pers =
                personality::personality_for(e["_voiceId"].as_str(), mt.and_then(Value::as_f64).unwrap_or(0.0) as i32);
            let champ = e.get("champion").and_then(Value::as_str);
            events::live_source(name, rank, mt, ss(2), champ, e["eliteFoe"] == json!(true), pers)
        }
        "revenant_flee_event" => events::revenant_flee_event(a.v(0)?, a.s(1), ss(2), rolls, a.v(3)),
        "revenant_cornered_event" => events::revenant_cornered_event(a.v(0)?, ss(2), rolls, a.v(3)),
        "revenant_escape_tail" => json!(events::revenant_escape_tail(a.v(0)?, a.s(1), a.f(2))),
        "revenant_escape_event" => events::revenant_escape_event(a.v(0)?, a.s(1), rolls, None, a.s(2), a.f(3)),
        "revenant_unbroken_event" => events::revenant_unbroken_event(a.v(0)?, a.s(1), rolls, None, a.s(2), a.f(3)),
        "revenant_desert_event" => {
            events::revenant_desert_event(a.v(0)?, &a.strs(1), a.f(2) as usize, a.s(3), rolls, None)
        }
        "save_data" => {
            let list = a.v(0).and_then(Value::as_array).cloned().unwrap_or_default();
            record::save_data(&list, a.of(1), a.f(2))
        }
        "restore_save_data" => {
            let (list, day) = record::restore_save_data(a.v(0), &sif);
            json!([list, o(day.map(n))])
        }
        "killer_of" => {
            let list = a.v(0).and_then(Value::as_array).cloned().unwrap_or_default();
            o(record::killer_of(&list, a.f(1), &sif))
        }
        "hunt_entries" | "map_marks" => {
            let list = a.v(0).and_then(Value::as_array).cloned().unwrap_or_default();
            let here = a.v(1);
            let px = here.and_then(|h| h["px"].as_f64());
            let py = here.and_then(|h| h["py"].as_f64());
            let shown = list.iter().filter(|r| {
                let t = |k: &str| r.get(k) == Some(&json!(true));
                !t("gone")
                    && !t("defeated")
                    && !t("sworn")
                    && dfo_tail::revenant::js::truthy(r.get("lair"))
                    && t("lairKnown")
            });
            if name == "map_marks" {
                json!(shown.map(events::map_mark).collect::<Vec<_>>())
            } else {
                json!(shown.map(|r| events::hunt_entry(r, px, py, a.f(2), "hunt:")).collect::<Vec<_>>())
            }
        }
        "registry_run" => {
            let mut g = registry::Registry { list: a.v(0)?.as_array()?.clone(), ..Default::default() };
            let mut out = Vec::new();
            for op in a.v(1)?.as_array()? {
                let o2 = A(op.as_array()?);
                let id = o2.s(1).unwrap_or("");
                let some = |x: Option<usize>| if x.is_some() { json!(id) } else { Value::Null };
                out.push(match o2.s(0)? {
                    "slain" => some(g.slain(id, o2.b(5), o2.f(2), o2.s(3)?, o2.b(4))),
                    "yielded" => some(g.yielded(id, o2.b(3), o2.f(2))),
                    "executed" => some(g.executed(id, false, o2.f(2), o2.b(3))),
                    "spared" => some(g.spared(id, false, o2.f(2), o2.s(3)?, o2.of(4), o2.of(5))),
                    "handBack" => match g.index_of(id) {
                        Some(i) => json!(g.hand_back(i)),
                        None => Value::Null,
                    },
                    "trim" => {
                        let keep = o2.s(1).and_then(|k| g.index_of(k));
                        g.trim_living(keep);
                        Value::Null
                    }
                    "prune" => {
                        g.prune();
                        Value::Null
                    }
                    "release" => {
                        let release = o2.b(3);
                        some(g.companion_update(id, o2.f(2), &mut |c| {
                            c["loyalty"] = json!(7);
                            release
                        }))
                    }
                    _ => return None,
                });
            }
            json!([out, g.list])
        }
        "due_from" => n(registry::due_from(a.f(0), rolls, a.v(1))),
        "candidate" | "roll_flee" => {
            let list =
                a.v(if name == "candidate" { 2 } else { 1 }).and_then(Value::as_array).cloned().unwrap_or_default();
            let g = registry::Registry { list, ..Default::default() };
            let rec = if name == "candidate" { a.v(1) } else { None };
            let c = registry::candidate(a.v(0), rec, true, false, g.hunting().len());
            if name == "candidate" {
                json!(c)
            } else {
                json!(registry::roll_flee(a.v(0), c, rolls))
            }
        }
        "flee_health" => json!(registry::flee_health(a.v(0))),
        "revenant_loot" => {
            let mut gear = |level: i32, tier: &str, rolls: &mut dyn FnMut() -> f64| {
                (rolls() >= 0.1).then(|| json!({ "templateIndex": 113 + level % 18, "tier": tier, "v": rolls() }))
            };
            let gate = |at: f64| (at / 10.0).min(1.0);
            let gold = |x: f64| json!({ "gold": n(x) });
            json!(registry::revenant_loot(a.f(0), a.f(1), rolls, a.f(2), &mut gear, a.of(3), &gate, &gold))
        }
        "pick_taken" => {
            let items = a.v(3);
            let w = a.of(2).map(|at| {
                items
                    .and_then(|l| l.get(at as usize))
                    .cloned()
                    .unwrap_or_else(|| json!({ "templateIndex": 121, "value": 1 }))
            });
            let may = |it: &Value| {
                it["templateIndex"].as_f64().is_some_and(|t| t.trunc() == t)
                    && !dfo_tail::revenant::js::truthy(it.get("questItem"))
            };
            let value = |it: &Value| it["value"].as_f64().unwrap_or(0.0);
            match registry::pick_taken(ss(0), a.v(1), w.as_ref(), items, &may, &value) {
                None => Value::Null,
                Some(None) => json!("weapon"),
                Some(Some(i)) => json!(i),
            }
        }
        "fester" | "betrays" | "omen_take" => {
            let value = |it: &Value| it.get("value").and_then(Value::as_f64).unwrap_or(0.0);
            let may = |it: &Value| {
                it["templateIndex"].as_f64().is_some_and(|t| t.trunc() == t)
                    && !dfo_tail::revenant::js::truthy(it.get("questItem"))
            };
            let left = |it: &Value| it.get("gold").is_some_and(|g| !g.is_null()) || !may(it);
            let named = |it: &Value| it.get("name").and_then(Value::as_str).unwrap_or("thing").to_string();
            let p = registry::PackRules { value: &value, left: &left, name: &named };
            let list = a.v(0)?.as_array()?.clone();
            let mut g = registry::Registry { list, ..Default::default() };
            match name {
                "fester" => {
                    g.last_day = a.of(1);
                    let (up, gone) = g.fester("Ross", a.f(2), rolls, true, a.b(3), &p);
                    let words: Vec<Value> =
                        gone.into_iter().map(|(id, _, w)| json!([id, { "kept": w.kept, "back": w.back }])).collect();
                    json!([up, g.list, o(g.last_day.map(n)), words])
                }
                "betrays" => {
                    let out =
                        g.index_of(ss(1)).and_then(|i| g.betrays(i, a.b(3), a.f(2), rolls, &p)).map(|_| json!(ss(1)));
                    json!([o(out), g.list])
                }
                _ => {
                    g.fester("Ross", a.f(1), rolls, true, false, &p);
                    let (kind, id) = match g.take_notice() {
                        Some((i, notice)) => {
                            let k = match notice.as_str() {
                                Some("slew") => json!("rise"),
                                Some("trained") if events::revenant_trained_event(&g.list[i], None).is_none() => {
                                    Value::Null
                                }
                                Some(k) => json!(k),
                                None => Value::Null,
                            };
                            // the card the JS builds draws its voice line
                            match k.as_str() {
                                Some("rise") => drop(events::revenant_rise_event(&g.list[i], Some("Ross"), rolls)),
                                Some("deserted") => {
                                    drop(events::revenant_desert_event(&g.list[i], &[], 0, Some("Ross"), rolls, None))
                                }
                                _ => {}
                            }
                            (k, g.list[i]["id"].clone())
                        }
                        None => match g.omen(a.f(1), a.b(2), true, false) {
                            Some(i) => (json!("omen"), g.list[i]["id"].clone()),
                            None => (Value::Null, Value::Null),
                        },
                    };
                    json!([kind, id, g.list])
                }
            }
        }
        "deed_run" => {
            let mut g = registry::Registry { list: a.v(0)?.as_array()?.clone(), ..Default::default() };
            let here = a.b(2).then(|| feud::LairHere {
                px: Some(json!(1205)),
                py: Some(json!(640)),
                dungeons: Some(json!([{ "px": 1210, "py": 645, "name": "Far Den", "region": 61 }, { "px": 1100, "py": 600, "name": "Old Hole", "region": 60 }])),
                underground: None,
                enterable: None,
            });
            let mut out = Vec::new();
            for step in a.v(1)?.as_array()? {
                let mut e = step[0].clone();
                let o2 = &step[2];
                let v = |k: &str| o2.get(k).filter(|x| !x.is_null());
                let voice = e["_voiceId"].as_str().unwrap_or("").to_string();
                let ledger = e.get("_ledger").filter(|x| !x.is_null()).cloned();
                let rec = v("rec").cloned();
                let d = registry::DeedIn {
                    on: true,
                    held: false,
                    stale: e["_stale"] == json!(true),
                    deed: step[1].as_str().unwrap_or(""),
                    mobile_type: v("mobileType"),
                    gender: o2["gender"].as_str().unwrap_or("male"),
                    rec: rec.as_ref(),
                    body: rec.as_ref().map(|r| {
                        (r.get("seed").cloned().unwrap_or(json!(7)), r.get("race").cloned().unwrap_or(json!("Nord")))
                    }),
                    archive: v("archive"),
                    now: o2["now"].as_f64().unwrap_or(0.0),
                    wall: 5000.0,
                    player_name: "Ross Bold",
                    ally: v("ally"),
                    unbroken: o2["unbroken"] == json!(true),
                    slip: o2["slip"] == json!(true),
                    ledger: ledger.as_ref(),
                    voice_id: &voice,
                    here: here.as_ref(),
                };
                let i = g.deed_of(&mut e, &d, rolls);
                out.push(json!([
                    o(i.map(|i| g.list[i]["id"].clone())),
                    e.get("revenant").cloned().unwrap_or(Value::Null)
                ]));
            }
            let wounds: Vec<Value> = g.new_wounds.iter().map(|(k, w)| json!([k, w])).collect();
            let slew = g.last_slew.as_ref().map(|(id, at)| json!({ "id": id, "at": n(*at) }));
            json!([out, g.list, wounds, o(slew)])
        }
        "took_home_line" => json!(events::took_home_line(a.v(0), &taken(a.v(1)?))),
        _ => return late(name, a, rolls),
    })
}

/// The arts', fate's and the retinue's cases.
fn late(name: &str, a: &A, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
    static RULES: std::sync::OnceLock<ItemRules> = std::sync::OnceLock::new();
    let rules = RULES.get_or_init(ItemRules::default);
    let slim = |list: &[Value]| -> Value {
        Value::Array(
            list.iter()
                .map(|r| {
                    let mut m = Map::new();
                    for k in ["id", "rev", "sworn", "defeated", "rank", "companion", "history"] {
                        if let Some(v) = r.get(k) {
                            m.insert(k.into(), v.clone());
                        }
                    }
                    Value::Object(m)
                })
                .collect(),
        )
    };
    let named = |it: &Value| it.get("name").and_then(Value::as_str).unwrap_or("thing").to_string();
    Some(match name {
        "draw_art" => o(arts::draw_art(a.v(0), a.v(1))),
        "taught_art" => o(arts::taught_art(a.v(0), a.v(1))),
        "art_of" => o(arts::art_of(a.v(0))),
        "sworn_art_numbers" => arts::sworn_art_numbers(a.v(0)).to_value(),
        "art_magnitude" => n(arts::art_magnitude(a.f(0), a.f(1))),
        "art_spell" => arts::art_spell(a.s(0), a.of(1), a.f(2), a.f(3)),
        "art_words" => o(arts::art_words(a.v(0), a.v(1).and_then(Value::as_bool), a.b(2))),
        "ward_edge" => arts::ward_edge(a.v(0)),
        "shield_bundle" => arts::shield_bundle(a.f(0), a.f(1)),
        "might_bundle" => arts::might_bundle(a.f(0), a.f(1)),
        "sworn_art_run" => {
            let rs = a.v(0)?.as_array()?;
            let foes0 = a.v(1)?.as_array()?;
            let mut s = arts::SwornArts::default();
            let mut out = Vec::new();
            for fr in a.v(2)?.as_array()? {
                let now = num(&fr["now"]);
                if let Some(m) = fr.get("mend") {
                    let standing: Vec<&str> = m["standing"]
                        .as_array()
                        .map(|l| l.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default();
                    let got = s.mend_step(&m["entity"], num(&m["after"]), rs, &|id| standing.contains(&id), now);
                    out.push(match got {
                        Some((i, heal, say)) => json!([i, n(heal), [say]]),
                        None => json!([null, 0, []]),
                    });
                    continue;
                }
                let body = json!({ "entity": { "health": fr["hp"] }, "dead": false, "_knockedOut": fr["ko"] == json!(true), "ai": { "feet": [0, 0, 0] } });
                let mut foes = foes0.clone();
                let me = (fr["self"] == json!(true)).then(|| {
                    foes.push(body.clone());
                    foes.len() - 1
                });
                let other = json!({ "dead": false, "entity": { "health": 10, "team": null }, "ai": { "feet": [2, 0, 0], "isHostile": true } });
                let target = match fr["target"].as_i64() {
                    None => arts::ArtTarget::None,
                    Some(-1) => arts::ArtTarget::Other(&other),
                    Some(i) => arts::ArtTarget::Foe(i as usize),
                };
                let clear = |_: &Value, b: &Value| b.get(1).and_then(Value::as_f64) != Some(9.0);
                let door = arts::ArtDoor { foes: &foes, me, level: num(&fr["level"]), clear: &clear };
                let who = fr["who"].as_u64()? as usize;
                let door = (fr["noDoor"] != json!(true)).then_some(&door);
                out.push(match s.step(&body, &rs[who], door, target, now, rolls) {
                    Some(act) => json!([
                        act.art,
                        act.cast.map_or(Value::Null, |c| c["effects"][0]["magnitudeBaseLow"].clone()),
                        act.hurt.iter().map(|(i, x)| json!([i, n(*x)])).collect::<Vec<_>>(),
                        n(act.heal),
                        act.say.into_iter().collect::<Vec<_>>(),
                    ]),
                    None => json!([null, null, [], 0, []]),
                });
            }
            json!(out)
        }
        "rumor_run" => {
            let mut g = registry::Registry { list: a.v(0)?.as_array()?.clone(), ..Default::default() };
            let (here, session) = (a.v(1), a.v(2));
            let at = |k: &str| here.and_then(|h| h.get(k));
            let answers = session.and_then(|s| s.get("numAnswersGivenTellMeAboutOrRumors"));
            let spy = session.is_some_and(|s| s["isSpyMaster"] == json!(true));
            let words = if session.is_some() && here.is_some() {
                g.rumor(at("px"), at("py"), at("region"), answers, spy, true, a.b(3), rolls)
            } else {
                None
            };
            let count = match (&words, answers) {
                (Some(_), x) => json!(dfo_tail::revenant::js::i32_of(x) + 1),
                (None, x) => x.cloned().unwrap_or(Value::Null),
            };
            let marks: Vec<Value> = g
                .list
                .iter()
                .map(|r| {
                    json!([
                        r["rev"],
                        r.get("weakKnown").cloned().unwrap_or(Value::Null),
                        r.get("lairKnown").cloned().unwrap_or(Value::Null)
                    ])
                })
                .collect();
            json!([o(words.map(|(_, w)| w)), count, marks])
        }
        "routable" => {
            let f = a.v(0)?;
            let list = a.v(2).and_then(Value::as_array).cloned().unwrap_or_default();
            let g = registry::Registry { list, ..Default::default() };
            let c = registry::candidate(f.get("entity"), Some(f), true, false, g.hunting().len());
            json!(registry::routable(f, c, a.b(1)))
        }
        "owners_whole_kill" => json!(fate::owners_whole_kill(a.b(0), a.b(1), a.b(2))),
        "fate_held" => json!(fate::fate_held(a.v(0))),
        "fate_dissolve" => o(fate::fate_dissolve(a.v(0)?, a.f(1)).map(|x| x.map(n).to_vec())),
        "fate_run" => {
            let mut g = registry::Registry { list: a.v(0)?.as_array()?.clone(), ..Default::default() };
            let first = g.list[0].clone();
            let mut f = a.v(1)?.clone();
            let mut out = Vec::new();
            for op in a.v(2)?.as_array()? {
                let p = A(op.as_array()?);
                let p_name = Some("Ross");
                out.push(match p.s(0)? {
                    "may" => json!(fate::may_yield(&g, &f, true)),
                    "due" => json!(fate::last_stand_due(&g, &f, true)),
                    "stand" => {
                        let z = p.v(3).and_then(Value::as_bool);
                        let mut answer = |_: f64| z.unwrap_or(false);
                        let roar: Option<&mut dyn FnMut(f64) -> bool> = z.map(|_| &mut answer as &mut dyn FnMut(f64) -> bool);
                        o(fate::begin_last_stand(&mut g, &mut f, p.f(1), p.f(2), 500.0, roar, p_name, rolls))
                    }
                    "roar" => json!(fate::roar_step(&mut f, p.f(1))),
                    "will" => json!(fate::will_holds(&g, &f)),
                    "tear" => {
                        fate::begin_tear_away(&mut f, p.f(1));
                        Value::Null
                    }
                    "yield" => {
                        let level = p.i(2);
                        let mut trophy = |r: &Value, e: Option<&Value>, rolls: &mut dyn FnMut() -> f64| {
                            let mut mint = |ti: f64, lv: i32, rolls: &mut dyn FnMut() -> f64| {
                                let mut rm = || ((rolls() * 10.0).floor() as i64) % (i64::from(lv) + 1);
                                let material = rm().max(rm());
                                let value = (rolls() * 100.0).floor();
                                (value != 0.0).then(|| json!({ "group": "Weapons", "templateIndex": n(ti), "material": material, "value": n(value) }))
                            };
                            let mut rarity = |item: &mut Value, tier: &str, rolls: &mut dyn FnMut() -> f64| {
                                item["rarity"] = json!(tier);
                                item["roll"] = json!(rolls());
                            };
                            let items = e.and_then(|e| e.get("items"));
                            trophy::revenant_trophy(rules, Some(r), items, level, rolls, &mut mint, &mut rarity)
                        };
                        o(fate::begin_yield(&mut g, &mut f, p.f(1), 500.0, false, p_name, &mut trophy, rolls))
                    }
                    "ystep" => {
                        let feet = p.v(1).and_then(Value::as_array).map(|l| [0, 1, 2].map(|i| num(&l[i])));
                        o(fate::yield_step(&mut f, feet, p.f(2), false))
                    }
                    "slip" => {
                        let id = f.pointer("/entity/revenant/id").and_then(Value::as_str).unwrap_or("");
                        let r = g.by_id(id).cloned().unwrap_or_else(|| first.clone());
                        let archive = f.get("archive").filter(|v| !v.is_null()).cloned();
                        fate::slip_event(&r, p_name, archive.as_ref(), None, 500.0, rolls)
                    }
                    "model" => {
                        let words = |tr: &Value| trophy::trophy_kind_words(rules, Some(tr));
                        o(fate::fate_model(&g, &f, p.f(1), 3.0, &words))
                    }
                    "exec" => o(fate::begin_execution(&g, &mut f, p.f(1), p_name, rolls)),
                    "xstep" => o(fate::execution_step(&mut f, p.f(1))),
                    "finish" => json!(fate::finish_execution(&mut g, &mut f, 500.0, false)),
                    "spare" => {
                        let free = p.f(2) < 4.0;
                        match fate::begin_spare(&mut g, &mut f, p.f(1), 500.0, false, free, p_name, &named, rolls) {
                            Some((i, state, back, ev)) => json!([g.list[i]["id"], state, ev, back]),
                            None => Value::Null,
                        }
                    }
                    "spareDone" => json!(fate::spare_done(&f, p.f(1))),
                    "dissolve" => o(fate::fate_dissolve(&f, p.f(1)).map(|x| x.map(n).to_vec())),
                    _ => return None,
                });
            }
            json!([out, f, slim(&g.list)])
        }
        "retinue_run" => {
            let mut g = registry::Registry { list: a.v(0)?.as_array()?.clone(), ..Default::default() };
            let mut ret =
                companions::Retinue { player: Some(json!({ "name": "Ross", "level": 6 })), ..Default::default() };
            let wild = a.b(2).then_some("Only one walks with you here.");
            let mut shared = a.b(4);
            let used = a.f(3);
            let label = |k: &str, x: f64| format!("{k} x{}", dfo_tail::revenant::js::num_string(x));
            let haul = |won: bool| errands::Haul {
                won,
                gold: if won { 40.0 } else { 3.0 },
                key: None,
                units: if won { vec![("iron".into(), 2.0)] } else { vec![] },
                items: vec![],
            };
            let sword =
                json!({ "group": "Weapons", "templateIndex": 120, "value": 50, "name": "Longsword", "material": 2 });
            let shield =
                json!({ "group": "Armor", "templateIndex": 109, "value": 20, "name": "Kite Shield", "material": 2 });
            let value = |it: &Value| it.get("value").and_then(Value::as_f64).unwrap_or(0.0);
            let may = |it: &Value| {
                it["templateIndex"].as_f64().is_some_and(|t| t.trunc() == t)
                    && !dfo_tail::revenant::js::truthy(it.get("questItem"))
            };
            let left = |it: &Value| it.get("gold").is_some_and(|g| !g.is_null()) || !may(it);
            let pack = registry::PackRules { value: &value, left: &left, name: &named };
            let ids = |v: Option<&Value>| -> Vec<String> {
                v.and_then(Value::as_array)
                    .map(|l| l.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default()
            };
            let mut now_s = 0.0;
            let mut said: Vec<Value> = Vec::new();
            let mut out = Vec::new();
            for op in a.v(1)?.as_array()? {
                let p = A(op.as_array()?);
                if p.v(2).is_some_and(Value::is_number) {
                    now_s = p.f(2);
                }
                let x = p.s(1).unwrap_or("");
                let ground = companions::Ground { wild, used, slots: 3.0, shared };
                let err = |r: Result<(), String>| r.err().map_or(Value::Null, Value::String);
                out.push(match p.s(0)? {
                    "retinue" => {
                        json!(companions::retinue(&g).into_iter().map(|i| g.list[i]["id"].clone()).collect::<Vec<_>>())
                    }
                    "call" => err(ret.call(&mut g, x, p.f(2), &ground)),
                    "send" => json!(ret.send_away(&mut g, x, p.f(2), p.b(3))),
                    "release" => o(ret.release(&mut g, x, now_s).map(|_| x)),
                    "knock" => json!(ret.knock(&mut g, x, p.f(2))),
                    "rest" => {
                        let i = g.index_of(x)?;
                        n(ret.rest_until(&mut g, i, p.f(2)))
                    }
                    "hurt" => {
                        companions::Retinue::hurt(&mut g, x, p.f(2), p.f(3));
                        g.by_id(x)?["companion"].clone()
                    }
                    "won" => {
                        ret.won_level.push((x.into(), p.f(2)));
                        let (i, lifted) = ret.fight_won(&mut g, x, now_s);
                        said.extend(lifted.map(|l| json!(["pop", l])));
                        o(i.map(|_| x))
                    }
                    "errandNo" => o(ret.errand_refusal(&mut g, x, p.f(2))),
                    "errand" => {
                        let seed = p.v(5).cloned();
                        err(ret.send_on_errand(
                            &mut g,
                            x,
                            p.s(2),
                            p.s(3),
                            p.f(4),
                            seed.as_ref(),
                            p.f(6),
                            (p.f(4), 0.0),
                            shared,
                            rolls,
                        ))
                    }
                    "abroad" => o(companions::abroad_words(g.by_id(x), p.f(2), shared)),
                    "charge" => {
                        ret.charge_errands(&mut g, p.f(1), p.f(2), p.f(3), p.b(4), p.f(5));
                        json!(g.sworn().into_iter().map(|r| r["companion"]["errand"].clone()).collect::<Vec<_>>())
                    }
                    "back" => {
                        let h = haul(p.b(3));
                        o(ret.return_from_errand(&mut g, x, p.f(2), Some(&h), &label).map(errands::Haul::to_value))
                    }
                    "recall" => json!(ret.recall(&mut g, x, p.f(2))),
                    "wake" => {
                        shared = p.b(4);
                        let won = p.b(6);
                        let mut haul_for = |_: &Value| Some(haul(won));
                        let (words, lines, _) =
                            ret.wake(&mut g, p.f(1), (p.f(2), p.f(3)), shared, f64::NAN, &mut haul_for, &label);
                        said.extend(words.into_iter().map(|w| json!(["card", w])));
                        said.extend(lines.into_iter().map(|l| json!(["pop", l])));
                        Value::Null
                    }
                    "witness" => {
                        let st = ids(p.v(2));
                        json!(companions::Retinue::witness(&mut g, p.v(1), &|id| st.iter().any(|s| s == id), now_s))
                    }
                    "devoted" => {
                        let st = ids(p.v(1));
                        o(companions::Retinue::devoted_with_you(&g, &|id| st.iter().any(|s| s == id))
                            .map(|i| g.list[i]["id"].clone()))
                    }
                    "betray" => {
                        let st = ids(p.v(3));
                        let i = companions::Retinue::betrayal_step(
                            &mut g,
                            p.v(1)?,
                            p.f(2),
                            &|id| st.iter().any(|s| s == id),
                            false,
                            now_s,
                            rolls,
                            &pack,
                        );
                        o(i.map(|i| g.list[i]["id"].clone()))
                    }
                    "stars" => match ret.set_stars(&mut g, x, p.v(2), None, now_s) {
                        Ok(set) => json!(set),
                        Err(s) => json!(s),
                    },
                    "give" => {
                        let it = if p.s(2) == Some("sword") { &sword } else { &shield };
                        match ret.give_gear(&mut g, rules, x, it, None, None, p.b(3), p.b(4), now_s) {
                            Ok(_) => Value::Null,
                            Err(s) => json!(s),
                        }
                    }
                    "take" => json!(ret.take_gear(&mut g, x, p.s(2)?, now_s)),
                    _ => return None,
                });
            }
            json!([out, said, slim(&g.list)])
        }
        _ => return None,
    })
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
                if let Ok(dir) = std::env::var("REVENANT_DIFF") {
                    let _ = std::fs::write(format!("{dir}/{name}.{count}.js.json"), want.to_string());
                    let _ = std::fs::write(format!("{dir}/{name}.{count}.rs.json"), got.to_string());
                }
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

/// JS whitespace, not Rust's: U+0085 is no space to `trim` and `\s`, U+FEFF is one; a NaN bearing has no word.
#[test]
fn js_whitespace_and_a_nan_bearing() {
    use dfo_tail::revenant::{events::compass_word, record::first_word};
    assert_eq!(first_word(Some(" \u{85}Ann")), "\u{85}Ann");
    assert_eq!(first_word(Some("\u{feff}Ann Bo")), "Ann");
    assert_eq!(first_word(Some("  ")), "stranger");
    assert_eq!(compass_word(f64::NAN, 1.0), "undefined");
}
