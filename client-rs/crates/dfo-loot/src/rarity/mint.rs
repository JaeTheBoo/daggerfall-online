//! The mint (`src/systems/loot/lootRarity.js` "the mint" to "the fold"): a piece's name, a tier applied, the host door and its passes
//! (the wardrobe, the last pass's procs and Exalted, curses and the damning, sockets, techniques), gems set and unset,
//! the Reforge's and the hone's lines, the corpse door, and the won weapons' sigils. Every function changes the items in
//! place, as the JS does, and draws exactly the rolls the JS draws.
// The JS's comparisons are kept as written: a NaN reads false through them, as it does there.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop, clippy::too_many_arguments)]

use std::collections::HashSet;

use dfo_items::lawdata::LawData;
use dfo_items::Item;
use serde_json::{json, Value};

use super::affix::{
    band, band_index, groups, is_proc, is_technique, params, pick, pick_by_lines, range_int, slot, word, RollOpts,
    AFFIX_IDS, SLAYER_FOES, STANDING_GROUPS,
};
use super::data::{Flavour, LadderData};
use super::{is_garment, rarity_of, rarity_rank, t, Ladder, Source, ROLLED_TIERS};
use crate::gems::{gem_grade, gem_kind, gem_template_of, is_gem_id, GEM_GRADES};
use crate::shared::{js, round};

/// What a Rare's flavour adds to its price.
pub const RARE_ENCHANT_WORTH: f64 = 600.0;
/// A garment's lines and enchantment are worth this share.
pub const GARMENT_WORTH_SHARE: f64 = 0.5;
/// What being Exalted adds to a Legendary's price.
pub const EXALTED_WORTH: f64 = 1000.0;
/// One cursed Legendary weapon in this many is damned.
pub const DAMNED_IN: f64 = 4.0;
/// The socket's chance per mille by tier.
pub const SOCKET_PER_MILLE: [(&str, f64); 2] = [("rare", 150.0), ("legendary", 300.0)];
pub const SOCKET_GROUPS: [&str; 3] = ["Weapons", "Armor", "Jewellery"];
pub const SOCKET_EMPTY: &str = "empty";
pub const WEAPON_SOCKET_PER_MILLE: [(&str, f64); 3] = [("magic", 120.0), ("rare", 250.0), ("legendary", 400.0)];
pub const MORE_SOCKET_PER_MILLE: [(&str, f64); 2] = [("rare", 300.0), ("legendary", 450.0)];
/// The most reforges a piece counts.
pub const REFORGES_MAX: f64 = 31.0;
/// The groups a curse's drawback reads as metal.
const CURSE_METAL: [&str; 2] = ["Weapons", "Armor"];

fn tier_get(t: &[(&str, f64)], k: Option<&str>) -> Option<f64> {
    t.iter().find(|(x, _)| Some(*x) == k).map(|(_, v)| *v)
}

fn str_of<'v>(v: &'v Value, k: &str) -> Option<&'v str> {
    v.get(k).and_then(Value::as_str)
}

/// `item.affixes` when it is a list.
pub(crate) fn affixes_of(item: &Item) -> Option<&Vec<Value>> {
    item.get("affixes").and_then(Value::as_array)
}

fn affixes_or_empty(item: &Item) -> Vec<Value> {
    affixes_of(item).cloned().unwrap_or_default()
}

fn is_gem_line(a: &Value) -> bool {
    a.get("gem").is_some_and(|g| !g.is_null())
}

fn finite_value(item: &Item) -> Option<f64> {
    item.get("value").and_then(Value::as_f64).filter(|v| v.is_finite())
}

/// `withLine(affixes, line)`: a line set before a technique's line and a set gem's.
fn with_line(affixes: &[Value], line: Value) -> Vec<Value> {
    let at = affixes.iter().position(|a| is_gem_line(a) || str_of(a, "id").is_some_and(is_technique));
    let mut out = affixes.to_vec();
    match at {
        Some(i) => out.insert(i, line),
        None => out.push(line),
    }
    out
}

/// `{ id, param?, value }`.
fn line(id: &str, param: Option<Value>, value: f64) -> Value {
    match param {
        Some(p) => json!({ "id": id, "param": p, "value": js::number(value) }),
        None => json!({ "id": id, "value": js::number(value) }),
    }
}

/// `rriVariantWord(item)`: the word Roleplay & Realism: Items puts before a class's template name.
pub fn rri_variant_word(ladder: &Ladder, item: &Item) -> &'static str {
    use dfo_items::rri::ClassKind;
    let Some(c) = ladder.rules.rri.class(item.get("templateIndex").and_then(Value::as_f64)) else {
        return "";
    };
    let raw = item.get("material").filter(|v| !v.is_null()).map_or(0.0, |v| js::to_number(Some(v)));
    let msg = item.get("message").filter(|v| !v.is_null()).map_or(0.0, |v| js::to_number(Some(v)));
    match c.kind {
        ClassKind::Chain => {
            if raw >= 512.0 {
                "Mail "
            } else {
                ""
            }
        }
        ClassKind::Light => {
            if raw == 256.0 || (raw == 0.0 && msg == 1.0) {
                "Fur "
            } else if raw >= 512.0 {
                "Brigandine "
            } else {
                ""
            }
        }
        _ => "",
    }
}

impl Ladder<'_> {
    fn template_name(&self, item: &Item) -> Option<String> {
        let ti = item.get("templateIndex").and_then(Value::as_f64)?;
        self.rules.book.by_index(ti).and_then(|t| t.name.clone())
    }

    fn base_value(&self, item: &Item) -> f64 {
        self.rules.item_base_value(item)
    }

    fn value_or_base(&self, item: &Item) -> f64 {
        finite_value(item).unwrap_or_else(|| self.base_value(item))
    }

    /// `affixesWorth(lines, item)`: the gold the lines add (`None` item: not a garment).
    pub fn affixes_worth(&self, lines: &[Value], item: Option<&Item>) -> f64 {
        let empty = Item::default();
        let refs: Vec<&Value> = lines.iter().collect();
        dfo_items::rarity::affixes_worth(&refs, item.unwrap_or(&empty))
    }

    /// `rareEnchantWorth(item)`.
    pub fn rare_enchant_worth(&self, item: &Item) -> f64 {
        round(RARE_ENCHANT_WORTH * if is_garment(item) { GARMENT_WORTH_SHARE } else { 1.0 })
    }

    /// `exaltedWorth(item)`.
    pub fn exalted_worth(&self, item: &Item) -> f64 {
        round(EXALTED_WORTH * if is_garment(item) { GARMENT_WORTH_SHARE } else { 1.0 })
    }

    /// `nameAround(base, tier, affixes)`: the first prefix's word, the base, the first suffix's word.
    pub fn name_around(&self, base: &str, tier: &str, affixes: &[Value]) -> String {
        let names = |a: &Value, s: &str| str_of(a, "id").is_some_and(|id| slot(id) == Some(s) && !is_proc(id));
        let mut parts: Vec<String> = Vec::new();
        if let Some(pre) = affixes.iter().find(|a| names(a, "prefix")) {
            parts.push(super::affix::affix_word(pre, tier));
        }
        parts.push(base.to_string());
        if let Some(suf) = affixes.iter().find(|a| names(a, "suffix")) {
            parts.push(super::affix::affix_word(suf, tier));
        }
        parts.join(" ")
    }

    /// `rarityName(item, tier, affixes)`: the lines' words around the template's name as the mint wrote it.
    pub fn rarity_name(&self, item: &Item, tier: &str, affixes: &[Value]) -> String {
        let base = match self.template_name(item) {
            Some(t) => format!("{}{t}", rri_variant_word(self, item)),
            None => item.get("name").map_or(String::new(), |n| js::template_string(Some(n))),
        };
        self.name_around(&base, tier, affixes)
    }

    fn recipe(&self, id: Option<&Value>) -> Option<super::Recipe> {
        let id = id?;
        self.hooks.recipe.as_ref().and_then(|f| f(id))
    }

    /// `markNamed(item)`: a Masterwork with its maker's mark and a known recipe.
    fn mark_named(&self, item: &Item) -> bool {
        item.get("quality").and_then(Value::as_f64) == Some(LawData::get().consts.masterwork)
            && item.str("maker").is_some_and(|m| !m.is_empty())
            && self.recipe(item.get("recipe")).is_some()
    }

    /// `ladderBase(item)`: the base a piece's name is built around.
    fn ladder_base(&self, item: &Item) -> Option<String> {
        let template = self.template_name(item);
        if let Some(r) = self.recipe(item.get("recipe")) {
            if r.kind == "jewel" {
                return Some(r.name);
            }
        }
        let template = template?;
        Some(if self.mark_named(item) { template } else { format!("{}{template}", rri_variant_word(self, item)) })
    }

    fn slot_words(&self, tier: &str, s: &str) -> HashSet<String> {
        let mut words = HashSet::new();
        for id in AFFIX_IDS {
            if slot(id) == Some(s) && !is_proc(id) {
                match params(id) {
                    Some(ps) => {
                        for p in ps {
                            if let Some(w) = word(id, band_index(tier), Some(p)) {
                                words.insert(w);
                            }
                        }
                    }
                    None => {
                        if let Some(w) = word(id, band_index(tier), None) {
                            words.insert(w);
                        }
                    }
                }
            }
        }
        words
    }

    /// `ladderBuilt(item, tier, name)`: whether a name is one the ladder built for the piece.
    fn ladder_built(&self, item: &Item, tier: &str, name: Option<&str>) -> bool {
        let Some(name) = name else { return false };
        let mut bases: Vec<String> = Vec::new();
        for b in [self.ladder_base(item), self.template_name(item)].into_iter().flatten() {
            if !bases.contains(&b) {
                bases.push(b);
            }
        }
        for base in bases.iter().filter(|b| !b.is_empty()) {
            let Some(at) = name.find(base.as_str()) else { continue };
            let (pre, suf) = (&name[..at], &name[at + base.len()..]);
            let pre_ok = pre.is_empty()
                || (pre.ends_with(' ') && self.slot_words(tier, "prefix").contains(&pre[..pre.len() - 1]));
            let suf_ok =
                suf.is_empty() || (suf.starts_with(' ') && self.slot_words(tier, "suffix").contains(&suf[1..]));
            if pre_ok && suf_ok {
                return true;
            }
        }
        false
    }

    /// `ladderName(item, tier)`.
    fn ladder_name(&self, item: &Item, tier: &str) -> String {
        if self.mark_named(item) {
            return self.ladder_base(item).unwrap_or_default();
        }
        let own: Vec<Value> = affixes_or_empty(item).into_iter().filter(|a| !is_gem_line(a)).collect();
        self.name_around(&self.ladder_base(item).unwrap_or_default(), tier, &own)
    }

    /// `linesName(item, tier, was)`: the ladder's name where the name it had was the ladder's, else its own.
    pub fn lines_name(&self, item: &Item, tier: &str, was: &Item) -> Option<String> {
        let was_tier = was.str("rarity").unwrap_or("");
        if self.ladder_built(was, was_tier, was.str("name")) {
            Some(self.ladder_name(item, tier))
        } else {
            was.str("name").map(String::from)
        }
    }

    /// `rareFlavour(list, rolls, fits)`.
    fn rare_flavour(
        &self,
        list: &[Flavour],
        rolls: &mut dyn FnMut() -> f64,
        fits: Option<&dyn Fn(&Flavour) -> bool>,
    ) -> Option<Flavour> {
        let all: Vec<Flavour> = list.iter().filter(|f| !f.retired).cloned().collect();
        let first = pick(&all, rolls);
        let Some(fits) = fits else { return first };
        if first.as_ref().is_some_and(fits) {
            return first;
        }
        let ok: Vec<Flavour> = all.into_iter().filter(|f| fits(f)).collect();
        if ok.is_empty() {
            first
        } else {
            pick(&ok, rolls)
        }
    }

    /// `applyRarity(item, tier, rolls, legendaryPool, opts)`: a rolled tier laid on a piece in place - its lines, its
    /// name, its value, a Rare's or a Legendary's enchantment. Common and every tier the ladder does not roll leave it.
    pub fn apply_rarity(
        &self,
        item: &mut Item,
        tier: &str,
        rolls: &mut dyn FnMut() -> f64,
        pool: Option<&[&super::LegendaryRec]>,
        family: Option<&str>,
        fits: Option<&dyn Fn(&Flavour) -> bool>,
        opts: RollOpts,
    ) {
        if !ROLLED_TIERS.contains(&tier) {
            return;
        }
        let affixes: Vec<Value>;
        let mut enchantment: Option<(f64, f64)> = None;
        if tier == "legendary" {
            let own: Vec<&super::LegendaryRec>;
            let pool = match pool {
                Some(p) => p,
                None => {
                    own = self.legendaries_for(item).into_iter().filter(|l| !l.unrolled).collect();
                    &own
                }
            };
            if pool.is_empty() {
                let o = RollOpts { flat: false, ..opts };
                return self.apply_rarity(item, "rare", rolls, None, None, None, o);
            }
            let Some(rec) = self.pick_legendary(pool, family, rolls) else { return };
            affixes = rec.affixes.clone();
            enchantment = rec.enchantment.as_ref().map(|e| {
                (
                    e.get("type").and_then(Value::as_f64).unwrap_or(f64::NAN),
                    e.get("param").and_then(Value::as_f64).unwrap_or(f64::NAN),
                )
            });
            item.set("legendary", Value::from(rec.id.clone()));
            item.set("name", Value::from(rec.name.clone()));
        } else {
            affixes = self.roll_affixes(item, tier, rolls, opts);
            let name = self.rarity_name(item, tier, &affixes);
            item.set("name", Value::from(name));
            if tier == "rare" {
                let list = LadderData::get().flavours(item.group());
                enchantment = self.rare_flavour(list, rolls, fits).map(|f| (f.kind, f.param));
            }
        }
        item.set("rarity", Value::from(tier));
        item.set("affixes", Value::Array(affixes.clone()));
        if let Some((ty, p)) = enchantment {
            item.set("enchantments", json!([{ "type": js::number(ty), "param": js::number(p) }]));
        }
        let worth = self.base_value(item)
            + self.affixes_worth(&affixes, Some(item))
            + if enchantment.is_some() { self.rare_enchant_worth(item) } else { 0.0 };
        item.set("value", js::number(worth));
    }

    /// `rollLootRarity(items, source, {rolls, luck, find, level})`: THE HOST DOOR - every eligible piece of a fresh
    /// list rolled at the source, the unique finds, then the door's passes in their order, the late finds, the gem
    /// find and the final finds. A no-op with the ladder off but for the final finds.
    pub fn roll_loot_rarity(
        &self,
        items: &mut Vec<Item>,
        source_in: &Source,
        rolls: &mut dyn FnMut() -> f64,
        luck: f64,
        find: Option<f64>,
        level: Option<f64>,
    ) {
        if !self.on {
            let finals = self.roll_final_finds(source_in, luck, rolls);
            items.extend(finals);
            return;
        }
        let source =
            Source { roller_level: source_in.roller_level.or(level).or(self.roller_level), ..source_in.clone() };
        let find = find.unwrap_or_else(|| self.legendary_find_mult());
        let family = source.family.clone();
        let mut minted: Vec<usize> = Vec::new();
        for i in 0..items.len() {
            if is_garment(&items[i]) || !self.rarity_eligible(&items[i]) {
                continue;
            }
            items[i].set("untaken", Value::Bool(true));
            let tier = self.roll_rarity(&source, luck, find, rolls);
            if tier != "common" {
                self.apply_rarity(&mut items[i], tier, rolls, None, family.as_deref(), None, RollOpts::default());
                minted.push(i);
            }
        }
        for mut found in self.roll_unique_finds(&source, luck, rolls) {
            let piece = self.rarity_eligible(&found);
            let at = items.len();
            if piece {
                let tier = self.roll_rarity(&source, luck, find, rolls);
                if tier != "common" {
                    self.apply_rarity(&mut found, tier, rolls, None, family.as_deref(), None, RollOpts::default());
                    minted.push(at);
                }
            }
            if piece || rarity_rank(&found) >= 3 {
                found.set("untaken", Value::Bool(true));
            }
            items.push(found);
        }
        self.last_pass_at(items, &minted, rolls, self.on);
        let dressed = self.wardrobe_pass(items, Some(&source), rolls, luck, find);
        let cursed: Vec<usize> = minted.iter().chain(dressed.iter()).copied().collect();
        self.curse_pass_at(items, &cursed, rolls);
        self.socket_pass_at(items, &minted, rolls);
        let late = self.roll_late_finds(&source, luck, rolls);
        items.extend(late);
        self.weapon_socket_pass_at(items, &minted, rolls);
        if let Some(g) = &self.gem_find {
            let gems = g(&source, luck, rolls);
            items.extend(gems);
        }
        self.damn_pass_at(items, &minted, rolls);
        self.technique_pass_at(items, &minted, rolls);
        let finals = self.roll_final_finds(&source, luck, rolls);
        items.extend(finals);
    }

    /// `wardrobePass(items, source, {rolls, luck, find})`: every eligible garment no door marked yet, at the source,
    /// then its own last pass. Answers the garments it laddered (indices into `items`).
    pub fn wardrobe_pass(
        &self,
        items: &mut [Item],
        source: Option<&Source>,
        rolls: &mut dyn FnMut() -> f64,
        luck: f64,
        find: f64,
    ) -> Vec<usize> {
        let mut dressed = Vec::new();
        let Some(source) = source else { return dressed };
        if !self.on {
            return dressed;
        }
        for i in 0..items.len() {
            let g = &items[i];
            if !is_garment(g) || g.is_true("untaken") || !self.rarity_eligible(g) {
                continue;
            }
            items[i].set("untaken", Value::Bool(true));
            let rung = self.roll_rarity(source, luck, find, rolls);
            if rung != "common" {
                let fam = source.family.as_deref();
                self.apply_rarity(&mut items[i], rung, rolls, None, fam, None, RollOpts::default());
                dressed.push(i);
            }
        }
        self.last_pass_at(items, &dressed, rolls, self.on);
        dressed
    }

    /// `lastPass(pieces, rolls, {on})`: each Magic's and Rare's chance at a line that does something, then each
    /// Legendary's chance to be Exalted.
    pub fn last_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64, on: bool) {
        let all: Vec<usize> = (0..pieces.len()).collect();
        self.last_pass_at(pieces, &all, rolls, on);
    }

    fn last_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64, on: bool) {
        for &i in idx {
            if matches!(items[i].str("rarity"), Some("magic" | "rare")) {
                self.roll_proc_line(&mut items[i], rolls, on);
            }
        }
        for &i in idx {
            if items[i].str("rarity") == Some("legendary") {
                self.roll_exalted(&mut items[i], rolls, on);
            }
        }
    }

    /// `addProcLine(item, rolls)`: a line that does something, of a kind the piece's group may carry and its lines do
    /// not, its value from its tier's band. Answers the line.
    pub fn add_proc_line(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        let tier = item.str("rarity").filter(|r| *r == "magic" || *r == "rare")?.to_string();
        let affixes = affixes_of(item)?.clone();
        let group = item.group().unwrap_or("").to_string();
        let kinds: Vec<&'static str> = AFFIX_IDS
            .iter()
            .copied()
            .filter(|id| {
                is_proc(id) && groups(id).contains(&group) && !affixes.iter().any(|a| str_of(a, "id") == Some(id))
            })
            .collect();
        if kinds.is_empty() {
            return None;
        }
        let id = pick(&kinds, rolls)?;
        let [lo, hi] = band(id, &tier).unwrap_or([0.0, 0.0]);
        let value = range_int(lo, hi, rolls);
        let param = params(id).map(|ps| pick(ps, rolls).unwrap_or(Value::Null));
        let l = line(id, param, value);
        let mut list = affixes;
        list.push(l.clone());
        item.set("affixes", Value::Array(list));
        let v = self.value_or_base(item) + self.affixes_worth(std::slice::from_ref(&l), None);
        item.set("value", js::number(v));
        Some(l)
    }

    /// `rollProcLine(item, rolls, on)`: one roll, then the line - never a second.
    pub fn roll_proc_line(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64, on: bool) -> Option<Value> {
        if !on || !matches!(item.str("rarity"), Some("magic" | "rare")) {
            return None;
        }
        let affixes = affixes_of(item)?;
        if affixes.iter().any(|a| str_of(a, "id").is_some_and(is_proc)) {
            return None;
        }
        let pm = self.tuning.proc_per_mille.get(item.str("rarity"));
        if !(rolls() * 1000.0 < pm) {
            return None;
        }
        self.add_proc_line(item, rolls)
    }

    /// `techniqueEligible(item)`.
    pub fn technique_eligible(&self, item: &Item) -> bool {
        item.str("rarity").is_some_and(|r| ROLLED_TIERS.contains(&r))
            && affixes_of(item).is_some_and(|a| !a.iter().any(|x| str_of(x, "id").is_some_and(is_technique)))
            && !self.rules.techniques_for(item).is_empty()
    }

    /// `addTechniqueLine(item, rolls, {id})`: one of the piece's family's techniques, its value from its tier's band,
    /// set before a gem's line.
    pub fn add_technique_line(
        &self,
        item: &mut Item,
        rolls: &mut dyn FnMut() -> f64,
        chosen: Option<&str>,
    ) -> Option<Value> {
        if !self.technique_eligible(item) {
            return None;
        }
        let ts = self.rules.techniques_for(item);
        if let Some(c) = chosen {
            if !ts.iter().any(|x| x.as_str() == Some(c)) {
                return None;
            }
        }
        let id = match chosen {
            Some(c) => Value::from(c),
            None => pick(&ts, rolls)?,
        };
        let tier = item.str("rarity").unwrap_or("").to_string();
        let [lo, hi] = band("technique", &tier).unwrap_or([0.0, 0.0]);
        let l = line("technique", Some(id), range_int(lo, hi, rolls));
        let mut list = affixes_or_empty(item);
        match list.iter().position(is_gem_line) {
            Some(g) => list.insert(g, l.clone()),
            None => list.push(l.clone()),
        }
        item.set("affixes", Value::Array(list));
        let v = self.value_or_base(item) + self.affixes_worth(std::slice::from_ref(&l), Some(item));
        item.set("value", js::number(v));
        Some(l)
    }

    /// `rollTechniqueLine(item, rolls)`.
    pub fn roll_technique_line(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        if !self.on || !self.technique_eligible(item) {
            return None;
        }
        let pm = self.tuning.technique_per_mille.get(item.str("rarity"));
        if !(pm > 0.0) || !(rolls() * 1000.0 < pm) {
            return None;
        }
        self.add_technique_line(item, rolls, None)
    }

    /// `techniquePass(pieces, rolls)`.
    pub fn technique_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64) {
        for it in pieces.iter_mut() {
            self.roll_technique_line(it, rolls);
        }
    }

    fn technique_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64) {
        for &i in idx {
            self.roll_technique_line(&mut items[i], rolls);
        }
    }

    /// `exaltLegendary(item, rolls)`: one more line, from the top half of the Legendary band; the mark and the price.
    pub fn exalt_legendary(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64) -> bool {
        if item.str("rarity") != Some("legendary") || item.is_true("exalted") {
            return false;
        }
        let Some(affixes) = affixes_of(item).cloned() else { return false };
        let group = item.group().unwrap_or("").to_string();
        let kinds: Vec<&'static str> = AFFIX_IDS.iter().copied().filter(|id| groups(id).contains(&group)).collect();
        let carried: HashSet<&str> = affixes.iter().filter_map(|a| str_of(a, "id")).collect();
        let free_params = |id: &str| -> Vec<Value> {
            self.kind_params(id, item)
                .unwrap_or_default()
                .into_iter()
                .filter(|p| {
                    !affixes.iter().any(|a| str_of(a, "id") == Some(id) && js::strict_eq(a.get("param"), Some(p)))
                })
                .collect()
        };
        let mut pool: Vec<&'static str> = kinds.iter().copied().filter(|id| !carried.contains(id)).collect();
        if pool.is_empty() {
            pool = kinds.iter().copied().filter(|id| params(id).is_some() && !free_params(id).is_empty()).collect();
        }
        if pool.is_empty() {
            return false;
        }
        let lean = self.armor_lean(item);
        let Some(id) = pick_by_lines(&pool, |k| self.draw_weight(k, item, &affixes, lean), rolls) else { return false };
        let [lo, hi] = band(id, "legendary").unwrap_or([0.0, 0.0]);
        let value = range_int(((lo + hi) / 2.0).ceil(), hi, rolls);
        let free = if carried.contains(id) { free_params(id) } else { self.kind_params(id, item).unwrap_or_default() };
        let param = if params(id).is_some() {
            Some(
                if is_garment(item) { self.line_param(item, id, &free, rolls) } else { pick(&free, rolls) }
                    .unwrap_or(Value::Null),
            )
        } else {
            None
        };
        let l = line(id, param, value);
        item.set("affixes", Value::Array(with_line(&affixes, l.clone())));
        item.set("exalted", Value::Bool(true));
        let v = self.value_or_base(item)
            + self.exalted_worth(item)
            + self.affixes_worth(std::slice::from_ref(&l), Some(item));
        item.set("value", js::number(v));
        true
    }

    /// `rollExalted(item, rolls, on)`.
    pub fn roll_exalted(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64, on: bool) -> bool {
        if !on || item.str("rarity") != Some("legendary") || item.is_true("exalted") {
            return false;
        }
        if !(rolls() * 1000.0 < self.tuning.exalted_per_mille) {
            return false;
        }
        self.exalt_legendary(item, rolls)
    }

    /// `curseParams(row, item)`: the params of a drawback row a piece may take.
    pub fn curse_params(&self, row: &dfo_items::lawdata::Drawback, item: &Item) -> Vec<f64> {
        let group = item.group().unwrap_or("");
        if row.groups.as_ref().is_some_and(|g| !g.iter().any(|x| x == group)) {
            return Vec::new();
        }
        let own: Vec<Value> = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
        let lines = affixes_or_empty(item);
        let ps = match &row.metal {
            Some(m) if CURSE_METAL.contains(&group) => m.clone(),
            _ => row.params.clone(),
        };
        let (bad_rep, low_dmg) = (t("BadRepWith"), t("LowDamageVs"));
        let (good_rep, potent) = (t("GoodRepWith"), t("PotentVs"));
        let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64);
        ps.into_iter()
            .filter(|&p| {
                !own.iter().any(|e| {
                    (row.kind == bad_rep
                        && num(e, "type") == Some(good_rep)
                        && (num(e, "param") == Some(p) || num(e, "param") == Some(5.0)))
                        || (row.kind == low_dmg && num(e, "type") == Some(potent) && num(e, "param") == Some(p))
                }) && !lines.iter().any(|a| {
                    let ap = str_of(a, "param");
                    let at = |list: &[&'static str]| js::index_of(p).and_then(|i| list.get(i as usize).copied());
                    (row.kind == bad_rep
                        && str_of(a, "id") == Some("standing")
                        && ap.is_some()
                        && ap == at(&STANDING_GROUPS))
                        || (row.kind == low_dmg
                            && str_of(a, "id") == Some("slayer")
                            && ap.is_some()
                            && ap == at(&SLAYER_FOES))
                })
            })
            .collect()
    }

    /// `cursePiece(item, rolls, {damned})`: a Rare or Legendary that is no Exalted cursed - a line more from the top
    /// half of its band and one drawback beside its enchantment.
    pub fn curse_piece(&self, item: &mut Item, rolls: &mut dyn FnMut() -> f64, damned: bool) -> bool {
        if !matches!(item.str("rarity"), Some("rare" | "legendary")) || item.is_true("exalted") || is_cursed(item) {
            return false;
        }
        let Some(affixes) = affixes_of(item).cloned() else { return false };
        let tier = item.str("rarity").unwrap_or("").to_string();
        let group = item.group().unwrap_or("").to_string();
        let numbers: Vec<&'static str> =
            AFFIX_IDS.iter().copied().filter(|id| !is_proc(id) && groups(id).contains(&group)).collect();
        let carried: HashSet<&str> = affixes.iter().filter_map(|a| str_of(a, "id")).collect();
        let unclaimed = |id: &str| -> Vec<Value> {
            self.kind_params(id, item)
                .unwrap_or_default()
                .into_iter()
                .filter(|p| {
                    !affixes.iter().any(|a| str_of(a, "id") == Some(id) && js::strict_eq(a.get("param"), Some(p)))
                })
                .collect()
        };
        let mut pool: Vec<&'static str> = numbers.iter().copied().filter(|id| !carried.contains(id)).collect();
        if pool.is_empty() {
            pool = numbers.iter().copied().filter(|id| params(id).is_some() && !unclaimed(id).is_empty()).collect();
        }
        let law = LawData::get();
        let has_rows = law.curse_drawbacks.iter().any(|r| !self.curse_params(r, item).is_empty());
        if pool.is_empty() || !has_rows {
            return false;
        }
        let lean = self.armor_lean(item);
        let Some(id) = pick_by_lines(&pool, |k| self.draw_weight(k, item, &affixes, lean), rolls) else { return false };
        let [lo, hi] = band(id, &tier).unwrap_or([0.0, 0.0]);
        let value = range_int(((lo + hi) / 2.0).ceil(), hi, rolls);
        let param = if params(id).is_some() {
            let free =
                if carried.contains(id) { unclaimed(id) } else { self.kind_params(id, item).unwrap_or_default() };
            Some(self.line_param(item, id, &free, rolls).unwrap_or(Value::Null))
        } else {
            None
        };
        let l = line(id, param, value);
        let mut lined = item.clone();
        let mut la = affixes.clone();
        la.push(l.clone());
        lined.set("affixes", Value::Array(la));
        let rows: Vec<&dfo_items::lawdata::Drawback> =
            law.curse_drawbacks.iter().filter(|r| !self.curse_params(r, &lined).is_empty()).collect();
        let Some(row) = pick(&rows, rolls) else { return false };
        let p = pick(&self.curse_params(row, &lined), rolls).unwrap_or(f64::NAN);
        let drawback = json!({ "type": js::number(row.kind), "param": js::number(p) });
        item.set("affixes", Value::Array(with_line(&affixes, l.clone())));
        let mut ench = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
        ench.push(drawback.clone());
        item.set("enchantments", Value::Array(ench));
        item.set("cursed", drawback);
        let v = self.value_or_base(item) + self.affixes_worth(std::slice::from_ref(&l), Some(item));
        item.set("value", js::number(v));
        if damned {
            self.damn_piece(item);
        }
        true
    }

    /// `damnPiece(item)`: a cursed Legendary weapon's curse line at its band's top and its drawback the damned row.
    pub fn damn_piece(&self, item: &mut Item) -> bool {
        if !damnable(item) || !is_cursed(item) || is_damned(item) {
            return false;
        }
        let Some(affixes) = affixes_of(item).cloned() else { return false };
        let Some(old) = affixes.last().cloned() else { return false };
        let top = str_of(&old, "id").and_then(|id| band(id, "legendary")).map_or(f64::NAN, |b| b[1]);
        let mut new_line = old.clone();
        if let Some(o) = new_line.as_object_mut() {
            o.insert("value".into(), js::number(top));
        }
        let c = item.get("cursed").cloned().unwrap_or(Value::Null);
        let list = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
        let same =
            |e: &Value| js::strict_eq(e.get("type"), c.get("type")) && js::strict_eq(e.get("param"), c.get("param"));
        let Some(at) = list.iter().rposition(same) else { return false };
        let d = LawData::get().damned;
        let damned = json!({ "type": js::number(d.kind), "param": js::number(d.param) });
        let mut a2 = affixes[..affixes.len() - 1].to_vec();
        a2.push(new_line.clone());
        item.set("affixes", Value::Array(a2));
        let e2: Vec<Value> =
            list.iter().enumerate().map(|(i, e)| if i == at { damned.clone() } else { e.clone() }).collect();
        item.set("enchantments", Value::Array(e2));
        item.set("cursed", damned);
        let v = self.value_or_base(item) + self.affixes_worth(std::slice::from_ref(&new_line), Some(item))
            - self.affixes_worth(std::slice::from_ref(&old), Some(item));
        item.set("value", js::number(v));
        true
    }

    /// `damnPass(pieces, rolls)`: each cursed Legendary weapon, one in `DAMNED_IN`.
    pub fn damn_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let all: Vec<usize> = (0..pieces.len()).collect();
        self.damn_pass_at(pieces, &all, rolls)
    }

    fn damn_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.on {
            return out;
        }
        for &i in idx {
            let it = &items[i];
            if !damnable(it) || !is_cursed(it) || is_damned(it) {
                continue;
            }
            if rolls() * DAMNED_IN >= DAMNED_IN - 1.0 && self.damn_piece(&mut items[i]) {
                out.push(i);
            }
        }
        out
    }

    /// `cursePass(pieces, rolls)`: each Rare and Legendary that is no Exalted, one in `curse_in`.
    pub fn curse_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let all: Vec<usize> = (0..pieces.len()).collect();
        self.curse_pass_at(pieces, &all, rolls)
    }

    fn curse_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.on {
            return out;
        }
        for &i in idx {
            let it = &items[i];
            if !matches!(it.str("rarity"), Some("rare" | "legendary")) || it.is_true("exalted") || is_cursed(it) {
                continue;
            }
            if rolls() * self.tuning.curse_in < 1.0 && self.curse_piece(&mut items[i], rolls, false) {
                out.push(i);
            }
        }
        out
    }

    /// `socketPass(pieces, rolls)`: a Rare's or a Legendary's chance at one empty socket.
    pub fn socket_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let all: Vec<usize> = (0..pieces.len()).collect();
        self.socket_pass_at(pieces, &all, rolls)
    }

    fn socket_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.on {
            return out;
        }
        for &i in idx {
            let it = &items[i];
            let pm = match tier_get(&SOCKET_PER_MILLE, it.str("rarity")) {
                None => 0.0,
                Some(v) => self.tuning.socket_per_mille.unwrap_or(v),
            };
            if pm == 0.0
                || pm.is_nan()
                || !it.group().is_some_and(|g| SOCKET_GROUPS.contains(&g))
                || has_socket(it)
                || self.rules.socket_cap(it) == 0.0
            {
                continue;
            }
            if rolls() * 1000.0 < pm {
                write_sockets(&mut items[i], vec![Value::from(SOCKET_EMPTY)]);
                out.push(i);
            }
        }
        out
    }

    /// `weaponSocketPass(pieces, rolls)`: a laddered weapon's first socket, then more up to its size.
    pub fn weapon_socket_pass(&self, pieces: &mut [Item], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let all: Vec<usize> = (0..pieces.len()).collect();
        self.weapon_socket_pass_at(pieces, &all, rolls)
    }

    fn weapon_socket_pass_at(&self, items: &mut [Item], idx: &[usize], rolls: &mut dyn FnMut() -> f64) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.on {
            return out;
        }
        for &i in idx {
            let it = &items[i];
            let cap = if it.in_group("Weapons") { self.rules.socket_cap(it) } else { 0.0 };
            if cap == 0.0 || cap.is_nan() {
                continue;
            }
            let mut list = sockets_of(it);
            let tier = it.str("rarity");
            let (first, more) = match self.tuning.weapon_sockets {
                Some(t) => t,
                None => (
                    tier_get(&WEAPON_SOCKET_PER_MILLE, tier).unwrap_or(0.0),
                    tier_get(&MORE_SOCKET_PER_MILLE, tier).unwrap_or(0.0),
                ),
            };
            let mut gave = false;
            if list.is_empty() {
                if !(first > 0.0) || !(rolls() * 1000.0 < first) {
                    continue;
                }
                list.push(Value::from(SOCKET_EMPTY));
                gave = true;
            }
            while (list.len() as f64) < cap && more > 0.0 && rolls() * 1000.0 < more {
                list.push(Value::from(SOCKET_EMPTY));
                gave = true;
            }
            if gave {
                write_sockets(&mut items[i], list);
                out.push(i);
            }
        }
        out
    }

    /// `gemLine(item, gem)`: the line a gem gives a piece, marked with its gem.
    pub fn gem_line(&self, item: &Item, gem: &str) -> Option<Value> {
        let kind = gem_kind(gem)?;
        let grade = gem_grade(gem)?;
        let (id, param, values) = gem_grade_line(kind, item.in_group("Weapons"))?;
        let v = GEM_GRADES.iter().position(|g| *g == grade).map_or(f64::NAN, |i| values[i]);
        let mut l = line(id, param.map(Value::from), v);
        if let Some(o) = l.as_object_mut() {
            o.insert("gem".into(), Value::from(gem));
        }
        Some(l)
    }

    /// `gemWorthOf(gem)`: a set gem's share of its piece's value - the stone's own price.
    pub fn gem_worth_of(&self, gem: &str) -> f64 {
        match gem_template_of(gem) {
            Some(ti) => self.base_value(&Item::new("Gems", ti)),
            None => 0.0,
        }
    }

    fn lay_gem_lines(&self, item: &mut Item) {
        let mut own: Vec<Value> = affixes_or_empty(item).into_iter().filter(|a| !is_gem_line(a)).collect();
        for g in socket_gems(item) {
            if let Some(l) = self.gem_line(item, &g) {
                own.push(l);
            } else {
                own.push(Value::Null);
            }
        }
        item.set("affixes", Value::Array(own));
    }

    /// `setGem(item, gem, at)`: a gem set in an empty socket. Answers its line.
    pub fn set_gem(&self, item: &mut Item, gem: &str, at: Option<usize>) -> Option<Value> {
        let list = sockets_of(item);
        let i = match at {
            Some(i) => Some(i),
            None => list.iter().position(|v| v.as_str() == Some(SOCKET_EMPTY)),
        }?;
        if list.get(i).and_then(Value::as_str) != Some(SOCKET_EMPTY) || !is_gem_id(gem) {
            return None;
        }
        let l = self.gem_line(item, gem);
        let new: Vec<Value> =
            list.iter().enumerate().map(|(j, v)| if j == i { Value::from(gem) } else { v.clone() }).collect();
        write_sockets(item, new);
        self.lay_gem_lines(item);
        let v = self.value_or_base(item) + self.gem_worth_of(gem);
        item.set("value", js::number(v));
        l
    }

    /// `unsetGem(item, at)`: the gem's line gone and its socket empty. Answers the gem.
    pub fn unset_gem(&self, item: &mut Item, at: Option<usize>) -> Option<String> {
        let list = sockets_of(item);
        let i = match at {
            Some(i) => Some(i),
            None => list.iter().position(|v| v.as_str().is_some_and(is_gem_id)),
        }?;
        let gem = list.get(i).and_then(Value::as_str).filter(|g| is_gem_id(g))?.to_string();
        let l = self.gem_line(item, &gem);
        let legacy = item.get("sockets").is_none_or(Value::is_null) && item.get("socket").is_some_and(|s| !s.is_null());
        let new: Vec<Value> =
            list.iter().enumerate().map(|(j, v)| if j == i { Value::from(SOCKET_EMPTY) } else { v.clone() }).collect();
        write_sockets(item, new);
        self.lay_gem_lines(item);
        let off = if legacy {
            self.affixes_worth(&l.into_iter().collect::<Vec<_>>(), Some(item))
        } else {
            self.gem_worth_of(&gem)
        };
        let v = self.value_or_base(item) - off;
        item.set("value", js::number(v));
        Some(gem)
    }

    /// `reforgePool(item, index)`: the kinds a reforge may put in a line's place, and the other lines.
    fn reforge_pool(&self, item: &Item, index: usize) -> (Vec<&'static str>, Vec<Value>) {
        let affixes = affixes_or_empty(item);
        let Some(old) = affixes.get(index) else { return (Vec::new(), Vec::new()) };
        let old_id = str_of(old, "id").unwrap_or("");
        let was_proc = is_proc(old_id);
        let was_tech = is_technique(old_id);
        let others: Vec<Value> = affixes
            .iter()
            .enumerate()
            .filter(|(i, a)| *i != index && !is_gem_line(a))
            .map(|(_, a)| a.clone())
            .collect();
        let group = item.group().unwrap_or("");
        let base: Vec<&'static str> = if was_tech { vec!["technique"] } else { AFFIX_IDS.to_vec() };
        let ids = base
            .into_iter()
            .filter(|id| {
                if *id == old_id || !groups(id).iter().any(|g| g == group) || is_proc(id) != was_proc {
                    return false;
                }
                match params(id) {
                    Some(_) => !self.free_params(id, item, &others).is_empty(),
                    None => !others.iter().any(|a| str_of(a, "id") == Some(id)),
                }
            })
            .collect();
        (ids, others)
    }

    fn free_params(&self, id: &str, item: &Item, others: &[Value]) -> Vec<Value> {
        self.kind_params(id, item)
            .unwrap_or_default()
            .into_iter()
            .filter(|p| !others.iter().any(|a| str_of(a, "id") == Some(id) && js::strict_eq(a.get("param"), Some(p))))
            .collect()
    }

    /// `reforgeableLines(item)`: the lines the Reforge may take.
    pub fn reforgeable_lines(&self, item: &Item) -> Vec<usize> {
        let list = affixes_or_empty(item);
        let r = item.str("rarity");
        let mut lines: Vec<i64> = Vec::new();
        if matches!(r, Some("magic" | "rare")) {
            lines = (0..list.len() as i64).collect();
        } else if r == Some("legendary") && item.is_true("exalted") && !list.is_empty() {
            lines = vec![list.iter().filter(|a| !is_gem_line(a)).count() as i64 - 1];
        }
        if lines.len() == 1 && r == Some("legendary") {
            let l0 = lines[0];
            if l0 >= 0 && list.get(l0 as usize).and_then(|a| str_of(a, "id")).is_some_and(is_technique) {
                lines = vec![l0 - 1];
            }
        }
        lines
            .into_iter()
            .filter(|&i| i >= 0)
            .map(|i| i as usize)
            .filter(|&i| {
                list.get(i).is_some_and(|a| super::affix::valid_affix(a) && !is_gem_line(a))
                    && !self.reforge_pool(item, i).0.is_empty()
            })
            .collect()
    }

    /// `reforgeCount(item)`.
    pub fn reforge_count(item: &Item) -> f64 {
        let reforges = item.get("reforges").and_then(Value::as_f64).filter(|v| v.fract() == 0.0 && v.is_finite());
        match reforges {
            Some(n) if n > 0.0 => n,
            _ => {
                if item.is_integer("reforged") {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// `reforgeAffix(item, index, rolls)`: a line replaced by a kind of its pool; the name, price and count follow.
    pub fn reforge_affix(&self, item: &mut Item, index: usize, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        if !self.reforgeable_lines(item).contains(&index) {
            return None;
        }
        let tier = item.str("rarity").unwrap_or("").to_string();
        let affixes = affixes_or_empty(item);
        let old = affixes[index].clone();
        let (pool, others) = self.reforge_pool(item, index);
        let id = pick_by_lines(&pool, |k| self.draw_weight(k, item, &others, None), rolls)?;
        let [lo, hi] = band(id, &tier).unwrap_or([0.0, 0.0]);
        let value = range_int(if tier == "legendary" { ((lo + hi) / 2.0).ceil() } else { lo }, hi, rolls);
        let param = params(id).map(|_| pick(&self.free_params(id, item, &others), rolls).unwrap_or(Value::Null));
        let l = line(id, param, value);
        let count = REFORGES_MAX.min(Self::reforge_count(item) + 1.0);
        let was = item.clone();
        let list: Vec<Value> =
            affixes.iter().enumerate().map(|(i, a)| if i == index { l.clone() } else { a.clone() }).collect();
        item.set("affixes", Value::Array(list));
        item.set("reforges", js::number(count));
        item.0.shift_remove("reforged");
        if tier != "legendary" {
            match self.lines_name(item, &tier, &was_with_lines(&was, item)) {
                Some(n) => item.set("name", Value::from(n)),
                None => {
                    item.0.shift_remove("name");
                }
            }
        }
        let v = self.value_or_base(item) - self.affixes_worth(std::slice::from_ref(&old), Some(item))
            + self.affixes_worth(std::slice::from_ref(&l), Some(item));
        item.set("value", js::number(v));
        Some(l)
    }

    /// `affixBand(item, i)`: the band a line was rolled in, `None` for a line no roll made.
    pub fn affix_band(&self, item: &Item, i: usize) -> Option<[f64; 2]> {
        let a = affixes_of(item)?.get(i)?;
        if !super::affix::valid_affix(a) || is_gem_line(a) {
            return None;
        }
        let id = str_of(a, "id")?;
        let r = item.str("rarity");
        if matches!(r, Some("magic" | "rare")) {
            return band(id, r.unwrap_or(""));
        }
        if r == Some("legendary") && is_technique(id) {
            return band("technique", "legendary");
        }
        if r == Some("legendary") && (item.is_true("exalted") || is_cursed(item)) {
            let own = item.str("legendary").and_then(|l| self.legendary_by_id(l)).map(|rec| rec.affixes.len());
            return match own {
                Some(n) if i >= n => band(id, "legendary"),
                _ => None,
            };
        }
        None
    }

    /// `honeableLines(item)`: every rolled line under its band's top, on a piece the Reforge takes.
    pub fn honeable_lines(&self, item: &Item) -> Vec<usize> {
        let r = item.str("rarity");
        let takes = matches!(r, Some("magic" | "rare")) || (r == Some("legendary") && item.is_true("exalted"));
        let Some(list) = affixes_of(item).filter(|_| takes) else { return Vec::new() };
        (0..list.len())
            .filter(|&i| {
                self.affix_band(item, i)
                    .is_some_and(|b| list[i].get("value").and_then(Value::as_f64).is_some_and(|v| v < b[1]))
            })
            .collect()
    }

    /// `honeAffix(item, index, rolls)`: a line's value rolled again above itself.
    pub fn hone_affix(&self, item: &mut Item, index: usize, rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        if !self.honeable_lines(item).contains(&index) {
            return None;
        }
        let affixes = affixes_or_empty(item);
        let old = affixes[index].clone();
        let b = self.affix_band(item, index)?;
        let ov = old.get("value").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let mut l = old.clone();
        if let Some(o) = l.as_object_mut() {
            o.insert("value".into(), js::number(range_int(ov + 1.0, b[1], rolls)));
        }
        let list: Vec<Value> =
            affixes.iter().enumerate().map(|(i, a)| if i == index { l.clone() } else { a.clone() }).collect();
        item.set("affixes", Value::Array(list));
        let honed = f64::from(js::to_int32(item.num_or_nan("honed"))) + 1.0;
        item.set("honed", js::number(honed));
        let was = self.value_or_base(item);
        let v = was + self.affixes_worth(std::slice::from_ref(&l), Some(item))
            - self.affixes_worth(std::slice::from_ref(&old), Some(item));
        item.set("value", js::number(v));
        Some(l)
    }

    /// `rollCorpseLoot(entity, basics, opts)`: THE CORPSE DOOR - the body's carried pieces (never its worn kit) rolled at
    /// its source (a champion's own), and whatever the roll added put on the body.
    pub fn roll_corpse_loot(
        &self,
        body: &mut Corpse,
        basics: &Basics,
        rolls: &mut dyn FnMut() -> f64,
        opts: &CorpseOpts,
    ) {
        if !self.on {
            return;
        }
        let carried_at: Vec<usize> =
            (0..body.items.len()).filter(|i| !body.worn.get(*i).copied().unwrap_or(false)).collect();
        let mut loot: Vec<Item> = carried_at.iter().map(|&i| body.items[i].clone()).collect();
        let carried = loot.len();
        let source = corpse_source(basics, body);
        let champ = body.champion.as_deref().is_some_and(|c| !c.is_empty());
        let src = if champ {
            super::champion_source(&source, opts.quality_mult)
        } else {
            Source { quality_mult: opts.quality_mult, weights: opts.weights.or(source.weights), ..source }
        };
        self.roll_loot_rarity(&mut loot, &src, rolls, opts.luck, opts.find, opts.level);
        let extra = loot.split_off(carried);
        for (k, it) in loot.into_iter().enumerate() {
            body.items[carried_at[k]] = it;
        }
        body.items.extend(extra);
    }

    /// `stampWonWeapons(items, fighters, {rolls})`: online, each laddered weapon's chance at a sigil (a third of the
    /// fresh ones join a world set), then each laddered piece of armour's and shield's chance at a set sigil.
    pub fn stamp_won_weapons(&self, items: &mut [Item], fighters: f64, rolls: &mut dyn FnMut() -> f64) -> usize {
        if !self.sigil_online || !self.on {
            return 0;
        }
        let mut n = 0;
        let mut fresh = Vec::new();
        for (i, it) in items.iter_mut().enumerate() {
            if !it.in_group("Weapons") || self.rules.is_ammunition(it) || it.truthy("questItem") || it.truthy("sigil") {
                continue;
            }
            if let Some(s) = super::sigil::roll_sigil(&rarity_of(it), fighters, rolls) {
                it.set("sigil", s);
                n += 1;
                fresh.push(i);
            }
        }
        for i in fresh {
            if let Some(set) = super::sigil::roll_set_join(rolls) {
                if let Some(Value::Object(o)) = items[i].0.get_mut("sigil") {
                    o.insert("set".into(), Value::from(set));
                }
            }
        }
        for it in items.iter_mut() {
            if it.truthy("questItem") || it.truthy("sigil") {
                continue;
            }
            if !matches!(self.rules.set_piece_kind(it), Some("armor" | "shield")) {
                continue;
            }
            if let Some(s) = super::sigil::roll_set_sigil(&rarity_of(it), fighters, rolls) {
                it.set("sigil", s);
                n += 1;
            }
        }
        n
    }
}

/// The piece as it stood before a reforge, for `linesName`'s reading of the name it had.
fn was_with_lines(was: &Item, _now: &Item) -> Item {
    was.clone()
}

/// A body as the corpse door reads it: its items, which of them its equip table wears, its level, mobile type and
/// champion mark.
#[derive(Clone, Debug, Default)]
pub struct Corpse {
    pub items: Vec<Item>,
    pub worn: Vec<bool>,
    pub level: Option<f64>,
    pub mobile_type: Option<f64>,
    pub champion: Option<String>,
}

/// A foe's ENEMY_BASICS row as the corpse source reads it.
#[derive(Clone, Debug, Default)]
pub struct Basics {
    pub level: Option<f64>,
    pub affinity: Option<String>,
}

/// `rollCorpseLoot`'s options.
#[derive(Clone, Debug)]
pub struct CorpseOpts {
    pub luck: f64,
    pub quality_mult: f64,
    pub weights: Option<super::Weights>,
    pub find: Option<f64>,
    pub level: Option<f64>,
}

impl Default for CorpseOpts {
    fn default() -> Self {
        CorpseOpts { luck: 50.0, quality_mult: 1.0, weights: None, find: None, level: None }
    }
}

fn corpse_source(basics: &Basics, body: &Corpse) -> Source {
    super::corpse_source(basics.level, basics.affinity.as_deref(), body.level.unwrap_or(1.0), body.mobile_type)
}

/// `isCursed(item)`.
pub fn is_cursed(item: &Item) -> bool {
    dfo_items::rarity::is_cursed(item)
}

/// `isDamned(item)`: its drawback is the damned row.
pub fn is_damned(item: &Item) -> bool {
    let d = LawData::get().damned;
    is_cursed(item)
        && item.get("cursed").is_some_and(|c| {
            c.get("type").and_then(Value::as_f64) == Some(d.kind)
                && c.get("param").and_then(Value::as_f64) == Some(d.param)
        })
}

fn damnable(item: &Item) -> bool {
    item.str("rarity") == Some("legendary") && item.in_group("Weapons")
}

/// `SOCKET_VALUES`.
pub fn is_socket_value(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s == SOCKET_EMPTY || is_gem_id(s))
}

/// `socketsOf(item)`: the list, or an older piece's one string as a list of one.
pub fn sockets_of(item: &Item) -> Vec<Value> {
    match item.get("sockets") {
        Some(Value::Array(a)) => a.clone(),
        _ => item.get("socket").filter(|s| is_socket_value(s)).map(|s| vec![s.clone()]).unwrap_or_default(),
    }
}

fn write_sockets(item: &mut Item, list: Vec<Value>) {
    item.set("sockets", Value::Array(list));
    item.0.shift_remove("socket");
}

/// `hasSocket(item)`.
pub fn has_socket(item: &Item) -> bool {
    !sockets_of(item).is_empty()
}

/// `socketGems(item)`.
pub fn socket_gems(item: &Item) -> Vec<String> {
    sockets_of(item).iter().filter_map(Value::as_str).filter(|s| is_gem_id(s)).map(String::from).collect()
}

/// `emptySockets(item)`.
pub fn empty_sockets(item: &Item) -> usize {
    sockets_of(item).iter().filter(|v| v.as_str() == Some(SOCKET_EMPTY)).count()
}

/// A gem kind's line: its affix, its param and its value at each grade.
pub type GemLine = (&'static str, Option<&'static str>, [f64; 5]);

/// `GEM_GRADE_LINES[kind]`: the kind's line on a weapon or on anything else, by grade.
pub fn gem_grade_line(kind: &str, weapon: bool) -> Option<GemLine> {
    let (w, o): (GemLine, GemLine) = match kind {
        "ruby" => {
            (("elemental", Some("fire"), [1., 2., 3., 4., 6.]), ("resist", Some("fire"), [4., 7., 10., 15., 20.]))
        }
        "emerald" => (("leech", None, [1., 2., 3., 5., 7.]), ("resist", Some("poison"), [4., 7., 10., 15., 20.])),
        "sapphire" => {
            (("elemental", Some("frost"), [1., 2., 3., 4., 6.]), ("resist", Some("frost"), [4., 7., 10., 15., 20.]))
        }
        "diamond" => (("damage", None, [2., 4., 6., 9., 12.]), ("resist", Some("magic"), [4., 7., 10., 15., 20.])),
        "jade" => {
            (("stat", Some("willpower"), [1., 2., 4., 6., 8.]), ("stat", Some("willpower"), [1., 2., 4., 6., 8.]))
        }
        "turquoise" => {
            (("stat", Some("agility"), [1., 2., 4., 6., 8.]), ("stat", Some("personality"), [1., 2., 4., 6., 8.]))
        }
        "malachite" => {
            (("stat", Some("strength"), [1., 2., 4., 6., 8.]), ("stat", Some("endurance"), [1., 2., 4., 6., 8.]))
        }
        "amber" => (("stat", Some("speed"), [1., 2., 4., 6., 8.]), ("stat", Some("luck"), [1., 2., 3., 4., 6.])),
        _ => return None,
    };
    Some(if weapon { w } else { o })
}

/// `gemKindOf(item)`: a gem item's id, or `None`.
pub fn gem_kind_of(item: &Item) -> Option<String> {
    if !item.in_group("Gems") || !item.is_integer("templateIndex") {
        return None;
    }
    let ti = item.get("templateIndex").and_then(Value::as_f64)?;
    if ti < 8.0 {
        return crate::gems::GEM_IDS.get(ti as usize).map(|s| s.to_string());
    }
    let at = crate::gems::gem_grade_templates().iter().position(|t| *t as f64 == ti)?;
    crate::gems::all_gem_ids().get(8 + at).cloned()
}
