//! The fold and its readers (`src/systems/loot/lootRarity.js` "the fold and its readers"), and the save's repairs: every worn line
//! summed into one mods record, the resistance cap's reading, a piece's lines against what it would replace, a crafted
//! piece's rolled worth, a technique's card view, and the names and bases a load repairs.

use dfo_items::Item;
use serde_json::{json, Map, Value};

use super::affix::{affix_label, band, label_of, valid_affix};
use super::mint::affixes_of;
use super::show::{read_lines, technique_line_of};
use super::{identified, Ladder, ROLLED_TIERS};
use crate::shared::js;

/// The ladder's rolled lines count together to this much resistance an element.
pub const RESIST_CAP: f64 = 45.0;
/// The wearable home of a rolled piece minted on a base no slot takes, by group.
pub const RARITY_HOME: [(&str, i64); 1] = [("Jewellery", 133)];
/// The bases a load's repair moves from, by group.
pub const RARITY_HOMED_FROM: [(&str, &[i64]); 1] = [("Jewellery", &[140])];
const NUMBER_BODY_PARTS: usize = 7;
const WARDROBE_CHANNELS: [&str; 6] = ["warmth", "dry", "coldDegrees", "heatDegrees", "fatigueLess", "fallLess"];

fn str_of<'v>(v: &'v Value, k: &str) -> Option<&'v str> {
    v.get(k).and_then(Value::as_str)
}

fn rolled(item: &Item) -> bool {
    item.str("rarity").is_some_and(|r| ROLLED_TIERS.contains(&r))
}

/// `rolledCounts(rolled, own)`.
fn rolled_counts(rolled: f64, own: f64) -> f64 {
    rolled.min(0f64.max(RESIST_CAP - own))
}

/// `newMods()`: the empty mods record (src/systems/entityMods.js), as JSON.
pub fn new_mods() -> Value {
    let mut m = Map::new();
    m.insert("armorParts".into(), json!(vec![0; NUMBER_BODY_PARTS]));
    for k in ["stats", "statMax", "skills", "resist"] {
        m.insert(k.into(), json!({}));
    }
    m.insert("weightMult".into(), json!(0));
    m.insert("standing".into(), json!([0, 0, 0, 0, 0]));
    for k in WARDROBE_CHANNELS {
        m.insert(k.into(), json!(0));
    }
    m.insert("magicka".into(), json!(0));
    Value::Object(m)
}

fn add(v: &mut Value, x: f64) {
    *v = js::number(v.as_f64().unwrap_or(0.0) + x);
}

impl Ladder<'_> {
    /// `wornItems(entity)` over the worn pieces: those with lines, a Legendary record counted once.
    pub fn worn_with_lines(&self, worn: &[Item]) -> Vec<Item> {
        let with: Vec<Item> = worn.iter().filter(|it| affixes_of(it).is_some_and(|a| !a.is_empty())).cloned().collect();
        super::show::counted_pieces(&with).into_iter().map(|i| with[i].clone()).collect()
    }

    /// `affixFold(entity)`: every worn line summed into a mods record (the entity-mods shape, as JSON). `worn` is the
    /// entity's equip table's pieces. With the ladder off, the empty record.
    pub fn affix_fold(&self, worn: &[Item]) -> Value {
        let mut mods = new_mods();
        if !self.on {
            return mods;
        }
        let mut rolled_resist: Vec<(String, f64)> = Vec::new();
        for it in self.worn_with_lines(worn) {
            let is_rolled = rolled(&it);
            for a in read_lines(&it) {
                if !valid_affix(&a) {
                    continue;
                }
                let v = f64::from(js::to_int32(js::to_number(a.get("value"))));
                let p = a.get("param").map(js::value_to_string).unwrap_or_default();
                let m = mods.as_object_mut().expect("mods is an object");
                match str_of(&a, "id").unwrap_or("") {
                    "armor" => {
                        for part in self.rules.armor_body_parts(&it) {
                            if let Some(slot) = m.get_mut("armorParts").and_then(|x| x.get_mut(part as usize)) {
                                add(slot, v);
                            }
                        }
                    }
                    "weight" => add(m.get_mut("weightMult").expect("weightMult"), v / 100.0),
                    k @ ("stat" | "skill") => {
                        let t = if k == "stat" { "stats" } else { "skills" };
                        let e = m.get_mut(t).and_then(Value::as_object_mut).expect("table");
                        add(e.entry(p).or_insert(json!(0)), v);
                    }
                    "resist" => {
                        if is_rolled {
                            match rolled_resist.iter_mut().find(|(k, _)| *k == p) {
                                Some(e) => e.1 += v,
                                None => rolled_resist.push((p, v)),
                            }
                        } else {
                            let e = m.get_mut("resist").and_then(Value::as_object_mut).expect("resist");
                            add(e.entry(p).or_insert(json!(0)), v);
                        }
                    }
                    "standing" => {
                        if let Some(g) = super::affix::STANDING_GROUPS.iter().position(|x| *x == p) {
                            if let Some(slot) = m.get_mut("standing").and_then(|x| x.get_mut(g)) {
                                add(slot, v);
                            }
                        }
                    }
                    k @ ("warmth" | "dry") => add(m.get_mut(k).expect("channel"), v),
                    _ => {}
                }
            }
        }
        let resist = mods.get_mut("resist").and_then(Value::as_object_mut).expect("resist");
        for (el, v) in rolled_resist {
            let own = resist.get(&el).and_then(Value::as_f64).unwrap_or(0.0);
            resist.insert(el, js::number(own + rolled_counts(v, own)));
        }
        mods
    }

    fn resist_split(pieces: &[Item], element: &str) -> (f64, f64) {
        let (mut r, mut o) = (0.0, 0.0);
        for p in pieces {
            let pts: f64 = read_lines(p)
                .iter()
                .filter(|a| valid_affix(a) && str_of(a, "id") == Some("resist") && str_of(a, "param") == Some(element))
                .map(|a| a.get("value").and_then(Value::as_f64).unwrap_or(0.0))
                .sum();
            if rolled(p) {
                r += pts;
            } else {
                o += pts;
            }
        }
        (r, o)
    }

    /// `rolledResistOf(entity, element)`: `(worn, counts)` - what the wearer's known rolled lines carry of an element,
    /// and what of it counts beside an Aetheric piece's own.
    pub fn rolled_resist_of(&self, worn: &[Item], element: &str) -> (f64, f64) {
        if !self.on {
            return (0.0, 0.0);
        }
        let known: Vec<Item> = self.worn_with_lines(worn).into_iter().filter(identified).collect();
        let (r, o) = Self::resist_split(&known, element);
        (r, rolled_counts(r, o))
    }

    /// `lineComparison(entity, item, replaces)`: a piece's lines, a row a kind, against the known pieces it would
    /// replace; and the lines they carry it does not. `None` off, unknown, or with nothing known to set it against.
    pub fn line_comparison(&self, worn: &[Item], item: &Item, replaces: &[Item]) -> Option<Value> {
        if !self.on || !identified(item) {
            return None;
        }
        let known: Vec<Item> = replaces.iter().filter(|r| !std::ptr::eq(*r, item) && identified(r)).cloned().collect();
        if known.is_empty() {
            return None;
        }
        let key = |a: &Value| {
            format!(
                "{}:{}",
                str_of(a, "id").unwrap_or(""),
                a.get("param").filter(|p| !p.is_null()).map_or(String::new(), js::value_to_string)
            )
        };
        let mine: Vec<Value> = read_lines(item).into_iter().filter(valid_affix).collect();
        let theirs: Vec<Value> = known.iter().flat_map(read_lines).filter(valid_affix).collect();
        let sum_in = |list: &[Value], k: &str| -> f64 {
            list.iter().filter(|a| key(a) == k).map(|a| a.get("value").and_then(Value::as_f64).unwrap_or(0.0)).sum()
        };
        let mut own: Vec<String> = Vec::new();
        for a in &mine {
            let k = key(a);
            if !own.contains(&k) {
                own.push(k);
            }
        }
        let mut carried: Vec<String> = Vec::new();
        for a in &theirs {
            let k = key(a);
            if !carried.contains(&k) {
                carried.push(k);
            }
        }
        let worn_known: Vec<Item> = self.worn_with_lines(worn).into_iter().filter(identified).collect();
        let rows: Vec<Value> = own
            .iter()
            .map(|k| {
                let a = mine.iter().find(|x| key(x) == *k).cloned().unwrap_or(Value::Null);
                let value = sum_in(&mine, k);
                let mut lv = a.clone();
                if let Some(o) = lv.as_object_mut() {
                    o.insert("value".into(), js::number(value));
                }
                let delta = carried.contains(k).then(|| js::number(value - sum_in(&theirs, k)));
                let resist = if str_of(&a, "id") == Some("resist") {
                    let el = str_of(&a, "param").unwrap_or("");
                    let (_, now) = self.rolled_resist_of(worn, el);
                    let (wr, wo) = Self::resist_split(&worn_known, el);
                    let (or, oo) = Self::resist_split(&known, el);
                    let (ir, io) = Self::resist_split(std::slice::from_ref(item), el);
                    let then = 0f64.max(wr - or + ir);
                    json!({ "now": js::number(now), "then": js::number(rolled_counts(then, 0f64.max(wo - oo + io))) })
                } else {
                    Value::Null
                };
                json!({ "text": label_of(&lv), "delta": delta, "resist": resist })
            })
            .collect();
        let lost: Vec<String> = carried
            .iter()
            .filter(|k| !own.contains(k))
            .map(|k| {
                let a = theirs.iter().find(|x| key(x) == *k).cloned().unwrap_or(Value::Null);
                let top = str_of(&a, "id").and_then(|id| band(id, "legendary")).map_or(f64::NAN, |b| b[1]);
                let mut lv = a.clone();
                if let Some(o) = lv.as_object_mut() {
                    o.insert("value".into(), js::number(js::min(sum_in(&theirs, k), top)));
                }
                affix_label(&lv)
            })
            .collect();
        Some(json!({ "rows": rows, "lost": lost }))
    }

    /// `craftedRarityWorth(item)`: the worth a crafted (or imbued) piece's quality rolled onto it; 0 for any other.
    pub fn crafted_rarity_worth(&self, item: &Item) -> f64 {
        let provenance = item.get("provenance").is_some_and(Value::is_string);
        if (!provenance && !item.is_true("imbued")) || !rolled(item) {
            return 0.0;
        }
        let lines = affixes_of(item).cloned().unwrap_or_default();
        let worth = self.affixes_worth(&lines, Some(item))
            + if item.str("rarity") == Some("rare") { self.rare_enchant_worth(item) } else { 0.0 };
        match item.get("imbueWorth").and_then(Value::as_f64) {
            Some(w) if !provenance && w.fract() == 0.0 && w.is_finite() => worth.min(w.max(0.0)),
            _ => worth,
        }
    }

    /// `powerIdsOf(it)`: a Legendary's record, a Rare's imprint, a Gilded's record (each or none).
    pub fn power_ids_of(item: &Item) -> [Option<Value>; 3] {
        let at = |tier: &str, k: &str| {
            (item.str("rarity") == Some(tier)).then(|| item.get(k).cloned().unwrap_or(Value::Null))
        };
        [at("legendary", "legendary"), at("rare", "imprint"), at("gilded", "gilded")]
    }

    /// `techniqueCardView(item)`: a known piece's technique as its card block reads it, or `None`.
    pub fn technique_card_view(&self, item: &Item) -> Option<Value> {
        if !self.on || super::rarity_of(item) == "common" || !identified(item) {
            return None;
        }
        let line = technique_line_of(item)?.clone();
        let id = str_of(&line, "param")?;
        let value = line.get("value").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let parts = dfo_combat::technique::roster::technique_parts(id, value)?;
        let t = dfo_combat::technique::roster::technique_by_id(id)?;
        let at = affixes_of(item)?.iter().position(|a| *a == line)?;
        let band = self.affix_band(item, at).map(|[lo, hi]| json!([js::number(lo), js::number(hi)]));
        Some(json!({
            "id": id, "name": t.name, "value": line.get("value"), "band": band, "base": js::number(t.base),
            "what": parts.what, "mult": js::number(parts.mult), "fatigue": js::number(parts.fatigue),
            "cooldown": js::number(parts.cooldown), "aims": parts.aims,
        }))
    }

    /// `repairCraftedNames(items)`: a crafted Magic or Rare piece whose name is an old ladder build takes the ladder's
    /// name now. Answers how many were renamed.
    pub fn repair_crafted_names(&self, items: &mut [Item]) -> usize {
        let mut n = 0;
        for it in items.iter_mut() {
            let r = it.str("rarity").map(String::from);
            let Some(r) = r.filter(|r| r == "magic" || r == "rare") else { continue };
            if affixes_of(it).is_none()
                || self.hooks.recipe.as_ref().and_then(|f| it.get("recipe").and_then(f)).is_none()
            {
                continue;
            }
            let name = self.lines_name(it, &r, &it.clone());
            if name.as_deref() == it.str("name") {
                continue;
            }
            match name {
                Some(nm) => it.set("name", Value::from(nm)),
                None => {
                    it.0.shift_remove("name");
                }
            }
            n += 1;
        }
        n
    }

    /// `repairRarityNames(items)`: a Magic or Rare piece whose name is the bare-template build takes its maker's word.
    pub fn repair_rarity_names(&self, items: &mut [Item]) -> usize {
        let mut n = 0;
        for it in items.iter_mut() {
            let r = it.str("rarity").map(String::from);
            let Some(r) = r.filter(|r| r == "magic" || r == "rare") else { continue };
            let Some(affixes) = affixes_of(it).cloned() else { continue };
            let word = super::mint::rri_variant_word(self, it);
            let template = it
                .get("templateIndex")
                .and_then(Value::as_f64)
                .and_then(|t| self.rules.book.by_index(t))
                .and_then(|t| t.name.clone());
            let Some(template) = template else { continue };
            if word.is_empty() || it.str("name") != Some(self.name_around(&template, &r, &affixes).as_str()) {
                continue;
            }
            it.set("name", Value::from(self.name_around(&format!("{word}{template}"), &r, &affixes)));
            n += 1;
        }
        n
    }

    /// `repairRarityBases(items)`: a rolled piece on a base no slot takes moves to its group's home.
    pub fn repair_rarity_bases(&self, items: &mut [Item]) -> usize {
        let mut n = 0;
        for it in items.iter_mut() {
            if !rolled(it) {
                continue;
            }
            let Some(home) = RARITY_HOME.iter().find(|(g, _)| it.group() == Some(*g)).map(|(_, h)| *h) else {
                continue;
            };
            if self.rules.wearable(it, false) {
                continue;
            }
            let from = it.clone();
            it.set("templateIndex", json!(home));
            if it.str("rarity") != Some("legendary") {
                if let Some(affixes) = affixes_of(it).cloned() {
                    let r = it.str("rarity").unwrap_or("").to_string();
                    if it.str("name") == Some(self.rarity_name(&from, &r, &affixes).as_str()) {
                        let nm = self.rarity_name(it, &r, &affixes);
                        it.set("name", Value::from(nm));
                    }
                }
            }
            if let Some(v) = it.get("value").and_then(Value::as_f64).filter(|v| v.is_finite()) {
                let nv = v + self.rules.item_base_value(it) - self.rules.item_base_value(&from);
                it.set("value", js::number(nv));
            }
            n += 1;
        }
        n
    }
}

/// `rehomedPrint(was, now)`: whether a ledger print (`template:material`) moved as a load's repair moves it.
pub fn rehomed_print(was: &str, now: &str) -> bool {
    let split = |s: &str| {
        let mut p = s.split(':');
        (p.next().unwrap_or("").to_string(), p.next().map(String::from))
    };
    let ((wt, wm), (nt, nm)) = (split(was), split(now));
    let num = |s: &str| js::string_to_number(s);
    wm == nm
        && RARITY_HOMED_FROM.iter().any(|(g, from)| {
            RARITY_HOME.iter().any(|(hg, h)| hg == g && num(&nt) == *h as f64)
                && from.iter().any(|f| num(&wt) == *f as f64)
        })
}
