//! The Fleet's ledger and its refits' price and stores (`src/systems/fleet.js`): `upgrade_cost` (upgradeCost: a tier's
//! gold, materials and captain's level), `materials_for` (materialsFor: whether the stores pay a tier, tried on copies,
//! with materialCount, takeMaterials, refitMetalOf, meltable and the take order under it), and the ledger's records
//! (`Fleet`: fleetShips, fleetShip, knowShip, forgetShip, fleetCrossed and restoreFleetSaveData's records).
//!
//! The ledger keeps her numbers, name, refits, bank claim, port and name board. Her marks (flag, paint, cabin stain,
//! fittings, figurehead) go through their own doors in dfo-sea `marks`, and her deed item (mintDeed, a title's
//! message and name) is the pack's: the book here holds her number alone. The gold of a tier is also dfo-tail's
//! `yards::shipyard::upgrade_gold`, which the shipyard's resale reads.

use dfo_items::js::{to_number, truthy, value_to_string};
use dfo_js::{round, to_int32};
use dfo_motor::jsmath::{max, min};
use dfo_sea::boat::HULL_PRICES;
use dfo_sea::tables::{HULL_NAMES, HULL_VARIANT_COUNTS};
use serde_json::Value;

/// `UPGRADE_LINES`: each line's id and the materials it is built of.
pub const UPGRADE_LINES: [(&str, &[&str]); 4] = [
    ("hold", &["timber", "iron"]),
    ("rigging", &["timber", "pitch"]),
    ("hull", &["timber", "pitch", "iron"]),
    ("guns", &["iron", "pitch"]),
];
/// `BASE_TIERS`: the shipwright's own tiers.
pub const BASE_TIERS: f64 = 3.0;
/// `ORE_TIERS`: each metal tier's ore, captain's level, gold for a Small Ship and metal count.
pub const ORE_TIERS: [(&str, f64, f64, f64); 9] = [
    ("steel", 3.0, 6000.0, 4.0),
    ("silver", 5.0, 9000.0, 4.0),
    ("elven", 8.0, 13000.0, 5.0),
    ("dwarven", 11.0, 18000.0, 5.0),
    ("mithril", 14.0, 24000.0, 6.0),
    ("adamantium", 17.0, 32000.0, 6.0),
    ("ebony", 20.0, 42000.0, 7.0),
    ("orcish", 24.0, 55000.0, 7.0),
    ("daedric", 28.0, 70000.0, 8.0),
];
/// `UPGRADE_TIERS`.
pub const UPGRADE_TIERS: f64 = BASE_TIERS + ORE_TIERS.len() as f64;
/// `TIER_GOLD` and `TIER_MATS`: a base tier's gold and each material's count, for a Small Ship.
pub const TIER_GOLD: [f64; 3] = [600.0, 1500.0, 3500.0];
pub const TIER_MATS: [f64; 3] = [3.0, 6.0, 10.0];
/// `HULL_UPGRADE_SCALE`: each hull's share of a Small Ship's price.
pub const HULL_UPGRADE_SCALE: [f64; 5] = [0.5, 0.75, 1.0, 1.75, 2.5];
/// `WEAPONS.Arrow` (src/characters/weapons.js): an arrow is never melted down.
const ARROW: f64 = 131.0;

/// `MATERIALS`: each store's kind, its templates (ingots, bundles) and its metal (an ore's, else none).
pub const MATERIALS: [(&str, &[f64], Option<f64>); 12] = [
    (
        "timber",
        &[1604.0, 645.0, 646.0, 647.0, 648.0, 649.0, 650.0, 651.0, 635.0, 636.0, 637.0, 638.0, 639.0, 640.0, 641.0],
        None,
    ),
    ("iron", &[71.0, 620.0, 621.0], None),
    ("pitch", &[14.0, 653.0], None),
    ("steel", &[621.0], Some(1.0)),
    ("silver", &[622.0], Some(2.0)),
    ("elven", &[623.0], Some(3.0)),
    ("dwarven", &[624.0], Some(4.0)),
    ("mithril", &[625.0], Some(5.0)),
    ("adamantium", &[626.0], Some(6.0)),
    ("ebony", &[627.0, 630.0], Some(7.0)),
    ("orcish", &[628.0], Some(8.0)),
    ("daedric", &[629.0], Some(9.0)),
];

fn material(kind: &str) -> Option<&'static (&'static str, &'static [f64], Option<f64>)> {
    MATERIALS.iter().find(|m| m.0 == kind)
}

/// One material a tier takes.
#[derive(Clone, Debug, PartialEq)]
pub struct MatCount {
    pub kind: &'static str,
    pub n: f64,
}

/// `upgradeCost`'s answer: the gold, the materials and the captain's level it asks (1: none).
#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeCost {
    pub gold: f64,
    pub mats: Vec<MatCount>,
    pub level: f64,
}

/// `HULL_UPGRADE_SCALE[hull] ?? 1`, the hull read as the property key the JS makes of it.
fn hull_scale(hull: Option<&Value>) -> f64 {
    let key = hull.map_or_else(|| "undefined".to_string(), value_to_string);
    if key == "length" {
        return HULL_UPGRADE_SCALE.len() as f64;
    }
    key.parse::<usize>()
        .ok()
        .filter(|i| i.to_string() == key)
        .and_then(|i| HULL_UPGRADE_SCALE.get(i))
        .copied()
        .unwrap_or(1.0)
}

/// A table read at a JS number index: a whole index in range, else undefined (NaN in the arithmetic).
fn at(table: &[f64], i: f64) -> f64 {
    if i.fract() == 0.0 && i >= 0.0 {
        table.get(i as usize).copied().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `upgradeCost(hull, id, tier)`: her next tier of line `id` at `tier`, or None past the last (or no such line).
/// A fractional metal tier, which the JS throws on (`ORE_TIERS[1.5].gold`), is None here.
pub fn upgrade_cost(hull: Option<&Value>, id: &str, tier: f64) -> Option<UpgradeCost> {
    let (_, mats) = UPGRADE_LINES.iter().find(|l| l.0 == id)?;
    if !(0.0..UPGRADE_TIERS).contains(&tier) {
        return None;
    }
    let k = hull_scale(hull);
    let n = |c: f64| max(1.0, round(c * k));
    if tier < BASE_TIERS {
        let c = n(at(&TIER_MATS, tier));
        return Some(UpgradeCost {
            gold: round(at(&TIER_GOLD, tier) * k / 10.0) * 10.0,
            mats: mats.iter().map(|kind| MatCount { kind, n: c }).collect(),
            level: 1.0,
        });
    }
    let t = tier - BASE_TIERS;
    if t.fract() != 0.0 {
        return None;
    }
    let (ore, level, gold, count) = ORE_TIERS[t as usize];
    Some(UpgradeCost {
        gold: round(gold * k / 10.0) * 10.0,
        mats: vec![MatCount { kind: ore, n: n(count) }, MatCount { kind: mats[0], n: n(TIER_MATS[2]) }],
        level,
    })
}

/// What decides whether a piece is bound (`isBound`: its template row or the realm's lock): dfo-rulesc's `Binds`.
pub use dfo_rulesc::systems::item::marks::Binds;

fn listed(v: Option<&Value>) -> bool {
    v.and_then(Value::as_array).is_some_and(|a| !a.is_empty())
}
fn int_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|m| m.is_finite() && m.fract() == 0.0)
}
fn template_of(it: &Value) -> Option<f64> {
    it.get("templateIndex").and_then(Value::as_f64)
}

/// `refitMetalOf(item)`: a weapon's metal (never an arrow's) or a plate piece's, 0 iron to 9 Daedric; else None.
pub fn refit_metal_of(item: &Value) -> Option<f64> {
    let m = int_of(item.get("material"))?;
    match item.get("group").and_then(Value::as_str) {
        Some("Weapons") => (template_of(item) != Some(ARROW) && (0.0..=9.0).contains(&m)).then_some(m),
        Some("Armor") => dfo_items::armor::plate_metal(m),
        _ => None,
    }
}

/// `meltable(item)`: a plain piece alone - never worn, locked, bound, conjured, a quest's, an artifact, a sigil's, a
/// player's make, enchanted, graded past Common, a Legendary or socketed.
pub fn meltable(item: &Value, binds: &Binds) -> bool {
    let g = |k: &str| item.get(k);
    let nullish = |k: &str| matches!(g(k), None | Some(Value::Null));
    let summoned = match g("timeForItemToDisappear") {
        None | Some(Value::Null) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(_) => true,
    };
    truthy(Some(item))
        && nullish("equipSlot")
        && !dfo_rulesc::systems::item::marks::is_locked(item)
        && !binds.is_bound(item)
        && !summoned
        && !truthy(g("questItem"))
        && !truthy(g("artifact"))
        && !truthy(g("sigil"))
        && !g("provenance").is_some_and(Value::is_string)
        && !listed(g("enchantments"))
        && !listed(g("customEnchantments"))
        && !truthy(g("magic"))
        && (nullish("rarity") || g("rarity").and_then(Value::as_str) == Some("common"))
        && !listed(g("affixes"))
        && !truthy(g("legendary"))
        && nullish("socket")
        && !listed(g("sockets"))
}

/// `isOf(item, kind)`: one of the kind's templates, or (an ore) a meltable piece of its metal.
fn is_of(item: &Value, kind: &str, binds: &Binds) -> bool {
    let Some((_, templates, metal)) = material(kind) else { return false };
    truthy(Some(item))
        && (template_of(item).is_some_and(|t| templates.contains(&t))
            || (metal.is_some() && refit_metal_of(item) == *metal && meltable(item, binds)))
}

/// `Math.max(1, it.stackCount | 0 || 1)`: what a stack counts.
fn stack_of(it: &Value) -> f64 {
    let n = f64::from(to_int32(to_number(it.get("stackCount"))));
    max(1.0, if n == 0.0 { 1.0 } else { n })
}

/// `materialCount(lists, kind)`: how many of `kind` stand in `lists`.
pub fn material_count(lists: &[Vec<Value>], kind: &str, binds: &Binds) -> f64 {
    lists.iter().flatten().filter(|it| is_of(it, kind, binds)).map(stack_of).sum()
}

/// One pass of takeMaterials: what it takes.
type Take<'a> = Box<dyn Fn(&Value) -> bool + 'a>;

/// `takeMaterials(lists, kind, n)`: `n` of `kind` taken out of `lists` (its own ingots, then ones another store shares,
/// then pieces melted down), or false (nothing taken) when they hold too few. `kind` is one of `MATERIALS`.
pub fn take_materials(lists: &mut [Vec<Value>], kind: &str, n: f64, binds: &Binds) -> bool {
    if material_count(lists, kind, binds) < n {
        return false;
    }
    let Some((_, t, _)) = material(kind) else { return false };
    let lent_of = |tpl: f64| MATERIALS.iter().any(|m| m.0 != kind && m.1.contains(&tpl));
    let lent: Vec<f64> = t.iter().copied().filter(|&x| lent_of(x)).collect();
    let own: Vec<f64> = t.iter().copied().filter(|x| !lent.contains(x)).collect();
    let mut passes: Vec<Take> = Vec::new();
    for ts in [own, lent] {
        if !ts.is_empty() {
            passes
                .push(Box::new(move |it: &Value| truthy(Some(it)) && template_of(it).is_some_and(|x| ts.contains(&x))));
        }
    }
    passes.push(Box::new(|it: &Value| is_of(it, kind, binds)));
    let mut left = n;
    for take in &passes {
        for list in lists.iter_mut() {
            let mut i = 0;
            while i < list.len() && left > 0.0 {
                if !take(&list[i]) {
                    i += 1;
                    continue;
                }
                let have = stack_of(&list[i]);
                if have > left {
                    if let Some(m) = list[i].as_object_mut() {
                        m.insert("stackCount".into(), dfo_items::js::number(have - left));
                    }
                    left = 0.0;
                    break;
                }
                left -= have;
                list.remove(i);
            }
        }
    }
    true
}

/// `materialsFor(lists, mats)`: whether every one of `mats` can be taken out of `lists` together (a thing taken for one
/// is not there for the next), the stores no piece is melted for first. Tried on copies: `lists` is not changed.
/// CLIENT-DECIDES: src/systems/fleet.js:327
pub fn materials_for(lists: &[Vec<Value>], mats: &[MatCount], binds: &Binds) -> bool {
    let mut copy = lists.to_vec();
    let mut order: Vec<&MatCount> = mats.iter().collect();
    // a stable sort, as the JS's
    order.sort_by_key(|m| material(m.kind).is_some_and(|x| x.2.is_some()));
    order.iter().all(|m| take_materials(&mut copy, m.kind, m.n, binds))
}

// ---- the ledger ----

/// `FLEET_MAX`, `CROSSED_MAX` and `SHIP_VALUE_MAX`: a save's bounds.
pub const FLEET_MAX: usize = 256;
pub const CROSSED_MAX: usize = 4096;
pub const SHIP_VALUE_MAX: f64 = 10_000_000.0;

/// Her bank claim: the region whose loan bought her, and its due day.
#[derive(Clone, Debug, PartialEq)]
pub struct Credit {
    pub region: f64,
    pub due: f64,
}
/// Where she waits: the port's name, and whether past the Veil.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipPort {
    pub name: String,
    pub ether: bool,
}
/// Her record in the ledger (the marks aside: see the module doc).
#[derive(Clone, Debug, PartialEq)]
pub struct ShipRecord {
    pub uid: f64,
    pub hull: f64,
    pub variant: f64,
    pub value: f64,
    pub name: String,
    /// Her tier in each of `UPGRADE_LINES`, in order.
    pub upgrades: [f64; 4],
    pub credit: Option<Credit>,
    pub port: Option<ShipPort>,
    pub plaque: bool,
}

fn is_uid(v: f64) -> bool {
    v.is_finite() && v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_991.0 && v > 0.0
}
fn hull_ok(h: f64) -> bool {
    h.is_finite() && h.fract() == 0.0 && h >= 0.0 && h < HULL_NAMES.len() as f64
}
fn variant_ok(hull: f64, v: f64) -> bool {
    let count = if hull_ok(hull) { f64::from(HULL_VARIANT_COUNTS[hull as usize]) } else { 0.0 };
    v.is_finite() && v.fract() == 0.0 && v >= 0.0 && v < count.max(1.0)
}
fn num_of(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
/// `printable(raw)`: printable ASCII, other white space a space, runs closed, trimmed.
fn printable(raw: &str) -> String {
    let mut t = String::new();
    for ch in raw.chars() {
        if (' '..='~').contains(&ch) {
            t.push(ch);
        } else if dfo_js::is_space(ch) {
            t.push(' ');
        }
    }
    t.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The ledger: her records in the order first named, the book of her titles, the numbers crossed through customs.
#[derive(Clone, Debug, Default)]
pub struct Fleet {
    ships: Vec<ShipRecord>,
    book: Vec<f64>,
    crossed: Vec<f64>,
}

impl Fleet {
    /// `fleetShips()`: every record, in the order first named.
    pub fn fleet_ships(&self) -> &[ShipRecord] {
        &self.ships
    }
    /// `fleetShip(uid)`.
    pub fn fleet_ship(&self, uid: f64) -> Option<&ShipRecord> {
        self.ships.iter().find(|r| r.uid == uid)
    }
    /// The book's titles, by number, in order (`fleetBook()`'s deeds' UIDs).
    pub fn book(&self) -> &[f64] {
        &self.book
    }
    /// `fleetCrossed(uid)`.
    pub fn fleet_crossed(&self, uid: f64) -> bool {
        self.crossed.contains(&uid)
    }

    /// `recordFor`: her record, made the first time she is named.
    fn record_for(&mut self, uid: f64, hull: f64, variant: f64, value: f64) -> usize {
        if let Some(i) = self.ships.iter().position(|r| r.uid == uid) {
            return i;
        }
        let price = if hull_ok(hull) { HULL_PRICES[hull as usize] } else { 0.0 };
        self.ships.push(ShipRecord {
            uid,
            hull,
            variant,
            value: if value.is_finite() { value } else { price },
            name: String::new(),
            upgrades: [0.0; 4],
            credit: None,
            port: None,
            plaque: false,
        });
        self.ships.len() - 1
    }

    /// `knowShip(uid, hull, variant, value)`: a boat of the player's standing given her record; her rig as she stands
    /// now. None for a bad number or hull. (Her title's deed is re-minted by the pack's owner.)
    pub fn know_ship(&mut self, uid: f64, hull: f64, variant: f64, value: f64) -> Option<&ShipRecord> {
        if !is_uid(uid) || !hull_ok(hull) {
            return None;
        }
        let ok = variant_ok(hull, variant);
        let i = self.record_for(uid, hull, if ok { variant } else { 0.0 }, value);
        let r = &mut self.ships[i];
        if r.hull == hull && ok && r.variant != variant {
            r.variant = variant;
        }
        Some(r)
    }

    /// `forgetShip(uid)`: her record and her title gone.
    pub fn forget_ship(&mut self, uid: f64) {
        self.ships.retain(|r| r.uid != uid);
        if let Some(i) = self.book.iter().position(|&u| u == uid) {
            self.book.remove(i);
        }
    }

    /// `restoreFleetSaveData(data)`: the ledger read back from a save, as it may be.
    pub fn restore(&mut self, data: &Value) {
        *self = Fleet::default();
        for u in data.get("crossed").and_then(Value::as_array).into_iter().flatten().take(CROSSED_MAX) {
            let u = num_of(Some(u));
            if is_uid(u) && !self.crossed.contains(&u) {
                self.crossed.push(u);
            }
        }
        for s in data.get("ships").and_then(Value::as_array).into_iter().flatten().take(FLEET_MAX) {
            let (uid, hull) = (num_of(s.get("uid")), num_of(s.get("hull")));
            if !truthy(Some(s)) || !is_uid(uid) || !hull_ok(hull) || self.fleet_ship(uid).is_some() {
                continue;
            }
            let v = num_of(s.get("variant"));
            let value = num_of(s.get("value"));
            let value = if value.is_finite() { max(0.0, min(SHIP_VALUE_MAX, value)) } else { f64::NAN };
            let i = self.record_for(uid, hull, if variant_ok(hull, v) { v } else { 0.0 }, value);
            let r = &mut self.ships[i];
            let raw = match s.get("name") {
                None | Some(Value::Null) => String::new(),
                Some(n) => value_to_string(n),
            };
            r.name = dfo_sea::marks::ship_name_verdict(&raw).unwrap_or_default();
            for (j, (id, _)) in UPGRADE_LINES.iter().enumerate() {
                let n = f64::from(to_int32(to_number(s.get("upgrades").and_then(|u| u.get(id)))));
                r.upgrades[j] = n.clamp(0.0, UPGRADE_TIERS);
            }
            let c = s.get("credit").filter(|c| truthy(Some(c)));
            r.credit = c.and_then(|c| {
                let region = int_of(c.get("region")).filter(|&g| g >= 0.0)?;
                let due = num_of(c.get("due"));
                Some(Credit { region, due: if due.is_finite() { due } else { 0.0 } })
            });
            r.port = s.get("port").filter(|p| truthy(Some(p))).and_then(|p| {
                let name = p.get("name")?.as_str()?;
                let name: String = printable(name).chars().take(64).collect();
                Some(ShipPort { name, ether: p.get("ether") == Some(&Value::Bool(true)) })
            });
            r.plaque = s.get("plaque") == Some(&Value::Bool(true)) && !r.name.is_empty();
            if truthy(s.get("title")) {
                self.book.push(uid);
            }
        }
    }
}
