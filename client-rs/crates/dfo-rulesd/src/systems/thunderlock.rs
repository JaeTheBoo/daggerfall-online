//! `src/systems/thunderlock.js`: the Dwemer Pellets' count, their spending and a find's stack. The gun's and the
//! pellets' mints are dfo-loot `spoils::kit`; the pictures, sounds and muzzle light are the page's.

use dfo_items::item::Item;
use dfo_items::weapons::PELLET_TEMPLATE;

use crate::js;

/// `FIND_MIN_TIER`: the gun's find's tier (it finds nothing now).
pub const FIND_MIN_TIER: f64 = 4.0;
/// `PELLET_FIND_WEIGHTS`: the pellets' find, per mille of a list.
pub const PELLET_FIND_WEIGHTS: (f64, f64, f64) = (6.0, 2.5, 60.0);
pub const PELLET_FIND_MIN_TIER: f64 = 1.0;
/// `PELLET_FIND_STACK`: a find's stack, min and max.
pub const PELLET_FIND_STACK: (f64, f64) = (4.0, 12.0);

fn is_pellet(it: &Item) -> bool {
    it.is_template(PELLET_TEMPLATE)
}
/// `it.stackCount ?? 1`, kept at or above nought.
fn stack(it: &Item) -> f64 {
    match it.get("stackCount") {
        None | Some(serde_json::Value::Null) => 1.0,
        v => js::max(0.0, js::to_number(v)),
    }
}

/// `pelletCount(items)`: every pellet the list holds.
pub fn pellet_count(items: &[Item]) -> f64 {
    items.iter().filter(|it| is_pellet(it)).map(stack).fold(0.0, |n, s| n + s)
}

/// `spendPellet(items)`: one pellet off the first stack that has one, the stack gone when it empties.
pub fn spend_pellet(items: &mut Vec<Item>) -> bool {
    for i in 0..items.len() {
        if !is_pellet(&items[i]) {
            continue;
        }
        let n = stack(&items[i]);
        if n <= 0.0 {
            continue;
        }
        items[i].set_num("stackCount", n - 1.0);
        if n - 1.0 <= 0.0 {
            items.remove(i);
        }
        return true;
    }
    false
}

/// `pelletFindStack(rolls)`: one find's stack, on one draw.
pub fn pellet_find_stack(rolls: &mut dyn FnMut() -> f64) -> f64 {
    let (lo, hi) = PELLET_FIND_STACK;
    lo + js::min(hi - lo, (rolls() * (hi - lo + 1.0)).floor())
}
