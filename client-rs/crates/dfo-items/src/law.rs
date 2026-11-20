//! THE ITEM LAW (`src/systems/item/itemLaw.js` itemFindings, worthCeiling, itemWorth) and the wire's door
//! (`src/systems/loot/loot.js` wireLootItem, validLootList): whether an honest client could have minted a record, and
//! the copy of it a list off the wire keeps. The client asks it of every piece a peer or a room hands it; the game
//! server and the account service ask it too, so the client's answer predicts theirs.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::dfrandom::book_price_of_file;
use crate::enchant::{crafted_jewel_recipe, enchantment_cost, has_maker_flag, soul_forced};
use crate::fields::{is_declared, valid_item_field, FieldCheck};
use crate::item::Item;
use crate::js;
use crate::lawdata::LawData;
use crate::marks::{sigil_floor, valid_gilded_marks, valid_sigil};
use crate::rarity::{
    affixes_worth, field, includes, is_cursed, is_gem_line, is_int, list, or_null, rarity_of,
    valid_affix, valid_curse,
};
use crate::ItemRules;

/// The data the law reads from the player's own ARENA2, fed by the other thread's dfo-assets: a book's file, whose
/// price the law rolls here (`dfrandom::book_price_of_file`). With none, the JS's own fallback stands (the template's
/// price).
pub trait ArenaData {
    /// The BOOK file a book id names (books.js messageToBookFilename; the legacy id 10000 is asked as 5): its file name
    /// and its bytes, or `None` where it is not read.
    fn book_file(&self, _id: f64) -> Option<(&str, &[u8])> {
        None
    }
}

/// No ARENA2 read.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoArena;
impl ArenaData for NoArena {}

/// `has(o, k)`: set and not `null`.
fn has(item: &Item, k: &str) -> bool {
    item.has(k)
}

const N: fn(f64) -> Value = js::number;

/// The armour makes a piece may carry: leather, the two chains, the ten plates.
const ARMOR_MATERIALS: [f64; 13] = [
    0.0, 256.0, 259.0, 512.0, 513.0, 514.0, 515.0, 516.0, 517.0, 518.0, 519.0, 520.0, 521.0,
];
/// The poisons a foe's blade carries.
const LAW_POISON: (f64, f64) = (128.0, 135.0);
/// The people a foe may be (Mage to the City Watch's knight).
const HUMAN_SOUL: (f64, f64) = (128.0, 146.0);
/// The Soul Gem, and Azura's Star's place in the artifacts.
const SOUL_TRAP_TEMPLATE: f64 = 274.0;
const AZURAS_STAR: i32 = 9;
/// The skeleton key's world texture, an artifact's alone.
const SKELETON_KEY: (f64, f64) = (432.0, 20.0);
/// An artifact's index: `(i << 1) | 1`, i in 0..22.
const ARTIFACT_BITFIELD_MAX: f64 = 45.0;
/// The marks only a rolled tier carries.
const TIER_MARKS: [&str; 9] = [
    "legendary",
    "exalted",
    "reforged",
    "reforges",
    "honed",
    "imprint",
    "socket",
    "sockets",
    "cursed",
];

/// A row the item maker laid: it carries the catalogue's `enchantCost`.
fn is_maker_row(e: &Value) -> bool {
    field(Some(e), "enchantCost").is_some()
}

/// The item's first enchantment row no maker laid.
fn first_own_row(item: &Item) -> Option<&Value> {
    list(item.get("enchantments"))
        .iter()
        .find(|e| !is_maker_row(e))
}

/// `Math.ceil`.
fn ceil(x: f64) -> f64 {
    x.ceil()
}

/// A value's identity in a JS `Set`: primitives by value, objects each their own.
#[derive(Hash, PartialEq, Eq)]
enum SetKey {
    Str(String),
    Num(u64),
    Bool(bool),
    Null,
    Undefined,
    Object(usize),
}

fn set_key(v: Option<&Value>, at: usize) -> SetKey {
    match v {
        None => SetKey::Undefined,
        Some(Value::Null) => SetKey::Null,
        Some(Value::Bool(b)) => SetKey::Bool(*b),
        Some(Value::Number(n)) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            SetKey::Num(if x == 0.0 { 0 } else { x.to_bits() })
        }
        Some(Value::String(s)) => SetKey::Str(s.clone()),
        Some(_) => SetKey::Object(at),
    }
}

impl ItemRules {
    /// `templateGroups(i)` holds `group`: the groups a template may be minted in.
    fn in_template_groups(&self, item: &Item) -> bool {
        let (Some(g), Some(i)) = (item.group(), item.template_index()) else {
            return false;
        };
        self.book.template_groups(i as i64).iter().any(|x| x == g)
    }

    /// The law's `stacks(item, row)`: the pack's stacking law with no worn mark and no quest's, the row's own word,
    /// and the bandage under either setting.
    fn law_stacks(&self, item: &Item) -> bool {
        let d = LawData::get();
        let mut bare = item.clone();
        bare.0.shift_remove("equipSlot");
        bare.0.shift_remove("questItem");
        let row = self.book.law(item.template_index());
        self.is_stackable(&bare)
            || row.is_some_and(|r| r.ingredient() || r.stacks())
            || (item.in_group("UselessItems2") && item.template_index() == Some(d.consts.bandage))
    }

    /// `itemFindings(v, opts)`: the law's findings on one record, sorted, empty for one an honest client could have
    /// minted. `receiver` (the wire's door) skips the marks only a receiver writes.
    pub fn item_findings(&self, v: &Value, receiver: bool) -> Vec<&'static str> {
        self.findings(&js::law_value(v), receiver)
    }

    /// `item_findings` on a value already in law form.
    fn findings(&self, v: &Value, receiver: bool) -> Vec<&'static str> {
        let Some(item) = Item::from_value(v) else {
            return vec!["shape"];
        };
        let d = LawData::get();
        let c = &d.consts;
        let mut out: Vec<&'static str> = Vec::new();
        for (k, x) in &item.0 {
            if is_declared(k) && !x.is_null() && valid_item_field(k, x) == FieldCheck::Invalid {
                out.push("shape");
            }
        }
        let ti = item.get("templateIndex");
        if !is_int(ti) {
            return vec!["template"];
        }
        let t = item.template_index();
        if self.book.law(t).is_none() {
            return vec!["template"];
        }
        if !self.in_template_groups(&item) {
            out.push("group");
        }
        if has(&item, "material") {
            let m = item.get("material");
            if item.in_group("Weapons")
                && !(is_int(m)
                    && m.and_then(Value::as_f64)
                        .is_some_and(|m| (0.0..=9.0).contains(&m)))
            {
                out.push("material");
            }
            if item.in_group("Armor")
                && !m
                    .and_then(Value::as_f64)
                    .is_some_and(|m| ARMOR_MATERIALS.contains(&m))
            {
                out.push("material");
            }
        }
        if has(&item, "currentCondition")
            && has(&item, "maxCondition")
            && js::gt(item.get("currentCondition"), item.get("maxCondition"))
        {
            out.push("condition");
        }
        let one = Value::from(1);
        if has(&item, "stackCount") && js::gt(item.get("stackCount"), Some(&one)) {
            let max = if item.in_group("Currency") && t == Some(c.gold) {
                c.gold_int_max
            } else {
                c.stack_max
            };
            if js::gt(item.get("stackCount"), Some(&N(max))) || !self.law_stacks(&item) {
                out.push("stack");
            }
        }
        if let Some(v) = item.get("value") {
            if !v
                .as_f64()
                .is_some_and(|x| (0.0..=9_007_199_254_740_991.0).contains(&x))
            {
                out.push("value");
            }
        }
        let classic = has(&item, "typeDependentData");
        if has(&item, "flags") && item.get("flags").and_then(Value::as_f64) != Some(0.0) && !classic
        {
            out.push("flags");
        }
        if t == Some(c.letter) {
            if let Some(v) = item.num("value") {
                if v > if classic {
                    c.classic_value_max
                } else {
                    c.gold_int_max
                } {
                    out.push("value");
                }
            }
        }
        if has(&item, "timeForItemToDisappear")
            && js::gt(item.get("timeForItemToDisappear"), Some(&Value::from(0)))
            && !d.summoned.contains(&format!(
                "{}:{}",
                js::template_string(item.get("group")),
                js::template_string(ti)
            ))
        {
            out.push("summoned");
        }
        if has(&item, "poisonType") && item.get("poisonType").and_then(Value::as_f64) != Some(-1.0)
        {
            let p = item.get("poisonType");
            let lawful = item.in_group("Weapons")
                && js::ge(p, Some(&N(LAW_POISON.0)))
                && js::le(p, Some(&N(LAW_POISON.1)));
            if !lawful {
                out.push("poison");
            }
        }
        if has(&item, "trappedSoulType")
            && item.get("trappedSoulType").and_then(Value::as_f64) != Some(-1.0)
        {
            let b = item.get("artifactIndexBitfield");
            let star = item.is_true("artifact")
                && is_int(b)
                && (js::to_int32(js::to_number(b)) >> 1) == AZURAS_STAR;
            let holder = t == Some(SOUL_TRAP_TEMPLATE) || star;
            if !(holder && soul_lawful(item.get("trappedSoulType"))) {
                out.push("soul");
            }
        }
        if has(&item, "artifactIndexBitfield") {
            let b = item.get("artifactIndexBitfield");
            let x = js::to_number(b);
            if !item.is_true("artifact")
                || !is_int(b)
                || !(1.0..=ARTIFACT_BITFIELD_MAX).contains(&x)
                || (js::to_int32(x) & 1) != 1
            {
                out.push("artifact");
            }
        }
        if item.get("worldTextureArchive").and_then(Value::as_f64) == Some(SKELETON_KEY.0)
            && item.get("worldTextureRecord").and_then(Value::as_f64) == Some(SKELETON_KEY.1)
            && !item.is_true("artifact")
        {
            out.push("artifact");
        }
        if has(&item, "provenance") && !js::is_hex16(item.get("provenance")) {
            out.push("provenance");
        }
        if has(&item, "uid") && !js::is_hex16(item.get("uid")) {
            out.push("uid");
        }
        let q = item.get("quality").and_then(Value::as_f64);
        if has(&item, "quality") && !has(&item, "provenance") && q != Some(2.0) && q != Some(3.0) {
            out.push("crafted");
        }
        if (has(&item, "kitMetal") || item.is_true("fieldKit")) && t != Some(c.repair_kit) {
            out.push("crafted");
        }
        if has(&item, "hand") && !(item.in_group("Jewellery") && has(&item, "provenance")) {
            out.push("crafted");
        }
        if has(&item, "potent")
            && !(t == Some(c.glass_bottle)
                && item
                    .num("potent")
                    .is_some_and(|p| d.potent_shares.contains(&p)))
        {
            out.push("crafted");
        }
        let card = |v: &Value| v.as_str().is_some_and(|s| d.cards.contains(s));
        if has(&item, "card") && !(t == Some(c.iliac_card) && item.get("card").is_some_and(card)) {
            out.push("card");
        }
        if has(&item, "decks") {
            let ok = t == Some(c.card_binder)
                && match item.get("decks") {
                    Some(Value::Array(decks)) => {
                        decks.len() <= c.binder_decks_max
                            && decks.iter().all(|dk| match field(Some(dk), "cards") {
                                Some(Value::Array(cs)) => cs.iter().all(card),
                                _ => false,
                            })
                    }
                    _ => false,
                };
            if !ok {
                out.push("card");
            }
        }
        if (has(&item, "wagonKind") || has(&item, "wagonLook") || has(&item, "wagonEntry"))
            && t != Some(c.small_cart)
        {
            out.push("wagon");
        }
        if has(&item, "wagonKind") && item.str("wagonKind") != Some("cart") {
            let floor = d
                .wagons
                .get(&js::template_string(item.get("wagonKind")))
                .and_then(|w| w.floor)
                .unwrap_or(f64::INFINITY);
            if !(floor.is_finite() && js::ge(item.get("value"), Some(&N(floor)))) {
                out.push("wagon");
            }
        }
        let horse = t == Some(c.horse);
        if ["horseCoat", "horsePattern", "horseLegs", "horseSeed"]
            .iter()
            .any(|k| has(&item, k))
            && !horse
        {
            out.push("horse");
        }
        let dragon = t == Some(c.dragon_mount);
        if ["horseBond", "horseFed"].iter().any(|k| has(&item, k)) && !horse && !dragon {
            out.push("horse");
        }
        if (has(&item, "dragonId") || has(&item, "dragonLook")) && !dragon {
            out.push("dragon");
        }
        if dragon && !dragon_well_formed(&item) {
            out.push("dragon");
        }
        if has(&item, "stonesPaid")
            && !(item.is_true("bound")
                && item
                    .num("stonesPaid")
                    .is_some_and(|s| d.broker_stones.contains(&s)))
        {
            out.push("bound");
        }
        out.extend(self.tier_findings(&item));
        out.extend(self.sigil_findings(&item));
        out.extend(self.enchantment_findings(&item));
        if !receiver && has(&item, "equipSlot") && js::gt(item.get("stackCount"), Some(&one)) {
            out.push("stack");
        }
        let mut set: Vec<&'static str> = out
            .into_iter()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        set.sort_unstable();
        set
    }

    /// The ladder's findings: a tier only where a door rolls one, its lines its tier's, a record's its record's.
    fn tier_findings(&self, item: &Item) -> Vec<&'static str> {
        let d = LawData::get();
        let mut out = Vec::new();
        let tier = item.get("rarity");
        let tier_s = tier.and_then(Value::as_str);
        let lines = list(item.get("affixes"));
        if tier_s == Some("aetheric") {
            return self.aetheric_findings(item);
        }
        if tier_s == Some("gilded") || has(item, "gilded") {
            return if valid_gilded_marks(item) {
                vec![]
            } else {
                vec!["gilded"]
            };
        }
        if has(item, "aetheric") {
            return vec!["aetheric"];
        }
        if matches!(tier, None | Some(Value::Null)) {
            if !lines.is_empty() || TIER_MARKS.iter().any(|k| has(item, k)) {
                out.push("rarity");
            }
            return out;
        }
        let Some(tier) = tier_s.filter(|t| d.rolled_tiers.iter().any(|x| x == t)) else {
            return vec!["rarity"];
        };
        let tier_group = item.group().is_some_and(|g| {
            matches!(g, "Weapons" | "Armor" | "Jewellery")
                || d.clothing_groups.iter().any(|c| c == g)
        });
        if !tier_group
            || item.is_true("artifact")
            || item.is_true("magic")
            || item.is_true("questItem")
        {
            return vec!["rarity"];
        }
        if item.in_group("Weapons") && self.is_ammunition(item) && tier != "magic" {
            return vec!["rarity"];
        }
        let own: Vec<(usize, &Value)> = lines
            .iter()
            .enumerate()
            .filter(|(_, a)| !is_gem_line(a))
            .collect();
        let gems = lines.iter().filter(|a| is_gem_line(a)).count();
        if gems > 0 && !lines.last().is_some_and(is_gem_line) {
            out.push("affixes");
        }
        for (_, a) in &own {
            let a = Some(*a);
            let kind = d.kind(field(a, "id"));
            let group_ok = kind.is_some_and(|k| {
                item.group()
                    .is_some_and(|g| k.groups.iter().any(|x| x == g))
            });
            if !valid_affix(a) || !group_ok {
                out.push("affixes");
                continue;
            }
            if let Some(params) = self.kind_params(field(a, "id"), item) {
                if !includes(&params, field(a, "param")) {
                    out.push("affixes");
                }
            }
        }
        let keys: HashSet<SetKey> = own
            .iter()
            .map(|(i, a)| {
                let id = field(Some(a), "id");
                if d.kind(id).is_some_and(|k| k.params.is_some()) {
                    SetKey::Str(format!(
                        "{}:{}",
                        js::template_string(id),
                        js::template_string(field(Some(a), "param"))
                    ))
                } else {
                    set_key(id, *i)
                }
            })
            .collect();
        if keys.len() != own.len() {
            out.push("affixes");
        }
        let is_tech = |a: &Value| d.kind(field(Some(a), "id")).is_some_and(|k| k.technique);
        let is_proc = |a: &Value| d.kind(field(Some(a), "id")).is_some_and(|k| k.proc);
        let techs: Vec<(usize, &Value)> = own.iter().copied().filter(|(_, a)| is_tech(a)).collect();
        if techs.len() > 1 || (techs.len() == 1 && own.last().map(|(i, _)| *i) != Some(techs[0].0))
        {
            out.push("affixes");
        }
        let body: Vec<&Value> = own
            .iter()
            .filter(|(_, a)| !is_tech(a))
            .map(|(_, a)| *a)
            .collect();
        if !valid_curse(item) {
            out.push("curse");
        }
        if !self.valid_socket(item) {
            out.push("socket");
        }
        if !self.valid_imprint(item) {
            out.push("imprint");
        }
        if (has(item, "socket") || has(item, "sockets"))
            && (has(item, "provenance") || item.is_true("bound"))
        {
            out.push("socket");
        }
        let procs = body.iter().filter(|a| is_proc(a)).count();
        let numbers = body.len() - procs;
        if tier == "magic" || tier == "rare" {
            let [lo, hi] = d.affix_counts.get(tier).copied().unwrap_or([f64::NAN; 2]);
            let extra = if tier == "rare" { 1.0 } else { 0.0 };
            let n = numbers as f64;
            if n < lo || n > hi + extra || procs > 1 {
                out.push("affixes");
            }
            for (_, a) in &own {
                if let Some([b0, b1]) = d.band(field(Some(a), "id"), tier) {
                    let v = field(Some(a), "value");
                    if !(js::ge(v, Some(&N(b0))) && js::le(v, Some(&N(b1)))) {
                        out.push("affixes");
                    }
                }
            }
            if has(item, "legendary") || item.is_true("exalted") {
                out.push("rarity");
            }
            if has(item, "reforged") && !js::lt(item.get("reforged"), Some(&N(own.len() as f64))) {
                out.push("reforged");
            }
            if tier == "rare" {
                let flavours = item
                    .group()
                    .and_then(|g| d.rare_flavours.get(g))
                    .or_else(|| d.rare_flavours.get("Jewellery"));
                let first = first_own_row(item);
                let fits = js::truthy(first)
                    && flavours.is_some_and(|fl| {
                        fl.iter().any(|f| {
                            field(first, "type").and_then(Value::as_f64) == Some(f.kind)
                                && field(first, "param").and_then(Value::as_f64) == Some(f.param)
                        })
                    });
                if !fits {
                    out.push("enchantments");
                }
            }
            return out;
        }
        if item.str("rarity") == Some("legendary")
            && !item.truthy("legendary")
            && item.get("provenance").is_some_and(Value::is_string)
        {
            out.extend(self.master_findings(item, &body, procs, techs.len(), gems));
            return out;
        }
        let Some(rec) = d.legendary(item.get("legendary")) else {
            out.push("legendary");
            return out;
        };
        if !self.legendaries_for(item).iter().any(|l| l.id == rec.id) {
            out.push("legendary");
            return out;
        }
        let sig = &rec.affixes;
        if body.len() < sig.len() {
            out.push("legendary");
            return out;
        }
        if let Some([b0, b1]) = d.band(Some(&Value::from("technique")), "legendary") {
            for (_, a) in &techs {
                let v = field(Some(a), "value");
                if !(js::ge(v, Some(&N(b0))) && js::le(v, Some(&N(b1)))) {
                    out.push("affixes");
                }
            }
        }
        for (a, w) in body.iter().zip(sig) {
            let (a, w) = (Some(*a), Some(w));
            if !js::strict_eq(field(a, "id"), field(w, "id"))
                || !js::strict_eq(
                    Some(or_null(field(a, "param"))),
                    Some(or_null(field(w, "param"))),
                )
                || !(js::ge(field(a, "value"), Some(&one()))
                    && js::le(field(a, "value"), field(w, "value")))
            {
                out.push("legendary");
            }
        }
        let extra = &body[sig.len()..];
        if extra.len() > 1 {
            out.push("affixes");
        }
        if extra.len() == 1 {
            let a = Some(extra[0]);
            let band = d.band(field(a, "id"), "legendary");
            let on_record = sig.iter().any(|w| {
                js::strict_eq(field(Some(w), "id"), field(a, "id"))
                    && js::strict_eq(
                        Some(or_null(field(Some(w), "param"))),
                        Some(or_null(field(a, "param"))),
                    )
            });
            let v = field(a, "value");
            let off = match band {
                None => true,
                Some([b0, b1]) => {
                    js::lt(v, Some(&N(ceil((b0 + b1) / 2.0)))) || js::gt(v, Some(&N(b1)))
                }
            };
            if off || on_record {
                out.push("affixes");
            }
            if !item.is_true("exalted") && is_proc(extra[0]) {
                out.push(if is_cursed(item) { "curse" } else { "affixes" });
            }
        } else if item.is_true("exalted") || is_cursed(item) {
            out.push("affixes");
        }
        if item.is_true("exalted") && is_cursed(item) {
            out.push("curse");
        }
        if has(item, "reforged")
            && !(item.is_true("exalted")
                && item.get("reforged").and_then(Value::as_f64) == Some(sig.len() as f64))
        {
            out.push("reforged");
        }
        if has(item, "reforges") && !item.is_true("exalted") {
            out.push("reforged");
        }
        if has(item, "honed") && !item.is_true("exalted") {
            out.push("honed");
        }
        let first = first_own_row(item);
        let want = rec.enchantment;
        let same = |k: &str, w: Option<f64>| match (field(first, k), w) {
            (None, None) => true,
            (Some(x), Some(w)) => x.as_f64() == Some(w),
            _ => false,
        };
        if !js::truthy(first)
            || !same("type", want.map(|w| w.kind))
            || !same("param", want.map(|w| w.param))
        {
            out.push("enchantments");
        }
        out
    }

    /// A Master's work: a Masterwork's three chosen lines, one that does something at most, each in the Legendary band,
    /// and none of a roll's marks or rows.
    fn master_findings(
        &self,
        item: &Item,
        body: &[&Value],
        procs: usize,
        techs: usize,
        gems: usize,
    ) -> Vec<&'static str> {
        let d = LawData::get();
        let c = &d.consts;
        let mut out = Vec::new();
        if item.get("quality").and_then(Value::as_f64) != Some(c.masterwork)
            || body.len() != c.master_lines
            || procs > c.master_procs_max
            || techs > 0
            || gems > 0
        {
            out.push("legendary");
        }
        for a in body {
            let ok = d
                .band(field(Some(a), "id"), "legendary")
                .is_some_and(|[b0, b1]| {
                    let v = field(Some(a), "value");
                    js::ge(v, Some(&N(b0))) && js::le(v, Some(&N(b1)))
                });
            if !ok {
                out.push("affixes");
            }
        }
        if item.is_true("exalted")
            || is_cursed(item)
            || ["reforged", "reforges", "honed"]
                .iter()
                .any(|k| has(item, k))
        {
            out.push("legendary");
        }
        if !list(item.get("enchantments")).is_empty() {
            out.push("enchantments");
        }
        out
    }

    /// An Aetheric piece: its record minted whole, none of a roll's marks, and no rows but the maker's on a record the
    /// maker took before its refusal.
    fn aetheric_findings(&self, item: &Item) -> Vec<&'static str> {
        let d = LawData::get();
        let mut copy = item.clone();
        if !self.valid_set_marks(&mut copy) {
            return vec!["aetheric"];
        }
        let rows = list(item.get("enchantments"));
        let era = item
            .str("aetheric")
            .is_some_and(|id| d.maker_era_aetheric.contains(id));
        let kept = era && rows.iter().all(is_maker_row);
        if TIER_MARKS.iter().any(|k| has(item, k)) || (!rows.is_empty() && !kept) {
            return vec!["aetheric"];
        }
        vec![]
    }

    /// A sigil only as the win, the Broker or a record stamps one.
    fn sigil_findings(&self, item: &Item) -> Vec<&'static str> {
        let d = LawData::get();
        let s = item.get("sigil");
        if matches!(s, None | Some(Value::Null)) {
            return vec![];
        }
        if !valid_sigil(s) {
            return vec!["sigil"];
        }
        if item.str("rarity") == Some("aetheric") {
            return vec![];
        }
        let kind = self.set_piece_kind(item);
        if kind.is_none()
            || item.is_true("artifact")
            || item.is_true("questItem")
            || item.str("rarity") == Some("gilded")
            || has(item, "provenance")
        {
            return vec!["sigil"];
        }
        let tier = rarity_of(item);
        let Some([_, top]) = d.sigil_bands.get(&tier).copied() else {
            return vec!["sigil"];
        };
        if let Some(p) = field(s, "power") {
            let p = p.as_f64().unwrap_or(f64::NAN);
            if kind != Some("weapon") || p < sigil_floor(&tier, field(s, "party")) || p > top {
                return vec!["sigil"];
            }
        }
        if let Some(set) = field(s, "set") {
            let id = set.as_str().unwrap_or("");
            if !d.world_set_ids.iter().any(|x| x == id) || d.aetheric_sets.iter().any(|x| x == id) {
                return vec!["sigil"];
            }
        }
        vec![]
    }

    /// The enchantments' findings: rows the catalogue knows, an artifact's effect on an artifact alone, DFU's own magic
    /// by its table, a found piece's few rows, and the maker's rows within the maker's law.
    fn enchantment_findings(&self, item: &Item) -> Vec<&'static str> {
        let d = LawData::get();
        let none = d.t("None");
        let special = d.t("SpecialArtifactEffect");
        let mut out = Vec::new();
        if !list(item.get("customEnchantments")).is_empty() {
            out.push("enchantments");
        }
        let rows = list(item.get("enchantments"));
        if rows.is_empty() {
            if item.is_true("artifact") {
                out.push("artifact");
            } else if item.is_true("magic") {
                out.push("enchantments");
            }
            return out;
        }
        if rows.len() > d.max_enchantments + 1 {
            out.push("enchantments");
            return out;
        }
        for e in rows {
            if !matches!(e, Value::Object(_) | Value::Array(_)) {
                out.push("enchantments");
                return out;
            }
            let (ty, p) = (field(Some(e), "type"), field(Some(e), "param"));
            if !(js::ge(ty, Some(&N(none))) && js::le(ty, Some(&N(special))))
                || !(js::ge(p, Some(&N(-128.0))) && js::le(p, Some(&N(127.0))))
            {
                out.push("enchantments");
                return out;
            }
            if ty.and_then(Value::as_f64) == Some(special) && !item.is_true("artifact") {
                out.push("artifact");
                return out;
            }
        }
        let maker: Vec<&Value> = rows.iter().filter(|e| is_maker_row(e)).collect();
        let found: Vec<&Value> = rows.iter().filter(|e| !is_maker_row(e)).collect();
        let classic = rows.len() == 10
            && rows
                .iter()
                .any(|e| field(Some(e), "type").and_then(Value::as_f64) == Some(none));
        if item.is_true("artifact") {
            out.extend(self.artifact_findings(item, &found));
        } else if item.is_true("magic") {
            let live: Vec<&&Value> = found
                .iter()
                .filter(|e| field(Some(e), "type").and_then(Value::as_f64) != Some(none))
                .collect();
            let ok = live.len() == 1
                && field(Some(live[0]), "type")
                    .and_then(Value::as_f64)
                    .is_some_and(|t| d.regular_magic_types.contains(&t));
            if !ok {
                out.push("enchantments");
            }
        } else if !classic {
            let tier = item.str("rarity");
            let expected = usize::from(matches!(tier, Some("rare" | "legendary")))
                + usize::from(is_cursed(item));
            if found.len() > expected {
                out.push("enchantments");
            }
        }
        if !maker.is_empty() {
            out.extend(self.maker_findings(item, rows, &maker));
        }
        out
    }

    /// An artifact: its index, its record's template, its record's rows' kinds.
    fn artifact_findings(&self, item: &Item, found: &[&Value]) -> Vec<&'static str> {
        let d = LawData::get();
        let none = d.t("None");
        let b = item.get("artifactIndexBitfield");
        let rec = if is_int(b) && js::to_int32(js::to_number(b)) & 1 == 1 {
            usize::try_from(js::to_int32(js::to_number(b)) >> 1)
                .ok()
                .and_then(|i| d.artifacts.get(i))
        } else {
            None
        };
        let Some(rec) = rec else {
            return vec!["artifact"];
        };
        let ti = crate::loot::ITEM_GROUP_NAME_BY_CLASS
            .get(rec.group as usize)
            .and_then(|g| self.book.template_for(g, rec.index))
            .map(|t| t.index as f64);
        if item.get("templateIndex").and_then(Value::as_f64) != ti || ti.is_none() {
            return vec!["artifact"];
        }
        let mut left = rec.types.clone();
        for e in found {
            let ty = field(Some(e), "type").and_then(Value::as_f64);
            if ty == Some(none) {
                continue;
            }
            match left.iter().position(|t| Some(*t) == ty) {
                Some(i) => {
                    left.remove(i);
                }
                None => return vec!["artifact"],
            }
        }
        vec![]
    }

    /// The item maker's own law over the rows it laid.
    fn maker_findings(&self, item: &Item, rows: &[Value], maker: &[&Value]) -> Vec<&'static str> {
        const REFUSED: &[&str] = &["enchantments"];
        let d = LawData::get();
        let group_ok = item.group().is_some_and(|g| {
            matches!(g, "Weapons" | "Armor" | "Gems" | "Jewellery")
                || d.clothing_groups.iter().any(|c| c == g)
        });
        if !group_ok || (item.in_group("Weapons") && item.template_index() == Some(d.consts.arrow))
        {
            return REFUSED.to_vec();
        }
        if item.str("rarity") == Some("aetheric")
            && !item
                .get("aetheric")
                .and_then(Value::as_str)
                .is_some_and(|id| d.maker_era_aetheric.contains(id))
        {
            return REFUSED.to_vec();
        }
        struct Chosen<'a> {
            key: &'a str,
            param: Option<&'a Value>,
            cost: f64,
        }
        let mut chosen: Vec<Chosen> = Vec::new();
        let mut forced: Vec<(String, Vec<String>)> = Vec::new();
        for e in maker {
            let Some(key) = d.type_key(field(Some(e), "type")) else {
                return REFUSED.to_vec();
            };
            let param = field(Some(e), "param");
            let Some(cost) = enchantment_cost(key, param) else {
                return REFUSED.to_vec();
            };
            match field(Some(e), "parentEnchantment") {
                Some(Value::String(p)) if !p.is_empty() => {
                    let got = format!("{key}:{}", js::template_string(param));
                    match forced.iter_mut().find(|(k, _)| k == p) {
                        Some((_, l)) => l.push(got),
                        None => forced.push((p.clone(), vec![got])),
                    }
                }
                _ => chosen.push(Chosen { key, param, cost }),
            }
        }
        for (parent, mut got) in forced {
            let Some(p) = parent.strip_prefix("SoulBound:").filter(|p| {
                let digits = p.strip_prefix('-').unwrap_or(p);
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            }) else {
                return REFUSED.to_vec();
            };
            let p = js::string_to_number(p);
            if !chosen
                .iter()
                .any(|c| c.key == "SoulBound" && c.param.and_then(Value::as_f64) == Some(p))
            {
                return REFUSED.to_vec();
            }
            let mut want = soul_forced(p).unwrap_or_default();
            want.sort_by_key(|a| js::units(a));
            got.sort_by_key(|a| js::units(a));
            if want.join("|") != got.join("|") {
                return REFUSED.to_vec();
            }
        }
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for c in &chosen {
            if has_maker_flag(c.key, "WeaponOnly") && !item.in_group("Weapons") {
                return REFUSED.to_vec();
            }
            let many = has_maker_flag(c.key, "AllowMultiplePrimaryInstances")
                || has_maker_flag(c.key, "AllowMultipleSecondaryInstances");
            let n = match counts.iter_mut().find(|(k, _)| *k == c.key) {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    counts.push((c.key, 1));
                    1
                }
            };
            if n > 1 && !many {
                return REFUSED.to_vec();
            }
            if let Some(ex) = d.exclusions.get(c.key) {
                if ex.pairs.iter().any(|o| chosen.iter().any(|x| x.key == o)) {
                    return REFUSED.to_vec();
                }
                if ex.same_param.iter().any(|o| {
                    chosen
                        .iter()
                        .any(|x| x.key == o && js::strict_eq(x.param, c.param))
                }) {
                    return REFUSED.to_vec();
                }
            }
        }
        let mut cost: f64 = chosen.iter().map(|c| c.cost).sum();
        if crafted_jewel_recipe(item).is_some() {
            for e in rows.iter().filter(|e| !is_maker_row(e)) {
                let Some(key) = d.type_key(field(Some(e), "type")) else {
                    return REFUSED.to_vec();
                };
                let Some(c) = enchantment_cost(key, field(Some(e), "param")) else {
                    return REFUSED.to_vec();
                };
                cost += c;
            }
        }
        if cost > self.item_enchantment_power(item) {
            return REFUSED.to_vec();
        }
        vec![]
    }

    /// `wagonPriceOf(item)`: a marked wagon's own price, or 0.
    fn wagon_price_of(&self, item: &Item) -> f64 {
        let d = LawData::get();
        if item.template_index() != Some(d.consts.small_cart) {
            return 0.0;
        }
        item.str("wagonKind")
            .and_then(|k| d.wagons.get(k))
            .map_or(0.0, |w| w.value)
    }

    /// The lines' worth of the valid ones (`affixesWorth(affixes.filter(validAffix), item)`).
    fn valid_lines_worth(&self, item: &Item) -> f64 {
        let lines: Vec<&Value> = list(item.get("affixes"))
            .iter()
            .filter(|a| valid_affix(Some(a)))
            .collect();
        affixes_worth(&lines, item)
    }

    /// `worthCeiling(item)`: a generous ceiling on an honest price - the base four times over, the lines', a Rare's and
    /// an Exalted's worth, an Aetheric's or a Gilded's, and a margin (DFU's own magic the margin's tenfold).
    pub fn worth_ceiling(&self, v: &Value) -> f64 {
        let d = LawData::get();
        let Some(item) = Item::from_value(v) else {
            return 0.0;
        };
        if !is_int(item.get("templateIndex")) || self.book.law(item.template_index()).is_none() {
            return 0.0;
        }
        let base = js::max(self.item_base_value(&item), self.wagon_price_of(&item)) * 4.0;
        let lines = self.valid_lines_worth(&item);
        let legacy = if item.is_true("magic") || item.is_true("artifact") {
            d.consts.worth_margin * 10.0
        } else {
            0.0
        };
        let aetheric = if d.aetheric_by_id(item.get("aetheric")).is_some() {
            d.aetheric_worth
        } else {
            0.0
        };
        let gilded = if has(&item, "gilded") {
            d.gilded_worth
        } else {
            0.0
        };
        base + lines
            + d.rare_enchant_worth
            + d.exalted_worth
            + aetheric
            + gilded
            + d.consts.worth_margin
            + legacy
    }

    /// `itemWorth(item)`: its price, never past its ceiling and never under its base and lines, times its stack.
    pub fn item_worth(&self, v: &Value) -> f64 {
        let Some(item) = Item::from_value(v) else {
            return 0.0;
        };
        if !is_int(item.get("templateIndex")) || self.book.law(item.template_index()).is_none() {
            return 0.0;
        }
        let value = item
            .num("value")
            .filter(|x| x.is_finite() && *x > 0.0)
            .unwrap_or(0.0);
        let stack = item
            .num("stackCount")
            .filter(|x| x.is_finite() && x.fract() == 0.0 && *x > 1.0)
            .unwrap_or(1.0);
        let floor = self.item_base_value(&item) + self.valid_lines_worth(&item);
        js::max(js::min(value, self.worth_ceiling(v)), floor) * stack
    }

    /// `wireFloorOf(item)`: what the port mints the piece at - a book at its file's price, a potion recipe at its
    /// potion's, anything else at its base value.
    pub fn wire_floor(&self, item: &Item, arena: &dyn ArenaData) -> f64 {
        let d = LawData::get();
        let t = item.template_index();
        if item.in_group("Books") && t == Some(d.consts.book) {
            return book_file_price(item.get("message"), arena).unwrap_or_else(|| {
                self.book
                    .by_index(d.consts.book)
                    .map_or(0.0, |r| r.base_price)
            });
        }
        if item.in_group("MiscItems")
            && t == Some(d.consts.potion_recipe)
            && item.has("potionRecipeKey")
        {
            let key = item.get("potionRecipeKey").and_then(Value::as_f64);
            let price = d
                .potion_prices
                .iter()
                .find(|(k, _)| Some(*k) == key)
                .and_then(|(_, p)| *p);
            return price.unwrap_or_else(|| self.item_base_value(item));
        }
        self.item_base_value(item)
    }

    /// `wireLootItem(v)`: one record off the wire, clamped to a copy - or `None` when its shape is not one this port
    /// mints (a template it has not, a field not its kind, a mark that disagrees with its item, a stack out of bounds).
    /// Its value is floored at what the port mints it at, and the receiver's own marks are taken off.
    /// Its strings are in law form (`js::law_form`): write it out with `js::stringify`, not serde.
    pub fn wire_loot_item(&self, v: &Value, arena: &dyn ArenaData) -> Option<Item> {
        let d = LawData::get();
        let Value::Object(m) = v else { return None };
        let ti = m.get("templateIndex").filter(|x| !x.is_null())?;
        if valid_item_field("templateIndex", ti) == FieldCheck::Invalid {
            return None;
        }
        self.book.of(ti.as_f64())?;
        let Some(Value::Object(out)) = clamp_loot_value(v, 0) else {
            return None;
        };
        let mut out = Item(out);
        let keys: Vec<String> = out.0.keys().cloned().collect();
        for k in keys {
            if !is_declared(&k) {
                continue;
            }
            match valid_item_field(&k, &out.0[&k]) {
                FieldCheck::Invalid => return None,
                FieldCheck::Cut(s) => out.set(&k, Value::String(s)),
                FieldCheck::Keep => {}
            }
        }
        if !self.valid_set_marks(&mut out)
            || !valid_gilded_marks(&out)
            || !self.valid_imprint(&out)
            || !valid_curse(&out)
            || !self.valid_socket(&out)
        {
            return None;
        }
        let value = out.num("value").filter(|x| x.is_finite()).unwrap_or(0.0);
        let floor = self.wire_floor(&out, arena);
        out.set_num("value", js::max(value, floor));
        if let Some(n) = out.get("stackCount") {
            let ok = n.as_f64().is_some_and(|n| {
                n.is_finite() && n.fract() == 0.0 && n >= 1.0 && n <= d.consts.stack_max
            });
            if !ok {
                return None;
            }
        }
        for k in &d.receiver_marks {
            out.0.shift_remove(k);
        }
        Some(out)
    }

    /// `lawRefuses(it)`: the law's word on a clamped record, read as the receiver reads it.
    pub fn law_refuses(&self, item: &Item) -> bool {
        !self.findings(&item.to_value(), true).is_empty()
    }

    /// `lawPriced(it)`: a price never past the law's ceiling (nor under the wire's floor), but where the value is no price.
    pub fn law_priced(&self, mut item: Item, arena: &dyn ArenaData) -> Item {
        let d = LawData::get();
        let t = item.template_index();
        let identity = t.is_some_and(|t| d.value_is_identity.contains(&t) || d.boats.contains(&t));
        if !identity {
            let ceiling = js::max(
                self.worth_ceiling(&item.to_value()),
                self.wire_floor(&item, arena),
            );
            let value = match item.get("value") {
                Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
                _ => f64::NAN,
            };
            item.set_num("value", js::min(value, ceiling));
        }
        item
    }

    /// `validLootItem(v)`: a record off the wire the shape and the law take, at its law's price.
    pub fn valid_loot_item(&self, v: &Value, arena: &dyn ArenaData) -> Option<Item> {
        let out = self.wire_loot_item(v, arena)?;
        (!self.law_refuses(&out)).then(|| self.law_priced(out, arena))
    }

    /// `validLootList(v)`: a container's whole list - `None` when the list is not one (too long, or a record of no shape
    /// this build reads); a piece the law refuses is left out, the rest kept.
    pub fn valid_loot_list(&self, v: &Value, arena: &dyn ArenaData) -> Option<Vec<Item>> {
        let Value::Array(list) = v else { return None };
        if list.len() > LawData::get().consts.list_max {
            return None;
        }
        let mut out = Vec::new();
        for e in list {
            let it = self.wire_loot_item(e, arena)?;
            if !self.law_refuses(&it) {
                out.push(self.law_priced(it, arena));
            }
        }
        Some(out)
    }
}

/// `1` as a JSON value.
fn one() -> Value {
    Value::from(1)
}

/// `bookFilePrice(id)`: a port book's own header price, else the price of the file the id names (books.js setBookPrice
/// keeps a positive one, whole).
fn book_file_price(id: Option<&Value>, arena: &dyn ArenaData) -> Option<f64> {
    let id = id?.as_f64()?;
    if let Some((_, p)) = LawData::get().port_books.iter().find(|(k, _)| *k == id) {
        return *p;
    }
    let key = if id == 10000.0 { 5.0 } else { id };
    let (name, bytes) = arena.book_file(key)?;
    book_price_of_file(name, bytes)
        .filter(|p| *p > 0)
        .map(|p| p as f64)
}

/// `soulLawful(v)`: a monster's soul, a person's, or one of the mod's fifty.
fn soul_lawful(v: Option<&Value>) -> bool {
    let d = LawData::get();
    if !is_int(v) {
        return false;
    }
    let x = v.and_then(Value::as_f64).unwrap_or(f64::NAN);
    (x >= 0.0 && x < d.soul_count)
        || (HUMAN_SOUL.0..=HUMAN_SOUL.1).contains(&x)
        || d.dex_enemy_ids.contains(&(x as i64))
}

/// `dragonMountWellFormed(item)`: a tame's id (`dg` and sixteen hex) and its look the Aetherbright's or none.
fn dragon_well_formed(item: &Item) -> bool {
    let id_ok = item.str("dragonId").is_some_and(|s| {
        s.len() == 18
            && s.starts_with("dg")
            && s[2..]
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    });
    let look = item.get("dragonLook");
    id_ok && (look.is_none() || look.and_then(Value::as_f64) == Some(1.0))
}

/// `clampLootValue(v, depth)`: a bounded copy - strings cut, numbers finite, lists and plain objects of bounded size
/// and depth; `None` where the value is not one (`undefined`). An object's field that is not one is dropped. The copy's
/// strings are in law form (`js::law_form`).
pub fn clamp_loot_value(v: &Value, depth: usize) -> Option<Value> {
    clamp(&js::law_value(v), depth)
}

fn clamp(v: &Value, depth: usize) -> Option<Value> {
    let c = &LawData::get().consts;
    match v {
        Value::Null | Value::Bool(_) => Some(v.clone()),
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()).map(|_| v.clone()),
        Value::String(s) => Some(if js::utf16_len(s) > c.str_max {
            Value::String(js::slice_units(s, c.str_max))
        } else {
            v.clone()
        }),
        _ if depth >= c.depth_max => None,
        Value::Array(a) => {
            if a.len() > c.list_max {
                return None;
            }
            a.iter()
                .map(|e| clamp(e, depth + 1))
                .collect::<Option<Vec<_>>>()
                .map(Value::Array)
        }
        Value::Object(m) => {
            if m.len() > c.keys_max {
                return None;
            }
            let mut out = Map::new();
            for k in js::js_key_order(m) {
                if k.is_empty() || js::utf16_len(k) > c.str_max || k == "__proto__" {
                    return None;
                }
                if let Some(x) = clamp(&m[k], depth + 1) {
                    out.insert(k.clone(), x);
                }
            }
            Some(Value::Object(out))
        }
    }
}

/// The item law as the game server's wire asks it (`dfo_wire::gs::room::ItemLaw`): `validLootList([record])` - no item
/// this build reads, an item the law refuses, or an item.
pub struct WireLaw<'a> {
    pub rules: &'a ItemRules,
    pub arena: &'a dyn ArenaData,
}

impl dfo_wire::gs::room::ItemLaw for WireLaw<'_> {
    fn judge(&self, record: &Value) -> dfo_wire::gs::room::ItemVerdict {
        use dfo_wire::gs::room::ItemVerdict;
        match self.rules.wire_loot_item(record, self.arena) {
            None => ItemVerdict::NotAnItem,
            Some(it) if self.rules.law_refuses(&it) => ItemVerdict::Refused,
            Some(_) => ItemVerdict::Item,
        }
    }
}
