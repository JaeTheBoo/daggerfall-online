//! The crafts' rules the judge runs (src/systems/item/itemActs.js CRAFT_RULES, src/systems/realmActRules.js ACT_RULES) over the home's copy of
//! the character: hone, reforge, the Imbue, the gems' setting, unsetting and extraction, the curse lifted, the imprint,
//! the salvage, the fletching, the potion maker's mix and the fire's cook, and the Item Maker's enchant. Each is rolled on the home's seed (`a.r`, `craft:<kind>:<seed>`), finds its piece by the uid the home gave
//! it, in the pack alone, and runs src/systems/reforge.js's own press. The Rust client sends the act and lays the answer through
//! dfo-rulesc's craft book; this port is for the offline game and the conformance.
//!
//! The enchant is [`enchant_rule`], apart from [`craft_rule`] (which answers `None` for it): it takes the host's
//! splitStack. The owner here is the payer, which holds no equip table, so no slot is cleared; the host unequips.

use dfo_items::{js, Item};
use dfo_loot::imprint::{codex_found_in, imprint_piece_of, IMPRINT_PRICE_GOLD, IMPRINT_PRICE_SHARDS};
use dfo_sysb::nr::portal_stone::{shards_held, spend_shards};
use serde_json::Value;

use crate::systems::card::card_pack_acts::{ActAnswer, ActPlace};
use crate::systems::enchant_catalogue::{
    enchantment_settings, is_side_effect, pick_enchantment, primary_pick, primary_picker_list, Lists, Pick, Primary,
    Settings,
};
use crate::systems::item::item_transfer::SplitStack;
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
/// (src/systems/actPlace.js actPlaceOf). `None` for a kind not ported here.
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

/// `fletchRule(entity, a)`: one piece of wood of template `t` off list `w`, its arrows into the pack (dfo-sysa
/// fletching's `fletch_yield` and `fletch`).
fn fletch_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    let gen = forge.gen;
    let t = a.get("t");
    let fits = |it: &Item| {
        js::strict_eq(it.get("templateIndex"), t)
            && !it.truthy("questItem")
            && dfo_sysa::fletching::fletch_yield(&gen.rules.book, it.template_index()) > 0.0
    };
    let in_pack = a.get("w").and_then(Value::as_str) == Some("i");
    let Some(list) = craft_list(entity, a.get("w")) else { return unheld() };
    let Some(at) = list.iter().position(fits) else { return unheld() };
    let made = if in_pack {
        dfo_sysa::fletching::fletch(gen, &mut entity.items, at, None).is_some()
    } else {
        let mut list = std::mem::take(craft_list(entity, a.get("w")).expect("the list found above"));
        let made = dfo_sysa::fletching::fletch(gen, &mut list, at, Some(&mut entity.items)).is_some();
        *craft_list(entity, a.get("w")).expect("the list found above") = list;
        made
    };
    if made {
        done()
    } else {
        refused()
    }
}

/// src/systems/inventory.js `removeOne(list, templateIndex, { group, allowEnchantedItem: false })`: one of the piece GetItem picks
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
/// Bag, when the pack holds one), cooked (src/systems/survival/camp.js cookFood: the cooked food a stage nearer fresh), into the pack.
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

// ─── the Item Maker's enchant (src/systems/item/itemActs.js enchantPicked, enchantRule) ───

/// `keptEnchantments(item) ?? []` as settings: the rows a crafted jewel, an identified Rare or a Gilded piece keeps,
/// a Rare's ladder rows at no cost; none for any other piece or a row the catalogue cannot cost.
fn kept_settings(item: &Value, ladder_on: bool) -> Vec<Settings> {
    let rows = item.get("enchantments").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    if rows.is_empty() || dfo_magic::enchant::kept_cost(item, ladder_on).is_none() {
        return Vec::new();
    }
    let jewel = dfo_magic::enchant::crafted_jewel_recipe(item).is_some();
    let law = dfo_items::lawdata::LawData::get();
    let mut out = Vec::new();
    for e in rows {
        let kind =
            law.type_key(e.get("type")).map(str::to_owned).or_else(|| e.get("type")?.as_str().map(str::to_owned));
        let parent = match e.get("parentEnchantment") {
            Some(Value::String(s)) => Value::String(s.clone()),
            _ => Value::from(0),
        };
        let param = e.get("param").and_then(Value::as_f64);
        let Some(mut row) = kind.and_then(|k| enchantment_settings(&k, param, parent)) else { return Vec::new() };
        // makerLaid: a row the maker laid carries its cost; the ladder's own ride free
        if !jewel && e.get("enchantCost").is_none() {
            row.enchant_cost = 0.0;
        }
        out.push(row);
    }
    out
}

/// The trapped souls as the catalogue reads them (`souls.includes(param)`): the numbers alone, as no param is else.
fn soul_numbers(souls: &[Value]) -> Vec<f64> {
    souls.iter().filter_map(Value::as_f64).collect()
}

/// `enchantPicked(item, picks, souls)`: the window's picks (`[type, param, w]`, `w` 0 for a power) taken again
/// against the piece's kept rows: each must be on the picker the window would show and mint the param asked, its
/// forced rows following it. `None` refuses. `ladder_on` is lootRarityOn.
pub fn enchant_picked(
    item: &Value,
    picks: &Value,
    souls: &[Value],
    ladder_on: bool,
) -> Option<(Vec<Settings>, Vec<Settings>)> {
    let kept = kept_settings(item, ladder_on);
    let (own_powers, own_sides): (Vec<Settings>, Vec<Settings>) =
        kept.into_iter().partition(|e| !is_side_effect(&e.kind));
    let souls = soul_numbers(souls);
    let weapon = item.get("group").and_then(Value::as_str) == Some("Weapons");
    let (mut powers, mut sides) = (Vec::new(), Vec::new());
    // a picks list or a pick that is no list throws in the JS; the act is refused either way
    for pick in picks.as_array()? {
        let pick = pick.as_array()?;
        let (kind, param) = (pick.first().and_then(Value::as_str), pick.get(1).and_then(Value::as_f64));
        let selecting = pick.get(2).and_then(Value::as_f64) == Some(0.0);
        let all_powers: Vec<Settings> = own_powers.iter().chain(&powers).cloned().collect();
        let all_sides: Vec<Settings> = own_sides.iter().chain(&sides).cloned().collect();
        if dfo_magic::enchant::open_picker_decision(selecting, true, all_powers.len(), all_sides.len()).is_some() {
            return None;
        }
        let lists = Lists { powers: &all_powers, sides: &all_sides, souls: Some(&souls) };
        let kind = kind.filter(|k| primary_picker_list(selecting, weapon, &lists, &|_| Vec::new()).contains(k))?;
        let param = param?;
        match primary_pick(kind, &lists, selecting, &[]) {
            Some(Primary::Add(Some(s))) if s.param == param => {
                if selecting {
                    powers.push(s)
                } else {
                    sides.push(s)
                }
                continue;
            }
            Some(Primary::Choose(options)) if options.iter().any(|o| o.param == param) => {}
            _ => return None,
        }
        let Some(Pick::Add { settings, powers: p, sides: s }) = pick_enchantment(kind, param, &all_powers, &all_sides)
        else {
            return None;
        };
        if selecting {
            powers.push(settings)
        } else {
            sides.push(settings)
        }
        powers.extend(p);
        sides.extend(s);
    }
    Some((powers, sides))
}

/// A soul as the decision's set holds it (a Set of the trapped souls, SameValueZero).
fn soul_key(v: &Value) -> String {
    v.as_f64().map_or_else(|| format!("s:{v}"), dfo_js::num_str)
}

fn maker_row(e: &Settings) -> dfo_magic::enchant::Row {
    dfo_magic::enchant::Row {
        enchant_cost: Some(e.enchant_cost),
        forced: !(e.parent.is_null() || e.parent.as_f64() == Some(0.0)),
        soul: (e.kind == "SoulBound").then(|| dfo_js::num_str(e.param)),
    }
}

/// `enchantRule(entity, a)`: the Item Maker's enchant as its window works it, at the act's `place`: the piece found
/// (by uid, or the first unquested stack of key `a.k`), the picks taken again, the price and the piece's room judged
/// (with the enchanter's share `a.d` off), the gold spent, then one of a stack split off (`split` is src/systems/inventory.js
/// splitStack; the part lands at the pack's end; None enchants the whole stack, as `?? held` does), the rows laid on
/// at the clock `a.m` and the name `a.nm` given (a Gilded piece keeps its own). The piece is held by identity: a
/// letter of credit the payment spends whole is enchanted apart from the pack, which keeps no enchanted piece.
pub fn enchant_rule(
    forge: &Forge,
    entity: &mut Payer,
    a: &Value,
    place: &ActPlace,
    split: &mut SplitStack,
) -> ActAnswer {
    if !dfo_sysa::law_acts::session_seed(a.get("r").unwrap_or(&Value::Null)) || !indoors(place) {
        return refused();
    }
    let rules = forge.ladder.rules;
    let held = match a.get("k") {
        None => pack_piece(&entity.items, a.get("u")),
        Some(k) => entity.items.iter().position(|it| {
            rules.piece_stacks(it)
                && k.as_str() == Some(dfo_items::piece::stack_key_of(it).as_str())
                && !js::truthy(it.get("questItem"))
        }),
    };
    let Some(at) = held else { return unheld() };
    let values: Vec<Value> = entity.items.iter().map(Item::to_value).collect();
    let souls = dfo_sysa::mysticism::enumerate_filled_traps(&values);
    let item = &values[at];
    let Some((powers, sides)) = enchant_picked(item, a.get("e").unwrap_or(&Value::Null), &souls, forge.ladder.on)
    else {
        return refused();
    };
    let templates = dfo_magic::enchant::Templates {
        overrides: rules.book.rows().map(|t| (t.index, t.enchantment_points)).collect(),
        rri_armor: rules.rri.enabled && rules.rri.new_armor,
        ..Default::default()
    };
    let rows = |l: &[Settings]| l.iter().map(maker_row).collect::<Vec<_>>();
    let keys: Vec<String> = souls.iter().map(soul_key).collect();
    let d = dfo_magic::enchant::enchant_decision(
        Some(dfo_magic::enchant::MakerItem::of(item, &templates, forge.ladder.on)),
        &rows(&powers),
        &rows(&sides),
        entity.total_gold(),
        a.get("d").and_then(Value::as_f64).unwrap_or(0.0),
        Some(&keys),
    );
    let gold_cost = match d {
        dfo_magic::enchant::Enchant::Enchant { gold_cost, .. } => gold_cost,
        dfo_magic::enchant::Enchant::NoGold { .. } => return poor(),
        other => return ActAnswer { ok: false, text: other.text().into() },
    };
    // The JS holds the piece itself: the gold is spent (a letter of credit, the piece among them, may leave the pack or
    // shrink), then one of a stack is split off. The piece is tagged before paying and found by its tag after; a piece
    // the payment took is enchanted apart from the pack, as the JS enchants the object it no longer holds.
    const HELD: &str = "\u{0}enchant_held";
    let split_off = entity.items[at].num("stackCount").unwrap_or(1.0) > 1.0;
    let detached = entity.items[at].clone();
    entity.items[at].set(HELD, Value::Bool(true));
    entity.deduct_gold(gold_cost);
    let mut at = entity.items.iter().position(|it| it.get(HELD).is_some());
    for it in &mut entity.items {
        it.0.remove(HELD);
    }
    if let (true, Some(i)) = (split_off, at) {
        // splitStack(items, held, 1) ?? held: the part lands at the pack's end; a host that mints none leaves the
        // stack itself to be enchanted, as the JS does
        let len = entity.items.len();
        if let Some(part) = split(&mut entity.items, i, 1.0) {
            // a host that pushed the part itself (as splitStack does) is not pushed twice
            if entity.items.len() == len {
                entity.items.push(part);
            }
            at = Some(entity.items.len() - 1);
        }
    }
    let mut piece = match at {
        Some(i) => entity.items[i].clone(),
        None => detached,
    };
    let laid: Vec<Value> = powers.iter().chain(&sides).map(Settings::to_value).collect();
    // a record's pack has no equip table (equipOf makes an empty one there): no slot holds the piece
    let owner = dfo_rulese::systems::enchanting::Owner { items: &mut entity.items, at, worn: &[] };
    let now = a.get("m").and_then(Value::as_f64).unwrap_or(0.0);
    let Ok(done) = dfo_rulese::systems::enchanting::apply_enchantments(
        rules,
        &mut piece,
        &laid,
        Some(owner),
        now,
        forge.ladder.on,
    ) else {
        return refused();
    };
    if let Some(nm) = a.get("nm").filter(|v| js::truthy(Some(v))) {
        if piece.get("rarity").and_then(Value::as_str) != Some("gilded") {
            piece.set("name", nm.clone());
        }
    }
    // the bound soul's gem taken was the piece itself: the JS lays the rows on a piece the pack no longer holds
    if let Some(i) = done.at {
        entity.items[i] = piece;
    }
    ActAnswer { ok: true, text: d.text().into() }
}
