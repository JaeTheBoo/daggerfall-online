//! `src/systems/smithItems.js`, the mint and the temper: one piece of a craft's answer minted as the pack holds it
//! (a kit, arrows, furniture, a weapon, a garment, a piece of jewellery or of armour, its quality's condition, weight
//! and roll laid on, a Master's work's lines), a market piece at its wear, whether a piece is still what its record
//! mints, whether a piece is of a recipe, and the temper and the Reforge with Essence laid on the pack's piece.
//! A tool is minted as Foraging mints it (src/systems/foraging/foragingInstall.js createForagingItem) and a dish as the cook's (src/systems/cookItems.js
//! mintDish).

use dfo_items::{js, Item};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::affix::RollOpts;
use dfo_loot::rarity::data::Flavour;
use dfo_loot::rarity::Ladder;
use serde_json::{json, Value};

use crate::net::master_law::master_lines_of_record;
use crate::net::product_record::{read_product_record, MINT_V_ARMOR_LEAN, MINT_V_JEWEL_KIN, MINT_V_LAST_PASS};
use crate::net::product_record::{MINT_V_LINES, MINT_V_MASTER};
use crate::net::recipe_law::{jewel_hand_ok, recipe_by_id, MASTERWORK, QUALITY_EFFECTS};
use crate::net::temper_law::{piece_quality, reforge_essence, temper_refusal, temper_step};
use crate::systems::smith_items::{METALS, REPAIR_KIT_TEMPLATE};

/// `TOOL_LIFE`: a tool's life by its quality.
const TOOL_LIFE: [f64; 5] = [37.0, 50.0, 57.0, 65.0, 65.0];

/// `INGOT_MATERIAL`: an ingot's DFU material.
fn ingot_material(key: &str) -> Option<usize> {
    Some(match key {
        "ingot:iron" => 0,
        "ingot:steel" => 1,
        "ingot:silver" => 2,
        "ingot:moonstone" => 3,
        "ingot:dwarven" => 4,
        "ingot:mithril" => 5,
        "ingot:adamantium" => 6,
        "ingot:ebony" | "ingot:warforged" => 7,
        "ingot:orichalcum" => 8,
        "ingot:daedric" => 9,
        _ => return None,
    })
}

/// `PROVENANCE_RE`: sixteen lowercase hex digits.
fn provenance_ok(p: &str) -> bool {
    p.len() == 16 && p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn safe_int(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.trunc() == x && x.abs() <= 9007199254740991.0)
}

/// One piece of a craft's answer: `{ recipe, quality, seed, maker, marked, dye, hand, version, lines }` as the JS
/// destructures it (absent fields their defaults: `Value::Null`, `marked` false, `version` 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub recipe: Value,
    pub quality: Value,
    pub seed: Value,
    pub maker: Value,
    pub marked: bool,
    pub dye: Value,
    pub hand: Value,
    pub version: Value,
    pub lines: Value,
}

impl Made {
    /// The record as the JS reads it from an object.
    pub fn of(v: &Value) -> Made {
        let g = |k: &str| v.get(k).cloned().unwrap_or(Value::Null);
        Made {
            recipe: g("recipe"),
            quality: g("quality"),
            seed: g("seed"),
            maker: g("maker"),
            marked: v.get("marked") == Some(&Value::Bool(true)),
            dye: g("dye"),
            hand: g("hand"),
            version: v.get("version").filter(|x| !x.is_null()).cloned().unwrap_or(json!(0)),
            lines: g("lines"),
        }
    }
}

/// The mint's tables: the generator (templates, weapons and armour of a material) and the ladder (the quality's roll).
pub struct Smith<'a> {
    pub gen: &'a Gen,
    pub ladder: &'a Ladder<'a>,
}

fn plain(group: &str, ti: f64) -> Item {
    let mut it = Item::default();
    it.set("group", group.into());
    it.set_num("templateIndex", ti);
    for k in ["material", "flags", "variant", "message"] {
        it.set_num(k, 0.0);
    }
    it.set_num("stackCount", 1.0);
    it
}

fn num(r: &Value, k: &str) -> f64 {
    r.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

impl Smith<'_> {
    fn minted(&self, it: Item) -> Item {
        let mut it = self.gen.set_item_fields(&it);
        self.gen.rules.mint_condition(&mut it);
        it
    }

    fn template(&self, ti: f64) -> Option<&dfo_items::templates::Template> {
        self.gen.rules.book.by_index(ti)
    }

    /// `garmentItem(r, seed, dye)`: the template in its group, its variant the seed's, its dye the record's.
    pub fn garment_item(&self, r: &Value, seed: f64, dye: &Value) -> Item {
        let ti = num(r, "templateIndex");
        let variants = dfo_motor::jsmath::max(1.0, self.template(ti).and_then(|t| t.variants).unwrap_or(0.0));
        let mut it = plain(r.get("group").and_then(Value::as_str).unwrap_or(""), ti);
        it.set_num("variant", (dfo_js::to_uint32(seed) as f64) % variants);
        let mut it = self.minted(it);
        if r.get("dyes") == Some(&Value::Bool(true)) && dye.as_f64().is_some_and(|d| d.fract() == 0.0) {
            it.set("dye", dye.clone());
        }
        it
    }

    /// `jewelItem(r)`: the Jewellery template, no material.
    pub fn jewel_item(&self, r: &Value) -> Item {
        self.minted(plain("Jewellery", num(r, "templateIndex")))
    }

    /// `setJewel(item, r, hand)`: the recipe's name, points and worth on a piece of jewellery.
    fn set_jewel(&self, item: &mut Item, r: &Value, hand: &Value) {
        let base = self.template(num(r, "templateIndex"));
        let word = base.and_then(|b| b.name.clone()).unwrap_or_default();
        let rname = r.get("name").and_then(Value::as_str).unwrap_or("");
        let name = match item.str("name") {
            Some(n) if !word.is_empty() && n.contains(&word) => n.replacen(&word, rname, 1),
            _ => rname.to_string(),
        };
        item.set("name", name.into());
        let jewel = r.get("id").and_then(Value::as_str).and_then(dfo_magic::enchant::jewel_by_id);
        let h = hand.as_f64();
        let pts = base.and_then(|b| b.enchantment_points).unwrap_or(0.0);
        if let Some(j) = jewel {
            item.set_num("enchantmentPoints", dfo_magic::enchant::jewel_points(j, pts, h));
        }
        if jewel_hand_ok(r, Some(hand)) {
            item.set("hand", hand.clone());
        }
        let price = base.map_or(0.0, |b| b.base_price);
        let gem = match r.get("gem").and_then(Value::as_str).filter(|g| !g.is_empty()) {
            Some(g) => dfo_trades::professions::materials::mined_material(g)
                .and_then(|m| self.template(m.template_index as f64))
                .map_or(0.0, |t| t.base_price),
            None => 0.0,
        };
        let own = item.num("value").filter(|v| v.is_finite()).unwrap_or(price);
        let pct = jewel.map_or(f64::NAN, |j| dfo_magic::enchant::jewel_points_pct(j, h));
        item.set_num("value", dfo_motor::jsmath::max(1.0, dfo_js::round(own + price * pct / 100.0) + gem));
    }

    /// `applyMasterWork(item, lines)`: a Master's work laid on its piece, its lines the record's.
    fn apply_master_work(&self, item: &mut Item, lines: &Value) -> bool {
        let Some(affixes) = master_lines_of_record(lines) else { return false };
        item.set("rarity", "legendary".into());
        item.set("affixes", Value::Array(affixes.clone()));
        let name = self.ladder.rarity_name(item, "legendary", &affixes);
        item.set("name", name.into());
        let v = self.gen.rules.item_base_value(item) + self.ladder.affixes_worth(&affixes, Some(item));
        item.set_num("value", v);
        item.set("isIdentified", Value::Bool(true));
        true
    }

    /// `mintPiece(made, provenance)`: the piece, or `None` for a recipe this client does not know (or a tool or a dish,
    /// not ported here).
    pub fn mint_piece(&self, made: &Made, provenance: &Value) -> Option<Item> {
        let r = recipe_by_id(Some(&made.recipe))?;
        let prov = provenance.as_str().filter(|p| provenance_ok(p))?;
        let mark = dfo_items::naming::maker_mark(&made.maker);
        let kind = r.get("kind").and_then(Value::as_str).unwrap_or("");
        let ti = num(r, "templateIndex");
        let rid = r.get("id").cloned().unwrap_or(Value::Null);
        match kind {
            "siege" => return None,
            "dish" => return Some(self.mint_dish(r, made, prov)),
            "arrows" => {
                let mut a = self.gen.create_weapon(ti as i64, 0.0, &mut || 0.0);
                a.set("stackCount", r.get("stack").filter(|s| !s.is_null()).cloned().unwrap_or(json!(1)));
                return Some(a);
            }
            "kit" => {
                let metal = r.get("metal").and_then(Value::as_str).unwrap_or("");
                let m = ingot_material(metal);
                let mut it = self.minted(plain("UselessItems2", REPAIR_KIT_TEMPLATE));
                let word = m.and_then(|m| METALS.get(m)).map_or("undefined", |w| w);
                it.set("name", format!("{word} Repair Kit").into());
                it.set("kitMetal", m.map_or(Value::Null, |m| json!(m)));
                let tier = dfo_trades::professions::materials::mined_material(metal).map_or(f64::NAN, |x| x.tier);
                it.set_num("value", 10.0 + 10.0 * tier);
                it.set("recipe", rid);
                it.set("provenance", prov.into());
                if let Some(q) = made.quality.as_f64().filter(|q| q.fract() == 0.0 && *q >= 0.0) {
                    it.set_num("quality", q.min(MASTERWORK as f64));
                }
                if let Some(m) = mark {
                    it.set("maker", m.into());
                }
                return Some(it);
            }
            _ => {}
        }
        let q = dfo_js::to_int32(dfo_rulesc::js::to_number(Some(&made.quality))).clamp(0, MASTERWORK as i32) as usize;
        let mut item;
        if kind == "furniture" {
            item = self.minted(plain("Furniture", ti));
            let base = self.template(ti);
            let price = base.map(|b| b.base_price).or_else(|| item.num("value")).unwrap_or(1.0);
            item.set_num("value", dfo_motor::jsmath::max(1.0, dfo_js::round(price * QUALITY_EFFECTS[q].condition)));
            if let Some(n) = base.and_then(|b| b.name.clone()).filter(|n| !n.is_empty()) {
                item.set("name", n.into());
            }
            item.set_num("quality", q as f64);
            item.set("recipe", rid);
            item.set("provenance", prov.into());
            if let Some(m) = mark {
                item.set("maker", m.into());
            }
            if made.marked && q != MASTERWORK as usize {
                item.set("marked", Value::Bool(true));
            }
            return Some(item);
        }
        if kind == "tool" {
            item = self.foraging_item(ti)?;
            let life = TOOL_LIFE[q];
            item.set_num("maxCondition", life);
            item.set_num("currentCondition", life);
            item.set_num("quality", q as f64);
            item.set("recipe", rid);
            item.set("provenance", prov.into());
            if let Some(m) = mark {
                item.set("maker", m.into());
            }
            return Some(item);
        }
        let material = num(r, "material");
        item = match kind {
            "weapon" | "staff" | "bow" => self.gen.weapon_of_material(ti as i64, material),
            "garment" => self.garment_item(r, dfo_rulesc::js::to_number(Some(&made.seed)), &made.dye),
            "jewel" => self.jewel_item(r),
            _ => self.gen.armor_of_material(ti, material, None),
        };
        let eff = QUALITY_EFFECTS[q];
        let hand = made.hand.as_f64();
        let cap = r
            .get("id")
            .and_then(Value::as_str)
            .and_then(dfo_magic::enchant::jewel_by_id)
            .map(|j| {
                let pts = self.template(ti).and_then(|t| t.enchantment_points).unwrap_or(0.0);
                dfo_magic::enchant::jewel_points(j, pts, hand)
            })
            .unwrap_or(f64::NAN);
        let fits_jewel = |f: &Flavour| {
            let row = json!({ "type": js::number(f.kind), "param": js::number(f.param) });
            dfo_magic::enchant::enchantment_row_cost(&row).unwrap_or(f64::INFINITY) <= cap
        };
        let fits: Option<&dyn Fn(&Flavour) -> bool> = if kind == "jewel" { Some(&fits_jewel) } else { None };
        let version = made.version.as_f64().filter(|_| safe_int(&made.version));
        let at = |v: f64| version.is_some_and(|x| x >= v);
        let master = q == MASTERWORK as usize
            && at(MINT_V_MASTER)
            && made.lines.is_array()
            && self.apply_master_work(&mut item, &made.lines);
        if let Some(tier) = eff.rarity.filter(|_| !master && self.ladder.rarity_eligible(&item)) {
            let seed = dfo_rulesc::js::to_number(Some(&made.seed));
            let mut rolls = dfo_loot::spoils::seeded_rng(dfo_js::to_uint32(seed) as f64);
            let opts = RollOpts {
                by_lines: at(MINT_V_LINES),
                lean: at(MINT_V_ARMOR_LEAN),
                fists: at(MINT_V_JEWEL_KIN),
                flat: false,
            };
            self.ladder.apply_rarity(&mut item, tier, &mut rolls, None, None, fits, opts);
            if at(MINT_V_LAST_PASS) {
                self.ladder.last_pass(std::slice::from_mut(&mut item), &mut rolls, true);
            }
            item.set("isIdentified", Value::Bool(true));
        }
        let c = dfo_motor::jsmath::max(1.0, dfo_js::round(item.arith("maxCondition") * eff.condition));
        item.set_num("maxCondition", c);
        item.set_num("currentCondition", c);
        if eff.weight != 1.0 {
            let mut bare = item.clone();
            bare.0.shift_remove("weightInKg");
            let kg = dfo_js::round(self.gen.rules.unit_weight_kg(&bare) * eff.weight * 100.0) / 100.0;
            item.set_num("weightInKg", kg);
        }
        if q == MASTERWORK as usize && mark.is_some() {
            if let Some(n) = self.template(ti).and_then(|t| t.name.clone()) {
                item.set("name", n.into());
            }
        }
        if kind == "jewel" {
            self.set_jewel(&mut item, r, &made.hand);
        }
        item.set_num("quality", q as f64);
        item.set("recipe", rid);
        item.set("provenance", prov.into());
        if let Some(m) = mark {
            item.set("maker", m.into());
        }
        Some(item)
    }

    /// src/systems/foraging/foragingInstall.js `createForagingItem(t)`: Foraging's own range in its group; anything else as src/systems/survival/items.js
    /// `createSurvivalItem` mints it (a custom row only, one of it).
    pub fn foraging_item(&self, ti: f64) -> Option<Item> {
        use dfo_travel::forage_loot::{ft, FORAGING_GROUP};
        if ti >= ft::WOOD_AXE as f64 && ti <= ft::EGG as f64 {
            return Some(self.minted(plain(FORAGING_GROUP, ti)));
        }
        self.template(ti).filter(|t| t.custom == Some(true))?;
        // shortcut: a waterskin's water and a food's stage (createSurvivalItem's options) are not laid here; no recipe
        // mints either.
        Some(self.minted(plain(dfo_travel::survival::SURVIVAL_GROUP, ti)))
    }

    /// src/systems/cookItems.js `mintDish({ recipe, maker, hand }, provenance)`: a dish on its row, its name the dish's, its cook's
    /// hand marked (a Provisioner's never spoils, a Chef's feast lasts longer).
    fn mint_dish(&self, r: &Value, made: &Made, prov: &str) -> Item {
        use dfo_sysa::cook_items::{dish_of, HAND_CHEF, HAND_PROVISIONER};
        let mut item = self.minted(plain("UselessItems2", num(r, "templateIndex")));
        let id = r.get("id").and_then(Value::as_str).unwrap_or("");
        if let Some(d) = dish_of(id) {
            item.set("name", d.name.into());
        }
        item.set("recipe", id.into());
        item.set("provenance", prov.into());
        if let Some(m) = dfo_items::naming::maker_mark(&made.maker) {
            item.set("maker", m.into());
        }
        let hand = made.hand.as_f64();
        if hand == Some(HAND_PROVISIONER) {
            item.set("noRot", Value::Bool(true));
        }
        if hand == Some(HAND_CHEF) && dish_of(id).is_some_and(|d| d.party) {
            item.set("chef", Value::Bool(true));
        }
        item
    }

    /// `mintMarketPiece(piece)`: a market record minted at its wear.
    pub fn mint_market_piece(&self, piece: &Value) -> Option<Item> {
        let prov = piece.get("provenance").filter(|p| js::truthy(Some(p)))?;
        let mut it = self.mint_piece(&Made::of(piece), prov)?;
        let max = it.arith("maxCondition");
        if max > 0.0 {
            let wear = dfo_rulesc::js::to_number(piece.get("wear"));
            it.set_num("currentCondition", dfo_economy::market::wear_condition(max, wear));
        }
        Some(it)
    }

    /// `pieceOfRecipe(item, recipeId)`: a piece's own recipe, else the recipe's mint's group, template, material and metal.
    pub fn piece_of_recipe(&self, item: Option<&Item>, recipe: &Value) -> bool {
        if let Some(r) = item.and_then(|i| i.get("recipe")).filter(|r| r.is_string()) {
            return js::strict_eq(Some(r), Some(recipe));
        }
        let made = Made {
            recipe: recipe.clone(),
            quality: json!(1),
            seed: json!(0),
            maker: Value::Null,
            marked: false,
            dye: Value::Null,
            hand: Value::Null,
            version: json!(0),
            lines: Value::Null,
        };
        let (Some(s), Some(it)) = (self.mint_piece(&made, &json!("0000000000000000")), item) else { return false };
        let zero = json!(0);
        let null = Value::Null;
        let or = |i: &Item, k: &str, d: &Value| js::nullish_or(i.get(k), d).clone();
        js::strict_eq(it.get("group"), s.get("group"))
            && js::strict_eq(it.get("templateIndex"), s.get("templateIndex"))
            && js::strict_eq(Some(&or(it, "material", &zero)), Some(&or(&s, "material", &zero)))
            && js::strict_eq(Some(&or(it, "kitMetal", &null)), Some(&or(&s, "kitMetal", &null)))
    }

    /// `temperItem(item, { quality, record })`: the service's temper laid on the pack's piece, one step from its own.
    /// Answers whether the piece took it.
    pub fn temper_item(&self, item: &mut Item, quality: &Value, record: &Value) -> bool {
        let iv = item.to_value();
        let from = piece_quality(&iv);
        if temper_refusal(&iv).is_some() || quality.as_f64() != Some(from + 1.0) {
            return false;
        }
        let quality = from + 1.0;
        let max = item.arith("maxCondition");
        let share = if max > 0.0 { dfo_items::value::condition_share(item) } else { 1.0 };
        let made = item.get("provenance").is_some_and(Value::is_string) && as_minted(item);
        let c = if made { read_product_record(record) } else { None };
        let fresh = c.filter(|c| {
            js::strict_eq(c.get("p"), item.get("provenance"))
                && js::strict_eq(c.get("r"), item.get("recipe"))
                && c.get("q").and_then(Value::as_f64) == Some(quality)
        });
        let fresh = fresh.and_then(|c| {
            let g = |k: &str| c.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
            let m = Made {
                recipe: g("r"),
                quality: g("q"),
                seed: g("c"),
                maker: g("m"),
                marked: c.get("a").and_then(Value::as_f64) == Some(1.0),
                dye: g("u"),
                hand: g("f"),
                version: c.get("v").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
                lines: g("l"),
            };
            self.mint_piece(&m, &g("p"))
        });
        if let Some(fresh) = fresh {
            for k in TEMPER_MINTED {
                match fresh.get(k) {
                    Some(v) => item.set(k, v.clone()),
                    None => {
                        item.0.shift_remove(k);
                    }
                }
            }
        } else {
            let (cond, weight) = temper_step(from).unwrap_or((f64::NAN, f64::NAN));
            item.set_num("maxCondition", dfo_motor::jsmath::max(1.0, dfo_js::round(max * cond)));
            if weight != 1.0 {
                let kg = dfo_js::round(self.gen.rules.unit_weight_kg(item) * weight * 100.0) / 100.0;
                item.set_num("weightInKg", kg);
            }
            item.set_num("quality", quality);
        }
        let new_max = item.arith("maxCondition");
        let cur = dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(new_max, dfo_js::round(new_max * share)));
        item.set_num("currentCondition", cur);
        scale_found_mark(item, max, new_max);
        true
    }
}

/// `TEMPER_MINTED`: the fields a temper takes off the piece its new record mints.
const TEMPER_MINTED: [&str; 9] =
    ["maxCondition", "weightInKg", "quality", "rarity", "affixes", "enchantments", "name", "isIdentified", "value"];

/// src/systems/item/foundMark.js `scaleFoundMark(item, oldMax, newMax)`: the found mark and the owner's mends moved to the new maximum.
fn scale_found_mark(it: &mut Item, old_max: f64, new_max: f64) {
    if !(old_max > 0.0) || old_max == new_max {
        return;
    }
    for k in ["foundCondition", "selfMended"] {
        if let Some(n) = it.num(k).filter(|n| n.is_finite() && n.fract() == 0.0) {
            it.set_num(k, dfo_js::round(n * new_max / old_max));
        }
    }
}

/// `asMinted(item)`: a made piece still as its record mints it - no enchantment but its quality's roll.
pub fn as_minted(item: &Item) -> bool {
    let custom = match item.get("customEnchantments") {
        Some(Value::Array(c)) => !c.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    if !item.truthy("provenance") || item.truthy("legendary") || custom {
        return false;
    }
    if ["reforged", "reforges", "imprint", "honed"].iter().any(|k| item.get(k).is_some()) {
        return false;
    }
    if item.num("foodStage").unwrap_or(0.0) > 0.0 {
        return false;
    }
    let e = item.get("enchantments").and_then(Value::as_array).cloned().unwrap_or_default();
    if item.str("rarity") != Some("rare") {
        return e.is_empty();
    }
    let roll = dfo_loot::rarity::LadderData::get().flavours(item.group());
    e.len() == 1
        && roll.iter().any(|f| {
            e[0].get("type").and_then(Value::as_f64) == Some(f.kind)
                && e[0].get("param").and_then(Value::as_f64) == Some(f.param)
        })
}

/// The ladder's `recipeById` seam (its names read a crafted piece's recipe) over this crate's recipes: a host that
/// mints made pieces sets it on its ladder (`ladder.hooks.recipe`).
pub fn recipe_hook<'a>() -> dfo_loot::rarity::RecipeHook<'a> {
    Box::new(|id: &Value| {
        let r = recipe_by_id(Some(id))?;
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Some(dfo_loot::rarity::Recipe { kind: s("kind"), name: s("name") })
    })
}

/// `essenceReforgeRefusal(item, index)`: 'not', 'unknown', 'worn', 'line', or `None`.
pub fn essence_reforge_refusal(ladder: &Ladder, item: &Item, index: f64) -> Option<&'static str> {
    let lines = ladder.reforgeable_lines(item);
    if reforge_essence(item.str("rarity"), &json!(0)).is_none() || lines.is_empty() {
        return Some("not");
    }
    if !dfo_items::inventory::item_is_identified(item) {
        return Some("unknown");
    }
    if item.has("equipSlot") {
        return Some("worn");
    }
    let at = (index >= 0.0 && index.fract() == 0.0).then_some(index as usize);
    if !at.is_some_and(|i| lines.contains(&i)) {
        return Some("line");
    }
    None
}

/// `reforgeItem(item, index, seed)`: the line replaced off the service's seed. Answers the new line.
pub fn reforge_item(ladder: &Ladder, item: &mut Item, index: f64, seed: &Value) -> Option<Value> {
    if essence_reforge_refusal(ladder, item, index).is_some() || !safe_int(seed) {
        return None;
    }
    let s = seed.as_f64().unwrap_or(0.0);
    let mut rolls = dfo_loot::spoils::seeded_rng(dfo_js::to_uint32(s) as f64);
    ladder.reforge_affix(item, index as usize, &mut rolls)
}
