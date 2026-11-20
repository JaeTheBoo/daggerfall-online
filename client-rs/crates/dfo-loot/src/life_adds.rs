//! What reached a body alive (`src/systems/loot/lifeAdds.js`): the pieces its foe's build did not leave in its list,
//! such as an arrow lodged in it. The JS keys a piece by identity; here each piece carries the caller's id for it.

use dfo_items::Item;

use crate::body_loot::{peer_handed, PeerRules};

/// `lootBuiltOf(entity)`: the list a foe's build left (the caller's id for it) and each piece's count.
#[derive(Clone, Debug, PartialEq)]
pub struct LootBuilt {
    pub list: u64,
    pub counts: Vec<(u64, f64)>,
}

/// A piece's count: its stack, or one.
fn count(it: &Item) -> f64 {
    match it.get("stackCount") {
        Some(v) if !v.is_null() => v.as_f64().unwrap_or(f64::NAN),
        _ => 1.0,
    }
}

/// `lootBuiltOf(entity)`: `None` when the foe has no list.
pub fn loot_built_of(list: u64, items: Option<&[(u64, Item)]>) -> Option<LootBuilt> {
    items.map(|l| LootBuilt { list, counts: l.iter().map(|(id, it)| (*id, count(it))).collect() })
}

/// `lifeAddsOf(foe)`: the pieces that reached the body after its build, as copies - each piece the build did not
/// leave, and a stack's growth past the count it left. A list some load replaced (`list` not the built one) tells
/// nothing. A piece no peer may be handed is left out.
pub fn life_adds_of(built: Option<&LootBuilt>, list: u64, items: &[(u64, Item)], peer: &PeerRules) -> Vec<Item> {
    let Some(built) = built.filter(|b| b.list == list) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (id, it) in items {
        match built.counts.iter().find(|(b, _)| b == id) {
            None => out.push(it.clone()),
            Some((_, was)) => {
                let n = count(it) - was;
                if n > 0.0 {
                    let mut c = it.clone();
                    c.set_num("stackCount", n);
                    out.push(c);
                }
            }
        }
    }
    peer_handed(out, peer)
}
