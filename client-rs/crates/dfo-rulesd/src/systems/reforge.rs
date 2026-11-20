//! The Mages Guild's Reforge and the pack's salvage (src/systems/reforge.js): what a piece salvages into and why it may not, the
//! reforge, the hone and the Imbue's prices and refusals, the sockets' setting, unsetting and extraction, and the
//! presses made (salvage, hone, reforge, set, unset, extract) on a payer's pack and purse.
//!
//! A piece is named by its index in the payer's pack (the JS holds the record itself). The presses answer what moved;
//! the quest hooks (`noteAct`) and the wearer's fold again (`notifyEquipChange`) are the host's, not this module's.
//! The Imbue's law check is dfo-items' item law (`itemFindings`, which src/systems/loot/loot.js registers as `itemLawFindings`).

use dfo_items::{js, Item};
use dfo_loot::gems::{all_gem_ids, gem_grade, is_gem_id};
use dfo_loot::rarity::mint::{gem_kind_of, has_socket, is_cursed, socket_gems, sockets_of, SOCKET_EMPTY};
use dfo_loot::rarity::{rarity_of, Ladder};
use dfo_rulesc::systems::item::marks::Binds;
use dfo_sysb::nr::portal_stone::{shards_held, spend_shards};
use serde_json::{json, Value};

/// `LETTER_OF_CREDIT_TEMPLATE` (src/systems/inventory.js).
pub(crate) const LETTER_OF_CREDIT_TEMPLATE: i64 = 275;
/// `PATRON_COUNTER_MARK`, `COUNTER_PAID_MARK`, `COUNTER_VALUE_MARK` (src/net/patronLaw.js).
use dfo_items::inventory::{COUNTER_PAID_MARK, COUNTER_VALUE_MARK, PATRON_COUNTER_MARK};

/// A payer: the pack (`items`) and the purse (`goldPieces`), as src/systems/court.js reads a player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payer {
    pub items: Vec<Item>,
    pub gold_pieces: f64,
    /// The wagon's and the Materials Bag's lists (`wagonItems`, `bagItems`), where the character has them.
    pub wagon_items: Option<Vec<Item>>,
    pub bag_items: Option<Vec<Item>>,
}

impl Payer {
    /// src/systems/court.js `totalGoldAmount(player)`: the coins and every letter of credit's value.
    pub fn total_gold(&self) -> f64 {
        let credit = self
            .items
            .iter()
            .filter(|it| it.is_template(LETTER_OF_CREDIT_TEMPLATE))
            .fold(0.0, |s, it| s + it.num_or("value", 0.0));
        self.gold_pieces + credit
    }

    /// src/systems/court.js `deductGold(player, amount)`: the coins when they cover it, else the letters first and then the coins.
    /// Answers what could not be covered.
    pub fn deduct_gold(&mut self, amount: f64) -> f64 {
        if !(amount > 0.0) {
            return 0.0;
        }
        let purse = self.gold_pieces;
        if amount <= purse {
            self.gold_pieces = purse - amount;
            return 0.0;
        }
        let mut owed = amount;
        while let Some(i) = self.items.iter().position(|it| it.is_template(LETTER_OF_CREDIT_TEMPLATE)) {
            let v = self.items[i].num_or("value", 0.0);
            if owed < v {
                let left = self.items[i].arith("value") - owed;
                self.items[i].set_num("value", left);
                owed = 0.0;
                break;
            }
            owed -= v;
            self.items.remove(i);
        }
        if owed > 0.0 {
            if owed <= purse {
                self.gold_pieces = purse - owed;
                return 0.0;
            }
            owed -= purse;
            self.gold_pieces = 0.0;
            return owed;
        }
        0.0
    }
}

/// A press's price: shards and gold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    pub shards: f64,
    pub gold: f64,
}

impl Price {
    /// `{ shards, gold }`.
    pub fn to_value(self) -> Value {
        json!({ "shards": js::number(self.shards), "gold": js::number(self.gold) })
    }
}

/// What the Reforge reads beyond a piece: the ladder (its switch, lines and sockets), the bound law, and the mint of a
/// stack of Welkynd Shards (src/systems/gate/gateSpoils.js `welkyndShards(n)`).
pub struct Forge<'a> {
    /// The generator (its rules are the ladder's): the arrows, the potions and the survival foods a craft mints.
    pub gen: &'a dfo_loot::generate::Gen,
    /// The potion maker's recipe book.
    pub potions: &'a dfo_rulesc::systems::potions::Potions,
    pub ladder: &'a Ladder<'a>,
    pub binds: Binds<'a>,
    pub shards: &'a dyn Fn(f64) -> Item,
}

fn is_equipped(it: &Item) -> bool {
    it.has("equipSlot")
}
fn is_locked(it: &Item) -> bool {
    it.is_true("locked")
}
fn identified(it: &Item) -> bool {
    dfo_items::inventory::item_is_identified(it)
}
fn rarity(it: &Item) -> Option<&str> {
    it.str("rarity")
}
fn exalted(it: &Item) -> bool {
    rarity(it) == Some("legendary") && it.is_true("exalted")
}
/// A line index as the JS compares it: a whole number from 0.
fn line_at(index: f64) -> Option<usize> {
    (index >= 0.0 && index.fract() == 0.0 && index.is_finite()).then_some(index as usize)
}

// ---- salvage ----

/// `SALVAGE_SHARDS`: magic, rare, legendary, exalted.
pub const SALVAGE_SHARDS: [(&str, f64); 4] = [("magic", 1.0), ("rare", 3.0), ("legendary", 8.0), ("exalted", 15.0)];

/// `salvageShards(item)`: the shards a piece breaks into; 0 for a made piece or one the ladder never graded.
pub fn salvage_shards(item: Option<&Item>) -> f64 {
    let Some(it) = item else { return 0.0 };
    if it.get("provenance").is_some_and(Value::is_string) {
        return 0.0;
    }
    match rarity(it) {
        Some("legendary") if it.is_true("exalted") => 15.0,
        Some("legendary") => 8.0,
        Some("magic") => 1.0,
        Some("rare") => 3.0,
        _ => 0.0,
    }
}

impl Forge<'_> {
    fn bound(&self, it: &Item) -> bool {
        self.binds.is_bound(&it.to_value())
    }

    /// `salvageRefusal(item)`: 'off', 'aetheric', 'gilded', 'artifact', 'quest', 'gems', 'classic', 'not', 'bound',
    /// 'worn', 'locked', or `None`.
    pub fn salvage_refusal(&self, item: Option<&Item>) -> Option<&'static str> {
        if !self.ladder.on {
            return Some("off");
        }
        let Some(it) = item else { return Some("not") };
        match rarity(it) {
            Some("aetheric") => return Some("aetheric"),
            Some("gilded") => return Some("gilded"),
            _ => {}
        }
        if it.truthy("artifact") || rarity(it) == Some("artifact") {
            return Some("artifact");
        }
        if it.truthy("questItem") {
            return Some("quest");
        }
        if !socket_gems(it).is_empty() {
            return Some("gems");
        }
        if salvage_shards(item) == 0.0 {
            let made = it.get("provenance").is_some_and(Value::is_string);
            return Some(if !made && rarity_of(it) == "magic" { "classic" } else { "not" });
        }
        if self.bound(it) {
            return Some("bound");
        }
        if is_equipped(it) {
            return Some("worn");
        }
        if is_locked(it) {
            return Some("locked");
        }
        None
    }

    /// `salvagePiece(item, { items })`: the piece at `at` out of the pack, its shards in. Answers the shards, or the
    /// refusal ('gone' for no piece there).
    pub fn salvage_piece(&self, items: &mut Vec<Item>, at: usize) -> Result<f64, &'static str> {
        let Some(it) = items.get(at) else { return Err("gone") };
        if let Some(why) = self.salvage_refusal(Some(it)) {
            return Err(why);
        }
        let shards = salvage_shards(Some(it));
        items.remove(at);
        self.ladder.rules.add_item(items, (self.shards)(shards), false);
        Ok(shards)
    }

    /// `salvageMany(pieces, { items })`: each piece (by its index in the pack before the batch, each once, in the order
    /// given) salvaged. Answers the count, the shards and each refused piece's index with its reason.
    pub fn salvage_many(&self, items: &mut Vec<Item>, pieces: &[usize]) -> (usize, f64, Vec<(usize, &'static str)>) {
        let (mut count, mut shards, mut refused) = (0, 0.0, Vec::new());
        // where each first-seen piece stands now, as the pack shrinks
        let mut seen: Vec<usize> = Vec::new();
        let mut now: Vec<Option<usize>> = Vec::new();
        for &p in pieces {
            if seen.contains(&p) {
                continue;
            }
            seen.push(p);
            now.push((p < items.len()).then_some(p));
        }
        let mut gone: Vec<usize> = Vec::new();
        for (k, &p) in seen.iter().enumerate() {
            let at = now[k].map(|a| a - gone.iter().filter(|&&g| g < a).count());
            match at.map_or(Err("gone"), |a| self.salvage_piece(items, a)) {
                Ok(n) => {
                    count += 1;
                    shards += n;
                    gone.push(now[k].unwrap_or(0));
                }
                Err(why) => refused.push((p, why)),
            }
        }
        (count, shards, refused)
    }

    /// `salvageable(items)`: the pieces that would break now, by index.
    pub fn salvageable(&self, items: &[Item]) -> Vec<usize> {
        (0..items.len()).filter(|&i| self.salvage_refusal(Some(&items[i])).is_none()).collect()
    }

    // ---- the Reforge and the hone ----

    /// `reforgeRefusal(item, index, player)`: 'off', 'not', 'unknown', 'worn', 'line', 'shards', 'gold', or `None`.
    pub fn reforge_refusal(&self, item: &Item, index: f64, payer: &Payer) -> Option<&'static str> {
        if !self.ladder.on {
            return Some("off");
        }
        let lines = self.ladder.reforgeable_lines(item);
        let Some(price) = reforge_price(item).filter(|_| !lines.is_empty()) else { return Some("not") };
        if !identified(item) {
            return Some("unknown");
        }
        if is_equipped(item) {
            return Some("worn");
        }
        if !line_at(index).is_some_and(|i| lines.contains(&i)) {
            return Some("line");
        }
        if shards_held(&payer.items) < price.shards {
            return Some("shards");
        }
        if payer.total_gold() < price.gold {
            return Some("gold");
        }
        None
    }

    /// `honeRefusal(item, index, player)`: 'off', 'not', 'unknown', 'worn', 'top', 'line', 'shards', 'gold', or `None`.
    pub fn hone_refusal(&self, item: &Item, index: f64, payer: &Payer) -> Option<&'static str> {
        if !self.ladder.on {
            return Some("off");
        }
        let Some(price) = hone_price(item) else { return Some("not") };
        if !identified(item) {
            return Some("unknown");
        }
        if is_equipped(item) {
            return Some("worn");
        }
        let at = line_at(index);
        if !at.is_some_and(|i| self.ladder.honeable_lines(item).contains(&i)) {
            let band = at.and_then(|i| self.ladder.affix_band(item, i));
            return Some(if band.is_some() { "top" } else { "line" });
        }
        if shards_held(&payer.items) < price.shards {
            return Some("shards");
        }
        if payer.total_gold() < price.gold {
            return Some("gold");
        }
        None
    }

    /// `honePiece(item, index, player, rolls)`: the line at `index` of the pack's piece at `at` taken up its band,
    /// paid. Answers the line and the price, or the refusal with nothing taken.
    pub fn hone_piece(
        &self,
        payer: &mut Payer,
        at: usize,
        index: f64,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Result<(Value, Price), &'static str> {
        let Some(item) = payer.items.get(at) else { return Err("gone") };
        if let Some(why) = self.hone_refusal(item, index, payer) {
            return Err(why);
        }
        let price = hone_price(item).ok_or("not")?;
        let line = line_at(index).and_then(|i| self.ladder.hone_affix(&mut payer.items[at], i, rolls)).ok_or("not")?;
        spend_shards(&mut payer.items, price.shards);
        payer.deduct_gold(price.gold);
        Ok((line, price))
    }

    /// `reforgePiece(item, index, player, rolls)`: the line replaced and the reforge counted, paid. Answers the line and
    /// the price, or the refusal with nothing taken.
    pub fn reforge_piece(
        &self,
        payer: &mut Payer,
        at: usize,
        index: f64,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Result<(Value, Price), &'static str> {
        let Some(item) = payer.items.get(at) else { return Err("gone") };
        if let Some(why) = self.reforge_refusal(item, index, payer) {
            return Err(why);
        }
        let price = reforge_price(item).ok_or("not")?;
        const KEPT: [&str; 5] = ["affixes", "name", "value", "reforged", "reforges"];
        let before: Vec<Option<Value>> = KEPT.iter().map(|k| item.get(k).cloned()).collect();
        let line = line_at(index).and_then(|i| self.ladder.reforge_affix(&mut payer.items[at], i, rolls));
        let Some(line) = line else {
            let it = &mut payer.items[at];
            for (k, v) in KEPT.iter().zip(before) {
                match v {
                    Some(v) => it.set(k, v),
                    None => {
                        it.0.shift_remove(*k);
                    }
                }
            }
            return Err("not");
        };
        spend_shards(&mut payer.items, price.shards);
        payer.deduct_gold(price.gold);
        Ok((line, price))
    }

    // ---- the Imbue ----

    /// `imbueTarget(item)`: the tier an Imbue raises a piece to ('magic' or 'rare'), or `None`.
    pub fn imbue_target(&self, item: &Item) -> Option<&'static str> {
        if item.get("provenance").is_some_and(Value::is_string)
            || item.truthy("questItem")
            || item.truthy("artifact")
            || dfo_items::inventory::is_summoned(item)
        {
            return None;
        }
        if !item.has("rarity") {
            let mut plain = item.clone();
            plain.set("equipSlot", Value::Null);
            return self.ladder.rarity_eligible(&plain).then_some("magic");
        }
        if item.truthy("magic") || maker_rows(item) {
            return None;
        }
        (rarity(item) == Some("magic")).then_some("rare")
    }

    /// `imbuePrice(item)`.
    pub fn imbue_price(&self, item: &Item) -> Option<Price> {
        self.imbue_target(item).map(|t| match t {
            "magic" => Price { shards: 2.0, gold: 2500.0 },
            _ => Price { shards: 6.0, gold: 15000.0 },
        })
    }

    /// `imbueRefusal(item, player)`: 'off', 'not', 'unknown', 'locked', 'worn', 'cursed', 'set', 'shards', 'gold', or
    /// `None`.
    pub fn imbue_refusal(&self, item: &Item, payer: &Payer) -> Option<&'static str> {
        if !self.ladder.on {
            return Some("off");
        }
        let Some(price) = self.imbue_price(item) else { return Some("not") };
        if item.truthy("rarity") && !identified(item) {
            return Some("unknown");
        }
        if is_locked(item) {
            return Some("locked");
        }
        if is_equipped(item) {
            return Some("worn");
        }
        if is_cursed(item) {
            return Some("cursed");
        }
        if !socket_gems(item).is_empty() {
            return Some("set");
        }
        short_of(payer, price)
    }

    /// `imbuePiece(item, player, rolls)`: the piece at `at` rolled at its new tier (a flat roll, its technique lines
    /// kept, a won sigil at the tier's floor), paid. A piece the item law would hold, or one whose roll fell short of the
    /// tier, is put back whole with nothing paid. Answers the tier and the price.
    pub fn imbue_piece(
        &self,
        payer: &mut Payer,
        at: usize,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Result<(&'static str, Price), &'static str> {
        let Some(item) = payer.items.get(at) else { return Err("gone") };
        if let Some(why) = self.imbue_refusal(item, payer) {
            return Err(why);
        }
        let tier = self.imbue_target(item).ok_or("not")?;
        let price = self.imbue_price(item).ok_or("not")?;
        let rules = self.ladder.rules;
        let kept: Vec<Value> = item
            .get("affixes")
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .filter(|a| a.get("id").and_then(Value::as_str).is_some_and(dfo_loot::rarity::affix::is_technique))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let was = item.clone();
        let law_before = rules.item_findings(&item.to_value(), false);
        let before = item.num("value").filter(|v| v.is_finite()).unwrap_or_else(|| rules.item_base_value(item));
        let it = &mut payer.items[at];
        if tier == "rare" {
            for k in ["rarity", "reforged", "reforges", "honed"] {
                it.0.shift_remove(k);
            }
            it.set("affixes", Value::Array(Vec::new()));
        }
        let flat = dfo_loot::rarity::affix::RollOpts { flat: true, ..Default::default() };
        self.ladder.apply_rarity(it, tier, rolls, None, None, None, flat);
        let rolled = it.str("rarity") == Some(tier);
        if rolled {
            match self.ladder.lines_name(it, tier, &was) {
                Some(n) => it.set("name", n.into()),
                None => {
                    it.0.shift_remove("name");
                }
            }
            for a in &kept {
                self.ladder.add_technique_line(it, rolls, a.get("param").and_then(Value::as_str));
            }
            let power = it.get("sigil").and_then(|s| s.get("power")).and_then(Value::as_f64);
            if let Some(p) = power.filter(|p| p.is_finite()) {
                let mut sigil = it.get("sigil").cloned().unwrap_or(Value::Null);
                let floor = dfo_items::marks::sigil_floor(tier, sigil.get("party"));
                sigil["power"] = js::number(dfo_motor::jsmath::max(p, floor));
                it.set("sigil", sigil);
            }
        }
        it.set("imbued", Value::Bool(true));
        let worth = if was.is_integer("imbueWorth") { was.num_or("imbueWorth", 0.0).max(0.0) } else { 0.0 };
        let now = it.num("value").filter(|v| v.is_finite()).unwrap_or(before);
        it.set_num("imbueWorth", worth + dfo_motor::jsmath::max(0.0, dfo_js::round(now - before)));
        it.set("isIdentified", Value::Bool(true));
        let new_finding = rules.item_findings(&it.to_value(), false).iter().any(|f| !law_before.contains(f));
        if !rolled || new_finding {
            *it = was;
            return Err("not");
        }
        spend_shards(&mut payer.items, price.shards);
        payer.deduct_gold(price.gold);
        Ok((tier, price))
    }

    // ---- the sockets ----

    /// `socketWork(item)`: 'off', 'not' (no socket), 'unknown', or `None`.
    fn socket_work(&self, item: &Item) -> Option<&'static str> {
        if !self.ladder.on {
            return Some("off");
        }
        if !has_socket(item) {
            return Some("not");
        }
        (!identified(item)).then_some("unknown")
    }

    /// `setGemRefusal(item, gem, player, at)`: socketWork's, 'set' (no empty socket there), 'nogem', or `None`.
    pub fn set_gem_refusal(&self, item: &Item, gem: &str, items: &[Item], at: Option<usize>) -> Option<&'static str> {
        if let Some(w) = self.socket_work(item) {
            return Some(w);
        }
        let list = sockets_of(item);
        let i = at.or_else(|| list.iter().position(|v| v.as_str() == Some(SOCKET_EMPTY)));
        if i.and_then(|i| list.get(i)).and_then(Value::as_str) != Some(SOCKET_EMPTY) {
            return Some("set");
        }
        if !is_gem_id(gem) || !(gem_count(items, gem) > 0.0) {
            return Some("nogem");
        }
        None
    }

    /// `setGemPiece(item, gem, player, at, { from })`: one loose gem out of the pack (`from` first, the stack the
    /// player pressed), its line on the piece at `piece`, a counter's stone marked on its socket. Answers the line.
    pub fn set_gem_piece(
        &self,
        payer: &mut Payer,
        piece: usize,
        gem: &str,
        at: Option<usize>,
        from: Option<usize>,
    ) -> Result<Value, &'static str> {
        let Some(item) = payer.items.get(piece) else { return Err("gone") };
        if let Some(why) = self.set_gem_refusal(item, gem, &payer.items, at) {
            return Err(why);
        }
        let i = at.or_else(|| sockets_of(item).iter().position(|v| v.as_str() == Some(SOCKET_EMPTY)));
        let (stone, removed) = take_gem(&mut payer.items, gem, from);
        let piece = match removed {
            Some(r) if r < piece => piece - 1,
            _ => piece,
        };
        let item = &mut payer.items[piece];
        let line = self.ladder.set_gem(item, gem, at).unwrap_or(Value::Null);
        let i = i.map_or(-1.0, |i| i as f64);
        unbought(item, i);
        if let Some(stone) = stone.filter(|s| s.is_true(PATRON_COUNTER_MARK)) {
            let paid = if stone.is_integer(COUNTER_PAID_MARK) {
                stone.get(COUNTER_PAID_MARK).cloned().unwrap_or(Value::Null)
            } else {
                Value::Null
            };
            let mut list = item.get("socketBought").and_then(Value::as_array).cloned().unwrap_or_default();
            list.push(json!([js::number(i), paid]));
            item.set("socketBought", Value::Array(list));
        }
        Ok(line)
    }

    /// `unsetGemRefusal(item, at)`: socketWork's, 'empty', or `None`.
    pub fn unset_gem_refusal(&self, item: &Item, at: Option<usize>) -> Option<&'static str> {
        self.socket_work(item).or_else(|| socket_gem(item, at).is_none().then_some("empty"))
    }

    /// `unsetGemPiece(item, player, at)`: the gem's line gone, the socket empty, the gem shattered. Answers the gem.
    pub fn unset_gem_piece(
        &self,
        payer: &mut Payer,
        piece: usize,
        at: Option<usize>,
    ) -> Result<Option<String>, &'static str> {
        let Some(item) = payer.items.get_mut(piece) else { return Err("gone") };
        if let Some(why) = self.unset_gem_refusal(item, at) {
            return Err(why);
        }
        let i = first_gem_at(item, at);
        let gem = self.ladder.unset_gem(item, at);
        unbought(item, i);
        Ok(gem)
    }

    /// `extractGemRefusal(item, player, at)`: unsetGemRefusal's, 'gold', or `None`.
    pub fn extract_gem_refusal(&self, item: &Item, payer: &Payer, at: Option<usize>) -> Option<&'static str> {
        self.unset_gem_refusal(item, at)
            .or_else(|| (payer.total_gold() < extract_price(item, at).unwrap_or(0.0)).then_some("gold"))
    }

    /// `extractGemPiece(item, player, at)`: the gold paid, the gem out whole into the pack (a counter's stone marked
    /// as it went in), the socket empty. Answers the gem and the price.
    pub fn extract_gem_piece(
        &self,
        payer: &mut Payer,
        piece: usize,
        at: Option<usize>,
    ) -> Result<(String, f64), &'static str> {
        let Some(item) = payer.items.get(piece) else { return Err("gone") };
        if let Some(why) = self.extract_gem_refusal(item, payer, at) {
            return Err(why);
        }
        let price = extract_price(item, at).unwrap_or(f64::NAN);
        let i = first_gem_at(item, at);
        let bought = item
            .get("socketBought")
            .and_then(Value::as_array)
            .and_then(|l| l.iter().find(|e| e.get(0).and_then(Value::as_f64) == Some(i)))
            .cloned();
        // the stone minted before anything moves: where the JS mint throws, the act fails and nothing is paid
        let rules = self.ladder.rules;
        let mut probe = payer.items[piece].clone();
        let gem = self.ladder.unset_gem(&mut probe, at).ok_or("empty")?;
        let mut stone = dfo_economy::gems::mint_gem(rules, &gem).ok_or("empty")?;
        let item = &mut payer.items[piece];
        *item = probe;
        unbought(item, i);
        payer.deduct_gold(price);
        if let Some(b) = bought {
            stone.set(PATRON_COUNTER_MARK, Value::Bool(true));
            if let Some(p) = b.get(1).filter(|p| !p.is_null()) {
                stone.set(COUNTER_PAID_MARK, p.clone());
            }
            stone.set_num(COUNTER_VALUE_MARK, self.ladder.gem_worth_of(&gem));
        }
        rules.add_item(&mut payer.items, stone, false);
        Ok((gem, price))
    }
}

/// `reforgePrice(item)`: its tier's first price doubled for every reforge it has taken; `None` for a piece the
/// Reforge does not take.
pub fn reforge_price(item: &Item) -> Option<Price> {
    let base = match rarity(item) {
        Some("magic") => Price { shards: 2.0, gold: 100.0 },
        Some("rare") => Price { shards: 4.0, gold: 400.0 },
        _ if exalted(item) => Price { shards: 10.0, gold: 2000.0 },
        _ => return None,
    };
    let twice = 2f64.powi(Ladder::reforge_count(item) as i32);
    Some(Price { shards: base.shards * twice, gold: base.gold * twice })
}

/// `honePrice(item)`: its tier's first price doubled for every hone it has taken.
pub fn hone_price(item: &Item) -> Option<Price> {
    let base = match rarity(item) {
        Some("magic") => Price { shards: 1.0, gold: 50.0 },
        Some("rare") => Price { shards: 2.0, gold: 150.0 },
        _ if exalted(item) => Price { shards: 4.0, gold: 500.0 },
        _ => return None,
    };
    let honed = dfo_js::to_int32(item.arith("honed")).max(0);
    let twice = 2f64.powi(honed);
    Some(Price { shards: base.shards * twice, gold: base.gold * twice })
}

/// `makerRows(item)`: an enchantment row that is not its curse's drawback (the Item Maker laid it).
fn maker_rows(item: &Item) -> bool {
    let cursed = item.get("cursed").filter(|c| js::truthy(Some(c)));
    item.get("enchantments").and_then(Value::as_array).is_some_and(|rows| {
        rows.iter().any(|e| {
            !cursed.is_some_and(|c| {
                js::strict_eq(e.get("type"), c.get("type")) && js::strict_eq(e.get("param"), c.get("param"))
            })
        })
    })
}

/// `shortOf(player, price)`: 'shards', 'gold', or `None`.
fn short_of(payer: &Payer, p: Price) -> Option<&'static str> {
    if shards_held(&payer.items) < p.shards {
        Some("shards")
    } else if payer.total_gold() < p.gold {
        Some("gold")
    } else {
        None
    }
}

/// `EXTRACT_PRICE` by grade.
pub fn extract_grade_price(grade: &str) -> Option<f64> {
    match grade {
        "chipped" => Some(50.0),
        "flawed" => Some(100.0),
        "plain" => Some(200.0),
        "flawless" => Some(400.0),
        "perfect" => Some(800.0),
        _ => None,
    }
}

/// `extractPrice(item, at)`: the set gem's grade's price, or `None` for an empty socket.
pub fn extract_price(item: &Item, at: Option<usize>) -> Option<f64> {
    let g = socket_gem(item, at)?;
    extract_grade_price(gem_grade(&g).unwrap_or("plain"))
}

/// src/systems/loot/lootRarity.js `socketGem(item, at)`: the gem in socket `at` (the first set one when `None`).
pub fn socket_gem(item: &Item, at: Option<usize>) -> Option<String> {
    let list = sockets_of(item);
    let v = match at {
        None => list.iter().find(|v| v.as_str().is_some_and(is_gem_id)),
        Some(i) => list.get(i),
    };
    v.and_then(Value::as_str).filter(|s| is_gem_id(s)).map(String::from)
}

/// The socket an unset or extraction empties: `at`, or the first set one (-1 for none).
fn first_gem_at(item: &Item, at: Option<usize>) -> f64 {
    match at {
        Some(i) => i as f64,
        None => sockets_of(item).iter().position(|v| v.as_str().is_some_and(is_gem_id)).map_or(-1.0, |i| i as f64),
    }
}

/// `unbought(item, i)`: socket `i`'s counter mark let go.
fn unbought(item: &mut Item, i: f64) {
    let left: Vec<Value> = item
        .get("socketBought")
        .and_then(Value::as_array)
        .map(|l| l.iter().filter(|e| e.get(0).and_then(Value::as_f64) != Some(i)).cloned().collect())
        .unwrap_or_default();
    if left.is_empty() {
        item.0.shift_remove("socketBought");
    } else {
        item.set("socketBought", Value::Array(left));
    }
}

/// `looseGem(it, gem)`: a gem of the kind the setting may take.
fn loose_gem(it: &Item, gem: &str) -> bool {
    gem_kind_of(it).as_deref() == Some(gem)
        && !it.truthy("questItem")
        && !is_locked(it)
        && !is_equipped(it)
        && !dfo_items::inventory::is_enchanted(it)
}

fn stack(it: &Item) -> f64 {
    match it.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    }
}

fn gem_count(items: &[Item], gem: &str) -> f64 {
    items.iter().fold(0.0, |n, it| n + if loose_gem(it, gem) { stack(it) } else { 0.0 })
}

/// `gemsHeld(items)`: the pack's loose gems, every gem id with its count.
pub fn gems_held(items: &[Item]) -> Vec<(String, f64)> {
    all_gem_ids().iter().map(|g| (g.clone(), gem_count(items, g))).collect()
}

/// `takeGem(items, gem, prefer)`: one loose gem of the kind off the pack (`prefer` first, else from the pack's end).
/// Answers the stone's record and the index it was taken out at, when its last one went.
pub fn take_gem(items: &mut Vec<Item>, gem: &str, prefer: Option<usize>) -> (Option<Item>, Option<usize>) {
    let at = prefer.filter(|&p| items.get(p).is_some_and(|it| loose_gem(it, gem)));
    let at = at.or_else(|| (0..items.len()).rev().find(|&i| loose_gem(&items[i], gem)));
    let Some(i) = at else { return (None, None) };
    let rec = items[i].clone();
    let n = stack(&items[i]);
    if n > 1.0 {
        items[i].set_num("stackCount", n - 1.0);
        (Some(rec), None)
    } else {
        items.remove(i);
        (Some(rec), Some(i))
    }
}
