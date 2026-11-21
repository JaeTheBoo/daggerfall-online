//! The drop at a death in the zone, the client's side: what a killer may pick (`worn_offer`), a record as it leaves
//! (`wild_record`), the packs at the player's side, and the account service's answer applied to the player's record
//! (`wild_take_took`). Ported from `src/systems/wild/wildDropLaw.js` and `src/systems/wild/wildLeaf.js`.
//!
//! The take itself (`takeWildDeath`, `takeWildLastRoll`, `wildDropCandidates`) is the service's and is not ported.

use dfo_motor::jsmath as m;
use serde_json::{json, Map, Value};

use super::death::WILD_ITEMS_MAX;
use super::js::{jnum, num, safe_int, strict_eq, to_number, truthy};

/// `src/systems/wild/wildLeaf.js` `WILD_NEVER_GROUPS`: groups a death never drops.
pub const WILD_NEVER_GROUPS: [&str; 4] = ["Transportation", "Deeds", "QuestItems", "Currency"];
/// `src/systems/wild/wildLeaf.js` `WILD_REVENANTS_MAX`: sworn revenants at the side in the zone.
pub const WILD_REVENANTS_MAX: usize = 1;
/// `WILD_GOLD_DIVISOR`: a death takes a tenth of the gold.
pub const WILD_GOLD_DIVISOR: f64 = 10.0;
/// `WILD_GOLD_LOSS`.
pub const WILD_GOLD_LOSS: f64 = 1.0 / WILD_GOLD_DIVISOR;

/// `src/net/realm/realmTradeLaw.js` `RECEIVER_MARKS`: the receiver's marks, never part of what an item is.
// shortcut: private copy of src/net/realm/realmTradeLaw.js:RECEIVER_MARKS (owned by the realm crate), dedupe at merge.
pub const RECEIVER_MARKS: [&str; 7] =
    ["equipSlot", "questItem", "acquired", "wagonEntry", "horseBond", "horseFed", "appearance"];

/// `WILD_PACK.crew`: a crew mate's pack's name.
pub fn pack_crew(boat: &Value, name: &Value) -> String {
    format!("crew:{}:{}", js_str(boat), js_str(name))
}
/// `WILD_PACK.sworn`.
pub fn pack_sworn(id: &Value) -> String {
    format!("sworn:{}", js_str(id))
}
/// `WILD_PACK.kit`.
pub fn pack_kit(id: &Value) -> String {
    format!("kit:{}", js_str(id))
}

fn js_str(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::String(s) => s.clone(),
        Value::Number(n) => super::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Array(_) | Value::Object(_) => "[object Object]".into(),
    }
}

/// `src/systems/equip.js` `isEquipped`: worn.
pub fn is_equipped(item: &Value) -> bool {
    !matches!(item.get("equipSlot"), None | Some(Value::Null))
}

/// `src/systems/wild/wildLeaf.js` `wildSwornAtSide`: the sworn revenant at the side (one at most), out of a revenant list.
pub fn wild_sworn_at_side(list: Option<&Value>) -> Vec<&Value> {
    list.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|r| {
            truthy(Some(r))
                && truthy(r.get("sworn"))
                && !truthy(r.get("defeated"))
                && !truthy(r.get("gone"))
                && match r.get("companion").and_then(|c| c.get("state")) {
                    None | Some(Value::Null) => true,
                    Some(s) => s == "with",
                }
        })
        .take(WILD_REVENANTS_MAX)
        .collect()
}

/// A pack at the player's side a drop may take from (`wildPacks`' entries): a crew mate's, a sworn revenant's, or the
/// revenant's worn kit (`kit`: the gear's keys, one per item).
#[derive(Clone, Debug, PartialEq)]
pub struct WildPack {
    pub f: String,
    pub items: Vec<Value>,
    pub kit: Option<KitPack>,
}

/// A worn kit's gear (`kitPack`): the whole gear object, and which key each of the pack's items is.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPack {
    pub gear: Map<String, Value>,
    pub keys: Vec<String>,
}

impl WildPack {
    /// `kitPack`'s `put(left)`: the gear as the drop leaves it (a piece taken is gone, a coin lowered is written).
    fn put(&mut self) {
        let Some(kit) = &mut self.kit else { return };
        for (k, it) in kit.keys.iter().zip(&self.items) {
            kit.gear.insert(k.clone(), it.clone());
        }
        let keys = &kit.keys;
        kit.gear.retain(|k, v| !v.is_object() || keys.contains(k));
    }
}

/// `wildPacks(party, revenants)`: the packs at the side - each crew mate's, then the sworn revenant's and its kit.
pub fn wild_packs(party: Option<&Value>, revenants: Option<&Value>) -> Vec<WildPack> {
    let mut out = Vec::new();
    for c in party.and_then(Value::as_array).into_iter().flatten() {
        if let Some(items) = c.get("items").and_then(Value::as_array) {
            let null = Value::Null;
            out.push(WildPack {
                f: pack_crew(c.get("boat").unwrap_or(&null), c.get("name").unwrap_or(&null)),
                items: items.clone(),
                kit: None,
            });
        }
    }
    for r in wild_sworn_at_side(revenants) {
        let null = Value::Null;
        let id = r.get("id").unwrap_or(&null);
        let comp = r.get("companion");
        if let Some(items) = comp.and_then(|c| c.get("items")).and_then(Value::as_array) {
            out.push(WildPack { f: pack_sworn(id), items: items.clone(), kit: None });
        }
        if let Some(gear) = comp.and_then(|c| c.get("gear")).and_then(Value::as_object) {
            let (keys, items): (Vec<String>, Vec<Value>) =
                gear.iter().filter(|(_, v)| v.is_object()).map(|(k, v)| (k.clone(), v.clone())).unzip();
            out.push(WildPack { f: pack_kit(id), items, kit: Some(KitPack { gear: gear.clone(), keys }) });
        }
    }
    out
}

/// `wornOffer(items)`: the worn pieces a killer may pick (at most `WILD_ITEMS_MAX`). `can_lose` is
/// `src/systems/wild/wildDropLaw.js` `wildCanLose`, the item law's (not ported here).
pub fn worn_offer<'a>(items: &'a [Value], can_lose: &dyn Fn(&Value) -> bool) -> Vec<&'a Value> {
    items.iter().filter(|it| truthy(Some(it)) && is_equipped(it) && can_lose(it)).take(WILD_ITEMS_MAX).collect()
}

/// `wildRecord(item)`: a record as it leaves its owner - a deep copy without the receiver's marks.
pub fn wild_record(item: &Value) -> Value {
    let mut copy = item.clone();
    if let Some(o) = copy.as_object_mut() {
        for k in RECEIVER_MARKS {
            o.remove(k);
        }
    }
    copy
}

/// `wildTookOf(taken, from)`: the service's list of what a drop took, as the fallen's page reads it back (gold left
/// out).
pub fn wild_took_of(taken: &[Value], from: &[String]) -> Vec<Value> {
    taken
        .iter()
        .zip(from)
        .filter(|(_, f)| f.as_str() != "gold")
        .map(|(it, f)| {
            let or_null = |k: &str| match it.get(k) {
                None | Some(Value::Null) => Value::Null,
                Some(v) => v.clone(),
            };
            let s = |k: &str| it.get(k).and_then(Value::as_str).map_or(Value::Null, |s| Value::String(s.into()));
            let mat = match it.get("material") {
                None | Some(Value::Null) => Value::from(0),
                Some(v) => v.clone(),
            };
            let sc = match it.get("stackCount") {
                None | Some(Value::Null) => 1.0,
                v => to_number(v),
            };
            json!({ "g": or_null("group"), "t": or_null("templateIndex"), "m": mat, "u": s("uid"), "p": s("provenance"),
                "n": jnum(m::max(1.0, m::floor(sc))), "f": f })
        })
        .collect()
}

/// What `wild_take_took` took out of the record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Took {
    pub items: Vec<Value>,
    /// The letters of credit lowered: how many, and the gold.
    pub letters: Option<(f64, f64)>,
}

fn field_num(v: Option<&Value>, dflt: f64) -> f64 {
    match v {
        None | Some(Value::Null) => dflt,
        v => to_number(v),
    }
}

fn same(it: &Value, s: &Value) -> bool {
    if !truthy(Some(it)) {
        return false;
    }
    if truthy(s.get("u")) {
        return strict_eq(it.get("uid"), s.get("u"));
    }
    if truthy(s.get("p")) {
        return strict_eq(it.get("provenance"), s.get("p"));
    }
    let mat = match it.get("material") {
        None | Some(Value::Null) => json!(0),
        Some(v) => v.clone(),
    };
    !truthy(it.get("uid"))
        && !truthy(it.get("provenance"))
        && strict_eq(it.get("group"), s.get("g"))
        && strict_eq(it.get("templateIndex"), s.get("t"))
        && strict_eq(Some(&mat), s.get("m"))
        && num(s.get("n")) == Some(m::max(1.0, m::floor(field_num(it.get("stackCount"), 1.0))))
}

fn set_num(o: &mut Value, k: &str, x: f64) {
    if let Some(o) = o.as_object_mut() {
        o.insert(k.into(), jnum(x));
    }
}

fn nonneg_floor(v: Option<&Value>) -> f64 {
    m::max(0.0, m::floor(field_num(v, 0.0)))
}

/// `wildTakeTook(entity, took, gold, before, packs)`: the service's answer to my drop applied to my record - each
/// piece it took out of the bag, the cart or a pack at my side (`before` sees it first), the gold out of the purse,
/// the cart's coin and each pack's coin, and each letter of credit lowered by its share.
pub fn wild_take_took(
    entity: &mut Value,
    took: Option<&Value>,
    gold: Option<&Value>,
    before: &mut dyn FnMut(&Value),
    packs: &mut [WildPack],
) -> Took {
    let mut out = Took::default();
    for s in took.and_then(Value::as_array).into_iter().flatten() {
        let f = s.get("f").and_then(Value::as_str);
        let list: Option<&mut Vec<Value>> = match f {
            Some("cart") => entity.get_mut("wagonItems").and_then(Value::as_array_mut),
            Some("bag") => entity.get_mut("items").and_then(Value::as_array_mut),
            _ => packs.iter_mut().find(|p| Some(p.f.as_str()) == f).map(|p| &mut p.items),
        };
        let Some(list) = list else { continue };
        let Some(i) = list.iter().position(|it| same(it, s)) else { continue };
        before(&list[i]);
        out.items.push(list.remove(i));
        if !matches!(f, Some("cart" | "bag")) {
            if let Some(p) = packs.iter_mut().find(|p| Some(p.f.as_str()) == f) {
                if let Some(kit) = &mut p.kit {
                    if i < kit.keys.len() {
                        let k = kit.keys.remove(i);
                        kit.gear.remove(&k);
                    }
                }
            }
        }
    }
    let purse = m::max(0.0, m::floor(field_num(gold.and_then(|g| g.get("purse")), 0.0)));
    let cart = m::max(0.0, m::floor(field_num(gold.and_then(|g| g.get("cart")), 0.0)));
    if purse != 0.0 && !purse.is_nan() {
        let have = m::floor(field_num(entity.get("goldPieces"), 0.0));
        set_num(entity, "goldPieces", m::max(0.0, have - purse));
    }
    if cart != 0.0 && !cart.is_nan() {
        if let Some(coin) = entity
            .get_mut("wagonItems")
            .and_then(Value::as_array_mut)
            .and_then(|w| w.iter_mut().find(|i| i.get("group").and_then(Value::as_str) == Some("Currency")))
        {
            let sc = m::floor(field_num(coin.get("stackCount"), 1.0));
            set_num(coin, "stackCount", m::max(0.0, sc - cart));
        }
    }
    if let Some(letters) = gold.and_then(|g| g.get("letters")).and_then(Value::as_object) {
        for (u, share) in letters {
            let n = m::max(0.0, m::floor(or_zero(to_number(Some(share)))));
            if n == 0.0 {
                continue;
            }
            let hit = find_uid(entity, packs, u);
            let Some(it) = hit else { continue };
            let Some(v) = safe_int(it.get("value")) else { continue };
            set_num(it, "value", m::max(0.0, v - n));
            let (c, g) = out.letters.unwrap_or((0.0, 0.0));
            out.letters = Some((c + 1.0, g + n));
        }
    }
    for p in packs.iter_mut() {
        let n = nonneg_floor(gold.and_then(|g| g.get("packs")).and_then(|ps| ps.get(&p.f)));
        if n != 0.0 && !n.is_nan() {
            if let Some(c) = p.items.iter_mut().find(|i| i.get("group").and_then(Value::as_str) == Some("Currency")) {
                let sc = m::floor(field_num(c.get("stackCount"), 1.0));
                set_num(c, "stackCount", m::max(0.0, sc - n));
            }
        }
        p.put();
    }
    out
}

fn or_zero(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

/// The first record with `uid == u` across the bag, the cart and the packs (`lists.flat().find`).
fn find_uid<'a>(entity: &'a mut Value, packs: &'a mut [WildPack], u: &str) -> Option<&'a mut Value> {
    let is = |x: &Value| x.get("uid").and_then(Value::as_str) == Some(u);
    let in_bag = entity.get("items").and_then(Value::as_array).is_some_and(|l| l.iter().any(is));
    if in_bag {
        return entity.get_mut("items").and_then(Value::as_array_mut).and_then(|l| l.iter_mut().find(|x| is(x)));
    }
    let in_cart = entity.get("wagonItems").and_then(Value::as_array).is_some_and(|l| l.iter().any(is));
    if in_cart {
        return entity.get_mut("wagonItems").and_then(Value::as_array_mut).and_then(|l| l.iter_mut().find(|x| is(x)));
    }
    packs.iter_mut().flat_map(|p| p.items.iter_mut()).find(|x| is(x))
}
