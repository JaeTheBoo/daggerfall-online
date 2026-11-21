//! The loot chain the client runs over its own foes (`src/scenes/hostCombat.js` `spawnEnemyLoot`, `equipEnemy`,
//! `rollRoomBonus`, `plainFoeLootKeep`) and the kit ItemHelper rolls them (`src/combat/enemyEquipment.js`
//! `equipmentVariantFor`, `rollEnemyEquipment`, `assignEnemyEquipment`, `enemyArmorValues`, `equipmentItems`).
//!
//! The links are other crates': the table's items and the trio (dfo-loot `Gen`), the rarity ladder and the won
//! weapons' sigils (dfo-loot `Ladder`), the poison (dfo-sysb `poisons`), the cap and the plain ladder (dfo-sysa
//! `foe_loot_cap`), the humanoid test (dfo-rulesc), a champion (dfo-sysa), the room's bonus share and supplies (dfo-rulese
//! `room_loot`), the equip slot (dfo-items). The foe is its JSON record (`entity`), as those crates read it.
//!
//! What the JS reads off module state comes in: the other systems' extras on a looting foe (`extras`, dfo-loot's
//! `LootHandler`s), EnemyEntity.OnLootSpawned's subscribers (`spawned`), the open zone's share (`wide`,
//! wildZone.js `wildFoeLoot`), the bow setting (`bow_left_hand`) and the bonus's minted supplies (`mint`). A mod's own
//! kit (EnemyEntity.AssignEnemyEquipment's delegate: Roleplay & Realism: Items' realisticEnemyEquipment,
//! rriEnemyEquipment.js; Enemy Expansion's copy) is not ported: ItemHelper's arm runs, as with the module off.
//!
//! CLIENT-DECIDES: src/scenes/hostCombat.js:158 `spawnEnemyLoot`, :193 `rollRoomBonus` and :237 `equipEnemy` roll a
//! foe's kit and its body's loot on the client's dice.

use dfo_items::armor::{material_armor_value, part, shield_parts, shield_value, NUMBER_BODY_PARTS};
use dfo_items::equip::slot;
use dfo_items::inventory::{is_gold_pieces, ARROW_TEMPLATE};
use dfo_items::Item;
use dfo_loot::generate::{dice100, random_condition_loot_items, EnemyLootBasics, Gen, LootHandler, LootOpts, Who};
use dfo_loot::rarity::mint::{Basics, Corpse, CorpseOpts};
use dfo_loot::rarity::Ladder;
use dfo_rulesc::systems::survival::loot::is_humanoid;
use dfo_rulese::scenes::room_loot::{bonus_share, roll_bonus_supplies, BonusSupply, ROOM_BASE_QUARTERS};
use dfo_sysa::champions::champion_of;
use dfo_sysa::foe_loot_cap::{cap_foe_loot, cap_loot_list, plain_foe_loot_rule, plain_foe_rarity_weights, CapRules};
use dfo_sysb::nr::poisons::roll_enemy_weapon_poison;
use dfo_travel::rest_items::loot_eased;
use serde_json::{json, Value};

/// HUMANOID_LOOT_ITEM_SCALE: a humanoid keeps a quarter of the item chance, and of its kit.
pub const HUMANOID_LOOT_ITEM_SCALE: f64 = 0.25;
/// PLAIN_FOE_LOOT_KEEP and its live value before LOOT-EASE.
pub const PLAIN_FOE_LOOT_KEEP: f64 = 0.75;
pub const PLAIN_FOE_LOOT_KEEP_BEFORE: f64 = 0.5;
/// src/characters/mobile/mobileTypes.js Knight_CityWatch: the watch's kit is iron and steel only.
pub const KNIGHT_CITY_WATCH: i64 = 146;

/// WEAPONS_ENUM and ARMOR_ENUM (enemyEquipment.js) the kit draws from.
mod t {
    pub const DAGGER: i64 = 113;
    pub const SHORTSWORD: i64 = 116;
    pub const BROADSWORD: i64 = 118;
    pub const LONGSWORD: i64 = 120;
    pub const CLAYMORE: i64 = 122;
    pub const BATTLE_AXE: i64 = 127;
    pub const CUIRASS: i64 = 102;
    pub const GREAVES: i64 = 104;
    pub const LEFT_PAULDRON: i64 = 105;
    pub const RIGHT_PAULDRON: i64 = 106;
    pub const HELM: i64 = 107;
    pub const BOOTS: i64 = 108;
    pub const BUCKLER: i64 = 109;
    pub const ROUND_SHIELD: i64 = 110;
}

/// `plainFoeLootKeep(quarters)`: the share of its pieces a plain foe keeps.
pub fn plain_foe_loot_keep(quarters: f64) -> f64 {
    loot_eased(PLAIN_FOE_LOOT_KEEP_BEFORE, PLAIN_FOE_LOOT_KEEP, quarters)
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `eliteLooted(entity)`: an elite foe, an Elite Dungeon's foe or a champion keeps all it carries.
fn elite_looted(entity: &Value) -> bool {
    truthy(entity.get("eliteFoe")) || truthy(entity.get("elite")) || champion_of(entity).is_some()
}

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// `equipmentVariantFor(careerIndex, isClass, rolls)`: SetEnemyCareer's kit variant - the Orcs' and Centaurs' own, a
/// class foe's Range(0, 2), else none.
pub fn equipment_variant_for(career_index: i64, is_class: bool, rolls: &mut dyn FnMut() -> f64) -> Option<i64> {
    match career_index {
        7 | 21 => Some(0),
        8 | 12 => Some(1),
        24 => Some(2),
        _ if is_class => Some((rolls() * 2.0).floor() as i64),
        _ => None,
    }
}

/// A piece of armour the kit rolled: its template, material, and whether it is the shield.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorPiece {
    pub piece: i64,
    pub material: f64,
    pub shield: bool,
}

/// The kit (`rollEnemyEquipment`'s answer): the right hand's weapon, the left hand's (a weapon, or the shield's
/// template), and the armour.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    pub right_hand: Option<Item>,
    pub left_weapon: Option<Item>,
    pub left_shield: Option<i64>,
    pub armor_pieces: Vec<ArmorPiece>,
}

/// `rollEnemyEquipment(entity, variant, playerLevel, rolls)`: ItemHelper.AssignEnemyStartingEquipment's rolls.
pub fn roll_enemy_equipment(
    gen: &Gen,
    entity: &Value,
    variant: i64,
    player_level: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Kit {
    let range = |lo: i64, hi: i64, r: &mut dyn FnMut() -> f64| lo + (r() * (hi + 1 - lo) as f64).floor() as i64;
    let watch = truthy(entity.get("isClass")) && num(entity, "mobileType") == Some(KNIGHT_CITY_WATCH as f64);
    let level = if watch { 1.0 } else { player_level };
    let mut kit = Kit { right_hand: None, left_weapon: None, left_shield: None, armor_pieces: Vec::new() };
    let chance;
    if variant == 0 {
        let w = range(t::BROADSWORD, t::LONGSWORD, rolls);
        let m = gen.random_material(level, rolls);
        kit.right_hand = Some(gen.create_weapon(w, m, rolls));
        chance = 50.0;
        let shield = range(t::BUCKLER, t::ROUND_SHIELD, rolls);
        if dice100(chance, rolls()) {
            kit.left_shield = Some(shield);
            let material = gen.random_armor_material(level, rolls);
            kit.armor_pieces.push(ArmorPiece { piece: shield, material, shield: true });
        } else if dice100(chance, rolls()) {
            let w = range(t::DAGGER, t::SHORTSWORD, rolls);
            let m = gen.random_material(level, rolls);
            kit.left_weapon = Some(gen.create_weapon(w, m, rolls));
        }
    } else {
        let w = range(t::CLAYMORE, t::BATTLE_AXE, rolls);
        let m = gen.random_material(level, rolls);
        kit.right_hand = Some(gen.create_weapon(w, m, rolls));
        chance = match variant {
            1 => 75.0,
            2 => 90.0,
            _ => 0.0,
        };
    }
    for piece in [t::HELM, t::RIGHT_PAULDRON, t::LEFT_PAULDRON, t::CUIRASS, t::GREAVES, t::BOOTS] {
        if dice100(chance, rolls()) {
            let material = gen.random_armor_material(level, rolls);
            kit.armor_pieces.push(ArmorPiece { piece, material, shield: false });
        }
    }
    kit
}

/// PIECE_BODY_PART: a classic piece's body part.
fn piece_body_part(piece: i64) -> Option<i32> {
    Some(match piece {
        107 => part::HEAD,
        106 => part::RIGHT_ARM,
        105 => part::LEFT_ARM,
        102 => part::CHEST,
        103 => part::HANDS,
        104 => part::LEGS,
        108 => part::FEET,
        _ => return None,
    })
}

/// `enemyArmorValues(entity, armorPieces)`: SetEnemyEquipment's pass - 100 a part, each piece's material x5 off its
/// part (never the Feet: the loop's bound), a shield's value x5 off each part it covers; a class foe clamped to 60, a
/// monster to its own armour.
pub fn enemy_armor_values(entity: &Value, pieces: &[ArmorPiece]) -> [f64; NUMBER_BODY_PARTS] {
    let mut v = [100.0; NUMBER_BODY_PARTS];
    for a in pieces {
        if a.shield {
            let bonus = shield_value(Some(a.piece as f64)).unwrap_or(0.0);
            for &p in shield_parts(Some(a.piece as f64)) {
                v[p as usize] -= bonus * 5.0;
            }
        } else if let Some(p) = piece_body_part(a.piece).filter(|p| *p != part::FEET) {
            v[p as usize] -= material_armor_value(a.material) * 5.0;
        }
    }
    let ceiling = if truthy(entity.get("isClass")) { 60.0 } else { num(entity, "armor").unwrap_or(0.0) };
    for x in v.iter_mut() {
        if *x > ceiling {
            *x = ceiling;
        }
    }
    v
}

/// `equipmentItems(eq)`: every piece AddItem put in Items - the right hand, a left-hand weapon, then each armour piece
/// minted (CreateArmor), the shield's among them.
pub fn equipment_items(gen: &Gen, kit: &Kit) -> Vec<Item> {
    let mut items: Vec<Item> = kit.right_hand.iter().chain(kit.left_weapon.iter()).cloned().collect();
    items.extend(kit.armor_pieces.iter().map(|a| gen.armor_of_material(a.piece as f64, a.material, None)));
    items
}

/// What `equipEnemy` puts on a foe: its armour values, and its kit - each piece's record and the equip slot it was
/// laid in (None: not laid). `weapon` is the right hand's index in `all`, as the entity's `weapon`.
#[derive(Clone, Debug, PartialEq)]
pub struct Equipped {
    pub armor_values: [f64; NUMBER_BODY_PARTS],
    pub all: Vec<Item>,
    pub laid: Vec<Option<i32>>,
    pub weapon: Option<usize>,
}

/// A kit record's place in `Equipped::all`, carried on the record through the chain (the JS's object identity).
const KIT_TAG: &str = "\u{0}kit";

fn kit_index(it: &Item) -> Option<usize> {
    it.num(KIT_TAG).map(|x| x as usize)
}

/// `equipEnemy(entity, mobileType, playerLevel, rolls)`: the kit rolled, its poison, the droppable cut (a humanoid
/// keeps each piece one time in four) added to `items`, and every piece laid in its slot. None for a foe with no kit.
pub fn equip_enemy(
    gen: &Gen,
    entity: &Value,
    mobile_type: i64,
    player_level: f64,
    rolls: &mut dyn FnMut() -> f64,
    items: &mut Vec<Item>,
    bow_left_hand: bool,
) -> Option<Equipped> {
    let career = num(entity, "careerIndex").map_or(-1, |c| c as i64);
    let variant = equipment_variant_for(career, truthy(entity.get("isClass")), rolls)?;
    let mut kit = roll_enemy_equipment(gen, entity, variant, player_level, rolls);
    let armor_values = enemy_armor_values(entity, &kit.armor_pieces);
    if let Some(w) = kit.right_hand.as_mut() {
        if let Some(pt) = roll_enemy_weapon_poison(mobile_type as f64, player_level, rolls) {
            w.set_num("poisonType", pt);
        }
    }
    let weapon = kit.right_hand.is_some().then_some(0);
    let mut all = equipment_items(gen, &kit);
    for (i, it) in all.iter_mut().enumerate() {
        it.set_num(KIT_TAG, i as f64);
    }
    let humanoid = is_humanoid(entity);
    for it in &all {
        if !humanoid || rolls() < HUMANOID_LOOT_ITEM_SCALE {
            items.push(it.clone());
        }
    }
    let mut slots: Vec<Option<Item>> = vec![None; 27];
    let mut laid = vec![None; all.len()];
    for (i, it) in all.iter().enumerate() {
        let s = gen.rules.equip_slot(&slots, it, bow_left_hand);
        if s == slot::NONE || slots[s as usize].is_some() {
            continue;
        }
        slots[s as usize] = Some(it.clone());
        laid[i] = Some(s);
    }
    Some(Equipped { armor_values, all, laid, weapon })
}

/// The terms of one roll (every one an argument: PARTY-LOOT).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnTerms {
    /// effectiveLevel(player) and gender: the table's and the kit's level.
    pub level: f64,
    pub female: bool,
    /// lootGateLevel(player): the ladder's gate.
    pub gate_level: f64,
    /// RENOWN-LOOT's quarters, the roller's Luck and finders (None: none registered).
    pub quarters: f64,
    pub luck: f64,
    pub find: Option<f64>,
    /// ELITE: the drop chance's and the ladder's multipliers.
    pub drop_mult: f64,
    pub quality_mult: f64,
}

/// What the world hands the chain.
pub struct LootWorld<'a, 'l> {
    pub gen: &'a Gen,
    pub ladder: &'a Ladder<'l>,
    pub cap: &'a CapRules<'a>,
    /// wildZone.js wildFoeLoot(entity): 1 off the open zone.
    pub wide: f64,
    pub bow_left_hand: bool,
}

/// A body's loot after the chain: the items (`kit_at`: each one's kit record, the same piece), its kit (laid in
/// slots), the cap it was stamped with.
#[derive(Clone, Debug, PartialEq)]
pub struct Spawned {
    pub items: Vec<Item>,
    pub kit_at: Vec<Option<usize>>,
    pub equipped: Option<Equipped>,
    pub loot_cap: Option<f64>,
}

impl Spawned {
    /// Each laid slot's record and its index in `items` (None: not on the body).
    pub fn slots(&self) -> Vec<(i32, Option<usize>, &Item)> {
        let Some(e) = &self.equipped else { return Vec::new() };
        e.all
            .iter()
            .enumerate()
            .filter_map(|(i, it)| Some((e.laid[i]?, self.kit_at.iter().position(|k| *k == Some(i)), it)))
            .collect()
    }
}

fn sync_kit<'a>(e: &mut Equipped, from: impl Iterator<Item = &'a Item>) {
    for it in from {
        if let Some(i) = kit_index(it) {
            e.all[i] = it.clone();
        }
    }
}

/// EnemyEntity.OnLootSpawned's subscriber: over the loot, the kit and the dice.
pub type LootSpawned<'a> = dyn FnMut(&mut Vec<Item>, &mut Vec<Item>, &mut dyn FnMut() -> f64) + 'a;

fn untag(it: &mut Item) {
    it.0.remove(KIT_TAG);
}

/// `spawnEnemyLoot(entity, mobileType, basics, player, opts)`: SetEnemyCareer's whole chain - the table, the kit, the
/// trio and the extras, PLAIN-LOOT's keep (what it lets go into `rejects`), Roleplay & Realism: Items' condition
/// roll, OnLootSpawned (`spawned`, over the items and the kit), FOE-CAP's stamp, the ladder, and the cap. Sets the
/// entity's `armorValues` and `lootCap`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_loot(
    w: &LootWorld,
    entity: &mut Value,
    mobile_type: i64,
    basics: Option<&Value>,
    terms: &SpawnTerms,
    rolls: &mut dyn FnMut() -> f64,
    extras: &mut [LootHandler<'_>],
    spawned: Option<&mut LootSpawned<'_>>,
    mut rejects: Option<&mut Vec<Item>>,
) -> Spawned {
    let scale = (if is_humanoid(entity) { HUMANOID_LOOT_ITEM_SCALE } else { 1.0 }) * terms.drop_mult;
    let table = basics.and_then(|b| b.get("lootTableKey")).and_then(Value::as_str).unwrap_or("-");
    let key = w.gen.enemy_loot_table_key(mobile_type, table);
    let who = Who { level: terms.level, female: terms.female };
    let opts = LootOpts { item_chance_scale: scale, mobile_type: Some(mobile_type) };
    let mut items = w.gen.generate_items(&key, who, rolls, opts);
    let mut eq = equip_enemy(w.gen, entity, mobile_type, terms.level, rolls, &mut items, w.bow_left_hand);
    if let Some(e) = &eq {
        entity["armorValues"] = json!(e.armor_values);
    }
    if let Some(b) = basics {
        let lb = EnemyLootBasics {
            map_chance: num(b, "mapChance").unwrap_or(0.0),
            loot_table_key: b.get("lootTableKey").and_then(Value::as_str).map(str::to_string),
        };
        w.gen.add_enemy_loot_extras(&mut items, &lb, rolls, extras);
    }
    let keep = plain_foe_loot_keep(terms.quarters);
    if !elite_looted(entity) {
        let mut kept = Vec::with_capacity(items.len());
        for it in items {
            if is_gold_pieces(&it) || rolls() < keep {
                kept.push(it);
            } else if let Some(r) = rejects.as_deref_mut() {
                r.push(it);
            }
        }
        items = kept;
    }
    // the kit's records the body no longer carries, after the body's own (`new Set([...items, ...worn])`)
    let mut worn_off: Vec<Item> = eq
        .as_ref()
        .map(|e| e.all.iter().filter(|k| !items.iter().any(|x| kit_index(x) == kit_index(k))).cloned().collect())
        .unwrap_or_default();
    if w.gen.condition_based_prices {
        let n = items.len();
        items.append(&mut worn_off);
        random_condition_loot_items(&mut items, rolls);
        worn_off = items.split_off(n);
    }
    if let Some(f) = spawned {
        f(&mut items, &mut worn_off, rolls);
    }
    // one record a kit piece (the JS's one object): what the condition and the subscribers left on it holds, whether
    // or not the body keeps it past the cap
    if let Some(e) = eq.as_mut() {
        sync_kit(e, items.iter().chain(worn_off.iter()));
    }
    let level = basics.and_then(|b| num(b, "level"));
    let affinity = basics.and_then(|b| b.get("affinity")).and_then(Value::as_str);
    let plain = plain_foe_loot_rule(entity, level, affinity, w.wide);
    if let Some(p) = plain {
        entity["lootCap"] = json!(p.cap);
    }
    let laid_kit = |it: &Item| eq.as_ref().is_some_and(|e| kit_index(it).is_some_and(|i| e.laid[i].is_some()));
    let mut body = Corpse {
        worn: items.iter().map(laid_kit).collect(),
        items,
        level: num(entity, "level"),
        mobile_type: num(entity, "mobileType"),
        champion: entity.get("champion").and_then(Value::as_str).map(str::to_string),
    };
    let opts = CorpseOpts {
        luck: terms.luck,
        quality_mult: terms.quality_mult,
        weights: plain.filter(|p| p.plain_ladder).map(|_| plain_foe_rarity_weights(terms.quarters)),
        find: terms.find,
        level: Some(terms.gate_level),
    };
    w.ladder.roll_corpse_loot(&mut body, &Basics { level, affinity: affinity.map(str::to_string) }, rolls, &opts);
    let mut items = body.items;
    cap_foe_loot(entity, &mut items, w.cap);
    // and the body's after the ladder; a rejected piece is that record too
    if let Some(e) = eq.as_mut() {
        sync_kit(e, items.iter());
        if let Some(r) = rejects {
            for it in r.iter_mut() {
                if let Some(i) = kit_index(it) {
                    *it = e.all[i].clone();
                }
                untag(it);
            }
        }
        e.all.iter_mut().for_each(untag);
    }
    let kit_at = items.iter().map(kit_index).collect();
    items.iter_mut().for_each(untag);
    let loot_cap = entity.get("lootCap").and_then(Value::as_f64);
    Spawned { items, kit_at, equipped: eq, loot_cap }
}

/// The room's bonus terms (`rollRoomBonus`'s argument).
pub struct BonusTerms<'a> {
    pub pile: bool,
    pub deep_pile: bool,
    pub rejects: &'a [Item],
    pub basics: Option<&'a Value>,
    pub mobile_type: Option<f64>,
    pub champion: Option<String>,
    pub level: f64,
    pub loot_cap: Option<f64>,
    pub base_items: &'a [Item],
    pub fighters: f64,
    /// liveStat(player, 'luck') and renownLootQuarters(): the player's own.
    pub luck: f64,
    pub own_quarters: f64,
    /// restItemsAvailable().
    pub rest_open: bool,
}

/// `rollRoomBonus(...)`: a player's own layer over a room's shared base - each piece the base's keep let go kept on
/// the share between the base's step and the player's, the supplies' bonus, the ladder over them (a capped body's on
/// the plain ladder), the won weapons' sigils, and the cap left after the base (a quiver's arrows uncounted). `mint`
/// makes a supply the bonus adds.
pub fn roll_room_bonus(
    w: &LootWorld,
    b: &BonusTerms,
    rolls: &mut dyn FnMut() -> f64,
    mint: &mut dyn FnMut(BonusSupply) -> Option<Item>,
) -> Vec<Item> {
    let own = b.own_quarters;
    let whole = |c: Option<f64>| c.filter(|x| x.is_finite() && x.fract() == 0.0);
    let mut pieces = Vec::new();
    let mut supplies = |pile: bool, pieces: &mut Vec<Item>, rolls: &mut dyn FnMut() -> f64| {
        for s in roll_bonus_supplies(pile, ROOM_BASE_QUARTERS, own, b.rest_open, rolls) {
            pieces.extend(mint(s));
        }
    };
    if !b.pile {
        let share = bonus_share(plain_foe_loot_keep(ROOM_BASE_QUARTERS), plain_foe_loot_keep(own));
        for r in b.rejects {
            if rolls() < share {
                pieces.push(r.clone());
            }
        }
        let key = b.basics.and_then(|x| x.get("lootTableKey")).and_then(Value::as_str);
        if key.is_some_and(|k| !k.is_empty() && k != "-") {
            supplies(false, &mut pieces, rolls);
        }
        if !pieces.is_empty() {
            let mut body = Corpse {
                worn: vec![false; pieces.len()],
                items: pieces,
                level: Some(b.level),
                mobile_type: b.mobile_type,
                champion: b.champion.clone(),
            };
            let basics = Basics {
                level: b.basics.and_then(|x| num(x, "level")),
                affinity: b.basics.and_then(|x| x.get("affinity")).and_then(Value::as_str).map(str::to_string),
            };
            let opts = CorpseOpts {
                luck: b.luck,
                weights: whole(b.loot_cap).map(|_| plain_foe_rarity_weights(own)),
                ..CorpseOpts::default()
            };
            w.ladder.roll_corpse_loot(&mut body, &basics, rolls, &opts);
            pieces = body.items;
        }
    } else if b.deep_pile {
        supplies(true, &mut pieces, rolls);
    }
    w.ladder.stamp_won_weapons(&mut pieces, b.fighters, rolls);
    if let Some(cap) = whole(b.loot_cap) {
        let base = b.base_items.iter().filter(|it| !it.is("Weapons", ARROW_TEMPLATE)).count() as f64;
        cap_loot_list(&mut pieces, (cap - base).max(0.0), w.cap);
    }
    pieces
}
