//! The crafts' rules the judge runs (item/itemActs.js CRAFT_RULES, realmActRules.js ACT_RULES) over the home's copy of
//! the character: hone, reforge, the Imbue, the gems' setting, unsetting and extraction, the curse lifted, the imprint,
//! the salvage, the fletching, the potion maker's mix and the fire's cook. Each is rolled on the home's seed (`a.r`, `craft:<kind>:<seed>`), finds its piece by the uid the home gave
//! it, in the pack alone, and runs reforge.js's own press. The Rust client sends the act and lays the answer through
//! dfo-rulesc's craft book; this port is for the offline game and the conformance.
//!
//! Not ported: enchant, which waits on enchanting.js applyEnchantments (its doEnchantedPayloads, the owner's
//! unequipItem and classicEnchantmentType have no Rust port). [`craft_rule`] answers `None` for it.

use dfo_items::{js, Item};
use dfo_loot::imprint::{codex_found_in, imprint_piece_of, IMPRINT_PRICE_GOLD, IMPRINT_PRICE_SHARDS};
use dfo_sysb::nr::portal_stone::{shards_held, spend_shards};
use serde_json::Value;

use crate::systems::card::card_pack_acts::{ActAnswer, ActPlace};
use crate::systems::reforge::{Forge, Payer};

fn done() -> ActAnswer {
    ActAnswer { ok: true, text: String::new() }
}
fn refused() -> ActAnswer {
    ActAnswer { ok: false, text: "The realm refused this change. Try again later.".into() }
}
fn unheld() -> ActAnswer {
    ActAnswer { ok: false, text: "The realm does not hold one of those pieces yet. Try again in a moment.".into() }
}
fn poor() -> ActAnswer {
    ActAnswer { ok: false, text: "You do not have enough gold.".into() }
}

/// `ruled(r)`: gold short is said so, any other refusal is the realm's.
fn ruled<T>(r: Result<T, &str>) -> ActAnswer {
    match r {
        Ok(_) => done(),
        Err("gold") => poor(),
        Err(_) => refused(),
    }
}

/// `indoors(a)`: a work with a place stands in a building; an act that names no seat stands anywhere.
fn indoors(place: &ActPlace) -> bool {
    match place {
        ActPlace::Unseated => true,
        ActPlace::Unknown => false,
        ActPlace::At { kind, .. } => kind == "interior",
    }
}

/// `packPiece(entity, uid)`: the pack's piece with that uid (`it.uid === uid`).
fn pack_piece(items: &[Item], uid: Option<&Value>) -> Option<usize> {
    items.iter().position(|it| js::strict_eq(it.get("uid"), uid))
}

/// A line index as the press reads `a.x` (anything not a number reads as no line).
fn line(a: &Value) -> f64 {
    a.get("x").and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A socket as the press reads `a.x ?? null`: `None` for the first; a value no socket has reads as none there.
fn socket(a: &Value) -> Option<usize> {
    match a.get("x") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_f64().filter(|x| *x >= 0.0 && x.fract() == 0.0).map_or(usize::MAX, |x| x as usize)),
    }
}

/// The craft kinds this module rules (CRAFT_RULES' keys it ports).
pub const CRAFT_RULED: [&str; 12] = [
    "hone",
    "reforge",
    "imbue",
    "gemSet",
    "gemUnset",
    "gemExtract",
    "curseLift",
    "imprint",
    "salvage",
    "fletch",
    "potionMix",
    "cook",
];

/// `CRAFT_RULES[kind](entity, a)`: the craft judged and made on `entity` (its pack and purse), at the act's `place`
/// (actPlace.js actPlaceOf). `None` for a kind not ported here.
pub fn craft_rule(forge: &Forge, kind: &str, entity: &mut Payer, a: &Value, place: &ActPlace) -> Option<ActAnswer> {
    let seed = a.get("r").cloned().unwrap_or(Value::Null);
    if !CRAFT_RULED.contains(&kind) {
        return None;
    }
    if !dfo_sysa::law_acts::session_seed(&seed) {
        return Some(refused());
    }
    match kind {
        "salvage" => return Some(salvage_rule(forge, entity, a)),
        "fletch" => return Some(fletch_rule(forge, entity, a)),
        "potionMix" => return Some(potion_rule(forge, entity, a)),
        "cook" => return Some(cook_rule(forge, entity, a)),
        _ => {}
    }
    let placed = !matches!(kind, "gemSet" | "gemUnset");
    if placed && !indoors(place) {
        return Some(refused());
    }
    let Some(at) = pack_piece(&entity.items, a.get("u")) else { return Some(unheld()) };
    let mut rolls = dfo_loot::shared::seeded_rolls(&format!("craft:{kind}:{}", seed.as_str().unwrap_or("")));
    let answer = match kind {
        "hone" => ruled(forge.hone_piece(entity, at, line(a), &mut rolls)),
        "reforge" => ruled(forge.reforge_piece(entity, at, line(a), &mut rolls)),
        "imbue" => ruled(forge.imbue_piece(entity, at, &mut rolls)),
        "gemSet" => {
            let gem = a.get("g").and_then(Value::as_str).unwrap_or("");
            ruled(forge.set_gem_piece(entity, at, gem, socket(a), None))
        }
        "gemUnset" => ruled(forge.unset_gem_piece(entity, at, socket(a))),
        "gemExtract" => ruled(forge.extract_gem_piece(entity, at, socket(a))),
        "curseLift" => {
            let gold = entity.total_gold();
            let r = dfo_loot::curse::lift_curse(forge.ladder, &mut entity.items[at], true, gold);
            if let Ok(price) = r {
                entity.deduct_gold(price);
            }
            ruled(r)
        }
        _ => {
            let id = a.get("x").and_then(Value::as_str).unwrap_or("");
            let cx = a.get("cx").cloned().unwrap_or(Value::Null);
            let found = |id: &str| codex_found_in(forge.ladder, &cx, id);
            let (shards, gold) = (shards_held(&entity.items), entity.total_gold());
            let r = imprint_piece_of(forge.ladder, &mut entity.items[at], id, true, shards, gold, &found);
            if r.is_ok() {
                spend_shards(&mut entity.items, IMPRINT_PRICE_SHARDS);
                entity.deduct_gold(IMPRINT_PRICE_GOLD);
            }
            ruled(r)
        }
    };
    Some(answer)
}

/// `salvageRule(entity, a)`: each named piece the pack holds broken; none broken is refused.
fn salvage_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    let uids: Vec<Value> = match a.get("u") {
        Some(Value::Array(l)) => l.clone(),
        Some(Value::String(s)) => s.chars().map(|c| Value::from(c.to_string())).collect(),
        _ => return refused(),
    };
    let mut seen: Vec<Value> = Vec::new();
    for u in uids {
        if !seen.iter().any(|s| js::strict_eq(Some(s), Some(&u))) {
            seen.push(u);
        }
    }
    let mut pieces = Vec::new();
    for u in &seen {
        match pack_piece(&entity.items, Some(u)) {
            Some(i) => pieces.push(i),
            None => return unheld(),
        }
    }
    let (count, _, _) = forge.salvage_many(&mut entity.items, &pieces);
    if count > 0 {
        done()
    } else {
        refused()
    }
}

/// `CRAFT_LISTS[w]`: the character's list a craft takes from (`i` the pack, `w` the wagon, `b` the Materials Bag).
fn craft_list<'a>(entity: &'a mut Payer, w: Option<&Value>) -> Option<&'a mut Vec<Item>> {
    match w.and_then(Value::as_str) {
        Some("i") => Some(&mut entity.items),
        Some("w") => entity.wagon_items.as_mut(),
        Some("b") => entity.bag_items.as_mut(),
        _ => None,
    }
}

/// `fletchRule(entity, a)`: one piece of wood of template `t` off list `w`, its arrows into the pack.
/// `fletchYield(item)`: whole arrows a piece makes. The Arrow's weight is its classic row, never Roleplay & Realism's
/// patch (the JS reads `ITEM_TEMPLATES` for it); dfo-sysa's `fletch_yield` reads the patched row, so the rule keeps
/// its own.
fn fletch_yield(book: &dfo_items::templates::TemplateBook, t: Option<f64>) -> f64 {
    use dfo_sysa::fletching::{ARROW_TEMPLATE, FLETCH_TEMPLATES};
    let Some(t) = t.filter(|t| FLETCH_TEMPLATES.iter().any(|f| *f as f64 == *t)) else { return 0.0 };
    let wood = book.by_index(t).map_or(0.0, |r| r.base_weight);
    let arrow = book.rows().find(|r| r.index == ARROW_TEMPLATE).map_or(0.0, |r| r.base_weight);
    if wood > 0.0 && arrow > 0.0 {
        (wood / arrow + 1e-9).floor()
    } else {
        0.0
    }
}

/// `fletch(wood, list, { localItems })`: one piece off `list` at `at`, its arrows into `pack` (the list itself where
/// `pack` is `None`). False for a quest's piece or wood that makes none.
fn fletch(gen: &dfo_loot::generate::Gen, list: &mut Vec<Item>, at: usize, pack: Option<&mut Vec<Item>>) -> bool {
    let n = fletch_yield(&gen.rules.book, list[at].template_index());
    if n == 0.0 || list[at].truthy("questItem") {
        return false;
    }
    let count = list[at].num_or("stackCount", 1.0);
    if count > 1.0 {
        list[at].set_num("stackCount", count - 1.0);
    } else {
        list.remove(at);
    }
    // the arrow arm's own stack roll, answered: the count is the wood's
    let mut arrows = gen.create_weapon(dfo_sysa::fletching::ARROW_TEMPLATE, 0.0, &mut || 0.0);
    arrows.set_num("stackCount", n);
    gen.rules.add_item(pack.unwrap_or(list), arrows, false);
    true
}

fn fletch_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    let gen = forge.gen;
    let t = a.get("t");
    let fits = |it: &Item| {
        js::strict_eq(it.get("templateIndex"), t)
            && !it.truthy("questItem")
            && fletch_yield(&gen.rules.book, it.template_index()) > 0.0
    };
    let in_pack = a.get("w").and_then(Value::as_str) == Some("i");
    let Some(list) = craft_list(entity, a.get("w")) else { return unheld() };
    let Some(at) = list.iter().position(fits) else { return unheld() };
    let made = if in_pack {
        fletch(gen, &mut entity.items, at, None)
    } else {
        let mut list = std::mem::take(craft_list(entity, a.get("w")).expect("the list found above"));
        let made = fletch(gen, &mut list, at, Some(&mut entity.items));
        *craft_list(entity, a.get("w")).expect("the list found above") = list;
        made
    };
    if made {
        done()
    } else {
        refused()
    }
}

/// inventory.js `removeOne(list, templateIndex, { group, allowEnchantedItem: false })`: one of the piece GetItem picks
/// off its stack, or out. Answers whether there was one.
pub fn remove_one(list: &mut Vec<Item>, template_index: &Value, group: &Value) -> bool {
    let (Some(t), Some(g)) = (template_index.as_f64().filter(|t| t.fract() == 0.0), group.as_str()) else {
        return false;
    };
    let opts = dfo_items::inventory::GetItem { allow_enchanted: false, ..Default::default() };
    let Some(i) = dfo_items::inventory::get_item(list, g, t as i64, opts) else { return false };
    let n = list[i].num_or("stackCount", 1.0);
    if n > 1.0 {
        list[i].set_num("stackCount", n - 1.0);
    } else {
        list.remove(i);
    }
    true
}

/// `potionRule(entity, a)`: a cauldron (`c`, each `[template, group]`) a recipe answers, each unit spent from the pack,
/// then the wagon, then the bag (never an enchanted twin), and its potion into the pack.
fn potion_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    let c: Vec<Value> = a.get("c").and_then(Value::as_array).cloned().unwrap_or_default();
    let temps: Vec<f64> = c.iter().map(|e| e.get(0).and_then(Value::as_f64).unwrap_or(f64::NAN)).collect();
    let Some((key, recipe)) = forge.potions.mix_cauldron(&temps) else { return refused() };
    for e in &c {
        let (t, g) = (e.get(0).unwrap_or(&Value::Null), e.get(1).unwrap_or(&Value::Null));
        let took = remove_one(&mut entity.items, t, g)
            || entity.wagon_items.as_mut().is_some_and(|l| remove_one(l, t, g))
            || entity.bag_items.as_mut().is_some_and(|l| remove_one(l, t, g));
        if !took {
            return unheld();
        }
    }
    let mut bottle = forge.gen.create_potion(f64::from(key));
    bottle.set("name", recipe.name.clone().into());
    bottle.set_num("value", recipe.price);
    forge.gen.rules.add_item(&mut entity.items, bottle, false);
    done()
}

/// The fields of a piece the survival rules read.
fn carried(it: &Item) -> Option<dfo_travel::survival::CarriedItem> {
    serde_json::from_value(it.to_value()).ok()
}

/// `cookRule(entity, a)`: the raw food of template `t`, group `g` and stage `s` off the pack (or, `w` 'b', the Materials
/// Bag, when the pack holds one), cooked (camp.js cookFood: the cooked food a stage nearer fresh), into the pack.
fn cook_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    use dfo_travel::survival::{food_of, food_stage};
    let bag = a.get("w").and_then(Value::as_str) == Some("b");
    if bag && !dfo_sysa::materials_bag::has_bag(&entity.items) {
        return unheld();
    }
    let list = if bag { entity.bag_items.as_ref() } else { Some(&entity.items) };
    let Some(list) = list else { return unheld() };
    let at = list.iter().position(|it| {
        js::strict_eq(it.get("templateIndex"), a.get("t"))
            && js::strict_eq(it.get("group"), a.get("g"))
            && carried(it).is_some_and(|c| {
                Some(food_stage(&c)) == a.get("s").and_then(Value::as_f64)
                    && food_of(&c).is_some_and(|f| f.cooks.is_some())
            })
    });
    let Some(at) = at else { return unheld() };
    let Some(raw) = carried(&list[at]) else { return unheld() };
    let Some((cooked, _, _)) = dfo_travel::camp::cook_food(&raw, false) else { return refused() };
    // createSurvivalItem's mint, then the cooked food's own fields over it
    let mut item = dfo_loot::generate::Gen::set_item_fields(
        forge.gen,
        &Item::from_value(&serde_json::json!({ "group": dfo_travel::survival::SURVIVAL_GROUP,
            "templateIndex": cooked.template_index, "material": 0, "flags": 0, "variant": 0, "message": 0,
            "stackCount": 1 }))
        .unwrap_or_default(),
    );
    forge.gen.rules.mint_condition(&mut item);
    if let Ok(Value::Object(m)) = serde_json::to_value(&cooked) {
        for (k, v) in m {
            item.set(&k, v);
        }
    }
    let list = if bag { entity.bag_items.as_mut().expect("the bag found above") } else { &mut entity.items };
    let n = list[at].num_or("stackCount", 1.0);
    if n > 1.0 {
        list[at].set_num("stackCount", n - 1.0);
    } else {
        list.remove(at);
    }
    entity.items.push(item);
    done()
}
