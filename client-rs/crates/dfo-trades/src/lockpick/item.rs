//! The lockpick (`src/systems/lockpick/lockpickItem.js`, its row `lockpickRow.js`, and who hears a lock opened,
//! `lockpickHeard.js`): template 584, miscellany, stacked. A lock in Steal mode needs one, and a pick that snaps is gone.
//! Its picture is drawn by the second thread.

use dfo_items::inventory::{get_item, GetItem};
use dfo_items::{Item, ItemRules};
use dfo_society::guild_words::{t, Words};
use dfo_travel::js::num_str;
use serde_json::{Map, Value};

/// Template 584.
pub const LOCKPICK_TEMPLATE: i64 = 584;
pub const LOCKPICK_GROUP: &str = "UselessItems2";
/// The stack a General Store's or a Pawn Shop's counter keeps.
pub const ENDLESS_LOCKPICK_STACK: f64 = 25.0;
/// The picks a class that holds Lockpicking sets out with, and is given once from before the lockpick.
pub const LOCKPICK_KIT: f64 = 5.0;
/// The gift's mark a save carries once its character has had it.
pub const LOCKPICK_GIFT: f64 = 1.0;
/// The Lockpicking skill's id.
pub const LOCKPICKING: f64 = dfo_sheet::skills::id::LOCKPICKING as f64;

/// The row the item law reads (`LOCKPICK_LAW_ROW`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LawRow {
    pub index: i64,
    pub base_weight: f64,
    pub hit_points: f64,
    pub base_price: f64,
    pub rarity: f64,
    pub stackable: bool,
}
pub const LOCKPICK_LAW_ROW: LawRow = LawRow {
    index: LOCKPICK_TEMPLATE,
    base_weight: 0.05,
    hit_points: 100.0,
    base_price: 12.0,
    rarity: 20.0,
    stackable: true,
};

/// A rogue's pockets: (mobile type, chance 0..1, the most picks) - one to `most`, evenly.
pub const ROGUE_LOCKPICKS: [(i64, f64, f64); 7] = [
    (135, 0.6, 3.0),
    (138, 0.6, 3.0),
    (136, 0.3, 2.0),
    (133, 0.25, 2.0),
    (137, 0.25, 2.0),
    (139, 0.25, 2.0),
    (134, 0.15, 1.0),
];

/// `Number(v)` as JS reads a JSON value (absent is NaN).
pub(crate) fn number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) if s.trim().is_empty() => 0.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    }
}
/// `Math.trunc(Number(v) || d)`.
fn trunc_or(v: Option<&Value>, d: f64) -> f64 {
    let x = number(v);
    (if x.is_nan() || x == 0.0 { d } else { x }).trunc()
}

/// `isLockpick(item)`: its template and its group.
pub fn is_lockpick(item: &Item) -> bool {
    item.is(LOCKPICK_GROUP, LOCKPICK_TEMPLATE)
}
/// A fresh mint of a template with its name, value and condition, as `mintCondition(setItemFields(...))` makes it.
pub(crate) fn mint(rules: &ItemRules, group: &str, template: i64, n: f64) -> Item {
    let mut it = Item::new(group, template);
    if let Some(name) = rules.book.of(Some(template as f64)).and_then(|tp| tp.name.clone()) {
        it.set("name", Value::from(name));
    }
    let v = rules.item_value_of(&it);
    it.set_num("value", v);
    rules.mint_condition(&mut it);
    it.set_num("stackCount", 1f64.max(if n.is_nan() || n == 0.0 { 1.0 } else { n }.trunc()));
    it
}
/// `lockpicks(n)`: `n` lockpicks (at least one), one stack.
pub fn lockpicks(rules: &ItemRules, n: f64) -> Item {
    mint(rules, LOCKPICK_GROUP, LOCKPICK_TEMPLATE, n)
}
/// `lockpickCount(items)`: every stack together.
pub fn lockpick_count(items: &[Item]) -> f64 {
    items.iter().filter(|it| is_lockpick(it)).fold(0.0, |n, it| n + 1f64.max(trunc_or(it.get("stackCount"), 1.0)))
}
/// `spendLockpick`: one pick gone from the pack. Answers whether there was one.
pub fn spend_lockpick(items: &mut Vec<Item>) -> bool {
    let Some(i) = get_item(items, LOCKPICK_GROUP, LOCKPICK_TEMPLATE, GetItem::default()) else {
        return false;
    };
    let n = items[i].num_or("stackCount", 1.0);
    if n > 1.0 {
        items[i].set_num("stackCount", n - 1.0);
    } else {
        items.remove(i);
    }
    true
}
/// `stack.stackCount ?? 1`, kept as the value it is.
fn count_of(it: &Item) -> Value {
    match it.get("stackCount") {
        None | Some(Value::Null) => Value::from(1),
        Some(v) => v.clone(),
    }
}
/// `ensureEndlessLockpicks(items)`: the counter's stack stood whole.
pub fn ensure_endless_lockpicks(rules: &ItemRules, items: &mut Vec<Item>) {
    match items.iter_mut().find(|it| is_lockpick(it)) {
        None => items.push(lockpicks(rules, ENDLESS_LOCKPICK_STACK)),
        Some(stack) => {
            if number(Some(&count_of(stack))) < ENDLESS_LOCKPICK_STACK {
                stack.set_num("stackCount", ENDLESS_LOCKPICK_STACK);
            }
        }
    }
}
/// `restockLockpicks(items, took)`: an online counter's picks stood back by what a purchase took, never past the
/// whole stack. Answers 1 when the counter changed.
pub fn restock_lockpicks(rules: &ItemRules, items: &mut Vec<Item>, took: f64) -> u8 {
    if took.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return 0;
    }
    let Some(stack) = items.iter_mut().find(|it| is_lockpick(it)) else {
        items.push(lockpicks(rules, ENDLESS_LOCKPICK_STACK.min(took)));
        return 1;
    };
    let was = count_of(stack);
    if number(Some(&was)) >= ENDLESS_LOCKPICK_STACK {
        return 0;
    }
    // `was + took`: a count kept as text is joined to, as JS's `+` does
    let sum = match &was {
        Value::String(s) => number(Some(&Value::from(format!("{s}{}", num_str(took))))),
        v => number(Some(v)) + took,
    };
    stack.set_num("stackCount", ENDLESS_LOCKPICK_STACK.js_min_nan(sum));
    1
}
trait MinNan {
    fn js_min_nan(self, o: f64) -> f64;
}
impl MinNan for f64 {
    fn js_min_nan(self, o: f64) -> f64 {
        if o.is_nan() {
            f64::NAN
        } else {
            self.min(o)
        }
    }
}

/// `careerPicksLocks(entity)`: whether the class holds Lockpicking, primary, major or minor.
pub fn career_picks_locks(entity: &Value) -> bool {
    let Some(c) = entity.get("career").filter(|c| c.is_object()) else {
        return false;
    };
    ["primarySkills", "majorSkills", "minorSkills"]
        .iter()
        .any(|k| c.get(*k).and_then(Value::as_array).is_some_and(|l| l.iter().any(|v| v.as_f64() == Some(LOCKPICKING))))
}
fn items_of(entity: &Value) -> Vec<Item> {
    entity
        .get("items")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |l| l.iter().filter_map(Item::from_value).collect())
}
/// `giveStartingLockpicks(entity)`: the kit for a class that holds Lockpicking. Answers whether it was given.
pub fn give_starting_lockpicks(rules: &ItemRules, entity: &mut Map<String, Value>) -> bool {
    let whole = Value::Object(entity.clone());
    if !career_picks_locks(&whole) {
        return false;
    }
    let mut items = items_of(&whole);
    rules.add_item(&mut items, lockpicks(rules, LOCKPICK_KIT), false);
    entity.insert("items".into(), Value::Array(items.iter().map(Item::to_value).collect()));
    true
}
/// `giveLockpickGift(entity)`: a character from before the lockpick marked and given the kit, once. Answers the picks.
pub fn give_lockpick_gift(rules: &ItemRules, entity: &mut Value) -> f64 {
    let Some(m) = entity.as_object_mut() else {
        return 0.0;
    };
    let had =
        m.get("lockpickGift").and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9007199254740991.0);
    if had.unwrap_or(0.0) >= LOCKPICK_GIFT {
        return 0.0;
    }
    m.insert("lockpickGift".into(), Value::from(LOCKPICK_GIFT as i64));
    if give_starting_lockpicks(rules, m) {
        LOCKPICK_KIT
    } else {
        0.0
    }
}
/// `rogueLockpicks(items, basics, rolls)`: a rogue's pockets by its mobile type, on the loot's own dice.
pub fn rogue_lockpicks(
    rules: &ItemRules,
    items: &mut Vec<Item>,
    mobile_type: i64,
    rolls: &mut dyn FnMut() -> f64,
) -> f64 {
    let Some(&(_, chance, most)) = ROGUE_LOCKPICKS.iter().find(|r| r.0 == mobile_type) else {
        return 0.0;
    };
    if rolls().partial_cmp(&chance) != Some(std::cmp::Ordering::Less) {
        return 0.0;
    }
    let n = 1.0 + (most - 1.0).min((rolls() * most).floor());
    rules.add_item(items, lockpicks(rules, n), false);
    n
}

/// The card's lines (`LOCKPICK_TEXT.card`).
pub fn lockpick_card(w: &dyn Words) -> Vec<String> {
    vec![
        t(w, "lockpick.item.what", "A thin steel pick and a tension wrench, for locks that are not yours.", &[]),
        t(
            w,
            "lockpick.item.use",
            "In Steal mode, activate a locked door, chest or crate to pick it. A pick can snap.",
            &[],
        ),
    ]
}
/// The pack's Use (`LOCKPICK_TEXT.use`).
pub fn lockpick_use(w: &dyn Words) -> String {
    t(
        w,
        "lockpick.item.useLine",
        "Switch to Steal mode and activate a locked door, chest or crate to pick its lock.",
        &[],
    )
}

/// A lock opened in its window: its key and the picks snapped on it first (`lockpickHeard.js`). The game server counts
/// the snaps, so the shadow listens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockOpened {
    pub key: String,
    pub snaps: u32,
}
