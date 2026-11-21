//! `src/systems/foeLootCap.js`: what a plain foe's body may carry - the cap and its keep order (gold, the quest's,
//! then the best by rarity, supply and value), the plain foe's own rarity ladder, a summon's empty body, and the kit a
//! body rolls its rarities on. CLIENT-DECIDES: the client caps and rolls its own foes' loot.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // NaN reads as the JS's negated compares read it

use dfo_arena::card::worth::is_card_record;
use dfo_items::inventory::{is_gold_pieces, ARROW_TEMPLATE};
use dfo_items::item::Item;
use dfo_loot::rarity::affix::RollOpts;
use dfo_loot::rarity::{corpse_source, is_garment, rarity_rank, Ladder, Source, Weight, Weights};
use dfo_travel::rest_items::loot_eased;
use serde_json::{Map, Value};

use crate::js::{to_int32, truthy};

pub const CARD_CAP_RANK: f64 = 2.0;
pub const PLAIN_FOE_LOOT_CAP: f64 = 3.0;
pub const ELITE_DUNGEON_FOE_LOOT_CAP: f64 = 5.0;

/// `PLAIN_FOE_RARITY_WEIGHTS`: the plain foe's ladder offline and at Renown 20.
pub const PLAIN_FOE_RARITY_WEIGHTS: Weights = Weights {
    magic: Weight { base: 50.0, per_tier: 5.0, cap: 190.0 },
    rare: Weight { base: 6.0, per_tier: 1.2, cap: 38.0 },
    legendary: Weight { base: 0.15, per_tier: 0.075, cap: 3.0 },
};
/// `PLAIN_FOE_RARITY_WEIGHTS_BEFORE`: where the Renown step starts.
pub const PLAIN_FOE_RARITY_WEIGHTS_BEFORE: Weights = Weights {
    magic: Weight { base: 40.0, per_tier: 4.0, cap: 150.0 },
    rare: Weight { base: 4.0, per_tier: 0.8, cap: 25.0 },
    legendary: Weight { base: 0.1, per_tier: 0.05, cap: 2.0 },
};

/// `plainFoeRarityWeights(quarters)`: the ladder `quarters` of the loot buff's way along.
pub fn plain_foe_rarity_weights(quarters: f64) -> Weights {
    if quarters == 4.0 {
        return PLAIN_FOE_RARITY_WEIGHTS;
    }
    let ease = |b: &Weight, a: &Weight| Weight {
        base: loot_eased(b.base, a.base, quarters),
        per_tier: loot_eased(b.per_tier, a.per_tier, quarters),
        cap: loot_eased(b.cap, a.cap, quarters),
    };
    let (b, a) = (&PLAIN_FOE_RARITY_WEIGHTS_BEFORE, &PLAIN_FOE_RARITY_WEIGHTS);
    Weights {
        magic: ease(&b.magic, &a.magic),
        rare: ease(&b.rare, &a.rare),
        legendary: ease(&b.legendary, &a.legendary),
    }
}

/// `titledFoe(entity)`: an elite, a champion, a revenant, a named foe or a world boss.
pub fn titled_foe(entity: &Value) -> bool {
    ["eliteFoe", "champion", "revenant", "properName", "worldBoss"].iter().any(|k| entity.get(*k).is_some_and(truthy))
}

/// `plainFoeLootRule`'s answer: the cap and whether the plain ladder rolls its kit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootRule {
    pub cap: f64,
    pub plain_ladder: bool,
}

/// `plainFoeLootRule(entity, basics)`: None for a titled foe or a boss. `basics_level` and `affinity` are the foe's
/// ENEMY_BASICS row; `wide` its open-zone multiplier (src/systems/wild/wildZone.js wildFoeLoot).
pub fn plain_foe_loot_rule(
    entity: &Value,
    basics_level: Option<f64>,
    affinity: Option<&str>,
    wide: f64,
) -> Option<LootRule> {
    if !truthy(entity) || titled_foe(entity) {
        return None;
    }
    let level = entity.get("level").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if corpse_source(basics_level, affinity, level, entity.get("mobileType").and_then(Value::as_f64)).boss {
        return None;
    }
    let elite = entity.get("elite").is_some_and(truthy);
    let cap = (if elite { ELITE_DUNGEON_FOE_LOOT_CAP } else { PLAIN_FOE_LOOT_CAP } * wide).ceil();
    Some(LootRule { cap, plain_ladder: !elite })
}

/// What the cap ranks a piece by: rarity's switch, and the supply predicates registered beside the potion.
pub struct CapRules<'a> {
    pub rarity_on: bool,
    pub supplies: &'a [&'a dyn Fn(&Item) -> bool],
}

/// `isLootSupply(item)`: a potion, or a piece a registered predicate names.
pub fn is_loot_supply(item: &Item, supplies: &[&dyn Fn(&Item) -> bool]) -> bool {
    item.is("UselessItems1", 83) || supplies.iter().any(|f| f(item))
}

const GARMENT_UNDER_SUPPLY: f64 = 0.5;
const LEGENDARY_RANK: usize = 3;

fn cap_rank(it: &Item, r: &CapRules) -> f64 {
    if is_card_record(&Value::Object(it.0.clone())) {
        return CARD_CAP_RANK;
    }
    let rank = rarity_rank(it);
    if r.rarity_on && is_garment(it) && rank > 0 && rank < LEGENDARY_RANK {
        return GARMENT_UNDER_SUPPLY;
    }
    if rank > 0 {
        1.0 + rank as f64
    } else if is_loot_supply(it, r.supplies) {
        1.0
    } else {
        0.0
    }
}

fn is_quiver_arrow(it: &Item) -> bool {
    it.is("Weapons", ARROW_TEMPLATE)
}

/// `capLootList(items, cap)`: the list cut to `cap` in place, its order kept - the gold (every pile folded into the
/// first), the quest's pieces, then the best; a quiver's arrows ride uncounted. Answers the pieces dropped.
pub fn cap_loot_list(items: &mut Vec<Item>, cap: f64, r: &CapRules) -> Vec<Item> {
    if !(cap >= 0.0) {
        return Vec::new();
    }
    let quiver = items.iter().filter(|it| is_quiver_arrow(it)).count();
    if (items.len() - quiver) as f64 <= cap {
        return Vec::new();
    }
    let mut gold: Option<usize> = None;
    for i in 0..items.len() {
        if !is_gold_pieces(&items[i]) {
            continue;
        }
        match gold {
            None => gold = Some(i),
            Some(g) => {
                let n = |it: &Item| f64::from(to_int32(it.num("stackCount").unwrap_or(0.0)));
                let sum = n(&items[g]) + n(&items[i]);
                items[g].set_num("stackCount", sum);
            }
        }
    }
    let quest: Vec<usize> = (0..items.len()).filter(|&i| items[i].truthy("questItem") && Some(i) != gold).collect();
    let mut rest: Vec<usize> = (0..items.len())
        .filter(|&i| {
            Some(i) != gold
                && !is_gold_pieces(&items[i])
                && !items[i].truthy("questItem")
                && !is_quiver_arrow(&items[i])
        })
        .collect();
    let value = |i: usize| items[i].num("value").unwrap_or(0.0);
    rest.sort_by(|&a, &b| {
        let by = |d: f64| if d > 0.0 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less };
        let rank = cap_rank(&items[b], r) - cap_rank(&items[a], r);
        if rank != 0.0 && !rank.is_nan() {
            return by(rank);
        }
        let v = value(b) - value(a);
        if v != 0.0 && !v.is_nan() {
            return by(v);
        }
        a.cmp(&b)
    });
    let mut keep: Vec<usize> = gold.into_iter().chain(quest).collect();
    for i in rest {
        if keep.len() as f64 >= cap {
            break;
        }
        keep.push(i);
    }
    let (mut order, mut dropped) = (Vec::new(), Vec::new());
    for (i, it) in std::mem::take(items).into_iter().enumerate() {
        if keep.contains(&i) || is_quiver_arrow(&it) {
            order.push(it);
        } else {
            dropped.push(it);
        }
    }
    *items = order;
    dropped
}

/// `capFoeLoot(entity)`: a summon's body gives up everything; a foe with a whole `lootCap` and no title is cut to it.
pub fn cap_foe_loot(entity: &Value, items: &mut Vec<Item>, r: &CapRules) -> Vec<Item> {
    if entity.get("summoned") == Some(&Value::Bool(true)) {
        return std::mem::take(items);
    }
    let cap = entity.get("lootCap").and_then(Value::as_f64).filter(|c| c.is_finite() && c.fract() == 0.0);
    match cap {
        Some(c) if !titled_foe(entity) => cap_loot_list(items, c, r),
        _ => Vec::new(),
    }
}

fn entity_of(f: &mut Value) -> Option<&mut Map<String, Value>> {
    f.get_mut("entity").filter(|e| truthy(e)).and_then(Value::as_object_mut)
}

/// `summonedBody(f)`: a summon's body carries nothing.
pub fn summoned_body(f: &mut Value) {
    if let Some(e) = entity_of(f) {
        e.insert("summoned".into(), Value::Bool(true));
        e.insert("items".into(), Value::Array(Vec::new()));
    }
}
fn is_summoned_foe(f: &Value) -> bool {
    f.get("entity").and_then(|e| e.get("summoned")) == Some(&Value::Bool(true))
}
/// `summonedWord(src, out)`: the records' `i`s of the summons among the foes sent (quest foes apart), or None.
pub fn summoned_word(src: &[(Value, bool)], out: &[Value]) -> Option<Vec<Value>> {
    let sm: Vec<Value> = src
        .iter()
        .enumerate()
        .filter(|(k, (f, qt))| !qt && is_summoned_foe(f) && out.get(*k).is_some_and(truthy))
        .map(|(k, _)| out[k].get("i").cloned().unwrap_or(Value::Null))
        .collect();
    (!sm.is_empty()).then_some(sm)
}
/// `summonedRecord(r, seqs)`: a record the word names is marked `sm: 1`.
pub fn summoned_record(r: &mut Value, seqs: &[Value]) {
    if let Some(o) = r.as_object_mut() {
        if o.get("i").is_some_and(|i| seqs.contains(i)) {
            o.insert("sm".into(), Value::from(1));
        }
    }
}
/// `savedSummon(f, rec)`: a summon's record says so.
pub fn saved_summon(f: &Value, rec: &Value) -> Value {
    let mut out = rec.clone();
    if is_summoned_foe(f) {
        if let Some(o) = out.as_object_mut() {
            o.insert("summoned".into(), Value::Bool(true));
        }
    }
    out
}
/// `restoredSummon(f, sf)`: a saved summon comes back with an empty body.
pub fn restored_summon(f: &mut Value, sf: &Value) {
    if sf.get("summoned") == Some(&Value::Bool(true)) {
        summoned_body(f);
    }
}
/// `markSummoned(f, r)`: a record marked `sm: 1` empties a body not yet a summon's.
pub fn mark_summoned(f: &mut Value, r: &Value) {
    if r.get("sm").and_then(Value::as_f64) == Some(1.0) && !is_summoned_foe(f) {
        summoned_body(f);
    }
}

/// What a body's kit roll reads beside the ladder: its ENEMY_BASICS row, the entity's own level and mobile type, the
/// roller's luck and Renown quarters, and the finders' word (None: the ladder's own).
pub struct KitRoll {
    pub revenant: bool,
    pub basics_level: Option<f64>,
    pub affinity: Option<String>,
    pub level: f64,
    pub mobile_type: Option<f64>,
    pub luck: f64,
    pub quarters: f64,
    pub find: Option<f64>,
}

/// `rollCorpseKit(entity, opts)`: the body's untaken pieces rolled on the plain ladder (the garments after every other
/// draw), each marked `untaken` in `items`; then the curse, the sockets, the weapon sockets, the damnation and the
/// technique, in that order. Answers the pieces minted (their copies stand in `items` too).
pub fn roll_corpse_kit(ladder: &Ladder, items: &mut [Item], k: &KitRoll, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let mut kit_at: Vec<usize> = Vec::new();
    if ladder.on && !k.revenant {
        let source = Source {
            boss: false,
            weights: Some(plain_foe_rarity_weights(k.quarters)),
            ..corpse_source(k.basics_level, k.affinity.as_deref(), k.level, k.mobile_type)
        };
        let find = k.find.unwrap_or_else(|| ladder.legendary_find_mult());
        for garments in [false, true] {
            let mut minted: Vec<usize> = Vec::new();
            #[allow(clippy::needless_range_loop)] // each piece is rolled in place, its index kept for the write-back
            for i in 0..items.len() {
                if is_garment(&items[i]) != garments || items[i].get("untaken") == Some(&Value::Bool(true)) {
                    continue;
                }
                if !ladder.rarity_eligible(&items[i]) {
                    continue;
                }
                items[i].set("untaken", Value::Bool(true));
                let tier = ladder.roll_rarity(&source, k.luck, find, rolls);
                if tier != "common" {
                    ladder.apply_rarity(
                        &mut items[i],
                        tier,
                        rolls,
                        None,
                        source.family.as_deref(),
                        None,
                        RollOpts::default(),
                    );
                    minted.push(i);
                }
            }
            let mut pieces: Vec<Item> = minted.iter().map(|&i| items[i].clone()).collect();
            ladder.last_pass(&mut pieces, rolls, ladder.on);
            for (&i, p) in minted.iter().zip(pieces) {
                items[i] = p;
            }
            kit_at.extend(minted);
        }
    }
    let mut kit: Vec<Item> = kit_at.iter().map(|&i| items[i].clone()).collect();
    ladder.curse_pass(&mut kit, rolls);
    ladder.socket_pass(&mut kit, rolls);
    ladder.weapon_socket_pass(&mut kit, rolls);
    ladder.damn_pass(&mut kit, rolls);
    ladder.technique_pass(&mut kit, rolls);
    for (&i, p) in kit_at.iter().zip(&kit) {
        items[i] = p.clone();
    }
    kit
}
