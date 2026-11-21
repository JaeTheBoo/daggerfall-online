//! The store's "move all" (`src/ui/storeBulk.js`): what each item's transfer plan says the bulk move does with it,
//! and the walk over a list that stops on a hard refusal. The plan itself is src/systems/item/itemTransfer.js's; the
//! move is sent as the usual transfer intents.

use serde_json::{json, Value};

use crate::js::{t, truthy};

/// `CONTAINER_LIST_CAP` (src/systems/loot/loot.js LOOT_LIST_MAX): the most rows a container holds.
pub const CONTAINER_LIST_CAP: usize = dfo_items::loot::LOOT_LIST_MAX;

/// `containerFull()`.
pub fn container_full() -> String {
    t("inventory.store.containerFull", "This container cannot hold any more.", &json!({}))
}

/// The refusals that end a bulk move (`STOP`): the next item would meet them too.
pub const STOP: [&str; 4] = ["cannotCarry", "wagonFull", "packFull", "packGone"];

/// `listAtCap(dest, item, cap)`: the list is at its cap and no row there takes the item onto its stack.
/// `stacks_with(held, item)` is the inventory's stacking test; `same(held)` whether `held` is the item itself.
pub fn list_at_cap<T>(
    dest: &[T],
    cap: Option<usize>,
    same: impl Fn(&T) -> bool,
    stacks_with: impl Fn(&T) -> bool,
) -> bool {
    match cap {
        Some(cap) if dest.len() >= cap => !dest.iter().any(|h| !same(h) && stacks_with(h)),
        _ => false,
    }
}

/// `bulkVerdict(item, plan)`: skip, stop, partial or move.
pub fn bulk_verdict(item: &Value, plan: &Value) -> &'static str {
    if !truthy(Some(plan)) || truthy(plan.get("map")) || truthy(plan.get("claimsChoice")) {
        return "skip";
    }
    if !truthy(plan.get("ok")) {
        let reason = plan["refusal"]["reason"].as_str().unwrap_or("");
        return if STOP.contains(&reason) { "stop" } else { "skip" };
    }
    let stack = match item.get("stackCount") {
        None | Some(Value::Null) => json!(1),
        Some(s) => s.clone(),
    };
    let amount = match plan.get("amount") {
        None | Some(Value::Null) => stack.clone(),
        Some(a) => a.clone(),
    };
    if crate::js::lt(Some(&amount), Some(&stack)) {
        "partial"
    } else {
        "move"
    }
}

/// One item's decision: its verdict and the refusal's words, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkDecision {
    pub verdict: &'static str,
    pub refusal_text: Option<String>,
}

/// `runBulk(items, decide, commit)`: moves until a stop or a partial move; answers how many moved and the notice
/// (the stop's words, else the first skip's when nothing moved).
pub fn run_bulk<T>(
    items: &[T],
    decide: impl Fn(&T) -> BulkDecision,
    mut commit: impl FnMut(&T, &BulkDecision),
) -> (usize, Option<String>) {
    let mut moved = 0;
    let mut stop_text: Option<String> = None;
    let mut skip_text: Option<String> = None;
    for item in items {
        let d = decide(item);
        match d.verdict {
            "skip" => {
                // `skipText ??= ...`: the first skip that has words
                if skip_text.is_none() {
                    skip_text = d.refusal_text.clone();
                }
                continue;
            }
            "stop" => {
                stop_text = d.refusal_text.clone().or(stop_text);
                break;
            }
            _ => {}
        }
        commit(item, &d);
        moved += 1;
        if d.verdict == "partial" {
            break;
        }
    }
    let notice = stop_text.or(if moved > 0 { None } else { skip_text });
    (moved, notice)
}
