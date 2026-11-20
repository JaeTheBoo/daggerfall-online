//! The loot ladder's validators (`src/systems/loot/lootRarity.js`) the item law and the wire read: an affix line, the
//! params a kind may name on a piece, a weapon's technique family, a tier read off a piece, an imprint, a curse, a
//! socket's gems, the Legendary records a piece may be, and the gold its lines add. No roll: the client never mints.

use serde_json::Value;

use crate::equip::{weapon_hands, Hands};
use crate::item::Item;
use crate::js;
use crate::lawdata::{LawData, Legendary};
use crate::rri::{ClassKind, CLASSES};
use crate::weapons::{
    weapon_skill_used, SKILL_ARCHERY, SKILL_AXE, SKILL_BLUNT, SKILL_HAND_TO_HAND, SKILL_LONG_BLADE,
    SKILL_SHORT_BLADE, THUNDERLOCK_TEMPLATE,
};
use crate::ItemRules;

/// `v?.k`: a named field of an object, `None` for anything else.
pub fn field<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v?.as_object()?.get(k)
}

/// `(v ?? null)`: absent read as `null`.
pub fn or_null(v: Option<&Value>) -> &Value {
    static NULL: Value = Value::Null;
    match v {
        None => &NULL,
        Some(x) => x,
    }
}

/// `Array.isArray(v) ? v : []`.
pub fn list(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

/// `list.includes(v)` (SameValueZero over JSON values: no NaN on the wire).
pub fn includes(list: &[Value], v: Option<&Value>) -> bool {
    list.iter().any(|x| js::strict_eq(Some(x), v))
}

/// `Number.isInteger(v)`.
pub fn is_int(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64)
        .is_some_and(|x| x.is_finite() && x.fract() == 0.0)
}

/// `isGarment(item)`: either cut of clothing.
pub fn is_garment(item: &Item) -> bool {
    let d = LawData::get();
    item.group()
        .is_some_and(|g| d.clothing_groups.iter().any(|c| c == g))
}

/// `validAffix(a)`: a kind's own row, its param one the kind names (or none for a kind with none), a whole value from 1
/// to the Legendary band's top.
pub fn valid_affix(a: Option<&Value>) -> bool {
    let d = LawData::get();
    let Some(Value::Object(_)) = a else {
        // an array is an object too, but names no kind
        return false;
    };
    let Some(k) = d.kind(field(a, "id")) else {
        return false;
    };
    let ok = match &k.params {
        Some(p) => includes(p, field(a, "param")),
        None => field(a, "param").is_none(),
    };
    let max = d
        .band(field(a, "id"), "legendary")
        .map_or(f64::NAN, |b| b[1]);
    ok && is_int(field(a, "value"))
        && js::ge(field(a, "value"), Some(&Value::from(1)))
        && field(a, "value")
            .and_then(Value::as_f64)
            .is_some_and(|v| v <= max)
}

/// The technique families of the weapons' skills (techniqueRoster.js FAMILY_OF_SKILL).
fn family_of_skill(skill: i64) -> Option<&'static str> {
    Some(match skill {
        SKILL_ARCHERY => "archery",
        SKILL_LONG_BLADE => "longBlade",
        SKILL_SHORT_BLADE => "shortBlade",
        SKILL_AXE => "axe",
        SKILL_BLUNT => "blunt",
        SKILL_HAND_TO_HAND => "handToHand",
        _ => return None,
    })
}

impl ItemRules {
    /// `techniqueFamily(item)`: a weapon by its skill (a Roleplay & Realism class by its class's skill, its switch on or
    /// off), a gun the Thunderlock's, the Gauntlets the bare hand's.
    pub fn technique_family(&self, item: &Item) -> Option<&'static str> {
        let d = LawData::get();
        let ti = item.get("templateIndex");
        if item.in_group("Armor") {
            return (ti.and_then(Value::as_f64) == Some(d.gauntlets)).then_some("handToHand");
        }
        if !item.in_group("Weapons") || !is_int(ti) {
            return None;
        }
        let t = item.template_index();
        if t.is_some_and(|t| d.guns.contains(&t)) {
            return Some("thunderlock");
        }
        let class_skill = CLASSES
            .iter()
            .find(|c| Some(c.index as f64) == t)
            .and_then(|c| match c.kind {
                ClassKind::Weapon { skill, .. } => Some(skill),
                _ => None,
            });
        weapon_skill_used(t, &self.rri)
            .or(class_skill)
            .and_then(family_of_skill)
    }

    /// `techniquesFor(item)`: the techniques of the piece's family, in the roster's order.
    pub fn techniques_for(&self, item: &Item) -> Vec<Value> {
        let d = LawData::get();
        let Some(fam) = self.technique_family(item) else {
            return Vec::new();
        };
        let ids = d
            .affix_kinds
            .get("technique")
            .and_then(|k| k.params.clone())
            .unwrap_or_default();
        ids.into_iter()
            .filter(|id| {
                id.as_str()
                    .and_then(|id| d.techniques.get(id))
                    .is_some_and(|f| f.iter().any(|x| x == fam))
            })
            .collect()
    }

    /// `kindParams(id, item)`: the params a kind may name on this piece - a technique the piece's family's, a garment's
    /// attribute Personality alone - or `None` for a kind with none.
    pub fn kind_params(&self, id: Option<&Value>, item: &Item) -> Option<Vec<Value>> {
        let d = LawData::get();
        let k = d.kind(id)?;
        let params = k.params.as_ref()?;
        let key = id.and_then(Value::as_str);
        if key == Some("technique") {
            return Some(self.techniques_for(item));
        }
        if key == Some("stat") && is_garment(item) {
            return Some(d.garment_stats.clone());
        }
        Some(params.clone())
    }

    /// `powerFits(item, power)`: a shot's power on a weapon that shoots, a quake's on one that does not, a hood's on a
    /// garment with a hood, any other on any piece.
    fn power_fits(&self, item: &Item, kind: &str) -> bool {
        let d = LawData::get();
        let shoots = item.in_group("Weapons")
            && weapon_skill_used(item.template_index(), &self.rri) == Some(SKILL_ARCHERY);
        match kind {
            "chain" | "hammerfall" | "broadside" => shoots,
            "quake" => item.in_group("Weapons") && !shoots,
            "hood" => item.template_index().is_some_and(|t| d.hoods.contains(&t)),
            _ => true,
        }
    }

    /// `validImprint(item)`: none, or on a Rare a Legendary record of the piece's group with a power the piece can use.
    pub fn valid_imprint(&self, item: &Item) -> bool {
        let Some(imprint) = item.get("imprint") else {
            return true;
        };
        if item.str("rarity") != Some("rare") || !imprint.is_string() {
            return false;
        }
        let d = LawData::get();
        let Some(rec) = d.legendary(Some(imprint)) else {
            return false;
        };
        record_fits_group(rec, item)
            && rec
                .power
                .as_deref()
                .is_some_and(|k| self.power_fits(item, k))
    }

    /// `socketMax(item)`: a weapon's by its size (a short blade one, a two-hander or the Thunderlock three, else two),
    /// one for armour or a jewel, none for ammunition or anything else.
    pub fn socket_max(&self, item: &Item) -> f64 {
        let d = LawData::get();
        if !item
            .group()
            .is_some_and(|g| d.socket_groups.iter().any(|s| s == g))
        {
            return 0.0;
        }
        if !item.in_group("Weapons") {
            return 1.0;
        }
        if self.is_ammunition(item) {
            return 0.0;
        }
        let t = item.template_index();
        if weapon_skill_used(t, &self.rri) == Some(SKILL_SHORT_BLADE) {
            return d.weapon_sockets.short;
        }
        let both = t
            .and_then(js::index_of)
            .and_then(weapon_hands)
            .is_some_and(|h| h == Hands::Both);
        if both || t == Some(THUNDERLOCK_TEMPLATE as f64) {
            d.weapon_sockets.two
        } else {
            d.weapon_sockets.one
        }
    }

    /// `socketCap(item)`: a Rare's or Legendary's every socket, a Magic weapon's one, nothing else's.
    pub fn socket_cap(&self, item: &Item) -> f64 {
        let max = self.socket_max(item);
        match item.str("rarity") {
            Some("rare" | "legendary") => max,
            Some("magic") if item.in_group("Weapons") => max.min(1.0),
            _ => 0.0,
        }
    }

    /// `validSocket(item)`: no socket and no gem's line; or the list (never both fields), within the piece's cap, each
    /// empty or a gem, each gem's line among the lines in order and its value its grade's.
    pub fn valid_socket(&self, item: &Item) -> bool {
        let d = LawData::get();
        let gems: Vec<&Value> = list(item.get("affixes"))
            .iter()
            .filter(|a| is_gem_line(a))
            .collect();
        let (socket, sockets) = (item.get("socket"), item.get("sockets"));
        let set = |v: Option<&Value>| !matches!(v, None | Some(Value::Null));
        if !set(socket) && !set(sockets) {
            return gems.is_empty();
        }
        if set(socket) && set(sockets) {
            return false;
        }
        let one;
        let list: &[Value] = if set(sockets) {
            match sockets {
                Some(Value::Array(a)) => a,
                _ => return false,
            }
        } else {
            one = [socket.cloned().unwrap_or(Value::Null)];
            &one
        };
        if list.is_empty() {
            return gems.is_empty();
        }
        let valid = |v: &Value| {
            v.as_str()
                .is_some_and(|s| d.socket_values.iter().any(|x| x == s))
        };
        if list.len() as f64 > self.socket_cap(item) || !list.iter().all(valid) {
            return false;
        }
        let set_gems: Vec<&str> = list
            .iter()
            .filter_map(Value::as_str)
            .filter(|s| is_gem_id(s))
            .collect();
        if gems.len() != set_gems.len() {
            return false;
        }
        set_gems.iter().zip(gems).all(|(g, a)| {
            let Some(want) = gem_line(item, g) else {
                return false;
            };
            let a = Some(a);
            field(a, "gem").and_then(Value::as_str) == Some(*g)
                && js::strict_eq(field(a, "id"), field(Some(want), "id"))
                && js::strict_eq(field(a, "param"), field(Some(want), "param"))
                && js::strict_eq(field(a, "value"), field(Some(want), "value"))
        })
    }

    /// `legendariesFor(item)`: the records of the piece's group (the wardrobe's on either cut) that take its template;
    /// those that claim it outright shadow the rest.
    pub fn legendaries_for(&self, item: &Item) -> Vec<&'static Legendary> {
        let d = LawData::get();
        let pool: Vec<&Legendary> = d
            .legendaries
            .iter()
            .filter(|l| {
                record_fits_group(l, item)
                    && l.templates
                        .as_ref()
                        .is_none_or(|t| item.template_index().is_some_and(|i| t.contains(&i)))
            })
            .collect();
        let claimed: Vec<&Legendary> = pool.iter().copied().filter(|l| l.exclusive).collect();
        if claimed.is_empty() {
            pool
        } else {
            claimed
        }
    }
}

/// `recordFitsGroup(rec, item)`: the record's group, or the wardrobe's on a garment of either cut.
fn record_fits_group(rec: &Legendary, item: &Item) -> bool {
    item.group() == Some(rec.group.as_str()) || (rec.group == "Clothing" && is_garment(item))
}

/// `a?.gem != null`: a line a socket's gem gives.
pub fn is_gem_line(a: &Value) -> bool {
    !matches!(field(Some(a), "gem"), None | Some(Value::Null))
}

/// `isGemId(id)`.
fn is_gem_id(s: &str) -> bool {
    s != "empty" && LawData::get().socket_values.iter().any(|x| x == s)
}

/// `gemLine(item, gem)`: the gem's line on this piece (a weapon's, or anything else's), without its `gem` mark.
fn gem_line<'a>(item: &Item, gem: &str) -> Option<&'a Value> {
    let lines = LawData::get().gem_lines.get(gem)?;
    Some(if item.in_group("Weapons") {
        &lines.weapon
    } else {
        &lines.other
    })
}

/// `isCursed(item)`: a curse not yet lifted (any object, an array too).
pub fn is_cursed(item: &Item) -> bool {
    matches!(item.get("cursed"), Some(Value::Object(_) | Value::Array(_)))
}

/// `isDamned(item)`: a curse whose drawback is the damned row.
fn is_damned(item: &Item) -> bool {
    let d = LawData::get();
    let c = item.get("cursed");
    is_cursed(item)
        && field(c, "type").and_then(Value::as_f64) == Some(d.damned.kind)
        && field(c, "param").and_then(Value::as_f64) == Some(d.damned.param)
}

/// `validCurse(item)`: none, or on a Rare or Legendary that is no Exalted a drawback its group takes, carried among its
/// enchantments (a damned one on a Legendary weapon alone).
pub fn valid_curse(item: &Item) -> bool {
    let d = LawData::get();
    let c = item.get("cursed");
    if matches!(c, None | Some(Value::Null)) {
        return true;
    }
    let tier = item.str("rarity");
    if !is_cursed(item) || !matches!(tier, Some("rare" | "legendary")) || item.is_true("exalted") {
        return false;
    }
    let carried = list(item.get("enchantments")).iter().any(|e| {
        js::strict_eq(field(Some(e), "type"), field(c, "type"))
            && js::strict_eq(field(Some(e), "param"), field(c, "param"))
    });
    if is_damned(item) {
        return tier == Some("legendary") && item.in_group("Weapons") && carried;
    }
    let ty = field(c, "type").and_then(Value::as_f64);
    let Some(row) = d.curse_drawbacks.iter().find(|r| Some(r.kind) == ty) else {
        return false;
    };
    if row
        .groups
        .as_ref()
        .is_some_and(|g| !item.group().is_some_and(|ig| g.iter().any(|x| x == ig)))
    {
        return false;
    }
    let metal = item.in_group("Weapons") || item.in_group("Armor");
    let params = match &row.metal {
        Some(m) if metal => m,
        _ => &row.params,
    };
    let p = field(c, "param").and_then(Value::as_f64);
    p.is_some_and(|p| params.contains(&p)) && carried
}

/// `rarityOf(item)`: an artifact the ceiling, the piece's own tier, Magic for DFU's magic or any enchanted piece,
/// else Common.
pub fn rarity_of(item: &Item) -> String {
    let d = LawData::get();
    if item.truthy("artifact") {
        return "artifact".into();
    }
    if let Some(r) = item.str("rarity") {
        if r != "artifact" && d.rarities.iter().any(|x| x == r) {
            return r.into();
        }
    }
    let length = |k: &str| match item.get(k) {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    if item.truthy("magic") || length("enchantments") || length("customEnchantments") {
        "magic".into()
    } else {
        "common".into()
    }
}

/// `affixesWorth(lines, item)`: each line's worth a point (its value as an int32), rounded; a garment's at half.
pub fn affixes_worth(lines: &[&Value], item: &Item) -> f64 {
    let d = LawData::get();
    let sum: f64 = lines
        .iter()
        .map(|a| {
            let w = field(Some(a), "id")
                .and_then(|id| d.affix_worth.get(&crate::lawdata::prop_key(id)))
                .copied()
                .unwrap_or(0.0);
            w * js::to_int32(js::to_number(field(Some(a), "value"))) as f64
        })
        .sum();
    js::round(
        sum * if is_garment(item) {
            d.garment_worth_share
        } else {
            1.0
        },
    )
}
