//! Crafting writs as the client shows and fills them (`src/net/craftWritLaw.js`): the goods in the pack a writ takes
//! (`craftGoodsPick`, `craftGoodsHeld`, `pieceOf`, read by `src/scenes/craftWritHost.js`) and the Work tab's words
//! (`src/ui/noticeWindow.js`). The account service draws, prices and pays every writ (`craftWritsFor`, `craftWritOf`);
//! the client only shows the writ the service sent, so those are not ported here.
//!
//! The products (potions, dishes, kits), the recipes, the guilds' and the tracks' names belong to the professions' and
//! the guilds' rules: a [`CraftBook`] holds what this law reads of them.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::js::{locale_en, num_text, number_of, safe_int};
use crate::market::{provenance_ok, tradeable_record, Recipe};

/// Crafting writs an account fills a UTC day (`src/net/marksLaw.js` MARKS_FAUCETS.craftWrit.perDay).
pub const CRAFT_WRITS_PER_DAY: f64 = 3.0;
/// The writs an account is asked a UTC day.
pub const CRAFT_WRIT_SLOTS: f64 = 3.0;
/// A writ is worth its goods' cost this share, in hundredths.
pub const CRAFT_PAY_PCT: f64 = 150.0;
/// The least a writ pays, a tier of its goods.
pub const CRAFT_PAY_FLOOR: f64 = 20.0;
/// The most one writ pays.
pub const CRAFT_WRIT_PAY_MAX: f64 = 200.0;
/// The most a writ asks of one product.
pub const CRAFT_WRIT_QTY_MAX: f64 = 20.0;
/// DFU's potion bottle template (`GROUP_TEMPLATE_INDICES.UselessItems1[1]`).
pub const POTION_BOTTLE: f64 = 83.0;

/// A writ's product as the professions' law makes it (`craftProductOf`): its key, kind (`potion`, `dish`, `kit`), id,
/// name, tier and the guild that asks it; a potion's DFU recipe key (`writPotionKey`).
#[derive(Clone, Debug, PartialEq)]
pub struct CraftProduct {
    pub key: String,
    pub kind: String,
    pub id: String,
    pub name: String,
    pub tier: f64,
    pub faction: f64,
    pub potion_key: Option<f64>,
}

/// What the writ law reads of the professions and the guilds.
#[derive(Clone, Debug, Default)]
pub struct CraftBook {
    /// Every product a writ may ask, by key.
    pub products: HashMap<String, CraftProduct>,
    /// The recipes whose kind is `dish` (`recipeById(r).kind === 'dish'`).
    pub dish_recipes: HashSet<String>,
    /// `src/net/npcChapterLaw.js` hallPosterName, by faction id.
    pub guild_names: HashMap<i64, String>,
    /// `src/net/professionLaw.js` professionName, by track id.
    pub track_names: HashMap<String, String>,
}

impl CraftBook {
    /// The dish recipes out of the recipe list.
    pub fn dishes_of(recipes: &[Recipe]) -> HashSet<String> {
        recipes.iter().filter(|r| r.kind == "dish").map(|r| r.id.clone()).collect()
    }

    fn product(&self, key: &str) -> Option<&CraftProduct> {
        self.products.get(key)
    }

    /// `writPotionKey`: a potion writ's DFU recipe key.
    pub fn writ_potion_key(&self, product: &str) -> Option<f64> {
        self.product(product).filter(|p| p.kind == "potion").and_then(|p| p.potion_key)
    }

    /// `pieceAnswers`: whether a crafted piece's recipe answers a dish or kit writ's product.
    pub fn piece_answers(&self, product: &str, recipe: Option<&str>) -> bool {
        let (Some(p), Some(recipe)) = (self.product(product), recipe) else { return false };
        match p.kind.as_str() {
            "potion" => false,
            "dish" => self.dish_recipes.contains(recipe) && recipe.starts_with(&format!("{}:", p.id)),
            _ => recipe == p.key,
        }
    }

    /// `pieceOf`: a crafted piece's record answering a dish or kit writ, that may go.
    pub fn piece_of(&self, rec: &Value, product: &str) -> bool {
        rec.get("provenance").is_some_and(Value::is_string)
            && may_go(rec)
            && self.piece_answers(product, rec.get("recipe").and_then(Value::as_str))
    }

    /// `craftGoodsPick`: the pack's records a delivery takes, each `(index, how many)`; `None` where the pack holds too
    /// few. A potion writ takes `qty` bottles of its recipe, the plain before the Potent; a dish or kit writ the records
    /// of `pieces` (provenance ids, exactly `qty`, each once).
    pub fn craft_goods_pick(
        &self,
        items: &[Value],
        product: &str,
        qty: f64,
        pieces: Option<&[Value]>,
    ) -> Option<Vec<(usize, f64)>> {
        if let Some(key) = self.writ_potion_key(product) {
            let mut order: Vec<(usize, &Value)> =
                items.iter().enumerate().filter(|(_, rec)| bottle_of(rec, key)).collect();
            order.sort_by_key(|(at, rec)| (dfo_items::js::truthy(rec.get("potent")), *at));
            let mut out = Vec::new();
            let mut left = qty;
            for (at, rec) in order {
                if left <= 0.0 {
                    break;
                }
                let n = crate::js::min(left, record_count(rec));
                out.push((at, n));
                left -= n;
            }
            // a NaN count is no shortfall, as the JS reads it
            return (left.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)).then_some(out);
        }
        let pieces = pieces?;
        let ids: Vec<&str> = pieces.iter().filter_map(Value::as_str).filter(|p| provenance_ok(p)).collect();
        let unique: HashSet<&str> = ids.iter().copied().collect();
        if pieces.len() as f64 != qty || ids.len() != pieces.len() || unique.len() != ids.len() {
            return None;
        }
        let mut out = Vec::new();
        for pv in ids {
            let at = items.iter().position(|rec| {
                rec.get("provenance").and_then(Value::as_str) == Some(pv) && self.piece_of(rec, product)
            })?;
            out.push((at, 1.0));
        }
        Some(out)
    }

    /// `craftGoodsHeld`: how many of a writ's goods the pack holds that may leave.
    pub fn craft_goods_held(&self, items: &[Value], product: &str) -> f64 {
        match self.writ_potion_key(product) {
            Some(key) => items.iter().filter(|r| bottle_of(r, key)).map(record_count).sum(),
            None => items.iter().filter(|r| self.piece_of(r, product)).count() as f64,
        }
    }

    /// `craftGuildName`: the guild's name as a hall writ names it, `guild` for none.
    pub fn guild_name(&self, faction: f64) -> String {
        (safe_int(faction))
            .then(|| self.guild_names.get(&(faction as i64)))
            .flatten()
            .cloned()
            .unwrap_or_else(|| "guild".into())
    }

    fn track_name(&self, track: &str) -> String {
        self.track_names.get(track).cloned().unwrap_or_default()
    }

    /// `craftCountText`: "4 Potions of Restore Power", "a Potion of Healing", "3 servings of Hunter's Stew",
    /// "one Ebony Repair Kit".
    pub fn count_text(&self, product: &str, qty: f64) -> String {
        let Some(p) = self.product(product) else { return num_text(qty) };
        let one = qty == 1.0;
        // the catalog's `#` prints the number plain, where `{n, number}` groups it
        let n = num_text(qty);
        match (p.kind.as_str(), one) {
            ("potion", true) => format!("a Potion of {}", p.name),
            ("potion", false) => format!("{n} Potions of {}", p.name),
            ("dish", true) => format!("a {}", p.name),
            ("dish", false) => format!("{n} servings of {}", p.name),
            (_, true) => format!("one {}", p.name),
            (_, false) => format!("{n} {}s", p.name),
        }
    }

    /// `craftNeedText`: "The Mages Guild asks you for 4 Potions of Restore Power".
    pub fn need_text(&self, product: &str, qty: f64, faction: f64) -> String {
        format!("The {} asks you for {}", self.guild_name(faction), self.count_text(product, qty))
    }

    /// `craftMadeText`: what fills a writ, said on the card.
    pub fn made_text(&self, product: &str) -> &'static str {
        match self.product(product).map(|p| p.kind.as_str()) {
            Some("potion") => "Of your own brewing - the bottles leave your pack.",
            Some("dish") => "Of your own cooking, never sold - the servings leave your pack.",
            _ => "Of your own make, never sold - the kits leave your pack.",
        }
    }

    /// `craftPayText`: "Pays 156 silver, 312 Provisioning experience, 234 Renown and standing with the Mages Guild".
    pub fn pay_text(&self, w: &WritShown) -> String {
        format!(
            "Pays {} silver, {} {} experience, {} Renown and standing with the {}",
            locale_en(w.pay),
            locale_en(w.xp),
            self.track_name(&w.track),
            locale_en(w.renown),
            self.guild_name(w.faction)
        )
    }

    /// `craftFilledText`: a writ filled, said; `d` the service's answer (its `pay`, `xp` and `renown.credited`).
    pub fn filled_text(&self, w: &WritShown, d: &Value) -> String {
        let guild = self.guild_name(w.faction);
        let pay = d.get("pay").and_then(Value::as_f64).filter(|p| safe_int(*p));
        let Some(pay) = pay else { return format!("Delivered to the {guild}.") };
        let xp = nullish_number(d.get("xp"));
        let renown = nullish_number(d.get("renown").and_then(|r| r.get("credited")));
        format!(
            "The {guild} thanks you: {} silver, {} {} experience and {} Renown.",
            locale_en(pay),
            locale_en(xp),
            self.track_name(&w.track),
            locale_en(renown)
        )
    }
}

/// JS `Number(v ?? 0)`.
fn nullish_number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Null) => 0.0,
        v => number_of(v),
    }
}

/// A writ as the service sent it, the fields the card reads.
#[derive(Clone, Debug, PartialEq)]
pub struct WritShown {
    pub product: String,
    pub kind: String,
    pub qty: f64,
    pub pay: f64,
    pub xp: f64,
    pub renown: f64,
    pub faction: f64,
    pub track: String,
}

/// `craftHeldText`: what the card says the character holds toward a writ.
pub fn held_text(kind: &str, pack: f64, made: f64) -> String {
    if kind == "potion" {
        format!("{} brewed by you, {} in your pack", locale_en(made), locale_en(pack))
    } else {
        format!("{} of your own in your pack", locale_en(made))
    }
}

/// `craftShortText`: why Deliver waits.
pub fn short_text(kind: &str, qty: f64, pack: f64, made: f64) -> String {
    if kind == "potion" {
        if made < qty {
            return format!(
                "Brew {} more yourself at an alchemy station - found or bought bottles do not count",
                locale_en(qty - made)
            );
        }
        return format!("Carry {} more of these bottles in your pack", locale_en(qty - pack));
    }
    format!("Make {} more yourself - pieces you bought or sold do not count", locale_en(qty - made))
}

/// `craftWritId`: `k:<day>:<realm id>:<slot>`.
pub fn craft_writ_id(day: f64, character: &str, slot: f64) -> String {
    format!("k:{}:{character}:{}", num_text(day), num_text(slot))
}

/// `CRAFT_WRIT_ID_RE`: `^k:\d{1,7}:r[0-9a-f]{20}:[0-2]$`.
pub fn craft_writ_id_ok(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    let hex = |p: &str| p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    parts.len() == 4
        && parts[0] == "k"
        && (1..=7).contains(&parts[1].len())
        && parts[1].bytes().all(|b| b.is_ascii_digit())
        && parts[2].len() == 21
        && parts[2].starts_with('r')
        && hex(&parts[2][1..])
        && matches!(parts[3], "0" | "1" | "2")
}

/// `recordCount`: a record's stack, or one.
fn record_count(rec: &Value) -> f64 {
    rec.get("stackCount").and_then(Value::as_f64).filter(|n| safe_int(*n) && *n >= 1.0).unwrap_or(1.0)
}

/// `mayGo`: a trade's own law, and never locked.
fn may_go(rec: &Value) -> bool {
    tradeable_record(rec) && rec.get("locked") != Some(&Value::Bool(true))
}

/// `bottleOf`: a bottle of the potion `key` that may go.
fn bottle_of(rec: &Value, key: f64) -> bool {
    rec.get("group").and_then(Value::as_str) == Some("UselessItems1")
        && rec.get("templateIndex").and_then(Value::as_f64) == Some(POTION_BOTTLE)
        && rec.get("potionRecipeKey").and_then(Value::as_f64).is_some_and(|k| safe_int(k) && k == key)
        && may_go(rec)
}
