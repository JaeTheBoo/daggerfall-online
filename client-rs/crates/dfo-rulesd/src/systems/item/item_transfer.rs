//! A piece moved between the pack and a container (src/systems/item/itemTransfer.js): the plans that say whether a take,
//! a store or a gold drop goes through and how much of it, the split-amount box, the quest-item twin and refusal
//! tests, and the move itself. Each plan answers the JS's own shape (`{ ok, refusal, amount, ... }`) as JSON.
//!
//! The host hands in what the JS reads off live objects: the taker's carry limit (`entityMaxEncumbrance`) and the
//! weight it already carries besides the bag (gold and pending claims), whether a list is the room's shared one
//! (`isRoomCarried`), a remains list's owner (`REMAINS_LIST`), and the quest machine's answer for a quest item
//! (`questTransferRefused` over `getQuest`, which also marks the quest's item). A split that mints a new piece
//! (src/systems/inventory.js splitStack: a painting's message, a card's worth) is the host's closure in [`apply_transfer`].

use dfo_items::inventory::{can_hold_amount, is_gold_pieces, is_summoned, GOLD_PIECE_WEIGHT_KG};
use dfo_items::{Item, ItemRules};
use serde_json::{json, Map, Value};

/// ItemHelper.WagonKgLimit, the Small Cart's (`WAGON_KG_LIMIT`).
pub const WAGON_KG_LIMIT: f64 = 750.0;
/// The most one gold pile a shared room's word carries (`LOOT_STACK_MAX`).
pub const LOOT_STACK_MAX: f64 = dfo_items::loot::LOOT_STACK_MAX;
/// The split box's most digits (`SPLIT_INPUT_MAX`).
pub const SPLIT_INPUT_MAX: usize = 8;
pub const CANNOT_HOLD_TEXT: &str = "Your wagon cannot hold any more stuff.";
pub const CANNOT_CARRY_TEXT: &str = "You cannot carry any more stuff.";
pub const SPELLBOOK_KEPT_TEXT: &str = "Your spellbook never leaves you.";
const CANNOT_REMOVE_TEXT: &str = "You cannot remove this item.";
const GOLD_TEMPLATE: f64 = dfo_items::inventory::GOLD_TEMPLATE as f64;
const SPELLBOOK_TEMPLATE: f64 = 132.0;
const MAP_TEMPLATE: f64 = 287.0;
const BAG_TEMPLATE: f64 = 600.0;

/// `REFUSAL[reason]`: a refusal's reason and its line.
pub fn refusal(reason: &str) -> Value {
    let text: Option<String> = match reason {
        "summoned" | "questItem" => Some(CANNOT_REMOVE_TEXT.into()),
        "remains" => Some("These are the remains of your blood. Carry them home, or leave them where they lie.".into()),
        "spellbook" => Some(SPELLBOOK_KEPT_TEXT.into()),
        "wagonFull" => Some(CANNOT_HOLD_TEXT.into()),
        "cannotCarry" => Some(CANNOT_CARRY_TEXT.into()),
        "bagLoaded" => Some("Empty your Materials Bag first.".into()),
        "secondBag" => Some("You already have a Materials Bag.".into()),
        "questTwin" => Some("You already have this quest item.".into()),
        "sharedGoldFull" => Some(shared_gold_full_text()),
        _ => None,
    };
    json!({ "reason": reason, "text": text })
}

fn grouped(n: f64) -> String {
    // shortcut: en-US grouping of whole numbers only, as the room's counts are; a fraction reads plain.
    if n.fract() != 0.0 || !n.is_finite() || n.abs() >= 1e21 {
        return dfo_rulesc::js::number_to_string(n);
    }
    let s = format!("{}", n.abs() as u64);
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

pub fn wagon_full_gold_text(n: f64) -> String {
    format!("Your wagon could only hold {} gold pieces.", dfo_rulesc::js::number_to_string(n))
}
pub fn pack_full_text(name: &str) -> String {
    format!("{} cannot carry any more.", if name.is_empty() { "Your companion" } else { name })
}
pub fn pack_full_gold_text(name: &str, n: f64) -> String {
    let who = if name.is_empty() { "Your companion" } else { name };
    format!("{who} could only carry {} gold pieces.", dfo_rulesc::js::number_to_string(n))
}
pub fn pack_gone_text(name: &str) -> String {
    format!("{} is no longer with you.", if name.is_empty() { "Your companion" } else { name })
}
pub fn shared_gold_text(n: f64) -> String {
    format!(
        "Only {} more gold pieces fit here. Everyone here shares this container, and one pile of gold in it holds no more than {}.",
        grouped(n),
        grouped(LOOT_STACK_MAX)
    )
}
pub fn shared_gold_full_text() -> String {
    format!(
        "No more gold fits here. Everyone here shares this container, and one pile of gold in it holds no more than {}.",
        grouped(LOOT_STACK_MAX)
    )
}
/// `HOW_MANY_ITEMS(max)`.
pub fn how_many_items(max: f64) -> String {
    format!("Pick how many items (max {})?", dfo_rulesc::js::number_to_string(max))
}

fn stack_of(item: &Item) -> f64 {
    match item.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    }
}
fn is_template(item: &Item, t: f64) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(t)
}
fn group_is(item: &Item, g: &str) -> bool {
    item.get("group").and_then(Value::as_str) == Some(g)
}
/// src/systems/useItem.js `isMap`: template 287 in MiscItems or Maps.
pub fn is_map(item: &Item) -> bool {
    (group_is(item, "MiscItems") || group_is(item, "Maps")) && is_template(item, MAP_TEMPLATE)
}
/// `isKeptSpellbook(item)`: the character's own spellbook, which never leaves it.
pub fn is_kept_spellbook(item: &Item) -> bool {
    is_template(item, SPELLBOOK_TEMPLATE)
        && group_is(item, "MiscItems")
        && !dfo_rulesc::js::truthy(item.get("questItem"))
}
fn is_bag_item(item: &Item) -> bool {
    is_template(item, BAG_TEMPLATE) && group_is(item, "UselessItems2")
}
fn quest_item(item: &Item) -> bool {
    dfo_rulesc::js::truthy(item.get("questItem"))
}

/// A list with, maybe, the piece being moved at one index (the JS's `x !== item`).
#[derive(Clone, Copy)]
pub struct ListRef<'a> {
    pub items: &'a [Item],
    pub moving: Option<usize>,
}

fn others<'a>(l: &ListRef<'a>) -> impl Iterator<Item = &'a Item> + 'a {
    let skip = l.moving;
    l.items.iter().enumerate().filter(move |(i, _)| Some(*i) != skip).map(|(_, x)| x)
}

/// src/net/bagLaw.js `holdsOtherBag(lists, item)`: a Materials Bag other than the one moving.
pub fn holds_other_bag(lists: &[ListRef]) -> bool {
    lists.iter().any(|l| others(l).any(is_bag_item))
}

/// `holdsQuestTwin(lists, item)`: another piece of the same quest's same item is held already.
pub fn holds_quest_twin(lists: &[ListRef], item: &Item) -> bool {
    if !quest_item(item) {
        return false;
    }
    let name = |x: &Item| x.get("questSymbol").and_then(|s| s.get("name")).cloned().unwrap_or(Value::Null);
    let (uid, n) = (item.get("questUID").cloned().unwrap_or(Value::Null), name(item));
    lists.iter().any(|l| {
        others(l).any(|x| {
            quest_item(x)
                && dfo_rulesc::js::strict_eq(x.get("questUID").or(Some(&Value::Null)), Some(&uid))
                && dfo_rulesc::js::strict_eq(Some(&name(x)), Some(&n))
        })
    })
}

/// The quest machine's item, as `questTransferRefused` reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuestItemView {
    pub allow_drop: bool,
    pub made_permanent: bool,
    /// The quest is shelved (`shelvedAt != null`).
    pub shelved: bool,
}

/// What `questTransferRefused` writes besides its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestMark {
    None,
    /// `questItem.playerDropped = true`.
    Dropped,
    /// `questItem.playerDropped = false`.
    Picked,
}

/// `questTransferRefused(item, { fromLocal, toWagon, getQuest, trade })`: whether the quest keeps the piece where it
/// is, the mark it writes, and whether the piece is made permanent. `quest` is `getQuest(uid).getItem(symbol)`,
/// None when the quest has none; `can_drop` is the GUI/CanDropQuestItems setting.
pub fn quest_transfer_refused(
    item: &Item,
    quest: Option<QuestItemView>,
    from_local: bool,
    to_wagon: bool,
    trade: bool,
    can_drop: bool,
) -> (bool, QuestMark, bool) {
    if !quest_item(item) {
        return (false, QuestMark::None, false);
    }
    if let Some(q) = quest {
        if !trade && from_local && q.shelved && !q.made_permanent {
            return (false, QuestMark::None, false);
        }
    }
    if !can_drop && (quest.is_none() || (!quest.unwrap().allow_drop && from_local)) {
        return (true, QuestMark::None, false);
    }
    let Some(q) = quest else { return (false, QuestMark::None, false) };
    let mark = if q.allow_drop && from_local && !to_wagon {
        QuestMark::Dropped
    } else if !from_local {
        QuestMark::Picked
    } else {
        QuestMark::None
    };
    (false, mark, q.made_permanent)
}

/// A companion or a bag the pack's store goes into (src/systems/inventorySession.js storeCapacityOf's shape).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capacity {
    pub kg: f64,
    pub gone: bool,
    pub name: String,
}

fn pack_full(c: &Capacity) -> Value {
    if c.gone {
        json!({ "reason": "packGone", "text": pack_gone_text(&c.name) })
    } else {
        json!({ "reason": "packFull", "text": pack_full_text(&c.name) })
    }
}

fn no(r: Value) -> Value {
    json!({ "ok": false, "refusal": r })
}

/// `sharedGoldRoom(remote)`: the gold a shared room's one pile still takes.
pub fn shared_gold_room(rules: &ItemRules, remote: &[Item]) -> f64 {
    let gold = Item(
        json!({ "group": "Currency", "templateIndex": GOLD_TEMPLATE, "name": "Gold Pieces", "value": 1, "stackCount": 1 })
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    let onto = rules.find_existing_stack(remote, &gold).map_or(0.0, |i| stack_of(&remote[i]));
    dfo_motor::jsmath::max(0.0, LOOT_STACK_MAX - onto)
}

/// What a gold drop reads besides the typed amount.
#[derive(Clone, Debug, Default)]
pub struct DropGold<'a> {
    pub carried: f64,
    pub using_wagon: bool,
    pub remote: &'a [Item],
    /// `isRoomCarried(remote)`: the room's shared list.
    pub shared: bool,
    pub ground_refusal: Option<String>,
    pub store_refusal: Option<String>,
    pub capacity: Option<Capacity>,
    /// The driven wagon's own limit (`wagonKg`), WAGON_KG_LIMIT by default.
    pub wagon_kg: Option<f64>,
}

/// `planDropGold(text, opts)`: how much of the typed gold goes down, and the line when less than asked fits.
pub fn plan_drop_gold(rules: &ItemRules, text: &str, o: &DropGold) -> Value {
    let refused = |r: Value| json!({ "ok": false, "refusal": r, "notice": null });
    if let Some(g) = o.ground_refusal.as_ref().filter(|_| !o.using_wagon) {
        return refused(json!({ "reason": "ground", "text": g }));
    }
    if let Some(s) = &o.store_refusal {
        return refused(json!({ "reason": "store", "text": s }));
    }
    let asked = if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        dfo_rulesc::js::string_to_number(text)
    } else {
        0.0
    };
    if asked < 1.0 || asked > o.carried {
        return refused(refusal("badAmount"));
    }
    let load = rules.total_weight(o.remote);
    if let Some(c) = o.capacity.as_ref().filter(|_| !o.using_wagon) {
        if c.gone {
            let r = pack_full(c);
            let t = r["text"].clone();
            return json!({ "ok": false, "refusal": r, "notice": t });
        }
        let can = can_hold_amount(o.carried, GOLD_PIECE_WEIGHT_KG, c.kg, load);
        let notice = (asked > can).then(|| pack_full_gold_text(&c.name, dfo_motor::jsmath::max(0.0, can)));
        let amount = dfo_motor::jsmath::min(asked, can);
        if amount < 1.0 {
            return json!({ "ok": false, "refusal": pack_full(c), "notice": notice });
        }
        return json!({ "ok": true, "amount": amount, "notice": notice });
    }
    if !o.using_wagon && o.shared {
        let room = shared_gold_room(rules, o.remote);
        let amount = dfo_motor::jsmath::min(asked, room);
        if amount < 1.0 {
            return json!({ "ok": false, "refusal": refusal("sharedGoldFull"), "notice": shared_gold_full_text() });
        }
        return json!({ "ok": true, "amount": amount, "notice": (asked > room).then(|| shared_gold_text(room)) });
    }
    if !o.using_wagon {
        return json!({ "ok": true, "amount": asked, "notice": null });
    }
    let can = can_hold_amount(o.carried, GOLD_PIECE_WEIGHT_KG, o.wagon_kg.unwrap_or(WAGON_KG_LIMIT), load);
    let notice = (asked > can).then(|| wagon_full_gold_text(can));
    let amount = dfo_motor::jsmath::min(asked, can);
    if amount < 1.0 {
        return json!({ "ok": false, "refusal": refusal("wagonFull"), "notice": notice });
    }
    json!({ "ok": true, "amount": amount, "notice": notice })
}

/// What a store reads besides the piece.
#[derive(Clone, Debug, Default)]
pub struct Store<'a> {
    pub remote: &'a [Item],
    /// The remains list's owner (`remote[REMAINS_LIST]`), None for any other list.
    pub remote_remains: Option<Value>,
    pub using_wagon: bool,
    pub choose_one: bool,
    pub dry_run: bool,
    pub ground_refusal: Option<String>,
    pub store_refusal: Option<String>,
    pub capacity: Option<Capacity>,
    pub bag_loaded: bool,
    pub wagon_kg: Option<f64>,
}

/// `planStore(item, opts)`: a piece from the pack into a container. `quest_refused` is questTransferRefused's
/// answer for the piece (asked only when not a dry run).
pub fn plan_store(
    rules: &ItemRules,
    item: Option<&Item>,
    o: &Store,
    quest_refused: &mut dyn FnMut(&Item) -> bool,
) -> Value {
    let Some(item) = item else { return no(refusal("missing")) };
    if o.bag_loaded && is_bag_item(item) {
        return no(refusal("bagLoaded"));
    }
    if let Some(g) = &o.ground_refusal {
        return no(json!({ "reason": "ground", "text": g }));
    }
    if let Some(s) = &o.store_refusal {
        return no(json!({ "reason": "store", "text": s }));
    }
    if group_is(item, "Transportation") {
        return no(refusal("transport"));
    }
    if is_kept_spellbook(item) && !o.using_wagon {
        return no(refusal("spellbook"));
    }
    if is_summoned(item) {
        return no(refusal("summoned"));
    }
    if let Some(r) = item.get("legacyRemains").filter(|r| dfo_rulesc::js::truthy(Some(r))) {
        // None on either side is the JS's undefined: equal only to itself
        let same = match (o.remote_remains.as_ref(), r.get("of")) {
            (None, None) => true,
            (a, b) => a.is_some() && b.is_some() && dfo_rulesc::js::strict_eq(a, b),
        };
        if !o.using_wagon && !same {
            return no(refusal("remains"));
        }
    }
    let stack = stack_of(item);
    if is_map(item) {
        return json!({ "ok": true, "map": true, "amount": stack });
    }
    let unit = rules.effective_unit_weight_kg(item);
    let load = rules.total_weight(o.remote);
    if let Some(c) = o.capacity.as_ref().filter(|_| !o.using_wagon) {
        if c.gone || can_hold_amount(stack, unit, c.kg, load) <= 0.0 {
            return no(pack_full(c));
        }
    }
    if !o.dry_run && quest_refused(item) {
        return no(refusal("questItem"));
    }
    if o.choose_one {
        return no(refusal("chooseOnePile"));
    }
    if o.using_wagon {
        let can = can_hold_amount(stack, unit, o.wagon_kg.unwrap_or(WAGON_KG_LIMIT), load);
        if can <= 0.0 {
            return no(refusal("wagonFull"));
        }
        return json!({ "ok": true, "amount": dfo_motor::jsmath::min(can, stack), "sound": "click" });
    }
    if let Some(c) = &o.capacity {
        let can = can_hold_amount(stack, unit, c.kg, load);
        if c.gone || can <= 0.0 {
            return no(pack_full(c));
        }
        return json!({ "ok": true, "amount": dfo_motor::jsmath::min(can, stack), "sound": "click" });
    }
    json!({ "ok": true, "amount": stack, "sound": "click" })
}

/// The character taking a piece, as `planTake` reads `entity`.
#[derive(Clone, Debug, Default)]
pub struct Taker<'a> {
    pub items: &'a [Item],
    pub wagon_items: Option<&'a [Item]>,
    pub bag_items: Option<&'a [Item]>,
    /// The piece's index in the wagon when the take is from the character's own wagon (`ownWagon`).
    pub own_wagon_at: Option<usize>,
    /// `entityMaxEncumbrance(entity)`.
    pub max_kg: f64,
    /// `goldPiecesOf(entity) * GOLD_PIECE_WEIGHT_KG + claimedCarryKg(entity)`.
    pub extra_kg: f64,
}

/// `planTake(item, opts)`: the piece at `at` in `bag` into the character (None: no character, the whole stack).
#[allow(clippy::too_many_arguments)]
pub fn plan_take(
    rules: &ItemRules,
    bag: &[Item],
    at: usize,
    taker: Option<&Taker>,
    equip: bool,
    choose_one: bool,
    using_wagon: bool,
    dry_run: bool,
    quest_refused: &mut dyn FnMut(&Item) -> bool,
) -> Value {
    let Some(item) = bag.get(at) else { return no(refusal("missing")) };
    if is_summoned(item) {
        return no(refusal("summoned"));
    }
    if is_map(item) {
        return json!({ "ok": true, "map": true, "amount": stack_of(item) });
    }
    let bag_ref = ListRef { items: bag, moving: Some(at) };
    let wagon =
        taker.and_then(|t| t.wagon_items).map(|w| ListRef { items: w, moving: taker.and_then(|t| t.own_wagon_at) });
    let own_wagon = taker.is_some_and(|t| t.own_wagon_at.is_some());
    let mut bags = vec![bag_ref];
    bags.extend(wagon);
    if is_bag_item(item) && !own_wagon && holds_other_bag(&bags) {
        return no(refusal("secondBag"));
    }
    let mut lists = vec![bag_ref];
    if let Some(t) = taker {
        lists.push(ListRef { items: t.items, moving: None });
        lists.extend(wagon);
        lists.extend(t.bag_items.map(|b| ListRef { items: b, moving: None }));
    }
    if holds_quest_twin(&lists, item) {
        return no(refusal("questTwin"));
    }
    if !dry_run && quest_refused(item) {
        return no(refusal("questItem"));
    }
    let stack = stack_of(item);
    let can = match taker {
        Some(t) => {
            can_hold_amount(stack, rules.effective_unit_weight_kg(item), t.max_kg, rules.total_weight(bag) + t.extra_kg)
        }
        None => stack,
    };
    if can <= 0.0 {
        return no(refusal("cannotCarry"));
    }
    json!({
        "ok": true,
        "amount": dfo_motor::jsmath::min(can, stack),
        "sound": if is_gold_pieces(item) { "gold" } else { "click" },
        "equip": equip,
        "claimsChoice": choose_one && !using_wagon,
    })
}

/// `parseSplitAmount(text, max)`: a whole count in 1..=max, or None.
pub fn parse_split_amount(text: Option<&str>, max: f64) -> Option<f64> {
    let t = dfo_rulesc::js::trim(text.unwrap_or(""));
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = dfo_rulesc::js::string_to_number(t);
    (n.trunc() == n && n.is_finite() && n >= 1.0 && n <= max).then_some(n)
}

/// `splitRequired(item, amount, controlDown)`: the move takes part of a stack.
pub fn split_required(item: Option<&Item>, amount: f64, control_down: bool) -> bool {
    let stack = item.map_or(1.0, stack_of);
    stack > 1.0 && (amount < stack || control_down)
}

/// src/systems/inventory.js splitStack: the part of the piece at the index, minted as a new piece and the rest left behind (the
/// stack's count lowered). The host may push the part onto the list as splitStack does; a caller that keeps the part
/// in the list checks the length and never pushes it twice. None: no minted part, the caller splits plainly.
pub type SplitStack<'a> = dyn FnMut(&mut Vec<Item>, usize, f64) -> Option<Item> + 'a;

/// `_applyTransfer`'s move (the non-gold path): `plan_amount` of the piece at `at` in `from` lands in `to`, merged
/// into a stack unless `to` is `unstacked`; a quest piece goes to the front. `split` is src/systems/inventory.js splitStack,
/// which may mint the part as a new piece (None: the plain split, the rest left behind). Answers the moved piece.
pub fn apply_transfer(
    rules: &ItemRules,
    from: &mut Vec<Item>,
    at: usize,
    plan_amount: f64,
    to: &mut Vec<Item>,
    unstacked: bool,
    split: &mut SplitStack,
) -> Option<Item> {
    let stack = stack_of(from.get(at)?);
    let moved = if plan_amount >= stack {
        from.remove(at)
    } else if let Some(minted) = split(from, at, plan_amount) {
        minted
    } else {
        let item = &mut from[at];
        item.0.insert("stackCount".into(), json!(stack - plan_amount));
        let mut part: Map<String, Value> = item.0.clone();
        part.insert("stackCount".into(), json!(plan_amount));
        Item(part)
    };
    if unstacked {
        to.push(moved.clone());
    } else {
        let front = quest_item(&moved);
        rules.add_item(to, moved.clone(), front);
    }
    Some(moved)
}
