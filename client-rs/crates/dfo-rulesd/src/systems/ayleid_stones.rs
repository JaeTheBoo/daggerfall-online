//! `src/systems/ayleidStones.js`: the Welkynd Stone (magicka full) and the Varla Stone (every enchanted piece worn made
//! whole), each spent on use. The template rows and the unique-find registrations are data the item registry reads.
//! A found piece's mark (`src/systems/item/foundMark.js` creditOwnMend) and the mend's told line are the host's (`credit`).

use dfo_items::inventory::is_enchanted;
use dfo_items::item::Item;
use serde_json::Value;

use crate::js::{lt, to_number};

pub const WELKYND_STONE_TEMPLATE: i64 = 573;
pub const VARLA_STONE_TEMPLATE: i64 = 574;
pub const WELKYND_STONE_TIER: f64 = 6.0;
pub const VARLA_STONE_TIER: f64 = 10.0;

pub const WELKYND: &str = "The Welkynd Stone flares blue and is spent. Your magicka is full.";
pub const WELKYND_FULL: &str = "Your magicka is already full. The stone would be wasted.";
pub const VARLA_WHOLE: &str = "Every enchanted piece you wear is already whole. The stone would be wasted.";
pub const NOBODY: &str = "Nothing happens.";

/// `STONE_TEXT.varla(n)`.
pub fn varla_text(n: usize) -> String {
    let who = if n == 1 {
        "An enchanted piece you wear is".to_string()
    } else {
        format!("{n} enchanted pieces you wear are")
    };
    format!("The Varla Stone flares and is spent. {who} whole again.")
}

fn template_is(item: Option<&Item>, t: i64) -> bool {
    item.and_then(|i| i.get("templateIndex")).and_then(Value::as_f64) == Some(t as f64)
}
pub fn is_welkynd_stone(item: Option<&Item>) -> bool {
    template_is(item, WELKYND_STONE_TEMPLATE)
}
pub fn is_varla_stone(item: Option<&Item>) -> bool {
    template_is(item, VARLA_STONE_TEMPLATE)
}

/// One of a stack spent, else the stone at `at` taken out of `list` (None: not in it).
fn spend(list: &mut Vec<Item>, at: Option<usize>, stone: &mut Item) {
    let n = stone.get("stackCount").filter(|v| !v.is_null()).map_or(1.0, |v| to_number(Some(v)));
    if n > 1.0 {
        stone.0.insert("stackCount".into(), crate::js::number(n - 1.0));
        if let Some(i) = at.filter(|&i| i < list.len()) {
            list[i] = stone.clone();
        }
        return;
    }
    if let Some(i) = at.filter(|&i| i < list.len()) {
        list.remove(i);
    }
}

/// A body's magicka.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Magicka {
    pub magicka: f64,
    pub max_magicka: f64,
}

/// `useWelkyndStone(item, list, entity)`: magicka full and the stone spent, or why not. `at` the stone's place in
/// `list` (None: not in it).
pub fn use_welkynd_stone(
    stone: &mut Item,
    list: &mut Vec<Item>,
    at: Option<usize>,
    entity: Option<&mut Magicka>,
) -> &'static str {
    let Some(e) = entity else { return NOBODY };
    let max = if e.max_magicka.is_nan() { 0.0 } else { e.max_magicka };
    let now = if e.magicka.is_nan() { 0.0 } else { e.magicka };
    if !(max > 0.0) || now >= max {
        return WELKYND_FULL;
    }
    e.magicka = max;
    spend(list, at, stone);
    WELKYND
}

/// `varlaMends(entity)`: the worn pieces the stone would mend - enchanted, a finite most, worn below it.
pub fn varla_mends(worn: &[Option<Item>]) -> Vec<usize> {
    (0..worn.len())
        .filter(|&i| {
            worn[i].as_ref().is_some_and(|it| {
                let max = it.get("maxCondition");
                let cur = it.get("currentCondition").filter(|v| !v.is_null()).or(max);
                is_enchanted(it) && max.and_then(Value::as_f64).is_some_and(f64::is_finite) && lt(cur, max)
            })
        })
        .collect()
}

/// `useVarlaStone(item, list, entity)`: every enchanted piece worn made whole (each handed to `credit` with its
/// condition before) and the stone spent; None for no wearer.
pub fn use_varla_stone(
    stone: &mut Item,
    list: &mut Vec<Item>,
    at: Option<usize>,
    worn: Option<&mut [Option<Item>]>,
    credit: &mut dyn FnMut(&mut Item, Option<Value>),
) -> String {
    let Some(worn) = worn else { return NOBODY.into() };
    let pieces = varla_mends(worn);
    if pieces.is_empty() {
        return VARLA_WHOLE.into();
    }
    let was: Vec<Option<Value>> =
        pieces.iter().map(|&i| worn[i].as_ref().and_then(|it| it.get("currentCondition").cloned())).collect();
    for &i in &pieces {
        if let Some(it) = worn[i].as_mut() {
            let max = it.get("maxCondition").cloned().unwrap_or(Value::Null);
            it.0.insert("currentCondition".into(), max);
        }
    }
    for (q, &i) in pieces.iter().enumerate() {
        if let Some(it) = worn[i].as_mut() {
            credit(it, was[q].clone());
        }
    }
    spend(list, at, stone);
    varla_text(pieces.len())
}
