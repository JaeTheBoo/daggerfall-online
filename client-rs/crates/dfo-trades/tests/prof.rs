//! The professions against the JS: src/net/professionLaw.js's tables and rules, the ground's and the bag's laws, the trade's
//! items, and src/net/profBook.js replayed step by step on a scripted door (fixtures from conformance/trades/prof.mjs).

mod common;

use std::collections::{BTreeMap, VecDeque};

use serde_json::{json, Map, Value};

use dfo_items::{Item, ItemRules};
use dfo_trades::professions::book::{
    self, mint_prof_rid, BookLaws, CraftOpts, Need, ProfBook, ProfHost, RecipeView, StorageThrew,
};
use dfo_trades::professions::ground::{self, NodeKey};
use dfo_trades::professions::items;
use dfo_trades::professions::law::{self as l};
use dfo_trades::professions::materials::{self as m, Material};
use dfo_trades::professions::works::{self as w, Work};

// ---- comparing as the JS's JSON reads ----

/// Equal as JSON from the JS: numbers by value, a field absent the same as null.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            let null = Value::Null;
            x.keys().chain(y.keys()).all(|k| same(x.get(k).unwrap_or(&null), y.get(k).unwrap_or(&null)))
        }
        _ => a == b,
    }
}
#[derive(Default)]
struct Report {
    checked: usize,
    failed: Vec<String>,
}
impl Report {
    fn check(&mut self, what: &str, rust: &Value, js: &Value) {
        self.checked += 1;
        if !same(rust, js) {
            self.failed.push(format!("{what}\n  rust: {rust}\n  js:   {js}"));
        }
    }
    fn done(self, name: &str) {
        let n = self.failed.len();
        let head: Vec<String> = self.failed.into_iter().take(25).collect();
        assert!(n == 0, "{name}: {n} of {} differ:\n{}", self.checked, head.join("\n"));
        assert!(self.checked > 0, "{name}: nothing checked");
    }
}

/// JS `Number(v)`.
fn num(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
/// A number as JSON.stringify writes it (NaN and the infinities as null).
fn jn(x: f64) -> Value {
    if x.is_finite() {
        book::jnum(x)
    } else {
        Value::Null
    }
}
fn js<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap()
}
fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn ranks_of(v: &Value) -> Vec<(String, f64)> {
    v.as_object().map(|o| o.iter().map(|(k, r)| (k.clone(), num(r))).collect()).unwrap_or_default()
}
fn find(list: &[Material], key: &str) -> Value {
    js(list.iter().find(|x| x.key == key).unwrap())
}
fn pairs_obj<'a>(p: impl IntoIterator<Item = &'a (&'a str, &'a str)>) -> Value {
    Value::Object(p.into_iter().map(|(k, v)| ((*k).to_string(), Value::from(*v))).collect())
}

// ---- the tables ----

fn rust_tables() -> Vec<(&'static str, Value)> {
    let r = m::rows();
    let wk = w::works();
    let specs: Map<String, Value> = l::PROFESSIONS
        .iter()
        .map(|p| {
            (p.id.to_string(), json!({ "50": l::specialisations(p.id, 50.0), "100": l::specialisations(p.id, 100.0) }))
        })
        .collect();
    let mut t: Vec<(&'static str, Value)> = vec![
        ("PROFESSIONS", js(l::PROFESSIONS)),
        ("DISCIPLINES", js(l::DISCIPLINES)),
        ("RANK_NAMES", js(l::RANK_NAMES)),
        ("TIER_RANKS", js(l::TIER_RANKS)),
        ("TIER_MAX", js(l::TIER_MAX)),
        ("PROF_RANK_MAX", js(l::PROF_RANK_MAX)),
        ("PROF_XP_MAX", js(l::PROF_XP_MAX)),
        ("JOURNEYMAN_RANK", js(l::JOURNEYMAN_RANK)),
        ("HARVEST_XP_PER_TIER", js(l::HARVEST_XP_PER_TIER)),
        ("CRAFTS_ABOVE_JOURNEYMAN", js(l::CRAFTS_ABOVE_JOURNEYMAN)),
        ("SPEC_RANKS", js(l::SPEC_RANKS)),
        ("RESPEC", json!({ "marks": l::RESPEC_MARKS, "days": l::RESPEC_DAYS })),
        ("SPEC_TRIAL_S", js(l::SPEC_TRIAL_S)),
        ("SURVEYOR", js(l::SURVEYOR)),
        ("TROPHY_HUNTER", js(l::TROPHY_HUNTER)),
        ("SPECIALISATIONS", Value::Object(specs)),
        ("DEEP_UNCONFIRMED_PER_DAY", js(l::DEEP_UNCONFIRMED_PER_DAY)),
        ("STORES_MAX", js(l::STORES_MAX)),
        ("WITHDRAW_MAX", js(l::WITHDRAW_MAX)),
        ("PROF_OPS_MAX", js(l::PROF_OPS_MAX)),
        ("PROF_OPS_WINDOW_S", js(l::PROF_OPS_WINDOW_S)),
        ("HARVEST_LATE_S", js(l::HARVEST_LATE_S)),
        ("HARVEST_EARLY_S", js(l::HARVEST_EARLY_S)),
        ("PROF_SWITCH", js(l::PROF_SWITCH)),
        ("HERB_ACT", js(l::HERB_ACT)),
        ("BASKET_ACT", js(l::BASKET_ACT)),
        ("ACT_BANDS", js(l::ACT_BANDS)),
        ("HIGH_HIDES_PER_DAY", js(l::HIGH_HIDES_PER_DAY)),
        ("HIGH_HIDE_TIER", js(l::HIGH_HIDE_TIER)),
        ("PART_CHANCE", js(l::PART_CHANCE)),
        ("BUTCHERY", json!({ "meat": l::BUTCHERY_MEAT, "butcher": l::BUTCHERY_BUTCHER })),
        ("HIDE_YIELD", js(l::HIDE_YIELD)),
        ("ACT_YIELD_MAX", js(l::ACT_YIELD_MAX)),
        ("TRACKER_M", js(l::TRACKER_M)),
        ("SKINNING_KNIFE", js(l::SKINNING_KNIFE)),
        ("KNIFE_CHECKS", js(l::KNIFE_CHECKS)),
        ("KNIFE_REFUSALS", pairs_obj(&l::KNIFE_REFUSALS)),
        ("KNIFE_WHERE", js(l::KNIFE_WHERE)),
        ("KNIFE_WHERE_WORDS", pairs_obj(&l::KNIFE_WHERE_WORDS)),
        ("GROUND_WHERE", js(l::GROUND_WHERE)),
        ("GROUND_WHERE_WORDS", pairs_obj(&l::GROUND_WHERE_WORDS)),
        ("FISH_KEY", js(l::FISH_KEY)),
        ("SLAUGHTERFISH_SCALES", js(l::SLAUGHTERFISH_SCALES)),
        ("HAUL_YIELD", js(l::HAUL_YIELD)),
        ("SCHOOL_FISH", json!({ "plain": l::SCHOOL_FISH_PLAIN, "netter": l::SCHOOL_FISH_NETTER })),
        ("SCHOOL_HAULS_DAY", js(l::SCHOOL_HAULS_DAY)),
        ("FISH_CHANCE", js(l::FISH_CHANCE)),
        ("FISH_ACT", js(l::FISH_ACT)),
        ("MINE_ACT", js(l::MINE_ACT)),
        ("GEM_CHANCE", js(l::GEM_CHANCE)),
        ("PROSPECTOR_GEM", js(l::PROSPECTOR_GEM)),
        ("DEEP_DELVER_MULT", js(l::DEEP_DELVER_MULT)),
        ("CUT_RATIO", js(l::CUT_RATIO)),
        ("CHOP_ACT", js(l::CHOP_ACT)),
        ("HEARTWOOD_CHANCE", js(l::HEARTWOOD_CHANCE)),
        ("FORESTER_MULT", js(l::FORESTER_MULT)),
        ("RESIN_CHANCE", js(l::RESIN_CHANCE)),
        ("TRACE_ACT", js(l::TRACE_ACT)),
        ("SMELT_MAX", js(l::SMELT_MAX)),
        ("FORGE_FEE", js(l::FORGE_FEE)),
        ("WORKBENCH_FEE", js(l::WORKBENCH_FEE)),
        ("LOOM_FEE", js(l::LOOM_FEE)),
        ("MASON_FEE", js(l::MASON_FEE)),
        ("ALCHEMY_FEE", js(l::ALCHEMY_FEE)),
        ("ENCHANT_FEE", js(l::ENCHANT_FEE)),
        ("JEWEL_FEE", js(l::JEWEL_FEE)),
        ("COOK_FIRE", json!({ "kind": l::COOK_FIRE_KIND, "fee": l::COOK_FIRE_FEE })),
        ("STOCK_MAX", js(l::STOCK_MAX)),
        ("BUILDER_STONE_OFF_PCT", js(l::BUILDER_STONE_OFF_PCT)),
        ("FORTIFIER_SAVES_A_SEASON", js(l::FORTIFIER_SAVES_A_SEASON)),
        ("FORTIFIER_WORK", js(l::FORTIFIER_WORK)),
        ("COURT_WRITS_PER_DAY", js(l::COURT_WRITS_PER_DAY)),
        (
            "WRIT_UNITS",
            Value::Object(l::WRIT_UNITS.iter().enumerate().map(|(i, u)| ((i + 1).to_string(), js(u))).collect()),
        ),
        ("WRIT_TIER_WEIGHTS", js(l::WRIT_TIER_WEIGHTS)),
        ("MATERIAL_FAMILIES", js(m::MATERIAL_FAMILIES)),
        ("PLANT_GROUPS", pairs_obj(&m::PLANT_GROUPS)),
        (
            "PLANT_GROUP_TEMPLATES",
            json!({ "p1": m::plant_group_templates("p1"), "p2": m::plant_group_templates("p2") }),
        ),
        ("FOOD_KEYS", js(m::FOOD_KEYS)),
        ("TIER_VALUES", js(m::TIER_VALUES)),
        ("HERB_VALUES", js(m::HERB_VALUES)),
        ("ICON_LODESTONE", js(m::ICON_LODESTONE)),
        ("ICON_IRON", js(m::ICON_IRON)),
        ("ICON_DIAMOND", js(m::ICON_DIAMOND)),
        ("ICON_TWIGS", js(m::ICON_TWIGS)),
        ("ICON_STAFF", js(m::ICON_STAFF)),
        ("ICON_ALOE", js(m::ICON_ALOE)),
        ("ICON_HAIR", js(m::ICON_HAIR)),
        ("ICON_WRAPPINGS", js(m::ICON_WRAPPINGS)),
        ("ICON_SCALES", js(m::ICON_SCALES)),
        ("ICON_FEATHER", js(m::ICON_FEATHER)),
        ("ICON_GARMENT", js(m::ICON_GARMENT)),
        ("ICON_ECTOPLASM", js(m::ICON_ECTOPLASM)),
        (
            "GEM_DFU_PRICES",
            Value::Object(m::GEM_IDS.iter().zip(m::GEM_DFU_PRICES).map(|(k, p)| ((*k).to_string(), jn(p))).collect()),
        ),
        (
            "WOODS",
            Value::Array(
                m::WOODS.iter().map(|(id, name, tier)| json!({ "id": id, "name": name, "tier": tier })).collect(),
            ),
        ),
        ("METALS", js(&r.metals)),
        ("ORES", js(&r.ores)),
        ("INGOTS", js(&r.ingots)),
        ("STONES", js(&r.stones)),
        ("MORTAR", js(&r.mortar)),
        ("GEMS", js(&r.gems)),
        ("GRADED_GEMS", js(&r.graded_gems)),
        ("DAEDRA_HEART", js(&r.daedra_heart)),
        ("SIEGE_GEM", js(&r.siege_gem)),
        ("LOGS", js(&r.logs)),
        ("PLANKS", js(&r.planks)),
        ("CHARCOAL", js(&r.charcoal)),
        ("RESIN", js(&r.resin)),
        ("HEARTWOOD", js(&r.heartwood)),
        ("RAM_KIT", js(&r.ram_kit)),
        ("PARTS", js(&r.parts)),
        ("HIDES", js(&r.hides)),
        ("CURED_LEATHER", js(&r.cured_leather)),
        ("HARDENED_LEATHER", js(&r.hardened_leather)),
        ("CLOTHS", js(&r.cloths)),
        ("PEARL", js(&r.pearl)),
        ("REAGENTS", js(&r.reagents)),
        ("ARCANE_ESSENCE", js(&r.arcane_essence)),
        ("LINEN", find(&r.cloths, "cloth:linen")),
        ("WOOL", find(&r.cloths, "cloth:wool")),
        ("SILK", find(&r.cloths, "cloth:silk")),
        ("STANDARD_SILK", find(&r.cloths, "cloth:standard")),
        ("CUT_STONE", find(&r.stones, "stone:cut")),
        ("ROUGH_STONE", find(&r.stones, "stone:rough")),
        ("OAK_PLANK", find(&r.planks, "plank:oak")),
        ("PINE_PLANK", find(&r.planks, "plank:pine")),
        ("MINED_KEYS", js(m::mined_keys())),
        ("LOOSE_ONLY_KEYS", js(m::loose_only_keys())),
        ("INGREDIENT_KEYS", js(m::ingredient_key_list())),
        ("MINING_TEMPLATES", js(r.mining_templates())),
        ("WOOD_TEMPLATES", js(r.wood_templates())),
        ("HIDE_TEMPLATES", js(r.hide_templates())),
        ("MASONRY_TEMPLATES", js([&r.mortar])),
        ("ESSENCE_TEMPLATES", js([&r.arcane_essence])),
        ("BEAR_HIDE", js(r.bear_hide())),
        ("STOCKS", js(m::stocks())),
        ("SMITH_STOCK", js(m::stock_of_counter("smith"))),
        ("FURNISHER_STOCK", js(m::stock_of_counter("furnisher"))),
        ("WEAVERS_STOCK", js(m::stock_of_counter("weavers"))),
        ("APOTHECARY_STOCK", js(m::stock_of_counter("apothecaries"))),
        ("COUNTER_ONLY", js(m::counter_only())),
        ("NO_PACK_FORM", js(m::NO_PACK_FORM)),
        ("SMELT_RECIPES", js(&wk.smelt)),
        ("BURN_RECIPES", js(&wk.burn)),
        ("SAW_RECIPES", js(&wk.saw)),
        ("CURE_RECIPES", js(&wk.cure)),
        ("WEAVE_RECIPES", js(&wk.weave)),
        ("SPIN_RECIPES", js(&wk.spin)),
        ("MASON_RECIPES", js(&wk.mason)),
        ("TRANSMUTE_RECIPES", js(&wk.transmute)),
        ("WORK_RECIPES", js(wk.all().collect::<Vec<&Work>>())),
        ("EMBER_MADE", js(w::ember_made())),
        ("DAEDRIC_EMBERS", js(w::DAEDRIC_EMBERS)),
        ("LINEN_FIBRE", js(w::LINEN_FIBRE)),
        ("LINEN_IN", js(w::LINEN_IN)),
        ("WOOL_FURS", js(w::WOOL_FURS)),
        ("SPIN_IN", js(w::SPIN_IN)),
        ("MORTAR_BATCH", js(w::MORTAR_BATCH)),
        ("TRANSMUTE_LADDER", js(w::TRANSMUTE_LADDER)),
        ("TRANSMUTER", js(w::TRANSMUTER)),
        ("TRANSMUTE_IN", js(w::TRANSMUTE_IN)),
        ("TRANSMUTE_MERCURY", js(w::TRANSMUTE_MERCURY)),
        ("DUNGEON_ID_MAX", js(ground::DUNGEON_ID_MAX)),
        ("CARRIED_MAX", js(ground::CARRIED_MAX)),
        ("DEPOSIT_MAX", js(ground::DEPOSIT_MAX)),
        ("LOOSE_ORIGIN", js(ground::LOOSE_ORIGIN)),
        ("WITNESS_TILE", js(ground::WITNESS_TILE)),
        ("WITNESS_TILES_ASK", js(ground::WITNESS_TILES_ASK)),
        ("TILES_SPAN", js(ground::TILES_SPAN)),
        ("PROF_KEPT_KEY", js(book::PROF_KEPT_KEY)),
        ("PROF_QUEUE_MS", js(book::PROF_QUEUE_MS)),
        ("PROF_TRIES", js(book::PROF_TRIES)),
        ("PROF_RETRY_MS", js(book::PROF_RETRY_MS)),
        ("PROF_PUMP_MS", js(book::PROF_PUMP_MS)),
        ("PUMP_IDLE_MAX_MS", js(book::PUMP_IDLE_MAX_MS)),
        ("PROF_WRITS_CACHE_MS", js(book::PROF_WRITS_CACHE_MS)),
        ("PROF_PIXELS_MAX", js(book::PROF_PIXELS_MAX)),
        ("PROF_DUNGEONS_MAX", js(book::PROF_DUNGEONS_MAX)),
        ("PROF_REFRESH_BACKOFF_MS", js(book::PROF_REFRESH_BACKOFF_MS)),
        ("PROF_GROUND_ASK_GAP_MS", js(book::PROF_GROUND_ASK_GAP_MS)),
        ("PROF_STATE_READS", js(book::PROF_STATE_READS)),
        ("PROF_CLOSED_RECHECK_MS", js(book::PROF_CLOSED_RECHECK_MS)),
        ("SEAT_REFUSALS", js(book::SEAT_REFUSALS)),
        ("PROF_SEAT_RETRY_MS", js(book::PROF_SEAT_RETRY_MS)),
        ("PROF_ITEM_GROUP", js(items::PROF_ITEM_GROUP)),
    ];
    let dishes: Map<String, Value> = items::dish_food_rows()
        .into_iter()
        .map(|(tpl, f)| {
            let row = json!({ "name": f.name, "satiety": f.satiety, "keeps": f.keeps, "raw": f.raw, "thirst": f.thirst,
                "stale": f.stale, "cooks": f.cooks });
            (tpl.to_string(), row)
        })
        .collect();
    t.push(("DISH_FOOD_ROWS", Value::Object(dishes)));
    t
}

#[test]
fn law_tables() {
    let f = common::fixture("prof", "law.json");
    let mut r = Report::default();
    for (name, rust) in rust_tables() {
        let js = f["tables"].get(name).unwrap_or_else(|| panic!("no table {name} in the fixture"));
        r.check(name, &rust, js);
    }
    r.done("tables");
}

// ---- the rules ----

fn work_of(id: &Value) -> Option<&'static Work> {
    w::smelt_recipe(s(id))
}
fn node_key(k: Option<NodeKey>) -> Value {
    match k {
        None => Value::Null,
        Some(NodeKey::Body { day, id }) => json!({ "kind": "body", "day": day, "id": id }),
        Some(NodeKey::Haul { x, y, day, id }) => json!({ "kind": "haul", "x": x, "y": y, "day": day, "id": id }),
        Some(NodeKey::Dvein { dungeon, day, slot }) => {
            json!({ "kind": "dvein", "dungeon": dungeon, "day": day, "slot": slot })
        }
        Some(NodeKey::Node { kind, x, y, day, slot }) => {
            json!({ "kind": kind, "x": x, "y": y, "day": day, "slot": slot })
        }
    }
}
fn recipe_view(v: &Value) -> RecipeView {
    let o = |k: &str| v[k].as_str().map(String::from);
    RecipeView {
        profession: o("profession"),
        rank: num(&v["rank"]),
        later: v["later"] == Value::Bool(true),
        spec: o("spec"),
        inputs: v["inputs"]
            .as_array()
            .map(|a| a.iter().map(|i| Need { key: s(&i["key"]).into(), n: num(&i["n"]) }).collect())
            .unwrap_or_default(),
        family: o("family"),
        kind: o("kind"),
        product: o("product"),
        gem: o("gem"),
        takes_heartwood: v["takesHeartwood"] == Value::Bool(true),
        takes_cracked: v["takesCracked"] == Value::Bool(true),
        counter_made: v["counterMade"] == Value::Bool(true),
        temperable: v["temperable"] == Value::Bool(true),
    }
}

/// One case of the law, by the JS function's name: None for a name this crate does not answer.
fn law_case(name: &str, a: &[Value], recipes: &Value) -> Option<Value> {
    let n = |i: usize| num(&a[i]);
    let b = |i: usize| a[i] == Value::Bool(true);
    Some(match name {
        "trackOf" => js(l::track_of(s(&a[0]))),
        "disciplinesOf" => js(l::disciplines_of(s(&a[0]))),
        "disciplineName" => js(l::discipline_name(s(&a[0]))),
        "isProfession" => js(l::is_profession(opt_str(&a[0]))),
        "professionName" => js(l::profession_name(s(&a[0]))),
        "isGathering" => js(l::is_gathering(s(&a[0]))),
        "SPECIALISATIONS" => js(l::specialisations(s(&a[0]), n(1))),
        "xpForRank" => jn(l::xp_for_rank(n(0))),
        "rankName" => js(l::rank_name(n(0))),
        "topTierOf" => js(l::top_tier_of(n(0))),
        "herbXpTier" => jn(l::herb_xp_tier(n(0))),
        "haulTier" => jn(l::haul_tier(n(0))),
        "fishBand" => jn(l::fish_band(n(0))),
        "tierOpen" => js(l::tier_open(n(0), n(1))),
        "harvestXp" => jn(l::harvest_xp(n(0), n(1), b(2))),
        "smeltXp" => jn(w::smelt_xp(n(0), n(1), n(2))),
        "ringBand" => jn(l::ring_band(n(0), n(1))),
        "traceTolerance" => jn(l::trace_tolerance(n(0), n(1))),
        "rankOfXp" => jn(l::rank_of_xp(if a[0].is_null() { f64::NAN } else { n(0) })),
        "writXp" => jn(l::writ_xp(n(0))),
        "specsAt" => {
            let (p, q) = l::specs_at(&a[0]);
            json!({ "50": p, "100": q })
        }
        "respecLockUntil" => l::respec_lock_until(&a[0], n(1)).map_or(Value::Null, jn),
        "specTrialUntil" => l::spec_trial_until(&a[0], n(1), n(2)).map_or(Value::Null, jn),
        "specTrialShown" => js(l::spec_trial_shown(&a[0], &dfo_travel::js::num_str(n(1)), n(2))),
        "specDiscipline" => js(l::spec_discipline(s(&a[0]))),
        "specOk" => js(l::spec_ok(s(&a[0]), n(1), s(&a[2]))),
        "specOf" => js(l::spec_of(s(&a[0]), n(1), s(&a[2]))),
        "profSwitchOf" => js(l::prof_switch_of(opt_str(&a[0]))),
        "PROF_RID_RE" => js(l::prof_rid_ok(s(&a[0]))),
        "actBand" => jn(l::act_band(n(0))),
        "basketStep" => jn(l::basket_step(n(0))),
        "regionPlantGroup" => js(m::region_plant_group(n(0))),
        "plantGroupFor" => js(m::plant_group_for(n(0) as i64, n(1))),
        "herbKey" => js(m::herb_key(n(0) as i64, n(1))),
        "foodKey" => js(m::food_key(n(0), opt_str(&a[1]))),
        "gemTierOfPrice" => jn(m::gem_tier_of_price(n(0))),
        "looseOnly" => js(m::loose_only(s(&a[0]))),
        "gemGradeOfKey" => js(m::gem_grade_of_key(s(&a[0]))),
        "woodOf" => js(m::wood_of(s(&a[0]))),
        "stockOf" => js(m::stock_of(s(&a[0]))),
        "withdrawable" => js(m::withdrawable(s(&a[0]))),
        "minedMaterial" => js(m::mined_material(s(&a[0]))),
        "material" => js(m::material(s(&a[0]))),
        "keyTemplate" => js(m::key_template(s(&a[0]))),
        "ingredientKeys" => js(m::ingredient_keys(n(0))),
        "herbTier" => js(m::herb_tier(n(0) as i64)),
        "professionOfFamily" => js(m::profession_of_family(s(&a[0]))),
        "hideOfFoe" => js(m::hide_of_foe(n(0))),
        "trophyHunted" => js(l::trophy_hunted(opt_str(&a[0]), n(1), a[2].as_bool())),
        "tugWindow" => jn(l::tug_window(b(0))),
        "waitMult" => jn(l::wait_mult(n(0), b(1))),
        "throwM" => jn(l::throw_m(n(0))),
        "strikesFor" => jn(l::strikes_for(n(0))),
        "glintsMax" => jn(l::glints_max(n(0))),
        "chopsFor" => jn(l::chops_for(n(0), b(1))),
        "cutsMax" => jn(l::cuts_max(n(0), b(1))),
        "tracePoints" => jn(l::trace_points(n(0))),
        "pickAxeBand" => jn(l::pick_axe_band(n(0), n(1))),
        "woodAxeBand" => jn(l::wood_axe_band(n(0), n(1))),
        "knifeBand" => jn(l::knife_band(n(0), n(1))),
        "workEmbers" => jn(w::work_embers(work_of(&a[0]), n(1))),
        "workOpen" => js(w::work_open(work_of(&a[0]), n(1))),
        "workSpecRank" => jn(w::work_spec_rank(work_of(&a[0])?)),
        "workSpecOk" => js(w::work_spec_ok(work_of(&a[0]), opt_str(&a[1]["50"]), opt_str(&a[1]["100"]))),
        "workPer" => {
            let at = a[1].clone();
            jn(w::work_per(work_of(&a[0])?, &|p| at.get(p).and_then(Value::as_str).map(String::from)))
        }
        "smeltOrigin" => {
            let bought: Vec<f64> = a[2].as_array().unwrap().iter().map(num).collect();
            let (own, b2) = w::smelt_origin(work_of(&a[0])?, n(1), &bought);
            json!({ "own": own, "bought": b2 })
        }
        "craftXpCap" => jn(l::craft_xp_cap(s(&a[0]), &ranks_of(&a[1]))),
        "craftLimit" => js(l::craft_limit(s(&a[0]), &ranks_of(&a[1]), n(2))),
        "craftLimitOf" => js(l::craft_limit_of(a[0].as_array().unwrap(), s(&a[1]))),
        "creditedXp" => jn(l::credited_xp(n(0), n(1))),
        "isBuilder" => js(l::is_builder(opt_str(&a[0]["50"]))),
        "isFortifier" => js(l::is_fortifier(opt_str(&a[0]["100"]))),
        "isSiegewright" => js(l::is_siegewright(opt_str(&a[0]["100"]))),
        "fortificationStone" => jn(l::fortification_stone(n(0), b(1))),
        "fortificationNeeds" => {
            let needs: Vec<(String, Value)> =
                a[0].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            Value::Object(w::fortification_needs(&needs, b(1)).into_iter().collect())
        }
        "fortifierReady" => js(l::fortifier_ready(if a[0].is_null() { f64::NAN } else { n(0) })),
        "wallsOnCapture" => {
            let (tier, saved) = l::walls_on_capture(n(0), b(1), n(2));
            json!({ "tier": tier, "saved": saved })
        }
        "courtWritCount" => jn(l::court_writ_count(n(0))),
        "writPay" => jn(l::writ_pay(n(0), n(1))),
        "writRenown" => jn(l::writ_renown(n(0), n(1))),
        "pixelKey" => js(ground::pixel_key(&a[0], &a[1])),
        "pixelOk" => js(ground::pixel_ok(n(0), n(1))),
        "tileOf" => {
            let (x, y) = ground::tile_of(n(0), n(1));
            json!([x, y])
        }
        "dungeonOk" => js(ground::dungeon_ok(n(0))),
        "parseNodeKey" => node_key(ground::parse_node_key(s(&a[0]))),
        "factConfirmed" => js(ground::fact_confirmed(&a[0])),
        "tileOk" => js(ground::tile_ok(n(0), n(1))),
        "tileKey" => js(ground::tile_key(n(0), n(1))),
        "unpackTile" => ground::unpack_tile(n(0), n(1), &a[2])
            .map_or(Value::Null, |p| js(p.iter().map(|(x, y)| [*x, *y]).collect::<Vec<_>>())),
        "carriedTotal" => jn(ground::carried_total(Some(&a[0]).filter(|v| !v.is_null()))),
        "clampCarried" => {
            let c = ground::clamp_carried(&a[0], n(1));
            json!({ "own": c.own, "bought": c.bought, "gold": c.gold })
        }
        "carriedUsable" => jn(ground::carried_usable(&a[0], n(1))),
        "carriedWorkable" => jn(ground::carried_workable(&a[0], n(1))),
        "extraStored" => js(ground::extra_stored(&a[0])),
        "mintProfRid" => {
            let bytes: Vec<u8> = a[0].as_array().unwrap().iter().map(|x| num(x) as u8).collect();
            js(mint_prof_rid(&bytes.try_into().unwrap()))
        }
        "recipeInputs" => {
            let v = recipe_view(&recipes[s(&a[0])]);
            let list = ProfBook::recipe_inputs(&v, b(1), b(2), b(3));
            js(list.iter().map(|i| json!({ "key": i.key, "n": i.n })).collect::<Vec<_>>())
        }
        "recipeOpen" => {
            let v = recipe_view(&recipes[s(&a[0])]);
            js(ProfBook::recipe_open(&v, n(1), a[2].get("100")))
        }
        _ => return None,
    })
}

#[test]
fn law_cases() {
    let f = common::fixture("prof", "law.json");
    let mut r = Report::default();
    let mut unread = BTreeMap::new();
    for c in f["cases"].as_array().unwrap() {
        let (name, args) = (s(&c[0]), c[1].as_array().unwrap());
        match law_case(name, args, &f["recipes"]) {
            Some(rust) => r.check(&format!("{name}{}", c[1]), &rust, &c[2]),
            None => *unread.entry(name.to_string()).or_insert(0) += 1,
        }
    }
    assert!(unread.is_empty(), "cases no rule answers: {unread:?}");
    r.done("law cases");
}

// ---- the items ----

#[test]
fn items_cases() {
    let f = common::fixture("prof", "items.json");
    let rules = ItemRules::default();
    let mut r = Report::default();
    for c in f["cases"].as_array().unwrap() {
        let (name, a) = (s(&c[0]), c[1].as_array().unwrap());
        let b = |i: usize| a[i] == Value::Bool(true);
        let rust = match name {
            "foodTemplate" => js(items::food_template(s(&a[0]), b(1))),
            "mintMaterialItem" => js(items::mint_material_item(&rules, s(&a[0]), b(1))),
            "materialLabel" => js(items::material_label(&rules, s(&a[0]), b(1))),
            "materialCountLabel" => js(items::material_count_label(&rules, s(&a[0]), num(&a[1]), b(2))),
            "withdrawIntoPack" => {
                let mut list: Vec<Item> = Vec::new();
                let added = items::withdraw_into_pack(&rules, &mut list, s(&a[0]), num(&a[1]), b(2), b(3), b(4));
                json!({ "added": added, "items": list })
            }
            "knifeCustomItemsForGroup" => js(items::knife_custom_items_for_group(s(&a[0]), b(1))),
            "DISH_FOOD_ROWS" => js(items::dish_food_rows()
                .into_iter()
                .map(|(t, f)| {
                    json!([t, { "name": f.name, "satiety": f.satiety, "keeps": f.keeps, "raw": f.raw,
                    "thirst": f.thirst, "stale": f.stale, "cooks": f.cooks }])
                })
                .collect::<Vec<_>>()),
            "FOOD" => continue,
            other => panic!("no item rule {other}"),
        };
        r.check(&format!("{name}{}", c[1]), &rust, &c[2]);
    }
    r.done("items");
}

#[test]
fn dish_foods_registered() {
    items::register_dish_foods();
    for (t, name) in
        [(685, "Hunter's Stew"), (686, "Fisherman's Supper"), (687, "Orchard Tart"), (688, "Feast of the Hearth")]
    {
        let f = dfo_travel::survival::food_of_template(t).unwrap();
        assert_eq!(f.name, name);
    }
}

// ---- the book, replayed ----

struct Laws(BTreeMap<String, RecipeView>);
impl BookLaws for Laws {
    fn recipe(&self, id: &str) -> Option<RecipeView> {
        self.0.get(id).cloned()
    }
    fn chain_plan(
        &self,
        _inputs: &[Need],
        _workable: &dyn Fn(&str) -> f64,
        _track: &dyn Fn(&str) -> Value,
        _room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>> {
        None
    }
}

struct Fake {
    t: f64,
    character: Option<String>,
    account: Option<String>,
    rid: u64,
    /// None: no storage; `throws`: every read and write throws.
    store: Option<BTreeMap<String, String>>,
    throws: bool,
    queue: VecDeque<Value>,
    pays: VecDeque<Value>,
    calls: Vec<Value>,
    sleeps: Vec<f64>,
    log: Vec<Value>,
    unscripted: usize,
    refusals: Value,
    laws: Laws,
    /// The bag and the pack (the fixture's `carryHands`): None for a book that carries nothing.
    carry: Option<Hands>,
    flush: bool,
}
/// The fixture's hands: 50 of room a material; `tracked` ones give past it, stamp each take, flush and hold Embers.
struct Hands {
    tracked: bool,
    inv: BTreeMap<String, f64>,
    stamps: Vec<Value>,
    embers: f64,
    /// Each take's undo: its material (None for Embers), units and stamp.
    undo: Vec<(Option<String>, f64, Value)>,
}
impl Hands {
    fn held(&self, k: &str) -> f64 {
        self.inv.get(k).copied().unwrap_or(0.0)
    }
    fn room(&self, k: &str) -> f64 {
        f64::max(0.0, 50.0 - self.held(k))
    }
    fn add(&mut self, k: &str, n: f64) {
        *self.inv.entry(k.into()).or_insert(0.0) += n;
    }
}
impl ProfHost for Fake {
    fn now(&self) -> f64 {
        self.t
    }
    fn character(&self) -> Option<String> {
        self.character.clone()
    }
    fn account(&self) -> Option<String> {
        self.account.clone()
    }
    fn rid(&mut self) -> String {
        self.rid += 1;
        format!("r{}", self.rid)
    }
    fn sleep(&mut self, ms: f64) {
        self.sleeps.push(ms);
        self.t += ms;
    }
    fn random(&mut self) -> f64 {
        0.5
    }
    fn storage_get(&self, key: &str) -> Result<Option<String>, StorageThrew> {
        if self.throws {
            return Err(StorageThrew);
        }
        Ok(self.store.as_ref().and_then(|s| s.get(key).cloned()))
    }
    fn storage_set(&mut self, key: &str, text: &str) -> Result<(), StorageThrew> {
        if self.throws {
            return Err(StorageThrew);
        }
        if let Some(s) = self.store.as_mut() {
            s.insert(key.into(), text.into());
        }
        Ok(())
    }
    fn door(&mut self, method: &str, args: Vec<Value>) -> Option<Value> {
        self.calls.push(json!([method, args]));
        let Some(a) = self.queue.pop_front() else {
            self.unscripted += 1;
            return None;
        };
        if a.get("throw") == Some(&Value::Bool(true)) {
            return None;
        }
        Some(a["r"].clone())
    }
    fn refusal_text(&self, error: Option<&str>) -> String {
        let t = error.and_then(|e| self.refusals.get(e)).unwrap_or(&self.refusals["server"]);
        s(t).into()
    }
    fn laws(&self) -> &dyn BookLaws {
        &self.laws
    }
    fn station_refund(&mut self, v: &str, rs: &str) {
        self.log.push(json!(["refund", v, rs]));
    }
    fn pay(&mut self, tag: &str) -> Value {
        self.log.push(json!(["pay", tag]));
        self.pays.pop_front().unwrap_or_else(|| json!({ "ok": true, "st": null }))
    }
    fn mint_withdrawal(&mut self, material: &Value, qty: &Value) {
        self.log.push(json!(["mint", material, qty]));
    }
    fn mint_craft(&mut self, data: &Value, kept: &Value) {
        self.log.push(json!(["mintCraft", data, kept]));
    }
    fn carrying(&self) -> bool {
        self.carry.is_some()
    }
    fn carry_held(&self, k: &str) -> f64 {
        self.carry.as_ref().map_or(0.0, |c| c.held(k))
    }
    fn carry_room(&self, k: &str) -> f64 {
        self.carry.as_ref().map_or(0.0, |c| c.room(k))
    }
    fn carry_mint(&mut self, k: &str, n: f64) -> Value {
        let c = self.carry.as_mut().unwrap();
        let put = n.min(c.room(k));
        c.add(k, put);
        self.log.push(json!(["cmint", k, n]));
        json!({ "bag": put, "pack": 0, "left": n - put })
    }
    fn carry_give(&mut self, k: &str, n: f64) -> Option<Value> {
        let c = self.carry.as_mut().filter(|c| c.tracked)?;
        c.add(k, n);
        self.log.push(json!(["give", k, n]));
        Some(json!({ "bag": 0, "pack": n, "over": 0 }))
    }
    fn carry_take(&mut self, k: &str, n: f64, stamp: &str, order: &str, counter: bool) -> (f64, u64) {
        let c = self.carry.as_mut().unwrap();
        let taken = f64::max(0.0, n.min(c.held(k)));
        c.add(k, -taken);
        let nul = |x: &str| if x.is_empty() { Value::Null } else { Value::from(x) };
        self.log.push(json!(["take", k, n, nul(stamp), nul(order), counter]));
        if c.tracked && !stamp.is_empty() {
            c.stamps.push(json!({ "id": stamp, "material": k, "qty": taken, "order": nul(order) }));
        }
        c.undo.push((Some(k.into()), taken, nul(stamp)));
        (taken, (c.undo.len() - 1) as u64)
    }
    fn carry_back(&mut self, token: u64) {
        let c = self.carry.as_mut().unwrap();
        let (k, taken, stamp) = c.undo[token as usize].clone();
        let k = k.unwrap();
        c.add(&k, taken);
        self.log.push(json!(["back", k, taken]));
        c.stamps.retain(|t| t["id"] != stamp);
    }
    fn carry_tracked(&self) -> bool {
        self.carry.as_ref().is_some_and(|c| c.tracked)
    }
    fn carry_stamped(&self, id: &str) -> bool {
        self.carry.as_ref().is_some_and(|c| c.stamps.iter().any(|t| t["id"] == id))
    }
    fn carry_unstamp(&mut self, id: &str) {
        self.log.push(json!(["unstamp", id]));
        if let Some(c) = self.carry.as_mut() {
            c.stamps.retain(|t| t["id"] != id);
        }
    }
    fn carry_stamps(&self) -> Option<Vec<Value>> {
        self.carry.as_ref().filter(|c| c.tracked).map(|c| c.stamps.clone())
    }
    fn carry_flush(&mut self) -> Option<bool> {
        self.carry.as_ref().filter(|c| c.tracked)?;
        self.log.push(json!(["flush"]));
        Some(self.flush)
    }
    fn carry_embers(&self) -> Option<f64> {
        self.carry.as_ref().filter(|c| c.tracked).map(|c| c.embers)
    }
    fn carry_embers_take(&mut self, n: f64) -> (f64, u64) {
        let c = self.carry.as_mut().unwrap();
        let taken = n.min(c.embers);
        c.embers -= taken;
        self.log.push(json!(["embersTake", n]));
        c.undo.push((None, taken, Value::Null));
        (taken, (c.undo.len() - 1) as u64)
    }
    fn carry_embers_back(&mut self, token: u64) {
        let c = self.carry.as_mut().unwrap();
        let taken = c.undo[token as usize].1;
        c.embers += taken;
        self.log.push(json!(["embersBack", taken]));
    }
}

fn arg(a: &[Value], i: usize) -> Value {
    a.get(i).cloned().unwrap_or(Value::Null)
}
fn on(a: &[Value], i: usize) -> bool {
    a.get(i) == Some(&Value::Bool(true))
}
fn opt_v(v: Option<Value>) -> Value {
    v.unwrap_or(Value::Null)
}

fn step(bk: &mut ProfBook, h: &mut Fake, op: &str, a: &[Value]) -> Value {
    let sa = |i: usize| s(a.get(i).unwrap_or(&Value::Null)).to_string();
    match op {
        "refresh" => bk.refresh(h, on(a, 0)),
        "stale" => js(bk.stale(h)),
        "closed" => js(bk.closed(h, &sa(0))),
        "track" => bk.track(h, &sa(0)),
        "limit" => js(bk.limit(&sa(0))),
        "store" => bk.store(&sa(0)),
        "held" => {
            let k = sa(0);
            json!([
                bk.stores_held(&k),
                bk.stores_workable(&k),
                bk.held(h, &k),
                bk.workable(h, &k),
                bk.walled(h, &k),
                bk.carried(&k),
                bk.silver(&k),
                bk.carry_full(h, &k),
                bk.embers(h)
            ])
        }
        "storesFull" => {
            json!([bk.stores_full(h, &sa(0)), ProfBook::full_words(h), bk.gone(h, &sa(1), "vein")])
        }
        "applyStore" => {
            bk.apply_store_heard(h, &arg(a, 0));
            Value::Null
        }
        "pixel" => json!([opt_v(bk.pixel(h, &a[0], &a[1])), bk.pixel_wanted(h, &a[0], &a[1])]),
        "askPixels" => Value::Array(bk.ask_pixels(h, a[0].as_array().unwrap())),
        "dungeon" => json!([opt_v(bk.dungeon(h, &a[0])), bk.dungeon_wanted(h, &a[0])]),
        "askDungeon" => js(bk.ask_dungeon(h, &a[0])),
        "groundTile" => {
            let t = bk.ground_tile(h, num(&a[0]), num(&a[1]));
            let t = t.map_or(
                Value::Null,
                |(day, px)| json!({ "day": day, "pixels": px.iter().map(|(x, y)| [*x, *y]).collect::<Vec<_>>() }),
            );
            json!([t, bk.ground_key(h)])
        }
        "askGround" => js(bk.ask_ground(h, a[0].as_array().unwrap())),
        "gone" => json!([bk.taken(&sa(0), &sa(1)), bk.counting(h, &sa(0), &sa(1)), bk.gone(h, &sa(0), &sa(1))]),
        "harvest" => bk.harvest(h, &a[0]),
        "pending" => {
            json!([bk.pending_harvests(h), bk.pending_withdrawals(h), bk.pending_crafts(h), bk.pending_deposits(h)])
        }
        "pump" => match bk.pump(h) {
            None => Value::Null,
            Some(list) => Value::Array(
                list.into_iter().map(|(hv, r, rank)| json!([hv, r, rank.map_or(Value::Null, jn)])).collect(),
            ),
        },
        "withdraw" => bk.withdraw(h, &a[0], &a[1]),
        "settle" => Value::Array(bk.settle(h, on(a, 0))),
        "deposit" => {
            let order = a.get(2).and_then(Value::as_str).unwrap_or("all").to_string();
            bk.deposit(h, &sa(0), &a[1], &order, on(a, 3))
        }
        "craft" => {
            let o = arg(a, 1);
            let d = CraftOpts::default();
            let or = |k: &str, dflt: Value| o.get(k).cloned().unwrap_or(dflt);
            let opts = CraftOpts {
                clean: o["clean"] == Value::Bool(true),
                name: or("name", d.name.clone()),
                heartwood: o["heartwood"] == Value::Bool(true),
                fee: or("fee", d.fee.clone()),
                dye: or("dye", d.dye.clone()),
                seat: or("seat", d.seat.clone()),
                cracked: o["cracked"] == Value::Bool(true),
                chain: o["chain"] != Value::Bool(false),
                master: or("master", d.master.clone()),
                pay: o["pay"] == Value::Bool(true),
            };
            bk.craft(h, &sa(0), &opts)
        }
        "brew" => {
            let fee = a.get(2).cloned().unwrap_or(json!(0));
            bk.brew(h, &sa(0), &arg(a, 1), &fee, &arg(a, 3), on(a, 4))
        }
        "disenchant" => bk.disenchant(h, &a[0], &arg(a, 1), on(a, 2)),
        "temper" => bk.temper(h, &sa(0), &a[1], &arg(a, 2), on(a, 3)),
        "reforge" => bk.reforge(h, &a[0], &a.get(1).cloned().unwrap_or(json!(0)), on(a, 2)),
        "stock" => bk.stock(h, &a[0], &a[1]),
        "forgetWrits" => {
            bk.forget_writs();
            Value::Null
        }
        "writs" => bk.writs(h, &a[0], on(a, 1)),
        "deliver" => bk.deliver(h, &a[0], &a[1], &arg(a, 2)),
        "craftDeliver" => bk.craft_deliver(h, &a[0], &arg(a, 1), &arg(a, 2)),
        "smelt" => bk.smelt(h, &a[0], num(&a[1]), on(a, 2), on(a, 3), a.get(4).and_then(Value::as_str)),
        "choose" => bk.choose(h, &sa(0), num(&a[1]), &a[2], arg(a, 3).get("trial").and_then(Value::as_bool)),
        "clock" => {
            h.t += num(&a[0]);
            Value::Null
        }
        "character" => {
            h.character = a[0].as_str().map(String::from);
            Value::Null
        }
        "account" => {
            h.account = a[0].as_str().map(String::from);
            Value::Null
        }
        other => panic!("no op {other}"),
    }
}

#[test]
fn book_replays() {
    let f = common::fixture("prof", "book.json");
    let recipes: BTreeMap<String, RecipeView> =
        f["recipes"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), recipe_view(v))).collect();
    let mut r = Report::default();
    for sc in f["scenarios"].as_array().unwrap() {
        let name = s(&sc["name"]);
        let opts = &sc["opts"];
        let storage = opts.get("storage").cloned().unwrap_or(json!("map"));
        let mut h = Fake {
            t: 1_760_000_000_000.0,
            character: Some("c1".into()),
            account: Some("a1".into()),
            rid: 0,
            store: (storage == json!("map")).then(BTreeMap::new),
            throws: storage == json!("throw"),
            queue: VecDeque::new(),
            pays: VecDeque::new(),
            calls: Vec::new(),
            sleeps: Vec::new(),
            log: Vec::new(),
            unscripted: 0,
            refusals: f["refusals"].clone(),
            laws: Laws(recipes.clone()),
            carry: opts.get("carry").and_then(Value::as_str).map(|kind| Hands {
                tracked: kind == "tracked",
                inv: opts["inv"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), num(v))).collect(),
                stamps: Vec::new(),
                embers: num(&opts["embers"]),
                undo: Vec::new(),
            }),
            flush: true,
        };
        let mut bk = ProfBook::new(opts.get("turnMs").map_or(0.0, num));
        for (i, st) in sc["steps"].as_array().unwrap().iter().enumerate() {
            let op = s(&st["op"]);
            let at = format!("{name}/{i}/{op}");
            h.queue = st.get("door").and_then(Value::as_array).cloned().unwrap_or_default().into();
            h.pays = st.get("pays").and_then(Value::as_array).cloned().unwrap_or_default().into();
            h.flush = st.get("flush") != Some(&Value::Bool(false));
            h.calls.clear();
            h.sleeps.clear();
            h.log.clear();
            let args = st.get("args").and_then(Value::as_array).cloned().unwrap_or_default();
            let answer = step(&mut bk, &mut h, op, &args);
            r.check(&format!("{at} answer"), &answer, &st["answer"]);
            r.check(&format!("{at} calls"), &Value::Array(h.calls.clone()), &st["calls"]);
            r.check(&format!("{at} sleeps"), &js(&h.sleeps), &st["sleeps"]);
            r.check(&format!("{at} log"), &Value::Array(h.log.clone()), &st["log"]);
            r.check(&format!("{at} clock"), &jn(h.t), &st["t"]);
            r.check(&format!("{at} state"), &bk.state_json(), &st["state"]);
            let kept = h
                .store
                .as_ref()
                .and_then(|s| s.get(book::PROF_KEPT_KEY))
                .map_or(Value::Null, |t| serde_json::from_str(t).unwrap());
            r.check(&format!("{at} kept"), &kept, &st["kept"]);
            assert!(h.queue.is_empty() && h.unscripted == 0, "{at}: the door's script is off");
        }
    }
    r.done("book");
}
