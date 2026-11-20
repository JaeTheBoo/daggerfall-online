//! The card's words (`src/systems/loot/lootRarity.js` "the display" and the readers beside it): a piece's tier label, its lines with
//! their bands, its curse, sockets, gems, power and imprint, its name colour; the lines as the readers read them under
//! the gems' cap; the best tier of a list.

use dfo_items::lawdata::LawData;
use dfo_items::Item;
use serde_json::Value;

use super::affix::{affix_label, band, is_technique, label_of, valid_affix};
use super::mint::{affixes_of, empty_sockets, is_cursed, is_damned};
use super::{identified, rarity, rarity_of, Ladder};
use crate::gems::gem_name;
use crate::shared::js;

pub const SURVIVAL_OFF_NOTE: &str = " (survival off)";
pub const CURSED_WORD: &str = "Cursed ";
pub const DAMNED_WORD: &str = "Damned ";

fn str_of<'v>(v: &'v Value, k: &str) -> Option<&'v str> {
    v.get(k).and_then(Value::as_str)
}

fn is_gem_line(a: &Value) -> bool {
    a.get("gem").is_some_and(|g| !g.is_null())
}

/// `gemPieceCap(id)`: the most a kind's gem lines read on one piece - its Rare band's top.
pub fn gem_piece_cap(id: &str) -> f64 {
    band(id, "rare").map_or(0.0, |b| b[1])
}

/// `readLines(item)`: the piece's lines, each gem's line holding what is left of its kind's cap.
pub fn read_lines(item: &Item) -> Vec<Value> {
    let list = affixes_of(item).cloned().unwrap_or_default();
    if !list.iter().any(is_gem_line) {
        return list;
    }
    let mut used: Vec<(String, f64)> = Vec::new();
    list.into_iter()
        .map(|a| {
            if !is_gem_line(&a) || !valid_affix(&a) {
                return a;
            }
            let id = str_of(&a, "id").unwrap_or("");
            let key =
                format!("{id}:{}", a.get("param").filter(|p| !p.is_null()).map_or(String::new(), js::value_to_string));
            let had = used.iter().find(|(k, _)| *k == key).map_or(0.0, |(_, v)| *v);
            let av = a.get("value").and_then(Value::as_f64).unwrap_or(f64::NAN);
            let value = js::min(av, js::max(0.0, gem_piece_cap(id) - had));
            match used.iter_mut().find(|(k, _)| *k == key) {
                Some(e) => e.1 = had + value,
                None => used.push((key, had + value)),
            }
            if value == av {
                a
            } else {
                let mut b = a.clone();
                if let Some(o) = b.as_object_mut() {
                    o.insert("value".into(), js::number(value));
                }
                b
            }
        })
        .collect()
}

/// `gemCapLine(item)`: "Gems: +6 Fire damage at most" when the cap holds a gem's line, else `None`.
pub fn gem_cap_line(item: &Item) -> Option<String> {
    let read = read_lines(item);
    let list = affixes_of(item)?;
    let held = list.iter().enumerate().find(|(i, a)| is_gem_line(a) && read.get(*i) != Some(a)).map(|(_, a)| a)?;
    let id = str_of(held, "id").unwrap_or("");
    let mut o = serde_json::Map::new();
    o.insert("id".into(), Value::from(id));
    if let Some(p) = held.get("param").filter(|p| !p.is_null()) {
        o.insert("param".into(), p.clone());
    }
    o.insert("value".into(), js::number(gem_piece_cap(id)));
    Some(format!("Gems: {} at most", affix_label(&Value::Object(o))))
}

/// `socketLine(item)`: "Socket: empty", "Sockets: 2 empty", or `None`.
pub fn socket_line(item: &Item) -> Option<String> {
    match empty_sockets(item) {
        0 => None,
        1 => Some("Socket: empty".into()),
        n => Some(format!("Sockets: {n} empty")),
    }
}

/// `techniqueLineOf(item)`: the piece's first valid technique line.
pub fn technique_line_of(item: &Item) -> Option<&Value> {
    affixes_of(item)?.iter().find(|a| str_of(a, "id").is_some_and(is_technique) && valid_affix(a))
}

/// `techniqueDetail(a)`: what a press of a technique line does, '' for any other line.
pub fn technique_detail(a: &Value) -> String {
    if !(str_of(a, "id").is_some_and(is_technique) && valid_affix(a)) {
        return String::new();
    }
    let v = a.get("value").and_then(Value::as_f64).unwrap_or(f64::NAN);
    dfo_combat::technique::roster::technique_brief(str_of(a, "param").unwrap_or(""), v)
}

/// `bestRarity(items)`: the best tier of a list, `None` for an empty one.
pub fn best_rarity(items: &[Item]) -> Option<String> {
    let mut best: Option<String> = None;
    for it in items {
        let r = rarity_of(it);
        let better = match &best {
            None => true,
            Some(b) => rarity(&r).map_or(0, |x| x.rank) > rarity(b).map_or(0, |x| x.rank),
        };
        if better {
            best = Some(r);
        }
    }
    best
}

/// `countedPieces(pieces)`: a Legendary record counts once - the first the list holds. Answers the kept indices.
pub fn counted_pieces(pieces: &[Item]) -> Vec<usize> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for (i, it) in pieces.iter().enumerate() {
        let id = if it.str("rarity") == Some("legendary") { it.str("legendary") } else { None };
        match id {
            None => out.push(i),
            Some(id) if !seen.contains(&id) => {
                seen.push(id);
                out.push(i);
            }
            _ => {}
        }
    }
    out
}

/// `validCurse(item)`: a curse only as the pass makes one.
pub fn valid_curse(item: &Item) -> bool {
    dfo_items::rarity::valid_curse(item)
}

impl Ladder<'_> {
    /// `asleepNote(a)`: a wardrobe line whose reader (survival) is off says so.
    pub fn asleep_note(&self, a: &Value) -> &'static str {
        if str_of(a, "id").is_some_and(super::affix::is_survival) && !self.survival {
            SURVIVAL_OFF_NOTE
        } else {
            ""
        }
    }

    /// `powerLine(p)`: a power's name and brief.
    pub fn power_line(&self, p: Option<&Value>) -> String {
        let Some(p) = p else { return String::new() };
        let (name, brief) = (str_of(p, "name").unwrap_or(""), str_of(p, "brief").unwrap_or(""));
        if name.is_empty() || brief.is_empty() {
            return String::new();
        }
        let off = js::truthy(p.get("survival")) && !self.survival;
        format!("{name}: {brief}{}", if off { SURVIVAL_OFF_NOTE } else { "" })
    }

    /// `imprintLine(item)`: a Rare's imprinted power, or ''.
    pub fn imprint_line(&self, item: &Item) -> String {
        if item.str("rarity") != Some("rare") {
            return String::new();
        }
        let Some(id) = item.str("imprint") else { return String::new() };
        let (Some(rec), Some(p)) = (self.legendary_by_id(id), self.power_of(id)) else { return String::new() };
        let Some(name) = str_of(&p, "name").filter(|n| !n.is_empty()) else { return String::new() };
        let brief = str_of(&p, "brief").filter(|b| !b.is_empty()).map_or(String::new(), |b| format!(" - {b}"));
        format!("Imprint: {name} (of {}){brief}", rec.name)
    }

    /// `powerFits(item, power)`: whether a power can work on a piece.
    pub fn power_fits(&self, item: &Item, power: Option<&Value>) -> bool {
        let Some(p) = power else { return false };
        let ti = item.get("templateIndex").and_then(Value::as_f64);
        let shoots = item.in_group("Weapons")
            && dfo_items::weapons::weapon_skill_used(ti, &self.rules.rri) == Some(dfo_items::weapons::SKILL_ARCHERY);
        match str_of(p, "kind") {
            Some("chain" | "hammerfall" | "broadside") => shoots,
            Some("quake") => item.in_group("Weapons") && !shoots,
            Some("hood") => dfo_travel::felt::hood_capable(item),
            _ => true,
        }
    }

    /// `isPerfect(item)`: a Rare whose every rolled line stands at its band's top (a gem's line aside).
    pub fn is_perfect(&self, item: &Item) -> bool {
        if item.str("rarity") != Some("rare") {
            return false;
        }
        let Some(list) = affixes_of(item).filter(|l| !l.is_empty()) else { return false };
        if list.iter().any(is_gem_line) {
            let mut x = item.clone();
            x.set("affixes", Value::Array(list.iter().filter(|a| !is_gem_line(a)).cloned().collect()));
            return self.is_perfect(&x);
        }
        list.iter().enumerate().all(|(i, a)| {
            self.affix_band(item, i).is_some_and(|b| a.get("value").and_then(Value::as_f64) == Some(b[1]))
        })
    }

    /// `tierLabel(item)`: "Exalted Legendary", "Cursed Perfect Rare", else the tier's label.
    pub fn tier_label(&self, item: &Item) -> String {
        let tier = rarity_of(item);
        if tier == "legendary" && item.is_true("exalted") {
            return "Exalted Legendary".into();
        }
        let cursed = if is_cursed(item) && identified(item) {
            if is_damned(item) {
                DAMNED_WORD
            } else {
                CURSED_WORD
            }
        } else {
            ""
        };
        if tier == "rare" && self.is_perfect(item) && identified(item) {
            return format!("{cursed}Perfect Rare");
        }
        format!("{cursed}{}", rarity(&tier).map_or("", |r| r.label))
    }

    /// `affixLine(item, i)`: a line's label, with its band when a roll made it, or its gem's name.
    pub fn affix_line(&self, item: &Item, i: usize) -> String {
        let Some(a) = affixes_of(item).and_then(|l| l.get(i)) else { return String::new() };
        let label = affix_label(a);
        if label.is_empty() {
            return label;
        }
        if is_gem_line(a) {
            let gem = a.get("gem").and_then(Value::as_str).and_then(gem_name).unwrap_or_else(|| "Gem".into());
            return format!("{gem}: {label}");
        }
        match self.affix_band(item, i) {
            Some([lo, hi]) => format!("{label} [{}-{}]", js::number_to_string(lo), js::number_to_string(hi)),
            None => label,
        }
    }

    fn enchantment_text(&self, e: &Value) -> Option<String> {
        let law = LawData::get();
        let key = law.type_key(e.get("type")).map(String::from);
        let names = self.hooks.enchantment_names.as_ref();
        let (name, param) = match (&key, names) {
            (Some(k), Some(f)) => f(k, e.get("param").unwrap_or(&Value::Null)),
            (Some(k), None) => (default_enchantment_name(k), String::new()),
            (None, Some(f)) => (f("", &Value::Null).0, String::new()),
            (None, None) => (String::new(), String::new()),
        };
        Some(if !param.is_empty() && param != "None" { format!("{name}: {param}") } else { name })
    }

    /// `curseLine(item)`: "Bad Rep With: Commoners", or '' for no curse.
    pub fn curse_line(&self, item: &Item) -> String {
        if !is_cursed(item) {
            return String::new();
        }
        let c = item.get("cursed").cloned().unwrap_or(Value::Null);
        if LawData::get().type_key(c.get("type")).is_none() {
            return String::new();
        }
        self.enchantment_text(&c).unwrap_or_default()
    }

    /// `rarityLines(item, opts)`: the tier line, each line (with what a technique's press does), the enchantments, the
    /// sockets, the gems' cap, the power, the imprint, the sigil's and the set's lines, the lore. Empty with the ladder
    /// off or for a Common piece; the tier and "Unidentified" (and the sigil's) while unknown.
    pub fn rarity_lines(&self, item: &Item, opts: LinesOpts) -> Vec<String> {
        if !self.on {
            return Vec::new();
        }
        let tier = rarity_of(item);
        if tier == "common" {
            return Vec::new();
        }
        let sigil = |out: &mut Vec<String>| {
            if opts.sigil {
                if let Some(f) = &self.hooks.sigil_lines {
                    out.extend(f(item));
                }
            }
            if opts.set {
                if let Some(f) = &self.hooks.set_lines {
                    out.extend(f(item));
                }
            }
        };
        let mut out = vec![self.tier_label(item)];
        if !identified(item) {
            out.push("Unidentified".into());
            sigil(&mut out);
            return out;
        }
        let blocked = if opts.technique { None } else { technique_line_of(item).cloned() };
        if let Some(list) = affixes_of(item) {
            for (i, a) in list.iter().enumerate() {
                if blocked.as_ref().is_some_and(|b| b == a) {
                    continue;
                }
                out.push(self.affix_line(item, i) + self.asleep_note(a));
                let d = technique_detail(a);
                if !d.is_empty() {
                    out.push(d);
                }
            }
        }
        if item.truthy("rarity") {
            if let Some(list) = item.get("enchantments").and_then(Value::as_array) {
                let none = LawData::get().t("None");
                for e in list {
                    if e.is_null() || e.get("type").and_then(Value::as_f64) == Some(none) {
                        continue;
                    }
                    out.extend(self.enchantment_text(e));
                }
            }
        }
        out.extend(socket_line(item));
        out.extend(gem_cap_line(item));
        let p = if let Some(l) = item.str("legendary").filter(|s| !s.is_empty()) {
            self.power_of(l)
        } else if let Some(g) = item.str("gilded").filter(|s| !s.is_empty()) {
            self.power_of(g)
        } else {
            None
        };
        if p.is_some() {
            out.push(self.power_line(p.as_ref()));
        }
        let im = self.imprint_line(item);
        if !im.is_empty() {
            out.push(im);
        }
        sigil(&mut out);
        if opts.lore {
            let words = if item.truthy("legendary") {
                item.str("legendary").and_then(|l| self.legendary_by_id(l)).and_then(|r| r.lore.clone())
            } else if item.truthy("aetheric") {
                self.hooks.aetheric_lore.as_ref().and_then(|f| f(item))
            } else if item.truthy("gilded") {
                self.hooks.gilded_lore.as_ref().and_then(|f| f(item))
            } else {
                None
            };
            out.extend(words.filter(|w| !w.is_empty()));
        }
        out
    }

    /// `rarityColour(item)`: the name's colour, `None` for Common or the ladder off.
    pub fn rarity_colour(&self, item: &Item) -> Option<&'static str> {
        let tier = rarity_of(item);
        (self.on && tier != "common").then(|| rarity(&tier).map(|r| r.colour)).flatten()
    }

    /// `rarityTint(item)`: the native scroller's cell tint.
    pub fn rarity_tint(&self, item: &Item) -> Option<[f64; 4]> {
        if !self.on {
            return None;
        }
        rarity(&rarity_of(item)).and_then(|r| r.tint)
    }

    /// `rarityAttr(item)`: the enhanced skin's row attribute.
    pub fn rarity_attr(&self, item: &Item) -> Option<String> {
        let tier = rarity_of(item);
        (self.on && tier != "common").then_some(tier)
    }

    /// `affixWeaponDamage(weapon, damage)`: the weapon's damage lines over its rolled damage, truncated.
    pub fn affix_weapon_damage(&self, weapon: &Item, damage: f64) -> f64 {
        if !self.on || affixes_of(weapon).is_none() {
            return damage;
        }
        let pct: f64 = read_lines(weapon)
            .iter()
            .filter(|a| str_of(a, "id") == Some("damage"))
            .map(|a| f64::from(js::to_int32(js::to_number(a.get("value")))))
            .sum();
        if pct != 0.0 {
            (damage * (1.0 + pct / 100.0)).trunc()
        } else {
            damage
        }
    }
}

/// `enchantmentName(key)` with no text pack: a space before each interior capital.
pub fn default_enchantment_name(key: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in key.chars() {
        if c.is_ascii_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_ascii_lowercase();
        out.push(c);
    }
    out
}

/// `rarityLines`' options: leave out the sigil's, the set's, the lore's or the technique's lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinesOpts {
    pub sigil: bool,
    pub set: bool,
    pub lore: bool,
    pub technique: bool,
}

impl Default for LinesOpts {
    fn default() -> Self {
        LinesOpts { sigil: true, set: true, lore: true, technique: true }
    }
}

/// `label_of` for a line already known valid.
pub fn label(a: &Value) -> String {
    label_of(a)
}
