//! `src/systems/fletching.js`: the pack's arrow craft. Used, a piece of wood becomes its own weight in arrows (the
//! template's weight over the classic Arrow's 0.25 kg); one piece a Use. A departure from DFU, which crafts no arrow.

use dfo_items::item::Item;
use dfo_items::templates::TemplateBook;
use dfo_loot::generate::Gen;

/// Twigs, Pine Branch and Foraging's Wood Bundle.
pub const FLETCH_TEMPLATES: [i64; 3] = [8, 14, 1604];
pub use dfo_items::inventory::ARROW_TEMPLATE;

/// `fletchYield(item)`: whole arrows a piece makes; 0 for anything else and for a template the data does not carry.
/// The wood's weight is `templateByIndex`'s (patched first); the Arrow's is its classic row, never a mod's patch: the
/// JS reads ITEM_TEMPLATES for it, and Roleplay & Realism: Items' 0.1 kg would make two and a half times the arrows.
pub fn fletch_yield(book: &TemplateBook, template_index: Option<f64>) -> f64 {
    let Some(t) = template_index.filter(|t| FLETCH_TEMPLATES.iter().any(|f| *f as f64 == *t)) else { return 0.0 };
    let wood = book.by_index(t).map_or(0.0, |r| r.base_weight);
    let arrow = book.rows().find(|r| r.index == ARROW_TEMPLATE).map_or(0.0, |r| r.base_weight);
    if wood > 0.0 && arrow > 0.0 {
        (wood / arrow + 1e-9).floor()
    } else {
        0.0
    }
}

/// `fletch(item, list, ctx)`: one piece off `list` at `at` and its arrows into `pack` (the list itself where `pack` is
/// `None`). `None` (the ladder's own answer) for a quest's piece or wood that makes none; else the line to say.
pub fn fletch(gen: &Gen, list: &mut Vec<Item>, at: usize, pack: Option<&mut Vec<Item>>) -> Option<String> {
    let item = list.get(at)?;
    let n = fletch_yield(&gen.rules.book, item.template_index());
    if n == 0.0 || item.truthy("questItem") {
        return None;
    }
    let from = gen.rules.book.of(item.template_index()).and_then(|t| t.name.clone()).unwrap_or_else(|| "wood".into());
    let count = item.num_or("stackCount", 1.0);
    if count > 1.0 {
        list[at].set_num("stackCount", count - 1.0);
    } else {
        list.remove(at);
    }
    // the arrow arm's own stack roll, answered: the count is the wood's
    let mut arrows = gen.create_weapon(ARROW_TEMPLATE, 0.0, &mut || 0.0);
    arrows.set_num("stackCount", n);
    let pack = match pack {
        Some(p) => p,
        None => list,
    };
    gen.rules.add_item(pack, arrows, false);
    Some(format!("You fletch {} arrows from the {from}.", crate::js::num_str(n)))
}
